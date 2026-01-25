use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub enum ToWorkerMessage {
    Source(String),
}

#[derive(Serialize, Deserialize, Debug)]
pub enum FromWorkerMessage {
    WorkerReady,
    Stdout(String),
    DebugProcessedSexp(String),
    DebugSexpResult(String),
}
