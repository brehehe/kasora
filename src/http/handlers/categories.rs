use laravel::auth::Authenticated;
use laravel::inertia::{self, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::actions::workspaces::{require_workspace_permission, resolve_workspace_context};
use crate::models::{Category, ChartOfAccount, User};

#[laravel::input]
#[validate(authenticated)]
pub struct CreateCategoryInput {
    #[validate(required, max_length(80))]
    name: String,
    #[validate(required)]
    kind: String,
    chart_of_account_id: i64,
    icon: Option<String>,
    color: Option<String>,
}

pub async fn index(user: Authenticated<User>, session: Session) -> laravel::Result<Response> {
    let Some(ctx) = resolve_workspace_context(&user, Some(&session)).await? else {
        return Ok(Redirect::to("/onboarding").into_response());
    };

    let categories = Category::query()
        .filter(Category::business_id.eq(ctx.active_business.id))
        .filter(Category::archived_at.is_null())
        .order_by(Category::kind.asc())
        .order_by(Category::name.asc())
        .get()
        .await?;

    let coas = ChartOfAccount::query()
        .filter(ChartOfAccount::business_id.eq(ctx.active_business.id))
        .filter(ChartOfAccount::archived_at.is_null())
        .order_by(ChartOfAccount::code.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "categories/Index",
        props! {
            categories => categories,
            coas => coas,
        },
    )
    .into_response())
}

pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(form): Valid<CreateCategoryInput>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "accounts.write").await?;

    if form.kind != "income" && form.kind != "expense" {
        return Err(laravel::abort(422));
    }

    let coa_valid = ChartOfAccount::query()
        .filter(ChartOfAccount::id.eq(form.chart_of_account_id))
        .filter(ChartOfAccount::business_id.eq(ctx.active_business.id))
        .exists()
        .await?;
    if !coa_valid {
        return Err(laravel::abort(422));
    }

    create!(Category {
        business_id: ctx.active_business.id,
        chart_of_account_id: form.chart_of_account_id,
        name: form.name,
        kind: form.kind,
        icon: form.icon.filter(|s| !s.is_empty()),
        color: form.color.filter(|s| !s.is_empty()),
        is_default: false,
    })
    .await?;

    Ok(Redirect::back().with("status", "Kategori berhasil ditambahkan."))
}

pub async fn destroy(
    user: Authenticated<User>,
    session: Session,
    Params(category_id): Params<i64>,
) -> laravel::Result<Redirect> {
    let ctx = require_workspace_permission(&user, &session, "accounts.write").await?;

    let mut category = Category::query()
        .filter(Category::id.eq(category_id))
        .filter(Category::business_id.eq(ctx.active_business.id))
        .first()
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    let now = laravel::now();
    update!(category { archived_at: Some(now) }).await?;

    Ok(Redirect::back().with("status", "Kategori berhasil diarsipkan."))
}
