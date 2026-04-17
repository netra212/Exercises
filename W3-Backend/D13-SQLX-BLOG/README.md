+++
title = "Day 13 - Building a Blog with SQLx"
description = "Create a full-featured blog application integrating Axum and SQLx for a complete backend solution."
+++

# Day 13 - Building a Blog with SQLx

Build a complete blog application that combines Axum web framework with SQLx database operations, implementing real-world features like posts, authors, and comments.

## Learning Objectives

- Design database schemas for blog applications
- Implement relationships between database entities
- Create RESTful endpoints for blog operations
- Handle complex queries with joins
- Implement pagination and filtering
- Manage user-generated content
- Structure a production-ready backend application

## Exercises

### Core Exercises
- **1-axum-sqlx-blog** - Complete blog backend with posts, authors, and database integration

### Bonus (Self-Study — no video)
- **2-axum-sqlx-stored-procedures** - Call PostgreSQL stored procedures from SQLx using `query_as!`

## Key Concepts

- **Entity Relationships**: One-to-many and many-to-many relationships
- **Foreign Keys**: Maintaining referential integrity
- **JOIN Queries**: Combining data from multiple tables
- **Pagination**: Limiting and offsetting query results
- **Filtering**: Dynamic WHERE clauses based on parameters
- **CRUD Operations**: Create, Read, Update, Delete for blog entities
- **Data Modeling**: Designing normalized database schemas
- **Stored Procedures**: Defining and calling PostgreSQL functions via `RETURNS TABLE` + `query_as!`
