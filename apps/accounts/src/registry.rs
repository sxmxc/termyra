//! Only the provisioner inserts permanent bindings. Registration replaces an
//! expired process lease. A delayed heartbeat can never acquire a new lease.
use crate::App;
use axum::{
    Json,
    extract::{ConnectInfo, Path, State},
    http::StatusCode,
};
use protocol::ENTRY_VERSION;
use serde::Deserialize;
use service_transport::Peer;
use std::sync::Arc;
const DOWN: StatusCode = StatusCode::SERVICE_UNAVAILABLE;
const DENIED: StatusCode = StatusCode::UNAUTHORIZED;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Report {
    instance: String,
    ruleset: String,
    slots: u8,
    population: u16,
    version: String,
    protocol: u16,
    content: u32,
    ready: bool,
}
pub async fn report(
    State(app): State<Arc<App>>,
    ConnectInfo(Peer(peer, _)): ConnectInfo<Peer>,
    Path((id, operation)): Path<(String, String)>,
    headers: axum::http::HeaderMap,
    Json(report): Json<Report>,
) -> Result<StatusCode, StatusCode> {
    let peer = peer.ok_or(DENIED)?;
    if report.instance.bytes().any(|b| b.is_ascii_uppercase())
        || !protocol::valid_secret(&report.instance)
        || report.protocol != ENTRY_VERSION
        || report.content == 0
        || !(1..=48).contains(&report.version.len())
        || !report
            .version
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".+-".contains(&b))
    {
        return Err(StatusCode::BAD_REQUEST);
    }
    let contracts = headers
        .get("x-termyra-contracts")
        .map(|value| {
            let versions: protocol::Contracts =
                serde_json::from_slice(value.as_bytes()).map_err(|_| StatusCode::BAD_REQUEST)?;
            if versions.entry != report.protocol {
                return Err(StatusCode::BAD_REQUEST);
            }
            serde_json::to_string(&versions).map_err(|_| DOWN)
        })
        .transpose()?;
    let mut tx = app.pool.begin().await.map_err(|_| DOWN)?;
    let capacity: i32=sqlx::query_scalar("SELECT capacity FROM realm_registry WHERE id=$1 AND fingerprint=$2 AND ruleset=$3 AND slots=$4 AND status IN ('enabled','draining') FOR SHARE")
 .bind(&id).bind(peer.as_slice()).bind(&report.ruleset).bind(i16::from(report.slots)).fetch_optional(&mut *tx).await.map_err(|_|DOWN)?.ok_or(DENIED)?;
    if i32::from(report.population) > capacity {
        return Err(DENIED);
    }
    let query=match operation.as_str(){
 "register"=>"INSERT INTO realm_instances AS i (realm,instance,population,version,protocol,content,ready,heartbeat,deadline,contracts)
 VALUES ($1,$2,$3,$4,$5,$6,$7,clock_timestamp(),clock_timestamp()+interval '60 seconds',$8)
 ON CONFLICT(realm) DO UPDATE SET instance=excluded.instance,population=excluded.population,version=excluded.version,
 contracts=excluded.contracts,protocol=excluded.protocol,content=excluded.content,ready=excluded.ready,heartbeat=excluded.heartbeat,deadline=excluded.deadline,
 generation=i.generation+1 WHERE i.deadline<=clock_timestamp()",
 "heartbeat"=>"UPDATE realm_instances SET population=$3,ready=$7,contracts=$8,heartbeat=clock_timestamp(),deadline=clock_timestamp()+interval '60 seconds'
 WHERE realm=$1 AND instance=$2 AND version=$4 AND protocol=$5 AND content=$6 AND deadline>clock_timestamp()",
 "stop"=>"UPDATE realm_instances SET population=$3,ready=$7,contracts=$8,deadline=clock_timestamp()
 WHERE realm=$1 AND instance=$2 AND version=$4 AND protocol=$5 AND content=$6 AND deadline>clock_timestamp()",
 _=>return Err(StatusCode::NOT_FOUND)
 };
    let result = sqlx::query(query)
        .bind(id)
        .bind(report.instance)
        .bind(i32::from(report.population))
        .bind(report.version)
        .bind(i32::from(report.protocol))
        .bind(i64::from(report.content))
        .bind(report.ready)
        .bind(contracts)
        .execute(&mut *tx)
        .await
        .map_err(|_| DOWN)?;
    if result.rows_affected() != 1 {
        return Err(StatusCode::CONFLICT);
    }
    tx.commit().await.map_err(|_| DOWN)?;
    Ok(StatusCode::NO_CONTENT)
}
