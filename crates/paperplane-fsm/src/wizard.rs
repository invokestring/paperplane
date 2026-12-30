use std::future::Future;
use std::sync::Arc;

use paperplane_dispatch::filters::any;
use paperplane_dispatch::{
    Context, ErasedHandler, FromContext, Handler, HandlerResult, Rejection, Router,
};

use crate::scene::{SceneError, SceneHandlers, Scenes};

#[derive(Debug, Clone)]
struct Step {
    prompt: Arc<dyn ErasedHandler>,
    answer: Arc<dyn ErasedHandler>,
}

#[derive(Debug, Clone)]
struct WizardState {
    steps: Arc<[Step]>,
    step: usize,
}

#[derive(Debug, Clone, Default)]
pub struct Wizard {
    steps: Vec<Step>,
}

impl Wizard {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn step<P, PromptArgs, A, AnswerArgs>(mut self, prompt: P, answer: A) -> Self
    where
        P: Handler<PromptArgs>,
        PromptArgs: 'static,
        A: Handler<AnswerArgs>,
        AnswerArgs: 'static,
    {
        self.steps.push(Step {
            prompt: prompt.erase(),
            answer: answer.erase(),
        });
        self
    }

    pub fn into_handlers(self) -> SceneHandlers {
        let steps: Arc<[Step]> = self.steps.into();
        let entering = Arc::clone(&steps);
        let answering = steps;
        let router = Router::new().message(any(), move |context: Context| {
            answer(Arc::clone(&answering), context)
        });
        SceneHandlers::new(router).on_enter(move |context: Context| {
            let steps = Arc::clone(&entering);
            async move {
                let scenes = Scenes::of(&context)?;
                show(&scenes, steps, 0, context).await?;
                Ok(()) as HandlerResult
            }
        })
    }
}

fn with_state(mut context: Context, steps: Arc<[Step]>, step: usize) -> Context {
    context.extensions_mut().insert(WizardState { steps, step });
    context
}

async fn answer(steps: Arc<[Step]>, context: Context) -> HandlerResult {
    let scenes = Scenes::of(&context)?;
    let step = scenes.wizard_step().await?;
    let Some(handler) = steps.get(step).map(|step| Arc::clone(&step.answer)) else {
        return Ok(());
    };
    handler.call(with_state(context, steps, step)).await
}

async fn show(
    scenes: &Scenes,
    steps: Arc<[Step]>,
    step: usize,
    context: Context,
) -> Result<(), SceneError> {
    let Some(prompt) = steps.get(step).map(|step| Arc::clone(&step.prompt)) else {
        return Ok(());
    };
    scenes.set_wizard_step(step).await?;
    scenes
        .run_current(prompt, "wizard step", with_state(context, steps, step))
        .await
}

#[derive(Debug, Clone)]
pub struct WizardSteps {
    scenes: Scenes,
    state: WizardState,
    context: Context,
}

impl WizardSteps {
    fn of(context: &Context) -> Result<Self, Rejection> {
        let state =
            context
                .extensions()
                .get::<WizardState>()
                .cloned()
                .ok_or(Rejection::MissingField {
                    field: "wizard step",
                })?;
        Ok(Self {
            scenes: Scenes::of(context)?,
            state,
            context: context.clone(),
        })
    }

    pub fn step(&self) -> usize {
        self.state.step
    }

    pub async fn next(&self) -> Result<(), SceneError> {
        let next = self.state.step + 1;
        if next >= self.state.steps.len() {
            return self.scenes.leave().await;
        }
        self.show(next).await
    }

    pub async fn back(&self) -> Result<(), SceneError> {
        match self.state.step.checked_sub(1) {
            Some(previous) => self.show(previous).await,
            None => self.scenes.back().await,
        }
    }

    pub async fn repeat(&self) -> Result<(), SceneError> {
        self.show(self.state.step).await
    }

    async fn show(&self, step: usize) -> Result<(), SceneError> {
        show(
            &self.scenes,
            Arc::clone(&self.state.steps),
            step,
            self.context.clone(),
        )
        .await
    }
}

impl FromContext for WizardSteps {
    fn from_context(context: &Context) -> impl Future<Output = Result<Self, Rejection>> + Send {
        std::future::ready(Self::of(context))
    }
}
