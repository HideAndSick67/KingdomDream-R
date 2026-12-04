//! Маршрут до выбранного узла рецепта. Основа: Content.Server/Construction/
//! ConstructionSystem.Pathfinding.cs, KingdomDream @ bb84097c31a1bab3c6d1712fb9aab865ca1e56c4.
//! В Astrocore явный маршрут не даёт одинаковому инструменту выбрать другое ребро
//! (например разобрать ещё не законченную перевёрнутую лестницу вместо переворота).
//! Осмотр и выбор разборки подключаются отдельно в guided_interaction.

use super::{Graph, GraphNode};

pub(super) fn next_edge(graph: &Graph, node: &GraphNode, target: Option<&str>) -> Option<usize> {
    let path = graph.path(&node.name, target?)?;
    let next = path.get(1)?;
    node.edges.iter().position(|edge| edge.to.as_str() == next.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::construction::Edge;

    fn node(name: &str, edges: &[&str]) -> GraphNode {
        GraphNode {
            name: name.into(),
            entity: None,
            board_container: None,
            edges: edges
                .iter()
                .map(|to| Edge {
                    to: (*to).into(),
                    steps: Vec::new(),
                    conditions: Vec::new(),
                    completed: Vec::new(),
                })
                .collect(),
            actions: Vec::new(),
        }
    }

    #[test]
    fn reverse_recipe_keeps_the_flip_edge_separate_from_disassembly() {
        let graph = Graph {
            id: "CEConveyorLadder".into(),
            start: "start".into(),
            nodes: [
                node("start", &["normal"]),
                node("normal", &["start", "reverse"]),
                node("reverse", &["start", "normal"]),
            ]
            .into_iter()
            .map(|node| (node.name.clone(), node))
            .collect(),
        };
        let normal = &graph.nodes["normal"];
        assert_eq!(next_edge(&graph, &graph.nodes["start"], Some("reverse")), Some(0));
        assert_eq!(next_edge(&graph, normal, Some("reverse")), Some(1));
        assert_eq!(next_edge(&graph, normal, Some("start")), Some(0));
        assert_eq!(next_edge(&graph, normal, Some("normal")), None);
        assert_eq!(next_edge(&graph, normal, None), None);
    }
}
