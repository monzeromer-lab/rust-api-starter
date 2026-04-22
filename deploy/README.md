# Deploy assets

Reference files for bare-metal and VPS deployments. Copy-and-adapt; each has
placeholder values that must be replaced before use.

## Contents

- `systemd/rust-api-starter.service` — systemd unit for a single-host install.
  Place at `/etc/systemd/system/rust-api-starter.service`, reload, enable.
- `nginx/api.conf` — TLS-terminating reverse proxy. Place at
  `/etc/nginx/sites-available/api.conf`, symlink into `sites-enabled/`,
  and run `sudo certbot --nginx -d api.example.com` for the certificate.

## Bare-metal install outline

```bash
# Build on the server (or copy a binary artifact)
git clone https://github.com/yourname/rust-api-starter.git /opt/rust-api-starter
cd /opt/rust-api-starter
cargo build --release --bin rust-api-starter
cp target/release/rust-api-starter /opt/rust-api-starter/

# Configure
cp .env.example .env
vi .env                    # set JWT_SECRET, DATABASE_URL

# User + permissions
sudo useradd --system --home /opt/rust-api-starter --shell /usr/sbin/nologin rust-api
sudo chown -R rust-api:rust-api /opt/rust-api-starter

# Install service
sudo cp deploy/systemd/rust-api-starter.service /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now rust-api-starter

# Reverse proxy
sudo cp deploy/nginx/api.conf /etc/nginx/sites-available/api.example.com
sudo ln -s /etc/nginx/sites-available/api.example.com /etc/nginx/sites-enabled/
sudo nginx -t && sudo systemctl reload nginx
sudo certbot --nginx -d api.example.com
```

See `docs/DEPLOYMENT.md` for Docker-based and PaaS-based alternatives.
