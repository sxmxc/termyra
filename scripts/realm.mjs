import {realms} from './lib/config.mjs'
import {checkSlug,readRealm,provisionFiles,runtimeEnv} from './lib/runtime.mjs'
import {backup,composeRealm,inventory,provisionRealm,start,state} from './lib/realm.mjs'
const [action,slug,ruleset,...extra]=process.argv.slice(2)
const usage='Usage: node scripts/realm.mjs list | create SLUG normal_v1|hardcore_v1 | start|stop|restart|status|logs|drain|enable|disable|backup|upgrade SLUG'
if(action==='--help'&&!slug){console.log(usage);process.exit(0)}
if(extra.length||!['list','create','start','stop','restart','status','logs','drain','enable','disable','backup','upgrade'].includes(action)||(action==='list')!==!slug||(action==='create')!==Boolean(ruleset))throw Error(usage)
runtimeEnv()
if(action==='list'){console.log('REALM|RULESET|STATE|PLAYERS|VERSION\n'+inventory());process.exit(0)}
checkSlug(slug)
if(action==='create'){
 if(realms.some(r=>r.service===slug||r.realm===slug))throw Error('Reserved migration identity')
 const r=provisionFiles(slug,ruleset)
 provisionRealm(r)
 await start(r)
}else{
 const r=readRealm(slug)
 switch(action){
 case 'status':console.log(inventory(slug));break
 case 'logs':composeRealm(r,'logs','--tail','100','--follow');break
 case 'drain':case 'enable':case 'disable':state(slug,{drain:'draining',enable:'enabled',disable:'disabled'}[action]);break
 case 'backup':backup(r);break
 case 'start':await start(r);break
 case 'restart':case 'stop':case 'upgrade':{
 const row=inventory(slug).split('|')
 if(Number(row[3]?.split('/')[0])>0)throw Error('Players connected. Drain first and wait for logout.')
 composeRealm(r,'stop','-t','15')
 if(action!=='stop')await start(r)
 break
 }
 }
}
