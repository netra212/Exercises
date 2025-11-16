+++
title = "Day 25 - Deploy & HTTPS"
description = "Deploy Leptos applications to production with Docker, Nginx, SSL/TLS certificates, and HTTPS configuration."
+++

# Day 25 - Deploy & HTTPS

Learn to deploy fullstack Leptos applications to production with HTTPS, SSL certificates, Docker containerization, and reverse proxy configuration.

## Learning Objectives

- Deploy Rust/Leptos applications to cloud servers (Hetzner)
- Configure Docker for production deployments
- Set up Nginx as a reverse proxy
- Configure SSL/TLS certificates for HTTPS
- Use Cloudflare for DNS and SSL management
- Build optimized production binaries with musl
- Manage environment variables and secrets
- Implement production best practices

## Exercises

### Core Exercise
- **⭐-1-deploy-https** - Complete deployment example with Docker, Nginx, and HTTPS

## Key Deployment Steps

1. **Server Setup** - Provision cloud server and configure SSH
2. **Docker Setup** - Build production images with multi-stage builds
3. **Domain & DNS** - Configure domain with Cloudflare
4. **SSL/TLS** - Set up HTTPS with SSL certificates
5. **Nginx Configuration** - Reverse proxy with SSL termination
6. **Database** - PostgreSQL with Docker Compose
7. **Deployment** - Run and monitor production application

## Key Concepts

- **Docker**: Containerization for consistent deployments
- **Nginx**: Reverse proxy and static file serving
- **SSL/TLS**: HTTPS encryption and certificate management
- **Cloudflare**: DNS management and SSL proxy
- **musl**: Static linking for portable binaries
- **Environment Variables**: Configuration management for production
- **Docker Compose**: Multi-container orchestration
- **Production Best Practices**: Security, monitoring, and optimization