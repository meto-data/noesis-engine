#![forbid(unsafe_code)]

pub mod contract;
pub mod engine;
pub mod ingest;

pub use contract::{
    ImportReport, QuizError, QuizModule, QuizOption, QuizQuestion, QuizSection, QuizSectionGroup,
    QuizSimulationConfig,
};
pub use engine::{
    ExamSummary, SectionScore, SimulationExamResult, UserAnswer, build_simulation_exam,
    evaluate_answers, shuffle_options,
};
pub use ingest::{
    ModuleImportSpec, NormalizedBatch, SectionImportSpec, import_all_modules,
    import_module_from_spec, load_quiz_modules_dir, normalize_schema_a_json,
    normalize_schema_b_json,
};
