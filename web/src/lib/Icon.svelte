<script lang="ts">
  const PATHS = {
    play: 'M8 5.5v13l11-6.5z',
    pause: 'M7 5h4v14H7zM13 5h4v14h-4z',
    next: 'M6 5.5v13l9-6.5zM16 5h2.5v14H16z',
    prev: 'M18 5.5v13l-9-6.5zM5.5 5H8v14H5.5z',
    reset: 'M12 5a7 7 0 1 1-6.6 4.7l1.9.6A5 5 0 1 0 12 7v3L7.5 6 12 2z',
    check: 'M9.5 16.2 5.3 12l-1.4 1.4 5.6 5.6 11-11-1.4-1.4z',
    close: 'M6.4 5 5 6.4 10.6 12 5 17.6 6.4 19l5.6-5.6 5.6 5.6 1.4-1.4-5.6-5.6L19 6.4 17.6 5 12 10.6z',
    expand: 'M4 4h6v2H6v4H4zM14 4h6v6h-2V6h-4zM4 14h2v4h4v2H4zM18 14h2v6h-6v-2h4z',
    collapse: 'M8 4h2v6H4V8h4zM14 4h2v4h4v2h-6zM4 14h6v6H8v-4H4zM14 14h6v2h-4v4h-2z',
    sound: 'M4 9v6h4l5 4V5L8 9zM16 8.5a5 5 0 0 1 0 7l-1.4-1.4a3 3 0 0 0 0-4.2zM18.4 6a8.5 8.5 0 0 1 0 12L17 16.6a6.5 6.5 0 0 0 0-9.2z',
    mute: 'M4 9v6h4l5 4V5L8 9zM16.3 9.3l1.4-1.4 2 2 2-2 1.4 1.4-2 2 2 2-1.4 1.4-2-2-2 2-1.4-1.4 2-2z',
    theme: 'M12 3a9 9 0 1 1 0 18 9 9 0 1 1 0-18zm0 2v14a7 7 0 0 0 0-14z',
    screen: 'M3 5h18v11H3zm2 2v7h14V7zM8 18h8v2H8z',
    trash: 'M9 3h6l1 2h4v2H4V5h4zM6 9h12l-1 12H7zm3 2v8h2v-8zm4 0v8h2v-8z',
    lock: 'M7 10V8a5 5 0 0 1 10 0v2h1v11H6V10zm2 0h6V8a3 3 0 0 0-6 0z',
    mic: 'M12 3a3 3 0 0 1 3 3v6a3 3 0 0 1-6 0V6a3 3 0 0 1 3-3zm-6 9h2a4 4 0 0 0 8 0h2a6 6 0 0 1-5 5.9V21h-2v-3.1A6 6 0 0 1 6 12z',
    grip: 'M9 5a1.5 1.5 0 1 1 0 3 1.5 1.5 0 0 1 0-3zm6 0a1.5 1.5 0 1 1 0 3 1.5 1.5 0 0 1 0-3zM9 10.5a1.5 1.5 0 1 1 0 3 1.5 1.5 0 0 1 0-3zm6 0a1.5 1.5 0 1 1 0 3 1.5 1.5 0 0 1 0-3zM9 16a1.5 1.5 0 1 1 0 3 1.5 1.5 0 0 1 0-3zm6 0a1.5 1.5 0 1 1 0 3 1.5 1.5 0 0 1 0-3z',
    swap: 'M7 4 3 8l4 4V9h11V7H7zM17 12v3H6v2h11v3l4-4z',
    coin: 'M12 3a9 9 0 1 1 0 18 9 9 0 1 1 0-18zm0 2a7 7 0 1 0 0 14 7 7 0 1 0 0-14zm0 2a5 5 0 1 1 0 10 5 5 0 1 1 0-10zm0 2a3 3 0 1 0 0 6 3 3 0 1 0 0-6z',
    users: 'M9 4a3.5 3.5 0 1 1 0 7 3.5 3.5 0 0 1 0-7zM2 19c0-3.3 3.1-6 7-6s7 2.7 7 6v1H2zM16.5 5a3 3 0 1 1 0 6 3 3 0 0 1 0-6zM17.6 13c2.6.4 4.4 2.5 4.4 5v2h-4v-1c0-2.4-1-4.5-2.6-5.9.7-.1 1.5-.1 2.2-.1z',
    key: 'M7.5 7a5 5 0 0 1 4.9 4H22v2h-2v3h-2v-3h-2v2h-2v-2h-1.6a5 5 0 1 1-4.9-6zm0 3a2 2 0 1 0 0 4 2 2 0 0 0 0-4z',
    copy: 'M8 3h11v13h-2V5H8zM4 7h11v14H4zm2 2v10h7V9z',
    qr: 'M3 3h8v8H3zm2 2v4h4V5zm1 1h2v2H6zM13 3h8v8h-8zm2 2v4h4V5zm1 1h2v2h-2zM3 13h8v8H3zm2 2v4h4v-4zm1 1h2v2H6zM13 13h2v2h-2zM17 13h4v2h-4zM13 17h4v4h-4zM19 17h2v4h-2z',
    plus: 'M11 5h2v6h6v2h-6v6h-2v-6H5v-2h6z',
    edit: 'M15.6 3.6 20.4 8.4 9 19.8 3 21l1.2-6zm0 2.8L6 16l-.4 2.4L8 18l9.6-9.6z',
  } as const

  let { name, size = 20 }: { name: keyof typeof PATHS; size?: number } = $props()
</script>

<svg width={size} height={size} viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
  <path d={PATHS[name]} fill-rule="evenodd" />
</svg>
