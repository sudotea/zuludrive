import { ApiError, onPasswordChangeRequired, onTwoFactorSetupRequired, setCsrfToken } from '$lib/api/client';
import {
	completeSecondFactor,
	createSession,
	needsSecondFactor,
	deleteSession,
	fetchSession,
	type SessionResponse,
	type UserProfile
} from '$lib/api/session';
import { completeSecondFactorWithPasskey, signInWithPasskey as requestPasskeySignIn } from '$lib/api/passkeys';
import { preferences } from './preferences.svelte';

class SessionStore {
	user = $state<UserProfile | null>(null);
	needsTwoFactorSetup = $state(false);
	needsPasswordChange = $state(false);
	passwordExpired = $state(false);

	constructor() {
		onTwoFactorSetupRequired(() => {
			this.needsTwoFactorSetup = true;
		});
		onPasswordChangeRequired(() => {
			this.needsPasswordChange = true;
		});
	}

	get isSignedIn(): boolean {
		return this.user !== null;
	}

	async load() {
		try {
			this.apply(await fetchSession());
		} catch (error) {
			if (error instanceof ApiError && error.status === 401) {
				this.clear();
				return;
			}
			throw error;
		}
	}

	apply(session: SessionResponse) {
		this.user = session.user;
		this.needsTwoFactorSetup = session.two_factor_setup_required;
		this.needsPasswordChange = session.password_change_required;
		this.passwordExpired = session.password_expired;
		setCsrfToken(session.csrf_token);
		preferences.loadForUser();
	}

	updateProfile(profile: UserProfile) {
		this.user = profile;
	}

	twoFactorEnabled() {
		if (this.user) {
			this.user = { ...this.user, two_factor_enabled: true };
		}
		this.needsTwoFactorSetup = false;
	}

	passwordChanged() {
		this.needsPasswordChange = false;
		this.passwordExpired = false;
	}

	twoFactorDisabled() {
		if (this.user) {
			this.user = { ...this.user, two_factor_enabled: false };
		}
	}

	clear() {
		this.user = null;
		this.needsTwoFactorSetup = false;
		this.needsPasswordChange = false;
		this.passwordExpired = false;
		setCsrfToken(null);
		preferences.signedOut();
	}

	async signIn(email: string, password: string): Promise<string | null> {
		const response = await createSession(email, password);
		if (needsSecondFactor(response)) {
			return response.challenge_token;
		}
		this.apply(response);
		return null;
	}

	async finishSignIn(challengeToken: string, code: string) {
		this.apply(await completeSecondFactor(challengeToken, code));
	}

	async signInWithPasskey() {
		this.apply(await requestPasskeySignIn());
	}

	async finishSignInWithPasskey(challengeToken: string) {
		this.apply(await completeSecondFactorWithPasskey(challengeToken));
	}

	async signOut() {
		try {
			await deleteSession();
		} finally {
			this.clear();
		}
	}
}

export const session = new SessionStore();
