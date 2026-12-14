import { createHash } from "node:crypto";
import { describe, expect, it } from "vitest";
import { scrubSecrets, scrubValue } from "../../../src/engine/secret-scrub.js";

const hash = (secret: string): string => createHash("sha256").update(secret).digest("hex").slice(0, 6);
/**
 * A fake secret assembled from parts, so the literal never sits whole in this file: secret scanners (GitHub push
 * protection) refuse a push that holds anything shaped like a real key, fake or not.
 */
const fake = (...parts: string[]): string => parts.join("");
const WEBHOOK_PATH = fake("T0123ABCD/", "B0456EFGH/", "Zq8Lm2Vx9Rt4Kp7Wn1Xc5Ty3");
const WEBHOOK = fake("https://hooks.slack", ".com/services/", WEBHOOK_PATH);
const PGP_KEY = fake(
  "-----BEGIN PGP PRIVATE ", "KEY BLOCK-----\n\nlQOYBGZq8Lm2Vx9Rt4Kp7Wn1Xc5Ty3EAAQEAAQAL/0Zk9xQ2mP7vLw8s\n=Zq8L\n",
  "-----END PGP PRIVATE KEY BLOCK-----",
);
/** An API token as Django REST framework issues one: 40 hex digits, shaped as a hash. */
const HEX_TOKEN = "9944b09199c62bcf9418ad846dd0e4bbdfc6ee4b";
const UUID_TOKEN = "3f2b8c1e-4d5a-4b6c-8e7f-9a0b1c2d3e4f";
const CURL = 'curl -d "{\\"password\\":\\"Zk9xQ2mP7vLw8s\\"}" https://api.example.com/login';
const CURL_SCRUBBED = 'curl -d "{\\"password\\":\\"[redacted:password]\\"}" https://api.example.com/login';

/** Each shape a secret is written in, and the text with it redacted. */
const REDACTED: ReadonlyArray<{ shape: string; text: string; scrubbed: string }> = [
  { shape: "JSON in a shell string", text: CURL, scrubbed: CURL_SCRUBBED },
  { shape: "JSON in a shell string, kept as JSON text", text: JSON.stringify({ command: CURL }), scrubbed: JSON.stringify({ command: CURL_SCRUBBED }) },
  { shape: "an escape in a double-quoted value", text: 'password="Zk9x\\nQ2mP7vLw8s"', scrubbed: 'password="[redacted:password]"' },
  {
    shape: "an escape in a double-quoted value, kept as JSON text",
    text: JSON.stringify({ content: 'password="Zk9x\\nQ2mP7vLw8s"' }),
    scrubbed: JSON.stringify({ content: 'password="[redacted:password]"' }),
  },
  { shape: "an escape in a single-quoted value", text: "api_key = 'Zk9x\\tQ2mP7vLw8s'", scrubbed: "api_key = '[redacted:api-key]'" },
  { shape: "a number", text: "{ password: 918273645546372 }", scrubbed: "{ password: [redacted:password] }" },
  { shape: "a string of digits", text: '{"pin_secret": "111122223333"}', scrubbed: '{"pin_secret": "[redacted:secret]"}' },
  { shape: "a secret word before the key's last word", text: "SECRET_KEY_BASE=Zk9xQ2mP7vLw8sTr", scrubbed: "SECRET_KEY_BASE=[redacted:secret]" },
  { shape: "a token word before the key's last word", text: "export AUTH_TOKEN_PROD=Zk9xQ2mP7vLw8s", scrubbed: "export AUTH_TOKEN_PROD=[redacted:token]" },
  { shape: "a secret ID", text: "VAULT_SECRET_ID=Zk9xQ2mP7vLw8sTr", scrubbed: "VAULT_SECRET_ID=[redacted:secret]" },
  { shape: "a secret ID in YAML", text: "secret_id: Zk9xQ2mP7vLw8sTr", scrubbed: "secret_id: [redacted:secret]" },
  { shape: "a secret ID in JSON", text: '{"secret_id": "Zk9xQ2mP7vLw8sTr"}', scrubbed: '{"secret_id": "[redacted:secret]"}' },
  { shape: "a secret ID issued as a UUID", text: `VAULT_SECRET_ID=${UUID_TOKEN}`, scrubbed: "VAULT_SECRET_ID=[redacted:secret]" },
  { shape: "a secret ID issued as a UUID, in JSON", text: `{"secret_id": "${UUID_TOKEN}"}`, scrubbed: '{"secret_id": "[redacted:secret]"}' },
  { shape: "an Authorization Token", text: `Authorization: Token ${HEX_TOKEN}`, scrubbed: `Authorization: Token [redacted:authorization:${hash(HEX_TOKEN)}]` },
  {
    shape: "an Authorization header under another scheme",
    text: "curl -H 'Authorization: ApiKey Zk9xQ2mP7vLw8s' https://api",
    scrubbed: `curl -H 'Authorization: ApiKey [redacted:authorization:${hash("Zk9xQ2mP7vLw8s")}]' https://api`,
  },
  {
    shape: "an Authorization header with no scheme",
    text: '{"Authorization": "Zk9xQ2mP7vLw8sTr4Kp7"}',
    scrubbed: `{"Authorization": "[redacted:authorization:${hash("Zk9xQ2mP7vLw8sTr4Kp7")}]"}`,
  },
  {
    shape: "an Authorization header in escaped quotes",
    text: JSON.stringify({ command: 'curl -H "Authorization: Token Zk9xQ2mP7vLw8s" https://api' }),
    scrubbed: JSON.stringify({ command: `curl -H "Authorization: Token [redacted:authorization:${hash("Zk9xQ2mP7vLw8s")}]" https://api` }),
  },
  { shape: "a UUID Bearer token", text: `Authorization: Bearer ${UUID_TOKEN}`, scrubbed: `Authorization: Bearer [redacted:authorization:${hash(UUID_TOKEN)}]` },
  { shape: "a PGP private key block", text: `${PGP_KEY}\nnext line`, scrubbed: `[redacted:private-key:${hash(PGP_KEY)}]\nnext line` },
  {
    shape: "a Slack webhook URL",
    text: `SLACK_WEBHOOK_URL=${WEBHOOK}`,
    scrubbed: `SLACK_WEBHOOK_URL=https://hooks.slack.com/services/[redacted:slack-webhook:${hash(WEBHOOK_PATH)}]`,
  },
];

