// Jest 27's jsdom environment lacks TextEncoder, which react-router requires
const { TextEncoder, TextDecoder } = require("util");

Object.assign(global, { TextEncoder, TextDecoder });
