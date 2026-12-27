import { http, HttpResponse } from "msw/http";
import { setupServer } from "msw/node";
import { screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";

import render, { endpoint } from "../utils";
import UpdatePasswordForm from "~/views/profile/UpdatePasswordForm";

const server = setupServer(
  http.post(endpoint("/profile/update-password"), () => {
    return new HttpResponse(null, { status: 403 });
  }),
);

beforeAll(() => server.listen());
afterAll(() => server.close());

test("users are told when their current password is incorrect", async () => {
  render(<UpdatePasswordForm />);

  await userEvent.type(screen.getByLabelText("Current"), "wrong-password");
  await userEvent.type(screen.getByLabelText("New"), "new-password");
  await userEvent.type(screen.getByLabelText("Repeat"), "new-password");
  await userEvent.click(screen.getByText("Submit"));

  expect(
    await screen.findByText("Your current password is incorrect."),
  ).toBeDefined();
});
