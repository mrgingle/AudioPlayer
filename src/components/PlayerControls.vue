
<script setup>
import { useMusicStore } from '../stores/music';
const musicStore = useMusicStore();

</script>

<template>
  <div class="player-controls">
    <div class="current-track-details">
      <img v-if="musicStore.currentTrack && musicStore.currentTrack.picture" :src="musicStore.currentTrack.picture" class="player-cover-art" />
      <div v-else class="player-cover-placeholder">
        <svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/></svg>
      </div>
      <div class="track-info" v-if="musicStore.currentTrack">
        <strong>{{ musicStore.currentTrack.title }}</strong>
        <span class="artist-name">{{ musicStore.currentTrack.artist.join(', ') }}</span>
      </div>
      <div class="track-info" v-else>
        <strong>No track playing</strong>
      </div>
    </div>
    <div class="player-progress-container">
      <span class="time-display">{{ musicStore.formattedCurrentTime }}</span>
      <input
        type="range"
        class="progress-bar"
        :value="musicStore.currentTime"
        :max="musicStore.duration"
        step="0.1"
        @input="musicStore.seek($event.target.value)"
        :disabled="!musicStore.currentTrack"
      />
      <span class="time-display">{{ musicStore.formattedDuration }}</span>
    </div>
    <div class="buttons">
      <button @click="musicStore.playPrevious" :disabled="!musicStore.currentTrack" class="player-btn">
        <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="19 20 9 12 19 4 19 20"/><line x1="5" y1="19" x2="5" y2="5"/></svg>
      </button>
      <button @click="musicStore.togglePlayPause" :disabled="!musicStore.currentTrack" class="player-btn">
        <svg v-if="!musicStore.isPlaying" xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="5 3 19 12 5 21 5 3"/></svg>
        <svg v-else xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="6" y="4" width="4" height="16"/><rect x="14" y="4" width="4" height="16"/></svg>
      </button>
      <button @click="musicStore.stop" :disabled="!musicStore.currentTrack" class="player-btn">
        <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="6" y="6" width="12" height="12"/></svg>
      </button>
      <button @click="musicStore.playNext" :disabled="!musicStore.currentTrack" class="player-btn">
        <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="5 4 15 12 5 20 5 4"/><line x1="19" y1="5" x2="19" y2="19"/></svg>
      </button>
    </div>
  </div>
</template>


<style scoped>
.player-controls {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 0.75rem 1rem;
  background-color: var(--bg-player);
  border-top: 1px solid #333;
  height: 100px; /* Fixed height for player */
}

.current-track-details {
    display: flex;
    align-items: center;
    gap: 1rem;
    flex-grow: 1;
}

.player-cover-art {
    width: 60px;
    height: 60px;
    object-fit: cover;
    border-radius: 4px;
}

.player-cover-placeholder {
    width: 60px;
    height: 60px;
    background-color: #333;
    border-radius: 4px;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--secondary-text);
}

.track-info {
    display: flex;
    flex-direction: column;
}

.track-info strong {
    font-size: 1.1rem;
}

.track-info .artist-name {
    font-size: 0.9rem;
    color: var(--secondary-text);
}

.buttons {
    display: flex;
    gap: 0.5rem;
}

.player-btn {
  background-color: transparent;
  border: none;
  color: var(--primary-text);
  padding: 0.5rem;
  border-radius: 50%;
  cursor: pointer;
  transition: background-color 0.2s ease;
  display: flex;
  align-items: center;
  justify-content: center;
}

.player-btn:hover {
  background-color: #3a3a3a;
}

.player-btn:disabled {
  color: #555;
  cursor: not-allowed;
}

.player-progress-container {
  display: flex;
  align-items: center;
  gap: 1rem;
  flex-grow: 2;
  margin: 0 1rem;
}

.progress-bar {
  flex-grow: 1;
  -webkit-appearance: none;
  appearance: none;
  height: 4px;
  background: #555;
  border-radius: 2px;
  outline: none;
  cursor: pointer;
}

.progress-bar::-webkit-slider-thumb {
  -webkit-appearance: none;
  appearance: none;
  width: 16px;
  height: 16px;
  background: var(--primary-color);
  border-radius: 50%;
  cursor: pointer;
}

.progress-bar::-moz-range-thumb {
  width: 16px;
  height: 16px;
  background: var(--primary-color);
  border-radius: 50%;
  cursor: pointer;
}

.time-display {
  font-size: 0.85rem;
  color: var(--secondary-text);
  min-width: 40px;
  text-align: center;
}
</style>