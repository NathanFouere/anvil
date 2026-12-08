use crate::kubernetes_api_objects::spec::prelude::*;
use crate::kubernetes_cluster::spec::{cluster::*, message::*};
use crate::vdeployment_controller::trusted::{liveness_theorem as vd_liveness, spec_types::*};
use crate::vhorizontalpodautoscaler::trusted::step::VHorizontalPodAutoscalerReconcileStepView;
use crate::vhorizontalpodautoscaler::{
    model::reconciler::*, proof::predicate::*, trusted::spec_types::*,
};
use verus_temporal_logic::defs::*;
use vstd::prelude::*;

verus! {

// ESR composition
pub open spec fn composed_vhpa_eventually_stable_reconciliation() -> TempPred<ClusterState> {
    tla_forall(composed_vhpa_eventually_stable_reconciliation_per_target())
}

pub open spec fn composed_vhpa_eventually_stable_reconciliation_per_target() -> spec_fn(
    VHorizontalPodAutoscalerView,
) -> TempPred<ClusterState> {
    |vhpa: VHorizontalPodAutoscalerView|
        always(lift_state(desired_state_is(vhpa))).leads_to(
            always(lift_state(composed_current_state_matches(vhpa))),
        )
}

pub open spec fn vhpa_eventually_stable_reconciliation_per_target(
    vhpa: VHorizontalPodAutoscalerView,
) -> TempPred<ClusterState> {
    always(lift_state(desired_state_is(vhpa))).leads_to(
        always(lift_state(current_state_matches(vhpa))),
    )
}

// Prédicat sur l'état du cluster reliant vhpa à ce qui est dans etcd
pub open spec fn desired_state_is(vhpa: VHorizontalPodAutoscalerView) -> StatePred<ClusterState> {
    |s: ClusterState|
        {
            &&& Cluster::desired_state_is(vhpa)(
                s,
            )
            // TODO => handle others scale targets
            &&& vhpa.spec.scale_target_ref.kind == "VDeployment"@
            &&& s.resources().contains_key(target_key(vhpa))
            &&& valid_targeted_obj_key(vhpa, s)(target_key(vhpa))
        }
}

pub open spec fn target_key(vhpa: VHorizontalPodAutoscalerView) -> ObjectRef {
    ObjectRef {
        kind: VDeploymentView::kind(),
        name: vhpa.spec.scale_target_ref.name,
        namespace: vhpa.metadata.namespace.unwrap(),
    }
}

// le deploiement existe dans etcd, son nombre de replica est inférieur au maximum du hpa, et supérieur au minimum
pub open spec fn current_state_matches(vhpa: VHorizontalPodAutoscalerView) -> StatePred<
    ClusterState,
> {
    |s: ClusterState|
        {
            let key = target_key(vhpa);
            let etcd_vd = VDeploymentView::unmarshal(s.resources()[key]).unwrap();
            let replicas = etcd_vd.spec.replicas.unwrap_or(1);
            &&& s.resources().contains_key(key)
            &&& VDeploymentView::unmarshal(s.resources()[key]).is_ok()
            &&& vhpa.spec.min_replicas.unwrap_or(1) <= replicas
            &&& replicas <= vhpa.spec.max_replicas
        }
}

pub open spec fn composed_current_state_matches(vhpa: VHorizontalPodAutoscalerView) -> StatePred<
    ClusterState,
> {
    |s: ClusterState|
        {
            &&& s.resources().values().filter(valid_target_pods(vhpa, s)).len()
                >= vhpa.spec.min_replicas.unwrap_or(1)
            &&& s.resources().values().filter(valid_target_pods(vhpa, s)).len()
                <= vhpa.spec.max_replicas
        }
}

pub open spec fn valid_target_pods(vhpa: VHorizontalPodAutoscalerView, s: ClusterState) -> spec_fn(
    DynamicObjectView,
) -> bool {
    |obj: DynamicObjectView|
        {
            let key = target_key(vhpa);
            let etcd_vd: VDeploymentView = VDeploymentView::unmarshal(s.resources()[key]).unwrap();
            &&& s.resources().contains_key(key)
            &&& VDeploymentView::unmarshal(s.resources()[key]).is_ok()
            &&& vd_liveness::valid_owned_pods(etcd_vd, s)(obj)
        }
}

pub open spec fn valid_targeted_obj_key(
    vhpa: VHorizontalPodAutoscalerView,
    s: ClusterState,
) -> spec_fn(ObjectRef) -> bool {
    |k: ObjectRef|
        {
            let obj = s.resources()[k];
            &&& obj.kind == VDeploymentView::kind()
            &&& VDeploymentView::unmarshal(obj) is Ok
            &&& valid_target_vd(VDeploymentView::unmarshal(obj).unwrap(), vhpa)
        }
}

pub open spec fn valid_target_vd(vd: VDeploymentView, vhpa: VHorizontalPodAutoscalerView) -> bool {
    &&& vd.metadata.name is Some
    &&& vd.metadata.namespace is Some
    &&& vd.metadata.namespace->0 == vhpa.metadata.namespace->0
    &&& vd.state_validation()
    &&& vd.metadata.deletion_timestamp is None
    &&& vhpa_targets_vd(
        vd,
        vhpa,
    ) 

}

pub open spec fn vhpa_targets_vd(vd: VDeploymentView, vhpa: VHorizontalPodAutoscalerView) -> bool {
    let target = vhpa.spec.scale_target_ref;
    &&& target.kind == "VDeployment"@
    &&& vd.object_ref() == ObjectRef {
        kind: VDeploymentView::kind(),
        name: target.name,  // https://kubernetes.io/docs/concepts/overview/working-with-objects/names/#names
        namespace:
            vhpa.metadata.namespace.unwrap(),  // TODO => trouver source confirmant que hpa ne gère que son namespace
    }
}

}
