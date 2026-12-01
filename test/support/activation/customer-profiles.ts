/** Signed customer profiles for activation tests: an in-memory device keystore, a signing key and its trust roots. */
import { generateKeyPairSync, sign, type KeyObject } from "node:crypto";
import {
  CustomerActivationManager,
  CustomerProfileStore,
  type ActivationTrustRoots,
  type CustomerProfile,
  type FlattenedJws,
  type DeviceSecretStore,
} from "../../../src/activation/index.js";

export class MemorySecretStore implements DeviceSecretStore {
  readonly values = new Map<string, string>();
  failNextWrite = false;

  async read(profileName: string): Promise<string | undefined> {
    return this.values.get(profileName);
  }

  async write(profileName: string, value: string): Promise<void> {
    if (this.failNextWrite) {
      this.failNextWrite = false;
      throw new Error("credential storage failed");
    }
    this.values.set(profileName, value);
  }

  async remove(profileName: string): Promise<void> {
    this.values.delete(profileName);
  }
}

export interface ProfileFixture {
  activation: CustomerActivationManager;
  profileStore: CustomerProfileStore;
  secrets: MemorySecretStore;
  signingKey: KeyObject;
  trustRoots: ActivationTrustRoots;
}

/** An activation manager whose profiles live in `home`, with a fresh signing key its trust roots accept. */
export function profileFixture(home: string): ProfileFixture {
  const profileStore = new CustomerProfileStore(home);
  const secrets = new MemorySecretStore();
  const { privateKey, publicKey } = generateKeyPairSync("ed25519");
  const trustRoots: ActivationTrustRoots = {
    schemaVersion: 1,
    issuer: "https://activation.example.test",
    audience: "rerail-customer-profile",
    keys: [{ ...publicKey.export({ format: "jwk" }), kid: "activation-test-1" } as ActivationTrustRoots["keys"][number]],
  };
  return {
    activation: new CustomerActivationManager(profileStore, secrets),
    profileStore,
    secrets,
    signingKey: privateKey,
    trustRoots,
  };
}

/** Acme's profile for the device with `deviceKeyThumbprint`, valid from just before `now` for 30 days. */
export function customerProfile(deviceKeyThumbprint: string, sequence: number, now: Date): CustomerProfile {
  return {
    schemaVersion: 1,
    issuer: "https://activation.example.test",
    audience: "rerail-customer-profile",
    profileId: "profile-acme",
    sequence,
    customerId: "acme",
    deploymentId: "acme-us-prod",
    deviceId: "device-1",
    deviceKeyThumbprint,
    controlPlane: {
      url: "https://acme.rerail.test",
      audience: "rerail-acme",
    },
    policyTrust: {
      keyId: "acme-policy-1",
      algorithm: "Ed25519",
      publicKey: {
        kty: "OKP",
        crv: "Ed25519",
        x: "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
      },
    },
    entitlement: {
      features: ["local-policy-kernel", "automatic-updates"],
      automaticUpdates: true,
      updateChannel: sequence === 1 ? "latest" : "beta",
      offlineUntil: new Date(now.getTime() + 30 * 24 * 60 * 60 * 1000).toISOString(),
    },
    notBefore: new Date(now.getTime() - 60_000).toISOString(),
    expiresAt: new Date(now.getTime() + 30 * 24 * 60 * 60 * 1000).toISOString(),
  };
}

export function signProfile(value: CustomerProfile, signingKey: KeyObject): FlattenedJws {
  const protectedHeader = Buffer.from(JSON.stringify({
    alg: "EdDSA",
    kid: "activation-test-1",
    typ: "rerail-profile+jws",
  })).toString("base64url");
  const payload = Buffer.from(JSON.stringify(value)).toString("base64url");
  return {
    protected: protectedHeader,
    payload,
    signature: sign(null, Buffer.from(`${protectedHeader}.${payload}`, "ascii"), signingKey).toString("base64url"),
  };
}
