//! Engine-independent dependency graph used to specify dependent reload rules.
//!
//! A graph instance must be scoped to one Lua VM/context. In production, node
//! keys should identify both the Lua context and the canonical module source.
//! This keeps two independent Lua VMs from causing each other's scripts to
//! reload merely because they import the same asset path.

use std::collections::{HashMap, HashSet, VecDeque};
use std::hash::Hash;

/// Tracks `importer -> dependency` edges and supports reverse transitive lookup.
///
/// This type deliberately knows nothing about Bevy, `mlua`, `ScriptAsset`, or
/// script attachments. An adapter at the Lua/reload boundary should observe
/// imports, resolve them to canonical source identities, and use the graph to
/// decide which root attachments are affected by a changed source.
#[derive(Debug)]
pub struct DependencyGraph<K> {
    dependencies: HashMap<K, HashSet<K>>,
    importers_by_dependency: HashMap<K, HashSet<K>>,
}

impl<K> Default for DependencyGraph<K> {
    fn default() -> Self {
        Self {
            dependencies: HashMap::new(),
            importers_by_dependency: HashMap::new(),
        }
    }
}

impl<K> DependencyGraph<K>
where
    K: Clone + Eq + Hash,
{
    /// Atomically replaces all dependencies recorded for `importer`.
    ///
    /// Replacing rather than only adding edges is important when a module
    /// changes its imports. Self-edges are ignored; multi-node cycles are
    /// supported by the traversal methods.
    pub fn replace_dependencies(
        &mut self,
        importer: K,
        dependencies: impl IntoIterator<Item = K>,
    ) {
        let next: HashSet<K> = dependencies
            .into_iter()
            .filter(|dependency| dependency != &importer)
            .collect();

        let previous = self.dependencies.remove(&importer).unwrap_or_default();

        for removed in previous.difference(&next) {
            let should_remove_bucket = self
                .importers_by_dependency
                .get_mut(removed)
                .map(|importers| {
                    importers.remove(&importer);
                    importers.is_empty()
                })
                .unwrap_or(false);

            if should_remove_bucket {
                self.importers_by_dependency.remove(removed);
            }
        }

        for added in next.difference(&previous) {
            self.importers_by_dependency
                .entry(added.clone())
                .or_default()
                .insert(importer.clone());
        }

        if !next.is_empty() {
            self.dependencies.insert(importer, next);
        }
    }

    /// Returns the direct dependencies recorded for `importer`.
    pub fn dependencies_of(&self, importer: &K) -> HashSet<K> {
        self.dependencies.get(importer).cloned().unwrap_or_default()
    }

    /// Returns all direct and transitive importers of `changed`.
    ///
    /// For `main -> rules -> math`, changing `math` returns both `rules` and
    /// `main`. Each node appears at most once, even if the graph contains a
    /// cycle or a diamond-shaped dependency structure.
    pub fn transitive_importers(&self, changed: &K) -> HashSet<K> {
        let mut visited = HashSet::from([changed.clone()]);
        let mut affected = HashSet::new();
        let mut pending = VecDeque::from([changed.clone()]);

        while let Some(dependency) = pending.pop_front() {
            if let Some(importers) = self.importers_by_dependency.get(&dependency) {
                for importer in importers {
                    if visited.insert(importer.clone()) {
                        affected.insert(importer.clone());
                        pending.push_back(importer.clone());
                    }
                }
            }
        }

        affected.remove(changed);
        affected
    }

    /// Removes a source as both an importer and a dependency target.
    ///
    /// Use this when a module/attachment is removed from a Lua context. Do not
    /// call it merely because the source changed: its importers still need to
    /// be discovered and reloaded.
    pub fn remove_node(&mut self, node: &K) {
        self.remove_importer(node);

        if let Some(importers) = self.importers_by_dependency.remove(node) {
            for importer in importers {
                let should_remove_bucket = self
                    .dependencies
                    .get_mut(&importer)
                    .map(|dependencies| {
                        dependencies.remove(node);
                        dependencies.is_empty()
                    })
                    .unwrap_or(false);

                if should_remove_bucket {
                    self.dependencies.remove(&importer);
                }
            }
        }
    }

    /// Removes the outgoing edges from `importer`, preserving incoming edges.
    pub fn remove_importer(&mut self, importer: &K) {
        if let Some(dependencies) = self.dependencies.remove(importer) {
            for dependency in dependencies {
                let should_remove_bucket = self
                    .importers_by_dependency
                    .get_mut(&dependency)
                    .map(|importers| {
                        importers.remove(importer);
                        importers.is_empty()
                    })
                    .unwrap_or(false);

                if should_remove_bucket {
                    self.importers_by_dependency.remove(&dependency);
                }
            }
        }
    }
}

