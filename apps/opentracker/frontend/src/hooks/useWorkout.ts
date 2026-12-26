import { useQuery, useMutation, useQueryClient } from "@tanstack/react-query";
import { fetchWorkout, updateWorkout, deleteWorkout } from "~/api/workouts";
import { Exercise } from "~/shared/types";

export const useWorkout = (recorded: string) => {
  return useQuery({
    queryKey: ["workout", recorded],
    queryFn: () => fetchWorkout(recorded),
    enabled: !!recorded,
    retry: false,
  });
};

export const useUpdateWorkout = () => {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: updateWorkout,
    onSuccess: (_, variables) => {
      queryClient.invalidateQueries({
        queryKey: ["workout", variables.recorded],
      });
      queryClient.invalidateQueries({ queryKey: ["workouts"] }); // Historical workouts
    },
  });
};

export const useDeleteWorkout = () => {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: deleteWorkout,
    onSuccess: (_, recorded) => {
      queryClient.invalidateQueries({ queryKey: ["workout", recorded] });
      queryClient.invalidateQueries({ queryKey: ["workouts"] }); // Historical workouts
    },
  });
};
