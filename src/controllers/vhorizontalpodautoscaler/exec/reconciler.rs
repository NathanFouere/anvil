use crate::kubernetes_api_objects::error::APIError;
use crate::kubernetes_api_objects::exec::api_resource::ApiResource;
use crate::kubernetes_api_objects::exec::prelude::*;
use crate::kubernetes_api_objects::exec::scale::Scale;
use crate::kubernetes_api_objects::exec::scale_spec::ScaleSpec;
use crate::kubernetes_api_objects::spec::prelude::*;
use crate::reconciler::exec::{io::*, reconciler::*};
use crate::reconciler::spec::io::*;
use crate::vdeployment_controller::trusted::exec_types::VDeployment;
use crate::vhorizontalpodautoscaler::model::reconciler as model_reconciler;
use crate::vhorizontalpodautoscaler::trusted::{
    exec_types::*, spec_types::VHorizontalPodAutoscalerView, step::*,
};
use crate::vreplicaset_controller::trusted::exec_types::VReplicaSet;
use crate::vstd_ext::{seq_lib::*, string_map::StringMap, string_view::*, vec_lib::*};
use vstd::prelude::*;
use vstd::seq_lib::*;

fn log_info_impl(parts: &[&str]) {
    tracing::info!("{}", parts.concat());
}

