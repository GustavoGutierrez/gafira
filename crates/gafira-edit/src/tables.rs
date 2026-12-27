//! `SetTables`: replaces the tables the charts are linked to (spec 177).

use std::sync::Arc;

use gafira_doc::msg::{CommandLabel, MessageKey};
use gafira_doc::{DataTable, DocMut};

use crate::{Applied, Command, CommandError, DirtySet, MergeKey};

/// Puts `tables` as the tables of the project. An update of the data is a
/// transaction of this and of the charts it changes, so it is one step.
#[derive(Clone, Debug)]
pub struct SetTables {
    tables: Vec<Arc<DataTable>>,
    old: Option<Vec<Arc<DataTable>>>,
}

impl SetTables {
    #[must_use]
    pub fn new(tables: Vec<Arc<DataTable>>) -> Self {
        Self { tables, old: None }
    }
}

impl Command for SetTables {
    fn label(&self) -> CommandLabel {
        MessageKey("edit.set_tables")
    }

    fn apply(&mut self, doc: &mut DocMut<'_>) -> Result<Applied, CommandError> {
        let old = doc.as_doc().tables().to_vec();
        if old == self.tables {
            self.old = Some(old);
            return Ok(Applied::Unchanged);
        }
        let mut ids = std::collections::BTreeSet::new();
        if self.tables.len() > DataTable::MAX_TABLES
            || !self.tables.iter().all(|t| t.is_valid() && ids.insert(t.id))
        {
            return Err(CommandError::InvalidValue("the tables are not valid"));
        }
        doc.set_tables(self.tables.clone());
        self.old = Some(old);
        Ok(Applied::Changed)
    }

    fn revert(&mut self, doc: &mut DocMut<'_>) -> Result<(), CommandError> {
        let old = self.old.clone().ok_or(CommandError::NotApplied)?;
        doc.set_tables(old);
        Ok(())
    }

    fn merge_key(&self) -> Option<MergeKey> {
        None
    }

    fn touches(&self) -> DirtySet {
        DirtySet::default()
    }
}
