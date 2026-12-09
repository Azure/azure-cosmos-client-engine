// Copyright (c) Microsoft Corporation.
// Licensed under the MIT License.

use std::collections::HashMap;

use serde::Deserialize;

/// Models the response returned by the Gateway when making a query plan request.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryPlan {
    /// The version of the query plan.
    pub partitioned_query_execution_info_version: usize,

    /// The query plan itself
    #[serde(default)]
    pub query_info: Option<QueryInfo>,

    /// The partition key ranges that this query references.
    ///
    /// These can be used by the pipeline to limit the partition key ranges that get queried.
    pub query_ranges: Vec<QueryRange>,

    /// Information about hybrid search queries, if applicable.
    pub hybrid_search_query_info: Option<HybridSearchQueryInfo>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HybridSearchQueryInfo {
    /// Provides the query to be used for global statistics gathering.
    pub global_statistics_query: String,

    /// Provides the individual component queries that make up the hybrid search query.
    pub component_query_infos: Vec<QueryInfo>,

    /// The weights assigned to each component query, if any.
    #[serde(default)]
    pub component_weights: Vec<f64>,

    /// The number of results to skip.
    pub skip: Option<u64>,

    /// The number of results to take.
    ///
    /// This should always be present, because hybrid search queries require a TOP clause.
    pub take: Option<u64>,

    /// Indicates if global statistics are required for this query.
    pub requires_global_statistics: bool,
}

/// The kind of DISTINCT tracking required by the query.
#[derive(Debug, Deserialize, Default, PartialEq, Eq)]
pub enum DistinctType {
    /// The query does not require deduplicating results.
    #[default]
    None,

    /// The query requires that order be considered when deduplicating results.
    Ordered,

    /// The query does not require that order be considered when deduplicating results.
    Unordered,
}

/// Models the query plan for a query.
#[derive(Debug, Deserialize, Default)]
#[serde(default)]
#[serde(rename_all = "camelCase")]
pub struct QueryInfo {
    /// Indicates if the query contains a DISTINCT clause
    pub distinct_type: DistinctType,

    /// If this value is `Some`, the value provided represents a limit to the number of results that should be returned.
    ///
    /// This represents the `TOP` clause.
    pub top: Option<u64>,

    /// If this value is `Some`, the value provided represents a number of results to skip before returning items.
    ///
    /// This represents the `OFFSET` clause (in an `OFFSET`/`LIMIT`).
    pub offset: Option<u64>,

    /// If this value is `Some`, the value provided represents a limit to the number of results that should be returned.
    ///
    /// This represents the `LIMIT` clause (in an `OFFSET`/`LIMIT`).
    pub limit: Option<u64>,

    /// Describes the sort orders used by `ORDER BY` clauses in the query.
    ///
    /// For example, for `SELECT * FROM c ORDER BY c.foo, c.bar DESC`, this would return:
    /// [`SortOrder::Ascending`], [`SortOrder::Descending`].
    pub order_by: Vec<SortOrder>,

    /// Describes the expressions used by `ORDER BY` clauses in the query.
    ///
    /// For example, for `SELECT * FROM c ORDER BY c.foo, c.bar DESC`, this would return:
    /// `c.foo` and `c.bar`.
    pub order_by_expressions: Vec<String>,

    /// Describes the expressions used by the `GROUP BY` clauses in the query.
    pub group_by_expressions: Vec<String>,

    pub group_by_aliases: Vec<String>,

    /// A list of the aggregates used in the `SELECT` portion of a `GROUP BY` query.
    pub aggregates: Vec<String>,

    pub group_by_alias_to_aggregate_type: HashMap<String, String>,

    /// If this string has a non-zero length, then it contains a rewritten form of the query that
    /// should be used to make the individual single-partition queries.
    pub rewritten_query: String,

    /// Indicates if the query contains a `SELECT VALUE` clause.
    pub has_select_value: bool,

    /// Indicates if the query contains a non-streaming `ORDER BY`.
    pub has_non_streaming_order_by: bool,
}

/// The sort order used by a particular `ORDER BY` expression.
#[derive(Debug, Deserialize, Clone, Copy, PartialEq, Eq)]
pub enum SortOrder {
    Ascending,
    Descending,
}

/// Describes a partition key range that is covered by the query.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueryRange {
    /// The minimum hashed partition key value covered by the query.
    pub min: String,

    /// The maximum hashed partition key value covered by the query.
    pub max: String,

    /// A boolean indicating if the minimum value is inclusive. If false, it's exclusive.
    pub is_min_inclusive: bool,

    /// A boolean indicating if the maximum value is inclusive. If false, it's exclusive.
    pub is_max_inclusive: bool,
}

impl QueryRange {
    /// Creates a new [`QueryRange`].
    pub fn new(
        min: impl Into<String>,
        max: impl Into<String>,
        is_min_inclusive: bool,
        is_max_inclusive: bool,
    ) -> Self {
        Self {
            min: min.into(),
            max: max.into(),
            is_min_inclusive,
            is_max_inclusive,
        }
    }
}
