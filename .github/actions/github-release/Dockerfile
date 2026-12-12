FROM node:26.14.0-slim@sha256:978934d865338a577408d699044dc4a7adfad546af0114143d72c00589645247

COPY . /action
WORKDIR /action

RUN npm install --production

ENTRYPOINT ["node", "/action/main.js"]
