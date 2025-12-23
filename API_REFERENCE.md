# Sec-Cam API Reference

**Version:** 1.1.0
**Base URL:**
- Native: `http://localhost:8080/api/v1`
- Docker: `http://localhost:4040/api/v1`

Quick reference for all available API endpoints.

---

## Health Check

| Method | Endpoint | Description |
|--------|----------|-------------|
| `GET` | `/health` | Check API server health status |

---

## Authentication

User authentication and authorization.

| Method | Endpoint | Description |
|--------|----------|-------------|
| `POST` | `/api/v1/auth/login` | Authenticate user and receive JWT token |

---

## Cameras

Camera configuration and status management.

| Method | Endpoint | Description |
|--------|----------|-------------|
| `GET` | `/api/v1/cameras` | List all cameras with status |
| `GET` | `/api/v1/cameras/:id` | Get specific camera configuration and status |
| `POST` | `/api/v1/cameras` | Create a new camera |
| `PUT` | `/api/v1/cameras/:id` | Update camera configuration |
| `DELETE` | `/api/v1/cameras/:id` | Delete a camera |
| `POST` | `/api/v1/cameras/:id/enable` | Enable a camera |
| `POST` | `/api/v1/cameras/:id/disable` | Disable a camera |

---

## Configuration

System configuration management.

| Method | Endpoint | Description |
|--------|----------|-------------|
| `GET` | `/api/v1/config` | Get complete system configuration |
| `GET` | `/api/v1/config/global` | Get global system settings |
| `PUT` | `/api/v1/config/global` | Update global system settings |
| `GET` | `/api/v1/config/storage` | Get storage configuration |
| `PUT` | `/api/v1/config/storage` | Update storage configuration |

---

## Recordings

Recording metadata and video streaming.

| Method | Endpoint | Description |
|--------|----------|-------------|
| `GET` | `/api/v1/recordings` | List recordings with filtering and pagination |
| `GET` | `/api/v1/recordings/:id` | Get recording metadata |
| `GET` | `/api/v1/recordings/:id/stream` | Stream recording video file (supports HTTP Range) |

---

## Exports

Video export job management.

| Method | Endpoint | Description |
|--------|----------|-------------|
| `POST` | `/api/v1/exports` | Create new export job |
| `GET` | `/api/v1/exports` | List export jobs with filtering and pagination |
| `GET` | `/api/v1/exports/:job_id` | Get export job status and details |
| `GET` | `/api/v1/exports/:job_id/download` | Download completed export file |
| `DELETE` | `/api/v1/exports/:job_id` | Cancel export job |

---

## Endpoint Count Summary

- **Health:** 1 endpoint
- **Authentication:** 1 endpoint
- **Cameras:** 7 endpoints
- **Configuration:** 5 endpoints
- **Recordings:** 3 endpoints
- **Exports:** 5 endpoints

**Total:** 22 endpoints

---

## Quick Access by HTTP Method

### GET (Read Operations)
- `/health`
- `/api/v1/cameras`
- `/api/v1/cameras/:id`
- `/api/v1/config`
- `/api/v1/config/global`
- `/api/v1/config/storage`
- `/api/v1/recordings`
- `/api/v1/recordings/:id`
- `/api/v1/recordings/:id/stream`
- `/api/v1/exports`
- `/api/v1/exports/:job_id`
- `/api/v1/exports/:job_id/download`

### POST (Create Operations)
- `/api/v1/auth/login`
- `/api/v1/cameras`
- `/api/v1/cameras/:id/enable`
- `/api/v1/cameras/:id/disable`
- `/api/v1/exports`

### PUT (Update Operations)
- `/api/v1/cameras/:id`
- `/api/v1/config/global`
- `/api/v1/config/storage`

### DELETE (Delete Operations)
- `/api/v1/cameras/:id`
- `/api/v1/exports/:job_id`

---

**Last Updated:** 2025-12-19
**Full Documentation:** See [API.md](./API.md)

**Authentication:** All endpoints except `/health` and `/api/v1/auth/login` require JWT authentication via `Authorization: Bearer <token>` header.