/** Text close to a shape above that holds no secret the rules claim. */
const KEPT: readonly string[] = [
  'passwordField: "Enter your password"',
  "tokenizer: Zk9xQ2mP7vLw8s",
  "const tokenizer = new Tokenizer(options);",
  "password_field: user_password_input",
  "TOKEN_REFRESH_INTERVAL=Zk9xQ2mP7vLw8s",
  "token_count: 1234",
  "max_tokens: 4096",
  "password: 12345678901",
  // A word after the secret-like term that names something about the secret, not the secret.
  "NEXTAUTH_URL=https://app.example.com",
  '"token_uri": "https://oauth2.googleapis.com/token"',
  "AUTH_TOKEN_ENDPOINT=https://login.example.com/oauth2/v2.0/token",
  "SECRET_NAME=prod-db-credentials-v2",
  "token_type: Zk9xQ2mP7vLw8sTr",
  "PASSWORD_FILE=/run/secrets/db_password",
  "API_KEY_ID=Zk9xQ2mP7vLw8s",
  "TOKEN_ID=Zk9xQ2mP7vLw8s",
  "SECRET_KEY_ID=Zk9xQ2mP7vLw8s",
  "TOKEN_TTL=918273645546372",
  'auth_host="auth.internal.example.com"',
  JSON.stringify({ command: 'export NEXTAUTH_URL="https://app.example.com/api/auth"' }),
  "Authorization: required for every request",
  "Authorization: Bearer ${GITHUB_TOKEN}",
  'headers:{Authorization:"Bearer "+t}',
  "-----BEGIN PGP PUBLIC KEY BLOCK-----\nmQENBGZq8Lm2Vx9Rt4Kp7Wn1\n-----END PGP PUBLIC KEY BLOCK-----",
  "See https://hooks.slack.com/services/ for the webhook setup",
  // An escaped value ends at a line break: this one would run from a closing quote across lines to the next string.
  JSON.stringify({ content: 'prompt("Enter password:")\nconst x = foo("bar")' }),
];

describe("scrubSecrets shapes", () => {
  it.each(REDACTED)("redacts $shape", ({ text, scrubbed }) => {
    expect(scrubSecrets(text)).toBe(scrubbed);
    expect(scrubSecrets(scrubbed)).toBe(scrubbed);
  });

  it.each(KEPT.map(text => ({ text })))("keeps $text", ({ text }) => {
    expect(scrubSecrets(text)).toBe(text);
  });
});

describe("scrubValue shapes", () => {
  it("redacts a number, a key's earlier secret word and an Authorization value as the text rules do", () => {
    expect(scrubValue({
      password: 918273645546372,
      api_token: 918273645546372n,
      AUTH_TOKEN_PROD: "Zk9xQ2mP7vLw8s",
      client_secret_id: UUID_TOKEN,
      headers: { Authorization: `Token ${HEX_TOKEN}` },
    })).toEqual({
      password: "[redacted:password]",
      api_token: "[redacted:token]",
      AUTH_TOKEN_PROD: "[redacted:token]",
      client_secret_id: "[redacted:secret]",
      headers: { Authorization: `Token [redacted:authorization:${hash(HEX_TOKEN)}]` },
    });
  });

  it("keeps short numbers, numbers under other keys and a scheme with no credential", () => {
    const clean = { token_count: 1234, max_tokens: 4096, password: 12, id: 918273645546372, token_ratio: Number.NaN, headers: { Authorization: "Bearer" } };
    expect(scrubValue(clean)).toBe(clean);
  });

  it("keeps a value under a key whose last word names something about the secret", () => {
    const clean = {
      NEXTAUTH_URL: "https://app.example.com",
      token_uri: "https://oauth2.googleapis.com/token",
      secret_name: "prod-db-credentials-v2",
      token_expiry: 1733212345678,
      api_key_id: "Zk9xQ2mP7vLw8s",
      // A UUID is an ID under any secret-like key but a secret ID one.
      session_token: UUID_TOKEN,
      TOKEN_ID: UUID_TOKEN,
      AUTH_TOKEN_ENDPOINT: "https://login.example.com/oauth2/v2.0/token",
    };
    expect(scrubValue(clean)).toBe(clean);
  });
});
