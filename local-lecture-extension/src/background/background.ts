console.log("Initialized background script!");

chrome.runtime.onInstalled.addListener(() => {
  console.log("Installed background script!");
});

function connectToHost() {
  const hostName = 'com.panopto.downloader'
  const port = chrome.runtime.connectNative(hostName)
  console.log("success")
}

connectToHost()

