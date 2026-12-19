const storeKey = "acceptCookies"

function acceptCookies(element) {
  localStorage.setItem(storeKey, true)
  renderCookieContent()
  // The button that had the focus is gone: go on from the video
  element.querySelector("iframe")?.focus()
}

function renderVideo(element) {
  const videoId = element.dataset.videoId
  if (localStorage.getItem(storeKey)) {
    element.innerHTML = video(videoId)
  } else {
    element.innerHTML = `
      <div class="require-cookies">
        This video is loaded from YouTube, which may store data on your device
        and receives your IP address.
        <button>Load the video</button>
        or watch it on
        <a href="https://www.youtube.com/watch?v=${videoId}" target="_blank">YouTube</a>.
      </div>`
    // Not as onclick, which the Content-Security-Policy blocks
    element.querySelector("button").addEventListener("click", () => acceptCookies(element))
  }
}

// Seconds to start the video from, as in the links to its movements that
// search engines show (?t=47).
function startTime() {
  const time = new URLSearchParams(location.search).get("t")
  return /^\d+$/.test(time) ? `?start=${time}` : ""
}

function video(id) {
    return `
      <iframe
        src="https://www.youtube-nocookie.com/embed/${id}${startTime()}"
        title="YouTube video player"
        frameborder="0"
        allow="accelerometer; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share"
        referrerpolicy="strict-origin-when-cross-origin"
        allowfullscreen
      ></iframe>`
  }

function renderCookieContent() {
  document.querySelectorAll(".video[data-video-id]").forEach(renderVideo)
}

renderCookieContent()
