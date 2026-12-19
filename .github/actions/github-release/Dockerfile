FROM node:26.15.0-slim@sha256:162e49f454d1aae9f0eaf79a79b81d26bb1adc3f0a8d696c1edeee2247bd5ca3

COPY . /action
WORKDIR /action

RUN npm install --production

ENTRYPOINT ["node", "/action/main.js"]
