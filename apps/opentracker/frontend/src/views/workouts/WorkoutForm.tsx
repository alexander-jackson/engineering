import { useState, useEffect, FormEvent } from "react";
import Alert from "react-bootstrap/Alert";
import Button from "react-bootstrap/Button";
import Form from "react-bootstrap/Form";
import InputGroup from "react-bootstrap/InputGroup";
import Spinner from "react-bootstrap/Spinner";
import { PlusCircle, TrashFill } from "react-bootstrap-icons";
import { DateTime } from "luxon";

import AddExerciseModal from "~/views/workouts/AddExerciseModal";
import WorkoutView from "~/views/workouts/WorkoutView";
import {
  useWorkout,
  useUpdateWorkout,
  useDeleteWorkout,
} from "~/hooks/useWorkout";
import { Exercise } from "~/shared/types";
import ConfirmationModal from "~/components/ConfirmationModal";

const formatDate = (date: string) =>
  DateTime.fromISO(date).toLocaleString(DateTime.DATE_HUGE);

const WorkoutForm = () => {
  const [recorded, setRecorded] = useState("");
  const [exercises, setExercises] = useState<Exercise[]>([]);
  const [showModal, setShowModal] = useState(false);
  const [showDeleteConfirmation, setShowDeleteConfirmation] = useState(false);
  const [editExercise, setEditExercise] = useState<
    { exercise: Exercise; index: number } | undefined
  >();

  const defaultValue = DateTime.now().toISODate();
  const resolvedValue = recorded || defaultValue;

  const {
    data: workoutData,
    status: workoutStatus,
    refetch: refetchWorkout,
  } = useWorkout(resolvedValue);
  const updateWorkout = useUpdateWorkout();
  const deleteWorkout = useDeleteWorkout();

  // Saving replaces the whole day, so don't allow edits without knowing what's there
  const isLoaded = workoutStatus === "success";

  const saveWorkout = (updatedExercises: Exercise[]) => {
    deleteWorkout.reset();
    updateWorkout.mutate({
      recorded: resolvedValue,
      exercises: updatedExercises,
    });
  };

  const handleSubmit = (event: FormEvent<HTMLFormElement>) => {
    event.preventDefault();

    if (isLoaded) {
      saveWorkout(exercises);
    }
  };

  const handleWorkoutDelete = () => {
    updateWorkout.reset();
    deleteWorkout.mutate(resolvedValue, {
      // Go back to today, unless another date has been picked in the meantime
      onSuccess: (_, deleted) =>
        setRecorded((current) =>
          (current || defaultValue) === deleted ? "" : current,
        ),
    });
  };

  // Sync exercises from query data
  useEffect(() => {
    if (workoutData) {
      setExercises(workoutData);
    } else {
      setExercises([]);
    }
  }, [workoutData]);

  return (
    <Form onSubmit={handleSubmit}>
      <AddExerciseModal
        show={showModal}
        onHide={() => {
          setShowModal(false);
          setEditExercise(undefined);
        }}
        exercises={exercises}
        setExercises={setExercises}
        currentDate={resolvedValue}
        saveWorkout={saveWorkout}
        editExercise={editExercise}
      />
      <ConfirmationModal
        show={showDeleteConfirmation}
        heading="Delete Workout"
        body="This action cannot be undone."
        handleConfirmation={handleWorkoutDelete}
        closeModal={() => setShowDeleteConfirmation(false)}
      />

      <Form.Group className="mb-3" controlId="recorded-date-input">
        <InputGroup>
          <InputGroup.Text id="recorded-date-label">Date</InputGroup.Text>
          <Form.Control
            type="date"
            value={resolvedValue}
            onChange={(e) => setRecorded(e.target.value)}
            aria-label="Date"
            aria-describedby="recorded-date-label"
            required
          />
          {resolvedValue !== "" && (
            <Button
              variant="danger"
              onClick={() => setShowDeleteConfirmation(true)}
              aria-label="delete-workout"
              disabled={!isLoaded}
            >
              <TrashFill />
            </Button>
          )}
          {resolvedValue !== "" && (
            <Button
              variant="primary"
              onClick={() => setShowModal(true)}
              aria-label="add-exercise"
              disabled={!isLoaded}
            >
              <PlusCircle />
            </Button>
          )}
        </InputGroup>
      </Form.Group>

      {updateWorkout.isError && (
        <Alert variant="danger">
          Failed to save the workout for{" "}
          {formatDate(updateWorkout.variables.recorded)}. Your changes haven't
          been stored.
        </Alert>
      )}
      {deleteWorkout.isError && (
        <Alert variant="danger">
          Failed to delete the workout for {formatDate(deleteWorkout.variables)}
          .
        </Alert>
      )}

      {workoutStatus === "pending" && (
        <div className="text-center">
          <Spinner animation="border" role="status" aria-label="Loading" />
        </div>
      )}
      {workoutStatus === "error" && (
        <Alert variant="danger">
          Failed to load the workout for this date.
          <Button
            variant="outline-danger"
            size="sm"
            className="float-end"
            onClick={() => refetchWorkout()}
          >
            Retry
          </Button>
        </Alert>
      )}
      {isLoaded && (
        <WorkoutView
          exercises={exercises}
          setExercises={setExercises}
          recorded={resolvedValue}
          onEdit={(exercise, index) => {
            setEditExercise({ exercise, index });
            setShowModal(true);
          }}
          onDelete={(index) => {
            const newExercises = [...exercises];
            newExercises.splice(index, 1);

            // If this is the last exercise, delete the whole workout
            if (newExercises.length === 0) {
              handleWorkoutDelete();
            } else {
              // Otherwise, update exercises and save
              setExercises(newExercises);
              saveWorkout(newExercises);
            }
          }}
        />
      )}
    </Form>
  );
};

export default WorkoutForm;