verus! {

#[verifier::external_body]
fn log_info(parts: &[&str]) {
    log_info_impl(parts);
}

pub struct VHorizontalPodAutoscalerReconcileState {
    pub reconcile_step: VHorizontalPodAutoscalerReconcileStep,
    pub scale: Option<Scale>,
    pub scaled_resource_api: Option<ApiResource>,
    pub nb_retry: u8,
}

impl View for VHorizontalPodAutoscalerReconcileState {
    type V = model_reconciler::VHorizontalPodAutoscalerReconcileState;

    open spec fn view(&self) -> model_reconciler::VHorizontalPodAutoscalerReconcileState {
        model_reconciler::VHorizontalPodAutoscalerReconcileState {
            reconcile_step: self.reconcile_step@,
            nb_retry: self.nb_retry@ as nat,
            scaled_kind: match self.scaled_resource_api {
                Some(api_resource) => Some(api_resource@.kind),
                _ => None,
            },
            scale: match self.scale {
                Some(scale) => Some(scale@),
                _ => None,
            },
        }
    }
}

pub struct VHorizontalPodAutoscalerReconciler {}

impl Reconciler for VHorizontalPodAutoscalerReconciler {
    type S = VHorizontalPodAutoscalerReconcileState;

    type K = VHorizontalPodAutoscaler;

    type EReq = VoidEReq;

    type EResp = VoidEResp;

    type M = model_reconciler::VHorizontalPodAutoscalerReconciler;

    fn reconcile_init_state() -> Self::S {
        reconcile_init_state()
    }

    fn reconcile_core(vrs: &Self::K, resp_o: Option<Response<Self::EResp>>, state: Self::S) -> (
        Self::S,
        Option<Request<Self::EReq>>,
    ) {
        reconcile_core(vrs, resp_o, state)
    }

    fn reconcile_done(state: &Self::S) -> bool {
        reconcile_done(state)
    }

    fn reconcile_error(state: &Self::S) -> bool {
        reconcile_error(state)
    }
}

pub fn reconcile_init_state() -> (state: VHorizontalPodAutoscalerReconcileState)
    ensures
        state@ == model_reconciler::reconcile_init_state(),
{
    VHorizontalPodAutoscalerReconcileState {
        reconcile_step: VHorizontalPodAutoscalerReconcileStep::Init,
        scale: None,
        scaled_resource_api: None,
        nb_retry: 0,
    }
}

pub fn reconcile_done(state: &VHorizontalPodAutoscalerReconcileState) -> (res: bool)
    ensures
        res == model_reconciler::reconcile_done(state@),
{
    match state.reconcile_step {
        VHorizontalPodAutoscalerReconcileStep::Done => true,
        _ => false,
    }
}

pub fn reconcile_error(state: &VHorizontalPodAutoscalerReconcileState) -> (res: bool)
    ensures
        res == model_reconciler::reconcile_error(state@),
{
    match state.reconcile_step {
        VHorizontalPodAutoscalerReconcileStep::Error => true,
        _ => false,
    }
}

pub fn reconcile_core(
    vhpa: &VHorizontalPodAutoscaler,
    resp_o: Option<Response<VoidEResp>>,
    state: VHorizontalPodAutoscalerReconcileState,
) -> (res: (VHorizontalPodAutoscalerReconcileState, Option<Request<VoidEReq>>))
    requires
        vhpa@.well_formed(),
    ensures
        (res.0@, res.1.deep_view()) == model_reconciler::reconcile_core(
            vhpa@,
            resp_o.deep_view(),
            state@,
        ),
{
    match state.reconcile_step {
        VHorizontalPodAutoscalerReconcileStep::Init => { handle_init(vhpa, resp_o, state) },
        VHorizontalPodAutoscalerReconcileStep::AfterGettingScale => {
            handle_after_getting_scale(vhpa, resp_o, state)
        },
        VHorizontalPodAutoscalerReconcileStep::AfterComputingDesiredReplicas(desired_replicas) => {
            handle_after_computing_desired_replicas(vhpa, resp_o, state, desired_replicas)
        },
        VHorizontalPodAutoscalerReconcileStep::AfterAttemptingRetry(desired_replicas) => {
            handle_after_attempting_retry(vhpa, resp_o, state, desired_replicas)
        },
        VHorizontalPodAutoscalerReconcileStep::AfterRefreshingScale(desired_replicas) => {
            handle_after_refreshing_scale(vhpa, resp_o, state, desired_replicas)
        },
        _ => {
            log_info(&["VHPA reconcile step: Done/Error (unexpected in reconcile_core)"]);
            return (state, None);
        },
    }
}

pub fn handle_init(
    vhpa: &VHorizontalPodAutoscaler,
    resp_o: Option<Response<VoidEResp>>,
    state: VHorizontalPodAutoscalerReconcileState,
) -> (res: (VHorizontalPodAutoscalerReconcileState, Option<Request<VoidEReq>>))
    requires
        vhpa@.well_formed(),
    ensures
        (res.0@, res.1.deep_view()) == model_reconciler::handle_init(
            vhpa@,
            resp_o.deep_view(),
            state@,
        ),
{
    log_info(&["VHPA reconcile step: Init"]);

    let target = vhpa.spec().scale_target_ref();
    let namespace = vhpa.metadata().namespace().unwrap();
    let target_kind = target.kind();

    let resource_api_o: Option<ApiResource> = if string_equal(&target_kind, "VDeployment") {
        Some(VDeployment::api_resource())
    } else if string_equal(&target_kind, "VReplicaSet") {
        Some(VReplicaSet::api_resource())
    } else {
        None
    };

    match resource_api_o {
        Some(resource_api) => {
            let req = KubeAPIRequest::GetScale(
                KubeGetScaleRequest {
                    api_resource: resource_api.clone(),
                    name: target.name(),
                    namespace: namespace,
                },
            );
            let state_prime = VHorizontalPodAutoscalerReconcileState {
                reconcile_step: VHorizontalPodAutoscalerReconcileStep::AfterGettingScale,
                scaled_resource_api: Some(resource_api),
                ..state
            };
            (state_prime, Some(Request::KRequest(req)))
        },
        _ => {
            let state_prime = VHorizontalPodAutoscalerReconcileState {
                reconcile_step: VHorizontalPodAutoscalerReconcileStep::Error,
                ..state
            };
            (state_prime, None)
        },
    }
}

pub fn handle_after_getting_scale(
    vhpa: &VHorizontalPodAutoscaler,
    resp_o: Option<Response<VoidEResp>>,
    state: VHorizontalPodAutoscalerReconcileState,
) -> (res: (VHorizontalPodAutoscalerReconcileState, Option<Request<VoidEReq>>))
    requires
        vhpa@.well_formed(),
    ensures
        (res.0@, res.1.deep_view()) == model_reconciler::handle_after_getting_scale(
            vhpa@,
            resp_o.deep_view(),
            state@,
        ),
{
    log_info(&["VHPA reconcile step: AfterGettingScale"]);
    if !(is_some_k_get_scale_resp!(resp_o) && extract_some_k_scale_resp_as_ref!(resp_o).is_ok()) {
        (error_state(state), None)
    } else {
        let scale: Scale = extract_some_k_scale_resp!(resp_o).unwrap();
        match scale.spec() {
            Some(spec) => {
                let current_replicas: i32 = match spec.replicas() {
                    Some(r) => r,
                    _ => 0,
                };
                let min_replicas: i32 = match vhpa.spec().min_replicas() {
                    Some(m) => m,
                    _ => 1,
                };

                let max_replicas: i32 = vhpa.spec().max_replicas();

                let mut desired_replicas: i32 = current_replicas;
                let mut needs_metric_computation = true;
                if current_replicas > max_replicas {
                    desired_replicas = max_replicas;
                    needs_metric_computation = false;
                } else if current_replicas < min_replicas {
                    desired_replicas = min_replicas;
                    needs_metric_computation = false;
                }
                if !needs_metric_computation {
                    let state_next = VHorizontalPodAutoscalerReconcileState {
                        reconcile_step:
                            VHorizontalPodAutoscalerReconcileStep::AfterComputingDesiredReplicas(
                            desired_replicas,
                        ),
                        scale: Some(scale),
                        ..state
                    };
                    (state_next, None)
                } else {
                    // TODO calcul via métriques, ignoré pour l'instant
                    (temporary_state(state), None)
                }
            },
            // TODO => vérifier que le contrôleur Go fait aussi ça
            _ => (error_state(state), None),
        }
    }
}

pub fn handle_after_computing_desired_replicas(
    vhpa: &VHorizontalPodAutoscaler,
    resp_o: Option<Response<VoidEResp>>,
    state: VHorizontalPodAutoscalerReconcileState,
    desired_replicas: i32,
) -> (res: (VHorizontalPodAutoscalerReconcileState, Option<Request<VoidEReq>>))
    requires
        vhpa@.well_formed(),
    ensures
        (res.0@, res.1.deep_view()) == model_reconciler::handle_after_computing_desired_replicas(
            vhpa@,
            resp_o.deep_view(),
            state@,
            desired_replicas as int,
        ),
{
    log_info(&["VHPA reconcile step: Scales with diff=", desired_replicas.to_string().as_str()]);
    if state.nb_retry >= 4 {
        return (error_state(state), None);
    }
    let target = vhpa.spec().scale_target_ref();
    let namespace = vhpa.metadata().namespace().unwrap();

    match state.scale {
        Some(ref scale) => {
            let mut new_scale = scale.clone();
            let mut new_spec = match new_scale.spec() {
                Some(spec) => spec,
                _ => ScaleSpec::default(),
            };
            new_spec.set_replicas(desired_replicas);
            new_scale.set_spec(new_spec);
            match state.scaled_resource_api {
                Some(ref scaled_resource_api) => {
                    let req = KubeAPIRequest::UpdateScale(
                        KubeUpdateScaleRequest {
                            api_resource: scaled_resource_api.clone(),
                            name: target.name(),
                            namespace: namespace.clone(),
                            scale: new_scale,
                        },
                    );

                    let state_prime = VHorizontalPodAutoscalerReconcileState {
                        reconcile_step: VHorizontalPodAutoscalerReconcileStep::AfterAttemptingRetry(
                            desired_replicas,
                        ),
                        nb_retry: state.nb_retry + 1,
                        ..state
                    };
                    log_info(&["Sent update scale request"]);

                    // TODO => voir comment gérer retry (voir vdeployment)
                    return (state_prime, Some(Request::KRequest(req)));
                },
                _ => {
                    return (error_state(state), None);
                },
            }
        },
        _ => {
            return (error_state(state), None);
        },
    }
}

pub fn handle_after_attempting_retry(
    vhpa: &VHorizontalPodAutoscaler,
    resp_o: Option<Response<VoidEResp>>,
    state: VHorizontalPodAutoscalerReconcileState,
    desired_replicas: i32,
) -> (res: (VHorizontalPodAutoscalerReconcileState, Option<Request<VoidEReq>>))
    requires
        vhpa@.well_formed(),
    ensures
        (res.0@, res.1.deep_view()) == model_reconciler::handle_after_attempting_retry(
            vhpa@,
            resp_o.deep_view(),
            state@,
            desired_replicas as int,
        ),
{
    let namespace = vhpa.metadata().namespace().unwrap();

    log_info(&["VHPA reconcile step: AfterAttemptingRetry"]);
    if !is_some_k_update_scale_resp!(resp_o) {
        return (error_state(state), None);
    }
    let result = extract_some_k_update_scale_resp!(resp_o);
    if result.is_ok() {
        let state_prime = VHorizontalPodAutoscalerReconcileState {
            reconcile_step: VHorizontalPodAutoscalerReconcileStep::Done,
            ..state
        };
        return (state_prime, None);
    }
    if !matches!(result, Err(APIError::Conflict)) {
        return (error_state(state), None);
    }
    if state.nb_retry >= 4 {
        log_info(&["UpdateScale Conflict: max retries reached"]);
        return (error_state(state), None);
    }
    log_info(&["UpdateScale Conflict: refreshing scale"]);
    match state.scaled_resource_api {
        Some(ref scaled_resource_api) => {
            let req = KubeAPIRequest::GetScale(
                KubeGetScaleRequest {
                    api_resource: scaled_resource_api.clone(),
                    name: vhpa.spec().scale_target_ref().name(),
                    namespace: namespace.clone(),
                },
            );
            let state_prime = VHorizontalPodAutoscalerReconcileState {
                reconcile_step: VHorizontalPodAutoscalerReconcileStep::AfterRefreshingScale(
                    desired_replicas,
                ),
                ..state
            };
            return (state_prime, Some(Request::KRequest(req)));
        },
        _ => {
            return (error_state(state), None);
        },
    }
}

pub fn handle_after_refreshing_scale(
    vhpa: &VHorizontalPodAutoscaler,
    resp_o: Option<Response<VoidEResp>>,
    state: VHorizontalPodAutoscalerReconcileState,
    desired_replicas: i32,
) -> (res: (VHorizontalPodAutoscalerReconcileState, Option<Request<VoidEReq>>))
    requires
        vhpa@.well_formed(),
    ensures
        (res.0@, res.1.deep_view()) == model_reconciler::handle_after_refreshing_scale(
            vhpa@,
            resp_o.deep_view(),
            state@,
            desired_replicas as int,
        ),
{
    log_info(&["VHPA reconcile step: AfterRefreshingScale"]);
    if !(is_some_k_get_scale_resp!(resp_o) && extract_some_k_scale_resp_as_ref!(resp_o).is_ok()) {
        return (error_state(state), None);
    }
    let fresh_scale: Scale = extract_some_k_scale_resp!(resp_o).unwrap();
    let state_prime = VHorizontalPodAutoscalerReconcileState {
        reconcile_step: VHorizontalPodAutoscalerReconcileStep::AfterComputingDesiredReplicas(
            desired_replicas,
        ),
        scale: Some(fresh_scale),
        ..state
    };
    return (state_prime, None);
}

// TODO : à supprimer une fois toutes les étapes de reconcile_core écrites
pub fn temporary_state(state: VHorizontalPodAutoscalerReconcileState) -> (state_prime:
    VHorizontalPodAutoscalerReconcileState)
    ensures
        state_prime@ == model_reconciler::temporary_state(state@),
{
    VHorizontalPodAutoscalerReconcileState {
        reconcile_step: VHorizontalPodAutoscalerReconcileStep::Done,
        ..state
    }
}

pub fn error_state(state: VHorizontalPodAutoscalerReconcileState) -> (state_prime:
    VHorizontalPodAutoscalerReconcileState)
    ensures
        state_prime@ == model_reconciler::error_state(state@),
{
    VHorizontalPodAutoscalerReconcileState {
        reconcile_step: VHorizontalPodAutoscalerReconcileStep::Error,
        ..state
    }
}

} // verus!
