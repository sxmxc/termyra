import {execFileSync} from 'node:child_process'
import {readFileSync,writeFileSync,mkdirSync,openSync,closeSync,renameSync} from 'node:fs'
import {resolve,join} from 'node:path'
import {setTimeout as wait} from 'node:timers/promises'
import {sql,provisionDatabase} from './provision.mjs'
import {config} from './config.mjs'
import {selectIdentity,realmPath,readRealm,bindings,runtimeEnv} from './runtime.mjs'
const quote=s=>"'"+s.replaceAll("'","''")+"'"
const query=input=>sql('sud_accounts',input)
const docker=(args,options={})=>execFileSync('docker',args,{encoding:'utf8',...options})
export function project(){
 runtimeEnv()
 return JSON.parse(docker(['compose','-f','compose.yaml','config','--format','json'])).name
}
export function inventory(slug){
 return query("SELECT slug,ruleset,availability,coalesce(population::text,'-')||'/'||capacity,coalesce(version,'-') FROM realm_directory "+(slug?'WHERE slug='+quote(slug):'')+' ORDER BY slug')
}
export function register(r,rotate=false){
 const fingerprint=selectIdentity('realm-'+r.slug)
 const fields=[r.id,r.slug,r.name,r.ruleset,'realm-'+r.slug].map(quote).join(',')
 const endpoint=r.endpoint===null?'NULL':quote(r.endpoint)
 const value=query(`INSERT INTO realm_registry AS r(id,slug,display_name,ruleset,service_dns,slots,capacity,public_url,fingerprint,status)
 VALUES(${fields},${r.slots},${r.capacity},${endpoint},decode('${fingerprint}','hex'),'enabled')
 ON CONFLICT(id) DO UPDATE SET fingerprint=excluded.fingerprint,modified_at=now()
 WHERE r.slug=excluded.slug AND r.ruleset=excluded.ruleset AND r.slots=excluded.slots AND r.service_dns=excluded.service_dns
 AND r.public_url IS NOT DISTINCT FROM excluded.public_url AND r.capacity=excluded.capacity
 ${rotate?'':' AND r.fingerprint=excluded.fingerprint'} RETURNING id`)
 if(value!==r.id)throw Error('Conflicting permanent registry binding')
}
export function state(slug,status){
 if(!['enabled','disabled','draining','maintenance'].includes(status))throw Error('Invalid state')
 if(!query(`UPDATE realm_registry SET status=${quote(status)},modified_at=now() WHERE slug=${quote(slug)} RETURNING id`))throw Error('Unknown realm')
}
export function manifest(r,core){
 const service='realm-'+r.slug
 const dir=resolve(realmPath(r.slug))
 const origin=config().PUBLIC_ORIGIN
 const file=join(dir,'compose.json')
 const data={services:{[service]:{
 image:core+'-realm:local',pull_policy:'never',user:process.env.SERVICE_UID,read_only:true,cap_drop:['ALL'],security_opt:['no-new-privileges:true'],
 environment:{DATABASE_URL:'postgres://'+r.db+'@db/'+r.db,PGPASSWORD: '${REALM_DATABASE_PASSWORD:?Missing realm credential}',REALM_CONFIG:'/binding.json',LISTEN_ADDR:'0.0.0.0:8080',PRIVATE_BRIDGE:'1',ALLOWED_ORIGINS:origin,ACCOUNT_INTERNAL_URL:'https://accounts:8090',SERVICE_TLS_DIR:'/identity',SERVICE_DNS:service,INTERNAL_CA:'/trust/ca.crt',PLAYER_CAPACITY:String(r.capacity)},
 volumes:[[join(dir,'realm.json'),'/binding.json'],[resolve('.runtime/services',service),'/identity'],[resolve('.runtime/pki/trust'),'/trust']].map(([source,target])=>({type:'bind',source,target,read_only:true,bind:{create_host_path:false}})),
 healthcheck:{test:['CMD','server','healthcheck'],interval:'3s',timeout:'4s',retries:15}
 }},networks:{default:{external:true,name:core+'_default'}}}
 writeFileSync(file,JSON.stringify(data,null,2),{mode:0o600})
 return file
}
export function composeRealm(r,...args){
 const core=project()
 const file=manifest(r,core)
 const env={...process.env,REALM_DATABASE_PASSWORD:readFileSync(join(realmPath(r.slug),'password'),'utf8')}
 docker(['compose','-p',core+'-r-'+r.slug,'-f',file,...args],{env,stdio:'inherit'})
}
export async function start(r,rotate=false){
 register(r,rotate)
 composeRealm(r,'up','-d','--no-build','--wait',...(rotate?['--force-recreate']:[]))
 for(let i=0;i<90;i++){
 const row=inventory(r.slug)
 if(row.split('|')[2]==='online'){console.log(row);return}
 if(['disabled','maintenance','draining'].includes(row.split('|')[2])){console.log(row);return}
 await wait(1000)
 }
 throw Error('Realm registration did not become ready. Inspect realm logs.')
}
export function provisionRealm(r){
 const password=readFileSync(join(realmPath(r.slug),'password'),'utf8')
 provisionDatabase(r.db,password)
 for(const other of ['sud_accounts',...bindings().map(b=>b.db)]){
 if(other===r.db)continue
 if(sql('game',`SELECT 1 FROM pg_database WHERE datname='${other}' AND (has_database_privilege('${r.db}',oid,'CONNECT') OR has_database_privilege('${other}','${r.db}','CONNECT'))`))throw Error('Realm database isolation failure')
 }
}
export function backup(r){
 mkdirSync('backups',{recursive:true,mode:0o700})
 const name='backups/'+r.slug+'-'+Date.now()+'.dump'
 const fd=openSync(name+'.partial','wx',0o600)
 try{docker(['compose','exec','-T','db','pg_dump','-Fc','-U','game',r.db],{stdio:['ignore',fd,'inherit']})}finally{closeSync(fd)}
 renameSync(name+'.partial',name)
 console.log('Protected backup',name)
}
