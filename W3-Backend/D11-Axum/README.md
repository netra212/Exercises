+++
title = "Day 11 - Axum Web Framework"
description = "Build robust web applications using Axum, a modern and ergonomic web framework for Rust."
+++

# Day 11 - Axum Web Framework

Learn to build web applications with Axum, a web framework that leverages Rust's async ecosystem and type system for high-performance HTTP servers.

## Learning Objectives

- Understand Axum's routing system
- Create HTTP handlers and extractors
- Work with JSON request and response bodies
- Implement RESTful API endpoints
- Handle application state
- Use middleware for cross-cutting concerns
- Build structured backend applications

## Exercises

### Core Exercises
- **1_axum_backend_books** - Building a REST API for managing books
- **⭐1_axum_backend_books** - Enhanced books API with additional features
- **⭐__axum-backend-todos** - Complete TODO application backend

## Key Concepts

- **Routing**: Define URL paths and HTTP methods with `Router`
- **Handlers**: Async functions that process requests
- **Extractors**: Type-safe request data extraction (Json, Query, Path)
- **State**: Sharing application state across handlers
- **Response Types**: JSON serialization with `Json<T>`
- **Middleware**: Request/response processing pipeline
- **Tower Services**: Composable service abstraction
