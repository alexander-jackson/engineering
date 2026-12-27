import { http, HttpResponse } from "msw/http";
import { setupServer } from "msw/node";
import { screen } from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";

import render, { endpoint } from "./utils";
import HistoricalWorkouts from "~/views/HistoricalWorkouts";

const server = setupServer(
  http.get(endpoint("/preferences"), () => {
    return HttpResponse.json({ repSetNotation: "SetsThenReps" });
  }),
  http.get(endpoint("/workouts"), () => {
    return HttpResponse.json([
      {
        recorded: "2024-01-01T12:00:00Z",
        exercises: [
          {
            variant: "Squat",
            description: "Competition",
            weight: 100,
            reps: 5,
            sets: 3,
          },
        ],
      },
    ]);
  }),
);

beforeAll(() => server.listen());
afterEach(() => server.resetHandlers());
afterAll(() => server.close());

// Disable retries so that failed requests surface immediately
const renderView = () => {
  const queryClient = new QueryClient({
    defaultOptions: { queries: { retry: false } },
  });

  return render(
    <QueryClientProvider client={queryClient}>
      <HistoricalWorkouts />
    </QueryClientProvider>,
  );
};

describe("HistoricalWorkouts (view)", () => {
  test("workouts are shown to the user", async () => {
    renderView();

    expect(await screen.findByText("Competition")).toBeDefined();
  });

  test("an error is shown if the workouts cannot be fetched", async () => {
    server.use(
      http.get(endpoint("/workouts"), () => {
        return new HttpResponse(null, { status: 500 });
      }),
    );

    renderView();

    expect(
      await screen.findByText(/Failed to load your workout history/),
    ).toBeDefined();
  });
});
