import type { ReactElement, ReactNode } from "react";
import { configureStore } from "@reduxjs/toolkit";
import { Provider } from "react-redux";
import {
  render as rtlRender,
  type RenderOptions,
} from "@testing-library/react";
import { MemoryRouter } from "react-router";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";

import { reducer, type RootState } from "~/store";
import Router from "~/Router";

const createStore = (preloadedState?: RootState) =>
  configureStore({ reducer, preloadedState });

type Options = Omit<RenderOptions, "wrapper"> & {
  preloadedState?: RootState;
  store?: ReturnType<typeof createStore>;
  routerSettings?: { initialEntries: string[] };
};

const render = (
  component: ReactElement,
  {
    preloadedState,
    store = createStore(preloadedState),
    routerSettings,
    ...renderOptions
  }: Options = {},
) => {
  const queryClient = new QueryClient();

  if (!routerSettings) {
    const Wrapper = ({ children }: { children: ReactNode }) => (
      <Provider store={store}>
        <QueryClientProvider client={queryClient}>
          {children}
        </QueryClientProvider>
      </Provider>
    );

    return rtlRender(component, { wrapper: Wrapper, ...renderOptions });
  }

  const Wrapper = () => (
    <Provider store={store}>
      <QueryClientProvider client={queryClient}>
        <MemoryRouter initialEntries={routerSettings.initialEntries}>
          <Router />
        </MemoryRouter>
      </QueryClientProvider>
    </Provider>
  );

  return rtlRender(component, { wrapper: Wrapper, ...renderOptions });
};

export const endpoint = (path: string) => {
  return `http://localhost${path}`;
};

export default render;
