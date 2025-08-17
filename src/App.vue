<script setup>
import { ref, onMounted } from 'vue';
import { useMusicStore } from './stores/music';

import Playlist from './components/Playlist.vue';
import PlayerControls from './components/PlayerControls.vue';
import Library from './components/Library.vue';

const musicStore = useMusicStore();
const audioPlayer = ref(null); 

onMounted(() => {
  musicStore.fetchTracks();  
  musicStore.setAudioPlayer(audioPlayer.value);
});
</script>

<template>
  <div class="app-container">

    <div id="music-manager">
      <div id="library">
        <Library></Library>
      </div>
      <div id="playlist">
        <Playlist></Playlist>
      </div>
    </div>

    <PlayerControls></PlayerControls>

    <audio ref="audioPlayer" :src="musicStore.currentTrack ? musicStore.currentTrack.assetUrl : ''"></audio>
  </div>
</template>

<style>

body {
  margin: 0 !important;
  padding: 0;
  background-color: var(--bg-color);
  color: var(--primary-text);
}

:root {
  --bg-color: #1a1a1a;
  --primary-text: #e0e0e0;
  --secondary-text: #b3b3b3;
  --bg-header: #282828;
  --bg-player: #282828;
  --highlight-color: #1db954;
  --row-hover-bg: #2a2a2a;
  --now-playing-bg: #3a3a3a;

  --font-size-title : 10px;
  --font-size-subtitle : 8px;
}

</style>

<style scoped>


.app-container {
  display: flex;
  flex-direction: column;
  height: 100vh;
  background-color: var(--bg-color);
  color: var(--primary-text);
  font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;
  overflow: hidden;
}


.app-header {
  padding: 1rem;
  background-color: var(--bg-header);
}


#music-manager {
  display: flex;
  flex-direction: row;
  height: 100%;
  width : 100%;
  
}

#library {
  flex: 1;
  padding: 1rem;
  overflow-y: auto;
}

#playlist {
  
  padding: 10px;
  
}

.search-input {
  width: 100%;
  padding: 0.75rem;
  background-color: #333;
  border: 1px solid #444;
  border-radius: 8px;
  color: var(--primary-text);
  font-size: 1rem;
}

.player-controls {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 0.75rem 1rem;
  background-color: var(--bg-player);
  border-top: 1px solid #333;
  position: absolute;
  bottom: 0;
}

.current-track-details {
  display: flex;
  align-items: center;
  gap: 1rem;
}

.player-cover-art {
  width: 50px;
  height: 50px;
  object-fit: cover;
  border-radius: 4px;
}

.player-cover-placeholder {
  width: 50px;
  height: 50px;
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

.track-info .artist-name {
  font-size: 0.8rem;
  color: var(--secondary-text);
}

.player-controls .buttons button {
  background-color: transparent;
  border: 1px solid var(--secondary-text);
  color: var(--primary-text);
  padding: 0.5rem 1rem;
  margin: 0 0.5rem;
  border-radius: 20px;
  cursor: pointer;
  transition: all 0.2s ease;
}

.player-controls .buttons button:hover {
  background-color: var(--highlight-color);
  border-color: var(--highlight-color);
}
</style>
