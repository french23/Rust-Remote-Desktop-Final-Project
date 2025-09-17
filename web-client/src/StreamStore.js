let stream = null;
let dataChannel = null;

export function setStream(s, dc) {
  stream = s;
  dataChannel = dc;
}

export function setDataChannel(dc) {
  dataChannel = dc;
}

export function getStream() {
  return stream;
}

export function getDataChannel() {
  return dataChannel;
}
