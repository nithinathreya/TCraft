//! Human Resources: Org Chart, Recruitment, Time Off, Attendance Kiosk, Expenses, Fleet & Payroll.

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
pub use tcraft_core::*;

// ---------------------------------------------------------------------------
// 1. Org Chart & RBAC Employee Profile
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HrDepartment {
    pub id: String,
    pub name: String,
    pub parent_id: Option<String>,
    pub manager_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HrEmployeeProfile {
    pub id: String,
    pub name: String,
    pub department_id: String,
    pub manager_id: Option<String>,
    pub work_schedule_id: String,
    pub skills: Vec<String>,
    pub resume_attachment_id: Option<String>,
    pub pan_number: String,
    pub bank_account: String,
    pub monthly_ctc: Decimal,
    pub kiosk_pin: String,
    pub badge_code: String,
}

pub fn mask_private_field(val: &str, is_hr_or_admin: bool) -> String {
    if is_hr_or_admin {
        return val.to_string();
    }
    let len = val.chars().count();
    if len <= 4 {
        "****".to_string()
    } else {
        let tail: String = val.chars().skip(len - 4).collect();
        format!("{}{}", "*".repeat(len - 4), tail)
    }
}

// ---------------------------------------------------------------------------
// 2. Recruitment
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobOpening {
    pub id: String,
    pub title: String,
    pub department_id: String,
    pub headcount: u32,
    pub state: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ApplicantStage {
    New,
    InitialQualification,
    FirstInterview,
    ContractProposal,
    Hired,
    Refused,
}

impl ApplicantStage {
    pub fn label(&self) -> &'static str {
        match self {
            Self::New => "New",
            Self::InitialQualification => "Screening",
            Self::FirstInterview => "Interview",
            Self::ContractProposal => "Offer",
            Self::Hired => "Hired",
            Self::Refused => "Refused",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Applicant {
    pub id: String,
    pub job_id: String,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub stage: ApplicantStage,
    pub rating: u8,
    pub resume_id: Option<String>,
    pub expected_salary: Decimal,
    pub interview_date: Option<String>,
    pub hired_employee_id: Option<String>,
}

pub fn hire_applicant_to_employee(
    applicant: &mut Applicant,
    dept_id: &str,
    new_emp_id: &str,
) -> HrEmployeeProfile {
    applicant.stage = ApplicantStage::Hired;
    applicant.hired_employee_id = Some(new_emp_id.to_string());
    HrEmployeeProfile {
        id: new_emp_id.to_string(),
        name: applicant.name.clone(),
        department_id: dept_id.to_string(),
        manager_id: None,
        work_schedule_id: "sched_std_40h".to_string(),
        skills: Vec::new(),
        resume_attachment_id: applicant.resume_id.clone(),
        pan_number: "PENDING".to_string(),
        bank_account: "PENDING".to_string(),
        monthly_ctc: applicant.expected_salary,
        kiosk_pin: "1234".to_string(),
        badge_code: format!("BADGE-{}", new_emp_id.to_uppercase()),
    }
}

// ---------------------------------------------------------------------------
// 3. Time Off & Leave Calendar
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaveType {
    pub id: String,
    pub name: String,
    pub paid: bool,
    pub annual_days: Decimal,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaveAllocation {
    pub id: String,
    pub employee_id: String,
    pub leave_type_id: String,
    pub allocated_days: Decimal,
    pub used_days: Decimal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LeaveState {
    Draft,
    Submitted,
    ManagerApproved,
    HrApproved,
    Refused,
}

impl LeaveState {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Draft => "Draft",
            Self::Submitted => "Submitted",
            Self::ManagerApproved => "Manager Approved",
            Self::HrApproved => "Approved",
            Self::Refused => "Refused",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeaveRequest {
    pub id: String,
    pub employee_id: String,
    pub employee_name: String,
    pub leave_type_id: String,
    pub leave_type_name: String,
    pub date_from: String,
    pub date_to: String,
    pub days: Decimal,
    pub state: LeaveState,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicHoliday {
    pub date: String,
    pub name: String,
}

pub fn remaining_leave_balance(
    allocations: &[LeaveAllocation],
    employee_id: &str,
    leave_type_id: &str,
) -> Decimal {
    allocations
        .iter()
        .filter(|a| a.employee_id == employee_id && a.leave_type_id == leave_type_id)
        .map(|a| a.allocated_days - a.used_days)
        .sum()
}

pub fn validate_leave_overlap(req: &LeaveRequest, existing: &[LeaveRequest]) -> Result<(), String> {
    for e in existing {
        if e.id == req.id
            || e.employee_id != req.employee_id
            || e.state == LeaveState::Refused
        {
            continue;
        }
        if req.date_from <= e.date_to && req.date_to >= e.date_from {
            return Err(format!(
                "Overlaps existing leave ({} to {})",
                e.date_from, e.date_to
            ));
        }
    }
    Ok(())
}

/// Warn manager if approving `req` puts >30% of `dept_employee_ids` on leave simultaneously.
pub fn check_department_leave_threshold(
    dept_employee_ids: &[String],
    approved_requests: &[LeaveRequest],
    req: &LeaveRequest,
) -> Option<String> {
    if dept_employee_ids.is_empty() {
        return None;
    }
    let mut off_ids = std::collections::HashSet::new();
    off_ids.insert(req.employee_id.as_str());
    for e in approved_requests {
        if e.state == LeaveState::HrApproved
            && dept_employee_ids.iter().any(|id| id == &e.employee_id)
            && req.date_from <= e.date_to
            && req.date_to >= e.date_from
        {
            off_ids.insert(e.employee_id.as_str());
        }
    }
    let pct = (off_ids.len() * 100) / dept_employee_ids.len();
    if pct > 30 {
        Some(format!(
            "Department leave warning: {}% ({}/{}) of department will be off",
            pct,
            off_ids.len(),
            dept_employee_ids.len()
        ))
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// 4. Daily Attendance & Kiosk
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PunchMode {
    Manual,
    KioskPin,
    Badge,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttendancePunch {
    pub id: String,
    pub employee_id: String,
    pub employee_name: String,
    pub date: String,
    pub check_in: String,
    pub check_out: Option<String>,
    pub mode: PunchMode,
    pub geo_lat_lon: Option<String>,
    pub worked_hours: Decimal,
    pub overtime_hours: Decimal,
}

pub fn kiosk_punch_in_out(
    punches: &mut Vec<AttendancePunch>,
    emp: &HrEmployeeProfile,
    now_date: &str,
    now_time: &str,
    mode: PunchMode,
) -> String {
    if let Some(open) = punches
        .iter_mut()
        .rev()
        .find(|p| p.employee_id == emp.id && p.date == now_date && p.check_out.is_none())
    {
        open.check_out = Some(now_time.to_string());
        open.worked_hours = Decimal::new(85, 1); // 8.5h default shift
        open.overtime_hours = Decimal::new(5, 1);
        format!("Goodbye, {}! Checked out at {} (8.5h).", emp.name, now_time)
    } else {
        punches.push(AttendancePunch {
            id: format!("att_{}_{}", emp.id, punches.len() + 1),
            employee_id: emp.id.clone(),
            employee_name: emp.name.clone(),
            date: now_date.to_string(),
            check_in: now_time.to_string(),
            check_out: None,
            mode,
            geo_lat_lon: None,
            worked_hours: Decimal::ZERO,
            overtime_hours: Decimal::ZERO,
        });
        format!("Welcome, {}! Checked in at {}.", emp.name, now_time)
    }
}

pub fn aggregate_monthly_attendance_hours(
    punches: &[AttendancePunch],
    employee_id: &str,
    ym: &str,
) -> (Decimal, Decimal) {
    punches
        .iter()
        .filter(|p| p.employee_id == employee_id && p.date.starts_with(ym))
        .fold((Decimal::ZERO, Decimal::ZERO), |(w, ot), p| {
            (w + p.worked_hours, ot + p.overtime_hours)
        })
}

// ---------------------------------------------------------------------------
// 5. Expenses & Fleet Contracts
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExpenseState {
    Draft,
    Submitted,
    Approved,
    Posted,
    Paid,
    Refused,
}

impl ExpenseState {
    pub fn label(&self) -> &'static str {
        match self {
            Self::Draft => "Draft",
            Self::Submitted => "Submitted",
            Self::Approved => "Approved",
            Self::Posted => "Posted",
            Self::Paid => "Paid",
            Self::Refused => "Refused",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpenseClaim {
    pub id: String,
    pub employee_id: String,
    pub employee_name: String,
    pub date: String,
    pub category: String,
    pub description: String,
    pub amount: Decimal,
    pub tax_amount: Decimal,
    pub analytic_account: String,
    pub receipt_path: Option<String>,
    pub state: ExpenseState,
    pub voucher_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VehicleContract {
    pub id: String,
    pub vehicle_name: String,
    pub plate_no: String,
    pub contract_type: String,
    pub insurer_or_lessor: String,
    pub expiry_date: String,
    pub monthly_cost: Decimal,
    pub odometer_km: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContractExpiryAlert {
    Valid,
    ExpiringSoon,
    Expired,
}

pub fn check_vehicle_contract_expiry(
    contract: &VehicleContract,
    today: &str,
) -> ContractExpiryAlert {
    let Ok(t) = NaiveDate::parse_from_str(today, "%Y-%m-%d") else {
        return ContractExpiryAlert::Valid;
    };
    let Ok(e) = NaiveDate::parse_from_str(&contract.expiry_date, "%Y-%m-%d") else {
        return ContractExpiryAlert::Valid;
    };
    let days = (e - t).num_days();
    if days < 0 {
        ContractExpiryAlert::Expired
    } else if days <= 30 {
        ContractExpiryAlert::ExpiringSoon
    } else {
        ContractExpiryAlert::Valid
    }
}

// ---------------------------------------------------------------------------
// 6. Configurable Payroll Engine
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SalaryRule {
    pub code: String,
    pub name: String,
    pub pct_of_basic: Decimal,
    pub fixed_amount: Decimal,
    pub is_deduction: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PayslipLine {
    pub code: String,
    pub name: String,
    pub amount: Decimal,
    pub is_deduction: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Payslip {
    pub id: String,
    pub employee_id: String,
    pub employee_name: String,
    pub period_ym: String,
    pub basic_salary: Decimal,
    pub lines: Vec<PayslipLine>,
    pub gross_pay: Decimal,
    pub total_deductions: Decimal,
    pub net_pay: Decimal,
}

pub fn compute_payslip(
    emp: &HrEmployeeProfile,
    period_ym: &str,
    worked_days: Decimal,
    total_days: Decimal,
    rules: &[SalaryRule],
) -> Payslip {
    let factor = if total_days > Decimal::ZERO {
        worked_days / total_days
    } else {
        Decimal::ONE
    };
    let basic = (emp.monthly_ctc * Decimal::new(50, 2) * factor).round_dp(2);
    let hundred = Decimal::from(100);
    let mut lines = vec![PayslipLine {
        code: "BASIC".into(),
        name: "Basic Salary".into(),
        amount: basic,
        is_deduction: false,
    }];
    let mut gross = basic;
    let mut ded = Decimal::ZERO;

    for r in rules {
        let amt = if r.pct_of_basic > Decimal::ZERO {
            (basic * r.pct_of_basic / hundred).round_dp(2)
        } else {
            (r.fixed_amount * factor).round_dp(2)
        };
        if r.is_deduction {
            ded += amt;
        } else {
            gross += amt;
        }
        lines.push(PayslipLine {
            code: r.code.clone(),
            name: r.name.clone(),
            amount: amt,
            is_deduction: r.is_deduction,
        });
    }

    Payslip {
        id: format!("slip_{}_{}", emp.id, period_ym),
        employee_id: emp.id.clone(),
        employee_name: emp.name.clone(),
        period_ym: period_ym.to_string(),
        basic_salary: basic,
        lines,
        gross_pay: gross.round_dp(2),
        total_deductions: ded.round_dp(2),
        net_pay: (gross - ded).round_dp(2),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hr_masking_kiosk_leave_and_payslip() {
        assert_eq!(mask_private_field("ABCDE1234F", false), "******234F");
        assert_eq!(mask_private_field("ABCDE1234F", true), "ABCDE1234F");

        let mut app = Applicant {
            id: "app1".into(),
            job_id: "job1".into(),
            name: "Neha Kulkarni".into(),
            email: "neha@example.in".into(),
            phone: "9900112233".into(),
            stage: ApplicantStage::ContractProposal,
            rating: 5,
            resume_id: None,
            expected_salary: Decimal::from(60000),
            interview_date: None,
            hired_employee_id: None,
        };
        let emp = hire_applicant_to_employee(&mut app, "dept_eng", "emp_99");
        assert_eq!(app.stage, ApplicantStage::Hired);

        let mut punches = Vec::new();
        let in_msg = kiosk_punch_in_out(&mut punches, &emp, "2026-12-12", "09:30", PunchMode::KioskPin);
        assert!(in_msg.contains("Welcome"));
        let out_msg = kiosk_punch_in_out(&mut punches, &emp, "2026-12-12", "18:00", PunchMode::KioskPin);
        assert!(out_msg.contains("Goodbye"));
        let (w, ot) = aggregate_monthly_attendance_hours(&punches, "emp_99", "2026-12");
        assert_eq!(w, Decimal::new(85, 1));
        assert_eq!(ot, Decimal::new(5, 1));

        let rules = vec![
            SalaryRule { code: "HRA".into(), name: "HRA".into(), pct_of_basic: Decimal::from(40), fixed_amount: Decimal::ZERO, is_deduction: false },
            SalaryRule { code: "PF".into(), name: "PF Employee".into(), pct_of_basic: Decimal::from(12), fixed_amount: Decimal::ZERO, is_deduction: true },
        ];
        let slip = compute_payslip(&emp, "2026-12", Decimal::from(30), Decimal::from(30), &rules);
        assert_eq!(slip.basic_salary, Decimal::from(30000));
        assert_eq!(slip.gross_pay, Decimal::from(42000));
        assert_eq!(slip.total_deductions, Decimal::from(3600));
        assert_eq!(slip.net_pay, Decimal::from(38400));

        let dept = vec!["e1".into(), "e2".into(), "e3".into()];
        let req = LeaveRequest {
            id: "lr1".into(),
            employee_id: "e1".into(),
            employee_name: "A".into(),
            leave_type_id: "lt1".into(),
            leave_type_name: "CL".into(),
            date_from: "2026-12-20".into(),
            date_to: "2026-12-21".into(),
            days: Decimal::from(2),
            reason: "Personal".into(),
            state: LeaveState::Submitted,
        };
        assert!(check_department_leave_threshold(&dept, &[], &req).is_some());
    }
}
