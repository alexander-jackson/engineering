import { configureStore } from "@reduxjs/toolkit";
import { fireEvent, render, screen } from "@testing-library/react";
import { Provider } from "react-redux";
import { MemoryRouter } from "react-router";

import App from "~/App";
import { reducer } from "~/store";

test("logging out clears the token and returns to the welcome page", async () => {
  const consoleError = jest.spyOn(console, "error");
  const store = configureStore({
    reducer,
    preloadedState: { user: { token: "token" } },
  });

  // Log out from a mounted app, so that the header is already subscribed
  render(
    <Provider store={store}>
      <MemoryRouter initialEntries={["/"]}>
        <App />
      </MemoryRouter>
    </Provider>,
  );

  fireEvent.click(screen.getByText("Logout"));

  expect(await screen.findByText("What is OpenTracker?")).toBeTruthy();
  expect(store.getState().user.token).toBeFalsy();
  expect(consoleError).not.toHaveBeenCalled();
});
