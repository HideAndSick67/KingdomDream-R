//! Подсказки осмотра и «Начать разборку»: Content.Server/Construction/
//! ConstructionSystem.Guided.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! Показаны шаги инструмента и стопочного материала. Не перенесены подсказки
//! большинства условий и типов шагов, а также окно подробного чертежа.

use astrocore_ecs::EventWorldExt;
use astrocore_prototypes::Prototypes;
use bevy_ecs::{entity::Entity, world::World};

use crate::examine::{Examined, loc};
use crate::hands::Hands;
use crate::popups::{PopupType, PopupWorldExt};
use crate::tools::quality_name;
use crate::verbs::{GetVerbs, Verb, VerbKind};

use super::{Construction, Graph, StepKind, check_condition, graph, guided, machine_frame_examine};

fn deconstruction_target<'a>(graph: &Graph, construction: &'a Construction) -> Option<&'a str> {
    let target = construction.deconstruction_node.as_deref()?;
    let node = graph.nodes.get(&construction.node)?;
    if construction.target_node.as_deref() == Some(target) {
        return None;
    }
    guided::next_edge(graph, node, Some(target)).map(|_| target)
}

fn begin_deconstruction(world: &mut World, entity: Entity, user: Entity) {
    let target = world.get::<Construction>(entity).cloned().and_then(|state| {
        let graph = graph(world, &state.graph)?;
        deconstruction_target(&graph, &state).map(str::to_owned)
    });
    let key = if let Some(target) = target
        && let Some(mut state) = world.get_mut::<Construction>(entity)
    {
        state.target_node = Some(target);
        "deconstructible-verb-activate-text"
    } else {
        "deconstructible-verb-activate-no-target-text"
    };
    let message = loc(world, key, &[]);
    world.popup_entity_for(&message, user, user, PopupType::Small);
}

fn add_deconstruction(world: &mut World, entity: Entity, event: &mut GetVerbs) {
    if event.kind != VerbKind::Other || !event.can_interact || !event.can_access
        || world.get::<Hands>(event.user).is_none()
    {
        return;
    }
    let Some(state) = world.get::<Construction>(entity).cloned() else {
        return;
    };
    if !graph(world, &state.graph).is_some_and(|g| deconstruction_target(&g, &state).is_some()) {
        return;
    }
    let user = event.user;
    let mut verb = Verb::new(
        VerbKind::Other,
        loc(world, "deconstructible-verb-begin-deconstruct", &[]),
        move |world| begin_deconstruction(world, entity, user),
    );
    verb.icon = Some("Interface/hammer_scaled.svg.192dpi.png".into());
    event.verbs.push(verb);
}

fn add_instructions(world: &mut World, entity: Entity, event: &mut Examined) {
    let Some(state) = world.get::<Construction>(entity).cloned() else {
        return;
    };
    let Some(graph) = graph(world, &state.graph) else {
        return;
    };
    let Some(node) = graph.nodes.get(&state.node) else {
        return;
    };
    let target = state.target_node.as_deref()
        .or_else(|| machine_frame_examine::default_target(world, entity, &state));
    if let Some(target) = target {
        let header = if Some(target) == state.deconstruction_node.as_deref() {
            loc(world, "deconstruction-header-text", &[])
        } else {
            loc(world, "construction-component-to-create-header", &[("targetName", target.into())])
        };
        event.push_markup(header, 0);
    }
    let Some((edge, index)) = state.edge_index.map(|i| (i, state.step_index))
        .or_else(|| guided::next_edge(&graph, node, target).map(|i| (i, 0)))
        .and_then(|(i, step)| node.edges.get(i).map(|edge| (edge, step)))
    else {
        return;
    };
    let mut blocked = false;
    for condition in &edge.conditions {
        if !check_condition(world, entity, condition) {
            machine_frame_examine::show_condition(world, entity, condition, event);
            blocked = true;
        }
    }
    if blocked {
        return;
    }
    let Some(step) = edge.steps.get(index) else {
        return;
    };
    let prompt = match &step.kind {
        StepKind::Tool { tool, .. } => {
            let tool = quality_name(world, tool);
            loc(world, "construction-use-tool-entity", &[("toolName", tool.as_str().into())])
        }
        StepKind::Material { material, amount } => {
            let material = world.get_resource::<Prototypes>()
                .and_then(|p| p.resolved_node("stack", material))
                .and_then(|n| n.get("name"))
                .and_then(|n| n.as_str())
                .map_or_else(|| material.clone(), |name| loc(world, name, &[]));
            let amount = amount.to_string();
            loc(world, "construction-insert-material-entity", &[
                ("amount", amount.as_str().into()),
                ("materialName", material.as_str().into()),
            ])
        }
        _ => return,
    };
    event.push_markup(prompt, 0);
}

pub(super) fn install(world: &mut World) {
    world.subscribe::<Construction, GetVerbs>(add_deconstruction);
    world.subscribe::<Construction, Examined>(add_instructions);
}
