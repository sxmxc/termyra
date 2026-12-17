// Operator-owned state. Keep signing material outside every service mount.
import {randomBytes,randomUUID,X509Certificate} from 'node:crypto'
import {existsSync,mkdirSync,readFileSync,readdirSync,renameSync,writeFileSync,symlinkSync} from 'node:fs'
import {join,resolve} from 'node:path'
import {config,key,realms} from './config.mjs'
import {generation,pki} from './pki.mjs'
export const root='.runtime'
const read=file=>readFileSync(file,'utf8')
const make=path=>mkdirSync(path,{recursive:true,mode:0o700})
function publish(file,value){
 const stage=file+'.'+randomUUID()
 writeFileSync(stage,value,{flag:'wx',mode:0o600})
 renameSync(stage,file)
}
export function checkSlug(slug){
 if(typeof slug!=='string'|| !/^[a-z](?:[a-z0-9-]{0,46}[a-z0-9])?$/.test(slug)||['accounts','internal','admin','api','web','db','edge','localhost','caddy','mailpit','postgres','default'].includes(slug))throw Error('Invalid or reserved realm slug')
 return slug
}
export function selectIdentity(service){
 const path=generation(join(root,'pki'),service)
 make(join(root,'services'))
 const live=join(root,'services',service)
 const tmp=live+'-'+randomUUID()
 symlinkSync(resolve(path),tmp,'junction')
 renameSync(tmp,live)
 return new X509Certificate(read(join(path,'tls.crt'))).fingerprint256.replaceAll(':','').toLowerCase()
}
export function runtimeEnv(){
 process.env.SERVICE_UID=String(process.getuid?.()||65534)
 process.env.INTERNAL_CA=resolve(root,'pki/trust/ca.crt')
}
export function realmPath(slug){return join(root,'realms',checkSlug(slug))}
export function readRealm(slug){
 const r=JSON.parse(read(join(realmPath(slug),'binding.json')))
 if(r.slug!==slug||!/^sud_[a-z0-9_]{1,48}$/.test(r.db)||!/^[-a-z0-9]{1,48}$/.test(r.id)||!['normal_v1','hardcore_v1'].includes(r.ruleset)||!Number.isInteger(r.slots)||r.slots<1||r.slots>255||!Number.isInteger(r.capacity)||r.capacity<1||r.capacity>65535||!/^[ -~]{1,48}$/.test(r.name))throw Error('Invalid permanent binding')
 return r
}
export function bindings(){return readdirSync(join(root,'realms')).map(readRealm)}
export function provisionFiles(slug,ruleset,original){
 const dir=realmPath(slug)
 if(!['normal_v1','hardcore_v1'].includes(ruleset))throw Error('Unknown ruleset')
 const db='sud_'+slug.replaceAll('-','_')
 const id=original?.realm??slug
 const saved=config()
 const legacy=saved[key(slug)]
 const file=join(dir,'binding.json')
 const password=join(dir,'password')
 if(!existsSync(file)){
 const def=original?JSON.parse(read('config/realms/'+slug+'.json')):{realm:id,title:slug,ruleset,slots:5}
 const binding={slug,db,id,name:original?.name??slug[0].toUpperCase()+slug.slice(1),ruleset,slots:def.slots,capacity:64,endpoint:saved[slug.toUpperCase()+'_PUBLIC_URL']??null}
 make(dir)
 if(!existsSync(password))publish(password,legacy??randomBytes(32).toString('hex'))
 publish(join(dir,'realm.json'),JSON.stringify(def))
 publish(file,JSON.stringify(binding))
 }
 const r=readRealm(slug)
 if(r.id!==id||r.db!==db||r.ruleset!==ruleset||!existsSync(password)||legacy&&read(password)!==legacy)throw Error('Conflicting existing realm credentials or ruleset')
 pki('enroll',{service:'realm-'+slug})
 selectIdentity('realm-'+slug)
 return r
}
export function prepare(){
 runtimeEnv()
 pki('init',{initial:['accounts','db','web']})
 for(const name of ['accounts','db','web'])selectIdentity(name)
 make(join(root,'realms'))
 for(const r of realms)provisionFiles(r.service,r.ruleset,r)
}
