FROM node:26.15.1-alpine3.25 AS builder
RUN npm install --global yarn@1.22.22
COPY . .
RUN yarn install --frozen-lockfile
RUN yarn build

FROM caddy:2.11-alpine AS runtime
COPY --from=builder ./Caddyfile /etc/caddy/Caddyfile
COPY --from=builder ./build /usr/share/caddy
