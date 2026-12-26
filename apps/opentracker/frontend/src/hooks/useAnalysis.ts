import { useQuery } from "@tanstack/react-query";
import { ExerciseVariant } from "~/shared/types";
import { fetchUniqueExercises, fetchExerciseStatistics } from "~/api/analysis";

export const useUniqueExercises = (variant: ExerciseVariant) => {
  return useQuery({
    queryKey: ["uniqueExercises", variant],
    queryFn: () => fetchUniqueExercises(variant),
    enabled: variant !== ExerciseVariant.Unknown,
  });
};

export const useExerciseStatistics = (
  variant: ExerciseVariant,
  description: string,
) => {
  return useQuery({
    queryKey: ["exerciseStatistics", variant, description],
    queryFn: () => fetchExerciseStatistics({ variant, description }),
    enabled:
      variant !== ExerciseVariant.Unknown &&
      description !== "" &&
      description.trim() !== "",
  });
};
