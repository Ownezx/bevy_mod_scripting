//! Integration tests for the public, engine-independent dependency graph API.

use bevy_mod_scripting_dependency_tracking::DependencyGraph;
use std::collections::HashSet;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
struct Node {
    context: u8,
    source: u8,
}

fn node(source: u8) -> Node {
    Node { context: 1, source }
}

#[test]
fn finds_direct_importer() {
    let root = node(1);
    let library = node(2);
    let mut graph = DependencyGraph::default();

    graph.replace_dependencies(root, [library]);

    assert_eq!(graph.transitive_importers(&library), HashSet::from([root]));
}

#[test]
fn finds_transitive_importers() {
    // main -> rules -> math
    let main = node(1);
    let rules = node(2);
    let math = node(3);
    let mut graph = DependencyGraph::default();

    graph.replace_dependencies(main, [rules]);
    graph.replace_dependencies(rules, [math]);

    assert_eq!(
        graph.transitive_importers(&math),
        HashSet::from([main, rules])
    );
}

#[test]
fn finds_all_importers_without_duplicates() {
    // Two roots and an intermediate module import the same dependency.
    let shared = node(9);
    let importers = [node(1), node(2), node(3)];
    let mut graph = DependencyGraph::default();

    for importer in importers {
        graph.replace_dependencies(importer, [shared]);
    }

    assert_eq!(
        graph.transitive_importers(&shared),
        HashSet::from(importers)
    );
}

#[test]
fn replacing_dependencies_removes_stale_reverse_edges() {
    let main = node(1);
    let old_library = node(2);
    let new_library = node(3);
    let mut graph = DependencyGraph::default();

    graph.replace_dependencies(main, [old_library]);
    graph.replace_dependencies(main, [new_library]);

    assert!(graph.transitive_importers(&old_library).is_empty());
    assert_eq!(
        graph.transitive_importers(&new_library),
        HashSet::from([main])
    );
    assert_eq!(graph.dependencies_of(&main), HashSet::from([new_library]));
}

#[test]
fn replacing_with_empty_dependencies_clears_old_edges() {
    let main = node(1);
    let library = node(2);
    let mut graph = DependencyGraph::default();

    graph.replace_dependencies(main, [library]);
    graph.replace_dependencies(main, []);

    assert!(graph.dependencies_of(&main).is_empty());
    assert!(graph.transitive_importers(&library).is_empty());
}

#[test]
fn remove_node_cleans_incoming_and_outgoing_edges() {
    let main = node(1);
    let rules = node(2);
    let math = node(3);
    let mut graph = DependencyGraph::default();

    graph.replace_dependencies(main, [rules]);
    graph.replace_dependencies(rules, [math]);
    graph.remove_node(&rules);

    assert!(graph.transitive_importers(&rules).is_empty());
    assert!(graph.dependencies_of(&main).is_empty());
    assert!(graph.transitive_importers(&math).is_empty());
}

#[test]
fn remove_importer_preserves_other_importers() {
    let root_a = node(1);
    let root_b = node(2);
    let shared = node(3);
    let mut graph = DependencyGraph::default();

    graph.replace_dependencies(root_a, [shared]);
    graph.replace_dependencies(root_b, [shared]);
    graph.remove_importer(&root_a);

    assert_eq!(graph.transitive_importers(&shared), HashSet::from([root_b]));
}

#[test]
fn cycles_terminate_and_do_not_return_changed_node() {
    let a = node(1);
    let b = node(2);
    let c = node(3);
    let mut graph = DependencyGraph::default();

    graph.replace_dependencies(a, [b]);
    graph.replace_dependencies(b, [c]);
    graph.replace_dependencies(c, [a]);

    assert_eq!(graph.transitive_importers(&a), HashSet::from([b, c]));
}

#[test]
fn self_dependencies_are_ignored() {
    let main = node(1);
    let mut graph = DependencyGraph::default();

    graph.replace_dependencies(main, [main]);

    assert!(graph.dependencies_of(&main).is_empty());
    assert!(graph.transitive_importers(&main).is_empty());
}

#[test]
fn identical_source_paths_in_different_contexts_are_isolated() {
    let context_one_root = Node {
        context: 1,
        source: 1,
    };
    let context_one_library = Node {
        context: 1,
        source: 9,
    };
    let context_two_root = Node {
        context: 2,
        source: 1,
    };
    let context_two_library = Node {
        context: 2,
        source: 9,
    };
    let mut graph = DependencyGraph::default();

    graph.replace_dependencies(context_one_root, [context_one_library]);
    graph.replace_dependencies(context_two_root, [context_two_library]);

    assert_eq!(
        graph.transitive_importers(&context_one_library),
        HashSet::from([context_one_root])
    );
    assert_eq!(
        graph.transitive_importers(&context_two_library),
        HashSet::from([context_two_root])
    );
}
