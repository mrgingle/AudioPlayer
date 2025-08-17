<script setup>
import { useMusicStore } from '../stores/music';

const musicStore = useMusicStore();

</script>

<template>
    <div class="playlist-item" v-for="(track, index) in  musicStore.playlist" :key="track.path"
        @click="musicStore.playTrack(track, index)"
        :class="{ 'now-playing': musicStore.currentTrack && musicStore.currentTrack.path === track.path }">

        <div class="cover-cell">
            <img v-if="track.picture" :src="track.picture" alt="Cover" class="playlist-cover-art" />
            <div v-else class="playlist-cover-placeholder">
                <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none"
                    stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                    <path d="M9 18V5l12-2v13" />
                    <circle cx="6" cy="18" r="3" />
                    <circle cx="18" cy="16" r="3" />
                </svg>
            </div>
        </div>

        <div class="details">
            <h1>{{ track.title }}</h1>
            <h2>{{ track.album }}</h2>
            <h3>{{ track.artist.join(', ') }}</h3>
        </div>

        <div class="duration">
            <span class="duration-time">{{ musicStore.formatDuration(track.duration_secs) }}</span>
            <span class="file-type">{{ track.file_type }}</span>
        </div>

    </div>


</template>

<style scoped>
h1,
h2,
h3 {
    margin: 0;
    padding: 0;
    color: var(--primary-text);
}

h1 {
    font-size: var(--font-size-title);
}

h2 {
    font-size: var(--font-size-subtitle);
    color: var(--secondary-text);
}

h3 {
    font-size: var(--font-size-subtitle);
    color: var(--secondary-text);
}

.empty-playlist {
    display: flex;
    justify-content: center;
    align-items: center;
    height: 100%;
    color: var(--secondary-text);
    font-size: 1.2rem;
}

.details {
    flex: 1;
    padding: 0 10px;
}

.playlist-item {
    width: 100%;
    display: flex;
    flex-direction: row;
}

.playlist-cover-art {
    width: 40px;
    height: 40px;
    object-fit: cover;
    border-radius: 4px;
}

.playlist-cover-placeholder {
    width: 40px;
    height: 40px;
    background-color: #333;
    border-radius: 4px;
    display: flex;
    align-items: center;
    justify-content: center;
    color: var(--secondary-text);
}

.duration {
    display: flex;
    flex-direction: column;
    align-items: flex-end;
    justify-content: top;
    color: var(--secondary-text);
}

.duration-time {
    font-size: var(--font-size-title);
}

.file-type {
    font-size: var(--font-size-subtitle);
    color: var(--secondary-text);
}

</style>