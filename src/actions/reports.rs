use std::collections::BTreeMap;

use laravel::time::{ToSpan, civil::Date};
use serde::Serialize;

use crate::models::{Account, Budget, BudgetItem, Category, Transaction};

#[derive(Clone, Debug, Serialize)]
pub struct MonthlyFlowPoint {
    pub month: String,
    pub inflow_minor: i64,
    pub outflow_minor: i64,
    pub net_minor: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct CategoryBreakdownRow {
    pub category_id: i64,
    pub category_name: String,
    pub kind: String,
    pub total_minor: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct AccountSummaryRow {
    pub id: i64,
    pub name: String,
    pub account_type: String,
    pub currency: String,
    pub current_balance_minor: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct RecentTransactionRow {
    pub id: i64,
    pub reference: String,
    pub transaction_type: String,
    pub description: String,
    pub category_name: Option<String>,
    pub account_name: String,
    pub transaction_date: String,
    pub amount_minor: i64,
    pub currency: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct BudgetItemSummary {
    pub id: i64,
    pub category_id: i64,
    pub category_name: String,
    pub planned_amount_minor: i64,
    pub actual_spending_minor: i64,
    pub remaining_minor: i64,
    pub utilization_pct: i64,
    pub alert_level: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct BudgetSummary {
    pub id: i64,
    pub name: String,
    pub period_type: String,
    pub start_date: String,
    pub end_date: String,
    pub total_planned_minor: i64,
    pub total_actual_minor: i64,
    pub total_remaining_minor: i64,
    pub utilization_pct: i64,
    pub alert_level: String,
    pub items: Vec<BudgetItemSummary>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DashboardPayload {
    pub total_liquid_balance_minor: i64,
    pub total_inflow_minor: i64,
    pub total_outflow_minor: i64,
    pub net_cash_flow_minor: i64,
    pub prev_inflow_minor: i64,
    pub prev_outflow_minor: i64,
    pub monthly_series: Vec<MonthlyFlowPoint>,
    pub expense_breakdown: Vec<CategoryBreakdownRow>,
    pub income_breakdown: Vec<CategoryBreakdownRow>,
    pub account_balances: Vec<AccountSummaryRow>,
    pub recent_transactions: Vec<RecentTransactionRow>,
    pub budgets: Vec<BudgetSummary>,
}

fn utilization_and_alert(actual: i64, planned: i64) -> (i64, String) {
    if planned <= 0 {
        let level = if actual > 0 { "exceeded" } else { "normal" };
        return (0, level.to_string());
    }
    let pct = (actual.saturating_mul(100)) / planned;
    let level = if actual > planned {
        "exceeded"
    } else if pct >= 80 {
        "warning"
    } else {
        "normal"
    };
    (pct, level.to_string())
}

pub async fn build_budgets_summary(business_id: i64) -> laravel::Result<Vec<BudgetSummary>> {
    let budgets = Budget::query()
        .filter(Budget::business_id.eq(business_id))
        .filter(Budget::status.eq("active"))
        .order_by(Budget::start_date.desc())
        .get()
        .await?;

    if budgets.is_empty() {
        return Ok(Vec::new());
    }

    let categories = Category::query()
        .filter(Category::business_id.eq(business_id))
        .get()
        .await?;

    let posted_expenses = Transaction::query()
        .filter(Transaction::business_id.eq(business_id))
        .filter(Transaction::status.eq("posted"))
        .filter(Transaction::transaction_type.eq("expense"))
        .get()
        .await?;

    let mut result = Vec::with_capacity(budgets.len());
    for budget in budgets {
        let items = BudgetItem::query()
            .filter(BudgetItem::budget_id.eq(budget.id))
            .get()
            .await?;

        let mut item_rows = Vec::with_capacity(items.len());
        let mut total_planned = 0_i64;
        let mut total_actual = 0_i64;

        for item in items {
            let actual: i64 = posted_expenses
                .iter()
                .filter(|t| {
                    t.category_id == Some(item.category_id)
                        && t.transaction_date >= budget.start_date
                        && t.transaction_date <= budget.end_date
                })
                .map(|t| t.amount_minor)
                .sum();

            let cat_name = categories
                .iter()
                .find(|c| c.id == item.category_id)
                .map(|c| c.name.clone())
                .unwrap_or_else(|| "Kategori".to_string());

            let remaining = item.planned_amount_minor - actual;
            let (pct, alert) = utilization_and_alert(actual, item.planned_amount_minor);

            total_planned += item.planned_amount_minor;
            total_actual += actual;

            item_rows.push(BudgetItemSummary {
                id: item.id,
                category_id: item.category_id,
                category_name: cat_name,
                planned_amount_minor: item.planned_amount_minor,
                actual_spending_minor: actual,
                remaining_minor: remaining,
                utilization_pct: pct,
                alert_level: alert,
            });
        }

        let (total_pct, total_alert) = utilization_and_alert(total_actual, total_planned);
        result.push(BudgetSummary {
            id: budget.id,
            name: budget.name,
            period_type: budget.period_type,
            start_date: budget.start_date.to_string(),
            end_date: budget.end_date.to_string(),
            total_planned_minor: total_planned,
            total_actual_minor: total_actual,
            total_remaining_minor: total_planned - total_actual,
            utilization_pct: total_pct,
            alert_level: total_alert,
            items: item_rows,
        });
    }

    Ok(result)
}

pub async fn build_dashboard_and_report_data(
    business_id: i64,
    start_date: Option<Date>,
    end_date: Option<Date>,
    account_filter: Option<i64>,
    category_filter: Option<i64>,
) -> laravel::Result<DashboardPayload> {
    let accounts = Account::query()
        .filter(Account::business_id.eq(business_id))
        .filter(Account::status.eq("active"))
        .order_by(Account::current_balance_minor.desc())
        .get()
        .await?;

    let categories = Category::query()
        .filter(Category::business_id.eq(business_id))
        .get()
        .await?;

    let posted_txs = Transaction::query()
        .filter(Transaction::business_id.eq(business_id))
        .filter(Transaction::status.eq("posted"))
        .order_by(Transaction::transaction_date.desc())
        .order_by(Transaction::id.desc())
        .get()
        .await?;

    let total_liquid_balance_minor: i64 = accounts.iter().map(|a| a.current_balance_minor).sum();

    let in_range = |t: &Transaction| -> bool {
        if let Some(s) = start_date
            && t.transaction_date < s
        {
            return false;
        }
        if let Some(e) = end_date
            && t.transaction_date > e
        {
            return false;
        }
        if let Some(aid) = account_filter
            && t.account_id != aid
            && t.destination_account_id != Some(aid)
        {
            return false;
        }
        if let Some(cid) = category_filter
            && t.category_id != Some(cid)
        {
            return false;
        }
        true
    };

    let mut total_inflow_minor = 0_i64;
    let mut total_outflow_minor = 0_i64;
    let mut monthly_map: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    let mut expense_by_cat: BTreeMap<i64, i64> = BTreeMap::new();
    let mut income_by_cat: BTreeMap<i64, i64> = BTreeMap::new();

    for t in posted_txs.iter().filter(|t| in_range(t)) {
        let month_key = t.transaction_date.to_string()[..7].to_string();
        let entry = monthly_map.entry(month_key).or_insert((0, 0));

        match t.transaction_type.as_str() {
            "income" => {
                total_inflow_minor += t.amount_minor;
                entry.0 += t.amount_minor;
                if let Some(cid) = t.category_id {
                    *income_by_cat.entry(cid).or_insert(0) += t.amount_minor;
                }
            }
            "expense" => {
                total_outflow_minor += t.amount_minor;
                entry.1 += t.amount_minor;
                if let Some(cid) = t.category_id {
                    *expense_by_cat.entry(cid).or_insert(0) += t.amount_minor;
                }
            }
            // Transfers never count as income or expense
            _ => {}
        }
    }

    // Previous-period comparison when both start_date and end_date are provided
    let (prev_inflow_minor, prev_outflow_minor) = if let (Some(s), Some(e)) = (start_date, end_date) {
        let span_days = (s.until(e).map(|sp| sp.get_days()).unwrap_or(0) + 1).max(1);
        let prev_end = s.yesterday().unwrap_or(s);
        let prev_start = prev_end
            .checked_sub((span_days - 1).days())
            .unwrap_or(prev_end);

        let mut p_in = 0_i64;
        let mut p_out = 0_i64;
        for t in &posted_txs {
            if t.transaction_date >= prev_start && t.transaction_date <= prev_end {
                if t.transaction_type == "income" {
                    p_in += t.amount_minor;
                } else if t.transaction_type == "expense" {
                    p_out += t.amount_minor;
                }
            }
        }
        (p_in, p_out)
    } else {
        (0, 0)
    };

    let monthly_series = monthly_map
        .into_iter()
        .map(|(month, (inflow_minor, outflow_minor))| MonthlyFlowPoint {
            month,
            inflow_minor,
            outflow_minor,
            net_minor: inflow_minor - outflow_minor,
        })
        .collect();

    let to_breakdown = |map: BTreeMap<i64, i64>, kind: &str| -> Vec<CategoryBreakdownRow> {
        let mut rows: Vec<CategoryBreakdownRow> = map
            .into_iter()
            .map(|(cid, total_minor)| {
                let cname = categories
                    .iter()
                    .find(|c| c.id == cid)
                    .map(|c| c.name.clone())
                    .unwrap_or_else(|| "Lainnya".to_string());
                CategoryBreakdownRow {
                    category_id: cid,
                    category_name: cname,
                    kind: kind.to_string(),
                    total_minor,
                }
            })
            .collect();
        rows.sort_by(|a, b| b.total_minor.cmp(&a.total_minor));
        rows
    };

    let expense_breakdown = to_breakdown(expense_by_cat, "expense");
    let income_breakdown = to_breakdown(income_by_cat, "income");

    let account_balances = accounts
        .iter()
        .map(|a| AccountSummaryRow {
            id: a.id,
            name: a.name.clone(),
            account_type: a.account_type.clone(),
            currency: a.currency.clone(),
            current_balance_minor: a.current_balance_minor,
        })
        .collect();

    let recent_transactions = posted_txs
        .iter()
        .filter(|t| in_range(t))
        .take(8)
        .map(|t| RecentTransactionRow {
            id: t.id,
            reference: t.reference.clone(),
            transaction_type: t.transaction_type.clone(),
            description: t.description.clone(),
            category_name: t
                .category_id
                .and_then(|cid| categories.iter().find(|c| c.id == cid).map(|c| c.name.clone())),
            account_name: accounts
                .iter()
                .find(|a| a.id == t.account_id)
                .map(|a| a.name.clone())
                .unwrap_or_default(),
            transaction_date: t.transaction_date.to_string(),
            amount_minor: t.amount_minor,
            currency: t.currency.clone(),
        })
        .collect();

    let budgets = build_budgets_summary(business_id).await?;

    Ok(DashboardPayload {
        total_liquid_balance_minor,
        total_inflow_minor,
        total_outflow_minor,
        net_cash_flow_minor: total_inflow_minor - total_outflow_minor,
        prev_inflow_minor,
        prev_outflow_minor,
        monthly_series,
        expense_breakdown,
        income_breakdown,
        account_balances,
        recent_transactions,
        budgets,
    })
}
