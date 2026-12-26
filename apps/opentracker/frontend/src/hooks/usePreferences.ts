import { useQuery, useMutation, useQueryClient } from "@tanstack/react-query";
import {
  fetchPreferences,
  updatePreferences,
  UserPreferences,
} from "~/api/preferences";

export const useUserPreferences = () => {
  return useQuery({ queryKey: ["preferences"], queryFn: fetchPreferences });
};

export const useUpdatePreferences = () => {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: updatePreferences,
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["preferences"] });
    },
  });
};
