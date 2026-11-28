<script setup>
import { onMounted, onUnmounted, ref } from "vue";
import get_profile from "../../api/requests/get_profile.js";
import {
  fetchProfilePicture,
  removeProfilePicture,
  uploadProfilePicture,
} from "../../api/requests/pictures.js";

const selectedSetting = ref("profile");
const profile = ref(null);
const pictureUrl = ref("");
const busy = ref(false);
const errorMessage = ref("");


function fallbackColor(identity) {
  let hash = 0;
  for (const character of identity || "user") {
    hash = (hash * 31 + character.codePointAt(0)) | 0;
  }
  return `hsl(${Math.abs(hash) % 360} 58% 42%)`;
}

function revokePictureUrl() {
  if (pictureUrl.value) URL.revokeObjectURL(pictureUrl.value);
  pictureUrl.value = "";
}

async function refreshPicture() {
  revokePictureUrl();
  if (!profile.value?.avatar_key) return;
  try {
    pictureUrl.value = URL.createObjectURL(await fetchProfilePicture(profile.value.id, profile.value.avatar_v));
  } catch {
    errorMessage.value = "Could not load the profile picture.";
  }
}

async function loadProfile() {
  const response = await get_profile();
  if (response.raw.ok) {
    profile.value = response.body.user;
    await refreshPicture();
  }
}

async function uploadPicture(event) {
  const file = event.target.files?.[0];
  event.target.value = "";
  if (!file) return;
  busy.value = true;
  errorMessage.value = "";
  try {
    const response = await uploadProfilePicture(file);
    if (!response.raw.ok) throw new Error("Upload rejected");
    profile.value = { ...profile.value, ...response.body };
    await refreshPicture();
  } catch {
    errorMessage.value = "Could not upload the picture. Use a JPEG, PNG, or WebP image smaller than 5 MB.";
  } finally {
    busy.value = false;
  }
}

async function removePicture() {
  busy.value = true;
  errorMessage.value = "";
  try {
    const response = await removeProfilePicture();
    if (!response.raw.ok) throw new Error("Removal failed");
    profile.value.avatar_key = null;
    profile.value.avatar_v += 1;
    revokePictureUrl();
  } catch {
    errorMessage.value = "Could not remove the profile picture.";
  } finally {
    busy.value = false;
  }
}

onMounted(loadProfile);
onUnmounted(revokePictureUrl);
</script>

<template>
  <div class="app-background">
    <div class="settings-widget">
			<h1>Settings</h1>
			<div class="settings-container">
				<div class="side-bar">
					<label class="side-bar-option">
						<input
							type="radio"
							name="settings-panel"
							value="profile"
							v-model="selectedSetting"
						/>
						<span class="side-bar-label">Profile</span>
					</label>
					<label class="side-bar-option">
						<input
							type="radio"
							name="settings-panel"
							value="privacy"
							v-model="selectedSetting"
						/>
						<span class="side-bar-label">Privacy</span>
					</label>
					<label class="side-bar-option">
						<input
							type="radio"
							name="settings-panel"
							value="benjamin"
							v-model="selectedSetting"
						/>
						<span class="side-bar-label">Benjamin Netanyahu</span>
					</label>
					<label class="side-bar-option">
						<input
							type="radio"
							name="settings-panel"
							value="gilbert"
							v-model="selectedSetting"
						/>
						<span class="side-bar-label">gilbert.</span>
					</label>
					<label class="side-bar-option">
						<input
							type="radio"
							name="settings-panel"
							value="settings5"
							v-model="selectedSetting"
						/>
						<span class="side-bar-label">settings5</span>
					</label>
				</div>
				<template v-if="selectedSetting === 'benjamin'">
					<div class="main-settings">
						<h2>benjamins settings</h2>
						<div class="settings">
							<div>
								<input type="checkbox" name="setting1" /><label for="setting1">Setting1</label>
							</div>
							<div>
								<input type="checkbox" name="setting2" /><label for="setting2">Setting2</label>
							</div>
							<div>
								<input type="checkbox" name="setting3" /><label for="setting3">Setting3</label>
							</div>
							<div>
								<input type="checkbox" name="setting4" /><label for="setting4">Setting4</label>
							</div>
						</div>
					</div>
				</template>
				<template v-else-if="selectedSetting === 'profile'">
					<div class="main-settings profile-settings">
						<h2>Profile picture</h2>
						<div
							class="avatar-preview"
							:style="{ backgroundColor: fallbackColor(profile?.id) }"
							:aria-label="profile?.avatar_key ? 'Profile picture' : `Profile picture fallback for ${profile?.display_name || 'user'}`"
							role="img"
						>
							<img v-if="pictureUrl" :src="pictureUrl" alt="" />
							<span v-else>{{ Array.from(profile?.display_name || profile?.username || 'U')[0]?.toLocaleUpperCase() }}</span>
						</div>
						<label class="picture-upload">
							Upload picture
							<input type="file" accept="image/jpeg,image/png,image/webp" :disabled="busy" @change="uploadPicture" />
						</label>
						<button v-if="profile?.avatar_key" type="button" :disabled="busy" @click="removePicture">Remove picture</button>
						<p v-if="errorMessage" class="picture-error" role="alert">{{ errorMessage }}</p>
					</div>
				</template>
			</div>
		</div>
  </div>
