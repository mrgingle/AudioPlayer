
<script setup>
import { computed, ref } from 'vue';
import { useMusicStore } from '../stores/music';

const musicStore = useMusicStore();

const searchQuery = ref('');
const selectedAlbum = ref(null);

const albums = computed(() => {
  const albumMap = new Map();

  musicStore.allTracks.forEach(track => {
    const key = `${track.album}`;
    if (!albumMap.has(key)) {
      albumMap.set(key, {
        albumTitle: track.album,
        artist: track.artist,
        cover: track.picture || null,
        tracks: [],
      });
    }
    albumMap.get(key).tracks.push(track);
  });

  return Array.from(albumMap.values()).sort((a, b) => {
    const albumCompare = a.albumTitle.localeCompare(b.albumTitle);
    if (albumCompare !== 0) return albumCompare;
    return a.artist.localeCompare(b.artist);
  });
});

const filteredAlbums = computed(() => {
  if (!searchQuery.value) {
    return albums.value;
  }
  const lowerCaseQuery = searchQuery.value.toLowerCase();
  return albums.value.filter(album => 
    album.albumTitle.toLowerCase().includes(lowerCaseQuery) ||
    album.artist.toLowerCase().includes(lowerCaseQuery)
  );
});

function addAlbumToPlaylist(album) {
  album.tracks.forEach(track => musicStore.addTrackToPlaylist(track));
}

</script>

<template>
  <div class="library-view">
    <header class="library-header">
      <input 
        type="text" 
        v-model="searchQuery" 
        placeholder="Search your library..."
        class="search-input"
      />
    </header>

    <div v-if="selectedAlbum" class="album-detail-view">
      <button @click="selectedAlbum = null" class="back-button">← Back to Albums</button>
      <div class="album-header">
        <img v-if="selectedAlbum.cover" :src="selectedAlbum.cover" alt="Album Cover" class="album-detail-cover"/>
        <div v-else class="album-detail-cover-placeholder">
          <svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/></svg>
        </div>
        <div class="album-info">
          <h3>{{ selectedAlbum.albumTitle }}</h3>
          <p>{{ selectedAlbum.artist.join(', ') }}</p>
          <button @click="addAlbumToPlaylist(selectedAlbum)" class="add-to-playlist-btn">Add Album to Playlist</button>
        </div>
      </div>

      <table class="track-list-table">
        <thead>
          <tr>
            <th class="cover-col"></th>
            <th>Title</th>
            <th>Artist</th>
            <th>Duration</th>
            <th>Format</th>
          </tr>
        </thead>
        <tbody>
          <tr 
            v-for="(track, index) in selectedAlbum.tracks" 
            :key="track.path"
            @click="musicStore.playTrack(track, index)"
            :class="{ 'now-playing': musicStore.currentTrack && musicStore.currentTrack.path === track.path }"
          >
            <td class="cover-cell">
              <img v-if="track.picture" :src="track.picture" alt="Cover" class="playlist-cover-art"/>
              <div v-else class="playlist-cover-placeholder">
                <svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/></svg>
              </div>
            </td>
            <td>{{ track.title }}</td>
            <td>{{ track.artist.join(', ') }}</td>
            <td>{{ musicStore.formatDuration(track.duration_secs) }}</td>
            <td>{{ track.file_type }}</td>
          </tr>
        </tbody>
      </table>
    </div>

    <div v-else class="album-grid">
      <div v-if="filteredAlbums.length === 0" class="empty-message">
        <p>No albums found. Make sure your music folder is correctly set and contains supported files.</p>
      </div>
      <div 
        v-for="album in filteredAlbums" 
        :key="album.albumTitle + album.artist"
        class="album-card"
        @click="selectedAlbum = album"
      >
        <img v-if="album.cover" :src="album.cover" alt="Album Cover" class="album-card-cover"/>
        <div v-else class="album-card-cover-placeholder">
          <svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/></svg>
        </div>
        <div class="album-card-info">
          <h4>{{ album.albumTitle }}</h4>
          <p>{{ album.artist.join(', ') }}</p>
        </div>
      </div>
    </div>
  </div>
</template>


<style scoped>
.library-view {
  background-color: var(--bg-color);
  padding: 1rem;
  border-right: 1px solid #333;
  flex: 2; /* 2/3 width */
  display: flex;
  flex-direction: column;
}

.library-header {
  margin-bottom: 1rem;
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

.album-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
  gap: 1rem;
  flex-grow: 1;
}

.album-card {
  background-color: #282828;
  border-radius: 8px;
  overflow: hidden;
  cursor: pointer;
  transition: transform 0.2s ease;
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  padding-bottom: 0.5rem;
}

.album-card:hover {
  transform: translateY(-5px);
}

.album-card-cover {
  width: 100%;
  height: 150px; /* Fixed height for covers */
  object-fit: cover;
}

.album-card-cover-placeholder {
  width: 100%;
  height: 150px;
  background-color: #3a3a3a;
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--secondary-text);
}

.album-card-info {
  padding: 0.5rem;
}

.album-card-info h4 {
  margin: 0;
  font-size: 1rem;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.album-card-info p {
  margin: 0;
  font-size: 0.8rem;
  color: var(--secondary-text);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.empty-message {
  grid-column: 1 / -1;
  text-align: center;
  color: var(--secondary-text);
  font-size: 1.2rem;
  display: flex;
  align-items: center;
  justify-content: center;
}

.album-detail-view {
  flex-grow: 1;
  display: flex;
  flex-direction: column;
}

.back-button {
  background: none;
  border: none;
  color: var(--primary-text);
  cursor: pointer;
  font-size: 1rem;
  margin-bottom: 1rem;
  align-self: flex-start;
}

.album-header {
  display: flex;
  align-items: center;
  gap: 1rem;
  margin-bottom: 1rem;
}

.album-detail-cover {
  width: 100px;
  height: 100px;
  object-fit: cover;
  border-radius: 4px;
}

.album-detail-cover-placeholder {
  width: 100px;
  height: 100px;
  background-color: #3a3a3a;
  border-radius: 4px;
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--secondary-text);
}

.album-info h3 {
  margin: 0;
  font-size: 1.5rem;
}

.album-info p {
  margin: 0;
  color: var(--secondary-text);
}

.add-to-playlist-btn {
  background-color: var(--highlight-color);
  color: white;
  border: none;
  padding: 0.5rem 1rem;
  border-radius: 20px;
  cursor: pointer;
  margin-top: 0.5rem;
}

.track-list-table {
  width: 100%;
  border-collapse: collapse;
  text-align: left;
}

.track-list-table th, .track-list-table td {
  padding: 0.5rem 1rem;
  border-bottom: 1px solid #2a2a2a;
  vertical-align: middle;
}

.track-list-table th.cover-col, .track-list-table td.cover-cell {
    width: 50px;
    padding-right: 0;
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

.track-list-table th {
  font-weight: 600;
  color: var(--secondary-text);
}

.track-list-table tbody tr {
  cursor: pointer;
  transition: background-color 0.2s ease;
}

.track-list-table tbody tr:hover {
  background-color: var(--row-hover-bg);
}

.track-list-table tbody tr.now-playing {
  background-color: var(--now-playing-bg);
  color: var(--highlight-color);
}
</style>