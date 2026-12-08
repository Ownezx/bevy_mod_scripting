//! Integration tests for native Lua `require` and cache invalidation semantics.
//!
//! These tests do not yet exercise BMS's Bevy `AssetEvent` -> reload-pipeline
//! adapter. They pin down the Lua behaviour that adapter must preserve.
#![cfg(feature = "lua54")]

use std::path::{Path, PathBuf};

use bevy_mod_scripting_lua::mlua::{Lua, Table};

fn fixture_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("dependent_reload")
}

fn set_module_path(
    lua: &Lua,
    first: &Path,
    fallback: Option<&Path>,
) -> bevy_mod_scripting_lua::mlua::Result<()> {
    let package: Table = lua.globals().get("package")?;
    let first = first.to_string_lossy().replace('\\', "/");
    let mut path = format!("{first}/?.lua;{first}/?/init.lua");

    if let Some(fallback) = fallback {
        let fallback = fallback.to_string_lossy().replace('\\', "/");
        path.push(';');
        path.push_str(&format!("{fallback}/?.lua;{fallback}/?/init.lua"));
    }

    package.set("path", path)?;
    Ok(())
}

#[test]
fn native_require_resolves_transitive_modules_and_uses_package_cache()
-> bevy_mod_scripting_lua::mlua::Result<()> {
    let lua = Lua::new();
    let fixtures = fixture_root();
    set_module_path(&lua, &fixtures, None)?;

    lua.load(
        r#"
        local first = require("shared.math")
        local second = require("shared.math")
        assert(rawequal(first, second), "native require should return the cached module")

        local main = require("main")
        assert(main.value == 10, "main -> rules -> math should resolve transitively")
        "#,
    )
    .exec()?;

    Ok(())
}

#[test]
fn invalidating_changed_module_and_transitive_importers_observes_new_code()
-> bevy_mod_scripting_lua::mlua::Result<()> {
    let lua = Lua::new();
    let fixtures = fixture_root();
    let updated = fixtures.join("updated");
    set_module_path(&lua, &fixtures, None)?;

    lua.load(
        r#"
        local main = require("main")
        assert(main.value == 10)
        "#,
    )
    .exec()?;

    // Prefer the changed module directory, but keep the original directory as
    // the source for unchanged root/importer modules.
    set_module_path(&lua, &updated, Some(&fixtures))?;
    lua.load(
        r#"
        package.loaded["main"] = nil
        package.loaded["gameplay.rules"] = nil
        package.loaded["shared.math"] = nil

        local reloaded = require("main")
        assert(reloaded.value == 15,
            "the root and its cached importer must be re-executed after math changes")
        "#,
    )
    .exec()?;

    Ok(())
}

#[test]
fn multiple_importers_observe_a_shared_module_update_after_cache_invalidation()
-> bevy_mod_scripting_lua::mlua::Result<()> {
    let lua = Lua::new();
    let fixtures = fixture_root();
    let updated = fixtures.join("updated");
    let multi = fixtures.join("multiple_importers");
    set_module_path(&lua, &multi, Some(&fixtures))?;

    lua.load(
        r#"
        local a = require("main_a")
        local b = require("main_b")
        assert(a.value == 10)
        assert(b.value == 15)
        "#,
    )
    .exec()?;

    set_module_path(&lua, &updated, Some(&multi))?;
    lua.load(
        r#"
        package.loaded["main_a"] = nil
        package.loaded["main_b"] = nil
        package.loaded["shared.math"] = nil

        local a = require("main_a")
        local b = require("main_b")
        assert(a.value == 15)
        assert(b.value == 20)
        "#,
    )
    .exec()?;

    Ok(())
}
