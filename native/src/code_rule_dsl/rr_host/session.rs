//! `RrSession`: a long-lived engine session over one checkout's `.rerail` rules (decision 0727). The product keeps one
//! in a resident child process per checkout (`src/engine/rr/rr-child.ts --session`, driven by `rr-session.ts`): its
//! first run reads every file, and each run after an edit is a run of the same session (decision 0063), which neither
//! parses nor evaluates an unchanged file again and reruns only the cross-file strata the edit's deltas reach
//! (decisions 0077, 0101).

use super::run;
use crate::code_rule_dsl::json::invalid;
use crate::code_rule_dsl::logic::plan::corpus::session::Handle;
use napi::bindgen_prelude::AsyncTask;
use napi::{Env, Result, Task};
use napi_derive::napi;

/// A session of the engine, its store in a directory of its own, whose runs are `runRr`'s.
#[napi]
pub struct RrSession {
    handle: Handle,
}

#[napi]
impl RrSession {
    /// A new session, its store in `dir` (made where missing). Nothing runs yet.
    #[napi(constructor)]
    pub fn new(dir: String) -> Result<Self> {
        Handle::open(std::path::Path::new(&dir)).map(|handle| RrSession { handle }).map_err(invalid)
    }

    /// `runRr`'s run of `request_json`, as a run of this session, off the JavaScript thread. Its runs wait for one
    /// another: a session holds its state for a whole run.
    #[napi]
    pub fn run(&self, request_json: String) -> AsyncTask<RrSessionRunTask> {
        AsyncTask::new(RrSessionRunTask { handle: self.handle.clone(), request: request_json })
    }

    /// Forget the records for one output directory without waiting for its files to disappear.
    #[napi]
    pub fn retire_output(&self, directory: String) -> AsyncTask<RetireOutputTask> {
        AsyncTask::new(RetireOutputTask { handle: self.handle.clone(), directory })
    }
}

pub struct RetireOutputTask {
    handle: Handle,
    directory: String,
}

impl Task for RetireOutputTask {
    type Output = ();
    type JsValue = ();

    fn compute(&mut self) -> Result<()> {
        crate::panic_boundary::contain_panic(std::any::type_name::<Self>(), || {
            self.handle.retire_output(std::path::Path::new(&self.directory));
            Ok(())
        })
    }

    fn resolve(&mut self, _env: Env, output: ()) -> Result<()> {
        Ok(output)
    }
}

pub struct RrSessionRunTask {
    handle: Handle,
    request: String,
}

impl Task for RrSessionRunTask {
    type Output = String;
    type JsValue = String;

    fn compute(&mut self) -> Result<String> {
        let _bound = self.handle.bind();
        crate::panic_boundary::contain_panic(std::any::type_name::<Self>(), || run::run_kept(&self.request).map_err(invalid))
    }

    fn resolve(&mut self, _env: Env, output: String) -> Result<String> {
        Ok(output)
    }
}