</template>

<style scoped>
@import "../../assets/styles/general.css";
@import "../../assets/styles/root.css";
@import "../../assets/styles/utils/animations.css";

.settings-widget {
  background-color: var(--theme-gray);
  border-radius: var(--theme-round-edges);
  display: flex;
	flex-direction: column;
  align-items: center;
	animation: fadeIn 0.5s ease-in-out
}

.settings-container {
	display: flex;
}

.side-bar {
  border-right: solid 2px var(--theme-primary);
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: space-between;
  margin: 10px;
  padding: 10px;
}

.side-bar-option {
  display: flex;
  align-items: center;
  width: 100%;
  margin: 2px 0;
}

.side-bar-option input[type="radio"] {
  position: absolute;
  opacity: 0;
  pointer-events: none;
}

.side-bar-label {
  font-weight: bold;
  cursor: pointer;
  width: 100%;
  padding: 4px 8px;
  color: var(--theme-white);
  background-color: var(--theme-gray);
  border: 3px solid var(--theme-primary);
  border-radius: var(--theme-round-edges);
  text-align: center;
}

.side-bar-option input[type="radio"]:checked + .side-bar-label {
  background-color: var(--theme-primary);
  color: var(--theme-black);
}

.main-settings {
  padding: 10px;
  margin: 10px;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
	animation: slide 0.5s ease-in-out;
}

.settings label {
  color: var(--theme-white);
}

.settings div {
  display: flex;
  padding-bottom: 5px;
}

.settings input[type="checkbox"] {
  margin-right: 10px;
}

.profile-settings {
  gap: 12px;
  color: var(--theme-white);
}

.avatar-preview {
  display: grid;
  width: 120px;
  height: 120px;
  place-items: center;
  overflow: hidden;
  border-radius: 50%;
  color: white;
  font-size: 3rem;
  font-weight: 700;
}

.avatar-preview img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.picture-upload {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: 8px 12px;
  border: 2px solid var(--theme-primary);
  border-radius: var(--theme-round-edges);
  color: var(--theme-white);
  cursor: pointer;
}

.picture-upload input {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip: rect(0, 0, 0, 0);
}

.picture-error {
  color: #ffb4b4;
}

@media (max-width: 600px) {
  .settings-widget {
    width: calc(100% - 24px);
    min-height: 0;
    margin: 12px;
    padding: 8px;
    box-sizing: border-box;
  }

  .settings-container {
    width: 100%;
    flex-direction: column;
  }

  .side-bar {
    flex-direction: row;
    flex-wrap: wrap;
    justify-content: center;
    border-right: 0;
    border-bottom: 2px solid var(--theme-primary);
    margin: 8px;
    padding: 8px;
  }

  .side-bar-option {
    width: auto;
    min-height: 44px;
  }

  .side-bar-label {
    display: flex;
    min-height: 44px;
    align-items: center;
    justify-content: center;
  }
}

@keyframes slide {
	from {
		opacity: 0;
		transform: translateX(-40px);
	}

	to {
		opacity: 1;
		transform: translateX(0px);
	}
}
</style>
