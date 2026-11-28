// Copyright 2022 VMware, Inc.
// SPDX-License-Identifier: MIT
#![allow(unused_imports)]

use anyhow::Result;
use kube::CustomResourceExt;
use std::env;
use tracing::{error, info};
use verifiable_controllers::crds::VHorizontalPodAutoscaler;
use verifiable_controllers::external_shim_layer::VoidExternalShimLayer;
use verifiable_controllers::vhorizontalpodautoscaler::exec::reconciler::VHorizontalPodAutoscalerReconciler;
use verifiable_controllers::shim_layer::controller_runtime::run_controller;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    let args: Vec<String> = env::args().collect();
    let cmd = args[1].clone();

    if cmd == String::from("export") {
        println!("{}", serde_yaml::to_string(&VHorizontalPodAutoscaler::crd())?);
    } else if cmd == String::from("run") {
        info!("running v-horizontal-pod-autoscaler");
        run_controller::<VHorizontalPodAutoscaler, VHorizontalPodAutoscalerReconciler, VoidExternalShimLayer>(false)
            .await?;
    } else if cmd == String::from("crash") {
        info!("running v-horizontal-pod-autoscaler in crash-testing mode");
        run_controller::<VHorizontalPodAutoscaler, VHorizontalPodAutoscalerReconciler, VoidExternalShimLayer>(true)
            .await?;
    } else {
        error!("wrong command; please use \"export\", \"run\" or \"crash\"");
    }
    Ok(())
}
