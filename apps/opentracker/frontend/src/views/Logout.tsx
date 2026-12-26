import { useEffect } from "react";
import { Navigate } from "react-router";

import { useAppDispatch } from "~/store/hooks";
import { logout } from "~/store/reducers/userSlice";

const Logout = () => {
  const dispatch = useAppDispatch();

  useEffect(() => {
    dispatch(logout());
  }, [dispatch]);

  return <Navigate to="/" />;
};

export default Logout;
