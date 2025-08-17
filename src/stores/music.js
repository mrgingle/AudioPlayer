import { defineStore } from 'pinia';
import { invoke, convertFileSrc } from '@tauri-apps/api/core';

export const useMusicStore = defineStore('music', {
  state: () => ({
    allTracks: [],
    playlist: [],
    currentTrack: null,
    currentTrackIndex: -1,
    isPlaying: false,
    audioPlayer: null, // Will hold the HTMLAudioElement
    currentTime: 0,
    duration: 0,
  }),

  getters: {
    formattedCurrentTime: (state) => state.formatDuration(state.currentTime),
    formattedDuration: (state) => state.formatDuration(state.duration),
  },

  actions: {
    setAudioPlayer(playerElement) {
      this.audioPlayer = playerElement;
      if (this.audioPlayer) {
        this.audioPlayer.addEventListener('ended', this.playNext);
        this.audioPlayer.addEventListener('timeupdate', () => {
          this.currentTime = this.audioPlayer.currentTime;
        });
        this.audioPlayer.addEventListener('loadedmetadata', () => {
          this.duration = this.audioPlayer.duration;
        });
      }
    },

    async fetchTracks() {
      try {
        const fetchedTracks = await invoke('get_tracks');
        this.allTracks = fetchedTracks;
        this.playlist = fetchedTracks; 
        console.log("Tracks fetched successfully:", this.allTracks);
      } catch (error) {
        console.error("Failed to fetch tracks:", error);
      }
    },

    playTrack(track, index) {
      if (!this.audioPlayer) {
        console.error("Audio player not set.");
        return;
      }
      const assetUrl = convertFileSrc(track.path);
      this.currentTrack = { ...track, assetUrl };
      this.currentTrackIndex = index;

      this.audioPlayer.pause();
      this.audioPlayer.src = assetUrl;
      this.isPlaying = true;

      // Use a one-time event listener to play when the file is ready
      const playWhenReady = () => {
        this.audioPlayer.play().catch(e => {
          if (e.name !== 'AbortError') {
            console.error("Audio play failed:", e);
          }
        });
        this.audioPlayer.removeEventListener('canplaythrough', playWhenReady);
      };
      this.audioPlayer.addEventListener('canplaythrough', playWhenReady);
    },

    togglePlayPause() {
      if (!this.currentTrack || !this.audioPlayer) return;
      if (this.isPlaying) {
        this.audioPlayer.pause();
      } else {
        this.audioPlayer.play().catch(e => console.error("Audio play failed:", e));
      }
      this.isPlaying = !this.isPlaying;
    },

    stop() {
      if (this.audioPlayer) {
        this.audioPlayer.pause();
        this.audioPlayer.currentTime = 0;
      }
      this.isPlaying = false;
      this.currentTrack = null;
      this.currentTrackIndex = -1;
      this.currentTime = 0;
      this.duration = 0;
    },

    playNext() {
      if (this.playlist.length === 0) return;
      let nextIndex = this.currentTrackIndex + 1;
      if (nextIndex >= this.playlist.length) {
        nextIndex = 0; // Loop to the beginning
      }
      this.playTrack(this.playlist[nextIndex], nextIndex);
    },

    playPrevious() {
      if (this.playlist.length === 0) return;
      let prevIndex = this.currentTrackIndex - 1;
      if (prevIndex < 0) {
        prevIndex = this.playlist.length - 1; // Loop to the end
      }

      this.playTrack(this.playlist[prevIndex], prevIndex);
    },

    addTrackToPlaylist(track) {
      this.playlist.push(track);
    },

    removeTrackFromPlaylist(index) {
      this.playlist.splice(index, 1);
      // Adjust currentTrackIndex if needed
      if (this.currentTrackIndex === index) {
        this.stop();
      } else if (this.currentTrackIndex > index) {
        this.currentTrackIndex--;
      }
    },

    reorderPlaylist(newPlaylist) {
      this.playlist = newPlaylist;
    },

    seek(time) {
      if (this.audioPlayer) {
        this.audioPlayer.currentTime = time;
      }
    },

    formatDuration(seconds) {
      if (isNaN(seconds) || seconds < 0) return '00:00';
      const minutes = Math.floor(seconds / 60);
      const remainingSeconds = Math.floor(seconds % 60);
      return `${String(minutes).padStart(2, '0')}:${String(remainingSeconds).padStart(2, '0')}`;
    },
  },
});
