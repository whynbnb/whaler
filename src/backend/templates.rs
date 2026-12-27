//! Curated one-click Compose application templates (app-store style).

#[derive(Clone, Copy, Debug)]
pub struct AppTemplate {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub category: &'static str,
    pub icon: &'static str,
    pub compose: &'static str,
}

pub fn app_templates() -> Vec<AppTemplate> {
    vec![
        AppTemplate {
            id: "nginx",
            name: "Nginx 静态站点",
            description: "轻量 Web 服务器与反向代理，默认映射 8080 → 80",
            category: "Web",
            icon: "globe",
            compose: r#"services:
  web:
    image: nginx:alpine
    container_name: whaler-nginx
    ports:
      - "8080:80"
    restart: unless-stopped
"#,
        },
        AppTemplate {
            id: "postgres",
            name: "PostgreSQL 16",
            description: "关系型数据库，持久化数据卷，默认映射 5432 → 5432",
            category: "数据库",
            icon: "database",
            compose: r#"services:
  db:
    image: postgres:16-alpine
    container_name: whaler-postgres
    environment:
      POSTGRES_PASSWORD: whaler
      POSTGRES_DB: app
    ports:
      - "5432:5432"
    volumes:
      - pgdata:/var/lib/postgresql/data
    restart: unless-stopped

volumes:
  pgdata:
"#,
        },
        AppTemplate {
            id: "mysql",
            name: "MySQL 8",
            description: "MySQL 数据库，默认 root 密码 whaler，映射 3306 → 3306",
            category: "数据库",
            icon: "database",
            compose: r#"services:
  db:
    image: mysql:8.4
    container_name: whaler-mysql
    environment:
      MYSQL_ROOT_PASSWORD: whaler
      MYSQL_DATABASE: app
    ports:
      - "3306:3306"
    volumes:
      - mysqldata:/var/lib/mysql
    restart: unless-stopped

volumes:
  mysqldata:
"#,
        },
        AppTemplate {
            id: "redis",
            name: "Redis 7",
            description: "内存键值数据库与缓存，默认映射 6379 → 6379",
            category: "数据库",
            icon: "zap",
            compose: r#"services:
  redis:
    image: redis:7-alpine
    container_name: whaler-redis
    ports:
      - "6379:6379"
    volumes:
      - redisdata:/data
    restart: unless-stopped

volumes:
  redisdata:
"#,
        },
        AppTemplate {
            id: "mongodb",
            name: "MongoDB 7",
            description: "文档数据库，默认用户名/密码 whaler，映射 27017 → 27017",
            category: "数据库",
            icon: "database",
            compose: r#"services:
  mongo:
    image: mongo:7
    container_name: whaler-mongodb
    environment:
      MONGO_INITDB_ROOT_USERNAME: whaler
      MONGO_INITDB_ROOT_PASSWORD: whaler
    ports:
      - "27017:27017"
    volumes:
      - mongodata:/data/db
    restart: unless-stopped

volumes:
  mongodata:
"#,
        },
        AppTemplate {
            id: "wordpress",
            name: "WordPress",
            description: "WordPress + MySQL 博客站点，默认映射 8080 → 80",
            category: "Web",
            icon: "layout-dashboard",
            compose: r#"services:
  db:
    image: mysql:8.4
    environment:
      MYSQL_ROOT_PASSWORD: whaler
      MYSQL_DATABASE: wordpress
      MYSQL_USER: wordpress
      MYSQL_PASSWORD: whaler
    volumes:
      - wpdb:/var/lib/mysql
    restart: unless-stopped

  wordpress:
    image: wordpress:latest
    depends_on:
      - db
    environment:
      WORDPRESS_DB_HOST: db
      WORDPRESS_DB_USER: wordpress
      WORDPRESS_DB_PASSWORD: whaler
      WORDPRESS_DB_NAME: wordpress
    ports:
      - "8080:80"
    volumes:
      - wpdata:/var/www/html
    restart: unless-stopped

volumes:
  wpdb:
  wpdata:
"#,
        },
        AppTemplate {
            id: "gitea",
            name: "Gitea",
            description: "自托管 Git 服务，Web 3000、SSH 2222",
            category: "开发",
            icon: "boxes",
            compose: r#"services:
  gitea:
    image: gitea/gitea:latest
    container_name: whaler-gitea
    environment:
      USER_UID: "1000"
      USER_GID: "1000"
    ports:
      - "3000:3000"
      - "2222:22"
    volumes:
      - giteadata:/data
    restart: unless-stopped

volumes:
  giteadata:
"#,
        },
        AppTemplate {
            id: "uptime-kuma",
            name: "Uptime Kuma",
            description: "自托管可用性监控，默认映射 3001 → 3001",
            category: "工具",
            icon: "activity",
            compose: r#"services:
  uptime-kuma:
    image: louislam/uptime-kuma:1
    container_name: whaler-uptime-kuma
    ports:
      - "3001:3001"
    volumes:
      - kumadata:/app/data
    restart: unless-stopped

volumes:
  kumadata:
"#,
        },
        AppTemplate {
            id: "portainer",
            name: "Portainer CE",
            description: "容器管理界面，映射 9443 与 8000，挂载 Docker 套接字",
            category: "工具",
            icon: "container",
            compose: r#"services:
  portainer:
    image: portainer/portainer-ce:latest
    container_name: whaler-portainer
    ports:
      - "9443:9443"
      - "8000:8000"
    volumes:
      - /var/run/docker.sock:/var/run/docker.sock
      - portainerdata:/data
    restart: unless-stopped

volumes:
  portainerdata:
"#,
        },
        AppTemplate {
            id: "filebrowser",
            name: "File Browser",
            description: "网页文件管理器，默认映射 8081 → 80",
            category: "工具",
            icon: "folder",
            compose: r#"services:
  filebrowser:
    image: filebrowser/filebrowser:latest
    container_name: whaler-filebrowser
    ports:
      - "8081:80"
    volumes:
      - fbdata:/srv
      - fbdb:/database.db
    restart: unless-stopped

volumes:
  fbdata:
  fbdb:
"#,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn templates_have_unique_ids_and_services() {
        let list = app_templates();
        let mut ids: Vec<&str> = list.iter().map(|t| t.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), list.len());
        for t in &list {
            assert!(t.compose.contains("services:"));
            assert!(portable_project_name(t.id), "invalid template id {}", t.id);
        }
    }

    fn portable_project_name(name: &str) -> bool {
        !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    }
}
