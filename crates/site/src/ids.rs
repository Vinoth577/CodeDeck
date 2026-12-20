//! Every SkillRack JSF component id and page path.
//!
//! The site renames component ids occasionally; features import from here
//! instead of hardcoding strings so a rename touches one file.

/// Page paths (relative to the site host).
pub mod paths {
    pub const LOGIN: &str = "/j_security_check";
    pub const LOGIN_PAGE: &str = "/faces/ui/login.xhtml";
    pub const HOME: &str = "/faces/ui/profile.xhtml";
    pub const PROFILE: &str = "/faces/candidate/manageprofile.xhtml";
    pub const VIEW_EXPIRE: &str = "/viewexpire.xhtml";
    pub const TRACKS_HOME: &str = "/faces/candidate/trackshome.xhtml";
    pub const GROUP: &str = "/faces/candidate/codeprogramgroup.xhtml";
    pub const CODE_PROGRAM: &str = "/faces/candidate/codeprogram.xhtml";
    pub const TUTOR_PROGRAM: &str = "/faces/candidate/tutorprogram.xhtml";
    pub const TUTOR_SUMMARY: &str = "/faces/candidate/tutorprogramsummary.xhtml";
    pub const MCQ_REPORT: &str = "/faces/candidate/reportcenter.xhtml";
    pub const CODE_REPORT: &str = "/faces/candidate/codereportcenter.xhtml";
    pub const SCORE_ANALYSIS: &str = "/faces/candidate/scoreanalysis.xhtml";
    pub const TIME_ANALYSIS: &str = "/faces/candidate/timeanalysis.xhtml";
    pub const REPUTATION: &str = "/faces/ui/reputation.xhtml";
    pub const DAILY: &str = "/faces/candidate/dailychallenge.xhtml";
    pub const BOARD_CODE: &str = "/faces/candidate/leaderboardtest.xhtml?RT=codetest";
    pub const BOARD_MCQ: &str = "/faces/candidate/leaderboardmcq.xhtml?RT=CUMULATIVESCORE";
    pub const BOARD_DAILY_CHALLENGE: &str =
        "/faces/candidate/leaderboarddailychallenge.xhtml?RT=DAILYCHALLENGE";
    pub const BOARD_DAILY_TEST: &str =
        "/faces/candidate/leaderboarddailychallenge.xhtml?RT=DAILYTEST";
}

/// Form field names.
pub mod fields {
    pub const CAPTCHA: &str = "capval";
    pub const TXT_CODE: &str = "txtCode";
    pub const LANGS_INPUT: &str = "langs_input";
    pub const CUSTOM_TC_INPUT: &str = "customtc_input";
    pub const CUSTOM_TC: &str = "customtc";
}

/// JSF submit markers (`<form>_SUBMIT`).
pub mod forms {
    pub const CODE: &str = "code_SUBMIT";
    pub const PC_FORM: &str = "pcform_SUBMIT";
    pub const MCQ: &str = "exam_SUBMIT";
    pub const CODE_REPORT: &str = "j_id_3i_SUBMIT";
    pub const TIME_REPORT: &str = "report_SUBMIT";
    pub const MEDALS: &str = "repute_SUBMIT";
    pub const BOARD: &str = "status_SUBMIT";
}

/// Datatable ids.
pub mod tables {
    pub const BOARD: &str = "statustbl";
    pub const BOARD_DAILY: &str = "j_id_40:statustbl";
    pub const MEDALS: &str = "rptbl";
    pub const CODE_REPORT: &str = "tbl";
}

/// Time-analysis inputs and the show button.
pub mod time {
    pub const MINUTES_INPUT: &str = "report:j_id_3p_input";
    pub const SECONDS_INPUT: &str = "report:j_id_3w_input";
    pub const RECENT_INPUT: &str = "report:j_id_4a_input";
    pub const SHOW_BUTTON: &str = "report:j_id_4l";
}
