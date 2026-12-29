use dashmap::DashMap;

#[derive(Debug, Clone)]
pub struct ProductDim {
    pub name: String,
    pub standard_cost: f64,
    pub safety_stock_level: i32,
    pub current_stock: i32,
}

#[derive(Debug, Clone)]
pub struct TerritoryDim {
    pub name: String,
    pub region_group: String,
}

/// Caché concurrente en memoria (`DashMap`) para enriquecimiento sub-milisegundo.
pub struct DimensionCache {
    pub products: DashMap<i32, ProductDim>,
    pub territories: DashMap<i32, TerritoryDim>,
}

impl DimensionCache {
    /// Inicializa la caché con dimensiones maestras de AdventureWorks2025.
    pub fn with_default_seed() -> Self {
        let products = DashMap::new();
        let seed_products = [
            (776, "Mountain-100 Black, 42", 1898.09, 100, 120),
            (777, "Mountain-100 Black, 44", 1898.09, 100, 95),
            (778, "Mountain-100 Black, 48", 1898.09, 100, 140),
            (707, "Sport-100 Helmet, Red", 13.09, 500, 620),
            (708, "Sport-100 Helmet, Black", 13.09, 500, 480),
            (711, "Sport-100 Helmet, Blue", 13.09, 500, 530),
            (749, "Road-150 Red, 62", 2171.29, 100, 85),
            (750, "Road-150 Red, 44", 2171.29, 100, 110),
            (771, "Mountain-100 Silver, 38", 1912.15, 100, 105),
            (870, "Water Bottle - 30 oz.", 1.87, 1000, 1250),
        ];

        for (id, name, cost, safety, stock) in seed_products {
            products.insert(
                id,
                ProductDim {
                    name: name.to_string(),
                    standard_cost: cost,
                    safety_stock_level: safety,
                    current_stock: stock,
                },
            );
        }

        let territories = DashMap::new();
        let seed_territories = [
            (1, "Northwest", "North America"),
            (2, "Northeast", "North America"),
            (3, "Central", "North America"),
            (4, "Southwest", "North America"),
            (5, "Southeast", "North America"),
            (6, "Canada", "North America"),
            (7, "France", "Europe"),
            (8, "Germany", "Europe"),
            (9, "Australia", "Pacific"),
            (10, "United Kingdom", "Europe"),
        ];

        for (id, name, group) in seed_territories {
            territories.insert(
                id,
                TerritoryDim {
                    name: name.to_string(),
                    region_group: group.to_string(),
                },
            );
        }

        Self {
            products,
            territories,
        }
    }
}
