// Run in a separate network with only Gateway DNS and the public CA.
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
const {origin,identifier,password,down}=JSON.parse(readFileSync(0,"utf8"));
const api=origin+"/api/v1";
const request=(url,options={})=>fetch(url,{redirect:"error",signal:AbortSignal.timeout(10000),...options});
const page=await request(origin);
assert.equal(page.status,200);
assert.match(page.headers.get("cache-control"),/no-cache/);
assert.match(page.headers.get("content-security-policy"),/frame-ancestors 'none'/);
const assets=[...(await page.text()).matchAll(/"(\/assets\/[^"]+\.(js|css))"/g)];
assert.deepEqual(assets.map(match=>match[2]).sort(),["css","js"]);
assert.match(page.headers.get("content-security-policy"),/script-src [^;]*'wasm-unsafe-eval'/);
for(const [,path,ext] of assets) {
  const asset=await request(origin+path);
  assert.equal(asset.status,200);
  assert.match(asset.headers.get("content-type"),ext==="css"?/text\/css/:ext==="wasm"?/application\/wasm/:/javascript/);
  assert.match(asset.headers.get("cache-control"),/max-age=31536000, immutable/);
  const bytes=await asset.arrayBuffer();
  const hash=Buffer.from(await crypto.subtle.digest("SHA-256",bytes)).toString("hex");
  assert.ok(path.endsWith("-"+hash.slice(0,16)+"."+ext));
  if(ext==="js"){
    const imported=new TextDecoder().decode(bytes).match(/termyra_web-[a-f0-9]{16}\.(js|wasm)/);
    assert.ok(imported && assets.length<4);
    assets.push([null,"/assets/"+imported[0],imported[1]]);
  }else if(ext==="wasm"){
    assert.ok(WebAssembly.validate(bytes));
  }
}
assert.equal(assets.at(-1)[2],"wasm");

assert.equal((await request(origin+"/internal/realms/local-normal/redeem")).status,404);
if(down==="accounts"){
  assert.equal((await request(api+"/ready")).status,502);
  process.exit(0);
}
assert.equal((await request(api+"/ready",{headers:{Origin:"https://invalid.test"}})).status,403);
const login=await request(api+"/auth/login",{method:"POST",headers:{"Content-Type":"application/json"},
  body:JSON.stringify({identifier,password})});
assert.equal(login.status,204);
const cookie=login.headers.get("set-cookie").split(";")[0];
const directory=await (await request(api+"/realms",{headers:{cookie}})).json();
assert.equal(directory.length,3);
for(const entry of directory){
  const name=entry.id.replace(/^local-/,"");
  assert.equal(entry.endpoint,"wss://"+origin.slice(8)+"/realms/"+name+"/ws");
  assert.equal(entry.available,name!==down);
  const ticket=await request(api+"/realms/"+entry.id+"/ticket",{method:"POST",headers:{cookie,"X-Account-Request":"1"}});
  if(name===down){assert.equal(ticket.status,503);continue;}
  assert.equal(ticket.status,200);
  const secret=await ticket.text();
  await new Promise((resolve,reject)=>{
    const socket=new WebSocket(entry.endpoint);
    const timer=setTimeout(()=>reject(Error("Admission timeout")),10000);
    socket.onopen=()=>socket.send(JSON.stringify({version:3,ticket:secret}));
    socket.onerror=()=>reject(Error("WebSocket failure"));
    socket.onmessage=({data})=>{
      assert.deepEqual(JSON.parse(data),{type:"entered",realm:entry.id,ruleset:entry.ruleset});
      clearTimeout(timer);
      socket.close();
      resolve();
    };
  });
}
