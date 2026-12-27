import { http, HttpResponse } from "msw/http";
import { setupServer } from "msw/node";
import { screen, waitFor } from "@testing-library/react";

import render, { endpoint } from "../utils";
import WeeklyVolumeStatistics from "~/components/WeeklyVolumeStatistics";

// jsdom has no canvas for Chart.js to draw on
jest.mock("~/components/DoughnutChart");

const server = setupServer(
  http.get(endpoint("/workouts/statistics"), () => {
    return HttpResponse.json({
      squatVolumePastWeek: 1000,
      benchVolumePastWeek: 500,
      deadliftVolumePastWeek: 2000,
      otherVolumePastWeek: 250,
    });
  }),
);

beforeAll(() => server.listen());
afterAll(() => server.close());

describe("WeeklyVolumeStatistics (component)", () => {
  test("statistics are shown to the user", async () => {
    // Render the component itself
    render(<WeeklyVolumeStatistics />);

    await waitFor(() => expect(screen.getByText("1,000kg")).toBeDefined());
    await waitFor(() => expect(screen.getByText("500kg")).toBeDefined());
    await waitFor(() => expect(screen.getByText("2,000kg")).toBeDefined());
    await waitFor(() => expect(screen.getByText("250kg")).toBeDefined());
  });

  test("rounds values to 2 decimal places where necessary", async () => {
    server.use(
      http.get(endpoint("/workouts/statistics"), () => {
        return HttpResponse.json({
          squatVolumePastWeek: 1000.234,
          benchVolumePastWeek: 750.1234,
          deadliftVolumePastWeek: 0.9876,
        });
      }),
    );

    render(<WeeklyVolumeStatistics />);

    await waitFor(() => expect(screen.getByText("1,000.23kg")).toBeDefined());
    await waitFor(() => expect(screen.getByText("750.12kg")).toBeDefined());
    await waitFor(() => expect(screen.getByText("0.99kg")).toBeDefined());
  });

  test("should render nothing if no statistics for the last week", async () => {
    server.use(
      http.get(endpoint("/workouts/statistics"), () => {
        return HttpResponse.json({
          squatVolumePastWeek: null,
          benchVolumePastWeek: null,
          deadliftVolumePastWeek: null,
          otherVolumePastWeek: null,
        });
      }),
    );

    render(<WeeklyVolumeStatistics />);

    expect(screen.queryByText("Weekly Volume")).toBeNull();
  });

  test("should not show boxes for exercises with no statistics", async () => {
    server.use(
      http.get(endpoint("/workouts/statistics"), () => {
        return HttpResponse.json({
          squatVolumePastWeek: 2000,
          benchVolumePastWeek: 1000,
          deadliftVolumePastWeek: null,
          otherVolumePastWeek: null,
        });
      }),
    );

    render(<WeeklyVolumeStatistics />);

    await waitFor(() => expect(screen.getByText("Squat")).toBeDefined());
    expect(screen.queryByText("Deadlift")).toBeNull();
  });
});
