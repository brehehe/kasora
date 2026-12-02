use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct Business {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub business_type: String,
    pub industry: String,
    pub currency: String,
    pub timezone: String,
    pub logo_path: Option<String>,
    pub owner_id: i64,
    pub archived_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "owner_id")]
    pub owner: BelongsTo<User>,
}

#[factory(Business)]
pub struct BusinessFactory;

impl BusinessFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Business> {
        let name = fake.company();
        let slug = format!(
            "{}-{}",
            name.to_lowercase()
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
                .collect::<String>(),
            fake.number(1000..9999)
        );

        create!(Business {
            name,
            slug,
            business_type: "PT / CV".to_string(),
            industry: "Jasa Digital".to_string(),
            currency: "IDR".to_string(),
            timezone: "Asia/Jakarta".to_string(),
            owner_id: 1_i64,
        })
    }
}
