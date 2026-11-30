//! The style sheet of the command dialog and the field groups.
//!
//! Pattern: none - only theme variables (constants, no behaviour); the dialog frame has its own sheet (`dialogs::STYLES`).

/// CSS of the groups and the fields of the command dialog: only theme variables.
pub const STYLES: &str = r"
.fs-ask-slot { display: flex; flex-direction: column; }
.fs-ask-body { display: flex; flex-direction: column; width: 100%; gap: var(--space-3); }
.fs-ask-group { display: flex; flex-direction: column; width: 100%; gap: var(--space-2); padding: var(--space-3); border-width: 1px; border-color: var(--border-secondary); border-radius: var(--radius-default); }
.fs-ask-group-title { color: var(--text-primary); font-size: var(--text-sm); font-weight: 600; }
.fs-ask-group-body { display: flex; flex-direction: column; width: 100%; gap: var(--space-3); }
.fs-ask-row-body { display: flex; flex-direction: row; flex-wrap: wrap; align-items: flex-start; width: 100%; gap: var(--space-3); }
.fs-ask-field { display: flex; flex-direction: column; width: 100%; gap: var(--space-1); }
.fs-ask-label { color: var(--text-primary); font-size: var(--text-sm); }
.fs-ask-hint { color: var(--text-secondary); font-size: var(--text-xs); }
.fs-ask-value { display: flex; flex-direction: row; align-items: center; width: 100%; gap: var(--space-2); }
.fs-ask-fixed { color: var(--text-secondary); font-size: var(--text-sm); }
.fs-ask-problem { color: var(--text-error); font-size: var(--text-xs); }
.fs-ask-locked .fs-ask-label { color: var(--text-secondary); }
.fs-ask-person { display: flex; flex-direction: row; align-items: center; justify-content: space-between; width: 100%; gap: var(--space-2); }
.fs-ask-person-name { color: var(--text-primary); font-size: var(--text-sm); }
";
