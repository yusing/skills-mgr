use std::{io, path::Path};

use brush_parser::ast;
use skills_mgr_shell::Builtins;

use super::{Conditions, is_project_predicate};
use crate::SkillsManager;

pub(super) fn evaluate(
    conditions: &mut Conditions,
    manager: &SkillsManager,
    expression: &str,
) -> io::Result<Option<bool>> {
    let allow_external = conditions.catalog;
    let cwd = std::path::absolute(&manager.project)?;
    let mut builtins = ProjectPredicates {
        initial_cwd: &cwd,
        conditions,
        manager,
        allow_external,
        local: None,
    };
    match skills_mgr_shell::evaluate(expression, &cwd, &manager.home, &mut builtins) {
        Ok(0) => Ok(Some(true)),
        Ok(1) => Ok(Some(false)),
        Ok(status) => Err(io::Error::other(format!("status {status}"))),
        Err(error) if !allow_external && error.kind() == io::ErrorKind::Unsupported => Ok(None),
        Err(error) => Err(error),
    }
}

struct ProjectPredicates<'a> {
    initial_cwd: &'a Path,
    conditions: &'a mut Conditions,
    manager: &'a SkillsManager,
    allow_external: bool,
    local: Option<(SkillsManager, Conditions)>,
}

impl ProjectPredicates<'_> {
    fn scope(&mut self, cwd: &Path) -> (&mut Conditions, &SkillsManager) {
        if cwd == self.initial_cwd {
            return (self.conditions, self.manager);
        }
        let (manager, conditions) = self.local.get_or_insert_with(|| {
            (
                SkillsManager {
                    strict: self.manager.strict,
                    authority: self.manager.authority.clone(),
                    ..SkillsManager::new(cwd, &self.manager.home, &self.manager.cache)
                },
                Conditions::default(),
            )
        });
        if manager.project != cwd {
            cwd.clone_into(&mut manager.project);
            *conditions = Conditions::default();
        }
        (conditions, manager)
    }
}

impl Builtins for ProjectPredicates<'_> {
    fn variable(&self, name: &str) -> Option<std::ffi::OsString> {
        match self.manager.authority.as_ref() {
            Some(authority) => authority.variable(name),
            None => std::env::var_os(name),
        }
    }

    fn check_read(&self, path: &Path) -> io::Result<()> {
        self.manager
            .authority
            .as_ref()
            .map_or(Ok(()), |authority| authority.check_read(path))
    }

    fn allow_external(&self) -> bool {
        self.allow_external
    }

    fn external(
        &self,
        cwd: &Path,
        executable: &Path,
        args: &[String],
        capture: bool,
    ) -> Option<io::Result<(i32, Vec<u8>)>> {
        self.manager
            .authority
            .as_ref()
            .map(|a| a.execute(cwd, executable, args, capture))
    }

    fn contains(&self, name: &str) -> bool {
        is_project_predicate(name)
    }

    fn run(&mut self, cwd: &Path, name: &str, args: &[String]) -> io::Result<i32> {
        let (conditions, manager) = self.scope(cwd);
        let args: Vec<_> = args.iter().map(String::as_str).collect();
        conditions
            .predicate(manager, name, &args)
            .map(|enabled| i32::from(!enabled))
    }

    fn pipeline(&mut self, cwd: &Path, pipeline: &ast::Pipeline) -> io::Result<Option<i32>> {
        let (conditions, manager) = self.scope(cwd);
        // Native predicates exchange no bytes. Check the whole pipeline before
        // evaluating any of them, and keep the last predicate's status.
        if conditions.pipeline(manager, pipeline, false)?.is_none() {
            return Ok(None);
        }
        conditions
            .pipeline(manager, pipeline, true)
            .map(|value| value.map(|enabled| i32::from(!enabled)))
    }
}
