import { format } from "node:util";

// Fail on anything logged as a warning or error, such as a request with no mock
const messages = [];

for (const method of ["warn", "error"]) {
  const original = console[method].bind(console);

  console[method] = (...args) => {
    messages.push(format(...args));
    original(...args);
  };
}

const assertNothingLogged = () => {
  const logged = messages.splice(0);

  if (logged.length > 0) {
    throw new Error(`Unexpected console output:\n\n${logged.join("\n\n")}`);
  }
};

afterEach(assertNothingLogged);
afterAll(assertNothingLogged);
