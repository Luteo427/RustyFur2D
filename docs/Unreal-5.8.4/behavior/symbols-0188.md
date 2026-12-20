# Записи 187001–188000

[По модулям](README.md) · [Предыдущий том](symbols-0187.md) · [Следующий том](symbols-0189.md)

<a id="sym-187001"></a>

## FInputMappingQueryTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputSystemTest.cpp, строка 99 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputMappingQueryTest,"Input.System.MappingQuery",BasicSystemTestFlags)bool FInputMappingQueryTest::RunTest(const FString & Parameters)
```

AST · строки 99–140

```
101 Объявляет — UWorld* World = AnEmptyWorld();
102 Объявляет — UControllablePlayer& Data = GIVEN(AControllablePlayer(World));
104 Объявляет — UInputMappingContext* BaseConfig = AND(AnInputContextIsAppliedToAPlayer(Data, TEXT("BaseConfig"), 0));
106 Объявляет — UInputMappingContext* CollisionContext = AND(AnInputContextIsAppliedToAPlayer(Data, TEXT("CollisionContext"), 10));
108 Объявляет — UInputMappingContext* TopConfig = AND(AnInputContextIsAppliedToAPlayer(Data, TEXT("TopConfig"), 20));
110 Объявляет — UInputAction* Collision = AND(AnInputAction(Data, TEXT("Collision"), EInputActionValueType::Boolean));
112 Объявляет — UInputAction* TestActionBase = AND(AnInputAction(Data, TEXT("TestActionBase"), EInputActionValueType::Boolean));
114 Объявляет — UInputAction* TestActionTop = AND(AnInputAction(Data, TEXT("TestActionTop"), EInputActionValueType::Boolean));
119 Вызывает WHEN(AnActionIsMappedToAKey(Data, TEXT("CollisionContext"), TEXT("Collision"), TestKey))
122 Вызывает AND(AnActionIsMappedToAKey(Data, TEXT("BaseConfig"), TEXT("TestActionBase"), TestKey2))
123 Вызывает AND(AnActionIsMappedToAKey(Data, TEXT("TopConfig"), TEXT("TestActionTop"), TestKey3))
125 Объявляет — TArray<FMappingQueryIssue> BaseIssues;
126 Вызывает THEN(Data.Subsystem->QueryMapKeyInActiveContextSet(BaseConfig, TestActionBase, TestKey, BaseIssues, EMappingQueryIssue::NoIssue) == EMappingQueryResult::MappingAvailable)
127 Вызывает AND(TestEqual(TEXT("Single issue"), BaseIssues.Num(), 1))
128 Вызывает AND(TestEqual(TEXT("Hidden by existing"), BaseIssues[0].Issue, EMappingQueryIssue::HiddenByExistingMapping))
129 Вызывает ANDALSO(BaseIssues[0].BlockingAction == Collision)
130 Вызывает ANDALSO(BaseIssues[0].BlockingContext == CollisionContext)
132 Объявляет — TArray<FMappingQueryIssue> TopIssues;
133 Вызывает THEN(Data.Subsystem->QueryMapKeyInActiveContextSet(TopConfig, TestActionTop, TestKey, TopIssues, EMappingQueryIssue::HidesExistingMapping) == EMappingQueryResult::NotMappable)
134 Вызывает AND(TestEqual(TEXT("Single issue"), TopIssues.Num(), 1))
135 Вызывает AND(TestEqual(TEXT("Hides existing"), TopIssues[0].Issue, EMappingQueryIssue::HidesExistingMapping))
136 Вызывает ANDALSO(TopIssues[0].BlockingAction == Collision)
137 Вызывает ANDALSO(TopIssues[0].BlockingContext == CollisionContext)
139 Возвращает true
```

<a id="sym-187002"></a>

## FInputInjectionTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputSystemTest.cpp, строка 144 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputInjectionTest,"Input.System.InputInjection",BasicSystemTestFlags)bool FInputInjectionTest::RunTest(const FString & Parameters)
```

AST · строки 144–193

```
146 Объявляет — UControllablePlayer& Data = GIVEN(ABasicSystemTest(this, EInputActionValueType::Axis1D));
150 Вызывает WHEN(AnInputIsInjected(Data, TestAction, FInputActionValue(0.5f)))
151 Вызывает AND(InputIsTicked(Data))
152 Операция — (TestEqual(TEXT("Pre first tick"), FInputTestHelper::GetActionData(Data, TestAction).GetValue().Get<float>(), 0.5f))
156 Вызывает WHEN(AnInputIsInjected(Data, TestAction, FInputActionValue(0.5f)))
157 Вызывает AND(InputIsTicked(Data))
158 Операция — (TestEqual(TEXT("None mapped"), FInputTestHelper::GetActionData(Data, TestAction).GetValue().Get<float>(), 0.5f))
161 Вызывает GIVEN(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestKey))
162 Вызывает AND(AKeyIsActuated(Data, TestKey))
164 Вызывает WHEN(AnInputIsInjected(Data, TestAction, FInputActionValue(0.5f)))
165 Вызывает AND(InputIsTicked(Data))
166 Операция — (TestEqual(TEXT("Mapped action overrides"), FInputTestHelper::GetActionData(Data, TestAction).GetValue().Get<float>(), 1.0f))
168 Вызывает WHEN(AnInputIsInjected(Data, TestAction, FInputActionValue(1.5f)))
169 Вызывает AND(InputIsTicked(Data))
170 Операция — (TestEqual(TEXT("Mapped action overridden"), FInputTestHelper::GetActionData(Data, TestAction).GetValue().Get<float>(), 1.5f))
173 Вызывает AKeyIsReleased(Data, TestKey)
176 Вызывает GIVEN(AnInputAction(Data, TestAction2, EInputActionValueType::Axis1D))
177 Вызывает WHEN(AnInputIsInjected(Data, TestAction2, FInputActionValue(0.5f)))
178 Вызывает AND(InputIsTicked(Data))
179 Операция — (TestEqual(TEXT("Unmapped with mapped action"), FInputTestHelper::GetActionData(Data, TestAction2).GetValue().Get<float>(), 0.5f))
182 Вызывает WHEN(InputIsTicked(Data))
183 Вызывает AND(AnInputIsInjected(Data, TestAction, FInputActionValue(0.5f)))
184 Операция — (TestEqual(TEXT("Post tick"), FInputTestHelper::GetActionData(Data, TestAction).GetValue().Get<float>(), 0.0f))
187 Вызывает WHEN(InputIsTicked(Data))
188 Операция — (TestEqual(TEXT("Post second tick"), FInputTestHelper::GetActionData(Data, TestAction).GetValue().Get<float>(), 0.5f))
192 Возвращает true
```

<a id="sym-187003"></a>

## FInputContextRegistrationTrackingTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputSystemTest.cpp, строка 196 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputContextRegistrationTrackingTest,"Input.System.ContextRegistrationTracking",BasicSystemTestFlags)bool FInputContextRegistrationTrackingTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 196–221

```
198 Объявляет — UWorld* World = AnEmptyWorld();
199 Объявляет — UControllablePlayer& Data = GIVEN(AControllablePlayer(World));
201 Фрагмент с неоднозначным синтаксисом — AND(const FName UntrackedMappingName = TEXT("UntrackedMapping"))
201 Операция — ;
202 Фрагмент с неоднозначным синтаксисом — AND(const FName CountedMappingName = TEXT("CountedMapping"))
202 Операция — ;
205 Вызывает WHEN(AnInputContextWithTrackingModeIsAppliedToAPlayer(Data, UntrackedMappingName, 0, EMappingContextRegistrationTrackingMode::Untracked))
206 Вызывает AND(AnInputContextIsReappliedToAPlayer(Data, UntrackedMappingName, 0))
207 Вызывает AND(AnInputContextIsRemovedFromAPlayer(Data, UntrackedMappingName))
208 Вызывает THEN(InputContextIsNotApplied(Data, UntrackedMappingName))
211 Вызывает WHEN(AnInputContextWithTrackingModeIsAppliedToAPlayer(Data, CountedMappingName, 0, EMappingContextRegistrationTrackingMode::CountRegistrations))
212 Вызывает AND(AnInputContextIsReappliedToAPlayer(Data, CountedMappingName, 0))
213 Вызывает AND(AnInputContextIsRemovedFromAPlayer(Data, CountedMappingName))
214 Вызывает THEN(InputContextIsApplied(Data, CountedMappingName))
217 Вызывает WHEN(AnInputContextIsRemovedFromAPlayer(Data, CountedMappingName))
218 Вызывает THEN(InputContextIsNotApplied(Data, CountedMappingName))
220 Возвращает true
```

<a id="sym-187004"></a>

## FInputEventTransitionTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputSystemTest.cpp, строка 227 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputEventTransitionTest,"Input.System.Events.Transitions",BasicSystemTestFlags)bool FInputEventTransitionTest::RunTest(const FString & Parameters)
```

AST · строки 227–323

```
230 Объявляет — UControllablePlayer& Data = GIVEN(ABasicSystemTest(this, EInputActionValueType::Boolean));
234 Объявляет — const float FrameTime = 1.f / 60.f;
235 Объявляет — const int TriggerFrames = 3;
237 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestKey))
238 Вызывает AND(UInputTriggerHold * TestTrigger = Cast<UInputTriggerHold>(ATriggerIsAppliedToAnAction(Data, NewObject<UInputTriggerHold>(), TestAction)))
239 Вызывает check(TestTrigger)
241 Записывает в TestTrigger->HoldTimeThreshold значение FrameTime * TriggerFrames
242 Записывает в TestTrigger->bIsOneShot значение true
247 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
248 Вызывает AND(InputIsTicked(Data, FrameTime))
249 Вызывает THEN(PressingKeyTriggersStarted(Data, TestAction))
252 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
253 Вызывает AND(InputIsTicked(Data, FrameTime))
254 Вызывает THEN(ReleasingKeyTriggersCanceled(Data, TestAction))
257 Вызывает WHEN(InputIsTicked(Data, FrameTime))
258 Вызывает THEN(ReleasingKeyDoesNotTrigger(Data, TestAction))
261 Вызывает InputIsTicked(Data, FrameTime)
264 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
265 Вызывает AND(InputIsTicked(Data, FrameTime))
266 Вызывает THEN(PressingKeyTriggersStarted(Data, TestAction))
269 Цикл — for (int HoldFrame = 1; HoldFrame < TriggerFrames - 1; ++HoldFrame)
271   Вызывает WHEN(InputIsTicked(Data, FrameTime))
272   Вызывает THEN(HoldingKeyTriggersOngoing(Data, TestAction))
276 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
277 Вызывает AND(InputIsTicked(Data, FrameTime))
278 Вызывает THEN(ReleasingKeyTriggersCanceled(Data, TestAction))
281 Вызывает InputIsTicked(Data, FrameTime)
284 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
285 Вызывает AND(InputIsTicked(Data, FrameTime))
286 Вызывает THEN(PressingKeyTriggersStarted(Data, TestAction))
289 Цикл — for (int HoldFrame = 1; HoldFrame < TriggerFrames - 1; ++HoldFrame)
291   Вызывает WHEN(InputIsTicked(Data, FrameTime))
292   Вызывает THEN(HoldingKeyTriggersOngoing(Data, TestAction))
296 Вызывает WHEN(InputIsTicked(Data, FrameTime))
297 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
300 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
301 Вызывает AND(InputIsTicked(Data, FrameTime))
302 Вызывает THEN(ReleasingKeyTriggersCompleted(Data, TestAction))
306 Записывает в TestTrigger->HoldTimeThreshold значение 0.f
307 Вызывает InputIsTicked(Data, FrameTime)
310 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
311 Вызывает AND(InputIsTicked(Data, FrameTime))
312 Вызывает THEN(PressingKeyTriggersStarted(Data, TestAction))
313 Вызывает ANDALSO(PressingKeyTriggersAction(Data, TestAction))
316 Вызывает WHEN(InputIsTicked(Data, FrameTime))
317 Вызывает THEN(HoldingKeyTriggersCompleted(Data, TestAction))
322 Возвращает true
```

<a id="sym-187005"></a>

## FInputEventCompletedTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputSystemTest.cpp, строка 328 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputEventCompletedTest,"Input.System.Events.Completed",BasicSystemTestFlags)bool FInputEventCompletedTest::RunTest(const FString & Parameters)
```

AST · строки 328–354

```
331 Вызывает GIVEN(UControllablePlayer & Data = ABasicSystemTest(this, EInputActionValueType::Boolean))
332 Вызывает WHEN(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestKey))
333 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestKey2))
334 Вызывает AND(AKeyIsActuated(Data, TestKey))
335 Вызывает AND(AKeyIsActuated(Data, TestKey2))
336 Вызывает AND(InputIsTicked(Data))
337 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
340 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
341 Вызывает AND(InputIsTicked(Data))
342 Вызывает THEN(ReleasingKeyTriggersAction(Data, TestAction))
345 Вызывает WHEN(AKeyIsReleased(Data, TestKey2))
346 Вызывает AND(InputIsTicked(Data))
347 Вызывает THEN(ReleasingKeyTriggersCompleted(Data, TestAction))
350 Вызывает WHEN(InputIsTicked(Data))
351 Вызывает THEN(FInputTestHelper::TestNoTrigger(Data, TestAction))
353 Возвращает true
```

<a id="sym-187006"></a>

## FInputSystemContextChangeIgnoreHeldKeysTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputSystemTest.cpp, строка 358 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputSystemContextChangeIgnoreHeldKeysTest,"Input.System.ContextChange.IgnoreHeldKeys",BasicSystemTestFlags)bool FInputSystemContextChangeIgnoreHeldKeysTest::RunTest(const FString & Parameters)
```

AST · строки 358–419

```
365 Объявляет — UWorld* World = GIVEN(AnEmptyWorld());
368 Объявляет — UControllablePlayer& Data = AND(AControllablePlayer(World));
371 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, TestContext, 0))
372 Вызывает AND(AnInputAction(Data, TestAction, EInputActionValueType::Boolean))
373 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestKey))
374 Вызывает AND(ATriggerIsAppliedToAnAction(Data, NewObject<UInputTriggerPressed>(), TestAction))
377 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
378 Вызывает AND(InputIsTicked(Data))
379 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
382 Вызывает WHEN(InputIsTicked(Data))
383 Вызывает THEN(HoldingKeyTriggersCompleted(Data, TestAction))
386 Вызывает WHEN(InputIsTicked(Data))
387 Вызывает THEN(HoldingKeyDoesNotTrigger(Data, TestAction))
395 Объявляет — UInputMappingContext* SecondContext = NewObject<UInputMappingContext>();
396 Объявляет — FModifyContextOptions Options;
397 Записывает в Options.bForceImmediately значение true
398 Вызывает Data.Subsystem->AddMappingContext(SecondContext, 10, Options)
406 Вызывает WHEN(InputIsTicked(Data))
407 Вызывает THEN(HoldingKeyDoesNotTrigger(Data, TestAction))
410 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
411 Вызывает AND(InputIsTicked(Data))
414 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
415 Вызывает AND(InputIsTicked(Data))
416 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
418 Возвращает true
```

<a id="sym-187007"></a>

## FInputSystemContextChangeNoHeldKeysTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputSystemTest.cpp, строка 423 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputSystemContextChangeNoHeldKeysTest,"Input.System.ContextChange.NoHeldKeys",BasicSystemTestFlags)bool FInputSystemContextChangeNoHeldKeysTest::RunTest(const FString & Parameters)
```

AST · строки 423–453

```
428 Объявляет — UWorld* World = GIVEN(AnEmptyWorld());
431 Объявляет — UControllablePlayer& Data = AND(AControllablePlayer(World));
434 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, TestContext, 0))
435 Вызывает AND(AnInputAction(Data, TestAction, EInputActionValueType::Boolean))
436 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestKey))
437 Вызывает AND(ATriggerIsAppliedToAnAction(Data, NewObject<UInputTriggerPressed>(), TestAction))
441 Объявляет — UInputMappingContext* SecondContext = NewObject<UInputMappingContext>();
442 Объявляет — FModifyContextOptions Options;
443 Записывает в Options.bForceImmediately значение true
444 Вызывает Data.Subsystem->AddMappingContext(SecondContext, 10, Options)
448 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
449 Вызывает AND(InputIsTicked(Data))
450 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
452 Возвращает true
```

<a id="sym-187008"></a>

## FInputSystemContextChangeDownTriggerTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputSystemTest.cpp, строка 457 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputSystemContextChangeDownTriggerTest,"Input.System.ContextChange.DownTriggerContinuesAfterRebuild",BasicSystemTestFlags)bool FInputSystemContextChangeDownTriggerTest::RunTest(const FString & Parameters)
```

AST · строки 457–512

```
464 Объявляет — UWorld* World = GIVEN(AnEmptyWorld());
467 Объявляет — UControllablePlayer& Data = AND(AControllablePlayer(World));
470 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, TestContext, 0))
471 Вызывает AND(AnInputAction(Data, TestAction, EInputActionValueType::Boolean))
472 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestKey))
473 Вызывает AND(ATriggerIsAppliedToAnAction(Data, NewObject<UInputTriggerDown>(), TestAction))
476 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
477 Вызывает AND(InputIsTicked(Data))
478 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
481 Вызывает WHEN(InputIsTicked(Data))
482 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
486 Объявляет — UInputMappingContext* SecondContext = NewObject<UInputMappingContext>();
487 Объявляет — FModifyContextOptions Options;
488 Записывает в Options.bForceImmediately значение true
489 Вызывает Data.Subsystem->AddMappingContext(SecondContext, 10, Options)
495 Вызывает WHEN(InputIsTicked(Data))
496 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
499 Вызывает WHEN(InputIsTicked(Data))
500 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
503 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
504 Вызывает AND(InputIsTicked(Data))
505 Вызывает THEN(ReleasingKeyTriggersCompleted(Data, TestAction))
508 Вызывает WHEN(InputIsTicked(Data))
509 Вызывает THEN(FInputTestHelper::TestNoTrigger(Data, TestAction))
511 Возвращает true
```

<a id="sym-187009"></a>

## UMockedEnhancedInputSubsystem::Init

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 16 · function

```
void UMockedEnhancedInputSubsystem::Init(const UControllablePlayer & PlayerData)
```

AST · строки 16–21

```
18 Записывает в PlayerInput значение PlayerData.PlayerInput
19 Записывает в UserSettings значение PlayerData.UserSettings
20 Вызывает InitalizeUserSettings()
```

<a id="sym-187010"></a>

## UMockedEnhancedInputSubsystem::GetUserSettings

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 23 · function

```
UEnhancedInputUserSettings * UMockedEnhancedInputSubsystem::GetUserSettings() const
```

Возвращает результат UserSettings.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает UserSettings.Get()
```

<a id="sym-187011"></a>

## UMockedEnhancedInputSubsystem::InitalizeUserSettings

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 28 · function

```
void UMockedEnhancedInputSubsystem::InitalizeUserSettings()
```

AST · строки 28–34

```
30 Объявляет — ULocalPlayer* LP = PlayerInput->GetOwningLocalPlayer();
32 Вызывает UserSettings->Initialize(LP)
33 Вызывает UserSettings->ApplySettings()
```

<a id="sym-187012"></a>

## UMockInputUserSettings::Initialize

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 36 · function

```
void UMockInputUserSettings::Initialize(ULocalPlayer * LP)
```

AST · строки 36–49

```
39 Если (!GetActiveKeyProfile())
41   Объявляет — const FString Profile_Default_Requested_ID = TEXT("input.test.profile.default");
43   Объявляет — FPlayerMappableKeyProfileCreationArgs Args = {};
44   Записывает в Args.bSetAsCurrentProfile значение true
45   Записывает в Args.ProfileStringIdentifier значение Profile_Default_Requested_ID
47   Вызывает CreateNewKeyProfile(Args)
```

<a id="sym-187013"></a>

## AnEmptyWorld

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 51 · function

```
UWorld * AnEmptyWorld()
```

AST · строки 51–58

```
53 Ветка препроцессора — #if WITH_AUTOMATION_TESTS
54   Возвращает FAutomationEditorCommonUtils::CreateNewMap()
55   Ветка препроцессора — #else
56     Возвращает nullptr
```

<a id="sym-187014"></a>

## AControllablePlayer

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 60 · function

```
UControllablePlayer & AControllablePlayer(UWorld * World)
```

Границы Ctags · строки 60–80

```
62 Вызывает EKeys::Initialize()
64 Объявляет — UControllablePlayer* PlayerData = NewObject<UControllablePlayer>(World);
66 Записывает в PlayerData->Player значение NewObject<APlayerController>(World->GetCurrentLevel())
67 Записывает в PlayerData->Player->InputComponent значение NewObject<UEnhancedInputComponent>(PlayerData->Player)
68 Записывает в PlayerData->Player->PlayerInput значение NewObject<UEnhancedPlayerInput>(PlayerData->Player)
69 Записывает в PlayerData->PlayerInput значение Cast<UEnhancedPlayerInput>(PlayerData->Player->PlayerInput)
70 Записывает в PlayerData->InputComponent значение Cast<UEnhancedInputComponent>(PlayerData->Player->InputComponent)
71 Вызывает PlayerData->Player->InitInputSystem()
72 Записывает в PlayerData->UserSettings значение NewObject<UMockInputUserSettings>(GetTransientPackage(), UMockInputUserSettings::StaticClass())
74 Записывает в PlayerData->Subsystem значение NewObject<UMockedEnhancedInputSubsystem>(PlayerData->Player)
75 Вызывает PlayerData->Subsystem->Init(*PlayerData)
77 Вызывает check(PlayerData->IsValid())
79 Возвращает *PlayerData
```

<a id="sym-187015"></a>

## AnInputContextIsAppliedToAPlayer

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 82 · function

```
UInputMappingContext * AnInputContextIsAppliedToAPlayer(UControllablePlayer & PlayerData,FName ContextName,int32 WithPriority)
```

AST · строки 82–87

```
84 Объявляет — UInputMappingContext* Context = PlayerData.InputContext.Emplace(ContextName, NewObject<UInputMappingContext>(PlayerData.Player, ContextName));
85 Вызывает PlayerData.Subsystem->AddMappingContext(Context, WithPriority)
86 Возвращает Context
```

<a id="sym-187016"></a>

## AnInputContextWithTrackingModeIsAppliedToAPlayer

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 89 · function

```
UInputMappingContext * AnInputContextWithTrackingModeIsAppliedToAPlayer(UControllablePlayer & PlayerData,FName ContextName,int32 WithPriority,EMappingContextRegistrationTrackingMode TrackingMode)
```

AST · строки 89–106

```
92 Операция — class UInputMappingContextWithTrackingSetter : public UInputMappingContext { public: void SetTrackingMode(EMappingContextRegistrationTrackingMode InTrackingMode) { RegistrationTrackingMode = InTrackingMode; } }
101 Объявляет — UInputMappingContextWithTrackingSetter* Context = NewObject<UInputMappingContextWithTrackingSetter>(PlayerData.Player, ContextName);
102 Вызывает Context->SetTrackingMode(TrackingMode)
103 Вызывает PlayerData.InputContext.Emplace(ContextName, Context)
104 Вызывает PlayerData.Subsystem->AddMappingContext(Context, WithPriority)
105 Возвращает Context
```

<a id="sym-187017"></a>

## AnInputContextWithTrackingModeIsAppliedToAPlayer::UInputMappingContextWithTrackingSetter::SetTrackingMode

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 95 · function

```
void AnInputContextWithTrackingModeIsAppliedToAPlayer::UInputMappingContextWithTrackingSetter::SetTrackingMode(EMappingContextRegistrationTrackingMode InTrackingMode)
```

Выполняет присваивание RegistrationTrackingMode из InTrackingMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в RegistrationTrackingMode значение InTrackingMode
```

<a id="sym-187018"></a>

## AnInputContextIsReappliedToAPlayer

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 108 · function

```
UInputMappingContext * AnInputContextIsReappliedToAPlayer(UControllablePlayer & PlayerData,FName ContextName,int32 WithPriority)
```

AST · строки 108–116

```
110 Объявляет — UInputMappingContext* Context = PlayerData.InputContext.FindRef(ContextName);
111 Если (ensureMsgf(Context, TEXT("For an IMC to be reapplied, it must already exist")))
113   Вызывает PlayerData.Subsystem->AddMappingContext(Context, WithPriority)
115 Возвращает Context
```

<a id="sym-187019"></a>

## AnInputContextIsRemovedFromAPlayer

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 118 · function

```
UInputMappingContext * AnInputContextIsRemovedFromAPlayer(UControllablePlayer & PlayerData,FName ContextName)
```

AST · строки 118–126

```
120 Объявляет — UInputMappingContext* Context = PlayerData.InputContext.FindRef(ContextName);
121 Если (ensureMsgf(Context, TEXT("For an IMC to be removed, it must already exist")))
123   Вызывает PlayerData.Subsystem->RemoveMappingContext(Context)
125 Возвращает Context
```

<a id="sym-187020"></a>

## AnInputAction

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 128 · function

```
UInputAction * AnInputAction(UControllablePlayer & PlayerData,FName ActionName,EInputActionValueType ValueType)
```

AST · строки 128–135

```
130 Объявляет — UTestMappableKeysAction* Action = NewObject<UTestMappableKeysAction>(PlayerData.Player, ActionName);
131 Записывает в Action->ValueType значение ValueType
132 Вызывает Action->SetPlayerMappableKeyOptions(ActionName)
134 Возвращает PlayerData.InputAction.Emplace(ActionName, Action)
```

<a id="sym-187021"></a>

## ControlMappingsAreRebuilt

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 137 · function

```
void ControlMappingsAreRebuilt(UControllablePlayer & PlayerData)
```

AST · строки 137–143

```
139 Вызывает FInputTestHelper::ResetActionInstanceData(PlayerData)
140 Объявляет — FModifyContextOptions Options;
141 Записывает в Options.bForceImmediately значение true
142 Вызывает PlayerData.Subsystem->RequestRebuildControlMappings(Options)
```

<a id="sym-187022"></a>

## AnActionIsMappedToAKey

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 145 · function

```
FEnhancedActionKeyMapping & AnActionIsMappedToAKey(UControllablePlayer & PlayerData,FName ContextName,FName ActionName,FKey Key)
```

Границы Ctags · строки 145–179

```
147 Объявляет — UInputMappingContext* Context = FInputTestHelper::FindContext(PlayerData, ContextName);
148 Объявляет — UInputAction* Action = FInputTestHelper::FindAction(PlayerData, ActionName);
149 Если (Context && Action)
152   Объявляет — bool bAlreadyBound = false;
153   Вызывает PlayerData.MappedActionListeners.Add(Action, &bAlreadyBound)
154   Если (!bAlreadyBound)
156     Объявляет — FBindingTargets& BindingTargets = PlayerData.BindingTargets.Emplace(ActionName, FBindingTargets(PlayerData.Player));
158     Вызывает PlayerData.InputComponent->BindAction(Action, ETriggerEvent::Started, BindingTargets.Started.Get(), &UInputBindingTarget::MappingListener)
159     Вызывает PlayerData.InputComponent->BindAction(Action, ETriggerEvent::Ongoing, BindingTargets.Ongoing.Get(), &UInputBindingTarget::MappingListener)
160     Вызывает PlayerData.InputComponent->BindAction(Action, ETriggerEvent::Canceled, BindingTargets.Canceled.Get(), &UInputBindingTarget::MappingListener)
161     Вызывает PlayerData.InputComponent->BindAction(Action, ETriggerEvent::Completed, BindingTargets.Completed.Get(), &UInputBindingTarget::MappingListener)
162     Вызывает PlayerData.InputComponent->BindAction(Action, ETriggerEvent::Triggered, BindingTargets.Triggered.Get(), &UInputBindingTarget::MappingListener)
166   Вызывает Context->MapKey(Action, Key)
169   Вызывает ControlMappingsAreRebuilt(PlayerData)
170   Если (FEnhancedActionKeyMapping* Mapping = FInputTestHelper::FindLiveActionMapping(PlayerData, ActionName, Key))
172     Возвращает *Mapping
177 Объявляет — static FEnhancedActionKeyMapping NullMapping;
178 Возвращает NullMapping
```

<a id="sym-187023"></a>

## AModifierIsAppliedToAnAction

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 181 · function

```
UInputModifier * AModifierIsAppliedToAnAction(UControllablePlayer & PlayerData,class UInputModifier * Modifier,FName ActionName)
```

AST · строки 181–201

```
183 Если (UInputAction* Action = FInputTestHelper::FindAction(PlayerData, ActionName))
185   Вызывает Action->Modifiers.Add(Modifier)
189   Вызывает ControlMappingsAreRebuilt(PlayerData)
190   Если (FInputTestHelper::HasActionData(PlayerData, ActionName))
192     Объявляет — const TArray<UInputModifier*>& TestModifiers = FInputTestHelper::GetActionData(PlayerData, ActionName).GetModifiers();
194     Если (ensure(!TestModifiers.IsEmpty()))
196       Возвращает TestModifiers.Last()
200 Возвращает nullptr
```

<a id="sym-187024"></a>

## AModifierIsAppliedToAnActionMapping

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 203 · function

```
UInputModifier * AModifierIsAppliedToAnActionMapping(UControllablePlayer & PlayerData,class UInputModifier * Modifier,FName ContextName,FName ActionName,FKey Key)
```

AST · строки 203–224

```
205 Если (UInputMappingContext* Context = FInputTestHelper::FindContext(PlayerData, ContextName))
207   Объявляет — TArray<FEnhancedActionKeyMapping>::SizeType MappingIdx = Context->GetMappings().IndexOfByPredicate( [&ActionName, &Key](const FEnhancedActionKeyMapping& Mapping) { return Mapping.Action->GetFName() == ActionName && Mapping.Key == Key; });
211   Если (MappingIdx != INDEX_NONE)
213     Вызывает Context->GetMapping(MappingIdx).Modifiers.Add(Modifier)
216     Вызывает ControlMappingsAreRebuilt(PlayerData)
217     Если (FEnhancedActionKeyMapping* LiveMapping = FInputTestHelper::FindLiveActionMapping(PlayerData, ActionName, Key))
219       Возвращает !LiveMapping->Modifiers.IsEmpty() ? LiveMapping->Modifiers.Last() : nullptr
223 Возвращает nullptr
```

<a id="sym-187025"></a>

## AModifierIsAppliedToAnActionMapping::__anona1cfe4ec0102

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 208 · function

```
AModifierIsAppliedToAnActionMapping::__anona1cfe4ec0102(const FEnhancedActionKeyMapping& Mapping)
```

Лямбда AST · строки 208–210

```
208 Захват лямбды — [&ActionName, &Key]
209 Возвращает Mapping.Action->GetFName() == ActionName && Mapping.Key == Key
```

<a id="sym-187026"></a>

## ATriggerIsAppliedToAnAction

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 226 · function

```
UInputTrigger * ATriggerIsAppliedToAnAction(UControllablePlayer & PlayerData,class UInputTrigger * Trigger,FName ActionName)
```

AST · строки 226–244

```
228 Если (UInputAction* Action = FInputTestHelper::FindAction(PlayerData, ActionName))
230   Вызывает Action->Triggers.Add(Trigger)
231   Вызывает ControlMappingsAreRebuilt(PlayerData)
232   Если (FInputTestHelper::HasActionData(PlayerData, ActionName))
234     Объявляет — const FInputActionInstance& ActionInstance = FInputTestHelper::GetActionData(PlayerData, ActionName);
235     Объявляет — const TArray<UInputTrigger*>& InstanceTriggers = ActionInstance.GetTriggers();
237     Если (ensure(!InstanceTriggers.IsEmpty()))
239       Возвращает InstanceTriggers.Last()
243 Возвращает nullptr
```

<a id="sym-187027"></a>

## ATriggerIsAppliedToAnActionMapping

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 246 · function

```
UInputTrigger * ATriggerIsAppliedToAnActionMapping(UControllablePlayer & PlayerData,class UInputTrigger * Trigger,FName ContextName,FName ActionName,FKey Key)
```

AST · строки 246–265

```
248 Если (UInputMappingContext* Context = FInputTestHelper::FindContext(PlayerData, ContextName))
250   Объявляет — TArray<FEnhancedActionKeyMapping>::SizeType MappingIdx = Context->GetMappings().IndexOfByPredicate( [&ActionName, &Key](const FEnhancedActionKeyMapping& Mapping) { return Mapping.Action->GetFName() == ActionName && Mapping.Key == Key; });
254   Если (MappingIdx != INDEX_NONE)
256     Вызывает Context->GetMapping(MappingIdx).Triggers.Add(Trigger)
257     Вызывает ControlMappingsAreRebuilt(PlayerData)
258     Если (FEnhancedActionKeyMapping* LiveMapping = FInputTestHelper::FindLiveActionMapping(PlayerData, ActionName, Key))
260       Возвращает !LiveMapping->Triggers.IsEmpty() ? LiveMapping->Triggers.Last() : nullptr
264 Возвращает nullptr
```

<a id="sym-187028"></a>

## ATriggerIsAppliedToAnActionMapping::__anona1cfe4ec0202

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 251 · function

```
ATriggerIsAppliedToAnActionMapping::__anona1cfe4ec0202(const FEnhancedActionKeyMapping& Mapping)
```

Лямбда AST · строки 251–253

```
251 Захват лямбды — [&ActionName, &Key]
252 Возвращает Mapping.Action->GetFName() == ActionName && Mapping.Key == Key
```

<a id="sym-187029"></a>

## AKeyIsActuated

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 267 · function

```
void AKeyIsActuated(UControllablePlayer & PlayerData,FKey Key,float Delta)
```

AST · строки 267–277

```
269 Если (Key.IsAnalog())
271   Вызывает PlayerData.Player->InputKey(FInputKeyEventArgs::CreateSimulated(Key, IE_Axis, Delta))
273 Иначе
275   Вызывает PlayerData.Player->InputKey(FInputKeyEventArgs::CreateSimulated(Key, IE_Pressed, 1.0f))
```

<a id="sym-187030"></a>

## AKeyIsReleased

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 279 · function

```
void AKeyIsReleased(UControllablePlayer & PlayerData,FKey Key)
```

AST · строки 279–289

```
281 Если (Key.IsAnalog())
283   Вызывает PlayerData.Player->InputKey(FInputKeyEventArgs::CreateSimulated(Key, IE_Axis, 0.0f))
285 Иначе
287   Вызывает PlayerData.Player->InputKey(FInputKeyEventArgs::CreateSimulated(Key, IE_Released, 0.0f))
```

<a id="sym-187031"></a>

## AnInputIsInjected

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 291 · function

```
void AnInputIsInjected(UControllablePlayer & PlayerData,FName ActionName,FInputActionValue Value)
```

AST · строки 291–297

```
293 Если (UInputAction* Action = FInputTestHelper::FindAction(PlayerData, ActionName))
295   Вызывает PlayerData.PlayerInput->InjectInputForAction(Action, Value)
```

<a id="sym-187032"></a>

## InputIsTicked

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 299 · function

```
void InputIsTicked(UControllablePlayer & PlayerData,float Delta)
```

AST · строки 299–313

```
302 Перебор — for (TPair<FName, FBindingTargets>& BindingPair : PlayerData.BindingTargets)
304   Объявляет — FBindingTargets& BindingTarget = BindingPair.Value;
305   Записывает в BindingTarget.Started->bTriggered значение false
306   Записывает в BindingTarget.Ongoing->bTriggered значение false
307   Записывает в BindingTarget.Canceled->bTriggered значение false
308   Записывает в BindingTarget.Completed->bTriggered значение false
309   Записывает в BindingTarget.Triggered->bTriggered значение false
312 Вызывает PlayerData.Player->PlayerTick(Delta)
```

<a id="sym-187033"></a>

## FInputTestHelper::FindContext

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 315 · function

```
UInputMappingContext * FInputTestHelper::FindContext(UControllablePlayer & Data,FName ContextName)
```

AST · строки 315–319

```
317 Объявляет — TObjectPtr<UInputMappingContext>* Context = Data.InputContext.Find(ContextName);
318 Возвращает Context ? *Context : nullptr
```

<a id="sym-187034"></a>

## FInputTestHelper::FindAction

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 321 · function

```
UInputAction * FInputTestHelper::FindAction(UControllablePlayer & Data,FName ActionName)
```

AST · строки 321–325

```
323 Объявляет — TObjectPtr<UInputAction>* Action = Data.InputAction.Find(ActionName);
324 Возвращает Action ? *Action : nullptr
```

<a id="sym-187035"></a>

## FInputTestHelper::FindLiveActionMapping

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 327 · function

```
FEnhancedActionKeyMapping * FInputTestHelper::FindLiveActionMapping(UControllablePlayer & Data,FName ActionName,FKey Key)
```

AST · строки 327–333

```
330 Возвращает Data.PlayerInput->EnhancedActionMappings.FindByPredicate([&ActionName, &Key](FEnhancedActionKeyMapping& Test) { return Test.Action->GetFName() == ActionName && Test.Key == Key; })
```

<a id="sym-187036"></a>

## FInputTestHelper::FindLiveActionMapping::__anona1cfe4ec0302

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 330 · function

```
FInputTestHelper::FindLiveActionMapping::__anona1cfe4ec0302(FEnhancedActionKeyMapping& Test)
```

Лямбда AST · строки 330–332

```
330 Захват лямбды — [&ActionName, &Key]
331 Возвращает Test.Action->GetFName() == ActionName && Test.Key == Key
```

<a id="sym-187037"></a>

## FInputTestHelper::HasActionData

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 335 · function

```
bool FInputTestHelper::HasActionData(UControllablePlayer & Data,FName ActionName)
```

AST · строки 335–339

```
337 Объявляет — UInputAction* Action = FInputTestHelper::FindAction(Data, ActionName);
338 Возвращает Action && Data.PlayerInput->ActionInstanceData.Find(Action) != nullptr
```

<a id="sym-187038"></a>

## FInputTestHelper::ResetActionInstanceData

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 341 · function

```
void FInputTestHelper::ResetActionInstanceData(UControllablePlayer & Data)
```

Передаёт управление Data.PlayerInput->ActionInstanceData.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 341–344

```
343 Вызывает Data.PlayerInput->ActionInstanceData.Empty()
```

<a id="sym-187039"></a>

## FInputTestHelper::GetActionData

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 346 · function

```
const FInputActionInstance & FInputTestHelper::GetActionData(UControllablePlayer & Data,FName ActionName)
```

Границы Ctags · строки 346–358

```
348 Если (UInputAction* Action = FInputTestHelper::FindAction(Data, ActionName))
350   Если (FInputActionInstance* EventData = Data.PlayerInput->ActionInstanceData.Find(Action))
352     Возвращает *EventData
356 Объявляет — static FInputActionInstance NoActionData;
357 Возвращает NoActionData
```

<a id="sym-187040"></a>

## FInputTestHelper::HasAppliedInputMappingContext

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.cpp, строка 360 · function

```
bool FInputTestHelper::HasAppliedInputMappingContext(UControllablePlayer & Data,FName ContextName)
```

AST · строки 360–363

```
362 Возвращает Data.PlayerInput->GetAppliedInputContextData().Contains(FInputTestHelper::FindContext(Data, ContextName))
```

<a id="sym-187041"></a>

## UInputBindingTarget::MappingListener

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 26 · function

```
void UInputBindingTarget::MappingListener(const FInputActionInstance & Instance)
```

AST · строки 26–32

```
28 Записывает в bTriggered значение true
29 Записывает в Result значение Instance.GetValue()
30 Записывает в ElapsedTime значение Instance.GetElapsedTime()
31 Записывает в TriggeredTime значение Instance.GetTriggeredTime()
```

<a id="sym-187042"></a>

## FBindingTargets::FBindingTargets

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 40 · prototype

```
FBindingTargets::FBindingTargets()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-187043"></a>

## FBindingTargets::FBindingTargets

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 42 · function

```
FBindingTargets::FBindingTargets(APlayerController * Owner)
```

AST · строки 42–49

```
43 Инициализирует — : Started(NewObject<UInputBindingTarget>((UObject*)Owner)) , Ongoing(NewObject<UInputBindingTarget>((UObject*)Owner)) , Canceled(NewObject<UInputBindingTarget>((UObject*)Owner)) , Completed(NewObject<UInputBindingTarget>((UObject*)Owner)) , Triggered(NewObject<UInputBindingTarget>((UObject*)Owner))
48 Пустое тело функции.
```

<a id="sym-187044"></a>

## UMockedEnhancedInputSubsystem::Init

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 78 · prototype

```
void UMockedEnhancedInputSubsystem::Init(const class UControllablePlayer & PlayerData)
```

[Разбор связанной реализации](symbols-0188.md#sym-187009)

<a id="sym-187045"></a>

## UMockedEnhancedInputSubsystem::GetPlayerInput

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 79 · function

```
UEnhancedPlayerInput * UMockedEnhancedInputSubsystem::GetPlayerInput() const
```

Возвращает результат PlayerInput.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает PlayerInput.Get()
```

<a id="sym-187046"></a>

## UMockedEnhancedInputSubsystem::GetUserSettings

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 80 · prototype

```
UEnhancedInputUserSettings * UMockedEnhancedInputSubsystem::GetUserSettings() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187010)

<a id="sym-187047"></a>

## UMockedEnhancedInputSubsystem::InitalizeUserSettings

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 81 · prototype

```
void UMockedEnhancedInputSubsystem::InitalizeUserSettings()
```

[Разбор связанной реализации](symbols-0188.md#sym-187011)

<a id="sym-187048"></a>

## UMockedEnhancedInputSubsystem::GetContinuouslyInjectedInputs

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 84 · function

```
TMap<TObjectPtr<const UInputAction>,FInjectedInput> & UMockedEnhancedInputSubsystem::GetContinuouslyInjectedInputs()
```

Границы Ctags · строки 84–84

```
84 Возвращает ContinuouslyInjectedInputs
```

<a id="sym-187049"></a>

## UMockInputUserSettings::Initialize

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 97 · prototype

```
void UMockInputUserSettings::Initialize(ULocalPlayer * LP)
```

[Разбор связанной реализации](symbols-0188.md#sym-187012)

Комментарий исходника

```
There won't be an owning local player here so we will override it to avoid unnecessary error logging.
```

<a id="sym-187050"></a>

## UControllablePlayer::IsValid

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 132 · function

```
bool UControllablePlayer::IsValid() const
```

AST · строки 132–132

```
132 Возвращает Player && Subsystem.IsValid() && PlayerInput.IsValid() && InputComponent.IsValid() && UserSettings
```

<a id="sym-187051"></a>

## UTestMappableKeysAction::SetPlayerMappableKeyOptions

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 146 · function

```
void UTestMappableKeysAction::SetPlayerMappableKeyOptions(const FName MappingName)
```

AST · строки 146–150

```
148 Записывает в PlayerMappableKeySettings значение NewObject<UPlayerMappableKeySettings>(this, TEXT("TestMappingSettings"))
149 Записывает в PlayerMappableKeySettings->Name значение MappingName
```

<a id="sym-187052"></a>

## FInputTestHelper::TestNoTrigger

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 176 · function

```
bool FInputTestHelper::TestNoTrigger(UControllablePlayer & Data,FName ActionName)
```

AST · строки 176–180

```
178 Объявляет — FBindingTargets& BindingTargets = Data.BindingTargets[ActionName];
179 Возвращает !(BindingTargets.Started->bTriggered | BindingTargets.Ongoing->bTriggered | BindingTargets.Canceled->bTriggered | BindingTargets.Completed->bTriggered | BindingTargets.Triggered->bTriggered)
```

<a id="sym-187053"></a>

## FInputTestHelper::TestStarted

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 182 · function

```
bool FInputTestHelper::TestStarted(UControllablePlayer & Data,FName ActionName)
```

AST · строки 182–185

```
184 Возвращает Data.BindingTargets[ActionName].Started->bTriggered
```

<a id="sym-187054"></a>

## FInputTestHelper::TestOngoing

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 188 · function

```
bool FInputTestHelper::TestOngoing(UControllablePlayer & Data,FName ActionName)
```

AST · строки 188–191

```
190 Возвращает Data.BindingTargets[ActionName].Ongoing->bTriggered
```

<a id="sym-187055"></a>

## FInputTestHelper::TestCanceled

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 193 · function

```
bool FInputTestHelper::TestCanceled(UControllablePlayer & Data,FName ActionName)
```

AST · строки 193–196

```
195 Возвращает Data.BindingTargets[ActionName].Canceled->bTriggered
```

<a id="sym-187056"></a>

## FInputTestHelper::TestCompleted

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 198 · function

```
bool FInputTestHelper::TestCompleted(UControllablePlayer & Data,FName ActionName)
```

AST · строки 198–201

```
200 Возвращает Data.BindingTargets[ActionName].Completed->bTriggered
```

<a id="sym-187057"></a>

## FInputTestHelper::TestTriggered

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 203 · function

```
bool FInputTestHelper::TestTriggered(UControllablePlayer & Data,FName ActionName)
```

AST · строки 203–206

```
205 Возвращает Data.BindingTargets[ActionName].Triggered->bTriggered
```

<a id="sym-187058"></a>

## FInputTestHelper::GetStarted

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 212 · function

```
T FInputTestHelper::GetStarted(UControllablePlayer & Data,FName ActionName)
```

AST · строки 212–215

```
214 Возвращает Data.BindingTargets[ActionName].Started->Result.Get<T>()
```

<a id="sym-187059"></a>

## FInputTestHelper::GetOngoing

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 218 · function

```
T FInputTestHelper::GetOngoing(UControllablePlayer & Data,FName ActionName)
```

AST · строки 218–221

```
220 Возвращает Data.BindingTargets[ActionName].Ongoing->Result.Get<T>()
```

<a id="sym-187060"></a>

## FInputTestHelper::GetCanceled

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 224 · function

```
T FInputTestHelper::GetCanceled(UControllablePlayer & Data,FName ActionName)
```

AST · строки 224–227

```
226 Возвращает Data.BindingTargets[ActionName].Canceled->Result.Get<T>()
```

<a id="sym-187061"></a>

## FInputTestHelper::GetCompleted

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 230 · function

```
T FInputTestHelper::GetCompleted(UControllablePlayer & Data,FName ActionName)
```

AST · строки 230–233

```
232 Возвращает Data.BindingTargets[ActionName].Completed->Result.Get<T>()
```

<a id="sym-187062"></a>

## FInputTestHelper::GetTriggered

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 236 · function

```
T FInputTestHelper::GetTriggered(UControllablePlayer & Data,FName ActionName)
```

AST · строки 236–239

```
238 Возвращает Data.BindingTargets[ActionName].Triggered->Result.Get<T>()
```

<a id="sym-187063"></a>

## FInputTestHelper::FindContext

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 241 · prototype

```
UInputMappingContext * FInputTestHelper::FindContext(UControllablePlayer & Data,FName ContextName)
```

[Разбор связанной реализации](symbols-0188.md#sym-187033)

<a id="sym-187064"></a>

## FInputTestHelper::FindAction

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 242 · prototype

```
UInputAction * FInputTestHelper::FindAction(UControllablePlayer & Data,FName ActionName)
```

[Разбор связанной реализации](symbols-0188.md#sym-187034)

<a id="sym-187065"></a>

## FInputTestHelper::FindLiveActionMapping

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 243 · prototype

```
FEnhancedActionKeyMapping * FInputTestHelper::FindLiveActionMapping(UControllablePlayer & Data,FName ActionName,FKey Key)
```

[Разбор связанной реализации](symbols-0188.md#sym-187035)

<a id="sym-187066"></a>

## FInputTestHelper::HasActionData

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 245 · prototype

```
bool FInputTestHelper::HasActionData(UControllablePlayer & Data,FName ActionName)
```

[Разбор связанной реализации](symbols-0188.md#sym-187037)

<a id="sym-187067"></a>

## FInputTestHelper::ResetActionInstanceData

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 247 · prototype

```
void FInputTestHelper::ResetActionInstanceData(UControllablePlayer & Data)
```

[Разбор связанной реализации](symbols-0188.md#sym-187038)

<a id="sym-187068"></a>

## FInputTestHelper::GetActionData

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 249 · prototype

```
const struct FInputActionInstance & FInputTestHelper::GetActionData(UControllablePlayer & Data,FName ActionName)
```

[Разбор связанной реализации](symbols-0188.md#sym-187039)

<a id="sym-187069"></a>

## FInputTestHelper::HasAppliedInputMappingContext

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 251 · prototype

```
bool FInputTestHelper::HasAppliedInputMappingContext(UControllablePlayer & Data,FName ContextName)
```

[Разбор связанной реализации](symbols-0188.md#sym-187040)

<a id="sym-187070"></a>

## AnEmptyWorld

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 264 · prototype

```
UWorld * AnEmptyWorld()
```

[Разбор связанной реализации](symbols-0188.md#sym-187013)

<a id="sym-187071"></a>

## AControllablePlayer

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 265 · prototype

```
UControllablePlayer & AControllablePlayer(UWorld * World)
```

[Разбор связанной реализации](symbols-0188.md#sym-187014)

<a id="sym-187072"></a>

## AnInputContextIsAppliedToAPlayer

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 266 · prototype

```
UInputMappingContext * AnInputContextIsAppliedToAPlayer(UControllablePlayer & PlayerData,FName ContextName,int32 WithPriority)
```

[Разбор связанной реализации](symbols-0188.md#sym-187015)

<a id="sym-187073"></a>

## AnInputContextWithTrackingModeIsAppliedToAPlayer

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 267 · prototype

```
UInputMappingContext * AnInputContextWithTrackingModeIsAppliedToAPlayer(UControllablePlayer & PlayerData,FName ContextName,int32 WithPriority,EMappingContextRegistrationTrackingMode TrackingMode)
```

[Разбор связанной реализации](symbols-0188.md#sym-187016)

<a id="sym-187074"></a>

## AnInputContextIsReappliedToAPlayer

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 268 · prototype

```
UInputMappingContext * AnInputContextIsReappliedToAPlayer(UControllablePlayer & PlayerData,FName ContextName,int32 WithPriority)
```

[Разбор связанной реализации](symbols-0188.md#sym-187018)

<a id="sym-187075"></a>

## AnInputContextIsRemovedFromAPlayer

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 269 · prototype

```
UInputMappingContext * AnInputContextIsRemovedFromAPlayer(UControllablePlayer & PlayerData,FName ContextName)
```

[Разбор связанной реализации](symbols-0188.md#sym-187019)

<a id="sym-187076"></a>

## AnInputAction

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 270 · prototype

```
UInputAction * AnInputAction(UControllablePlayer & PlayerData,FName ActionName,EInputActionValueType ValueType)
```

[Разбор связанной реализации](symbols-0188.md#sym-187020)

<a id="sym-187077"></a>

## AnActionIsMappedToAKey

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 271 · prototype

```
FEnhancedActionKeyMapping & AnActionIsMappedToAKey(UControllablePlayer & PlayerData,FName ContextName,FName ActionName,FKey Key)
```

[Разбор связанной реализации](symbols-0188.md#sym-187022)

<a id="sym-187078"></a>

## AModifierIsAppliedToAnAction

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 273 · prototype

```
UInputModifier * AModifierIsAppliedToAnAction(UControllablePlayer & PlayerData,class UInputModifier * Modifier,FName ActionName)
```

[Разбор связанной реализации](symbols-0188.md#sym-187023)

<a id="sym-187079"></a>

## AModifierIsAppliedToAnActionMapping

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 274 · prototype

```
UInputModifier * AModifierIsAppliedToAnActionMapping(UControllablePlayer & PlayerData,class UInputModifier * Modifier,FName ContextName,FName ActionName,FKey Key)
```

[Разбор связанной реализации](symbols-0188.md#sym-187024)

<a id="sym-187080"></a>

## ATriggerIsAppliedToAnAction

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 275 · prototype

```
UInputTrigger * ATriggerIsAppliedToAnAction(UControllablePlayer & PlayerData,class UInputTrigger * Trigger,FName ActionName)
```

[Разбор связанной реализации](symbols-0188.md#sym-187026)

<a id="sym-187081"></a>

## ATriggerIsAppliedToAnActionMapping

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 276 · prototype

```
UInputTrigger * ATriggerIsAppliedToAnActionMapping(UControllablePlayer & PlayerData,class UInputTrigger * Trigger,FName ContextName,FName ActionName,FKey Key)
```

[Разбор связанной реализации](symbols-0188.md#sym-187027)

<a id="sym-187082"></a>

## AKeyIsActuated

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 277 · prototype

```
void AKeyIsActuated(UControllablePlayer & PlayerData,FKey Key,float Delta=1.f)
```

[Разбор связанной реализации](symbols-0188.md#sym-187029)

<a id="sym-187083"></a>

## AKeyIsReleased

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 278 · prototype

```
void AKeyIsReleased(UControllablePlayer & PlayerData,FKey Key)
```

[Разбор связанной реализации](symbols-0188.md#sym-187030)

<a id="sym-187084"></a>

## AnInputIsInjected

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 279 · prototype

```
void AnInputIsInjected(UControllablePlayer & PlayerData,FName ActionName,FInputActionValue Value)
```

[Разбор связанной реализации](symbols-0188.md#sym-187031)

<a id="sym-187085"></a>

## InputIsTicked

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 280 · prototype

```
void InputIsTicked(UControllablePlayer & PlayerData,float Delta=1.f/60.f)
```

[Разбор связанной реализации](symbols-0188.md#sym-187032)

<a id="sym-187086"></a>

## PressingKeyDoesNotTrigger

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 284 · function

```
bool PressingKeyDoesNotTrigger(UControllablePlayer & Data,FName ActionName)
```

Возвращает результат FInputTestHelper::TestNoTrigger с аргументами Data, ActionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–284

```
284 Возвращает FInputTestHelper::TestNoTrigger(Data, ActionName)
```

<a id="sym-187087"></a>

## PressingKeyTriggersStarted

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 285 · function

```
bool PressingKeyTriggersStarted(UControllablePlayer & Data,FName ActionName)
```

Возвращает результат FInputTestHelper::TestStarted с аргументами Data, ActionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–285

```
285 Возвращает FInputTestHelper::TestStarted(Data, ActionName)
```

<a id="sym-187088"></a>

## PressingKeyTriggersOngoing

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 286 · function

```
bool PressingKeyTriggersOngoing(UControllablePlayer & Data,FName ActionName)
```

Возвращает результат FInputTestHelper::TestOngoing с аргументами Data, ActionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–286

```
286 Возвращает FInputTestHelper::TestOngoing(Data, ActionName)
```

<a id="sym-187089"></a>

## PressingKeyTriggersCanceled

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 287 · function

```
bool PressingKeyTriggersCanceled(UControllablePlayer & Data,FName ActionName)
```

Возвращает результат FInputTestHelper::TestCanceled с аргументами Data, ActionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–287

```
287 Возвращает FInputTestHelper::TestCanceled(Data, ActionName)
```

<a id="sym-187090"></a>

## PressingKeyTriggersCompleted

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 288 · function

```
bool PressingKeyTriggersCompleted(UControllablePlayer & Data,FName ActionName)
```

Возвращает результат FInputTestHelper::TestCompleted с аргументами Data, ActionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–288

```
288 Возвращает FInputTestHelper::TestCompleted(Data, ActionName)
```

<a id="sym-187091"></a>

## PressingKeyTriggersAction

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 289 · function

```
bool PressingKeyTriggersAction(UControllablePlayer & Data,FName ActionName)
```

Возвращает результат FInputTestHelper::TestTriggered с аргументами Data, ActionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–289

```
289 Возвращает FInputTestHelper::TestTriggered(Data, ActionName)
```

<a id="sym-187092"></a>

## HoldingKeyDoesNotTrigger

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 291 · function

```
bool HoldingKeyDoesNotTrigger(UControllablePlayer & Data,FName ActionName)
```

Возвращает результат FInputTestHelper::TestNoTrigger с аргументами Data, ActionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 291–291

```
291 Возвращает FInputTestHelper::TestNoTrigger(Data, ActionName)
```

<a id="sym-187093"></a>

## HoldingKeyTriggersStarted

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 292 · function

```
bool HoldingKeyTriggersStarted(UControllablePlayer & Data,FName ActionName)
```

Возвращает результат FInputTestHelper::TestStarted с аргументами Data, ActionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–292

```
292 Возвращает FInputTestHelper::TestStarted(Data, ActionName)
```

<a id="sym-187094"></a>

## HoldingKeyTriggersOngoing

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 293 · function

```
bool HoldingKeyTriggersOngoing(UControllablePlayer & Data,FName ActionName)
```

Возвращает результат FInputTestHelper::TestOngoing с аргументами Data, ActionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–293

```
293 Возвращает FInputTestHelper::TestOngoing(Data, ActionName)
```

<a id="sym-187095"></a>

## HoldingKeyTriggersCanceled

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 294 · function

```
bool HoldingKeyTriggersCanceled(UControllablePlayer & Data,FName ActionName)
```

Возвращает результат FInputTestHelper::TestCanceled с аргументами Data, ActionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–294

```
294 Возвращает FInputTestHelper::TestCanceled(Data, ActionName)
```

<a id="sym-187096"></a>

## HoldingKeyTriggersCompleted

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 295 · function

```
bool HoldingKeyTriggersCompleted(UControllablePlayer & Data,FName ActionName)
```

Возвращает результат FInputTestHelper::TestCompleted с аргументами Data, ActionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–295

```
295 Возвращает FInputTestHelper::TestCompleted(Data, ActionName)
```

<a id="sym-187097"></a>

## HoldingKeyTriggersAction

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 296 · function

```
bool HoldingKeyTriggersAction(UControllablePlayer & Data,FName ActionName)
```

Возвращает результат FInputTestHelper::TestTriggered с аргументами Data, ActionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–296

```
296 Возвращает FInputTestHelper::TestTriggered(Data, ActionName)
```

<a id="sym-187098"></a>

## ReleasingKeyDoesNotTrigger

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 298 · function

```
bool ReleasingKeyDoesNotTrigger(UControllablePlayer & Data,FName ActionName)
```

Возвращает результат FInputTestHelper::TestNoTrigger с аргументами Data, ActionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–298

```
298 Возвращает FInputTestHelper::TestNoTrigger(Data, ActionName)
```

<a id="sym-187099"></a>

## ReleasingKeyTriggersStarted

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 299 · function

```
bool ReleasingKeyTriggersStarted(UControllablePlayer & Data,FName ActionName)
```

Возвращает результат FInputTestHelper::TestStarted с аргументами Data, ActionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–299

```
299 Возвращает FInputTestHelper::TestStarted(Data, ActionName)
```

<a id="sym-187100"></a>

## ReleasingKeyTriggersOngoing

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 300 · function

```
bool ReleasingKeyTriggersOngoing(UControllablePlayer & Data,FName ActionName)
```

Возвращает результат FInputTestHelper::TestOngoing с аргументами Data, ActionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–300

```
300 Возвращает FInputTestHelper::TestOngoing(Data, ActionName)
```

<a id="sym-187101"></a>

## ReleasingKeyTriggersCanceled

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 301 · function

```
bool ReleasingKeyTriggersCanceled(UControllablePlayer & Data,FName ActionName)
```

Возвращает результат FInputTestHelper::TestCanceled с аргументами Data, ActionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–301

```
301 Возвращает FInputTestHelper::TestCanceled(Data, ActionName)
```

<a id="sym-187102"></a>

## ReleasingKeyTriggersCompleted

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 302 · function

```
bool ReleasingKeyTriggersCompleted(UControllablePlayer & Data,FName ActionName)
```

Возвращает результат FInputTestHelper::TestCompleted с аргументами Data, ActionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–302

```
302 Возвращает FInputTestHelper::TestCompleted(Data, ActionName)
```

<a id="sym-187103"></a>

## ReleasingKeyTriggersAction

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 303 · function

```
bool ReleasingKeyTriggersAction(UControllablePlayer & Data,FName ActionName)
```

Возвращает результат FInputTestHelper::TestTriggered с аргументами Data, ActionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–303

```
303 Возвращает FInputTestHelper::TestTriggered(Data, ActionName)
```

<a id="sym-187104"></a>

## InputContextIsApplied

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 305 · function

```
bool InputContextIsApplied(UControllablePlayer & Data,FName ContextName)
```

Возвращает результат FInputTestHelper::HasAppliedInputMappingContext с аргументами Data, ContextName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–305

```
305 Возвращает FInputTestHelper::HasAppliedInputMappingContext(Data, ContextName)
```

<a id="sym-187105"></a>

## InputContextIsNotApplied

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTestFramework.h, строка 306 · function

```
bool InputContextIsNotApplied(UControllablePlayer & Data,FName ContextName)
```

AST · строки 306–306

```
306 Возвращает !FInputTestHelper::HasAppliedInputMappingContext(Data, ContextName)
```

<a id="sym-187106"></a>

## ABasicTriggerExtTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTriggerExtendedTest.cpp, строка 16 · function

```
T * ABasicTriggerExtTest(FAutomationTestBase * Test,UControllablePlayer * & OutData)
```

AST · строки 16–34

```
18 Объявляет — UWorld* World = GIVEN(AnEmptyWorld());
21 Объявляет — UControllablePlayer& Data = AND(AControllablePlayer(World));
23 Вызывает Test->TestTrue(TEXT("Controllable Player is valid"), Data.IsValid())
25 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, TestContext, 0))
26 Вызывает AND(AnInputAction(Data, TestAction, EInputActionValueType::Boolean))
27 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestKey))
29 Объявляет — T* TriggerInstance = Cast<T>(ATriggerIsAppliedToAnAction(Data, NewObject<T>(), TestAction));
30 Вызывает Test->TestNotNull(TEXT("Trigger instance created"), TriggerInstance)
32 Записывает в OutData значение &Data
33 Возвращает TriggerInstance
```

<a id="sym-187107"></a>

## FInputIntegrationTriggerPulseTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTriggerExtendedTest.cpp, строка 42 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputIntegrationTriggerPulseTest,"Input.Integration.Triggers.Pulse",BasicTriggerExtTestFlags)bool FInputIntegrationTriggerPulseTest::RunTest(const FString & Parameters)
```

AST · строки 42–172

```
44 Объявляет — const float FrameTime = 1.f / 60.f;
47 Объявляет — const int32 IntervalFrames = 30;
48 Объявляет — const float Interval = FrameTime * (IntervalFrames - 0.5f);
57 Объявляет — UControllablePlayer* DataPtr = nullptr;
58 Объявляет — UInputTriggerPulse* Pulse = ABasicTriggerExtTest<UInputTriggerPulse>(this, DataPtr);
59 Вызывает check(Pulse && DataPtr)
60 Объявляет — UControllablePlayer& Data = *DataPtr;
62 Записывает в Pulse->bTriggerOnStart значение true
63 Записывает в Pulse->Interval значение Interval
64 Записывает в Pulse->TriggerLimit значение 0
67 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
68 Вызывает AND(InputIsTicked(Data, FrameTime))
69 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
72 Цикл — for (int32 Frame = 1; Frame < IntervalFrames - 1; ++Frame)
74   Вызывает WHEN(InputIsTicked(Data, FrameTime))
75   Вызывает THEN(HoldingKeyTriggersOngoing(Data, TestAction))
79 Вызывает WHEN(InputIsTicked(Data, FrameTime))
80 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
83 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
84 Вызывает AND(InputIsTicked(Data, FrameTime))
85 Вызывает THEN(ReleasingKeyTriggersCompleted(Data, TestAction))
95 Объявляет — UControllablePlayer* DataPtr = nullptr;
96 Объявляет — UInputTriggerPulse* Pulse = ABasicTriggerExtTest<UInputTriggerPulse>(this, DataPtr);
97 Вызывает check(Pulse && DataPtr)
98 Объявляет — UControllablePlayer& Data = *DataPtr;
100 Записывает в Pulse->bTriggerOnStart значение false
101 Записывает в Pulse->Interval значение Interval
102 Записывает в Pulse->TriggerLimit значение 0
106 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
107 Вызывает AND(InputIsTicked(Data, FrameTime))
108 Вызывает THEN(PressingKeyTriggersStarted(Data, TestAction))
111 Цикл — for (int32 Frame = 1; Frame < IntervalFrames - 1; ++Frame)
113   Вызывает WHEN(InputIsTicked(Data, FrameTime))
114   Вызывает THEN(HoldingKeyTriggersOngoing(Data, TestAction))
118 Вызывает WHEN(InputIsTicked(Data, FrameTime))
119 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
122 Цикл — for (int32 Frame = 0; Frame < IntervalFrames - 1; ++Frame)
124   Вызывает WHEN(InputIsTicked(Data, FrameTime))
125   Вызывает THEN(HoldingKeyTriggersOngoing(Data, TestAction))
129 Вызывает WHEN(InputIsTicked(Data, FrameTime))
130 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
137 Объявляет — UControllablePlayer* DataPtr = nullptr;
138 Объявляет — UInputTriggerPulse* Pulse = ABasicTriggerExtTest<UInputTriggerPulse>(this, DataPtr);
139 Вызывает check(Pulse && DataPtr)
140 Объявляет — UControllablePlayer& Data = *DataPtr;
142 Записывает в Pulse->bTriggerOnStart значение true
143 Записывает в Pulse->Interval значение Interval
144 Записывает в Pulse->TriggerLimit значение 2
147 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
148 Вызывает AND(InputIsTicked(Data, FrameTime))
149 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
152 Цикл — for (int32 Frame = 1; Frame < IntervalFrames - 1; ++Frame)
154   Вызывает WHEN(InputIsTicked(Data, FrameTime))
155   Вызывает THEN(HoldingKeyTriggersOngoing(Data, TestAction))
159 Вызывает WHEN(InputIsTicked(Data, FrameTime))
160 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
163 Вызывает WHEN(InputIsTicked(Data, FrameTime))
164 Вызывает THEN(HoldingKeyTriggersCompleted(Data, TestAction))
167 Вызывает WHEN(InputIsTicked(Data, FrameTime))
168 Вызывает THEN(HoldingKeyDoesNotTrigger(Data, TestAction))
171 Возвращает true
```

<a id="sym-187108"></a>

## FInputIntegrationTriggerHoldOneShotTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTriggerExtendedTest.cpp, строка 180 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputIntegrationTriggerHoldOneShotTest,"Input.Integration.Triggers.Hold.OneShot",BasicTriggerExtTestFlags)bool FInputIntegrationTriggerHoldOneShotTest::RunTest(const FString & Parameters)
```

AST · строки 180–250

```
182 Объявляет — const float FrameTime = 1.f / 60.f;
183 Объявляет — const int32 HoldFrames = 30;
185 Объявляет — UControllablePlayer* DataPtr = nullptr;
186 Объявляет — UInputTriggerHold* HoldTrigger = ABasicTriggerExtTest<UInputTriggerHold>(this, DataPtr);
187 Вызывает check(HoldTrigger && DataPtr)
188 Объявляет — UControllablePlayer& Data = *DataPtr;
190 Записывает в HoldTrigger->HoldTimeThreshold значение FrameTime * HoldFrames
191 Записывает в HoldTrigger->bIsOneShot значение true
198 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
199 Вызывает AND(InputIsTicked(Data, FrameTime))
200 Вызывает THEN(PressingKeyTriggersStarted(Data, TestAction))
203 Цикл — for (int32 Frame = 1; Frame < HoldFrames - 1; ++Frame)
205   Вызывает WHEN(InputIsTicked(Data, FrameTime))
206   Вызывает THEN(HoldingKeyTriggersOngoing(Data, TestAction))
210 Вызывает WHEN(InputIsTicked(Data, FrameTime))
211 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
215 Вызывает WHEN(InputIsTicked(Data, FrameTime))
216 Вызывает THEN(HoldingKeyTriggersCompleted(Data, TestAction))
219 Вызывает WHEN(InputIsTicked(Data, FrameTime))
220 Вызывает THEN(HoldingKeyDoesNotTrigger(Data, TestAction))
223 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
224 Вызывает AND(InputIsTicked(Data, FrameTime))
225 Вызывает THEN(ReleasingKeyDoesNotTrigger(Data, TestAction))
230 Вызывает InputIsTicked(Data, FrameTime)
232 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
233 Вызывает AND(InputIsTicked(Data, FrameTime))
234 Вызывает THEN(PressingKeyTriggersStarted(Data, TestAction))
236 Цикл — for (int32 Frame = 1; Frame < HoldFrames - 1; ++Frame)
238   Вызывает WHEN(InputIsTicked(Data, FrameTime))
239   Вызывает THEN(HoldingKeyTriggersOngoing(Data, TestAction))
242 Вызывает WHEN(InputIsTicked(Data, FrameTime))
243 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
246 Вызывает WHEN(InputIsTicked(Data, FrameTime))
247 Вызывает THEN(HoldingKeyTriggersCompleted(Data, TestAction))
249 Возвращает true
```

<a id="sym-187109"></a>

## FInputIntegrationTriggerHoldAndReleaseTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTriggerExtendedTest.cpp, строка 258 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputIntegrationTriggerHoldAndReleaseTest,"Input.Integration.Triggers.HoldAndRelease",BasicTriggerExtTestFlags)bool FInputIntegrationTriggerHoldAndReleaseTest::RunTest(const FString & Parameters)
```

AST · строки 258–340

```
260 Объявляет — const float FrameTime = 1.f / 60.f;
261 Объявляет — const int32 HoldFrames = 30;
263 Объявляет — UControllablePlayer* DataPtr = nullptr;
264 Объявляет — UInputTriggerHoldAndRelease* HARTrigger = ABasicTriggerExtTest<UInputTriggerHoldAndRelease>(this, DataPtr);
265 Вызывает check(HARTrigger && DataPtr)
266 Объявляет — UControllablePlayer& Data = *DataPtr;
268 Записывает в HARTrigger->HoldTimeThreshold значение FrameTime * HoldFrames
274 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
275 Вызывает AND(InputIsTicked(Data, FrameTime))
276 Вызывает THEN(PressingKeyTriggersStarted(Data, TestAction))
279 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
280 Вызывает AND(InputIsTicked(Data, FrameTime))
281 Вызывает THEN(ReleasingKeyTriggersCanceled(Data, TestAction))
284 Вызывает WHEN(InputIsTicked(Data, FrameTime))
285 Вызывает THEN(ReleasingKeyDoesNotTrigger(Data, TestAction))
290 Вызывает InputIsTicked(Data, FrameTime)
292 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
293 Вызывает AND(InputIsTicked(Data, FrameTime))
294 Вызывает THEN(PressingKeyTriggersStarted(Data, TestAction))
296 Цикл — for (int32 Frame = 1; Frame < HoldFrames - 1; ++Frame)
298   Вызывает WHEN(InputIsTicked(Data, FrameTime))
299   Вызывает THEN(HoldingKeyTriggersOngoing(Data, TestAction))
303 Вызывает WHEN(InputIsTicked(Data, FrameTime))
304 Вызывает THEN(HoldingKeyTriggersOngoing(Data, TestAction))
307 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
308 Вызывает AND(InputIsTicked(Data, FrameTime))
309 Вызывает THEN(ReleasingKeyTriggersAction(Data, TestAction))
312 Вызывает WHEN(InputIsTicked(Data, FrameTime))
313 Вызывает THEN(ReleasingKeyTriggersCompleted(Data, TestAction))
315 Вызывает WHEN(InputIsTicked(Data, FrameTime))
316 Вызывает THEN(ReleasingKeyDoesNotTrigger(Data, TestAction))
321 Вызывает InputIsTicked(Data, FrameTime)
323 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
324 Вызывает AND(InputIsTicked(Data, FrameTime))
325 Вызывает THEN(PressingKeyTriggersStarted(Data, TestAction))
328 Цикл — for (int32 Frame = 1; Frame < HoldFrames + 10; ++Frame)
330   Вызывает WHEN(InputIsTicked(Data, FrameTime))
331   Вызывает THEN(HoldingKeyTriggersOngoing(Data, TestAction))
335 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
336 Вызывает AND(InputIsTicked(Data, FrameTime))
337 Вызывает THEN(ReleasingKeyTriggersAction(Data, TestAction))
339 Возвращает true
```

<a id="sym-187110"></a>

## FInputIntegrationTriggerTapTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTriggerExtendedTest.cpp, строка 348 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputIntegrationTriggerTapTest,"Input.Integration.Triggers.Tap",BasicTriggerExtTestFlags)bool FInputIntegrationTriggerTapTest::RunTest(const FString & Parameters)
```

AST · строки 348–428

```
350 Объявляет — const float FrameTime = 1.f / 60.f;
352 Объявляет — const int32 TapWindowFrames = 10;
353 Объявляет — const float TapThreshold = FrameTime * TapWindowFrames;
355 Объявляет — UControllablePlayer* DataPtr = nullptr;
356 Объявляет — UInputTriggerTap* TapTrigger = ABasicTriggerExtTest<UInputTriggerTap>(this, DataPtr);
357 Вызывает check(TapTrigger && DataPtr)
358 Объявляет — UControllablePlayer& Data = *DataPtr;
360 Записывает в TapTrigger->TapReleaseTimeThreshold значение TapThreshold
365 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
366 Вызывает AND(InputIsTicked(Data, FrameTime))
367 Вызывает THEN(PressingKeyTriggersStarted(Data, TestAction))
369 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
370 Вызывает AND(InputIsTicked(Data, FrameTime))
371 Вызывает THEN(ReleasingKeyTriggersAction(Data, TestAction))
373 Вызывает WHEN(InputIsTicked(Data, FrameTime))
374 Вызывает THEN(ReleasingKeyTriggersCompleted(Data, TestAction))
376 Вызывает InputIsTicked(Data, FrameTime)
382 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
383 Вызывает AND(InputIsTicked(Data, FrameTime))
384 Вызывает THEN(PressingKeyTriggersStarted(Data, TestAction))
386 Цикл — for (int32 Frame = 1; Frame < TapWindowFrames - 1; ++Frame)
388   Вызывает WHEN(InputIsTicked(Data, FrameTime))
389   Вызывает THEN(HoldingKeyTriggersOngoing(Data, TestAction))
392 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
393 Вызывает AND(InputIsTicked(Data, FrameTime))
394 Вызывает THEN(ReleasingKeyTriggersAction(Data, TestAction))
396 Вызывает InputIsTicked(Data, FrameTime)
404 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
405 Вызывает AND(InputIsTicked(Data, FrameTime))
406 Вызывает THEN(PressingKeyTriggersStarted(Data, TestAction))
411 Цикл — for (int32 Frame = 1; Frame < TapWindowFrames - 1; ++Frame)
413   Вызывает WHEN(InputIsTicked(Data, FrameTime))
414   Вызывает THEN(HoldingKeyTriggersOngoing(Data, TestAction))
415   Вызывает AND(TestFalse(TEXT("Tap: Triggered should not fire while holding within window"), FInputTestHelper::TestTriggered(Data, TestAction)))
419 Вызывает WHEN(InputIsTicked(Data, FrameTime))
420 Вызывает TestFalse(TEXT("Tap: Triggered must not fire after window expires"), FInputTestHelper::TestTriggered(Data, TestAction))
423 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
424 Вызывает AND(InputIsTicked(Data, FrameTime))
425 Вызывает TestFalse(TEXT("Tap: Triggered must not fire on release after window"), FInputTestHelper::TestTriggered(Data, TestAction))
427 Возвращает true
```

<a id="sym-187111"></a>

## FInputTriggerChordBlockerTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTriggerExtendedTest.cpp, строка 436 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputTriggerChordBlockerTest,"Input.Triggers.Chords.Blocker",BasicTriggerExtTestFlags)bool FInputTriggerChordBlockerTest::RunTest(const FString & Parameters)
```

AST · строки 436–503

```
448 Объявляет — UWorld* World = GIVEN(AnEmptyWorld());
451 Объявляет — UControllablePlayer& Data = AND(AControllablePlayer(World));
453 Вызывает TestTrue(TEXT("Controllable Player is valid"), Data.IsValid())
455 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, TestContext, 0))
456 Вызывает AND(AnInputAction(Data, TestAction, EInputActionValueType::Boolean))
457 Вызывает AND(AnInputAction(Data, TestAction2, EInputActionValueType::Boolean))
459 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestKey))
460 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction2, TestKey2))
465 Вызывает AND(ATriggerIsAppliedToAnAction(Data, NewObject<UInputTriggerDown>(), TestAction))
468 Объявляет — UInputTriggerChordBlocker* Blocker = AND(Cast<UInputTriggerChordBlocker>(ATriggerIsAppliedToAnAction(Data, NewObject<UInputTriggerChordBlocker>(), TestAction)));
470 Вызывает TestNotNull(TEXT("ChordBlocker created"), Blocker)
471 Записывает в Blocker->ChordAction значение FInputTestHelper::FindAction(Data, TestAction2)
472 Вызывает TestNotNull(TEXT("ChordAction assigned to blocker"), Blocker->ChordAction.Get())
475 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
476 Вызывает AND(InputIsTicked(Data))
477 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
478 Вызывает AND(FInputTestHelper::TestNoTrigger(Data, TestAction2))
482 Вызывает WHEN(AKeyIsActuated(Data, TestKey2))
483 Вызывает AND(InputIsTicked(Data))
484 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction2))
485 Вызывает AND(FInputTestHelper::TestNoTrigger(Data, TestAction))
488 Вызывает WHEN(InputIsTicked(Data))
489 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction2))
490 Вызывает AND(FInputTestHelper::TestNoTrigger(Data, TestAction))
493 Вызывает WHEN(AKeyIsReleased(Data, TestKey2))
494 Вызывает AND(InputIsTicked(Data))
495 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
498 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
499 Вызывает AND(InputIsTicked(Data))
500 Вызывает THEN(ReleasingKeyTriggersCompleted(Data, TestAction))
502 Возвращает true
```

<a id="sym-187112"></a>

## ATrigger

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTriggerTest.cpp, строка 19 · function

```
T * ATrigger()
```

AST · строки 19–22

```
21 Возвращает Cast<T>(TestTrigger = NewObject<T>())
```

<a id="sym-187113"></a>

## TriggerGetsValue

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTriggerTest.cpp, строка 24 · function

```
void TriggerGetsValue(FInputActionValue Value,float DeltaTime=0.f)
```

AST · строки 24–34

```
26 Записывает в LastTestTriggerState значение ETriggerState::None
28 Если (TestTrigger)
31   Записывает в LastTestTriggerState значение TestTrigger->UpdateState(nullptr, Value, DeltaTime)
32   Записывает в TestTrigger->LastValue значение Value
```

<a id="sym-187114"></a>

## FInputTriggerPressedTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTriggerTest.cpp, строка 51 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputTriggerPressedTest,"Input.Triggers.Pressed",BasicTriggerTestFlags)bool FInputTriggerPressedTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 51–77

```
53 Вызывает TRIGGER_SUBTEST("1 - Instant trigger on press")
55 Вызывает GIVEN(ATrigger<UInputTriggerPressed>())
56 Вызывает WHEN(TriggerGetsValue(true))
57 Вызывает THEN(TriggerStateIs(ETriggerState::Triggered))
60 Вызывает TRIGGER_SUBTEST("2 - Trigger stops on release")
62 Вызывает GIVEN(ATrigger<UInputTriggerPressed>())
63 Вызывает WHEN(TriggerGetsValue(true))
64 Вызывает AND(TriggerGetsValue(false))
65 Вызывает THEN(TriggerStateIs(ETriggerState::None))
68 Вызывает TRIGGER_SUBTEST("3 - Trigger stops on hold")
70 Вызывает GIVEN(ATrigger<UInputTriggerPressed>())
71 Вызывает WHEN(TriggerGetsValue(true))
72 Вызывает AND(TriggerGetsValue(true))
73 Вызывает THEN(TriggerStateIs(ETriggerState::None))
76 Возвращает true
```

<a id="sym-187115"></a>

## FInputTriggerDownTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTriggerTest.cpp, строка 81 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputTriggerDownTest,"Input.Triggers.Down",BasicTriggerTestFlags)bool FInputTriggerDownTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 81–111

```
83 Вызывает TRIGGER_SUBTEST("Instant trigger on press")
85 Вызывает GIVEN(ATrigger<UInputTriggerDown>())
86 Вызывает WHEN(TriggerGetsValue(true))
87 Вызывает THEN(TriggerStateIs(ETriggerState::Triggered))
90 Вызывает TRIGGER_SUBTEST("Trigger stops on release")
92 Вызывает GIVEN(ATrigger<UInputTriggerDown>())
93 Вызывает WHEN(TriggerGetsValue(true))
94 Вызывает AND(TriggerGetsValue(false))
95 Вызывает THEN(TriggerStateIs(ETriggerState::None))
98 Вызывает TRIGGER_SUBTEST("Trigger retained on hold")
100 Вызывает GIVEN(ATrigger<UInputTriggerDown>())
101 Вызывает WHEN(TriggerGetsValue(true))
102 Вызывает AND(TriggerGetsValue(true))
103 Вызывает THEN(TriggerStateIs(ETriggerState::Triggered))
106 Вызывает WHEN(TriggerGetsValue(false))
107 Вызывает THEN(TriggerStateIs(ETriggerState::None))
110 Возвращает true
```

<a id="sym-187116"></a>

## FInputTriggerReleasedTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTriggerTest.cpp, строка 115 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputTriggerReleasedTest,"Input.Triggers.Released",BasicTriggerTestFlags)bool FInputTriggerReleasedTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 115–147

```
117 Вызывает TRIGGER_SUBTEST("No trigger on press")
119 Вызывает GIVEN(ATrigger<UInputTriggerReleased>())
120 Вызывает WHEN(TriggerGetsValue(true))
121 Вызывает THEN(TriggerStateIs(ETriggerState::Ongoing))
124 Вызывает TRIGGER_SUBTEST("No trigger on hold")
126 Вызывает WHEN(TriggerGetsValue(true))
127 Вызывает THEN(TriggerStateIs(ETriggerState::Ongoing))
130 Вызывает TRIGGER_SUBTEST("Trigger on release")
132 Вызывает WHEN(TriggerGetsValue(false))
133 Вызывает THEN(TriggerStateIs(ETriggerState::Triggered))
135 Вызывает WHEN(TriggerGetsValue(false))
136 Вызывает THEN(TriggerStateIs(ETriggerState::None))
139 Вызывает TRIGGER_SUBTEST("No trigger for no input")
141 Вызывает GIVEN(ATrigger<UInputTriggerReleased>())
142 Вызывает WHEN(TriggerGetsValue(false))
143 Вызывает THEN(TriggerStateIs(ETriggerState::None))
146 Возвращает true
```

<a id="sym-187117"></a>

## FInputTriggerHoldTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTriggerTest.cpp, строка 152 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputTriggerHoldTest,"Input.Triggers.Hold",DisabledBasicTriggerTestFlags)bool FInputTriggerHoldTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 152–207

```
154 Объявляет — const float FrameTime = 1.f / 60.f;
155 Объявляет — const int HoldFrames = 30;
157 Вызывает TRIGGER_SUBTEST("Release before threshold frame cancels")
159 Записывает в GIVEN(ATrigger<UInputTriggerHold>())->HoldTimeThreshold значение FrameTime * HoldFrames
160 Вызывает WHEN(TriggerGetsValue(true, FrameTime))
161 Вызывает THEN(TriggerStateIs(ETriggerState::Ongoing))
162 Вызывает WHEN(TriggerGetsValue(false, FrameTime))
163 Вызывает THEN(TriggerStateIs(ETriggerState::None))
167 Вызывает TRIGGER_SUBTEST("Holding to threshold fires trigger")
169 Записывает в GIVEN(ATrigger<UInputTriggerHold>())->HoldTimeThreshold значение FrameTime * HoldFrames
170 Вызывает WHEN(TriggerGetsValue(true, FrameTime))
171 Цикл — for (int HoldFrame = 1; HoldFrame < HoldFrames - 1; ++HoldFrame)
173   Вызывает AND(TriggerGetsValue(true, FrameTime))
174   Вызывает THEN(TriggerStateIs(ETriggerState::Ongoing))
176 Вызывает WHEN(TriggerGetsValue(true, FrameTime))
177 Вызывает THEN(TriggerStateIs(ETriggerState::Triggered))
180 Вызывает WHEN(TriggerGetsValue(true, FrameTime))
181 Вызывает THEN(TriggerStateIs(ETriggerState::Triggered))
184 Вызывает WHEN(TriggerGetsValue(false, FrameTime))
185 Вызывает THEN(TriggerStateIs(ETriggerState::None))
188 Вызывает TRIGGER_SUBTEST("One shot trigger")
190 Объявляет — UInputTriggerHold* Trigger = GIVEN(ATrigger<UInputTriggerHold>());
192 Записывает в Trigger->HoldTimeThreshold значение FrameTime * HoldFrames
193 Записывает в Trigger->bIsOneShot значение true
194 Цикл — for (int HoldFrame = 0; HoldFrame < HoldFrames - 1; ++HoldFrame)
196   Вызывает AND(TriggerGetsValue(true, FrameTime))
198 Вызывает WHEN(TriggerGetsValue(true, FrameTime))
199 Вызывает THEN(TriggerStateIs(ETriggerState::Triggered))
202 Вызывает WHEN(TriggerGetsValue(true, FrameTime))
203 Вызывает THEN(TriggerStateIs(ETriggerState::None))
206 Возвращает true
```

<a id="sym-187118"></a>

## FInputTriggerHoldAndReleaseTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTriggerTest.cpp, строка 212 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputTriggerHoldAndReleaseTest,"Input.Triggers.HoldAndRelease",DisabledBasicTriggerTestFlags)bool FInputTriggerHoldAndReleaseTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 212–264

```
214 Объявляет — const float FrameTime = 1.f / 60.f;
215 Объявляет — const int HoldFrames = 30;
217 Вызывает TRIGGER_SUBTEST("Release before threshold frame does not trigger")
219 Записывает в GIVEN(ATrigger<UInputTriggerHoldAndRelease>())->HoldTimeThreshold значение FrameTime * HoldFrames
220 Вызывает WHEN(TriggerGetsValue(true, FrameTime))
221 Вызывает THEN(TriggerStateIs(ETriggerState::Ongoing))
222 Вызывает WHEN(TriggerGetsValue(false, FrameTime))
223 Вызывает THEN(TriggerStateIs(ETriggerState::None))
226 Вызывает TRIGGER_SUBTEST("Holding to threshold frame triggers")
230 Записывает в GIVEN(ATrigger<UInputTriggerHoldAndRelease>())->HoldTimeThreshold значение FrameTime * HoldFrames
231 Цикл — for (int HoldFrame = 0; HoldFrame < HoldFrames - 1; ++HoldFrame)
233   Вызывает WHEN(TriggerGetsValue(true, FrameTime))
234   Вызывает THEN(TriggerStateIs(ETriggerState::Ongoing))
236 Вызывает WHEN(TriggerGetsValue(false, FrameTime))
237 Вызывает THEN(TriggerStateIs(ETriggerState::Triggered))
240 Вызывает WHEN(TriggerGetsValue(false, FrameTime))
241 Вызывает THEN(TriggerStateIs(ETriggerState::None))
245 Вызывает TRIGGER_SUBTEST("Holding beyond threshold frame triggers")
249 Записывает в GIVEN(ATrigger<UInputTriggerHoldAndRelease>())->HoldTimeThreshold значение FrameTime * HoldFrames
250 Цикл — for (int HoldFrame = 0; HoldFrame < HoldFrames; ++HoldFrame)
252   Вызывает WHEN(TriggerGetsValue(true, FrameTime))
253   Вызывает THEN(TriggerStateIs(ETriggerState::Ongoing))
255 Вызывает WHEN(TriggerGetsValue(false, FrameTime))
256 Вызывает THEN(TriggerStateIs(ETriggerState::Triggered))
259 Вызывает WHEN(TriggerGetsValue(false, FrameTime))
260 Вызывает THEN(TriggerStateIs(ETriggerState::None))
263 Возвращает true
```

<a id="sym-187119"></a>

## FInputTriggerTapTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTriggerTest.cpp, строка 269 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputTriggerTapTest,"Input.Triggers.Tap",DisabledBasicTriggerTestFlags)bool FInputTriggerTapTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 269–357

```
271 Объявляет — const float FrameTime = 1.f / 60.f;
272 Объявляет — const int MaxTapFrames = 10;
274 Вызывает TRIGGER_SUBTEST("Releasing on first frame fires trigger")
276 Вызывает GIVEN(ATrigger<UInputTriggerTap>()->TapReleaseTimeThreshold = FrameTime * MaxTapFrames)
279 Вызывает WHEN(TriggerGetsValue(true, FrameTime))
280 Вызывает THEN(TriggerStateIs(ETriggerState::Ongoing))
283 Вызывает WHEN(TriggerGetsValue(false, FrameTime))
284 Вызывает THEN(TriggerStateIs(ETriggerState::Triggered))
287 Вызывает WHEN(TriggerGetsValue(false, FrameTime))
288 Вызывает THEN(TriggerStateIs(ETriggerState::None))
291 Вызывает TRIGGER_SUBTEST("Releasing on final frame fires trigger")
295 Вызывает GIVEN(ATrigger<UInputTriggerTap>()->TapReleaseTimeThreshold = FrameTime * MaxTapFrames)
297 Цикл — for (int HoldFrame = 0; HoldFrame < MaxTapFrames - 1; ++HoldFrame)
299   Вызывает WHEN(TriggerGetsValue(true, FrameTime))
300   Вызывает THEN(TriggerStateIs(ETriggerState::Ongoing))
303 Вызывает WHEN(TriggerGetsValue(false, FrameTime))
304 Вызывает THEN(TriggerStateIs(ETriggerState::Triggered))
307 Вызывает WHEN(TriggerGetsValue(false, FrameTime))
308 Вызывает THEN(TriggerStateIs(ETriggerState::None))
311 Вызывает TRIGGER_SUBTEST("Holding beyond final frame cancels trigger")
315 Вызывает GIVEN(ATrigger<UInputTriggerTap>()->TapReleaseTimeThreshold = FrameTime * MaxTapFrames)
317 Цикл — for (int HoldFrame = 0; HoldFrame < MaxTapFrames - 1; ++HoldFrame)
319   Вызывает WHEN(TriggerGetsValue(true, FrameTime))
320   Вызывает THEN(TriggerStateIs(ETriggerState::Ongoing))
323 Вызывает WHEN(TriggerGetsValue(true, FrameTime))
324 Вызывает THEN(TriggerStateIs(ETriggerState::None))
327 Вызывает WHEN(TriggerGetsValue(true, FrameTime))
328 Вызывает THEN(TriggerStateIs(ETriggerState::None))
331 Вызывает WHEN(TriggerGetsValue(false, FrameTime))
332 Вызывает THEN(TriggerStateIs(ETriggerState::None))
335 Вызывает TRIGGER_SUBTEST("Releasing immediately after final frame doesn't tick")
339 Вызывает GIVEN(ATrigger<UInputTriggerTap>()->TapReleaseTimeThreshold = FrameTime * MaxTapFrames)
341 Цикл — for (int HoldFrame = 0; HoldFrame < MaxTapFrames - 1 ; ++HoldFrame)
343   Вызывает WHEN(TriggerGetsValue(true, FrameTime))
344   Вызывает THEN(TriggerStateIs(ETriggerState::Ongoing))
348 Вызывает WHEN(TriggerGetsValue(true, FrameTime))
349 Вызывает THEN(TriggerStateIs(ETriggerState::None))
352 Вызывает WHEN(TriggerGetsValue(false, FrameTime))
353 Вызывает THEN(TriggerStateIs(ETriggerState::None))
356 Возвращает true
```

<a id="sym-187120"></a>

## FInputTriggerChordsMultiContextTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTriggerTest.cpp, строка 362 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputTriggerChordsMultiContextTest,"Input.Triggers.Chords.MultiContext",BasicTriggerTestFlags)bool FInputTriggerChordsMultiContextTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 362–435

```
365 Объявляет — FKey ChordKey = TestKey2;
366 Объявляет — FName BaseAction = TEXT("BaseAction");
367 Объявляет — FName ChordedAction = TEXT("ChordedAction");
368 Объявляет — FName ChordingAction = TEXT("ChordingAction");
370 Объявляет — UWorld* World = GIVEN(AnEmptyWorld());
374 Объявляет — UControllablePlayer& Data = AND(AControllablePlayer(World));
377 Объявляет — FName BaseContext = TEXT("BaseContext"), ChordContext = TEXT("ChordContext");
378 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, BaseContext, 1))
379 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, ChordContext, 100))
382 Вызывает AND(AnInputAction(Data, BaseAction, EInputActionValueType::Axis1D))
383 Вызывает AND(AnInputAction(Data, ChordedAction, EInputActionValueType::Axis1D))
386 Вызывает AND(UInputAction * ChordingActionPtr = AnInputAction(Data, ChordingAction, EInputActionValueType::Boolean))
389 Вызывает AND(AnActionIsMappedToAKey(Data, ChordContext, ChordingAction, ChordKey))
392 Вызывает AND(AnActionIsMappedToAKey(Data, BaseContext, BaseAction, TestAxis))
393 Вызывает AND(AnActionIsMappedToAKey(Data, ChordContext, ChordedAction, TestAxis))
396 Вызывает AND(AModifierIsAppliedToAnActionMapping(Data, NewObject<UInputModifierNegate>(), ChordContext, ChordedAction, TestAxis))
399 Объявляет — UInputTriggerChordAction* Trigger = NewObject<UInputTriggerChordAction>();
400 Записывает в Trigger->ChordAction значение ChordingActionPtr
401 Вызывает AND(ATriggerIsAppliedToAnActionMapping(Data, Trigger, ChordContext, ChordedAction, TestAxis))
404 Вызывает TRIGGER_SUBTEST("With chord key pressed neither main action triggers, but chording action does")
406 Вызывает WHEN(AKeyIsActuated(Data, ChordKey))
407 Вызывает AND(InputIsTicked(Data))
408 Вызывает THEN(PressingKeyDoesNotTrigger(Data, BaseAction))
409 Вызывает ANDALSO(PressingKeyDoesNotTrigger(Data, ChordedAction))
410 Вызывает ANDALSO(PressingKeyTriggersAction(Data, ChordingAction))
413 Объявляет — const float AxisValue = 0.5f;
415 Вызывает TRIGGER_SUBTEST("Switching to test key the action supplies the unmodified value")
417 Вызывает WHEN(AKeyIsReleased(Data, ChordKey))
418 Вызывает AND(AKeyIsActuated(Data, TestAxis, AxisValue))
419 Вызывает AND(InputIsTicked(Data))
420 Вызывает THEN(PressingKeyTriggersAction(Data, BaseAction))
421 Вызывает ANDALSO(ReleasingKeyTriggersCompleted(Data, ChordingAction))
422 Вызывает AND(TestEqual(TEXT("BaseAction"), FInputTestHelper::GetTriggered<float>(Data, BaseAction), AxisValue))
425 Вызывает TRIGGER_SUBTEST("Depressing chord key triggers chorded action modified value")
427 Вызывает WHEN(AKeyIsActuated(Data, ChordKey))
428 Вызывает AND(InputIsTicked(Data))
429 Вызывает THEN(PressingKeyTriggersAction(Data, ChordedAction))
430 Вызывает ANDALSO(ReleasingKeyTriggersCompleted(Data, BaseAction))
431 Вызывает AND(TestEqual(TEXT("BaseAction"), FInputTestHelper::GetTriggered<float>(Data, ChordedAction), -AxisValue))
434 Возвращает true
```

<a id="sym-187121"></a>

## FInputTriggerChordsSingleContextTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTriggerTest.cpp, строка 439 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputTriggerChordsSingleContextTest,"Input.Triggers.Chords.SingleContext",BasicTriggerTestFlags)bool FInputTriggerChordsSingleContextTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 439–511

```
442 Объявляет — FKey ChordKey = TestKey2;
443 Объявляет — FName BaseAction = TEXT("BaseAction");
444 Объявляет — FName ChordedAction = TEXT("ChordedAction");
445 Объявляет — FName ChordingAction = TEXT("ChordingAction");
447 Объявляет — UWorld* World = GIVEN(AnEmptyWorld());
451 Объявляет — UControllablePlayer& Data = AND(AControllablePlayer(World));
454 Объявляет — FName SingleContext = TEXT("Context");
455 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, SingleContext, 1))
458 Вызывает AND(AnInputAction(Data, BaseAction, EInputActionValueType::Axis1D))
459 Вызывает AND(AnInputAction(Data, ChordedAction, EInputActionValueType::Axis1D))
462 Вызывает AND(UInputAction * ChordingActionPtr = AnInputAction(Data, ChordingAction, EInputActionValueType::Boolean))
465 Вызывает AND(AnActionIsMappedToAKey(Data, SingleContext, ChordingAction, ChordKey))
468 Вызывает AND(AnActionIsMappedToAKey(Data, SingleContext, BaseAction, TestAxis))
469 Вызывает AND(AnActionIsMappedToAKey(Data, SingleContext, ChordedAction, TestAxis))
472 Вызывает AND(AModifierIsAppliedToAnActionMapping(Data, NewObject<UInputModifierNegate>(), SingleContext, ChordedAction, TestAxis))
475 Объявляет — UInputTriggerChordAction* Trigger = NewObject<UInputTriggerChordAction>();
476 Записывает в Trigger->ChordAction значение ChordingActionPtr
477 Вызывает AND(ATriggerIsAppliedToAnActionMapping(Data, Trigger, SingleContext, ChordedAction, TestAxis))
480 Вызывает TRIGGER_SUBTEST("With chord key pressed neither main action triggers, but chording action does")
482 Вызывает WHEN(AKeyIsActuated(Data, ChordKey))
483 Вызывает AND(InputIsTicked(Data))
484 Вызывает THEN(PressingKeyDoesNotTrigger(Data, BaseAction))
485 Вызывает ANDALSO(PressingKeyDoesNotTrigger(Data, ChordedAction))
486 Вызывает ANDALSO(PressingKeyTriggersAction(Data, ChordingAction))
489 Объявляет — const float AxisValue = 0.5f;
491 Вызывает TRIGGER_SUBTEST("Switching to test key the action supplies the unmodified value")
493 Вызывает WHEN(AKeyIsReleased(Data, ChordKey))
494 Вызывает AND(AKeyIsActuated(Data, TestAxis, AxisValue))
495 Вызывает AND(InputIsTicked(Data))
496 Вызывает THEN(PressingKeyTriggersAction(Data, BaseAction))
497 Вызывает ANDALSO(ReleasingKeyTriggersCompleted(Data, ChordingAction))
498 Вызывает AND(TestEqual(TEXT("BaseAction"), FInputTestHelper::GetTriggered<float>(Data, BaseAction), AxisValue))
501 Вызывает TRIGGER_SUBTEST("Depressing chord key triggers chorded action modified value")
503 Вызывает WHEN(AKeyIsActuated(Data, ChordKey))
504 Вызывает AND(InputIsTicked(Data))
505 Вызывает THEN(PressingKeyTriggersAction(Data, ChordedAction))
506 Вызывает ANDALSO(ReleasingKeyTriggersCompleted(Data, BaseAction))
507 Вызывает AND(TestEqual(TEXT("BaseAction"), FInputTestHelper::GetTriggered<float>(Data, ChordedAction), -AxisValue))
510 Возвращает true
```

<a id="sym-187122"></a>

## FInputTriggerChordsPressedTriggersTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTriggerTest.cpp, строка 515 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputTriggerChordsPressedTriggersTest,"Input.Triggers.Chords.WithPressedTriggers",BasicTriggerTestFlags)bool FInputTriggerChordsPressedTriggersTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 515–598

```
521 Объявляет — FKey ChordKey = TestKey2;
522 Объявляет — FName BaseAction = TEXT("BaseAction");
523 Объявляет — FName ChordedAction = TEXT("ChordedAction");
524 Объявляет — FName ChordingAction = TEXT("ChordingAction");
526 Объявляет — UWorld* World = GIVEN(AnEmptyWorld());
530 Объявляет — UControllablePlayer& Data = AND(AControllablePlayer(World));
533 Объявляет — FName BaseContext = TEXT("BaseContext"), ChordContext = TEXT("ChordContext");
534 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, BaseContext, 1))
535 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, ChordContext, 100))
538 Вызывает AND(AnInputAction(Data, BaseAction, EInputActionValueType::Boolean))
539 Вызывает AND(AnInputAction(Data, ChordedAction, EInputActionValueType::Boolean))
542 Вызывает AND(UInputAction * ChordingActionPtr = AnInputAction(Data, ChordingAction, EInputActionValueType::Boolean))
545 Вызывает AND(AnActionIsMappedToAKey(Data, ChordContext, ChordingAction, ChordKey))
548 Вызывает AND(AnActionIsMappedToAKey(Data, BaseContext, BaseAction, TestKey))
549 Вызывает AND(AnActionIsMappedToAKey(Data, ChordContext, ChordedAction, TestKey))
552 Вызывает AND(ATriggerIsAppliedToAnAction(Data, NewObject<UInputTriggerPressed>(), BaseAction))
553 Вызывает AND(ATriggerIsAppliedToAnAction(Data, NewObject<UInputTriggerPressed>(), ChordedAction))
556 Объявляет — UInputTriggerChordAction* Trigger = NewObject<UInputTriggerChordAction>();
557 Записывает в Trigger->ChordAction значение ChordingActionPtr
558 Вызывает AND(ATriggerIsAppliedToAnAction(Data, Trigger, ChordedAction))
560 Вызывает TRIGGER_SUBTEST("Pressing key triggers base action")
562 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
563 Вызывает AND(InputIsTicked(Data))
564 Вызывает THEN(PressingKeyTriggersAction(Data, BaseAction))
565 Вызывает ANDALSO(PressingKeyDoesNotTrigger(Data, ChordedAction))
568 Вызывает TRIGGER_SUBTEST("Pressing chord key does not trigger chorded action, but stops base")
570 Вызывает WHEN(AKeyIsActuated(Data, ChordKey))
571 Вызывает AND(InputIsTicked(Data))
572 Вызывает THEN(PressingKeyTriggersStarted(Data, ChordedAction))
573 Вызывает THEN(!PressingKeyTriggersAction(Data, ChordedAction))
574 Вызывает ANDALSO(PressingKeyTriggersCompleted(Data, BaseAction))
578 Вызывает AKeyIsReleased(Data, TestKey)
579 Вызывает InputIsTicked(Data)
581 Вызывает TRIGGER_SUBTEST("Pressing key again triggers chorded action only")
583 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
584 Вызывает AND(InputIsTicked(Data))
585 Вызывает THEN(PressingKeyTriggersAction(Data, ChordedAction))
586 Вызывает ANDALSO(PressingKeyDoesNotTrigger(Data, BaseAction))
589 Вызывает TRIGGER_SUBTEST("Releasing chord key stops chorded action but does not trigger base action")
591 Вызывает WHEN(AKeyIsReleased(Data, ChordKey))
592 Вызывает AND(InputIsTicked(Data))
593 Вызывает THEN(ReleasingKeyTriggersCompleted(Data, ChordedAction))
594 Вызывает ANDALSO(ReleasingKeyDoesNotTrigger(Data, BaseAction))
597 Возвращает true
```

<a id="sym-187123"></a>

## FInputTriggerChordsMultiMappingTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTriggerTest.cpp, строка 602 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputTriggerChordsMultiMappingTest,"Input.Triggers.Chords.MultiMapping",BasicTriggerTestFlags)bool FInputTriggerChordsMultiMappingTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 602–674

```
613 Объявляет — FName BaseAction = TEXT("BaseAction");
614 Объявляет — FName ChordingAction = TEXT("ChordingAction");
616 Объявляет — UWorld* World = GIVEN(AnEmptyWorld());
619 Объявляет — UControllablePlayer& Data = AND(AControllablePlayer(World));
622 Объявляет — FName Context = TEXT("Context");
623 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, Context, 1))
625 Вызывает AND(AnInputAction(Data, BaseAction, EInputActionValueType::Boolean))
626 Вызывает AND(UInputAction* ChordingActionPtr = AnInputAction(Data, ChordingAction, EInputActionValueType::Boolean))
629 Вызывает AND(AnActionIsMappedToAKey(Data, Context, ChordingAction, TestKey2))
633 Вызывает AND(AnActionIsMappedToAKey(Data, Context, BaseAction, TestKey))
634 Вызывает AND(AnActionIsMappedToAKey(Data, Context, BaseAction, TestKey3))
637 Вызывает AND(ATriggerIsAppliedToAnAction(Data, NewObject<UInputTriggerPressed>(), BaseAction))
640 Объявляет — UInputTriggerChordAction* ChordTrigger = NewObject<UInputTriggerChordAction>();
641 Записывает в ChordTrigger->ChordAction значение ChordingActionPtr
642 Вызывает AND(ATriggerIsAppliedToAnActionMapping(Data, ChordTrigger, Context, BaseAction, TestKey))
644 Вызывает TRIGGER_SUBTEST("Pressing chorded key alone does not fire the action (sibling mapping must not drop the chord block)")
646 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
647 Вызывает AND(InputIsTicked(Data))
648 Вызывает THEN(!PressingKeyTriggersAction(Data, BaseAction))
651 Вызывает AKeyIsReleased(Data, TestKey)
652 Вызывает InputIsTicked(Data)
654 Вызывает TRIGGER_SUBTEST("Chord key + chorded key fires the action")
656 Вызывает WHEN(AKeyIsActuated(Data, TestKey2))
657 Вызывает AND(AKeyIsActuated(Data, TestKey))
658 Вызывает AND(InputIsTicked(Data))
659 Вызывает THEN(PressingKeyTriggersAction(Data, BaseAction))
662 Вызывает AKeyIsReleased(Data, TestKey)
663 Вызывает AKeyIsReleased(Data, TestKey2)
664 Вызывает InputIsTicked(Data)
666 Вызывает TRIGGER_SUBTEST("Pressing the unchorded sibling key still triggers the action")
668 Вызывает WHEN(AKeyIsActuated(Data, TestKey3))
669 Вызывает AND(InputIsTicked(Data))
670 Вызывает THEN(PressingKeyTriggersAction(Data, BaseAction))
673 Возвращает true
```

<a id="sym-187124"></a>

## FInputTriggerTouchBooleanReleasedTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTriggerTest.cpp, строка 678 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputTriggerTouchBooleanReleasedTest,"Input.Triggers.Touch.BooleanReleased",BasicTriggerTestFlags)bool FInputTriggerTouchBooleanReleasedTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 678–740

```
685 Объявляет — UWorld* World = GIVEN(AnEmptyWorld());
688 Объявляет — UControllablePlayer& Data = AND(AControllablePlayer(World));
691 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, TestContext, 0))
692 Вызывает AND(AnInputAction(Data, TestAction, EInputActionValueType::Boolean))
693 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, EKeys::TouchKeys[0]))
694 Вызывает AND(ATriggerIsAppliedToAnAction(Data, NewObject<UInputTriggerReleased>(), TestAction))
696 Вызывает TRIGGER_SUBTEST("1 - Press touch, should start Released trigger (Ongoing)")
698 Вызывает WHEN(AKeyIsActuated(Data, EKeys::TouchKeys[0]))
700 Объявляет — FKeyState* TouchKeyState = Data.PlayerInput->GetKeyState(EKeys::TouchKeys[0]);
701 Если (TouchKeyState)
703   Записывает в TouchKeyState->RawValueAccumulator значение FVector(500.0f, 300.0f, 0.0f)
705 Вызывает AND(InputIsTicked(Data))
706 Вызывает THEN(PressingKeyTriggersStarted(Data, TestAction))
707 Вызывает ANDALSO(!PressingKeyTriggersAction(Data, TestAction))
710 Вызывает TRIGGER_SUBTEST("2 - Hold touch, should remain Ongoing")
712 Вызывает WHEN(AKeyIsActuated(Data, EKeys::TouchKeys[0]))
714 Объявляет — FKeyState* TouchKeyState = Data.PlayerInput->GetKeyState(EKeys::TouchKeys[0]);
715 Если (TouchKeyState)
717   Записывает в TouchKeyState->RawValueAccumulator значение FVector(502.0f, 301.0f, 0.0f)
719 Вызывает AND(InputIsTicked(Data))
720 Вызывает THEN(HoldingKeyTriggersOngoing(Data, TestAction))
723 Вызывает TRIGGER_SUBTEST("3 - Release touch, Released trigger should fire (MAIN TEST)")
725 Вызывает WHEN(AKeyIsReleased(Data, EKeys::TouchKeys[0]))
728 Объявляет — FKeyState* TouchKeyState = Data.PlayerInput->GetKeyState(EKeys::TouchKeys[0]);
729 Если (TouchKeyState)
731   Записывает в TouchKeyState->RawValueAccumulator значение FVector(502.0f, 301.0f, 0.0f)
733 Вызывает AND(InputIsTicked(Data))
736 Вызывает THEN(ReleasingKeyTriggersAction(Data, TestAction))
739 Возвращает true
```

<a id="sym-187125"></a>

## FInputTriggerKeyboardBooleanReleasedTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTriggerTest.cpp, строка 744 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputTriggerKeyboardBooleanReleasedTest,"Input.Triggers.Keyboard.BooleanReleased",BasicTriggerTestFlags)bool FInputTriggerKeyboardBooleanReleasedTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 744–781

```
749 Объявляет — UWorld* World = GIVEN(AnEmptyWorld());
752 Объявляет — UControllablePlayer& Data = AND(AControllablePlayer(World));
755 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, TestContext, 0))
756 Вызывает AND(AnInputAction(Data, TestAction, EInputActionValueType::Boolean))
757 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, EKeys::SpaceBar))
758 Вызывает AND(ATriggerIsAppliedToAnAction(Data, NewObject<UInputTriggerReleased>(), TestAction))
760 Вызывает TRIGGER_SUBTEST("1 - Press space, should start Released trigger (Ongoing)")
762 Вызывает WHEN(AKeyIsActuated(Data, EKeys::SpaceBar))
763 Вызывает AND(InputIsTicked(Data))
764 Вызывает THEN(PressingKeyTriggersStarted(Data, TestAction))
767 Вызывает TRIGGER_SUBTEST("2 - Hold space, should remain Ongoing")
769 Вызывает WHEN(InputIsTicked(Data))
770 Вызывает THEN(HoldingKeyTriggersOngoing(Data, TestAction))
773 Вызывает TRIGGER_SUBTEST("3 - Release space, Released trigger should fire")
775 Вызывает WHEN(AKeyIsReleased(Data, EKeys::SpaceBar))
776 Вызывает AND(InputIsTicked(Data))
777 Вызывает THEN(ReleasingKeyTriggersAction(Data, TestAction))
780 Возвращает true
```

<a id="sym-187126"></a>

## FInputTriggerRepeatedTapTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTriggerTest.cpp, строка 787 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputTriggerRepeatedTapTest,"Input.Triggers.RepeatedTap",BasicTriggerTestFlags)bool FInputTriggerRepeatedTapTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 787–829

```
789 Объявляет — const float FrameTime = 1.f / 60.f;
790 Объявляет — const int32 TapWindowFrames = 10;
792 Вызывает TRIGGER_SUBTEST("bShouldAlwaysTick must be set so the pipeline keeps evaluating between taps")
794 Объявляет — UInputTriggerRepeatedTap* T = GIVEN(ATrigger<UInputTriggerRepeatedTap>());
795 Вызывает THEN(TestTrue(TEXT("RepeatedTap must opt into always-tick"), T->bShouldAlwaysTick))
798 Вызывает TRIGGER_SUBTEST("Double tap: state stays Ongoing between taps and fires Triggered on the second press")
800 Объявляет — UInputTriggerRepeatedTap* T = GIVEN(ATrigger<UInputTriggerRepeatedTap>());
801 Записывает в T->TapReleaseTimeThreshold значение FrameTime * TapWindowFrames
802 Записывает в T->NumberOfTapsWhichTriggerRepeat значение 2
807 Вызывает WHEN(TriggerGetsValue(true, FrameTime))
808 Вызывает THEN(TriggerStateIs(ETriggerState::Ongoing))
812 Вызывает WHEN(TriggerGetsValue(false, FrameTime))
813 Вызывает THEN(TriggerStateIs(ETriggerState::Ongoing))
818 Вызывает WHEN(TriggerGetsValue(false, FrameTime))
819 Вызывает THEN(TriggerStateIs(ETriggerState::Ongoing))
823 Вызывает WHEN(TriggerGetsValue(true, FrameTime))
824 Вызывает AND(TriggerGetsValue(false, FrameTime))
825 Вызывает THEN(TriggerStateIs(ETriggerState::Triggered))
828 Возвращает true
```

<a id="sym-187127"></a>

## FInputIntegrationTriggerRepeatedTapTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputTriggerTest.cpp, строка 838 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputIntegrationTriggerRepeatedTapTest,"Input.Integration.Triggers.RepeatedTap",BasicTriggerTestFlags)bool FInputIntegrationTriggerRepeatedTapTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 838–896

```
840 Объявляет — const float FrameTime = 1.f / 60.f;
842 Объявляет — UWorld* World = GIVEN(AnEmptyWorld());
845 Объявляет — UControllablePlayer& Data = AND(AControllablePlayer(World));
848 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, TestContext, 0))
849 Вызывает AND(AnInputAction(Data, TestAction, EInputActionValueType::Boolean))
850 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestKey))
852 Объявляет — UInputTriggerRepeatedTap* Trigger = Cast<UInputTriggerRepeatedTap>( ATriggerIsAppliedToAnActionMapping(Data, NewObject<UInputTriggerRepeatedTap>(), TestContext, TestAction, TestKey));
854 Вызывает TestNotNull(TEXT("RepeatedTap trigger applied"), Trigger)
855 Записывает в Trigger->TapReleaseTimeThreshold значение FrameTime * 10
856 Записывает в Trigger->NumberOfTapsWhichTriggerRepeat значение 2
858 Вызывает TRIGGER_SUBTEST("First press fires Started, not Canceled, not Triggered")
860 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
861 Вызывает AND(InputIsTicked(Data, FrameTime))
862 Вызывает THEN(PressingKeyTriggersStarted(Data, TestAction))
863 Вызывает ANDALSO(!PressingKeyTriggersCanceled(Data, TestAction))
864 Вызывает ANDALSO(!PressingKeyTriggersAction(Data, TestAction))
867 Вызывает TRIGGER_SUBTEST("Release keeps the action Ongoing (not Canceled)")
869 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
870 Вызывает AND(InputIsTicked(Data, FrameTime))
871 Вызывает THEN(ReleasingKeyTriggersOngoing(Data, TestAction))
872 Вызывает ANDALSO(!ReleasingKeyTriggersCanceled(Data, TestAction))
875 Вызывает TRIGGER_SUBTEST("Idle frames between taps keep Ongoing with no Canceled — UE-226494 regression")
877 Цикл — for (int32 Frame = 0; Frame < 3; ++Frame)
879   Вызывает WHEN(InputIsTicked(Data, FrameTime))
880   Вызывает THEN(HoldingKeyTriggersOngoing(Data, TestAction))
881   Вызывает ANDALSO(!HoldingKeyTriggersCanceled(Data, TestAction))
882   Вызывает ANDALSO(!HoldingKeyTriggersAction(Data, TestAction))
886 Вызывает TRIGGER_SUBTEST("Second press fires Triggered")
888 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
889 Вызывает AND(InputIsTicked(Data, FrameTime))
890 Вызывает AND(AKeyIsReleased(Data, TestKey))
891 Вызывает AND(InputIsTicked(Data, FrameTime))
892 Вызывает THEN(ReleasingKeyTriggersAction(Data, TestAction))
895 Возвращает true
```

<a id="sym-187128"></a>

## FEnhancedInputEditorProcessor::Tick

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorProcessor.h, строка 21 · prototype

```
void FEnhancedInputEditorProcessor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

[Разбор связанной реализации](symbols-0187.md#sym-186905)

Комментарий исходника

```
~ Begin IInputProcessor interface
```

<a id="sym-187129"></a>

## FEnhancedInputEditorProcessor::HandleKeyDownEvent

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorProcessor.h, строка 22 · prototype

```
bool FEnhancedInputEditorProcessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0187.md#sym-186906)

<a id="sym-187130"></a>

## FEnhancedInputEditorProcessor::HandleKeyUpEvent

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorProcessor.h, строка 23 · prototype

```
bool FEnhancedInputEditorProcessor::HandleKeyUpEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0187.md#sym-186907)

<a id="sym-187131"></a>

## FEnhancedInputEditorProcessor::HandleAnalogInputEvent

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorProcessor.h, строка 24 · prototype

```
bool FEnhancedInputEditorProcessor::HandleAnalogInputEvent(FSlateApplication & SlateApp,const FAnalogInputEvent & InAnalogInputEvent)
```

[Разбор связанной реализации](symbols-0187.md#sym-186908)

<a id="sym-187132"></a>

## FEnhancedInputEditorProcessor::HandleMouseMoveEvent

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorProcessor.h, строка 25 · prototype

```
bool FEnhancedInputEditorProcessor::HandleMouseMoveEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0187.md#sym-186909)

<a id="sym-187133"></a>

## FEnhancedInputEditorProcessor::HandleMouseButtonDownEvent

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorProcessor.h, строка 26 · prototype

```
bool FEnhancedInputEditorProcessor::HandleMouseButtonDownEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0187.md#sym-186910)

<a id="sym-187134"></a>

## FEnhancedInputEditorProcessor::HandleMouseButtonUpEvent

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorProcessor.h, строка 27 · prototype

```
bool FEnhancedInputEditorProcessor::HandleMouseButtonUpEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0187.md#sym-186911)

<a id="sym-187135"></a>

## FEnhancedInputEditorProcessor::HandleMouseButtonDoubleClickEvent

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorProcessor.h, строка 28 · prototype

```
bool FEnhancedInputEditorProcessor::HandleMouseButtonDoubleClickEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0187.md#sym-186912)

<a id="sym-187136"></a>

## FEnhancedInputEditorProcessor::HandleMouseWheelOrGestureEvent

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorProcessor.h, строка 29 · prototype

```
bool FEnhancedInputEditorProcessor::HandleMouseWheelOrGestureEvent(FSlateApplication & SlateApp,const FPointerEvent & InWheelEvent,const FPointerEvent * InGestureEvent)
```

[Разбор связанной реализации](symbols-0187.md#sym-186913)

<a id="sym-187137"></a>

## FEnhancedInputEditorProcessor::GetDebugName

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorProcessor.h, строка 30 · function

```
const TCHAR * FEnhancedInputEditorProcessor::GetDebugName() const
```

Возвращает результат TEXT с аргументами "EnhancedInputEditorPreprocessor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает TEXT("EnhancedInputEditorPreprocessor")
```

<a id="sym-187138"></a>

## FEnhancedInputEditorProcessor::UpdateCachedPointerPosition

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorProcessor.h, строка 35 · prototype

```
void FEnhancedInputEditorProcessor::UpdateCachedPointerPosition(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0187.md#sym-186914)

<a id="sym-187139"></a>

## FEnhancedInputEditorProcessor::ProcessAccumulatedPointerInput

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorProcessor.h, строка 38 · prototype

```
void FEnhancedInputEditorProcessor::ProcessAccumulatedPointerInput(float DeltaTime)
```

[Разбор связанной реализации](symbols-0187.md#sym-186915)

Комментарий исходника

```
Called on Tick to process any accumulated mouse input
```

<a id="sym-187140"></a>

## FEnhancedInputEditorProcessor::InputKeyToSubsystem

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorProcessor.h, строка 41 · prototype

```
bool FEnhancedInputEditorProcessor::InputKeyToSubsystem(const struct FInputKeyEventArgs & Params)
```

[Разбор связанной реализации](symbols-0187.md#sym-186916)

Комментарий исходника

```
Tells the Enhanced Input Editor subsystem about the given key event
```

<a id="sym-187141"></a>

## UEnhancedInputEditorProjectSettings::UEnhancedInputEditorProjectSettings

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorSettings.h, строка 24 · prototype

```
UEnhancedInputEditorProjectSettings::UEnhancedInputEditorProjectSettings(const FObjectInitializer & Initializer)
```

[Разбор связанной реализации](symbols-0187.md#sym-186917)

<a id="sym-187142"></a>

## UEnhancedInputEditorSettings::UEnhancedInputEditorSettings

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorSettings.h, строка 44 · prototype

```
UE_API UEnhancedInputEditorSettings::UEnhancedInputEditorSettings()
```

[Разбор связанной реализации](symbols-0187.md#sym-186918)

<a id="sym-187143"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorSubsystem.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogEditorInput,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-187144"></a>

## UEnhancedInputEditorSubsystem::Initialize

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorSubsystem.h, строка 36 · prototype

```
UE_API void UEnhancedInputEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0187.md#sym-186920)

Комментарий исходника

```
~ Begin USubsystem interface
```

<a id="sym-187145"></a>

## UEnhancedInputEditorSubsystem::Deinitialize

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorSubsystem.h, строка 37 · prototype

```
UE_API void UEnhancedInputEditorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0187.md#sym-186921)

<a id="sym-187146"></a>

## UEnhancedInputEditorSubsystem::ShouldCreateSubsystem

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorSubsystem.h, строка 38 · prototype

```
UE_API bool UEnhancedInputEditorSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186922)

<a id="sym-187147"></a>

## UEnhancedInputEditorSubsystem::GetTickableGameObjectWorld

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorSubsystem.h, строка 42 · prototype

```
UE_API UWorld * UEnhancedInputEditorSubsystem::GetTickableGameObjectWorld() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186923)

Комментарий исходника

```
~ Begin FTickableGameObject interface
```

<a id="sym-187148"></a>

## UEnhancedInputEditorSubsystem::IsTickableInEditor

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorSubsystem.h, строка 43 · function

```
bool UEnhancedInputEditorSubsystem::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–43

```
43 Возвращает true
```

<a id="sym-187149"></a>

## UEnhancedInputEditorSubsystem::GetTickableTickType

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorSubsystem.h, строка 44 · prototype

```
UE_API ETickableTickType UEnhancedInputEditorSubsystem::GetTickableTickType() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186924)

<a id="sym-187150"></a>

## UEnhancedInputEditorSubsystem::IsTickable

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorSubsystem.h, строка 45 · prototype

```
UE_API bool UEnhancedInputEditorSubsystem::IsTickable() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186925)

<a id="sym-187151"></a>

## UEnhancedInputEditorSubsystem::Tick

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorSubsystem.h, строка 46 · prototype

```
UE_API void UEnhancedInputEditorSubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0187.md#sym-186926)

<a id="sym-187152"></a>

## UEnhancedInputEditorSubsystem::GetStatId

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorSubsystem.h, строка 47 · function

```
TStatId UEnhancedInputEditorSubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UEnhancedInputEditorSubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 47–47

```
47 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UEnhancedInputEditorSubsystem, STATGROUP_Tickables)
```

<a id="sym-187153"></a>

## UEnhancedInputEditorSubsystem::GetWorld

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorSubsystem.h, строка 51 · prototype

```
UE_API UWorld * UEnhancedInputEditorSubsystem::GetWorld() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186932)

Комментарий исходника

```
~ UObject interface
```

<a id="sym-187154"></a>

## UEnhancedInputEditorSubsystem::GetPlayerInput

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorSubsystem.h, строка 55 · prototype

```
UE_API UEnhancedPlayerInput * UEnhancedInputEditorSubsystem::GetPlayerInput() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186931)

Комментарий исходника

```
~ Begin IEnhancedInputSubsystemInterface
```

<a id="sym-187155"></a>

## UEnhancedInputEditorSubsystem::GetContinuouslyInjectedInputs

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorSubsystem.h, строка 57 · function

```
TMap<TObjectPtr<const UInputAction>,FInjectedInput> & UEnhancedInputEditorSubsystem::GetContinuouslyInjectedInputs()
```

Границы Ctags · строки 57–57

```
57 Возвращает ContinuouslyInjectedInputs
```

<a id="sym-187156"></a>

## UEnhancedInputEditorSubsystem::PushInputComponent

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorSubsystem.h, строка 63 · prototype

```
UE_API void UEnhancedInputEditorSubsystem::PushInputComponent(UInputComponent * InInputComponent)
```

[Разбор связанной реализации](symbols-0187.md#sym-186927)

Комментарий исходника

```
Pushes this input component onto the stack to be processed by this subsystem's tick function
```

<a id="sym-187157"></a>

## UEnhancedInputEditorSubsystem::PopInputComponent

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorSubsystem.h, строка 67 · prototype

```
UE_API bool UEnhancedInputEditorSubsystem::PopInputComponent(UInputComponent * InInputComponent)
```

[Разбор связанной реализации](symbols-0187.md#sym-186928)

Комментарий исходника

```
Removes this input component onto the stack to be processed by this subsystem's tick function
```

<a id="sym-187158"></a>

## UEnhancedInputEditorSubsystem::StartConsumingInput

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorSubsystem.h, строка 71 · prototype

```
UE_API void UEnhancedInputEditorSubsystem::StartConsumingInput()
```

[Разбор связанной реализации](symbols-0187.md#sym-186929)

Комментарий исходника

```
Start the consumption of input messages in this subsystem. This is required to have any Input Action delegates be fired.
```

<a id="sym-187159"></a>

## UEnhancedInputEditorSubsystem::StopConsumingInput

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorSubsystem.h, строка 75 · prototype

```
UE_API void UEnhancedInputEditorSubsystem::StopConsumingInput()
```

[Разбор связанной реализации](symbols-0187.md#sym-186930)

Комментарий исходника

```
Tells this subsystem to stop ticking and consuming any input. This will stop any Input Action Delegates from being called.
```

<a id="sym-187160"></a>

## UEnhancedInputEditorSubsystem::IsConsumingInput

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorSubsystem.h, строка 79 · function

```
bool UEnhancedInputEditorSubsystem::IsConsumingInput() const
```

AST · строки 79–79

```
79 Возвращает bIsCurrentlyConsumingInput
```

<a id="sym-187161"></a>

## UEnhancedInputEditorSubsystem::InputKey

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorSubsystem.h, строка 82 · prototype

```
UE_API bool UEnhancedInputEditorSubsystem::InputKey(const FInputKeyEventArgs & Params)
```

[Разбор связанной реализации](symbols-0187.md#sym-186933)

Комментарий исходника

```
Inputs a key on this subsystem's player input which can then be processed as normal during Tick.
```

<a id="sym-187162"></a>

## UEnhancedInputEditorSubsystem::AddDefaultMappingContexts

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorSubsystem.h, строка 85 · prototype

```
UE_API void UEnhancedInputEditorSubsystem::AddDefaultMappingContexts()
```

[Разбор связанной реализации](symbols-0187.md#sym-186934)

Комментарий исходника

```
Adds all the default mapping contexts from the UEnhancedInputEditorSettings
```

<a id="sym-187163"></a>

## UEnhancedInputEditorSubsystem::RemoveDefaultMappingContexts

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputEditorSubsystem.h, строка 88 · prototype

```
UE_API void UEnhancedInputEditorSubsystem::RemoveDefaultMappingContexts()
```

[Разбор связанной реализации](symbols-0187.md#sym-186935)

Комментарий исходника

```
Removes all the default mapping contexts from the UEnhancedInputEditorSettings
```

<a id="sym-187164"></a>

## FEnhancedInputPlayerMappableNameValidator::FEnhancedInputPlayerMappableNameValidator

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputPlayerMappableNameValidator.h, строка 10 · prototype

```
FEnhancedInputPlayerMappableNameValidator::FEnhancedInputPlayerMappableNameValidator(FName InExistingName)
```

[Разбор связанной реализации](symbols-0187.md#sym-186937)

<a id="sym-187165"></a>

## FEnhancedInputPlayerMappableNameValidator::IsValid

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputPlayerMappableNameValidator.h, строка 13 · prototype

```
EValidatorResult FEnhancedInputPlayerMappableNameValidator::IsValid(const FString & Name,bool bOriginal)
```

[Разбор связанной реализации](symbols-0187.md#sym-186938)

Комментарий исходника

```
Begin FNameValidatorInterface
```

<a id="sym-187166"></a>

## FEnhancedInputPlayerMappableNameValidator::GetErrorText

Plugins/EnhancedInput/Source/InputEditor/Public/EnhancedInputPlayerMappableNameValidator.h, строка 22 · prototype

```
FText FEnhancedInputPlayerMappableNameValidator::GetErrorText(const FString & Name,EValidatorResult ErrorCode)
```

[Разбор связанной реализации](symbols-0187.md#sym-186939)

Комментарий исходника

```
If the error code is EValidatorResult::AlreadyInUse, this
returns special error text that says what asset is using the name.

Otherwise it will return INameValidatorInterface::GetErrorText.
```

<a id="sym-187167"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/EnhancedInput/Source/InputEditor/Public/InputEditorModule.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogEnhancedInputEditor,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-187168"></a>

## FInputEditorModule::StartupModule

Plugins/EnhancedInput/Source/InputEditor/Public/InputEditorModule.h, строка 30 · prototype

```
void FInputEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0187.md#sym-186897)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-187169"></a>

## FInputEditorModule::ShutdownModule

Plugins/EnhancedInput/Source/InputEditor/Public/InputEditorModule.h, строка 31 · prototype

```
void FInputEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0187.md#sym-186898)

<a id="sym-187170"></a>

## FInputEditorModule::GetInputAssetsCategory

Plugins/EnhancedInput/Source/InputEditor/Public/InputEditorModule.h, строка 34 · prototype

```
EAssetTypeCategories::Type FInputEditorModule::GetInputAssetsCategory()
```

[Разбор связанной реализации](symbols-0187.md#sym-186899)

<a id="sym-187171"></a>

## FInputEditorModule::FindMappingByName

Plugins/EnhancedInput/Source/InputEditor/Public/InputEditorModule.h, строка 37 · prototype

```
const UPlayerMappableKeySettings * FInputEditorModule::FindMappingByName(const FName InName)
```

[Разбор связанной реализации](symbols-0187.md#sym-186903)

Комментарий исходника

```
Returns a pointer to the player mappable settings object that has this mapping name
```

<a id="sym-187172"></a>

## FInputEditorModule::IsMappingNameInUse

Plugins/EnhancedInput/Source/InputEditor/Public/InputEditorModule.h, строка 40 · prototype

```
bool FInputEditorModule::IsMappingNameInUse(const FName InName)
```

[Разбор связанной реализации](symbols-0187.md#sym-186904)

Комментарий исходника

```
Returns true if the given name is in use by a player mappable key setting
```

<a id="sym-187173"></a>

## FInputEditorModule::OnMainFrameCreationFinished

Plugins/EnhancedInput/Source/InputEditor/Public/InputEditorModule.h, строка 43 · prototype

```
void FInputEditorModule::OnMainFrameCreationFinished(TSharedPtr<SWindow> InRootWindow,bool bIsRunningStartupDialog)
```

[Разбор связанной реализации](symbols-0187.md#sym-186900)

<a id="sym-187174"></a>

## FInputEditorModule::AutoUpgradeDefaultInputClasses

Plugins/EnhancedInput/Source/InputEditor/Public/InputEditorModule.h, строка 46 · prototype

```
void FInputEditorModule::AutoUpgradeDefaultInputClasses()
```

[Разбор связанной реализации](symbols-0187.md#sym-186902)

Комментарий исходника

```
Automatically upgrade the current project to use Enhanced Input if it is currently set to the legacy input classes.
```

<a id="sym-187175"></a>

## UInputMappingContext_Factory::ConfigureProperties

Plugins/EnhancedInput/Source/InputEditor/Public/InputEditorModule.h, строка 64 · prototype

```
UE_API bool UInputMappingContext_Factory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0187.md#sym-186890)

<a id="sym-187176"></a>

## UInputMappingContext_Factory::FactoryCreateNew

Plugins/EnhancedInput/Source/InputEditor/Public/InputEditorModule.h, строка 65 · prototype

```
UE_API UObject * UInputMappingContext_Factory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0187.md#sym-186891)

<a id="sym-187177"></a>

## UInputMappingContext_Factory::SetInitialActions

Plugins/EnhancedInput/Source/InputEditor/Public/InputEditorModule.h, строка 68 · prototype

```
UE_API void UInputMappingContext_Factory::SetInitialActions(TArray<TWeakObjectPtr<UInputAction>> InInitialActions)
```

[Разбор связанной реализации](symbols-0187.md#sym-186892)

Комментарий исходника

```
Set the array of initial actions that the resulting IMC should be populated with
```

<a id="sym-187178"></a>

## UInputAction_Factory::ConfigureProperties

Plugins/EnhancedInput/Source/InputEditor/Public/InputEditorModule.h, строка 85 · prototype

```
UE_API bool UInputAction_Factory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0187.md#sym-186894)

<a id="sym-187179"></a>

## UInputAction_Factory::FactoryCreateNew

Plugins/EnhancedInput/Source/InputEditor/Public/InputEditorModule.h, строка 86 · prototype

```
UE_API UObject * UInputAction_Factory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0187.md#sym-186895)

<a id="sym-187180"></a>

## IAxFFileImporter::~IAxFFileImporter

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFFileImporter.h, строка 21 · function

```
IAxFFileImporter::~IAxFFileImporter()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-187181"></a>

## IAxFFileImporter::OpenFile

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFFileImporter.h, строка 23 · prototype

```
bool IAxFFileImporter::OpenFile(const FString & InFileName,const UAxFImporterOptions & InImporterOptions)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187182"></a>

## IAxFFileImporter::GetMaterialCountInFile

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFFileImporter.h, строка 24 · prototype

```
int IAxFFileImporter::GetMaterialCountInFile()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187183"></a>

## IAxFFileImporter::ImportMaterials

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFFileImporter.h, строка 25 · prototype

```
bool IAxFFileImporter::ImportMaterials(UObject * ParentPackage,EObjectFlags Flags,FProgressFunc ProgressFunc=nullptr)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187184"></a>

## IAxFFileImporter::SetTextureFactory

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFFileImporter.h, строка 26 · prototype

```
void IAxFFileImporter::SetTextureFactory(UTextureFactory * TextureFactory)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187185"></a>

## IAxFFileImporter::GetCreatedMaterials

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFFileImporter.h, строка 27 · prototype

```
TMap<FString,UMaterialInterface * > IAxFFileImporter::GetCreatedMaterials()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187186"></a>

## IAxFFileImporter::Reimport

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFFileImporter.h, строка 28 · prototype

```
bool IAxFFileImporter::Reimport(const FString & InFileName,const UAxFImporterOptions & InImporterOptions,UMaterialInterface * OutMaterial)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187187"></a>

## IAxFFileImporter::GetLogMessages

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFFileImporter.h, строка 30 · prototype

```
const TArray<AxFImporterLogging::FLogMessage> IAxFFileImporter::GetLogMessages()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187188"></a>

## FAxFLog::Error

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 71 · function

```
void FAxFLog::Error(const FString & Message)
```

AST · строки 71–75

```
73 Вызывает UE_LOGF(LogAxFImporter, Error, "%ls", *Message)
74 Вызывает Messages.Emplace(AxFImporterLogging::EMessageSeverity::Error, Message)
```

<a id="sym-187189"></a>

## FAxFLog::Warn

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 77 · function

```
void FAxFLog::Warn(const FString & Message)
```

AST · строки 77–81

```
79 Вызывает UE_LOGF(LogAxFImporter, Warning, "%ls", *Message)
80 Вызывает Messages.Emplace(AxFImporterLogging::EMessageSeverity::Warning, Message)
```

<a id="sym-187190"></a>

## FAxFLog::Info

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 83 · function

```
void FAxFLog::Info(const FString & Message)
```

Передаёт управление UE_LOGF с аргументами LogAxFImporter, Display, "%ls", *Message. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает UE_LOGF(LogAxFImporter, Display, "%ls", *Message)
```

<a id="sym-187191"></a>

## FAxFFileImporter::FAxFTextureSource::Init

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 113 · function

```
void FAxFFileImporter::FAxFTextureSource::Init(int32 InWidth,int32 InHeight,int32 InDepth,int32 InChannelCount)
```

AST · строки 113–122

```
115 Вызывает check(1 == InDepth)
116 Вызывает check(4 >= InChannelCount)
117 Записывает в Width значение InWidth
118 Записывает в Height значение InHeight
119 Записывает в Depth значение InDepth
120 Записывает в ChannelCount значение InChannelCount
121 Вызывает Pixels.SetNumUninitialized(Width * Height * InDepth * 4)
```

<a id="sym-187192"></a>

## FAxFFileImporter::FAxFTextureSource::GetChannelCount

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 124 · function

```
int32 FAxFFileImporter::FAxFTextureSource::GetChannelCount()
```

AST · строки 124–127

```
126 Возвращает ChannelCount
```

<a id="sym-187193"></a>

## FAxFFileImporter::FAxFTextureSource::GetPixelCount

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 129 · function

```
int32 FAxFFileImporter::FAxFTextureSource::GetPixelCount()
```

AST · строки 129–132

```
131 Возвращает Width * Height * Depth
```

<a id="sym-187194"></a>

## FAxFFileImporter::FAxFTextureSource::SetPixel

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 134 · function

```
void FAxFFileImporter::FAxFTextureSource::SetPixel(int32 PixelIndex,FLinearColor C)
```

AST · строки 134–140

```
136 Вызывает Pixels[PixelIndex * 4 + 0].Set(C.R)
137 Вызывает Pixels[PixelIndex * 4 + 1].Set(C.G)
138 Вызывает Pixels[PixelIndex * 4 + 2].Set(C.B)
139 Вызывает Pixels[PixelIndex * 4 + 3].Set(C.A)
```

<a id="sym-187195"></a>

## FAxFFileImporter::FAxFTextureSource::GetPixel

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 142 · function

```
FLinearColor FAxFFileImporter::FAxFTextureSource::GetPixel(int32 PixelIndex) const
```

AST · строки 142–150

```
144 Объявляет — FLinearColor C;
145 Записывает в C.R значение Pixels[PixelIndex * 4 + 0].GetFloat()
146 Записывает в C.G значение Pixels[PixelIndex * 4 + 1].GetFloat()
147 Записывает в C.B значение Pixels[PixelIndex * 4 + 2].GetFloat()
148 Записывает в C.A значение Pixels[PixelIndex * 4 + 3].GetFloat()
149 Возвращает C
```

<a id="sym-187196"></a>

## FAxFFileImporter::FAxFTextureSource::GetRGB

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 152 · function

```
FVector FAxFFileImporter::FAxFTextureSource::GetRGB(int32 PixelIndex)
```

AST · строки 152–156

```
154 Объявляет — FLinearColor C = GetPixel(PixelIndex);
155 Возвращает FVector(C.R, C.G, C.B)
```

<a id="sym-187197"></a>

## FAxFFileImporter::FAxFTextureSource::SetRGB

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 158 · function

```
void FAxFFileImporter::FAxFTextureSource::SetRGB(int32 PixelIndex,FVector C)
```

AST · строки 158–163

```
160 Вызывает Pixels[PixelIndex * 4 + 0].Set(C.X)
161 Вызывает Pixels[PixelIndex * 4 + 1].Set(C.Y)
162 Вызывает Pixels[PixelIndex * 4 + 2].Set(C.Z)
```

<a id="sym-187198"></a>

## FAxFFileImporter::FAxFTextureSource::GetRawPixelData

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 166 · function

```
const uint8 * FAxFFileImporter::FAxFTextureSource::GetRawPixelData()
```

AST · строки 166–169

```
168 Возвращает (const uint8*)Pixels.GetData()
```

<a id="sym-187199"></a>

## FAxFFileImporter::ICreatedMaterial::~ICreatedMaterial

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 202 · function

```
FAxFFileImporter::ICreatedMaterial::~ICreatedMaterial()
```

AST · строки 202–202

```
202 Пустое тело функции.
```

<a id="sym-187200"></a>

## FAxFFileImporter::ICreatedMaterial::Build

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 205 · prototype

```
void FAxFFileImporter::ICreatedMaterial::Build()
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187201"></a>

## FAxFFileImporter::ICreatedMaterial::SetTextureDiffuseColor

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 207 · prototype

```
void FAxFFileImporter::ICreatedMaterial::SetTextureDiffuseColor(FProcessedTextureSource)
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187202"></a>

## FAxFFileImporter::ICreatedMaterial::SetTextureAlpha

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 209 · prototype

```
void FAxFFileImporter::ICreatedMaterial::SetTextureAlpha(FProcessedTextureSource)
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187203"></a>

## FAxFFileImporter::ICreatedMaterial::SetTextureNormal

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 211 · prototype

```
void FAxFFileImporter::ICreatedMaterial::SetTextureNormal(FProcessedTextureSource)
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187204"></a>

## FAxFFileImporter::ICreatedMaterial::SetTextureSpecularColor

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 213 · prototype

```
void FAxFFileImporter::ICreatedMaterial::SetTextureSpecularColor(FProcessedTextureSource)
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187205"></a>

## FAxFFileImporter::ICreatedMaterial::SetTextureFresnel

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 214 · prototype

```
void FAxFFileImporter::ICreatedMaterial::SetTextureFresnel(FProcessedTextureSource)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187206"></a>

## FAxFFileImporter::ICreatedMaterial::SetTextureSpecularLobe

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 215 · prototype

```
void FAxFFileImporter::ICreatedMaterial::SetTextureSpecularLobe(FProcessedTextureSource)
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187207"></a>

## FAxFFileImporter::ICreatedMaterial::SetIsAnisotropic

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 216 · prototype

```
void FAxFFileImporter::ICreatedMaterial::SetIsAnisotropic(bool InIsAnisotropic)
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187208"></a>

## FAxFFileImporter::ICreatedMaterial::SetHasFresnel

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 217 · prototype

```
void FAxFFileImporter::ICreatedMaterial::SetHasFresnel(bool InHasFresnel)
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187209"></a>

## FAxFFileImporter::ICreatedMaterial::SetTextureClearcoatColor

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 219 · prototype

```
void FAxFFileImporter::ICreatedMaterial::SetTextureClearcoatColor(FProcessedTextureSource)
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187210"></a>

## FAxFFileImporter::ICreatedMaterial::SetTextureClearcoatIOR

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 220 · prototype

```
void FAxFFileImporter::ICreatedMaterial::SetTextureClearcoatIOR(FProcessedTextureSource)
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187211"></a>

## FAxFFileImporter::ICreatedMaterial::SetTextureClearcoatNormal

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 221 · prototype

```
void FAxFFileImporter::ICreatedMaterial::SetTextureClearcoatNormal(FProcessedTextureSource)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187212"></a>

## FAxFFileImporter::ICreatedMaterial::SetTextureCarpaint2BRDFColors

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 223 · prototype

```
void FAxFFileImporter::ICreatedMaterial::SetTextureCarpaint2BRDFColors(FProcessedTextureSource)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187213"></a>

## FAxFFileImporter::ICreatedMaterial::SetTextureCarpaint2BTFFlakes

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 224 · prototype

```
void FAxFFileImporter::ICreatedMaterial::SetTextureCarpaint2BTFFlakes(FProcessedTextureSource,FFlakesTextureAtlas)
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187214"></a>

## FAxFFileImporter::ICreatedMaterial::SetTextureCarpaintClearcoatNormal

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 225 · prototype

```
void FAxFFileImporter::ICreatedMaterial::SetTextureCarpaintClearcoatNormal(FProcessedTextureSource)
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187215"></a>

## FAxFFileImporter::ICreatedMaterial::SetTextureHeight

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 227 · prototype

```
void FAxFFileImporter::ICreatedMaterial::SetTextureHeight(FProcessedTextureSource ProcessedTextureSource)
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187216"></a>

## FAxFFileImporter::ICreatedMaterial::SetName

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 229 · function

```
void FAxFFileImporter::ICreatedMaterial::SetName(FString InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–232

```
231 Записывает в Name значение InName
```

<a id="sym-187217"></a>

## FAxFFileImporter::ICreatedMaterial::SetRepresentationHandle

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 236 · function

```
void FAxFFileImporter::ICreatedMaterial::SetRepresentationHandle(axf::decoding::AXF_REPRESENTATION_HANDLE RepresentationHandle)
```

Выполняет присваивание Representation.Handle из RepresentationHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 236–239

```
238 Записывает в Representation.Handle значение RepresentationHandle
```

<a id="sym-187218"></a>

## FAxFFileImporter::ICreatedMaterial::SetRepresentationClassName

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 241 · function

```
void FAxFFileImporter::ICreatedMaterial::SetRepresentationClassName(FString RepresentationClassName)
```

Выполняет присваивание Representation.ClassName из RepresentationClassName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 241–244

```
243 Записывает в Representation.ClassName значение RepresentationClassName
```

<a id="sym-187219"></a>

## FAxFFileImporter::ICreatedMaterial::GetRepresentationHandle

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 246 · function

```
axf::decoding::AXF_REPRESENTATION_HANDLE FAxFFileImporter::ICreatedMaterial::GetRepresentationHandle()
```

AST · строки 246–249

```
248 Возвращает Representation.Handle
```

<a id="sym-187220"></a>

## FAxFFileImporter::ICreatedMaterial::SetMaterialIntefrace

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 253 · function

```
void FAxFFileImporter::ICreatedMaterial::SetMaterialIntefrace(UMaterial * NewMaterial)
```

Выполняет присваивание Material из NewMaterial. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 253–256

```
255 Записывает в Material значение NewMaterial
```

<a id="sym-187221"></a>

## FAxFFileImporter::ICreatedMaterial::GetMaterialInterface

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 258 · function

```
UMaterial * FAxFFileImporter::ICreatedMaterial::GetMaterialInterface()
```

AST · строки 258–261

```
260 Возвращает Material
```

<a id="sym-187222"></a>

## FAxFFileImporter::ICreatedMaterial::SetNoRefraction

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 266 · function

```
void FAxFFileImporter::ICreatedMaterial::SetNoRefraction(bool PropertyValue)
```

Выполняет присваивание bNoRefraction из PropertyValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 266–269

```
268 Записывает в bNoRefraction значение PropertyValue
```

<a id="sym-187223"></a>

## FAxFFileImporter::ICreatedMaterial::SetCT_F0s

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 271 · function

```
void FAxFFileImporter::ICreatedMaterial::SetCT_F0s(TArray<float> PropertyValue)
```

Выполняет присваивание CT_F0s из PropertyValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 271–274

```
273 Записывает в CT_F0s значение PropertyValue
```

<a id="sym-187224"></a>

## FAxFFileImporter::ICreatedMaterial::SetCT_Coeffs

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 276 · function

```
void FAxFFileImporter::ICreatedMaterial::SetCT_Coeffs(TArray<float> PropertyValue)
```

Выполняет присваивание CT_Coeffs из PropertyValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 276–279

```
278 Записывает в CT_Coeffs значение PropertyValue
```

<a id="sym-187225"></a>

## FAxFFileImporter::ICreatedMaterial::SetCT_Spreads

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 281 · function

```
void FAxFFileImporter::ICreatedMaterial::SetCT_Spreads(TArray<float> PropertyValue)
```

Выполняет присваивание CT_Spreads из PropertyValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 281–284

```
283 Записывает в CT_Spreads значение PropertyValue
```

<a id="sym-187226"></a>

## FAxFFileImporter::ICreatedMaterial::SetCT_Diffuse

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 286 · function

```
void FAxFFileImporter::ICreatedMaterial::SetCT_Diffuse(float PropertyValue)
```

Выполняет присваивание CT_Diffuse из PropertyValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 286–289

```
288 Записывает в CT_Diffuse значение PropertyValue
```

<a id="sym-187227"></a>

## FAxFFileImporter::ICreatedMaterial::SetCC_IOR

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 291 · function

```
void FAxFFileImporter::ICreatedMaterial::SetCC_IOR(float PropertyValue)
```

Выполняет присваивание CC_IOR из PropertyValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 291–294

```
293 Записывает в CC_IOR значение PropertyValue
```

<a id="sym-187228"></a>

## FAxFFileImporter::ICreatedMaterial::SetFlakesMaxThetaI

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 296 · function

```
void FAxFFileImporter::ICreatedMaterial::SetFlakesMaxThetaI(int PropertyValue)
```

Выполняет присваивание FlakesMaxThetaI из PropertyValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 296–299

```
298 Записывает в FlakesMaxThetaI значение PropertyValue
```

<a id="sym-187229"></a>

## FAxFFileImporter::ICreatedMaterial::SetFlakesNumThetaF

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 301 · function

```
void FAxFFileImporter::ICreatedMaterial::SetFlakesNumThetaF(int PropertyValue)
```

Выполняет присваивание FlakesNumThetaF из PropertyValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 301–304

```
303 Записывает в FlakesNumThetaF значение PropertyValue
```

<a id="sym-187230"></a>

## FAxFFileImporter::ICreatedMaterial::SetFlakesNumThetaI

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 306 · function

```
void FAxFFileImporter::ICreatedMaterial::SetFlakesNumThetaI(int PropertyValue)
```

Выполняет присваивание FlakesNumThetaI из PropertyValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 306–309

```
308 Записывает в FlakesNumThetaI значение PropertyValue
```

<a id="sym-187231"></a>

## FAxFFileImporter::ICreatedMaterial::SetFlakesThetaFISliceLUT

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 311 · function

```
void FAxFFileImporter::ICreatedMaterial::SetFlakesThetaFISliceLUT(UTexture2D * Texture)
```

Выполняет присваивание FlakesThetaFISliceLUT из Texture. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 311–314

```
313 Записывает в FlakesThetaFISliceLUT значение Texture
```

<a id="sym-187232"></a>

## FAxFFileImporter::ICreatedMaterial::CreateFunction

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 319 · function

```
UMaterialFunction * FAxFFileImporter::ICreatedMaterial::CreateFunction(const FString & FunctionName,const TFunction<void (UMaterialFunction *)> & Generate)
```

AST · строки 319–340

```
321 Объявляет — const FString& AssetPath = TEXT("/Game/AxF");
323 Объявляет — FString FunctionPackageName = UPackageTools::SanitizePackageName(*(AssetPath / FunctionName));
324 Объявляет — UPackage* Package = CreatePackage(*FunctionPackageName);
326 Объявляет — UMaterialFunction* Function = NewObject<UMaterialFunction>(Package, UMaterialFunction::StaticClass(), FName(*Name), RF_Public | RF_Standalone);
328 Вызывает check(Function)
329 Записывает в Function->StateId значение FGuid::NewGuid()
331 Вызывает Generate(Function)
334 Вызывает UMaterialEditingLibrary::LayoutMaterialFunctionExpressions(Function)
336 Вызывает Function->PostLoad()
337 Вызывает FAssetRegistryModule::AssetCreated(Function)
338 Вызывает Function->MarkPackageDirty()
339 Возвращает Function
```

<a id="sym-187233"></a>

## FAxFFileImporter::ICreatedMaterial::CreateMaterialExpression

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 343 · function

```
MaterialExpressionType * FAxFFileImporter::ICreatedMaterial::CreateMaterialExpression()
```

AST · строки 343–370

```
345 Объявляет — MaterialExpressionType* Expression = NewObject<MaterialExpressionType>(Material);
347 Если (Material->IsA<UMaterial>())
349   Вызывает Material->GetExpressionCollection().AddExpression(Expression)
350   Записывает в Expression->Material значение Material
354 Вызывает Expression->UpdateMaterialExpressionGuid(true, true)
357 Вызывает Expression->UpdateParameterGuid(true, true)
358 Если (Expression->HasAParameterName())
360   Вызывает Expression->ValidateParameterName(false)
362 Если (Material->IsA<UMaterial>())
364   Вызывает Material->AddExpressionParameter(Expression, Material->EditorParameters)
367 Вызывает Expression->MarkPackageDirty()
369 Возвращает Expression
```

<a id="sym-187234"></a>

## FAxFFileImporter::ICreatedMaterial::FMaterialExpressionWrapper::FMaterialExpressionWrapper

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 375 · function

```
FAxFFileImporter::ICreatedMaterial::FMaterialExpressionWrapper::FMaterialExpressionWrapper()
```

AST · строки 375–375

```
375 Пустое тело функции.
```

<a id="sym-187235"></a>

## FAxFFileImporter::ICreatedMaterial::FMaterialExpressionWrapper::FMaterialExpressionWrapper

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 376 · function

```
FAxFFileImporter::ICreatedMaterial::FMaterialExpressionWrapper::FMaterialExpressionWrapper(UMaterialExpression * Expression)
```

AST · строки 376–376

```
376 Инициализирует — :Expression(Expression), OutputIndex(0)
376 Пустое тело функции.
```

<a id="sym-187236"></a>

## FAxFFileImporter::ICreatedMaterial::FMaterialExpressionWrapper::FMaterialExpressionWrapper

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 377 · function

```
FAxFFileImporter::ICreatedMaterial::FMaterialExpressionWrapper::FMaterialExpressionWrapper(UMaterialExpression * Expression,int32 OutputIndex)
```

AST · строки 377–377

```
377 Инициализирует — :Expression(Expression), OutputIndex(OutputIndex)
377 Пустое тело функции.
```

<a id="sym-187237"></a>

## FAxFFileImporter::ICreatedMaterial::FMaterialExpressionWrapper::operator bool

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 382 · function

```
FAxFFileImporter::ICreatedMaterial::FMaterialExpressionWrapper::operator bool()
```

Результат определяет оператор != для левого операнда Expression и правого операнда nullptr.

Границы Ctags · строки 382–385

```
384 Возвращает Expression != nullptr
```

<a id="sym-187238"></a>

## FAxFFileImporter::ICreatedMaterial::Vec3

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 389 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::Vec3(float R,float G,float B)
```

AST · строки 389–396

```
391 Объявляет — UMaterialExpressionConstant3Vector* Result = CreateMaterialExpression<UMaterialExpressionConstant3Vector>();
392 Записывает в Result->Constant.R значение R
393 Записывает в Result->Constant.G значение G
394 Записывает в Result->Constant.B значение B
395 Возвращает Box(Result)
```

<a id="sym-187239"></a>

## FAxFFileImporter::ICreatedMaterial::If

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 398 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::If(FMaterialExpressionWrapper A,FMaterialExpressionWrapper B,FMaterialExpressionWrapper Less,FMaterialExpressionWrapper NotLess)
```

AST · строки 398–406

```
400 Объявляет — UMaterialExpressionIf* Result = CreateMaterialExpression<UMaterialExpressionIf>();
401 Вызывает Connect(Result->A, A)
402 Вызывает Connect(Result->B, B)
403 Вызывает Connect(Result->AGreaterThanB, NotLess)
404 Вызывает Connect(Result->ALessThanB, Less)
405 Возвращает Result
```

<a id="sym-187240"></a>

## FAxFFileImporter::ICreatedMaterial::Lerp

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 408 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::Lerp(FMaterialExpressionWrapper A,FMaterialExpressionWrapper B,FMaterialExpressionWrapper Alpha)
```

AST · строки 408–415

```
410 Объявляет — UMaterialExpressionLinearInterpolate* Result = CreateMaterialExpression<UMaterialExpressionLinearInterpolate>();
411 Вызывает Connect(Result->A, A)
412 Вызывает Connect(Result->B, B)
413 Вызывает Connect(Result->Alpha, Alpha)
414 Возвращает Result
```

<a id="sym-187241"></a>

## FAxFFileImporter::ICreatedMaterial::Add

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 417 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::Add(FMaterialExpressionWrapper A,FMaterialExpressionWrapper B)
```

AST · строки 417–425

```
419 Объявляет — UMaterialExpressionAdd* Result = CreateMaterialExpression<UMaterialExpressionAdd>();
421 Вызывает Connect(Result->A, A)
422 Вызывает Connect(Result->B, B)
424 Возвращает Box(Result)
```

<a id="sym-187242"></a>

## FAxFFileImporter::ICreatedMaterial::Add

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 427 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::Add(FMaterialExpressionWrapper A,float B)
```

AST · строки 427–435

```
429 Объявляет — UMaterialExpressionAdd* Result = CreateMaterialExpression<UMaterialExpressionAdd>();
431 Вызывает Connect(Result->A, A)
432 Записывает в Result->ConstB значение B
434 Возвращает Box(Result)
```

<a id="sym-187243"></a>

## FAxFFileImporter::ICreatedMaterial::Add

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 437 · function

```
UMaterialExpression * FAxFFileImporter::ICreatedMaterial::Add(UMaterialExpression * A,UMaterialExpression * B)
```

AST · строки 437–440

```
439 Возвращает UnBox(Add(Box(A), Box(B)))
```

<a id="sym-187244"></a>

## FAxFFileImporter::ICreatedMaterial::Sub

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 442 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::Sub(FMaterialExpressionWrapper A,FMaterialExpressionWrapper B)
```

AST · строки 442–450

```
444 Объявляет — UMaterialExpressionSubtract* Result = CreateMaterialExpression<UMaterialExpressionSubtract>();
446 Вызывает Connect(Result->A, A)
447 Вызывает Connect(Result->B, B)
449 Возвращает Box(Result)
```

<a id="sym-187245"></a>

## FAxFFileImporter::ICreatedMaterial::Sub

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 452 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::Sub(float A,FMaterialExpressionWrapper B)
```

AST · строки 452–458

```
454 Объявляет — UMaterialExpressionSubtract* Product = CreateMaterialExpression<UMaterialExpressionSubtract>();
455 Записывает в Product->ConstA значение A
456 Вызывает Product->B.Connect(B.OutputIndex, B.Expression)
457 Возвращает Box(Product)
```

<a id="sym-187246"></a>

## FAxFFileImporter::ICreatedMaterial::Dot

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 460 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::Dot(FMaterialExpressionWrapper A,FMaterialExpressionWrapper B)
```

AST · строки 460–466

```
462 Объявляет — UMaterialExpressionDotProduct* Result = CreateMaterialExpression<UMaterialExpressionDotProduct>();
463 Вызывает Connect(Result->A, A)
464 Вызывает Connect(Result->B, B)
465 Возвращает Box(Result)
```

<a id="sym-187247"></a>

## FAxFFileImporter::ICreatedMaterial::Clamp

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 468 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::Clamp(FMaterialExpressionWrapper V,float Min,float Max)
```

AST · строки 468–476

```
470 Объявляет — UMaterialExpressionClamp* Result = CreateMaterialExpression<UMaterialExpressionClamp>();
471 Записывает в Result->MinDefault значение Min
472 Записывает в Result->MaxDefault значение Max
473 Вызывает Result->Input.Connect(V.OutputIndex, V.Expression)
475 Возвращает Box(Result)
```

<a id="sym-187248"></a>

## FAxFFileImporter::ICreatedMaterial::Floor

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 478 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::Floor(FMaterialExpressionWrapper V)
```

AST · строки 478–483

```
480 Объявляет — UMaterialExpressionFloor* Result = CreateMaterialExpression<UMaterialExpressionFloor>();
481 Вызывает Result->Input.Connect(V.OutputIndex, V.Expression)
482 Возвращает Box(Result)
```

<a id="sym-187249"></a>

## FAxFFileImporter::ICreatedMaterial::Frac

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 485 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::Frac(FMaterialExpressionWrapper V)
```

AST · строки 485–490

```
487 Объявляет — UMaterialExpressionFrac* Result = CreateMaterialExpression<UMaterialExpressionFrac>();
488 Вызывает Result->Input.Connect(V.OutputIndex, V.Expression)
489 Возвращает Box(Result)
```

<a id="sym-187250"></a>

## FAxFFileImporter::ICreatedMaterial::Normalize

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 492 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::Normalize(FMaterialExpressionWrapper V)
```

AST · строки 492–497

```
494 Объявляет — UMaterialExpressionNormalize* Result = CreateMaterialExpression<UMaterialExpressionNormalize>();
495 Вызывает Result->VectorInput.Connect(V.OutputIndex, V.Expression)
496 Возвращает Box(Result)
```

<a id="sym-187251"></a>

## FAxFFileImporter::ICreatedMaterial::Mul

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 499 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::Mul(FMaterialExpressionWrapper V,float B)
```

AST · строки 499–505

```
501 Объявляет — UMaterialExpressionMultiply* Product = CreateMaterialExpression<UMaterialExpressionMultiply>();
502 Вызывает Product->A.Connect(V.OutputIndex, V.Expression)
503 Записывает в Product->ConstB значение B
504 Возвращает Box(Product)
```

<a id="sym-187252"></a>

## FAxFFileImporter::ICreatedMaterial::Mul

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 507 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::Mul(float A,FMaterialExpressionWrapper B)
```

AST · строки 507–513

```
509 Объявляет — UMaterialExpressionMultiply* Product = CreateMaterialExpression<UMaterialExpressionMultiply>();
510 Записывает в Product->ConstA значение A
511 Вызывает Product->B.Connect(B.OutputIndex, B.Expression)
512 Возвращает Box(Product)
```

<a id="sym-187253"></a>

## FAxFFileImporter::ICreatedMaterial::Mul

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 515 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::Mul(FMaterialExpressionWrapper A,FMaterialExpressionWrapper B)
```

AST · строки 515–521

```
517 Объявляет — UMaterialExpressionMultiply* Product = CreateMaterialExpression<UMaterialExpressionMultiply>();
518 Вызывает Product->A.Connect(A.OutputIndex, A.Expression)
519 Вызывает Product->B.Connect(B.OutputIndex, B.Expression)
520 Возвращает Box(Product)
```

<a id="sym-187254"></a>

## FAxFFileImporter::ICreatedMaterial::Div

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 523 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::Div(FMaterialExpressionWrapper A,FMaterialExpressionWrapper B)
```

AST · строки 523–529

```
525 Объявляет — UMaterialExpressionDivide* Product = CreateMaterialExpression<UMaterialExpressionDivide>();
526 Вызывает Product->A.Connect(A.OutputIndex, A.Expression)
527 Вызывает Product->B.Connect(B.OutputIndex, B.Expression)
528 Возвращает Box(Product)
```

<a id="sym-187255"></a>

## FAxFFileImporter::ICreatedMaterial::Acos

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 531 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::Acos(FMaterialExpressionWrapper V)
```

AST · строки 531–536

```
533 Объявляет — UMaterialExpressionArccosine* Result = CreateMaterialExpression<UMaterialExpressionArccosine>();
534 Вызывает Result->Input.Connect(V.OutputIndex, V.Expression)
535 Возвращает Box(Result)
```

<a id="sym-187256"></a>

## FAxFFileImporter::ICreatedMaterial::Sqrt

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 538 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::Sqrt(FMaterialExpressionWrapper V)
```

AST · строки 538–543

```
540 Объявляет — UMaterialExpressionSquareRoot* Result = CreateMaterialExpression<UMaterialExpressionSquareRoot>();
541 Вызывает Result->Input.Connect(V.OutputIndex, V.Expression)
542 Возвращает Box(Result)
```

<a id="sym-187257"></a>

## FAxFFileImporter::ICreatedMaterial::Fresnel

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 546 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::Fresnel(FMaterialExpressionWrapper BaseReflectFraction)
```

AST · строки 546–551

```
548 Объявляет — UMaterialExpressionFresnel* Result = CreateMaterialExpression<UMaterialExpressionFresnel>();
549 Вызывает Result->BaseReflectFractionIn.Connect(BaseReflectFraction.OutputIndex, BaseReflectFraction.Expression)
550 Возвращает Box(Result)
```

<a id="sym-187258"></a>

## FAxFFileImporter::ICreatedMaterial::Append

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 553 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::Append(FMaterialExpressionWrapper A,FMaterialExpressionWrapper B)
```

AST · строки 553–559

```
555 Объявляет — UMaterialExpressionAppendVector* Result = CreateMaterialExpression<UMaterialExpressionAppendVector>();
556 Вызывает Result->A.Connect(A.OutputIndex, A.Expression)
557 Вызывает Result->B.Connect(B.OutputIndex, B.Expression)
558 Возвращает Box(Result)
```

<a id="sym-187259"></a>

## FAxFFileImporter::ICreatedMaterial::Mask

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 561 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::Mask(FMaterialExpressionWrapper BaseReflectFraction,bool R,bool G,bool B,bool A=false)
```

AST · строки 561–571

```
563 Объявляет — UMaterialExpressionComponentMask* Result = CreateMaterialExpression<UMaterialExpressionComponentMask>();
564 Вызывает Connect(Result->Input, BaseReflectFraction)
565 Записывает в Result->R значение R
566 Записывает в Result->G значение G
567 Записывает в Result->B значение B
568 Записывает в Result->A значение A
570 Возвращает Box(Result)
```

<a id="sym-187260"></a>

## FAxFFileImporter::ICreatedMaterial::R

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 573 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::R(FMaterialExpressionWrapper V)
```

Возвращает результат Mask с аргументами V, true, false, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 573–576

```
575 Возвращает Mask(V, true, false, false)
```

<a id="sym-187261"></a>

## FAxFFileImporter::ICreatedMaterial::G

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 578 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::G(FMaterialExpressionWrapper V)
```

Возвращает результат Mask с аргументами V, false, true, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–581

```
580 Возвращает Mask(V, false, true, false)
```

<a id="sym-187262"></a>

## FAxFFileImporter::ICreatedMaterial::B

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 583 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::B(FMaterialExpressionWrapper V)
```

Возвращает результат Mask с аргументами V, false, false, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 583–586

```
585 Возвращает Mask(V, false, false, true)
```

<a id="sym-187263"></a>

## FAxFFileImporter::ICreatedMaterial::Box

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 588 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::Box(UMaterialExpression * Expression)
```

Возвращает результат FMaterialExpressionWrapper с аргументами Expression. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 588–591

```
590 Возвращает FMaterialExpressionWrapper(Expression)
```

<a id="sym-187264"></a>

## FAxFFileImporter::ICreatedMaterial::Box

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 593 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::Box(UMaterialExpression * Expression,int32 OutputIndex)
```

Возвращает результат FMaterialExpressionWrapper с аргументами Expression, OutputIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 593–596

```
595 Возвращает FMaterialExpressionWrapper(Expression, OutputIndex)
```

<a id="sym-187265"></a>

## FAxFFileImporter::ICreatedMaterial::UnBox

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 598 · function

```
UMaterialExpression * FAxFFileImporter::ICreatedMaterial::UnBox(FMaterialExpressionWrapper Wrapper)
```

AST · строки 598–602

```
600 Вызывает check(0 == Wrapper.OutputIndex)
601 Возвращает Wrapper.Expression
```

<a id="sym-187266"></a>

## FAxFFileImporter::ICreatedMaterial::SampleTexture

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 604 · function

```
UMaterialExpressionTextureSample * FAxFFileImporter::ICreatedMaterial::SampleTexture(EMaterialSamplerType SamplerType,UTexture2D * Texture,FMaterialExpressionWrapper Coordinate)
```

AST · строки 604–615

```
606 Объявляет — UMaterialExpressionTextureObject* ExpressionTextureObject = Cast<UMaterialExpressionTextureObject>(UMaterialEditingLibrary::CreateMaterialExpression(Material, UMaterialExpressionTextureObject::StaticClass()));
607 Записывает в ExpressionTextureObject->SamplerType значение SamplerType
608 Записывает в ExpressionTextureObject->Texture значение Texture
610 Объявляет — UMaterialExpressionTextureSample* ExpressionTextureSample = Cast<UMaterialExpressionTextureSample>(UMaterialEditingLibrary::CreateMaterialExpression(Material, UMaterialExpressionTextureSample::StaticClass()));
611 Вызывает ExpressionTextureSample->TextureObject.Connect(0, ExpressionTextureObject)
612 Вызывает Connect(ExpressionTextureSample->Coordinates, Coordinate)
614 Возвращает ExpressionTextureSample
```

<a id="sym-187267"></a>

## FAxFFileImporter::ICreatedMaterial::SampleBaseColorTexture

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 618 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::SampleBaseColorTexture(FProcessedTextureSource Source,FMaterialExpressionWrapper Coordinate,float IntensityFactor)
```

AST · строки 618–641

```
620 Если (Source.Texture)
622   Объявляет — auto Sampled = SampleTexture(Source.SamplerType, Source.Texture, Coordinate);
623   Если (Source.Scale != FVector::OneVector)
632     Объявляет — float Scale = FMath::Min(IntensityFactor, Source.MaxColorFactorToAvoidClamping);
633     Возвращает Mul(Sampled, Constant(Source.Scale*Scale))
635   Иначе
637     Возвращает Mul(Sampled, Constant(IntensityFactor))
640 Возвращает Constant(Source.Constant)
```

<a id="sym-187268"></a>

## FAxFFileImporter::ICreatedMaterial::SampleTexture

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 643 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::SampleTexture(FProcessedTextureSource Source,FMaterialExpressionWrapper Coordinate)
```

AST · строки 643–651

```
645 Если (Source.Texture)
647   Объявляет — auto Sampled = SampleTexture(Source.SamplerType, Source.Texture, Coordinate);
648   Возвращает (Source.Scale != FVector::OneVector) ? Mul(Sampled, Constant(Source.Scale)) : Sampled
650 Возвращает Constant(Source.Constant)
```

<a id="sym-187269"></a>

## FAxFFileImporter::ICreatedMaterial::SimpleTextureExpression

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 653 · function

```
FMaterialExpressionWrapper FAxFFileImporter::ICreatedMaterial::SimpleTextureExpression(FProcessedTextureSource Source)
```

AST · строки 653–669

```
656 Если (Source.Texture)
658   Объявляет — UMaterialExpressionTextureCoordinate* ExpressionTextureCoordinate = Cast<UMaterialExpressionTextureCoordinate>(UMaterialEditingLibrary::CreateMaterialExpression(Material, UMaterialExpressionTextureCoordinate::StaticClass()));
659   Записывает в ExpressionTextureCoordinate->CoordinateIndex значение 0
660   Записывает в ExpressionTextureCoordinate->UTiling значение Source.Tiling.X
661   Записывает в ExpressionTextureCoordinate->VTiling значение Source.Tiling.Y
663   Возвращает SampleTexture(Source, ExpressionTextureCoordinate)
665 Иначе
667   Возвращает Constant(Source.Constant)
```

<a id="sym-187270"></a>

## FAxFFileImporter::ICreatedMaterial::Constant

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 671 · function

```
UMaterialExpressionConstant * FAxFFileImporter::ICreatedMaterial::Constant(float Value)
```

AST · строки 671–676

```
673 Объявляет — UMaterialExpressionConstant* Result = CreateMaterialExpression<UMaterialExpressionConstant>();
674 Записывает в Result->R значение Value
675 Возвращает Result
```

<a id="sym-187271"></a>

## FAxFFileImporter::ICreatedMaterial::Constant

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 678 · function

```
UMaterialExpressionConstant2Vector * FAxFFileImporter::ICreatedMaterial::Constant(float R,float G)
```

AST · строки 678–684

```
680 Объявляет — UMaterialExpressionConstant2Vector* Result = CreateMaterialExpression<UMaterialExpressionConstant2Vector>();
681 Записывает в Result->R значение R
682 Записывает в Result->G значение G
683 Возвращает Result
```

<a id="sym-187272"></a>

## FAxFFileImporter::ICreatedMaterial::Constant

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 686 · function

```
UMaterialExpressionConstant3Vector * FAxFFileImporter::ICreatedMaterial::Constant(float R,float G,float B)
```

AST · строки 686–693

```
688 Объявляет — UMaterialExpressionConstant3Vector* Result = CreateMaterialExpression<UMaterialExpressionConstant3Vector>();
689 Записывает в Result->Constant.R значение R
690 Записывает в Result->Constant.G значение G
691 Записывает в Result->Constant.B значение B
692 Возвращает Result
```

<a id="sym-187273"></a>

## FAxFFileImporter::ICreatedMaterial::Constant

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 695 · function

```
UMaterialExpressionConstant3Vector * FAxFFileImporter::ICreatedMaterial::Constant(FVector V)
```

Возвращает результат Constant с аргументами V.X, V.Y, V.Z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 695–698

```
697 Возвращает Constant(V.X, V.Y, V.Z)
```

<a id="sym-187274"></a>

## FAxFFileImporter::ICreatedMaterial::Sqrt

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 700 · function

```
UMaterialExpressionSquareRoot * FAxFFileImporter::ICreatedMaterial::Sqrt(UMaterialExpression * Value)
```

AST · строки 700–705

```
702 Объявляет — UMaterialExpressionSquareRoot* Result = CreateMaterialExpression<UMaterialExpressionSquareRoot>();
703 Вызывает Result->Input.Connect(0, Value)
704 Возвращает Result
```

<a id="sym-187275"></a>

## FAxFFileImporter::ICreatedMaterial::Connect

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 708 · function

```
void FAxFFileImporter::ICreatedMaterial::Connect(InputType & Input,FMaterialExpressionWrapper V)
```

AST · строки 708–712

```
710 Вызывает check(V.Expression)
711 Вызывает Input.Connect(V.OutputIndex, V.Expression)
```

<a id="sym-187276"></a>

## FAxFFileImporter::FUeGgxBRDF::Saturate

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 732 · function

```
float FAxFFileImporter::FUeGgxBRDF::Saturate(float V)
```

AST · строки 732–735

```
734 Возвращает FMath::Max(0.0f, FMath::Min(V, 1.0f))
```

<a id="sym-187277"></a>

## FAxFFileImporter::FUeGgxBRDF::D_GGX

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 740 · function

```
float FAxFFileImporter::FUeGgxBRDF::D_GGX(float a2,float NoH)
```

AST · строки 740–744

```
742 Объявляет — float d = (NoH * a2 - NoH) * NoH + 1;
743 Возвращает a2 / (PI * d * d)
```

<a id="sym-187278"></a>

## FAxFFileImporter::FUeGgxBRDF::Vis_SmithJointApprox

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 748 · function

```
float FAxFFileImporter::FUeGgxBRDF::Vis_SmithJointApprox(float a2,float NoV,float NoL)
```

AST · строки 748–754

```
750 Объявляет — float a = sqrt(a2);
751 Объявляет — float Vis_SmithV = NoL * (NoV * (1 - a) + a);
752 Объявляет — float Vis_SmithL = NoV * (NoL * (1 - a) + a);
753 Возвращает 0.5f * 1.0f /(Vis_SmithV + Vis_SmithL)
```

<a id="sym-187279"></a>

## FAxFFileImporter::FUeGgxBRDF::F_Schlick

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 757 · function

```
FVector FAxFFileImporter::FUeGgxBRDF::F_Schlick(FVector SpecularColor,float VoH)
```

AST · строки 757–766

```
760 Объявляет — float Fc = FMath::Pow(1 - VoH, 5);
764 Возвращает FVector(Saturate(50.0 * SpecularColor.Y) * Fc) + (1 - Fc) * SpecularColor
```

<a id="sym-187280"></a>

## FAxFFileImporter::FUeGgxBRDF::SpecularGGX

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 769 · function

```
FVector FAxFFileImporter::FUeGgxBRDF::SpecularGGX(float Roughness,FVector SpecularColor,float NoV,float NoL,float NoH,float VoH)
```

AST · строки 769–781

```
771 Объявляет — float a2 = FMath::Pow(Roughness, 4);
773 Объявляет — float Energy = 1.0f;
776 Объявляет — float D = D_GGX(a2, NoH) * Energy;
777 Объявляет — float Vis = Vis_SmithJointApprox(a2, NoV, NoL);
778 Объявляет — FVector F = F_Schlick(SpecularColor, VoH);
780 Возвращает (D * Vis) * F
```

<a id="sym-187281"></a>

## FAxFFileImporter::FCarPaint2BRDF::CT_F

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 797 · function

```
float FAxFFileImporter::FCarPaint2BRDF::CT_F(float H_V,float F0)
```

AST · строки 797–800

```
799 Возвращает F0 + (1.0 - F0) * FMath::Pow(1.0 - H_V, 5)
```

<a id="sym-187282"></a>

## FAxFFileImporter::FCarPaint2BRDF::CT_D

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 803 · function

```
float FAxFFileImporter::FCarPaint2BRDF::CT_D(float N_H,float m)
```

AST · строки 803–807

```
805 Объявляет — float CosSqr = FMath::Square(N_H);
806 Возвращает FMath::Exp((CosSqr - 1.0) / (CosSqr * FMath::Square(m))) / (FMath::Square(m) * FMath::Square(CosSqr))
```

<a id="sym-187283"></a>

## FAxFFileImporter::FCarPaint2BRDF::CT_G

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 809 · function

```
float FAxFFileImporter::FCarPaint2BRDF::CT_G(float NoV,float NoL,float NoH,float HoV)
```

AST · строки 809–812

```
811 Возвращает FMath::Min(1.0f, FMath::Min((2.0f * NoH * NoV / HoV), (2.0f * NoH * NoL / HoV)))
```

<a id="sym-187284"></a>

## FAxFFileImporter::FCarPaint2BRDF::CT

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 814 · function

```
float FAxFFileImporter::FCarPaint2BRDF::CT(const FParams & params,int LobeCount,float NoV,float NoL,float NoH,float HoV)
```

AST · строки 814–826

```
816 Объявляет — float Result = params.Diffuse / PI;
819 Объявляет — float Scale = CT_G(NoH, NoV, NoL, HoV) / (PI * NoV * NoL);
820 Цикл — for (int32 LobeIndex = 0; LobeIndex < LobeCount; ++LobeIndex)
822   Объявляет — float Spread = params.Spreads[LobeIndex];
823   Обновляет Result операцией += с params.Coeffs[LobeIndex] * CT_D(NoH, Spread) * CT_F(HoV, params.F0s[LobeIndex]) * Scale
825 Возвращает Result
```

<a id="sym-187285"></a>

## FAxFFileImporter::FCreatedCarpaint2Material::Build

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 855 · function

```
void FAxFFileImporter::FCreatedCarpaint2Material::Build()
```

AST · строки 855–1055

```
857 Вызывает FitBRDF()
859 Объявляет — auto BaseColor = Box(nullptr);
860 Объявляет — auto Specular = Box(nullptr);
862 Объявляет — UMaterialEditorOnlyData* MaterialEditorOnly = Material->GetEditorOnlyData();
864 Если (ExpressionFresnel)
866   Объявляет — auto F0 = R(ExpressionFresnel);
868   Если (ExpressionDiffuseColor && ExpressionSpecularColor)
871     Записывает в BaseColor значение Add(ExpressionDiffuseColor, Mul(ExpressionSpecularColor, F0))
873   Иначе
876     Если (ExpressionDiffuseColor)
878       Записывает в BaseColor значение ExpressionDiffuseColor
881     Если (ExpressionSpecularColor)
883       Записывает в BaseColor значение ExpressionSpecularColor
886   Вызывает Connect(MaterialEditorOnly->Metallic, F0)
888   Объявляет — auto ScaleFresnelToAccountForUESpecularScaling = Mul(Fresnel(F0), 1 / 0.08f);
889   Записывает в Specular значение ExpressionSpecularColor ? Mul(ScaleFresnelToAccountForUESpecularScaling, ExpressionSpecularColor) : ScaleFresnelToAccountForUESpecularScaling
891 Иначе
893   Записывает в BaseColor значение ExpressionDiffuseColor
895   Если (ExpressionSpecularColor)
897     Записывает в Specular значение Mul(ExpressionSpecularColor, 1 / 0.08f)
901 Вызывает Connect(MaterialEditorOnly->Metallic, Constant(1.0f))
902 Вызывает Connect(MaterialEditorOnly->Roughness, Constant(RoughnessFitted))
904 Если (bHasBRDFColorsTexture || bHasBTFFlakes)
906   Объявляет — UMaterialExpressionPixelNormalWS* N = CreateMaterialExpression<UMaterialExpressionPixelNormalWS>();
907   Объявляет — UMaterialExpressionCameraVectorWS* V = CreateMaterialExpression<UMaterialExpressionCameraVectorWS>();
910   Объявляет — UMaterialExpressionVectorParameter* LightDirection = CreateMaterialExpression<UMaterialExpressionVectorParameter>();
911   Записывает в LightDirection->DefaultValue значение FLinearColor(0.f, 0.f, 1.f)
912   Записывает в LightDirection->ParameterName значение FName(TEXT("Dominant Light Direction"))
915   Объявляет — FMaterialExpressionWrapper L = LightDirection;
917   Если (!bNoRefraction)
922     Объявляет — float IOR = CC_IOR;
923     Объявляет — float eta = 1.0f / IOR;
925     Объявляет — auto I = Mul(-1.0f, LightDirection);
929     Объявляет — auto IoN = Dot(I, N);
929     Операция — ;
930     Объявляет — auto k = Sub(1.0f, Mul(eta * eta, Sub(1.0f, Mul(IoN, IoN))));
933     Записывает в L значение Mul(-1.0f, Add(Mul(eta, I), Mul(-1.f, Mul(N, Add(Mul(eta, IoN), Sqrt(k))))))
937   Объявляет — auto H = Normalize(Add(L, V));
939   Объявляет — auto NoH = Dot(N, H);
940   Объявляет — auto LoH = Dot(L, H);
943   Объявляет — auto ThetaF = Acos(Clamp(NoH, 0.f, 1.f));
944   Объявляет — auto ThetaI = Acos(Clamp(LoH, 0.f, 1.f));
947   Если (bHasBRDFColorsTexture)
949     Объявляет — auto UV = Append(Mul(ThetaF, 1.f / HALF_PI), Mul(ThetaI, 1.f / HALF_PI));
950     Записывает в BaseColor значение SampleBaseColorTexture(BRDFColorsTexture, UV, SpecularityFitted)
952   Иначе
954     Записывает в BaseColor значение Constant(SpecularityFitted)
957   Если (bHasBTFFlakes)
959     Объявляет — UMaterialExpressionTextureCoordinate* UV = CreateMaterialExpression<UMaterialExpressionTextureCoordinate>();
960     Записывает в UV->UTiling значение BTFFlakes.Tiling.X
961     Записывает в UV->VTiling значение BTFFlakes.Tiling.Y
964     Объявляет — int AngularSampling = FlakesNumThetaF;
965     Объявляет — auto ThetaFForLUT = Add(Mul(ThetaF, float(AngularSampling) / HALF_PI), 0.5f);
966     Объявляет — auto ThetaIForLUT = Add(Mul(ThetaI, float(AngularSampling) / HALF_PI), 0.5f);
969     Объявляет — auto ThetaFLow = Floor(ThetaFForLUT);
970     Объявляет — auto ThetaFHigh = Add(ThetaFLow, 1);
971     Объявляет — auto ThetaILow = Floor(ThetaIForLUT);
972     Объявляет — auto ThetaIHigh = Add(ThetaILow, 1);
974     Объявляет — auto ThetaFWeight = Sub(ThetaFForLUT, ThetaFLow);
975     Объявляет — auto ThetaIWeight = Sub(ThetaIForLUT, ThetaILow);
977     Объявляет — auto v2_offset_l = Constant(0, 0);
978     Объявляет — auto v2_offset_h = Constant(0, 0);
993     Объявляет — auto GetFlake = [this](FMaterialExpressionWrapper slice, FMaterialExpressionWrapper UV, FMaterialExpressionWrapper ThetaBase) { return If(slice, SampleFlakesSliceLUT(Add(ThetaBase, 1.f)), SampleFlake(UV, slice), Constant(0.f, 0.f, 0.f)); };
998     Объявляет — auto LUTLow = SampleFlakesSliceLUT(ThetaILow);
999     Объявляет — auto LUTHi = SampleFlakesSliceLUT(ThetaIHigh);
1001     Объявляет — auto ll = GetFlake(Add(LUTLow, ThetaFLow), Add(UV, v2_offset_l), ThetaILow);
1002     Объявляет — auto hl = GetFlake(Add(LUTLow, ThetaFHigh), Add(UV, v2_offset_l), ThetaILow);
1003     Объявляет — auto lh = GetFlake(Add(LUTHi, ThetaFLow), Add(UV, v2_offset_h), ThetaIHigh);
1004     Объявляет — auto hh = GetFlake(Add(LUTHi, ThetaFHigh), Add(UV, v2_offset_h), ThetaIHigh);
1006     Объявляет — auto FlakeResult = Lerp( Lerp(ll, hl, ThetaFWeight), Lerp(lh, hh, ThetaFWeight), ThetaIWeight);
1011     Вызывает Connect(MaterialEditorOnly->EmissiveColor, FlakeResult)
1015 Если (BaseColor)
1017   Вызывает Connect(MaterialEditorOnly->BaseColor, BaseColor)
1020 Если (Specular)
1022   Вызывает Connect(MaterialEditorOnly->Specular, Specular)
1025 Объявляет — bool bHasClearcoat = ExpressionClearcoatIOR || ExpressionClearcoatNormal || ExpressionClearcoatColor || (CC_IOR != 1.0f);
1027 Если (bHasClearcoat)
1029   Вызывает Material->SetShadingModel(MSM_ClearCoat)
1032 Если (bHasClearcoat)
1035   Если (ExpressionClearcoatNormal)
1037     Вызывает Connect(MaterialEditorOnly->Normal, ExpressionClearcoatNormal)
1040   Если (ExpressionNormal)
1042     Объявляет — UMaterialExpressionClearCoatNormalCustomOutput* BottomNormal = CreateMaterialExpression< UMaterialExpressionClearCoatNormalCustomOutput>();
1043     Вызывает Connect(BottomNormal->Input, ExpressionNormal)
1046   Вызывает Connect(MaterialEditorOnly->ClearCoatRoughness, Constant(0.0f))
1048 Иначе
1050   Если (ExpressionNormal)
1052     Вызывает Connect(MaterialEditorOnly->Normal, ExpressionNormal)
```

<a id="sym-187286"></a>

## FAxFFileImporter::FCreatedCarpaint2Material::Build::__anon7f967e320102

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 993 · function

```
FAxFFileImporter::FCreatedCarpaint2Material::Build::__anon7f967e320102(FMaterialExpressionWrapper slice, FMaterialExpressionWrapper UV, FMaterialExpressionWrapper ThetaBase)
```

Лямбда AST · строки 993–996

```
993 Захват лямбды — [this]
994 Возвращает If(slice, SampleFlakesSliceLUT(Add(ThetaBase, 1.f)), SampleFlake(UV, slice), Constant(0.f, 0.f, 0.f))
```

<a id="sym-187287"></a>

## FAxFFileImporter::FCreatedCarpaint2Material::FitBRDF

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1062 · function

```
void FAxFFileImporter::FCreatedCarpaint2Material::FitBRDF()
```

AST · строки 1062–1194

```
1065 Объявляет — const int32 LVGridSize = 100;
1066 Объявляет — const int32 RougnessSpecularitySearchAreaSize = 30;
1067 Объявляет — const float IterationRangeReduction = 0.2f;
1068 Объявляет — const int32 IterationCount = 5;
1069 Объявляет — const float RayAngleExtent = HALF_PI * 0.8f;
1070 Объявляет — const bool bUseL2Distance = true;
1072 Объявляет — static float VisibleDirections[LVGridSize];
1075 Цикл — for (int I = 0; I < LVGridSize; ++I)
1077   Объявляет — float Alpha = float(I) / (LVGridSize - 1);
1078   Записывает в VisibleDirections[I] значение -RayAngleExtent * (1.0f - Alpha) + RayAngleExtent * Alpha
1081 Объявляет — static float ThetaL[LVGridSize][LVGridSize];
1082 Объявляет — static float ThetaV[LVGridSize][LVGridSize];
1083 Объявляет — static float ThetaH[LVGridSize][LVGridSize];
1085 Объявляет — static float N_V[LVGridSize][LVGridSize];
1086 Объявляет — static float N_H[LVGridSize][LVGridSize];
1087 Объявляет — static float N_L[LVGridSize][LVGridSize];
1088 Объявляет — static float H_V[LVGridSize][LVGridSize];
1090 Цикл — for (int U = 0; U < LVGridSize; ++U)
1092   Цикл — for (int V = 0; V < LVGridSize; ++V)
1094     Записывает в ThetaL[U][V] значение VisibleDirections[U]
1095     Записывает в ThetaV[U][V] значение VisibleDirections[V]
1096     Записывает в ThetaH[U][V] значение (ThetaL[U][V] + ThetaV[U][V]) * 0.5f
1098     Записывает в N_L[U][V] значение FMath::Cos(ThetaL[U][V])
1099     Записывает в N_V[U][V] значение FMath::Cos(ThetaV[U][V])
1100     Записывает в N_H[U][V] значение FMath::Cos(ThetaH[U][V])
1101     Записывает в H_V[U][V] значение FMath::Cos(ThetaH[U][V] - ThetaV[U][V])
1105 Объявляет — FCarPaint2BRDF CarPaint2BRDF;
1106 Объявляет — FUeGgxBRDF UeGgxBRDF;
1108 Объявляет — FCarPaint2BRDF::FParams Params;
1109 Записывает в Params.Diffuse значение CT_Diffuse
1110 Цикл — for (int32 Lobe = 0; Lobe < 3; ++Lobe)
1112   Записывает в Params.Coeffs[Lobe] значение Lobe < CT_Coeffs.Num() ? CT_Coeffs[Lobe] : 0.0f
1113   Записывает в Params.Spreads[Lobe] значение Lobe < CT_Spreads.Num() ? CT_Spreads[Lobe] : 1.0f
1114   Записывает в Params.F0s[Lobe] значение Lobe < CT_F0s.Num() ? CT_F0s[Lobe] : 1.0f
1117 Объявляет — float RoughnessRange[2] = { 0.01f, 1.0f };
1118 Объявляет — float SpecularityRange[2] = { 0.0f, 1.0f };
1120 Объявляет — float ClosestDistance = BIG_NUMBER;
1121 Объявляет — float ClosestRoughness = 1.0f;
1122 Объявляет — float ClosestSpecularity = 1.0f;
1123 Цикл — for (int Iteration = 0; Iteration < IterationCount; ++Iteration)
1126   Цикл — for (int32 RoughnessIndex = 0; RoughnessIndex < RougnessSpecularitySearchAreaSize; ++RoughnessIndex)
1128     Объявляет — float Specularities[RougnessSpecularitySearchAreaSize];
1129     Объявляет — float DistanceForSpecularity[RougnessSpecularitySearchAreaSize];
1131     Объявляет — float Roughness = FMath::Lerp(RoughnessRange[0], RoughnessRange[1], float(RoughnessIndex) / (RougnessSpecularitySearchAreaSize-1));
1133     Вызывает ParallelFor(RougnessSpecularitySearchAreaSize, [&](int32 SpecularityIndex) { float Specularity = FMath::Lerp(SpecularityRange[0], SpecularityRange[1], float(SpecularityIndex) / (RougnessSpecularitySearchAreaSize-1)); float SumOfSquaredDiff = 0.0f; float SumOfAbsDiff = 0.0f; float SumOfSqrtDiff = 0.0f; for (int U = 0; U < LVGridSize; ++U) { for (int V = 0; V < LVGridSize; ++V) { float NoL = N_L[U][V]; float NoV = N_V[U][V]; float NoH = N_H[U][V]; float HoV = H_V[U][V]; float xrite = NoL*CarPaint2BRDF.CT(Params, 3, NoV, NoL, NoH, HoV); FVector3f ue = FVector3f(NoL*UeGgxBRDF.SpecularGGX(Roughness, FVector(Specularity), NoV, NoL, NoH, HoV)); SumOfSquaredDiff += FMath::Square(FMath::Max(xrite, 0.0f) - FMath::Max(ue.X, 0.0f)); SumOfAbsDiff += FMath::Abs(FMath::Max(xrite, 0.0f) - FMath::Max(ue.X, 0.0f)); SumOfSqrtDiff += FMath::Sqrt(FMath::Abs(FMath::Max(xrite, 0.0f) - FMath::Max(ue.X, 0.0f))); } } //float Distance = SumOfSquaredDiff; //float Distance = SumOfAbsDiff; float Distance = SumOfAbsDiff; Specularities[SpecularityIndex] = Specularity; DistanceForSpecularity[SpecularityIndex] = Distance; } )
1169     Цикл — for (int32 SpecularityIndex = 0; SpecularityIndex < RougnessSpecularitySearchAreaSize; ++SpecularityIndex)
1171       Объявляет — float Specularity = Specularities[SpecularityIndex];
1172       Объявляет — float Distance = DistanceForSpecularity[SpecularityIndex];
1173       Если (Distance < ClosestDistance)
1175         Записывает в ClosestDistance значение Distance
1176         Записывает в ClosestRoughness значение Roughness
1177         Записывает в ClosestSpecularity значение Specularity
1183   Объявляет — float RoughnessSpread = (RoughnessRange[1] - RoughnessRange[0]) * IterationRangeReduction;
1184   Записывает в RoughnessRange[0] значение FMath::Max(0.0f, ClosestRoughness - RoughnessSpread)
1185   Записывает в RoughnessRange[1] значение FMath::Min(1.0f, ClosestRoughness + RoughnessSpread)
1187   Объявляет — float SpecularitySpread = (SpecularityRange[1] - SpecularityRange[0]) * IterationRangeReduction;
1188   Записывает в SpecularityRange[0] значение FMath::Max(0.0f, ClosestSpecularity - SpecularitySpread)
1189   Записывает в SpecularityRange[1] значение FMath::Min(1.0f, ClosestSpecularity + SpecularitySpread)
1192 Записывает в RoughnessFitted значение ClosestRoughness
1193 Записывает в SpecularityFitted значение ClosestSpecularity
```

<a id="sym-187288"></a>

## FAxFFileImporter::FCreatedCarpaint2Material::FitBRDF::__anon7f967e320202

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1135 · function

```
FAxFFileImporter::FCreatedCarpaint2Material::FitBRDF::__anon7f967e320202(int32 SpecularityIndex)
```

Лямбда AST · строки 1135–1166

```
1134 Захват лямбды — [&]
1136 Объявляет — float Specularity = FMath::Lerp(SpecularityRange[0], SpecularityRange[1], float(SpecularityIndex) / (RougnessSpecularitySearchAreaSize-1));
1138 Объявляет — float SumOfSquaredDiff = 0.0f;
1139 Объявляет — float SumOfAbsDiff = 0.0f;
1140 Объявляет — float SumOfSqrtDiff = 0.0f;
1142 Цикл — for (int U = 0; U < LVGridSize; ++U)
1144   Цикл — for (int V = 0; V < LVGridSize; ++V)
1146     Объявляет — float NoL = N_L[U][V];
1147     Объявляет — float NoV = N_V[U][V];
1148     Объявляет — float NoH = N_H[U][V];
1149     Объявляет — float HoV = H_V[U][V];
1151     Объявляет — float xrite = NoL*CarPaint2BRDF.CT(Params, 3, NoV, NoL, NoH, HoV);
1152     Объявляет — FVector3f ue = FVector3f(NoL*UeGgxBRDF.SpecularGGX(Roughness, FVector(Specularity), NoV, NoL, NoH, HoV));
1154     Обновляет SumOfSquaredDiff операцией += с FMath::Square(FMath::Max(xrite, 0.0f) - FMath::Max(ue.X, 0.0f))
1155     Обновляет SumOfAbsDiff операцией += с FMath::Abs(FMath::Max(xrite, 0.0f) - FMath::Max(ue.X, 0.0f))
1156     Обновляет SumOfSqrtDiff операцией += с FMath::Sqrt(FMath::Abs(FMath::Max(xrite, 0.0f) - FMath::Max(ue.X, 0.0f)))
1162 Объявляет — float Distance = SumOfAbsDiff;
1164 Записывает в Specularities[SpecularityIndex] значение Specularity
1165 Записывает в DistanceForSpecularity[SpecularityIndex] значение Distance
```

<a id="sym-187289"></a>

## FAxFFileImporter::FCreatedCarpaint2Material::SampleFlake

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1196 · function

```
FMaterialExpressionWrapper FAxFFileImporter::FCreatedCarpaint2Material::SampleFlake(FMaterialExpressionWrapper ll_uv,FMaterialExpressionWrapper ll_slice)
```

AST · строки 1196–1220

```
1204 Объявляет — float FlakesTextureSlicesPerRow = FlakesTextureAtlas.FlakesTextureSlicesPerRow;
1205 Объявляет — float TargetWidth = FlakesTextureAtlas.TextureWidth;
1206 Объявляет — float TargetHeight = FlakesTextureAtlas.TextureHeight;
1207 Объявляет — float TargetSliceWidth = FlakesTextureAtlas.SliceWidth;
1208 Объявляет — float TargetSliceHeight = FlakesTextureAtlas.SliceHeight;
1211 Объявляет — auto SliceV = Floor(Mul(ll_slice, 1.f / FlakesTextureSlicesPerRow));
1212 Объявляет — auto SliceU = Sub(ll_slice, Mul(SliceV, FlakesTextureSlicesPerRow));
1214 Объявляет — auto FlakesUV = Mul( Add(Append(SliceU, SliceV), Frac(ll_uv)), Constant(TargetSliceWidth / TargetWidth, TargetSliceHeight / TargetHeight));
1218 Объявляет — auto FlakeSampled = SampleTexture(BTFFlakes, FlakesUV);
1219 Возвращает (BTFFlakes.Scale != FVector::OneVector) ? Mul(FlakeSampled, Constant(BTFFlakes.Scale)) : FlakeSampled
```

<a id="sym-187290"></a>

## FAxFFileImporter::FCreatedCarpaint2Material::SampleFlakesSliceLUT

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1222 · function

```
FMaterialExpressionWrapper FAxFFileImporter::FCreatedCarpaint2Material::SampleFlakesSliceLUT(FMaterialExpressionWrapper ThetaI_low)
```

AST · строки 1222–1228

```
1226 Объявляет — auto UV = Add(Div(ThetaI_low, Constant((float)FlakesThetaFISliceLUT->GetSizeX())), Constant(0.5/ FlakesThetaFISliceLUT->GetSizeX()));
1227 Возвращает Mul(Box(SampleTexture(SAMPLERTYPE_Alpha, FlakesThetaFISliceLUT, UV), 1), 255.f)
```

<a id="sym-187291"></a>

## FAxFFileImporter::FCreatedCarpaint2Material::SetTextureDiffuseColor

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1230 · function

```
void FAxFFileImporter::FCreatedCarpaint2Material::SetTextureDiffuseColor(FProcessedTextureSource Source)
```

AST · строки 1230–1233

```
1232 Записывает в ExpressionDiffuseColor значение SimpleTextureExpression(Source)
```

<a id="sym-187292"></a>

## FAxFFileImporter::FCreatedCarpaint2Material::SetTextureAlpha

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1235 · function

```
void FAxFFileImporter::FCreatedCarpaint2Material::SetTextureAlpha(FProcessedTextureSource Source)
```

AST · строки 1235–1237

```
1236 Пустое тело функции.
```

<a id="sym-187293"></a>

## FAxFFileImporter::FCreatedCarpaint2Material::SetTextureHeight

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1239 · function

```
void FAxFFileImporter::FCreatedCarpaint2Material::SetTextureHeight(FProcessedTextureSource Source)
```

AST · строки 1239–1241

```
1240 Пустое тело функции.
```

<a id="sym-187294"></a>

## FAxFFileImporter::FCreatedCarpaint2Material::SetTextureNormal

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1243 · function

```
void FAxFFileImporter::FCreatedCarpaint2Material::SetTextureNormal(FProcessedTextureSource Source)
```

AST · строки 1243–1246

```
1245 Записывает в ExpressionNormal значение SimpleTextureExpression(Source)
```

<a id="sym-187295"></a>

## FAxFFileImporter::FCreatedCarpaint2Material::SetTextureSpecularColor

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1248 · function

```
void FAxFFileImporter::FCreatedCarpaint2Material::SetTextureSpecularColor(FProcessedTextureSource Source)
```

AST · строки 1248–1251

```
1250 Записывает в ExpressionSpecularColor значение SimpleTextureExpression(Source)
```

<a id="sym-187296"></a>

## FAxFFileImporter::FCreatedCarpaint2Material::SetTextureFresnel

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1253 · function

```
void FAxFFileImporter::FCreatedCarpaint2Material::SetTextureFresnel(FProcessedTextureSource Source)
```

AST · строки 1253–1256

```
1255 Записывает в ExpressionFresnel значение SimpleTextureExpression(Source)
```

<a id="sym-187297"></a>

## FAxFFileImporter::FCreatedCarpaint2Material::SetTextureSpecularLobe

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1258 · function

```
void FAxFFileImporter::FCreatedCarpaint2Material::SetTextureSpecularLobe(FProcessedTextureSource Source)
```

AST · строки 1258–1278

```
1261 Объявляет — FMaterialExpressionWrapper SpecularLobes = SimpleTextureExpression(Source);
1263 Объявляет — auto SpecularRoughness = Box(nullptr);
1265 Если (bIsAnisotropic)
1267   Объявляет — auto LobeU = R(SpecularLobes);
1268   Объявляет — auto LobeV = G(SpecularLobes);
1269   Записывает в SpecularRoughness значение Mul(Add(LobeU, LobeV), 0.5f)
1271 Иначе
1273   Записывает в SpecularRoughness значение R(SpecularLobes)
1277 Вызывает Connect(Material->GetEditorOnlyData()->Roughness, Sqrt(SpecularRoughness))
```

<a id="sym-187298"></a>

## FAxFFileImporter::FCreatedCarpaint2Material::SetIsAnisotropic

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1280 · function

```
void FAxFFileImporter::FCreatedCarpaint2Material::SetIsAnisotropic(bool InIsAnisotropic)
```

Выполняет присваивание bIsAnisotropic из InIsAnisotropic. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1280–1283

```
1282 Записывает в bIsAnisotropic значение InIsAnisotropic
```

<a id="sym-187299"></a>

## FAxFFileImporter::FCreatedCarpaint2Material::SetHasFresnel

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1285 · function

```
void FAxFFileImporter::FCreatedCarpaint2Material::SetHasFresnel(bool InHasFresnel)
```

Выполняет присваивание bHasFresnel из InHasFresnel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1285–1288

```
1287 Записывает в bHasFresnel значение InHasFresnel
```

<a id="sym-187300"></a>

## FAxFFileImporter::FCreatedCarpaint2Material::SetTextureClearcoatColor

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1290 · function

```
void FAxFFileImporter::FCreatedCarpaint2Material::SetTextureClearcoatColor(FProcessedTextureSource Source)
```

AST · строки 1290–1297

```
1292 Если (!bEnableClearcoat)
1294   Завершает вызов без значения
1296 Записывает в ExpressionClearcoatColor значение SimpleTextureExpression(Source)
```

<a id="sym-187301"></a>

## FAxFFileImporter::FCreatedCarpaint2Material::SetTextureClearcoatIOR

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1299 · function

```
void FAxFFileImporter::FCreatedCarpaint2Material::SetTextureClearcoatIOR(FProcessedTextureSource Source)
```

AST · строки 1299–1306

```
1301 Если (!bEnableClearcoat)
1303   Завершает вызов без значения
1305 Записывает в ExpressionClearcoatIOR значение SimpleTextureExpression(Source)
```

<a id="sym-187302"></a>

## FAxFFileImporter::FCreatedCarpaint2Material::SetTextureClearcoatNormal

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1308 · function

```
void FAxFFileImporter::FCreatedCarpaint2Material::SetTextureClearcoatNormal(FProcessedTextureSource Source)
```

AST · строки 1308–1315

```
1310 Если (!bEnableClearcoat)
1312   Завершает вызов без значения
1314 Записывает в ExpressionClearcoatNormal значение SimpleTextureExpression(Source)
```

<a id="sym-187303"></a>

## FAxFFileImporter::FCreatedCarpaint2Material::SetTextureCarpaint2BRDFColors

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1317 · function

```
void FAxFFileImporter::FCreatedCarpaint2Material::SetTextureCarpaint2BRDFColors(FProcessedTextureSource Source)
```

AST · строки 1317–1321

```
1319 Записывает в BRDFColorsTexture значение Source
1320 Записывает в bHasBRDFColorsTexture значение true
```

<a id="sym-187304"></a>

## FAxFFileImporter::FCreatedCarpaint2Material::SetTextureCarpaint2BTFFlakes

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1323 · function

```
void FAxFFileImporter::FCreatedCarpaint2Material::SetTextureCarpaint2BTFFlakes(FProcessedTextureSource Source,FFlakesTextureAtlas Atlas)
```

AST · строки 1323–1328

```
1325 Записывает в bHasBTFFlakes значение true
1326 Записывает в BTFFlakes значение Source
1327 Записывает в FlakesTextureAtlas значение Atlas
```

<a id="sym-187305"></a>

## FAxFFileImporter::FCreatedCarpaint2Material::SetTextureCarpaintClearcoatNormal

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1330 · function

```
void FAxFFileImporter::FCreatedCarpaint2Material::SetTextureCarpaintClearcoatNormal(FProcessedTextureSource Source)
```

AST · строки 1330–1333

```
1332 Записывает в ExpressionClearcoatNormal значение SimpleTextureExpression(Source)
```

<a id="sym-187306"></a>

## FAxFFileImporter::FCreatedMaterial::Build

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1361 · function

```
void FAxFFileImporter::FCreatedMaterial::Build()
```

AST · строки 1361–1461

```
1363 Объявляет — auto BaseColor = Box(nullptr);
1364 Объявляет — auto Specular = Box(nullptr);
1366 Объявляет — UMaterialEditorOnlyData* MaterialEditorOnly = Material->GetEditorOnlyData();
1368 Если (ExpressionFresnel)
1370   Объявляет — auto F0 = R(ExpressionFresnel);
1373   Если (ExpressionDiffuseColor && ExpressionSpecularColor)
1375     Записывает в BaseColor значение Add(ExpressionDiffuseColor, Mul(ExpressionSpecularColor, F0))
1377   Иначе
1380     Если (ExpressionDiffuseColor)
1382       Записывает в BaseColor значение ExpressionDiffuseColor
1385     Если (ExpressionSpecularColor)
1387       Записывает в BaseColor значение ExpressionSpecularColor
1390   Вызывает Connect(MaterialEditorOnly->Metallic, F0)
1392   Объявляет — auto ScaleFresnelToAccountForUESpecularScaling = Mul(Fresnel(F0), 1 / 0.08f);
1393   Записывает в Specular значение ExpressionSpecularColor ? Mul(ScaleFresnelToAccountForUESpecularScaling, ExpressionSpecularColor) : ScaleFresnelToAccountForUESpecularScaling
1395 Иначе
1397   Записывает в BaseColor значение ExpressionDiffuseColor
1399   Если (ExpressionSpecularColor)
1401     Записывает в Specular значение Mul(ExpressionSpecularColor, 1 / 0.08f)
1405 Если (BaseColor)
1407   Вызывает Connect(MaterialEditorOnly->BaseColor, BaseColor)
1410 Если (Specular)
1412   Вызывает Connect(MaterialEditorOnly->Specular, Specular)
1415 Объявляет — bool bHasClearcoat = ExpressionClearcoatIOR || ExpressionClearcoatNormal || ExpressionClearcoatColor;
1417 Если (bHasClearcoat)
1419   Вызывает Material->SetShadingModel(MSM_ClearCoat)
1422   Если (ExpressionClearcoatNormal)
1424     Вызывает Connect(MaterialEditorOnly->Normal, ExpressionClearcoatNormal)
1427   Если (ExpressionNormal)
1429     Объявляет — UMaterialExpressionClearCoatNormalCustomOutput* BottomNormal = CreateMaterialExpression< UMaterialExpressionClearCoatNormalCustomOutput>();
1430     Вызывает Connect(BottomNormal->Input, ExpressionNormal)
1433 Иначе
1435   Если (ExpressionNormal)
1437     Вызывает Connect(MaterialEditorOnly->Normal, ExpressionNormal)
1441 Если (ExpressionAlpha)
1443   Записывает в Material->BlendMode значение EBlendMode::BLEND_Masked
1444   Записывает в Material->TwoSided значение true
1447   Объявляет — FString UtilityPath = TEXT("/Engine/Functions/Engine_MaterialFunctions02/Utility");
1448   Объявляет — FString FunctionName = TEXT("DitherTemporalAA.DitherTemporalAA");
1449   Объявляет — UMaterialFunction* DitherTemporalAAFunction = LoadObject<UMaterialFunction>(nullptr, *(UtilityPath / FunctionName), nullptr, LOAD_EditorOnly | LOAD_NoWarn | LOAD_Quiet, nullptr);
1451   Если (DitherTemporalAAFunction)
1453     Объявляет — UMaterialExpressionMaterialFunctionCall* DitherTemporalAA = CreateMaterialExpression<UMaterialExpressionMaterialFunctionCall>();
1454     Вызывает DitherTemporalAA->SetMaterialFunction(DitherTemporalAAFunction)
1456     Вызывает Connect(DitherTemporalAA->FunctionInputs[0].Input, ExpressionAlpha)
1458     Вызывает Connect(MaterialEditorOnly->OpacityMask, DitherTemporalAA)
```

<a id="sym-187307"></a>

## FAxFFileImporter::FCreatedMaterial::SetTextureDiffuseColor

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1463 · function

```
void FAxFFileImporter::FCreatedMaterial::SetTextureDiffuseColor(FProcessedTextureSource Source)
```

AST · строки 1463–1466

```
1465 Записывает в ExpressionDiffuseColor значение SimpleTextureExpression(Source)
```

<a id="sym-187308"></a>

## FAxFFileImporter::FCreatedMaterial::SetTextureAlpha

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1468 · function

```
void FAxFFileImporter::FCreatedMaterial::SetTextureAlpha(FProcessedTextureSource Source)
```

AST · строки 1468–1471

```
1470 Записывает в ExpressionAlpha значение SimpleTextureExpression(Source)
```

<a id="sym-187309"></a>

## FAxFFileImporter::FCreatedMaterial::SetTextureHeight

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1473 · function

```
void FAxFFileImporter::FCreatedMaterial::SetTextureHeight(FProcessedTextureSource Source)
```

AST · строки 1473–1476

```
1475 Записывает в ExpressionHeight значение Box(UnBox(SimpleTextureExpression(Source)), 1)
```

<a id="sym-187310"></a>

## FAxFFileImporter::FCreatedMaterial::SetTextureNormal

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1478 · function

```
void FAxFFileImporter::FCreatedMaterial::SetTextureNormal(FProcessedTextureSource Source)
```

AST · строки 1478–1481

```
1480 Записывает в ExpressionNormal значение SimpleTextureExpression(Source)
```

<a id="sym-187311"></a>

## FAxFFileImporter::FCreatedMaterial::SetTextureSpecularColor

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1483 · function

```
void FAxFFileImporter::FCreatedMaterial::SetTextureSpecularColor(FProcessedTextureSource Source)
```

AST · строки 1483–1486

```
1485 Записывает в ExpressionSpecularColor значение SimpleTextureExpression(Source)
```

<a id="sym-187312"></a>

## FAxFFileImporter::FCreatedMaterial::SetTextureFresnel

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1488 · function

```
void FAxFFileImporter::FCreatedMaterial::SetTextureFresnel(FProcessedTextureSource Source)
```

AST · строки 1488–1491

```
1490 Записывает в ExpressionFresnel значение SimpleTextureExpression(Source)
```

<a id="sym-187313"></a>

## FAxFFileImporter::FCreatedMaterial::SetTextureSpecularLobe

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1493 · function

```
void FAxFFileImporter::FCreatedMaterial::SetTextureSpecularLobe(FProcessedTextureSource Source)
```

AST · строки 1493–1513

```
1496 Объявляет — FMaterialExpressionWrapper SpecularLobes = SimpleTextureExpression(Source);
1498 Объявляет — auto SpecularRoughness = Box(nullptr);
1500 Если (bIsAnisotropic)
1502   Объявляет — auto LobeU = R(SpecularLobes);
1503   Объявляет — auto LobeV = G(SpecularLobes);
1504   Записывает в SpecularRoughness значение Mul(Add(LobeU, LobeV), 0.5f)
1506 Иначе
1508   Записывает в SpecularRoughness значение R(SpecularLobes)
1512 Вызывает Connect(Material->GetEditorOnlyData()->Roughness, Sqrt(SpecularRoughness))
```

<a id="sym-187314"></a>

## FAxFFileImporter::FCreatedMaterial::SetIsAnisotropic

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1515 · function

```
void FAxFFileImporter::FCreatedMaterial::SetIsAnisotropic(bool InIsAnisotropic)
```

Выполняет присваивание bIsAnisotropic из InIsAnisotropic. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1515–1518

```
1517 Записывает в bIsAnisotropic значение InIsAnisotropic
```

<a id="sym-187315"></a>

## FAxFFileImporter::FCreatedMaterial::SetHasFresnel

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1520 · function

```
void FAxFFileImporter::FCreatedMaterial::SetHasFresnel(bool InHasFresnel)
```

Выполняет присваивание bHasFresnel из InHasFresnel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1520–1523

```
1522 Записывает в bHasFresnel значение InHasFresnel
```

<a id="sym-187316"></a>

## FAxFFileImporter::FCreatedMaterial::SetTextureClearcoatColor

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1525 · function

```
void FAxFFileImporter::FCreatedMaterial::SetTextureClearcoatColor(FProcessedTextureSource Source)
```

AST · строки 1525–1532

```
1527 Если (!bEnableClearcoat)
1529   Завершает вызов без значения
1531 Записывает в ExpressionClearcoatColor значение SimpleTextureExpression(Source)
```

<a id="sym-187317"></a>

## FAxFFileImporter::FCreatedMaterial::SetTextureClearcoatIOR

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1534 · function

```
void FAxFFileImporter::FCreatedMaterial::SetTextureClearcoatIOR(FProcessedTextureSource Source)
```

AST · строки 1534–1541

```
1536 Если (!bEnableClearcoat)
1538   Завершает вызов без значения
1540 Записывает в ExpressionClearcoatIOR значение SimpleTextureExpression(Source)
```

<a id="sym-187318"></a>

## FAxFFileImporter::FCreatedMaterial::SetTextureClearcoatNormal

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1543 · function

```
void FAxFFileImporter::FCreatedMaterial::SetTextureClearcoatNormal(FProcessedTextureSource Source)
```

AST · строки 1543–1550

```
1545 Если (!bEnableClearcoat)
1547   Завершает вызов без значения
1549 Записывает в ExpressionClearcoatNormal значение SimpleTextureExpression(Source)
```

<a id="sym-187319"></a>

## FAxFFileImporter::FCreatedMaterial::SetTextureCarpaint2BRDFColors

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1552 · function

```
void FAxFFileImporter::FCreatedMaterial::SetTextureCarpaint2BRDFColors(FProcessedTextureSource Texture)
```

AST · строки 1552–1555

```
1553 Пустое тело функции.
```

<a id="sym-187320"></a>

## FAxFFileImporter::FCreatedMaterial::SetTextureCarpaint2BTFFlakes

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1557 · function

```
void FAxFFileImporter::FCreatedMaterial::SetTextureCarpaint2BTFFlakes(FProcessedTextureSource,FFlakesTextureAtlas)
```

AST · строки 1557–1560

```
1558 Пустое тело функции.
```

<a id="sym-187321"></a>

## FAxFFileImporter::FCreatedMaterial::SetTextureCarpaintClearcoatNormal

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1562 · function

```
void FAxFFileImporter::FCreatedMaterial::SetTextureCarpaintClearcoatNormal(FProcessedTextureSource)
```

AST · строки 1562–1564

```
1563 Пустое тело функции.
```

<a id="sym-187322"></a>

## FAxFFileImporter::AddMaterial

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1567 · function

```
ICreatedMaterial & FAxFFileImporter::AddMaterial(FString MaterialName)
```

Границы Ctags · строки 1567–1572

```
1569 Объявляет — ICreatedMaterial& Material = *CreatedMaterials.Emplace_GetRef(new FCreatedMaterial).Get();
1570 Вызывает Material.SetName(MaterialName)
1571 Возвращает Material
```

<a id="sym-187323"></a>

## FAxFFileImporter::AddCarPaint2Material

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1574 · function

```
ICreatedMaterial & FAxFFileImporter::AddCarPaint2Material(FString MaterialName)
```

Границы Ctags · строки 1574–1579

```
1576 Объявляет — ICreatedMaterial& Material = *CreatedMaterials.Emplace_GetRef(new FCreatedCarpaint2Material).Get();
1577 Вызывает Material.SetName(MaterialName)
1578 Возвращает Material
```

<a id="sym-187324"></a>

## FAxFFileImporter::FAxFFileImporter

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1581 · function

```
FAxFFileImporter::FAxFFileImporter()
```

AST · строки 1581–1584

```
1581 Инициализирует — : FileHandle(nullptr)
1583 Пустое тело функции.
```

<a id="sym-187325"></a>

## FAxFFileImporter::~FAxFFileImporter

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1586 · function

```
FAxFFileImporter::~FAxFFileImporter()
```

AST · строки 1586–1592

```
1588 Если (FileHandle)
1590   Вызывает axf::decoding::axfCloseFile(&FileHandle)
```

<a id="sym-187326"></a>

## FAxFFileImporter::OpenFile

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1594 · function

```
bool FAxFFileImporter::OpenFile(const FString & InFileName,const UAxFImporterOptions & InImporterOptions)
```

AST · строки 1594–1706

```
1596 Записывает в Filename значение InFileName
1597 Вызывает Log.Messages.Empty()
1599 Ветка препроцессора — #ifdef _WIN32
1600   Записывает в FileHandle значение axf::decoding::axfOpenFileW(*Filename, true)
1601   Ветка препроцессора — #else
1602     Записывает в FileHandle значение axf::decoding::axfOpenFile(TCHAR_TO_ANSI(*Filename), true)
1604 Если (!FileHandle)
1606   Вызывает Log.Error(TEXT("Can't open file: ") + Filename)
1607   Возвращает false
1610 Записывает в MetersPerUVUnit значение InImporterOptions.MetersPerSceneUnit
1612 Записывает в MaterialCount значение axf::decoding::axfGetNumberOfMaterials(FileHandle)
1613 Цикл — for (int32 MaterialIndex = 0; MaterialIndex!=MaterialCount; ++MaterialIndex)
1615   Объявляет — axf::decoding::AXF_MATERIAL_HANDLE MaterialHandle = axf::decoding::axfGetMaterial(FileHandle, MaterialIndex);
1616   Если (!MaterialHandle)
1618     Вызывает Log.Error(TEXT("Can't retrieve AxF material with ID: ") + FString::FromInt(MaterialIndex))
1619     Переходит к следующей итерации — continue;
1622   Объявляет — FString MaterialName;
1623   Если (int NameBufferSize = axf::decoding::axfGetMaterialDisplayName(MaterialHandle, nullptr, 0))
1625     Объявляет — TArray<wchar_t> NameBuffer;
1626     Вызывает NameBuffer.SetNumUninitialized(NameBufferSize)
1627     Вызывает axf::decoding::axfGetMaterialDisplayName(MaterialHandle, NameBuffer.GetData(), NameBuffer.Num())
1628     Записывает в MaterialName значение WCHAR_TO_TCHAR(NameBuffer.GetData())
1631   Вызывает Log.Info(TEXT("Material name: ") + MaterialName)
1634   Объявляет — axf::decoding::AXF_REPRESENTATION_HANDLE RepresentationHandle = axf::decoding::axfGetBestSDKSupportedRepresentation(MaterialHandle);
1635   Если (!RepresentationHandle)
1637     Вызывает Log.Error(FString::Printf(TEXT("Can't retrieve preferred representation for material %d('%s')"), MaterialIndex, *MaterialName))
1638     Переходит к следующей итерации — continue;
1641   Объявляет — char RepresentationClassBuffer[axf::decoding::AXF_MAX_KEY_SIZE];
1642   Если (!axf::decoding::axfGetRepresentationClass(RepresentationHandle, RepresentationClassBuffer, axf::decoding::AXF_MAX_KEY_SIZE))
1644     Вызывает Log.Error(FString::Printf(TEXT("Can't retrieve preferred representation's class for material %d('%s')"), MaterialIndex, *MaterialName))
1645     Переходит к следующей итерации — continue;
1648   Объявляет — FString RepresentationClassName(ANSI_TO_TCHAR(RepresentationClassBuffer));
1649   Вызывает Log.Info(FString::Printf(TEXT("Preferred representation class '%s'"), *RepresentationClassName))
1651   Объявляет — ICreatedMaterial& Material = AddCreatedMaterial(RepresentationClassName, MaterialName);
1653   Вызывает Material.SetRepresentationHandle(RepresentationHandle)
1654   Вызывает Material.SetRepresentationClassName(RepresentationClassName)
1656   Объявляет — axf::decoding::AXF_REPRESENTATION_HANDLE DiffuseRepresentationHandle = axf::decoding::axfGetSvbrdfDiffuseModelRepresentation(RepresentationHandle);
1658   Если (DiffuseRepresentationHandle)
1660     Объявляет — char DiffuseTypeBuffer[axf::decoding::AXF_MAX_KEY_SIZE];
1661     Если (!axf::decoding::axfGetRepresentationTypeKey(DiffuseRepresentationHandle, DiffuseTypeBuffer, axf::decoding::AXF_MAX_KEY_SIZE))
1664     Объявляет — FString DiffuseTypeName(ANSI_TO_TCHAR(DiffuseTypeBuffer));
1665     Вызывает Log.Info(FString::Printf(TEXT("Diffuse representation of type '%s'"), *DiffuseTypeName))
1668   Объявляет — axf::decoding::AXF_REPRESENTATION_HANDLE SpecularRepresentationHandle = axf::decoding::axfGetSvbrdfSpecularModelRepresentation(RepresentationHandle);
1670   Если (SpecularRepresentationHandle)
1672     Объявляет — char SpecularTypeBuffer[axf::decoding::AXF_MAX_KEY_SIZE];
1673     Если (!axf::decoding::axfGetRepresentationTypeKey(SpecularRepresentationHandle, SpecularTypeBuffer, axf::decoding::AXF_MAX_KEY_SIZE))
1676     Объявляет — FString SpecularTypeName(ANSI_TO_TCHAR(SpecularTypeBuffer));
1678     Объявляет — char SpecularVariantBuffer[axf::decoding::AXF_MAX_KEY_SIZE];
1679     Объявляет — bool bIsAnisotropic = false;
1680     Объявляет — bool bHasFresnel = false;
1681     Если (!axf::decoding::axfGetSvbrdfSpecularModelVariant(SpecularRepresentationHandle, SpecularVariantBuffer, axf::decoding::AXF_MAX_KEY_SIZE, bIsAnisotropic, bHasFresnel))
1684     Вызывает Material.SetIsAnisotropic(bIsAnisotropic)
1685     Вызывает Material.SetHasFresnel(bHasFresnel)
1687     Объявляет — FString SpecularVariantName(ANSI_TO_TCHAR(SpecularVariantBuffer));
1689     Вызывает Log.Info(FString::Printf(TEXT("Specular representation of type '%s', variant '%s', %s, %s"), *SpecularTypeName, *SpecularVariantName, bIsAnisotropic ? TEXT("anisotropic") : TEXT("isotropic"), bHasFresnel ? TEXT("with fresnel") : TEXT("no fresnel")))
1692     Если (bHasFresnel)
1694       Объявляет — char SpecularFresnelVariantBuffer[axf::decoding::AXF_MAX_KEY_SIZE];
1695       Если (!axf::decoding::axfGetSvbrdfSpecularFresnelVariant(SpecularRepresentationHandle, SpecularFresnelVariantBuffer, axf::decoding::AXF_MAX_KEY_SIZE))
1698       Объявляет — FString SpecularFresnelVariantName(ANSI_TO_TCHAR(SpecularFresnelVariantBuffer));
1699       Вызывает Log.Info(FString::Printf(TEXT("    fresnel variant '%s'"), *SpecularFresnelVariantName))
1705 Возвращает true
```

<a id="sym-187327"></a>

## FAxFFileImporter::AddCreatedMaterial

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1708 · function

```
ICreatedMaterial & FAxFFileImporter::AddCreatedMaterial(FString RepresentationClassName,FString MaterialName)
```

Границы Ctags · строки 1708–1720

```
1710 Если (RepresentationClassName == AXF_REPRESENTATION_CLASS_SVBRDF)
1712   Возвращает AddMaterial(MaterialName)
1714 Иначе
1714   Если (RepresentationClassName == AXF_REPRESENTATION_CLASS_CARPAINT2)
1716     Возвращает AddCarPaint2Material(MaterialName)
1719 Возвращает AddMaterial(MaterialName)
```

<a id="sym-187328"></a>

## FAxFFileImporter::GetMaterialCountInFile

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1722 · function

```
int FAxFFileImporter::GetMaterialCountInFile()
```

AST · строки 1722–1725

```
1724 Возвращает MaterialCount
```

<a id="sym-187329"></a>

## FAxFFileImporter::ImportMaterials

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1727 · function

```
bool FAxFFileImporter::ImportMaterials(UObject * ParentPackage,EObjectFlags Flags,FProgressFunc ProgressFunc)
```

AST · строки 1727–1747

```
1729 Перебор — for (auto& MaterialPtr : CreatedMaterials)
1731   Объявляет — ICreatedMaterial& Material = *MaterialPtr.Get();
1733   Объявляет — FString MaterialName = ObjectTools::SanitizeObjectName(Material.Name);
1735   Вызывает Log.Info(TEXT("Importing material: ") + MaterialName)
1737   Объявляет — FString MaterialPackageName = UPackageTools::SanitizePackageName(*(ParentPackage->GetName() / MaterialName));
1738   Объявляет — UObject* MaterialPackage = CreatePackage(*MaterialPackageName);
1740   Объявляет — UMaterial* NewMaterial = NewObject<UMaterial>(MaterialPackage, UMaterial::StaticClass(), FName(*MaterialName), Flags);
1741   Вызывает check(NewMaterial != nullptr)
1743   Вызывает ImportMaterial(Material, NewMaterial, ParentPackage)
1744   Вызывает Log.Info(TEXT("Done importing material: ") + MaterialName)
1746 Возвращает true
```

<a id="sym-187330"></a>

## FAxFFileImporter::ImportMaterial

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 1749 · function

```
bool FAxFFileImporter::ImportMaterial(ICreatedMaterial & Material,UMaterial * NewMaterial,UObject * ParentPackage)
```

AST · строки 1749–2205

```
1752 Вызывает Material.SetMaterialIntefrace(NewMaterial)
1754 Объявляет — axf::decoding::TextureDecoder* TextureDecoder = axf::decoding::TextureDecoder::create(Material.GetRepresentationHandle(), AXF_COLORSPACE_LINEAR_SRGB_E, axf::decoding::ORIGIN_TOPLEFT);
1755 Если (TextureDecoder)
1757   Объявляет — int PropertyCount = TextureDecoder->getNumProperties();
1759   Цикл — for (int PropertyIndex = 0; PropertyIndex < PropertyCount; PropertyIndex++)
1761     Объявляет — char PropertyNameBuffer[axf::decoding::AXF_MAX_KEY_SIZE];
1762     Вызывает TextureDecoder->getPropertyName(PropertyIndex, PropertyNameBuffer, axf::decoding::AXF_MAX_KEY_SIZE)
1763     Объявляет — FString PropertyName(ANSI_TO_TCHAR(PropertyNameBuffer));
1766     Объявляет — int PropertyType = TextureDecoder->getPropertyType(PropertyIndex);
1767     Объявляет — int PropertySize = TextureDecoder->getPropertySize(PropertyIndex);
1769     Если (PropertyName == TEXT(AXF_CLEARCOAT_PROPERTY_NAME_NO_REFRACTION))
1771       Если ((PropertyType == axf::decoding::TYPE_INT) && (4 == PropertySize))
1773         Объявляет — int32 PropertyValue;
1774         Если (TextureDecoder->getProperty(PropertyIndex, &PropertyValue, PropertyType, PropertySize))
1776           Вызывает Material.SetNoRefraction((bool)PropertyValue)
1780     Иначе
1780       Если (PropertyName == TEXT(AXF_CARPAINT2_PROPERTY_BRDF_CT_F0S))
1782         Если (PropertyType == axf::decoding::TYPE_FLOAT_ARRAY)
1784           Объявляет — TArray<float> PropertyValue;
1785           Вызывает PropertyValue.SetNumUninitialized(PropertySize / sizeof(float))
1786           Если (TextureDecoder->getProperty(PropertyIndex, PropertyValue.GetData(), PropertyType, PropertySize))
1788             Вызывает Material.SetCT_F0s(PropertyValue)
1792       Иначе
1792         Если (PropertyName == TEXT(AXF_CARPAINT2_PROPERTY_BRDF_CT_COEFFS))
1794           Если (PropertyType == axf::decoding::TYPE_FLOAT_ARRAY)
1796             Объявляет — TArray<float> PropertyValue;
1797             Вызывает PropertyValue.SetNumUninitialized(PropertySize / sizeof(float))
1798             Если (TextureDecoder->getProperty(PropertyIndex, PropertyValue.GetData(), PropertyType, PropertySize))
1800               Вызывает Material.SetCT_Coeffs(PropertyValue)
1804         Иначе
1804           Если (PropertyName == TEXT(AXF_CARPAINT2_PROPERTY_BRDF_CT_SPREADS))
1806             Если (PropertyType == axf::decoding::TYPE_FLOAT_ARRAY)
1808               Объявляет — TArray<float> PropertyValue;
1809               Вызывает PropertyValue.SetNumUninitialized(PropertySize / sizeof(float))
1810               Если (TextureDecoder->getProperty(PropertyIndex, PropertyValue.GetData(), PropertyType, PropertySize))
1812                 Вызывает Material.SetCT_Spreads(PropertyValue)
1816           Иначе
1816             Если (PropertyName == TEXT(AXF_CARPAINT2_PROPERTY_BRDF_CT_DIFFUSE))
1818               Если ((PropertyType == axf::decoding::TYPE_FLOAT) && (sizeof(float) == PropertySize))
1820                 Объявляет — float PropertyValue;
1821                 Если (TextureDecoder->getProperty(PropertyIndex, &PropertyValue, PropertyType, PropertySize))
1823                   Вызывает Material.SetCT_Diffuse(PropertyValue)
1827             Иначе
1827               Если (PropertyName == TEXT(AXF_CARPAINT2_PROPERTY_CC_IOR))
1829                 Если ((PropertyType == axf::decoding::TYPE_FLOAT) && (sizeof(float) == PropertySize))
1831                   Объявляет — float PropertyValue;
1832                   Если (TextureDecoder->getProperty(PropertyIndex, &PropertyValue, PropertyType, PropertySize))
1834                     Вызывает Material.SetCC_IOR(PropertyValue)
1838               Иначе
1838                 Если (PropertyName == TEXT(AXF_CARPAINT2_PROPERTY_FLAKES_MAX_THETAI))
1840                   Если ((PropertyType == axf::decoding::TYPE_INT) && (4 == PropertySize))
1842                     Объявляет — int32 PropertyValue;
1843                     Если (TextureDecoder->getProperty(PropertyIndex, &PropertyValue, PropertyType, PropertySize))
1845                       Вызывает Material.SetFlakesMaxThetaI(PropertyValue)
1849                 Иначе
1849                   Если (PropertyName == TEXT(AXF_CARPAINT2_PROPERTY_FLAKES_NUM_THETAF))
1851                     Если ((PropertyType == axf::decoding::TYPE_INT) && (4 == PropertySize))
1853                       Объявляет — int32 PropertyValue;
1854                       Если (TextureDecoder->getProperty(PropertyIndex, &PropertyValue, PropertyType, PropertySize))
1856                         Вызывает Material.SetFlakesNumThetaF(PropertyValue)
1860                   Иначе
1860                     Если (PropertyName == TEXT(AXF_CARPAINT2_PROPERTY_FLAKES_NUM_THETAI))
1862                       Если ((PropertyType == axf::decoding::TYPE_INT) && (4 == PropertySize))
1864                         Объявляет — int32 PropertyValue;
1865                         Если (TextureDecoder->getProperty(PropertyIndex, &PropertyValue, PropertyType, PropertySize))
1867                           Вызывает Material.SetFlakesNumThetaI(PropertyValue)
1871                     Иначе
1871                       Если (PropertyName == TEXT(AXF_CARPAINT2_PROPERTY_FLAKES_THETAFI_SLICE_LUT))
1873                         Если (PropertyType == axf::decoding::TYPE_INT_ARRAY)
1875                           Объявляет — int32 Count = PropertySize / sizeof(int32);
1876                           Объявляет — TArray<int32> PropertyValue;
1877                           Вызывает PropertyValue.SetNumUninitialized(Count)
1878                           Если (TextureDecoder->getProperty(PropertyIndex, PropertyValue.GetData(), PropertyType, PropertySize))
1880                             Объявляет — FString TextureName = PropertyName;
1881                             Объявляет — FString TexturePackageName = UPackageTools::SanitizePackageName(*(ParentPackage->GetName() / TEXT("Textures") / TextureName));
1882                             Объявляет — UPackage* TexturePackage = CreatePackage(*TexturePackageName);
1885                             Объявляет — UTexture2D* Texture = TextureFactory->CreateTexture2D(TexturePackage, *TextureName, RF_Standalone | RF_Public);
1887                             Если (Texture)
1889                               Вызывает Texture->AssetImportData->Update(Filename)
1890                               Вызывает FAssetRegistryModule::AssetCreated(Texture)
1892                               Объявляет — TArray<uint8> Pixels;
1893                               Вызывает Pixels.SetNumUninitialized(Count)
1894                               Цикл — for (int PixelIndex = 0; PixelIndex < Count; PixelIndex++)
1896                                 Записывает в Pixels[PixelIndex] значение PropertyValue[PixelIndex]
1899                               Вызывает Texture->Source.Init( Count, 1, /*NumSlices=*/ 1, /*NumMips=*/ 1, TSF_G8, (const uint8*)Pixels.GetData() )
1908                               Записывает в Texture->MipGenSettings значение TMGS_NoMipmaps
1909                               Записывает в Texture->CompressionSettings значение TC_Alpha
1910                               Записывает в Texture->SRGB значение false
1911                               Записывает в Texture->Filter значение TF_Nearest
1913                               Вызывает Texture->UpdateResource()
1914                               Вызывает Texture->PostEditChange()
1915                               Вызывает Texture->MarkPackageDirty()
1917                               Вызывает Material.SetFlakesThetaFISliceLUT(Texture)
1924     Вызывает Log.Info(FString::Printf(TEXT("    property '%s' of type %d"), *PropertyName, PropertyType))
1927   Объявляет — int TextureCount = TextureDecoder->getNumTextures();
1928   Цикл — for (int TextureIndex = 0; TextureIndex < TextureCount; TextureIndex++)
1930     Объявляет — char NameBuffer[axf::decoding::AXF_MAX_KEY_SIZE];
1931     Вызывает TextureDecoder->getTextureName(TextureIndex, NameBuffer, axf::decoding::AXF_MAX_KEY_SIZE)
1932     Объявляет — FString TextureName(ANSI_TO_TCHAR(NameBuffer));
1934     Вызывает Log.Info(TEXT("Importing texture: ") + TextureName)
1936     Объявляет — int Width;
1937     Объявляет — int Height;
1938     Объявляет — int Depth;
1939     Объявляет — int ChannelCount;
1940     Объявляет — int StorageTextureType;
1941     Вызывает TextureDecoder->getTextureSize(TextureIndex, 0, Width, Height, Depth, ChannelCount, StorageTextureType)
1943     Вызывает Log.Info(FString::Printf(TEXT("    texture '%s', (%d, %d, %d, %d)"), *TextureName, Width, Height, Depth, ChannelCount))
1945     Объявляет — TArray<float> TextureData;
1946     Вызывает TextureData.SetNumUninitialized(Width * Height * Depth * ChannelCount)
1948     Вызывает TextureDecoder->getTextureData(TextureIndex, 0, axf::decoding::TEXTURE_TYPE_FLOAT, TextureData.GetData())
1950     Объявляет — bool bFiltered = true;
1952     Объявляет — bool bIsColor = false;
1953     Объявляет — bool bMipmaps = true;
1954     Объявляет — bool bIsNormal = false;
1955     Объявляет — bool bIsDisplacement = false;
1956     Объявляет — bool bAtlasFor2DArray = false;
1957     Объявляет — bool bFlipGreenChannel = false;
1959     Объявляет — bool bCompressToFixedPoint = false;
1960     Объявляет — bool bHDRCompress = true;
1962     Если (TextureName == AXF_SVBRDF_TEXTURE_NAME_DIFFUSE_COLOR || TextureName == AXF_SVBRDF_TEXTURE_NAME_SPECULAR_COLOR)
1965       Записывает в bCompressToFixedPoint значение true
1967     Иначе
1967       Если (TextureName == AXF_CARPAINT2_TEXTURE_NAME_BRDF_COLORS)
1969         Записывает в bCompressToFixedPoint значение true
1970         Вызывает FixDiagonalBRDFColors(Width, Height, Depth, ChannelCount, TextureData)
1973     Если (TextureName == AXF_SVBRDF_TEXTURE_NAME_NORMAL || TextureName == AXF_SVBRDF_TEXTURE_NAME_CLEARCOAT_NORMAL // Commented due to static analysis warning (AXF_SVBRDF_TEXTURE_NAME_CLEARCOAT_NORMAL is equal to AXF_CARPAINT2_TEXTURE_NAME_CLEARCOAT_NORMAL) // || TextureName == AXF_CARPAINT2_TEXTURE_NAME_CLEARCOAT_NORMAL )
1979       Записывает в bIsNormal значение bFlipGreenChannel = true
1980       Записывает в bIsColor значение false
1983     Если (TextureName == AXF_CARPAINT2_TEXTURE_NAME_BTF_FLAKES)
1985       Записывает в bHDRCompress значение true
1986       Записывает в bAtlasFor2DArray значение true
1987       Записывает в bFiltered значение false
1990     Если (TextureName == AXF_SVBRDF_TEXTURE_NAME_ALPHA)
1992       Записывает в bIsColor значение false
1995     Если (TextureName == AXF_SVBRDF_TEXTURE_NAME_HEIGHT)
1997       Записывает в bIsColor значение false
1998       Записывает в bIsDisplacement значение true
2001     Если (TextureName == AXF_SVBRDF_TEXTURE_NAME_SPECULAR_LOBE)
2005     Если (TextureName == AXF_SVBRDF_TEXTURE_NAME_ANISO_ROTATION)
2009     Если (TextureName == AXF_SVBRDF_TEXTURE_NAME_FRESNEL)
2014     Если (TextureName == AXF_SVBRDF_TEXTURE_NAME_CLEARCOAT_IOR)
2019     Объявляет — bool bReplaceTextureByConstant = (Width == 1) && (Height == 1);
2034     Объявляет — FProcessedTextureSource ProcessedTextureSource;
2035     Объявляет — FFlakesTextureAtlas TextureAtlas;
2036     Если (!bReplaceTextureByConstant)
2038       Объявляет — FString TexturePackageName = UPackageTools::SanitizePackageName(*(ParentPackage->GetName() / TEXT("Textures") / TextureName));
2039       Объявляет — UPackage* TexturePackage = CreatePackage(*TexturePackageName);
2040       Объявляет — UTexture2D* Texture = nullptr;
2042       Записывает в Texture значение TextureFactory->CreateTexture2D(TexturePackage, *TextureName, RF_Standalone | RF_Public)
2044       Если (Texture)
2046         Вызывает Texture->AssetImportData->Update(Filename)
2047         Вызывает FAssetRegistryModule::AssetCreated(Texture)
2049         Объявляет — FAxFTextureSource TextureSource;
2050         Если (bAtlasFor2DArray)
2052           Вызывает CreateAtlas(Width, Height, Depth, ChannelCount, TextureData, TextureSource, TextureAtlas)
2054         Иначе
2056           Вызывает CreateTextureSource(TextureSource, Width, Height, ChannelCount, TextureData, bFlipGreenChannel)
2059           Если (bMipmaps && !(FMath::IsPowerOfTwo(Width) && FMath::IsPowerOfTwo(Height)))
2061             Объявляет — FAxFTextureSource TextureSourcePow2;
2062             Вызывает GetTextureSourceScaledtoPow2(Texture, TextureSource, TextureSourcePow2, false)
2063             Записывает в TextureSource значение TextureSourcePow2
2067         Если (bIsNormal)
2070           Объявляет — int32 PixelCount = TextureSource.GetPixelCount();
2071           Цикл — for (int PixelIndex = 0; PixelIndex < PixelCount; PixelIndex++)
2073             Объявляет — FVector N = TextureSource.GetRGB(PixelIndex);
2074             Вызывает N.Normalize()
2075             Вызывает TextureSource.SetRGB(PixelIndex, N * 0.5f + 0.5f)
2079         Если (bCompressToFixedPoint)
2081           Вызывает SetTextureSourceCompressedToFixedPoint(TextureSource, ProcessedTextureSource, Texture)
2082           Записывает в Texture->CompressionSettings значение bIsNormal ? TC_Normalmap : TC_Default
2084         Иначе
2086           Вызывает SetTextureSource(Texture, TextureSource)
2088           Записывает в Texture->CompressionSettings значение bIsNormal ? TC_Normalmap : (bHDRCompress ? TC_HDR_Compressed : TC_HDR)
2091         Записывает в Texture->MipGenSettings значение bMipmaps ? TMGS_FromTextureGroup : TMGS_NoMipmaps
2092         Записывает в Texture->SRGB значение false
2093         Записывает в Texture->Filter значение bFiltered ? TF_Default : TF_Nearest
2095         Вызывает Texture->UpdateResource()
2096         Вызывает Texture->MarkPackageDirty()
2098         Записывает в ProcessedTextureSource.SamplerType значение bIsNormal ? SAMPLERTYPE_Normal : SAMPLERTYPE_LinearColor
2099         Записывает в ProcessedTextureSource.Texture значение Texture
2101       Иначе
2103         Записывает в bReplaceTextureByConstant значение true
2107     Если (bReplaceTextureByConstant)
2109       Записывает в ProcessedTextureSource.Texture значение nullptr
2111       Цикл — for (int ChannelIndex = 0; ChannelIndex < ChannelCount ; ChannelIndex++)
2113         Записывает в ProcessedTextureSource.Constant[ChannelIndex] значение TextureData[ChannelIndex]
2117     Вызывает Log.Info(TEXT("Done importing texture: ") + TextureName)
2119     Объявляет — float TexturePhysicalWidth, TexturePhysicalHeight;
2121     Объявляет — bool bIsTextureParametrized = TextureDecoder->getTextureSizeMM(TextureIndex, TexturePhysicalWidth, TexturePhysicalHeight);
2123     Объявляет — FVector2D TextureTiling(1.f, 1.f);
2124     Если (bIsTextureParametrized)
2126       Объявляет — FVector2D TextureSizeMeters = FVector2D(TexturePhysicalWidth, TexturePhysicalHeight) * 0.001f;
2127       Записывает в TextureTiling значение FVector2D(1.f, 1.f) / TextureSizeMeters * MetersPerUVUnit
2129     Записывает в ProcessedTextureSource.Tiling значение TextureTiling
2131     Если (TextureName == AXF_SVBRDF_TEXTURE_NAME_DIFFUSE_COLOR)
2133       Вызывает Material.SetTextureDiffuseColor(ProcessedTextureSource)
2135     Иначе
2135       Если (TextureName == AXF_SVBRDF_TEXTURE_NAME_ALPHA)
2137         Вызывает Material.SetTextureAlpha(ProcessedTextureSource)
2139       Иначе
2139         Если (TextureName == AXF_SVBRDF_TEXTURE_NAME_NORMAL)
2141           Вызывает Material.SetTextureNormal(ProcessedTextureSource)
2143         Иначе
2143           Если (TextureName == AXF_SVBRDF_TEXTURE_NAME_SPECULAR_COLOR)
2145             Вызывает Material.SetTextureSpecularColor(ProcessedTextureSource)
2147           Иначе
2147             Если (TextureName == AXF_SVBRDF_TEXTURE_NAME_SPECULAR_LOBE)
2149               Вызывает Material.SetTextureSpecularLobe(ProcessedTextureSource)
2151             Иначе
2151               Если (TextureName == AXF_SVBRDF_TEXTURE_NAME_FRESNEL)
2153                 Вызывает Material.SetTextureFresnel(ProcessedTextureSource)
2155               Иначе
2155                 Если (TextureName == AXF_SVBRDF_TEXTURE_NAME_CLEARCOAT_NORMAL)
2157                   Вызывает Material.SetTextureClearcoatNormal(ProcessedTextureSource)
2159                 Иначе
2159                   Если (TextureName == AXF_SVBRDF_TEXTURE_NAME_CLEARCOAT_IOR)
2161                     Вызывает Material.SetTextureClearcoatIOR(ProcessedTextureSource)
2163                   Иначе
2163                     Если (TextureName == AXF_SVBRDF_TEXTURE_NAME_HEIGHT)
2165                       Вызывает Material.SetTextureHeight(ProcessedTextureSource)
2167                     Иначе
2167                       Если (TextureName == AXF_CARPAINT2_TEXTURE_NAME_BRDF_COLORS)
2169                         Вызывает Material.SetTextureCarpaint2BRDFColors(ProcessedTextureSource)
2171                       Иначе
2171                         Если (TextureName == AXF_CARPAINT2_TEXTURE_NAME_BTF_FLAKES)
2173                           Вызывает Material.SetTextureCarpaint2BTFFlakes(ProcessedTextureSource, TextureAtlas)
2180                         Иначе
2180                           Если (TextureName == AXF_SVBRDF_TEXTURE_NAME_ANISO_ROTATION)
2182                             Вызывает Log.Warn(TEXT("Anisotropic AxF materials are not supported yet - will use isotropic approximation."))
2184                           Иначе
2186                             Вызывает Log.Warn(TEXT("Texture \"") + TextureName + TEXT("\" wasn't handled"))
2190   Вызывает axf::decoding::TextureDecoder::destroy(&TextureDecoder)
2192   Вызывает Material.Build()
2195 Записывает в NewMaterial->AssetImportData значение NewObject<UAssetImportData>(NewMaterial, TEXT("AssetImportData"))
2196 Вызывает NewMaterial->AssetImportData->Update(Filename)
2197 Вызывает UMaterialEditingLibrary::LayoutMaterialExpressions(NewMaterial)
2199 Вызывает NewMaterial->MarkPackageDirty()
2200 Вызывает NewMaterial->PostEditChange()
2204 Возвращает true
```

<a id="sym-187331"></a>

## FAxFFileImporter::CreateTextureSource

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 2207 · function

```
void FAxFFileImporter::CreateTextureSource(FAxFTextureSource & TextureSource,int Width,int Height,int ChannelCount,TArray<float> TextureData,bool bFlipGreenChannel)
```

AST · строки 2207–2233

```
2209 Вызывает TextureSource.Init(Width, Height, 1, ChannelCount)
2210 Цикл — for (int32 PixelIndex = 0; PixelIndex < (Width * Height); PixelIndex++)
2212   Объявляет — float Color[4];
2213   Объявляет — int ChannelIndex = 0;
2214   Цикл — for (; ChannelIndex < ChannelCount; ChannelIndex++)
2216     Объявляет — float SourceChannelValue = TextureData[PixelIndex * ChannelCount + ChannelIndex];
2217     Объявляет — bool bShouldFlip = bFlipGreenChannel && (ChannelIndex == 1);
2219     Записывает в Color[ChannelIndex] значение bShouldFlip ? -SourceChannelValue : SourceChannelValue
2222   Цикл — for (; ChannelIndex < 3; ChannelIndex++)
2224     Записывает в Color[ChannelIndex] значение 0.0f
2226   Если (ChannelIndex == 3)
2228     Записывает в Color[ChannelIndex] значение 1.0f
2231   Вызывает TextureSource.SetPixel(PixelIndex, FLinearColor(Color[0], Color[1], Color[2], Color[3]))
```

<a id="sym-187332"></a>

## FAxFFileImporter::SetTextureSourceCompressedToFixedPoint

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 2235 · function

```
void FAxFFileImporter::SetTextureSourceCompressedToFixedPoint(FAxFTextureSource & TextureSource,FProcessedTextureSource & ProcessedTextureSource,UTexture2D * Texture)
```

AST · строки 2235–2302

```
2249 Объявляет — int32 PixelCount = TextureSource.Width * TextureSource.Height;
2250 Объявляет — FVector PixelValueMin(FLT_MAX, FLT_MAX, FLT_MAX);
2251 Объявляет — FVector PixelValueMax(0.f, 0.f, 0.f);
2252 Цикл — for (int PixelIndex = 0; PixelIndex < PixelCount; PixelIndex++)
2254   Объявляет — FVector PixelValue = TextureSource.GetRGB(PixelIndex);
2255   Записывает в PixelValueMax значение PixelValueMax.ComponentMax(PixelValue)
2256   Записывает в PixelValueMin значение PixelValueMin.ComponentMin(PixelValue)
2260 Объявляет — TArray<uint16> PixelsCompressed;
2261 Если (!PixelValueMax.IsNearlyZero())
2263   Объявляет — FVector Scale = PixelValueMax.ComponentMax(FVector(0.1f));
2265   Если ((PixelValueMin.GetMax() > 1.0f))
2267     Записывает в ProcessedTextureSource.MaxColorFactorToAvoidClamping значение 1.0f / PixelValueMin.GetMax()
2270   Вызывает PixelsCompressed.SetNumUninitialized(TextureSource.Width * TextureSource.Height * 4)
2272   Цикл — for (int PixelIndex = 0; PixelIndex < PixelCount; PixelIndex++)
2274     Объявляет — FVector Color = TextureSource.GetRGB(PixelIndex);
2276     Объявляет — uint16 One = 65535;
2279     Объявляет — FVector C = (ClampVector(Color, FVector::ZeroVector, Scale) / Scale) * One;
2282     Записывает в PixelsCompressed[PixelIndex * 4 + 0] значение FMath::FloorToInt(C.X)
2283     Записывает в PixelsCompressed[PixelIndex * 4 + 1] значение FMath::FloorToInt(C.Y)
2284     Записывает в PixelsCompressed[PixelIndex * 4 + 2] значение FMath::FloorToInt(C.Z)
2285     Записывает в PixelsCompressed[PixelIndex * 4 + 3] значение One
2287   Записывает в ProcessedTextureSource.Scale значение Scale
2289 Иначе
2291   Вызывает PixelsCompressed.Init(0, TextureSource.Width * TextureSource.Height * 4)
2294 Вызывает Texture->Source.Init( TextureSource.Width, TextureSource.Height, /*NumSlices=*/ 1, /*NumMips=*/ 1, TSF_RGBA16, (const uint8*)PixelsCompressed.GetData() )
```

<a id="sym-187333"></a>

## FAxFFileImporter::CreateAtlas

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 2304 · function

```
void FAxFFileImporter::CreateAtlas(int Width,int Height,int Depth,int ChannelCount,TArray<float> TextureData,FAxFTextureSource & TextureSource,FFlakesTextureAtlas & FlakesTextureAtlas)
```

AST · строки 2304–2375

```
2307 Объявляет — int32 TargetSliceWidth = Width;
2308 Объявляет — int32 TargetSliceHeight = Height;
2310 Объявляет — int32 TargetWidth = 1;
2311 Объявляет — int32 TargetHeight = 1;
2312 Цикл с условием — while (true)
2314   Объявляет — int32 SlicesFitIntoTexture = (TargetWidth / TargetSliceWidth) * (TargetHeight / TargetSliceHeight);
2316   Если (SlicesFitIntoTexture >= Depth)
2318     Выходит из ближайшего цикла или switch — break;
2320   Если (TargetWidth > TargetHeight)
2322     Обновляет TargetHeight операцией *= с 2
2324   Иначе
2326     Обновляет TargetWidth операцией *= с 2
2330 Объявляет — int32 SlicesPerRow = (TargetWidth / TargetSliceWidth);
2331 Объявляет — int32 SlicesPerHeight = (TargetHeight / TargetSliceHeight);
2333 Вызывает TextureSource.Init(TargetWidth, TargetHeight, 1, ChannelCount)
2335 Цикл — for (int32 SliceIndex = 0; SliceIndex < Depth; ++SliceIndex)
2337   Объявляет — int32 PixelsPerTargetSliceRow = TargetSliceHeight * TargetWidth;
2338   Объявляет — int32 SliceV = SliceIndex / SlicesPerRow;
2339   Объявляет — int32 SliceU = SliceIndex - SliceV * SlicesPerRow;
2340   Объявляет — int32 TargetSliceCornerPixelIndex = PixelsPerTargetSliceRow * SliceV + TargetSliceWidth * SliceU;
2342   Цикл — for (int32 Y = 0; Y < Height; ++Y)
2344     Объявляет — int32 TargetPixelIndex = TargetSliceCornerPixelIndex + Y * TargetWidth;
2345     Объявляет — int32 PixelIndex = Width * Height * SliceIndex + Width * Y;
2348     Цикл — for (int32 X = 0; X < Width; ++X, ++PixelIndex, ++TargetPixelIndex)
2350       Объявляет — float Color[4];
2351       Объявляет — int ChannelIndex = 0;
2352       Цикл — for (; ChannelIndex < ChannelCount; ChannelIndex++)
2354         Объявляет — float SourceChannelValue = TextureData[PixelIndex * ChannelCount + ChannelIndex];
2355         Записывает в Color[ChannelIndex] значение SourceChannelValue
2357       Цикл — for (; ChannelIndex < 3; ChannelIndex++)
2359         Записывает в Color[ChannelIndex] значение 0.f
2361       Если (ChannelIndex == 3)
2363         Записывает в Color[ChannelIndex] значение 1.f
2365       Вызывает TextureSource.SetPixel(TargetPixelIndex, FLinearColor(Color[0], Color[1], Color[2], Color[3]))
2370 Записывает в FlakesTextureAtlas.TextureWidth значение TargetWidth
2371 Записывает в FlakesTextureAtlas.TextureHeight значение TargetHeight
2372 Записывает в FlakesTextureAtlas.SliceWidth значение TargetSliceWidth
2373 Записывает в FlakesTextureAtlas.SliceHeight значение TargetSliceHeight
2374 Записывает в FlakesTextureAtlas.FlakesTextureSlicesPerRow значение (TargetWidth / TargetSliceWidth)
```

<a id="sym-187334"></a>

## FAxFFileImporter::SetTextureSource

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 2377 · function

```
void FAxFFileImporter::SetTextureSource(UTexture2D * Texture,FAxFTextureSource TextureSource)
```

AST · строки 2377–2388

```
2380 Вызывает Texture->Source.Init( TextureSource.Width, TextureSource.Height, /*NumSlices=*/ 1, /*NumMips=*/ 1, TSF_RGBA16F, TextureSource.GetRawPixelData() )
```

<a id="sym-187335"></a>

## FAxFFileImporter::GetTextureSourceScaledtoPow2

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 2390 · function

```
void FAxFFileImporter::GetTextureSourceScaledtoPow2(UTexture2D * Texture,const FAxFTextureSource & TextureSource,FAxFTextureSource & TextureSourceNew,bool bUpscaleNonPow2)
```

AST · строки 2390–2424

```
2392 Объявляет — FImage Image;
2393 Вызывает Image.Init(TextureSource.Width, TextureSource.Height, ERawImageFormat::RGBA32F)
2395 Цикл — for (int PixelIndex = 0; PixelIndex < TextureSource.Width * TextureSource.Height; PixelIndex++)
2397   Записывает в Image.AsRGBA32F()[PixelIndex] значение TextureSource.GetPixel(PixelIndex)
2400 Объявляет — int32 TargetWidth;
2401 Объявляет — int32 TargetHeight;
2403 Если (bUpscaleNonPow2)
2405   Записывает в TargetWidth значение FMath::RoundUpToPowerOfTwo(TextureSource.Width)
2406   Записывает в TargetHeight значение FMath::RoundUpToPowerOfTwo(TextureSource.Height)
2408 Иначе
2410   Записывает в TargetWidth значение 1 << FMath::FloorLog2(TextureSource.Width)
2411   Записывает в TargetHeight значение 1 << FMath::FloorLog2(TextureSource.Height)
2414 Объявляет — FImage TargetImage;
2415 Вызывает Image.ResizeTo(TargetImage, TargetWidth, TargetHeight, ERawImageFormat::RGBA32F, EGammaSpace::Linear)
2417 Вызывает TextureSourceNew.Init(TargetImage.SizeX, TargetImage.SizeY, 1, 4)
2418 Объявляет — int32 PixelCount = TextureSourceNew.GetPixelCount();
2420 Цикл — for (int PixelIndex = 0; PixelIndex < PixelCount ; PixelIndex++)
2422   Вызывает TextureSourceNew.SetPixel(PixelIndex, TargetImage.AsRGBA32F()[PixelIndex])
```

<a id="sym-187336"></a>

## FAxFFileImporter::FixDiagonalBRDFColors

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 2426 · function

```
void FAxFFileImporter::FixDiagonalBRDFColors(int Width,int Height,int Depth,int ChannelCount,TArray<float> & TextureData)
```

AST · строки 2426–2484

```
2430 Цикл — for (int Y = 0; Y < Height; Y++)
2433   Объявляет — int32 ZeroesStartX = Width;
2434   Цикл — for (int32 X = Width - 1; X >= 0; X--)
2436     Объявляет — int32 PixelIndex = Y * Width * Depth + X;
2437     Объявляет — bool HasNonZeroes = false;
2438     Цикл — for (int C = 0; C < ChannelCount; C++)
2441       Записывает в HasNonZeroes значение HasNonZeroes || (0.0f != TextureData[PixelIndex * ChannelCount + C])
2443     Если (HasNonZeroes)
2445       Выходит из ближайшего цикла или switch — break;
2447     Записывает в ZeroesStartX значение X
2450   Если (ZeroesStartX < Width)
2452     Объявляет — float Color[3] = { 0.0f, 0.0f, 0.0f };
2454     Если (ZeroesStartX == 0)
2456       Если (Y != 0)
2458         Объявляет — int32 PixelIndex = (Y - 1) * Width * Depth;
2459         Цикл — for (int C = 0; C < ChannelCount; C++)
2461           Записывает в Color[C] значение TextureData[PixelIndex * ChannelCount + C]
2465     Иначе
2467       Объявляет — int32 PixelIndex = Y * Width * Depth + (ZeroesStartX - 1);
2468       Цикл — for (int C = 0; C < ChannelCount; C++)
2470         Записывает в Color[C] значение TextureData[PixelIndex * ChannelCount + C]
2474     Цикл — for (int X = ZeroesStartX; X < Width; X++)
2476       Объявляет — int32 PixelIndex = Y * Width * Depth + X;
2477       Цикл — for (int C = 0; C < ChannelCount; C++)
2479         Записывает в TextureData[PixelIndex * ChannelCount + C] значение Color[C]
```

<a id="sym-187337"></a>

## FAxFFileImporter::SetTextureFactory

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 2486 · function

```
void FAxFFileImporter::SetTextureFactory(UTextureFactory * InTextureFactory)
```

Выполняет присваивание TextureFactory из InTextureFactory. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2486–2489

```
2488 Записывает в TextureFactory значение InTextureFactory
```

<a id="sym-187338"></a>

## FAxFFileImporter::GetCreatedMaterials

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 2491 · function

```
TMap<FString,UMaterialInterface * > FAxFFileImporter::GetCreatedMaterials()
```

AST · строки 2491–2501

```
2493 Объявляет — TMap<FString, UMaterialInterface*> Result;
2495 Перебор — for (auto& Material : CreatedMaterials)
2497   Вызывает Result.Add(Material->Name, Material->GetMaterialInterface())
2500 Возвращает Result
```

<a id="sym-187339"></a>

## FAxFFileImporter::GetLogMessages

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 2503 · function

```
const TArray<AxFImporterLogging::FLogMessage> FAxFFileImporter::GetLogMessages()
```

AST · строки 2503–2506

```
2505 Возвращает Log.Messages
```

<a id="sym-187340"></a>

## FAxFFileImporter::Reimport

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 2508 · function

```
bool FAxFFileImporter::Reimport(const FString & InFileName,const UAxFImporterOptions & InImporterOptions,UMaterialInterface * OutMaterial)
```

AST · строки 2508–2548

```
2510 Записывает в MetersPerUVUnit значение InImporterOptions.MetersPerSceneUnit
2512 Если (!OpenFile(InFileName, InImporterOptions))
2513   Возвращает false
2515 Объявляет — UMaterial* Material = Cast<UMaterial>(OutMaterial);
2516 Объявляет — UMaterialEditorOnlyData* MaterialEditorOnly = Material->GetEditorOnlyData();
2518 Записывает в MaterialEditorOnly->BaseColor.Expression значение nullptr
2519 Записывает в MaterialEditorOnly->EmissiveColor.Expression значение nullptr
2520 Записывает в MaterialEditorOnly->SubsurfaceColor.Expression значение nullptr
2521 Записывает в MaterialEditorOnly->Roughness.Expression значение nullptr
2522 Записывает в MaterialEditorOnly->Metallic.Expression значение nullptr
2523 Записывает в MaterialEditorOnly->Specular.Expression значение nullptr
2524 Записывает в MaterialEditorOnly->Opacity.Expression значение nullptr
2525 Записывает в MaterialEditorOnly->Refraction.Expression значение nullptr
2526 Записывает в MaterialEditorOnly->OpacityMask.Expression значение nullptr
2527 Записывает в MaterialEditorOnly->ClearCoat.Expression значение nullptr
2528 Записывает в MaterialEditorOnly->ClearCoatRoughness.Expression значение nullptr
2529 Записывает в MaterialEditorOnly->Normal.Expression значение nullptr
2530 Вызывает Material->GetExpressionCollection().Empty()
2533 Перебор — for (auto& CreatedMaterialPtr : CreatedMaterials)
2535   Объявляет — ICreatedMaterial& CreatedMaterial = *CreatedMaterialPtr.Get();
2536   Объявляет — FString MaterialName = ObjectTools::SanitizeObjectName(CreatedMaterial.Name);
2537   Если (MaterialName == OutMaterial->GetName())
2539     Объявляет — FString RootPackageName = *FPaths::GetPath(OutMaterial->GetOuter()->GetName());
2540     Объявляет — UPackage* RootPackage = CreatePackage(*RootPackageName);
2542     Вызывает ImportMaterial(CreatedMaterial, Material, RootPackage)
2543     Вызывает Log.Info(TEXT("Done re-importing material: ") + MaterialName)
2544     Возвращает true
2547 Возвращает false
```

<a id="sym-187341"></a>

## FAxFFileImporter::LoggingCallback

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 2550 · function

```
void FAxFFileImporter::LoggingCallback(int SeverityLevel,int LogContext,const wchar_t * LogMessage)
```

AST · строки 2550–2573

```
2552 Объявляет — static const FString LogContexts[4] = { TEXT("AxF IO"), TEXT("AxF Decoders"), TEXT("AxF SDK"), TEXT("") };
2554 Объявляет — FString LogContextStr = LogContexts[FMath::Min(LogContext, 3)];
2555 Объявляет — FString Message = FString::Printf(TEXT("%s: %s"), *LogContextStr, LogMessage);
2556 Выбор ветви — switch (SeverityLevel)
2557   Ветка 0
2559     Вызывает Log.Info(Message)
2561     Выходит из ближайшего цикла или switch — break;
2562   Ветка 1
2564     Вызывает Log.Warn(Message)
2566     Выходит из ближайшего цикла или switch — break;
2567   Ветка 2
2568   Ветка default
2570     Вызывает Log.Error(Message)
```

<a id="sym-187342"></a>

## FAxFImporter::FAxFImporter

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 2594 · function

```
FAxFImporter::FAxFImporter(const FString & PluginPath)
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef USE_AXFSDK
```

AST · строки 2594–2616

```
2597 Объявляет — const FString ThirdPartyPath = FPaths::Combine(PluginPath, TEXT("/Binaries/ThirdParty/"));
2598 Ветка препроцессора — #if PLATFORM_WINDOWS
2599   Объявляет — const FString Platform = TEXT("Win64");
2600   Ветка препроцессора — #elif PLATFORM_MAC
2601     Объявляет — const FString Platform = TEXT("MacOSX");
2602     Ветка препроцессора — #elif PLATFORM_LINUX
2603       Объявляет — const FString Platform = TEXT("Linux");
2604       Ветка препроцессора — #else
2605         Операция — #error "Unsupported platform!"
2608 Объявляет — FString LibraryPath = FPaths::Combine(ThirdPartyPath, TEXT("AxF"), Platform);
2610 Вызывает FPlatformProcess::PushDllDirectory(*LibraryPath)
2611 Объявляет — FString DllName = TEXT("AxFDecoding.") + FString(AFX_SDK_VERSION) + TEXT(".dll");
2612 Записывает в AxFDecodingHandle значение FPlatformProcess::GetDllHandle(*DllName)
2613 Вызывает FPlatformProcess::PopDllDirectory(*LibraryPath)
2615 Вызывает axf::decoding::axfEnableLogging(FAxFFileImporter::LoggingCallback, axf::decoding::LOGLEVEL_INFO)
```

<a id="sym-187343"></a>

## FAxFImporter::~FAxFImporter

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 2618 · function

```
FAxFImporter::~FAxFImporter()
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef USE_AXFSDK
```

Передаёт управление FPlatformProcess::FreeDllHandle с аргументами AxFDecodingHandle. Сам вызов записан как отдельная инструкция.

AST · строки 2618–2621

```
2620 Вызывает FPlatformProcess::FreeDllHandle(AxFDecodingHandle)
```

<a id="sym-187344"></a>

## FAxFImporter::Create

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 2623 · function

```
IAxFFileImporter * FAxFImporter::Create()
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef USE_AXFSDK
```

AST · строки 2623–2626

```
2625 Возвращает new FAxFFileImporter
```

<a id="sym-187345"></a>

## FAxFImporter::IsLoaded

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 2628 · function

```
bool FAxFImporter::IsLoaded()
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef USE_AXFSDK
```

Результат определяет оператор != для левого операнда AxFDecodingHandle и правого операнда nullptr.

AST · строки 2628–2631

```
2630 Возвращает AxFDecodingHandle != nullptr
```

<a id="sym-187346"></a>

## FAxFImporter::FAxFImporter

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 2635 · function

```
FAxFImporter::FAxFImporter(const FString & PluginPath)
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef USE_AXFSDK → #else // USE_AXFSDK
```

AST · строки 2635–2637

```
2636 Пустое тело функции.
```

<a id="sym-187347"></a>

## FAxFImporter::~FAxFImporter

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 2639 · function

```
FAxFImporter::~FAxFImporter()
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef USE_AXFSDK → #else // USE_AXFSDK
```

AST · строки 2639–2641

```
2640 Пустое тело функции.
```

<a id="sym-187348"></a>

## FAxFImporter::Create

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 2643 · function

```
IAxFFileImporter * FAxFImporter::Create()
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef USE_AXFSDK → #else // USE_AXFSDK
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2643–2646

```
2645 Возвращает nullptr
```

<a id="sym-187349"></a>

## FAxFImporter::IsLoaded

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.cpp, строка 2648 · function

```
bool FAxFImporter::IsLoaded()
```

Внешние ветви препроцессора по исходному тексту

```
#ifdef USE_AXFSDK → #else // USE_AXFSDK
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2648–2651

```
2650 Возвращает false
```

<a id="sym-187350"></a>

## FAxFImporter::FAxFImporter

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.h, строка 12 · prototype

```
FAxFImporter::FAxFImporter(const FString & PluginPath)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0188.md#sym-187342) · [вариант 2](symbols-0188.md#sym-187346)

<a id="sym-187351"></a>

## FAxFImporter::~FAxFImporter

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.h, строка 13 · prototype

```
FAxFImporter::~FAxFImporter()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0188.md#sym-187343) · [вариант 2](symbols-0188.md#sym-187347)

<a id="sym-187352"></a>

## FAxFImporter::Create

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.h, строка 15 · prototype

```
IAxFFileImporter * FAxFImporter::Create()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0188.md#sym-187344) · [вариант 2](symbols-0188.md#sym-187348)

<a id="sym-187353"></a>

## FAxFImporter::IsLoaded

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporter.h, строка 17 · prototype

```
bool FAxFImporter::IsLoaded()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0188.md#sym-187345) · [вариант 2](symbols-0188.md#sym-187349)

<a id="sym-187354"></a>

## AxFImporterImpl::GetMaterialCount

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterFactory.cpp, строка 40 · function

```
int AxFImporterImpl::GetMaterialCount(const FString & Filepath)
```

AST · строки 40–43

```
42 Возвращает 1
```

<a id="sym-187355"></a>

## AxFImporterImpl::ShowOptionsWindow

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterFactory.cpp, строка 45 · function

```
bool AxFImporterImpl::ShowOptionsWindow(const FString & Filepath,const FString & PackagePath,UAxFImporterOptions & ImporterOptions)
```

AST · строки 45–69

```
47 Объявляет — TSharedPtr<SWindow> ParentWindow;
48 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
50   Объявляет — IMainFrameModule& MainFrame = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
51   Записывает в ParentWindow значение MainFrame.GetParentWindow()
54 Объявляет — TSharedRef<SWindow> Window = SNew(SWindow).Title(LOCTEXT("AxFImportOptionsTitle", "AxF Import Options")).SizingRule(ESizingRule::Autosized);
57 Объявляет — TSharedPtr<SAxFOptionsWindow> OptionsWindow;
58 Вызывает Window->SetContent( SAssignNew(OptionsWindow, SAxFOptionsWindow) .ImportOptions(&ImporterOptions) .WidgetWindow(Window) .FileNameText(FText::Format(LOCTEXT("AxFImportOptionsFileName", "  Import File  :    {0}"), FText::FromString(FPaths::GetCleanFilename(Filepath)))) .FilePathText(FText::FromString(Filepath)) .PackagePathText(FText::Format(LOCTEXT("AxFImportOptionsPackagePath", "  Import To   :    {0}"), FText::FromString(PackagePath))) .MaterialCount(GetMaterialCount(Filepath)))
67 Вызывает FSlateApplication::Get().AddModalWindow(Window, ParentWindow, false)
68 Возвращает OptionsWindow->ShouldImport()
```

<a id="sym-187356"></a>

## AxFImporterImpl::ShowLogMessages

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterFactory.cpp, строка 71 · function

```
void AxFImporterImpl::ShowLogMessages(const TArray<AxFImporterLogging::FLogMessage> & Errors)
```

AST · строки 71–86

```
73 Если (Errors.Num() > 0)
75   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
76   Объявляет — TSharedRef<IMessageLogListing> LogListing = (MessageLogModule.GetLogListing("LoadErrors"));
77   Вызывает LogListing->ClearMessages()
78   Перебор — for (const AxFImporterLogging::FLogMessage& Error : Errors)
80     Объявляет — EMessageSeverity::Type Severity = Error.Get<0>() == AxFImporterLogging::EMessageSeverity::Error ? EMessageSeverity::Error : EMessageSeverity::Warning;
82     Вызывает LogListing->AddMessage(FTokenizedMessage::Create(Severity, FText::FromString(Error.Get<1>())))
84   Вызывает MessageLogModule.OpenMessageLog("LoadErrors")
```

<a id="sym-187357"></a>

## UAxFImporterFactory::UAxFImporterFactory

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterFactory.cpp, строка 89 · function

```
UAxFImporterFactory::UAxFImporterFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 89–109

```
90 Инициализирует — : Super(ObjectInitializer) , AxFImporterModule(&IAxFImporterModule::Get())
93 Объявляет — using namespace AxFImporterImpl;
95 Ветка препроцессора — #ifdef USE_AXFSDK
96   Записывает в bCreateNew значение bText = false
97   Записывает в bEditorImport значение true
98   Записывает в SupportedClass значение UMaterial::StaticClass()
100   Обновляет ImportPriority операцией += с 100
102   Вызывает Formats.Reset()
103   Цикл — for (int Index = 0; Index < ListOfExtensions.Num(); ++Index)
105     Объявляет — FString Extension = ListOfExtensions[Index] + TEXT(";") + ListOfExtensionsInfo[Index];
106     Вызывает Formats.Add(Extension)
```

<a id="sym-187358"></a>

## UAxFImporterFactory::FactoryCanImport

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterFactory.cpp, строка 111 · function

```
bool UAxFImporterFactory::FactoryCanImport(const FString & Filename)
```

AST · строки 111–115

```
113 Объявляет — const FString Extension = FPaths::GetExtension(Filename.ToLower());
114 Возвращает AxFImporterModule->IsLoaded() && AxFImporterImpl::ListOfExtensions.Contains(Extension)
```

<a id="sym-187359"></a>

## UAxFImporterFactory::FactoryCreateFile

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterFactory.cpp, строка 117 · function

```
UObject * UAxFImporterFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,const FString & InFilename,const TCHAR * InParms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

AST · строки 117–200

```
126 Вызывает check(IAxFImporterModule::IsAvailable())
128 Вызывает AdditionalImportedObjects.Empty()
129 Если (!AxFImporterModule->GetAxFImporter().IsLoaded())
131   Вызывает UE_LOGF(LogAxFImporter, Error, "AxF Decoding library wan't loaded!")
132   Возвращает nullptr
135 Объявляет — UObject* Object = nullptr;
136 Ветка препроцессора — #ifdef USE_AXFSDK
137   Объявляет — TStrongObjectPtr<UAxFImporterOptions> ImporterOptions(NewObject<UAxFImporterOptions>(GetTransientPackage(), TEXT("AxF Importer Options")));
139   Объявляет — const FString Filepath = FPaths::ConvertRelativePathToFull(InFilename);
140   Объявляет — const FString PackagePath = InParent->GetPathName();
143   Если (!(IsRunningCommandlet() || GIsRunningUnattendedScript || FApp::IsUnattended()))
145     Если (!AxFImporterImpl::ShowOptionsWindow(Filepath, PackagePath, *ImporterOptions))
147       Записывает в bOutOperationCanceled значение true
148       Возвращает nullptr
152   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPreImport(this, InClass, InParent, InName, TEXT("AxF"))
154   Объявляет — const uint64 StartTime = FPlatformTime::Cycles64();
155   Объявляет — TUniquePtr<IAxFFileImporter> Importer(AxFImporterModule->GetAxFImporter().Create());
157   Объявляет — const bool bImported = LoadMaterials(Importer.Get(), InParent, InFlags, Filepath, *ImporterOptions, *Warn);
158   Если (bImported)
160     Объявляет — const TMap<FString, UMaterialInterface*> CreatedMaterials = Importer->GetCreatedMaterials();
162     Если (CreatedMaterials.Num() == 1)
164       Объявляет — TArray<FString> Names;
165       Вызывает CreatedMaterials.GetKeys(Names)
166       Записывает в Object значение *CreatedMaterials.Find(Names[0])
168     Иначе
168       Если (CreatedMaterials.Num() != 0)
170         Объявляет — TArray<FString> Names;
171         Вызывает CreatedMaterials.GetKeys(Names)
172         Записывает в Object значение (*CreatedMaterials.Find(Names[0]))->GetOutermost()
174         Перебор — for (const FString& Name : Names)
176           Вызывает AdditionalImportedObjects.Add(*CreatedMaterials.Find(Name))
180   Вызывает Importer.Reset()
182   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetPostImport(this, Object)
184   Объявляет — double ElapsedSeconds = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - StartTime);
185   Вызывает SendAnalytics(FMath::RoundToInt(ElapsedSeconds), bImported, InFilename)
188   Объявляет — const int ElapsedMin = int(ElapsedSeconds / 60.f);
189   Обновляет ElapsedSeconds операцией -= с 60.0 * (double)ElapsedMin
191   Вызывает UE_LOGF(LogAxFImporter, Log, "Imported %ls in [%d min %.3f s]", *Filepath, ElapsedMin, ElapsedSeconds)
192   Ветка препроцессора — #else
193     Объявляет — TArray<AxFImporterLogging::FLogMessage> Error;
194     Вызывает Error.Emplace(AxFImporterLogging::EMessageSeverity::Error, TEXT("AxF Plugin was not compiled with the AxF SDK!"))
195     Вызывает AxFImporterImpl::ShowLogMessages(Error)
196     Записывает в bOutOperationCanceled значение true
199 Возвращает Object
```

<a id="sym-187360"></a>

## UAxFImporterFactory::SendAnalytics

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterFactory.cpp, строка 202 · function

```
void UAxFImporterFactory::SendAnalytics(int32 ImportDurationInSeconds,bool bImportSuccess,const FString & InFilename) const
```

AST · строки 202–222

```
204 Если (FEngineAnalytics::IsAvailable())
206   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
208   Объявляет — FString ImporterName = TEXT("AxF");
210   Вызывает EventAttributes.Emplace(TEXT("ImporterType"), ImporterName)
211   Вызывает EventAttributes.Emplace(TEXT("ImportDuration"), ImportDurationInSeconds)
213   Если (bImportSuccess)
215     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("AxF.Import"), EventAttributes)
217   Иначе
219     Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("AxF.ImportFail"), EventAttributes)
```

<a id="sym-187361"></a>

## UAxFImporterFactory::CleanUp

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterFactory.cpp, строка 224 · function

```
void UAxFImporterFactory::CleanUp()
```

AST · строки 224–228

```
226 Вызывает Super::CleanUp()
227 Вызывает FReimportManager::Instance()->UnregisterHandler(*this)
```

<a id="sym-187362"></a>

## UAxFImporterFactory::LoadMaterials

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterFactory.cpp, строка 230 · function

```
bool UAxFImporterFactory::LoadMaterials(IAxFFileImporter * Importer,UObject * InPackage,EObjectFlags InFlags,const FString & InFilename,const UAxFImporterOptions & InImporterOptions,FFeedbackContext & OutWarn)
```

AST · строки 230–279

```
233 Объявляет — FScopedSlowTask Progress(100.0f, LOCTEXT("ImportingFile", "Importing File ..."), true, OutWarn);
234 Вызывает Progress.MakeDialog()
236 Объявляет — const float StartProgress = 25.f;
237 Вызывает Progress.EnterProgressFrame(StartProgress, FText::Format(LOCTEXT("LoadingMaterials", "Loading materials: {0} ..."), FText::FromString(InFilename)))
239 Объявляет — bool bSuccess = Importer->OpenFile(InFilename, InImporterOptions);
241 Если (bSuccess)
245   Объявляет — const int MaterialCount = Importer->GetMaterialCountInFile();
246   Объявляет — auto ProgressFunc = [StartProgress, &Progress, &InFilename, MaterialCount](const FString& MaterialName, int MaterialIndex) // { if (MaterialIndex >= 0) { const float FinishProgress = 90.f; const float MaterialProgress = (FinishProgress - StartProgress) / MaterialCount; Progress.EnterProgressFrame(MaterialProgress, FText::Format(LOCTEXT("MaterialProcessing", "Material processing: {0} ..."), FText::FromString(MaterialName))); } else { Progress.EnterProgressFrame(5.f, FText::Format(LOCTEXT("FinishingMaterials", "Finishing materials: {0} ..."), FText::FromString(InFilename))); } };
261   Объявляет — TStrongObjectPtr<UTextureFactory> TextureFactory(NewObject<UTextureFactory>());
263   Вызывает Importer->SetTextureFactory(TextureFactory.Get())
264   Обновляет bSuccess операцией &= с Importer->ImportMaterials(InPackage, InFlags, ProgressFunc)
265   Если (!bSuccess)
267     Вызывает OutWarn.Logf(ELogVerbosity::Error, TEXT("Failed to import materials for: '%s'"), *InFilename)
270 Иначе
272   Вызывает OutWarn.Logf(ELogVerbosity::Error, TEXT("Failed to load: '%s': failed to find or load the module"), *InFilename)
275 Объявляет — const TArray<AxFImporterLogging::FLogMessage> Messages = Importer->GetLogMessages();
276 Вызывает AxFImporterImpl::ShowLogMessages(Messages)
278 Возвращает bSuccess
```

<a id="sym-187363"></a>

## UAxFImporterFactory::LoadMaterials::__anon98deb60a0102

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterFactory.cpp, строка 247 · function

```
UAxFImporterFactory::LoadMaterials::__anon98deb60a0102(const FString& MaterialName, int MaterialIndex)
```

Лямбда AST · строки 247–259

```
246 Захват лямбды — [StartProgress, &Progress, &InFilename, MaterialCount]
248 Если (MaterialIndex >= 0)
250   Объявляет — const float FinishProgress = 90.f;
251   Объявляет — const float MaterialProgress = (FinishProgress - StartProgress) / MaterialCount;
252   Вызывает Progress.EnterProgressFrame(MaterialProgress, FText::Format(LOCTEXT("MaterialProcessing", "Material processing: {0} ..."), FText::FromString(MaterialName)))
255 Иначе
257   Вызывает Progress.EnterProgressFrame(5.f, FText::Format(LOCTEXT("FinishingMaterials", "Finishing materials: {0} ..."), FText::FromString(InFilename)))
```

<a id="sym-187364"></a>

## UAxFImporterFactory::CanReimport

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterFactory.cpp, строка 281 · function

```
bool UAxFImporterFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

AST · строки 281–298

```
283 Объявляет — UMaterialInterface* Material = Cast<UMaterialInterface>(Obj);
284 Если (Material != nullptr)
286   Если (Material->AssetImportData)
288     Вызывает Material->AssetImportData->ExtractFilenames(OutFilenames)
290     Объявляет — const FString FileName(Material->AssetImportData->GetFirstFilename());
291     Объявляет — const FString Extension = FPaths::GetExtension(FileName);
292     Если (AxFImporterImpl::ListOfExtensions.FindByPredicate([&Extension](const FString& Current) { return Current == Extension; }) != nullptr)
293       Возвращает true
297 Возвращает false
```

<a id="sym-187365"></a>

## UAxFImporterFactory::CanReimport::__anon98deb60a0202

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterFactory.cpp, строка 292 · function

```
UAxFImporterFactory::CanReimport::__anon98deb60a0202(const FString& Current)
```

Лямбда AST · строки 292–292

```
292 Захват лямбды — [&Extension]
292 Возвращает Current == Extension
```

<a id="sym-187366"></a>

## UAxFImporterFactory::Reimport

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterFactory.cpp, строка 300 · function

```
EReimportResult::Type UAxFImporterFactory::Reimport(UObject * Obj)
```

AST · строки 300–356

```
302 Если (!Obj || !Obj->IsA(UMaterialInterface::StaticClass()))
304   Возвращает EReimportResult::Failed
307 Если (!AxFImporterModule->GetAxFImporter().IsLoaded())
309   Вызывает UE_LOGF(LogAxFImporter, Error, "AxF Decoding library wan't loaded!")
310   Возвращает EReimportResult::Failed
313 Объявляет — TArray<AxFImporterLogging::FLogMessage> Errors;
314 Ветка препроцессора — #ifdef USE_AXFSDK
315   Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->BroadcastAssetReimport(Obj)
317   Объявляет — UMaterialInterface* Material = Cast<UMaterialInterface>(Obj);
319   Объявляет — TUniquePtr<IAxFFileImporter> Importer(AxFImporterModule->GetAxFImporter().Create());
321   Объявляет — const FString FileName(Material->AssetImportData->GetFirstFilename());
322   Объявляет — const FString Extension = FPaths::GetExtension(FileName);
323   Вызывает check(AxFImporterImpl::ListOfExtensions.FindByPredicate([&Extension](const FString& Current) { return Current == Extension; }) != nullptr)
324   Если (!FileName.Len())
327     Вызывает Errors.Emplace(AxFImporterLogging::EMessageSeverity::Error, FString::Printf(TEXT("Attempt to reimport material with empty file name: %s"), *Material->GetName()))
330   Если (!FPaths::FileExists(FileName))
332     Вызывает Errors.Emplace(AxFImporterLogging::EMessageSeverity::Error, FString::Printf(TEXT("Attempt to reimport material with non existing file name: %s"), *FileName))
335   Если (Errors.Num() == 0)
337     Объявляет — TStrongObjectPtr<UAxFImporterOptions> ImporterOptions(NewObject<UAxFImporterOptions>(GetTransientPackage(), TEXT("AxF Importer Options")));
338     Объявляет — TStrongObjectPtr<UTextureFactory> TextureFactory(NewObject<UTextureFactory>());
339     Вызывает Importer->SetTextureFactory(TextureFactory.Get())
340     Если (!Importer->Reimport(FileName, *ImporterOptions, Material))
342       Вызывает Errors.Emplace(AxFImporterLogging::EMessageSeverity::Error, FString::Printf(TEXT("Failed to reimport material: %s"), *Material->GetName()))
346   Объявляет — TArray<AxFImporterLogging::FLogMessage> Messages = Importer->GetLogMessages();
347   Вызывает Messages.Append(Errors)
348   Вызывает AxFImporterImpl::ShowLogMessages(Messages)
350   Ветка препроцессора — #else
351     Вызывает Errors.Emplace(AxFImporterLogging::EMessageSeverity::Error, TEXT("AxF Plugin was not compiled with the AxF SDK!"))
352     Вызывает AxFImporterImpl::ShowLogMessages(Errors)
355 Возвращает Errors.Num() == 0 ? EReimportResult::Succeeded : EReimportResult::Failed
```

<a id="sym-187367"></a>

## UAxFImporterFactory::Reimport::__anon98deb60a0302

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterFactory.cpp, строка 323 · function

```
UAxFImporterFactory::Reimport::__anon98deb60a0302(const FString& Current)
```

Лямбда AST · строки 323–323

```
323 Захват лямбды — [&Extension]
323 Возвращает Current == Extension
```

<a id="sym-187368"></a>

## UAxFImporterFactory::SetReimportPaths

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterFactory.cpp, строка 358 · function

```
void UAxFImporterFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

AST · строки 358–371

```
360 Если (NewReimportPaths.Num() == 0)
361   Завершает вызов без значения
363 Объявляет — UMaterialInterface* Material = Cast<UMaterialInterface>(Obj);
364 Если (Material != nullptr)
366   Если (FactoryCanImport(NewReimportPaths[0]))
368     Вызывает Material->AssetImportData->UpdateFilenameOnly(NewReimportPaths[0])
```

<a id="sym-187369"></a>

## UAxFImporterFactory::FactoryCanImport

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterFactory.h, строка 22 · prototype

```
bool UAxFImporterFactory::FactoryCanImport(const FString & Filename)
```

[Разбор связанной реализации](symbols-0188.md#sym-187358)

Комментарий исходника

```
~ Begin UFactory Interface
```

<a id="sym-187370"></a>

## UAxFImporterFactory::FactoryCreateFile

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterFactory.h, строка 24 · prototype

```
UObject * UAxFImporterFactory::FactoryCreateFile(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,const FString & Filename,const TCHAR * Parms,FFeedbackContext * Warn,bool & bOutOperationCanceled)
```

[Разбор связанной реализации](symbols-0188.md#sym-187359)

<a id="sym-187371"></a>

## UAxFImporterFactory::CleanUp

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterFactory.h, строка 27 · prototype

```
void UAxFImporterFactory::CleanUp()
```

[Разбор связанной реализации](symbols-0188.md#sym-187361)

<a id="sym-187372"></a>

## UAxFImporterFactory::CanReimport

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterFactory.h, строка 31 · prototype

```
bool UAxFImporterFactory::CanReimport(UObject * Obj,TArray<FString> & OutFilenames)
```

[Разбор связанной реализации](symbols-0188.md#sym-187364)

Комментарий исходника

```
~ Begin FReimportHandler Interface
```

<a id="sym-187373"></a>

## UAxFImporterFactory::Reimport

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterFactory.h, строка 33 · prototype

```
EReimportResult::Type UAxFImporterFactory::Reimport(UObject * Obj)
```

[Разбор связанной реализации](symbols-0188.md#sym-187366)

<a id="sym-187374"></a>

## UAxFImporterFactory::SetReimportPaths

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterFactory.h, строка 35 · prototype

```
void UAxFImporterFactory::SetReimportPaths(UObject * Obj,const TArray<FString> & NewReimportPaths)
```

[Разбор связанной реализации](symbols-0188.md#sym-187368)

<a id="sym-187375"></a>

## UAxFImporterFactory::LoadMaterials

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterFactory.h, строка 39 · prototype

```
bool UAxFImporterFactory::LoadMaterials(IAxFFileImporter * Importer,UObject * InPackage,EObjectFlags InFlags,const FString & InFilename,const UAxFImporterOptions & InImporterOptions,FFeedbackContext & Warn)
```

[Разбор связанной реализации](symbols-0188.md#sym-187362)

<a id="sym-187376"></a>

## UAxFImporterFactory::SendAnalytics

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterFactory.h, строка 42 · prototype

```
void UAxFImporterFactory::SendAnalytics(int32 ImportDurationInSeconds,bool bImportSuccess,const FString & InFilename) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187360)

<a id="sym-187377"></a>

## FAxFImporterModule::GetAxFImporter

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterModule.cpp, строка 26 · prototype

```
FAxFImporter & FAxFImporterModule::GetAxFImporter()
```

[Разбор связанной реализации](symbols-0188.md#sym-187386)

<a id="sym-187378"></a>

## FAxFImporterModule::CreateFileImporter

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterModule.cpp, строка 27 · prototype

```
IAxFFileImporter * FAxFImporterModule::CreateFileImporter()
```

[Разбор связанной реализации](symbols-0188.md#sym-187387)

<a id="sym-187379"></a>

## FAxFImporterModule::IsLoaded

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterModule.cpp, строка 29 · function

```
bool FAxFImporterModule::IsLoaded()
```

AST · строки 29–32

```
31 Возвращает GetAxFImporter().IsLoaded()
```

<a id="sym-187380"></a>

## FAxFImporterModule::AddContentBrowserContextMenuExtender

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterModule.cpp, строка 36 · prototype

```
void FAxFImporterModule::AddContentBrowserContextMenuExtender()
```

[Разбор связанной реализации](symbols-0188.md#sym-187390)

<a id="sym-187381"></a>

## FAxFImporterModule::RemoveContentBrowserContextMenuExtender

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterModule.cpp, строка 37 · prototype

```
void FAxFImporterModule::RemoveContentBrowserContextMenuExtender()
```

[Разбор связанной реализации](symbols-0188.md#sym-187391)

<a id="sym-187382"></a>

## FAxFImporterModule::OnExtendContentBrowserAssetSelectionMenu

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterModule.cpp, строка 39 · prototype

```
TSharedRef<FExtender> FAxFImporterModule::OnExtendContentBrowserAssetSelectionMenu(const TArray<FAssetData> & SelectedAssets)
```

[Разбор связанной реализации](symbols-0188.md#sym-187393)

<a id="sym-187383"></a>

## FAxFImporterModule::ExecuteReimportMaterials

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterModule.cpp, строка 40 · prototype

```
void FAxFImporterModule::ExecuteReimportMaterials(TArray<FAssetData> AssetData)
```

[Разбор связанной реализации](symbols-0188.md#sym-187395)

<a id="sym-187384"></a>

## FAxFImporterModule::StartupModule

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterModule.cpp, строка 43 · prototype

```
void FAxFImporterModule::StartupModule()
```

[Разбор связанной реализации](symbols-0188.md#sym-187388)

<a id="sym-187385"></a>

## FAxFImporterModule::ShutdownModule

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterModule.cpp, строка 44 · prototype

```
void FAxFImporterModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0188.md#sym-187389)

<a id="sym-187386"></a>

## FAxFImporterModule::GetAxFImporter

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterModule.cpp, строка 55 · function

```
FAxFImporter & FAxFImporterModule::GetAxFImporter()
```

Границы Ctags · строки 55–61

```
58 Если (!AxFImporter)
59   Вызывает AxFImporter.Reset(new FAxFImporter(PluginPath))
60 Возвращает *AxFImporter
```

<a id="sym-187387"></a>

## FAxFImporterModule::CreateFileImporter

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterModule.cpp, строка 63 · function

```
IAxFFileImporter * FAxFImporterModule::CreateFileImporter()
```

AST · строки 63–66

```
65 Возвращает GetAxFImporter().Create()
```

<a id="sym-187388"></a>

## FAxFImporterModule::StartupModule

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterModule.cpp, строка 69 · function

```
void FAxFImporterModule::StartupModule()
```

AST · строки 69–75

```
71 Если (!IsRunningCommandlet())
73   Вызывает AddContentBrowserContextMenuExtender()
```

<a id="sym-187389"></a>

## FAxFImporterModule::ShutdownModule

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterModule.cpp, строка 77 · function

```
void FAxFImporterModule::ShutdownModule()
```

AST · строки 77–85

```
79 Если (!IsRunningCommandlet())
81   Вызывает RemoveContentBrowserContextMenuExtender()
84 Вызывает AxFImporter.Reset()
```

<a id="sym-187390"></a>

## FAxFImporterModule::AddContentBrowserContextMenuExtender

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterModule.cpp, строка 87 · function

```
void FAxFImporterModule::AddContentBrowserContextMenuExtender()
```

AST · строки 87–100

```
89 Ветка препроцессора — #ifdef USE_AXFSDK
90   Если (!IsRunningCommandlet())
92     Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
93     Объявляет — TArray<FContentBrowserMenuExtender_SelectedAssets>& CBMenuExtenderDelegates = ContentBrowserModule.GetAllAssetViewContextMenuExtenders();
95     Вызывает CBMenuExtenderDelegates.Add( FContentBrowserMenuExtender_SelectedAssets::CreateStatic(&FAxFImporterModule::OnExtendContentBrowserAssetSelectionMenu))
97     Записывает в ContentBrowserExtenderDelegateHandle значение CBMenuExtenderDelegates.Last().GetHandle()
```

<a id="sym-187391"></a>

## FAxFImporterModule::RemoveContentBrowserContextMenuExtender

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterModule.cpp, строка 102 · function

```
void FAxFImporterModule::RemoveContentBrowserContextMenuExtender()
```

AST · строки 102–112

```
104 Если (ContentBrowserExtenderDelegateHandle.IsValid() && FModuleManager::Get().IsModuleLoaded("ContentBrowser"))
106   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::GetModuleChecked<FContentBrowserModule>("ContentBrowser");
107   Объявляет — TArray<FContentBrowserMenuExtender_SelectedAssets>& CBMenuExtenderDelegates = ContentBrowserModule.GetAllAssetViewContextMenuExtenders();
108   Вызывает CBMenuExtenderDelegates.RemoveAll([this](const FContentBrowserMenuExtender_SelectedAssets& Delegate) { return Delegate.GetHandle() == ContentBrowserExtenderDelegateHandle; })
```

<a id="sym-187392"></a>

## FAxFImporterModule::RemoveContentBrowserContextMenuExtender::__anoneef2ac380102

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterModule.cpp, строка 108 · function

```
FAxFImporterModule::RemoveContentBrowserContextMenuExtender::__anoneef2ac380102(const FContentBrowserMenuExtender_SelectedAssets& Delegate)
```

Лямбда AST · строки 108–110

```
108 Захват лямбды — [this]
109 Возвращает Delegate.GetHandle() == ContentBrowserExtenderDelegateHandle
```

<a id="sym-187393"></a>

## FAxFImporterModule::OnExtendContentBrowserAssetSelectionMenu

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterModule.cpp, строка 114 · function

```
TSharedRef<FExtender> FAxFImporterModule::OnExtendContentBrowserAssetSelectionMenu(const TArray<FAssetData> & SelectedAssets)
```

AST · строки 114–160

```
116 Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
119 Объявляет — bool bShouldExtendAssetActions = false;
120 Перебор — for (const FAssetData& Asset : SelectedAssets)
122   Если (Asset.AssetClassPath == UMaterial::StaticClass()->GetClassPathName() || Asset.AssetClassPath == UMaterialInstance::StaticClass()->GetClassPathName())
125     Объявляет — UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(Asset.GetAsset());
127     Если (MaterialInterface && MaterialInterface->AssetImportData)
129       Объявляет — const FString FileName(MaterialInterface->AssetImportData->GetFirstFilename());
130       Объявляет — const FString Extension = FPaths::GetExtension(FileName);
131       Если (Extension == TEXT("axf"))
133         Записывает в bShouldExtendAssetActions значение true
134         Выходит из ближайшего цикла или switch — break;
140 Если (bShouldExtendAssetActions)
143   Вызывает Extender->AddMenuExtension( "GetAssetActions", EExtensionHook::After, nullptr, FMenuExtensionDelegate::CreateLambda( [SelectedAssets](FMenuBuilder& MenuBuilder) // { // Add the reimport AxF material sub-menu extender MenuBuilder.AddMenuEntry( NSLOCTEXT("AssetTypeActions_Material", "ObjectContext_ReimportAxFMaterial", "Reimport Material"), NSLOCTEXT("AssetTypeActions_Material", "ObjectContext_ReimportAxFMaterialTooltip", "Reimport the selected material(s)."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.ReimportAsset"), FUIAction(FExecuteAction::CreateStatic(&FAxFImporterModule::ExecuteReimportMaterials, SelectedAssets), FCanExecuteAction())); }))
159 Возвращает Extender
```

<a id="sym-187394"></a>

## FAxFImporterModule::OnExtendContentBrowserAssetSelectionMenu::__anoneef2ac380202

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterModule.cpp, строка 149 · function

```
FAxFImporterModule::OnExtendContentBrowserAssetSelectionMenu::__anoneef2ac380202(FMenuBuilder& MenuBuilder)
```

Лямбда AST · строки 149–156

```
148 Захват лямбды — [SelectedAssets]
151 Вызывает MenuBuilder.AddMenuEntry( NSLOCTEXT("AssetTypeActions_Material", "ObjectContext_ReimportAxFMaterial", "Reimport Material"), NSLOCTEXT("AssetTypeActions_Material", "ObjectContext_ReimportAxFMaterialTooltip", "Reimport the selected material(s)."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ContentBrowser.AssetActions.ReimportAsset"), FUIAction(FExecuteAction::CreateStatic(&FAxFImporterModule::ExecuteReimportMaterials, SelectedAssets), FCanExecuteAction()))
```

<a id="sym-187395"></a>

## FAxFImporterModule::ExecuteReimportMaterials

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterModule.cpp, строка 162 · function

```
void FAxFImporterModule::ExecuteReimportMaterials(TArray<FAssetData> SelectedAssets)
```

AST · строки 162–173

```
164 Перебор — for (const FAssetData& AssetData : SelectedAssets)
166   Если (AssetData.AssetClassPath == UMaterial::StaticClass()->GetClassPathName() || AssetData.AssetClassPath == UMaterialInstance::StaticClass()->GetClassPathName())
168     Объявляет — UObject* AssetToReimport = AssetData.GetAsset();
170     Вызывает FReimportManager::Instance()->Reimport(AssetToReimport, /*bAskForNewFileIfMissing=*/false)
```

<a id="sym-187396"></a>

## IMPLEMENT_MODULE

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterModule.cpp, строка 175 · prototype

```
IMPLEMENT_MODULE(FAxFImporterModule,AxFImporter)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-187397"></a>

## UAxFImporterOptions::UAxFImporterOptions

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/AxFImporterOptions.cpp, строка 5 · function

```
UAxFImporterOptions::UAxFImporterOptions(const FObjectInitializer & ObjectInitializer)
```

AST · строки 5–9

```
6 Инициализирует — : Super(ObjectInitializer)
8 Записывает в MetersPerSceneUnit значение 0.16f
```

<a id="sym-187398"></a>

## SAxFOptionsWindow::Construct

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/UI/AxFOptionsWindow.cpp, строка 18 · function

```
void SAxFOptionsWindow::Construct(const FArguments & InArgs)
```

AST · строки 18–138

```
20 Записывает в ImportOptions значение InArgs._ImportOptions
21 Записывает в Window значение InArgs._WidgetWindow
22 Записывает в bShouldImport значение false
24 Объявляет — TSharedPtr<SBox> DetailsViewBox;
25 Объявляет — TSharedPtr<SInlineEditableTextBlock> FileNameLabel;
26 Объявляет — const FText VersionText(FText::Format(LOCTEXT("AxFOptionWindow_Version", " Version   {0}"), FText::FromString("1.0")));
27 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(0.0f, 10.0f) .AutoHeight() [ SAssignNew(FileNameLabel, SInlineEditableTextBlock) .IsReadOnly(true) .Text(InArgs._FileNameText) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SInlineEditableTextBlock) .IsReadOnly(true) .Text(InArgs._PackagePathText) ] + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SAssignNew(DetailsViewBox, SBox) .MinDesiredHeight(80.0f) .MinDesiredWidth(240.0f) ] + SVerticalBox::Slot() .MaxHeight(50) [ SNew(SUniformGridPanel) .SlotPadding(5) + SUniformGridPanel::Slot(0, 0) .HAlign(HAlign_Left) [ SNew(SUniformGridPanel) .SlotPadding(5) + SUniformGridPanel::Slot(0, 0) .HAlign(HAlign_Left) [ SNew(SInlineEditableTextBlock) .IsReadOnly(true) .Text(VersionText) ] + SUniformGridPanel::Slot(1, 0) .HAlign(HAlign_Left) [ SNew(SBox) .HAlign(HAlign_Right) .VAlign(VAlign_Center) .WidthOverride(16) .HeightOverride(16) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Icons.Help")) .OnMouseButtonDown(this, &SAxFOptionsWindow::OnHelp) ] ] ] + SUniformGridPanel::Slot(1, 0) .HAlign(HAlign_Right) [ SNew(SUniformGridPanel) .SlotPadding(5) + SUniformGridPanel::Slot(0, 0) .HAlign(HAlign_Right) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("AxFOptionWindow_ImportMaterials", "Import")) .ToolTipText(LOCTEXT("AxFOptionWindow_ImportMaterials_ToolTip", "Import the file and add to the current Level")) .OnClicked(this, &SAxFOptionsWindow::OnImport) ] + SUniformGridPanel::Slot(1, 0) .HAlign(HAlign_Right) [ SNew(SButton) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Text(LOCTEXT("AxFOptionWindow_Cancel", "Cancel")) .ToolTipText(LOCTEXT("AxFOptionWindow_Cancel_ToolTip", "Cancel importing this file")) .OnClicked(this, &SAxFOptionsWindow::OnCancel) ] ] ] ]
117 Объявляет — FString Label = InArgs._FilePathText.ToString();
118 Если (InArgs._MaterialCount == 1)
120   Обновляет Label операцией += с TEXT("\none material")
122 Иначе
124   Обновляет Label операцией += с TEXT("\n") + FString::FromInt(InArgs._MaterialCount) + TEXT(" materials")
126 Вызывает FileNameLabel->SetToolTipText(FText::FromString(Label))
129 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
130 Объявляет — FDetailsViewArgs DetailsViewArgs;
131 Записывает в DetailsViewArgs.bAllowSearch значение false
132 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение true
133 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
135 Объявляет — TSharedPtr<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
136 Вызывает DetailsViewBox->SetContent(DetailsView.ToSharedRef())
137 Вызывает DetailsView->SetObject(ImportOptions)
```

<a id="sym-187399"></a>

## SAxFOptionsWindow::OnKeyDown

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/UI/AxFOptionsWindow.cpp, строка 140 · function

```
FReply SAxFOptionsWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 140–148

```
142 Если (InKeyEvent.GetKey() == EKeys::Escape)
144   Возвращает OnCancel()
147 Возвращает FReply::Unhandled()
```

<a id="sym-187400"></a>

## SAxFOptionsWindow::OnImport

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/UI/AxFOptionsWindow.cpp, строка 150 · function

```
FReply SAxFOptionsWindow::OnImport()
```

AST · строки 150–158

```
152 Записывает в bShouldImport значение true
153 Если (Window.IsValid())
155   Вызывает Window.Pin()->RequestDestroyWindow()
157 Возвращает FReply::Handled()
```

<a id="sym-187401"></a>

## SAxFOptionsWindow::OnCancel

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/UI/AxFOptionsWindow.cpp, строка 161 · function

```
FReply SAxFOptionsWindow::OnCancel()
```

AST · строки 161–169

```
163 Записывает в bShouldImport значение false
164 Если (Window.IsValid())
166   Вызывает Window.Pin()->RequestDestroyWindow()
168 Возвращает FReply::Handled()
```

<a id="sym-187402"></a>

## SAxFOptionsWindow::OnHelp

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/UI/AxFOptionsWindow.cpp, строка 171 · function

```
FReply SAxFOptionsWindow::OnHelp(const FGeometry & SenderGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–174

```
173 Возвращает FReply::Handled()
```

<a id="sym-187403"></a>

## SAxFOptionsWindow::SLATE_BEGIN_ARGS

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/UI/AxFOptionsWindow.h, строка 11 · function

```
SAxFOptionsWindow::SLATE_BEGIN_ARGS(SAxFOptionsWindow)
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-187404"></a>

## SAxFOptionsWindow::SLATE_ARGUMENT

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/UI/AxFOptionsWindow.h, строка 13 · prototype

```
SAxFOptionsWindow::SLATE_ARGUMENT(UObject *,ImportOptions)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-187405"></a>

## SAxFOptionsWindow::SLATE_ARGUMENT

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/UI/AxFOptionsWindow.h, строка 14 · prototype

```
SAxFOptionsWindow::SLATE_ARGUMENT(TSharedPtr<SWindow>,WidgetWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-187406"></a>

## SAxFOptionsWindow::SLATE_ARGUMENT

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/UI/AxFOptionsWindow.h, строка 15 · prototype

```
SAxFOptionsWindow::SLATE_ARGUMENT(FText,FileNameText)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-187407"></a>

## SAxFOptionsWindow::SLATE_ARGUMENT

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/UI/AxFOptionsWindow.h, строка 16 · prototype

```
SAxFOptionsWindow::SLATE_ARGUMENT(FText,FilePathText)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-187408"></a>

## SAxFOptionsWindow::SLATE_ARGUMENT

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/UI/AxFOptionsWindow.h, строка 17 · prototype

```
SAxFOptionsWindow::SLATE_ARGUMENT(FText,PackagePathText)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-187409"></a>

## SAxFOptionsWindow::SLATE_ARGUMENT

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/UI/AxFOptionsWindow.h, строка 18 · prototype

```
SAxFOptionsWindow::SLATE_ARGUMENT(int,MaterialCount)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-187410"></a>

## SAxFOptionsWindow::SLATE_END_ARGS

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/UI/AxFOptionsWindow.h, строка 19 · prototype

```
SAxFOptionsWindow::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-187411"></a>

## SAxFOptionsWindow::Construct

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/UI/AxFOptionsWindow.h, строка 22 · prototype

```
void SAxFOptionsWindow::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0188.md#sym-187398)

<a id="sym-187412"></a>

## SAxFOptionsWindow::SupportsKeyboardFocus

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/UI/AxFOptionsWindow.h, строка 24 · function

```
bool SAxFOptionsWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–27

```
26 Возвращает true
```

<a id="sym-187413"></a>

## SAxFOptionsWindow::OnKeyDown

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/UI/AxFOptionsWindow.h, строка 28 · prototype

```
FReply SAxFOptionsWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0188.md#sym-187399)

<a id="sym-187414"></a>

## SAxFOptionsWindow::ShouldImport

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/UI/AxFOptionsWindow.h, строка 30 · prototype

```
bool SAxFOptionsWindow::ShouldImport() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187418)

<a id="sym-187415"></a>

## SAxFOptionsWindow::OnImport

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/UI/AxFOptionsWindow.h, строка 33 · prototype

```
FReply SAxFOptionsWindow::OnImport()
```

[Разбор связанной реализации](symbols-0188.md#sym-187400)

<a id="sym-187416"></a>

## SAxFOptionsWindow::OnCancel

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/UI/AxFOptionsWindow.h, строка 34 · prototype

```
FReply SAxFOptionsWindow::OnCancel()
```

[Разбор связанной реализации](symbols-0188.md#sym-187401)

<a id="sym-187417"></a>

## SAxFOptionsWindow::OnHelp

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/UI/AxFOptionsWindow.h, строка 35 · prototype

```
FReply SAxFOptionsWindow::OnHelp(const FGeometry & SenderGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0188.md#sym-187402)

<a id="sym-187418"></a>

## SAxFOptionsWindow::ShouldImport

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/UI/AxFOptionsWindow.h, строка 43 · function

```
bool SAxFOptionsWindow::ShouldImport() const
```

AST · строки 43–46

```
45 Возвращает bShouldImport
```

<a id="sym-187419"></a>

## DEFINE_LOG_CATEGORY

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/common/Logging.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogAxFImporter)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-187420"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Private/common/Logging.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAxFImporter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-187421"></a>

## IAxFImporterModule::GetAxFImporter

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Public/AxFImporterModule.h, строка 16 · prototype

```
FAxFImporter & IAxFImporterModule::GetAxFImporter()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187422"></a>

## IAxFImporterModule::CreateFileImporter

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Public/AxFImporterModule.h, строка 18 · prototype

```
IAxFFileImporter * IAxFImporterModule::CreateFileImporter()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187423"></a>

## IAxFImporterModule::IsLoaded

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Public/AxFImporterModule.h, строка 20 · prototype

```
bool IAxFImporterModule::IsLoaded()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-187424"></a>

## IAxFImporterModule::Get

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Public/AxFImporterModule.h, строка 22 · prototype

```
IAxFImporterModule & IAxFImporterModule::Get()
```

[Разбор связанной реализации](symbols-0188.md#sym-187427)

<a id="sym-187425"></a>

## IAxFImporterModule::IsAvailable

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Public/AxFImporterModule.h, строка 29 · prototype

```
bool IAxFImporterModule::IsAvailable()
```

[Разбор связанной реализации](symbols-0188.md#sym-187426)

Комментарий исходника

```
Checks to see if this module is loaded and ready.  It is only valid to call Get() if IsAvailable() returns true.

@return True if the module is loaded and ready to use
```

<a id="sym-187426"></a>

## IAxFImporterModule::IsAvailable

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Public/AxFImporterModule.h, строка 33 · function

```
bool IAxFImporterModule::IsAvailable()
```

AST · строки 33–36

```
35 Возвращает FModuleManager::Get().IsModuleLoaded(ModuleName)
```

<a id="sym-187427"></a>

## IAxFImporterModule::Get

Plugins/Enterprise/AxFImporter/Source/AxFImporter/Public/AxFImporterModule.h, строка 38 · function

```
IAxFImporterModule & IAxFImporterModule::Get()
```

Границы Ctags · строки 38–41

```
40 Возвращает FModuleManager::LoadModuleChecked<IAxFImporterModule>(ModuleName)
```

<a id="sym-187428"></a>

## UK2Node_DataprepActionCore::CreateDataprepActionAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Blueprint/K2Node_DataprepActionCore.cpp, строка 8 · function

```
void UK2Node_DataprepActionCore::CreateDataprepActionAsset()
```

AST · строки 8–15

```
10 Если ( !DataprepActionAsset )
12   Записывает в DataprepActionAsset значение NewObject<UDataprepActionAsset>( this, UDataprepActionAsset::StaticClass(), NAME_None, RF_Transactional )
13   Вызывает DataprepActionAsset->SetLabel( *GetNodeTitle(ENodeTitleType::EditableTitle).ToString() )
```

<a id="sym-187429"></a>

## UK2Node_DataprepActionCore::DuplicateExistingDataprepActionAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Blueprint/K2Node_DataprepActionCore.cpp, строка 17 · function

```
void UK2Node_DataprepActionCore::DuplicateExistingDataprepActionAsset(const UDataprepActionAsset & DataprepAsset)
```

AST · строки 17–25

```
19 Если ( !DataprepActionAsset )
21   Записывает в DataprepActionAsset значение DuplicateObject<UDataprepActionAsset>( &DataprepAsset, this, NAME_None )
22   Вызывает DataprepActionAsset->SetFlags( RF_Transactional )
23   Вызывает DataprepActionAsset->SetLabel(*GetNodeTitle(ENodeTitleType::EditableTitle).ToString())
```

<a id="sym-187430"></a>

## UK2Node_DataprepProducer::AllocateDefaultPins

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Blueprint/K2Node_DataprepProducer.cpp, строка 9 · function

```
void UK2Node_DataprepProducer::AllocateDefaultPins()
```

AST · строки 9–14

```
12 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Then)
13 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-187431"></a>

## UK2Node_DataprepProducer::GetNodeTitle

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Blueprint/K2Node_DataprepProducer.cpp, строка 16 · function

```
FText UK2Node_DataprepProducer::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат NSLOCTEXT с аргументами "UK2Node_DataprepProducer", "NodeTitle", "Start". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает NSLOCTEXT("UK2Node_DataprepProducer", "NodeTitle", "Start")
```

<a id="sym-187432"></a>

## UK2Node_DataprepProducer::GetTooltipText

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Blueprint/K2Node_DataprepProducer.cpp, строка 21 · function

```
FText UK2Node_DataprepProducer::GetTooltipText() const
```

Возвращает результат NSLOCTEXT с аргументами "UK2Node_DataprepProducer", "NodeTooltip", "Hold onto all the action assets associated to a Blueprint based Dataprep asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает NSLOCTEXT("UK2Node_DataprepProducer", "NodeTooltip", "Hold onto all the action assets associated to a Blueprint based Dataprep asset")
```

<a id="sym-187433"></a>

## UK2Node_DataprepProducer::CreateVisualWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Blueprint/K2Node_DataprepProducer.cpp, строка 27 · function

```
TSharedPtr<SGraphNode> UK2Node_DataprepProducer::CreateVisualWidget()
```

AST с фрагментами · строки 27–53

```
29 Операция — typedef TTuple< UClass*, FText, FText > DataprepProducerDescription;
31 Операция — class SGraphNodeDataprepProducer : public SGraphNode { public: SLATE_BEGIN_ARGS(SGraphNodeDataprepProducer){} SLATE_END_ARGS() SGraphNodeDataprepProducer() { } ~SGraphNodeDataprepProducer() { } void Construct(const FArguments& InArgs, UK2Node_DataprepProducer* InNode) { GraphNode = InNode; UpdateGraphNode(); } }
52 Возвращает SNew(SGraphNodeDataprepProducer, this)
```

<a id="sym-187434"></a>

## UK2Node_DataprepProducer::CreateVisualWidget::SGraphNodeDataprepProducer::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Blueprint/K2Node_DataprepProducer.cpp, строка 34 · function

```
UK2Node_DataprepProducer::CreateVisualWidget::SGraphNodeDataprepProducer::SLATE_BEGIN_ARGS(SGraphNodeDataprepProducer)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-187435"></a>

## UK2Node_DataprepProducer::CreateVisualWidget::SGraphNodeDataprepProducer::SGraphNodeDataprepProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Blueprint/K2Node_DataprepProducer.cpp, строка 37 · function

```
SLATE_END_ARGS () UK2Node_DataprepProducer::CreateVisualWidget::SGraphNodeDataprepProducer::SGraphNodeDataprepProducer()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-187436"></a>

## UK2Node_DataprepProducer::CreateVisualWidget::SGraphNodeDataprepProducer::~SGraphNodeDataprepProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Blueprint/K2Node_DataprepProducer.cpp, строка 41 · function

```
UK2Node_DataprepProducer::CreateVisualWidget::SGraphNodeDataprepProducer::~SGraphNodeDataprepProducer()
```

AST · строки 41–43

```
42 Пустое тело функции.
```

<a id="sym-187437"></a>

## UK2Node_DataprepProducer::CreateVisualWidget::SGraphNodeDataprepProducer::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Blueprint/K2Node_DataprepProducer.cpp, строка 45 · function

```
void UK2Node_DataprepProducer::CreateVisualWidget::SGraphNodeDataprepProducer::Construct(const FArguments & InArgs,UK2Node_DataprepProducer * InNode)
```

AST · строки 45–49

```
47 Записывает в GraphNode значение InNode
48 Вызывает UpdateGraphNode()
```

<a id="sym-187438"></a>

## UK2Node_DataprepProducer::AllocateDefaultPins

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Blueprint/K2Node_DataprepProducer.h, строка 19 · prototype

```
void UK2Node_DataprepProducer::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0188.md#sym-187430)

Комментарий исходника

```
~ Begin UEdGraphNode Interface
```

<a id="sym-187439"></a>

## UK2Node_DataprepProducer::CreateVisualWidget

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Blueprint/K2Node_DataprepProducer.h, строка 21 · prototype

```
TSharedPtr<SGraphNode> UK2Node_DataprepProducer::CreateVisualWidget()
```

[Разбор связанной реализации](symbols-0188.md#sym-187433)

<a id="sym-187440"></a>

## UK2Node_DataprepProducer::GetNodeTitle

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Blueprint/K2Node_DataprepProducer.h, строка 23 · prototype

```
FText UK2Node_DataprepProducer::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187431)

<a id="sym-187441"></a>

## UK2Node_DataprepProducer::GetTooltipText

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Blueprint/K2Node_DataprepProducer.h, строка 24 · prototype

```
FText UK2Node_DataprepProducer::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187432)

<a id="sym-187442"></a>

## UK2Node_DataprepProducer::CanDuplicateNode

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Blueprint/K2Node_DataprepProducer.h, строка 25 · function

```
bool UK2Node_DataprepProducer::CanDuplicateNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 25–25

```
25 Возвращает false
```

<a id="sym-187443"></a>

## UK2Node_DataprepProducer::CanUserDeleteNode

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Blueprint/K2Node_DataprepProducer.h, строка 26 · function

```
bool UK2Node_DataprepProducer::CanUserDeleteNode() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-187444"></a>

## UK2Node_DataprepProducer::IsNodePure

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Blueprint/K2Node_DataprepProducer.h, строка 30 · function

```
bool UK2Node_DataprepProducer::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-187445"></a>

## UDataprepActionStep::PostLoad

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 26 · function

```
void UDataprepActionStep::PostLoad()
```

AST · строки 26–43

```
28 Вызывает Super::PostLoad()
30 Если ( Operation_DEPRECATED )
32   Записывает в StepObject значение Operation_DEPRECATED
33   Записывает в PathOfStepObjectClass значение StepObject->GetClass()
34   Записывает в Operation_DEPRECATED значение nullptr
37 Если ( Filter_DEPRECATED )
39   Записывает в StepObject значение Filter_DEPRECATED
40   Записывает в PathOfStepObjectClass значение StepObject->GetClass()
41   Записывает в Filter_DEPRECATED значение nullptr
```

<a id="sym-187446"></a>

## UDataprepActionAsset::UDataprepActionAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 45 · function

```
UDataprepActionAsset::UDataprepActionAsset()
```

AST · строки 45–65

```
46 Инициализирует — : ContextPtr( nullptr ) , Label(TEXT("New Action"))
49 Записывает в bExecutionInterrupted значение false
50 Записывает в bIsEnabled значение true
52 Если (!HasAnyFlags(RF_ClassDefaultObject))
54   Записывает в OperationContext значение MakeShareable( new FDataprepOperationContext() )
56   Записывает в OperationContext->Context значение MakeShareable( new FDataprepContext() )
58   Записывает в OperationContext->AddAssetDelegate значение FDataprepAddAsset::CreateUObject( this, &UDataprepActionAsset::OnAddAsset )
59   Записывает в OperationContext->CreateAssetDelegate значение FDataprepCreateAsset::CreateUObject( this, &UDataprepActionAsset::OnCreateAsset )
60   Записывает в OperationContext->CreateActorDelegate значение FDataprepCreateActor::CreateUObject( this, &UDataprepActionAsset::OnCreateActor )
61   Записывает в OperationContext->RemoveObjectDelegate значение FDataprepRemoveObject::CreateUObject( this, &UDataprepActionAsset::OnRemoveObject )
62   Записывает в OperationContext->DeleteObjectsDelegate значение FDataprepDeleteObjects::CreateUObject( this, &UDataprepActionAsset::OnDeleteObjects )
63   Записывает в OperationContext->AssetsModifiedDelegate значение FDataprepAssetsModified::CreateUObject( this, &UDataprepActionAsset::OnAssetsModified )
```

<a id="sym-187447"></a>

## UDataprepActionAsset::~UDataprepActionAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 67 · function

```
UDataprepActionAsset::~UDataprepActionAsset()
```

Передаёт управление FEditorDelegates::OnAssetsDeleted.Remove с аргументами  OnAssetDeletedHandle . Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает FEditorDelegates::OnAssetsDeleted.Remove( OnAssetDeletedHandle )
```

<a id="sym-187448"></a>

## UDataprepActionAsset::PostTransacted

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 72 · function

```
void UDataprepActionAsset::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 72–83

```
74 Вызывает Super::PostTransacted(TransactionEvent)
76 Если (TransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
78   Если (TransactionEvent.GetChangedProperties().Contains(TEXT("Steps")))
80     Вызывает OnStepsOrderChanged.Broadcast()
```

<a id="sym-187449"></a>

## UDataprepActionAsset::Execute

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 85 · function

```
void UDataprepActionAsset::Execute(const TArray<UObject * > & InObjects)
```

AST · строки 85–140

```
87 Записывает в ContextPtr значение MakeShareable( new FDataprepActionContext() )
89 Перебор — for(UObject* Object : InObjects)
91   Если (Object && FDataprepCoreUtils::IsAsset(Object))
93     Вызывает ContextPtr->Assets.Add(Object)
98 Записывает в OperationContext->Context->Objects значение InObjects
101 Перебор — for ( UDataprepActionStep* Step : Steps )
103   Если ( Step && Step->bIsEnabled )
105     Объявляет — UDataprepParameterizableObject* StepObject = Step->GetStepObject();
106     Объявляет — UClass* StepType = FDataprepCoreUtils::GetTypeOfActionStep( StepObject );
107     Если ( StepType == UDataprepOperation::StaticClass() )
109       Объявляет — UDataprepOperation* Operation = static_cast<UDataprepOperation*>( StepObject );
110       Вызывает Operation->Execute( OperationContext->Context->Objects )
112     Иначе
112       Если ( StepType == UDataprepFilter::StaticClass() )
114         Объявляет — UDataprepFilter* Filter = static_cast<UDataprepFilter*>( StepObject );
116         Объявляет — TArray<TObjectPtr<UObject>>& Objects = OperationContext->Context->Objects;
117         Записывает в OperationContext->Context->Objects значение Filter->FilterObjects( TArrayView<TObjectPtr<UObject>>( Objects.GetData(), Objects.Num() ) )
119       Иначе
119         Если ( StepType == UDataprepFilterNoFetcher::StaticClass() )
121           Объявляет — UDataprepFilterNoFetcher* Filter = static_cast<UDataprepFilterNoFetcher*>( StepObject );
123           Объявляет — TArray<TObjectPtr<UObject>>& Objects = OperationContext->Context->Objects;
124           Записывает в OperationContext->Context->Objects значение Filter->FilterObjects( TArrayView<TObjectPtr<UObject>>( Objects.GetData(), Objects.Num() ) )
126         Иначе
126           Если ( StepType == UDataprepSelectionTransform::StaticClass() )
128             Объявляет — UDataprepSelectionTransform* SelectionTransform = static_cast<UDataprepSelectionTransform*>(StepObject);
129             Объявляет — TArray<UObject*> TransformResult;
130             Вызывает SelectionTransform->Execute(OperationContext->Context->Objects, TransformResult)
131             Записывает в OperationContext->Context->Objects значение TransformResult
137 Вызывает OperationContext->Context->Objects.Reset()
139 Вызывает ContextPtr.Reset()
```

<a id="sym-187450"></a>

## UDataprepActionAsset::AddOperation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 142 · function

```
int32 UDataprepActionAsset::AddOperation(const TSubclassOf<UDataprepOperation> & OperationClass)
```

Возвращает результат AddStep с аргументами  OperationClass . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает AddStep( OperationClass )
```

<a id="sym-187451"></a>

## UDataprepActionAsset::AddFilterWithAFetcher

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 147 · function

```
int32 UDataprepActionAsset::AddFilterWithAFetcher(const TSubclassOf<UDataprepFilter> & InFilterClass,const TSubclassOf<UDataprepFetcher> & InFetcherClass)
```

Возвращает результат AddStep с аргументами  InFetcherClass . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает AddStep( InFetcherClass )
```

<a id="sym-187452"></a>

## UDataprepActionAsset::AddStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 152 · function

```
int32 UDataprepActionAsset::AddStep(TSubclassOf<UDataprepParameterizableObject> StepType)
```

AST с фрагментами · строки 152–221

```
154 Объявляет — FText ErrorMessage;
155 Объявляет — UClass* ValidRootClass = nullptr;
157 Если ( FDataprepCoreUtils::IsClassValidForStepCreation( StepType, ValidRootClass, ErrorMessage ) )
159   Если ( ValidRootClass == UDataprepOperation::StaticClass() )
161     Вызывает Modify()
162     Объявляет — UDataprepActionStep* ActionStep = NewObject< UDataprepActionStep >(this, UDataprepActionStep::StaticClass(), NAME_None, RF_Transactional);
163     Записывает в ActionStep->StepObject значение NewObject< UDataprepOperation >(ActionStep, StepType.Get(), NAME_None, RF_Transactional)
164     Записывает в ActionStep->PathOfStepObjectClass значение ActionStep->StepObject->GetClass()
165     Записывает в ActionStep->bIsEnabled значение true
166     Вызывает Steps.Add(ActionStep)
167     Вызывает OnStepsOrderChanged.Broadcast()
168     Возвращает Steps.Num() - 1
170   Если ( ValidRootClass == UDataprepSelectionTransform::StaticClass() )
172     Вызывает Modify()
173     Объявляет — UDataprepActionStep* ActionStep = NewObject< UDataprepActionStep >(this, UDataprepActionStep::StaticClass(), NAME_None, RF_Transactional);
174     Записывает в ActionStep->StepObject значение NewObject< UDataprepSelectionTransform >(ActionStep, StepType.Get(), NAME_None, RF_Transactional)
175     Записывает в ActionStep->PathOfStepObjectClass значение ActionStep->StepObject->GetClass()
176     Записывает в ActionStep->bIsEnabled значение true
177     Вызывает Steps.Add(ActionStep)
178     Вызывает OnStepsOrderChanged.Broadcast()
179     Возвращает Steps.Num() - 1
181   Иначе
181     Если ( ValidRootClass == UDataprepFetcher::StaticClass() )
183       Если ( UClass* FilterClass = UDataprepFilter::GetFilterTypeForFetcherType( StepType.Get() ) )
185         Вызывает Modify()
186         Объявляет — UDataprepActionStep* ActionStep = NewObject< UDataprepActionStep >( this, UDataprepActionStep::StaticClass(), NAME_None, RF_Transactional );
187         Объявляет — UDataprepFilter* Filter = NewObject< UDataprepFilter >( ActionStep, FilterClass, NAME_None, RF_Transactional );
188         Вызывает Filter->SetFetcher( StepType.Get() )
189         Записывает в ActionStep->StepObject значение Filter
190         Записывает в ActionStep->PathOfStepObjectClass значение ActionStep->StepObject->GetClass()
191         Записывает в ActionStep->bIsEnabled значение true
192         Вызывает Steps.Add( ActionStep )
193         Вызывает OnStepsOrderChanged.Broadcast()
194         Возвращает Steps.Num() - 1
196       Иначе
198         Вызывает UE_LOGF(LogDataprepCore, Error, "The fetcher type (%ls) is not used by a filter.", *StepType->GetPathName() )
201     Иначе
201       Если ( ValidRootClass == UDataprepFilterNoFetcher::StaticClass() )
203         Вызывает Modify()
204         Объявляет — UDataprepActionStep* ActionStep = NewObject< UDataprepActionStep >( this, UDataprepActionStep::StaticClass(), NAME_None, RF_Transactional );
205         Объявляет — UDataprepFilterNoFetcher* Filter = NewObject< UDataprepFilterNoFetcher >( ActionStep, StepType.Get(), NAME_None, RF_Transactional );
206         Записывает в ActionStep->StepObject значение Filter
207         Записывает в ActionStep->PathOfStepObjectClass значение ActionStep->StepObject->GetClass()
208         Записывает в ActionStep->bIsEnabled значение true
209         Вызывает Steps.Add( ActionStep )
210         Вызывает OnStepsOrderChanged.Broadcast()
211         Возвращает Steps.Num() - 1
215   Вызывает check( false )
218 Вызывает UE_LOGF( LogDataprepCore, Error, "%ls", *(ErrorMessage.ToString()) )
220 Возвращает INDEX_NONE
```

<a id="sym-187453"></a>

## UDataprepActionAsset::DuplicateStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 223 · function

```
UDataprepActionStep * UDataprepActionAsset::DuplicateStep(const UDataprepActionStep * InActionStep)
```

AST · строки 223–242

```
225 Объявляет — UDataprepActionStep* NewActionStep = DuplicateObject<UDataprepActionStep>( InActionStep, this );
227 Объявляет — UDataprepAsset* DataprepAsset = FDataprepCoreUtils::GetDataprepAssetOfObject(this);
228 Вызывает check(DataprepAsset)
230 Записывает в NewActionStep->StepObject значение DuplicateObject<UDataprepParameterizableObject>(InActionStep->GetStepObject(), NewActionStep)
231 Записывает в NewActionStep->PathOfStepObjectClass значение NewActionStep->StepObject->GetClass()
233 Если (const UDataprepParameterizableObject* OriginalObject = InActionStep->GetStepObject())
235   Если (UDataprepParameterization* Parameterization = DataprepAsset->GetDataprepParameterization())
237     Вызывает Parameterization->DuplicateObjectParamaterization(InActionStep->GetStepObject(), NewActionStep->GetStepObject())
241 Возвращает NewActionStep
```

<a id="sym-187454"></a>

## UDataprepActionAsset::AddStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 244 · function

```
int32 UDataprepActionAsset::AddStep(const UDataprepActionStep * InActionStep)
```

AST · строки 244–260

```
246 Если ( InActionStep )
248   Вызывает Modify()
249   Объявляет — UDataprepActionStep* ActionStep = DuplicateStep(InActionStep);
250   Вызывает ActionStep->SetFlags(EObjectFlags::RF_Transactional)
251   Вызывает Steps.Add( ActionStep )
252   Вызывает OnStepsOrderChanged.Broadcast()
253   Возвращает Steps.Num() - 1
256 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepActionAsset::AddStep: The action step is invalid" )
257 Вызывает ensure(false)
259 Возвращает INDEX_NONE
```

<a id="sym-187455"></a>

## UDataprepActionAsset::AddSteps

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 262 · function

```
int32 UDataprepActionAsset::AddSteps(const TArray<const UDataprepActionStep * > & InActionSteps)
```

AST · строки 262–288

```
264 Если ( InActionSteps.Num() > 0 && InActionSteps[0] != nullptr )
266   Вызывает Modify()
268   Вызывает Steps.Reserve(Steps.Num() + InActionSteps.Num())
270   Перебор — for(const UDataprepActionStep* InActionStep : InActionSteps)
272     Если (InActionStep)
274       Объявляет — UDataprepActionStep* ActionStep = DuplicateStep( InActionStep );
275       Вызывает ActionStep->SetFlags(EObjectFlags::RF_Transactional)
276       Вызывает Steps.Add( ActionStep )
280   Вызывает OnStepsOrderChanged.Broadcast()
281   Возвращает Steps.Num() - 1
284 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepActionAsset::AddSteps: The array is empty or the action steps are invalid" )
285 Вызывает ensure(false)
287 Возвращает INDEX_NONE
```

<a id="sym-187456"></a>

## UDataprepActionAsset::AddStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 290 · function

```
int32 UDataprepActionAsset::AddStep(const UDataprepParameterizableObject * StepObject)
```

AST · строки 290–314

```
292 Если (!StepObject)
294   Вызывает UE_LOGF(LogDataprepCore, Error, "UDataprepActionAsset::AddStep: The Step Object is null")
296 Иначе
296   Если (FDataprepCoreUtils::GetTypeOfActionStep(StepObject))
298     Вызывает Modify()
299     Объявляет — UDataprepActionStep* ActionStep = NewObject< UDataprepActionStep >(this, UDataprepActionStep::StaticClass(), NAME_None, RF_Transactional);
300     Записывает в ActionStep->StepObject значение DuplicateObject<UDataprepParameterizableObject>(StepObject, ActionStep)
301     Записывает в ActionStep->PathOfStepObjectClass значение ActionStep->StepObject->GetClass()
302     Записывает в ActionStep->bIsEnabled значение true
303     Вызывает Steps.Add(ActionStep)
304     Вызывает OnStepsOrderChanged.Broadcast()
305     Возвращает Steps.Num() - 1
307   Иначе
309     Вызывает UE_LOGF(LogDataprepCore, Error, "UDataprepActionAsset::AddStep: The Step Object is invalid")
313 Возвращает INDEX_NONE
```

<a id="sym-187457"></a>

## UDataprepActionAsset::InsertStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 316 · function

```
bool UDataprepActionAsset::InsertStep(const UDataprepActionStep * InActionStep,int32 Index)
```

AST · строки 316–339

```
318 Если ( !Steps.IsValidIndex( Index ) )
320   Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepActionAsset::InsertStep: The Index is out of range" )
321   Вызывает ensure( false )
322   Возвращает false
325 Если ( InActionStep )
327   Вызывает Modify()
328   Объявляет — UDataprepActionStep* ActionStep = DuplicateStep( InActionStep );
329   Вызывает ActionStep->SetFlags(EObjectFlags::RF_Transactional)
330   Вызывает Steps.Insert( ActionStep, Index )
331   Вызывает OnStepsOrderChanged.Broadcast()
332   Возвращает true
335 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepActionAsset::InsertStep: The action step is invalid" )
336 Вызывает ensure(false)
338 Возвращает false
```

<a id="sym-187458"></a>

## UDataprepActionAsset::InsertSteps

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 341 · function

```
bool UDataprepActionAsset::InsertSteps(const TArray<const UDataprepActionStep * > & InActionSteps,int32 Index)
```

AST · строки 341–374

```
343 Если ( !Steps.IsValidIndex( Index ) )
345   Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepActionAsset::InsertSteps: The Index is out of range" )
346   Вызывает ensure( false )
347   Возвращает false
350 Если ( InActionSteps.Num() > 0 && InActionSteps[0] != nullptr )
352   Вызывает Modify()
354   Вызывает Steps.Reserve(Steps.Num() + InActionSteps.Num())
356   Перебор — for(const UDataprepActionStep* InActionStep : InActionSteps)
358     Если (InActionStep)
360       Объявляет — UDataprepActionStep* ActionStep = DuplicateStep( InActionStep );
361       Вызывает ActionStep->SetFlags(EObjectFlags::RF_Transactional)
362       Вызывает Steps.Insert( ActionStep, Index )
366   Вызывает OnStepsOrderChanged.Broadcast()
367   Возвращает true
370 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepActionAsset::InsertSteps: The array is empty or the action steps are invalid" )
371 Вызывает ensure(false)
373 Возвращает false
```

<a id="sym-187459"></a>

## UDataprepActionAsset::GetStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 376 · function

```
TWeakObjectPtr<UDataprepActionStep> UDataprepActionAsset::GetStep(int32 Index)
```

AST · строки 376–380

```
379 Возвращает static_cast< const UDataprepActionAsset* >( this )->GetStep( Index )
```

<a id="sym-187460"></a>

## UDataprepActionAsset::GetStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 382 · function

```
const TWeakObjectPtr<UDataprepActionStep> UDataprepActionAsset::GetStep(int32 Index) const
```

AST · строки 382–391

```
384 Если ( Steps.IsValidIndex( Index ) )
386   Возвращает Steps[ Index ]
389 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepActionAsset::GetStep: The Index is out of range" )
390 Возвращает nullptr
```

<a id="sym-187461"></a>

## UDataprepActionAsset::GetStepsCount

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 393 · function

```
int32 UDataprepActionAsset::GetStepsCount() const
```

Возвращает результат Steps.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–396

```
395 Возвращает Steps.Num()
```

<a id="sym-187462"></a>

## UDataprepActionAsset::IsStepEnabled

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 398 · function

```
bool UDataprepActionAsset::IsStepEnabled(int32 Index) const
```

AST · строки 398–408

```
400 Если (Steps.IsValidIndex(Index))
402   Возвращает Steps[Index]->bIsEnabled
405 Вызывает ensure( false )
406 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepActionAsset::IsStepEnabled: The Index is out of range" )
407 Возвращает false
```

<a id="sym-187463"></a>

## UDataprepActionAsset::EnableStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 410 · function

```
void UDataprepActionAsset::EnableStep(int32 Index,bool bEnable)
```

AST · строки 410–422

```
412 Если (Steps.IsValidIndex(Index))
414   Вызывает Modify()
415   Записывает в Steps[Index]->bIsEnabled значение bEnable
417 Иначе
419   Вызывает ensure( false )
420   Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepActionAsset::EnableStep: The Index is out of range" )
```

<a id="sym-187464"></a>

## UDataprepActionAsset::MoveStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 424 · function

```
bool UDataprepActionAsset::MoveStep(int32 StepIndex,int32 DestinationIndex)
```

AST · строки 424–451

```
426 Если ( Steps.IsValidIndex( StepIndex ) && Steps.IsValidIndex( DestinationIndex ) )
428   Вызывает Modify()
431 Если ( DataprepCorePrivateUtils::MoveArrayElement( Steps, StepIndex, DestinationIndex ) )
433   Вызывает OnStepsOrderChanged.Broadcast()
434   Возвращает true
437 Если ( !Steps.IsValidIndex( StepIndex ) )
439   Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepActionAsset::MoveStep: The Step Index is out of range" )
441 Если ( !Steps.IsValidIndex( DestinationIndex ) )
443   Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepActionAsset::MoveStep: The Destination Index is out of range" )
445 Если ( StepIndex == DestinationIndex )
447   Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepActionAsset::MoveStep: a Step shouldn't be move at the location it currently is" )
450 Возвращает false
```

<a id="sym-187465"></a>

## UDataprepActionAsset::SwapSteps

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 453 · function

```
bool UDataprepActionAsset::SwapSteps(int32 FirstIndex,int32 SecondIndex)
```

AST · строки 453–480

```
455 Если ( Steps.IsValidIndex( FirstIndex ) && Steps.IsValidIndex( SecondIndex ) )
457   Вызывает Modify()
459   Объявляет — UDataprepActionStep* FirstStep = Steps[FirstIndex];
460   Записывает в Steps[FirstIndex] значение Steps[SecondIndex]
461   Записывает в Steps[SecondIndex] значение FirstStep
462   Вызывает OnStepsOrderChanged.Broadcast()
463   Возвращает true
466 Если ( !Steps.IsValidIndex( FirstIndex ) )
468   Вызывает UE_LOGF(LogDataprepCore, Error, "UDataprepActionAsset::SwapStep: The First Index is out of range")
470 Если ( !Steps.IsValidIndex( SecondIndex ) )
472   Вызывает UE_LOGF(LogDataprepCore, Error, "UDataprepActionAsset::SwapStep: The Second Index is out of range")
474 Если ( FirstIndex == SecondIndex )
476   Вызывает UE_LOGF(LogDataprepCore, Error, "UDataprepActionAsset::SwapStep: a Step shouldn't be swapped with itself")
479 Возвращает false
```

<a id="sym-187466"></a>

## UDataprepActionAsset::RemoveStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 482 · function

```
bool UDataprepActionAsset::RemoveStep(int32 Index,bool bDiscardParametrization)
```

AST · строки 482–491

```
484 Если ( Steps.IsValidIndex( Index ) )
486   Возвращает RemoveSteps({ Index }, bDiscardParametrization)
489 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepActionAsset::RemoveStep: The Index is out of range" )
490 Возвращает false
```

<a id="sym-187467"></a>

## UDataprepActionAsset::RemoveSteps

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 493 · function

```
bool UDataprepActionAsset::RemoveSteps(const TArray<int32> & Indices,bool bDiscardParametrization)
```

AST · строки 493–551

```
495 Если (Indices.Num() == 0)
497   Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepActionAsset::RemoveSteps: Empty array" )
498   Возвращает false
501 Объявляет — bool bSuccesfulRemoval = false;
503 Вызывает Modify()
506 Объявляет — TArray<int32> SortedIndices( Indices );
507 Вызывает SortedIndices.Sort( []( int32 Idx0, int32 Idx1 ) -> bool { return Idx0 > Idx1; })
512 Перебор — for(int32 Index : SortedIndices)
514   Если ( Steps.IsValidIndex( Index ) )
516     Записывает в bSuccesfulRemoval значение true
518     Если ( bDiscardParametrization )
520       Если ( UDataprepAsset* DataprepAsset = FDataprepCoreUtils::GetDataprepAssetOfObject( this ) )
522         Объявляет — TArray< UObject* > Objects;
523         Вызывает GetObjectsWithOuter( Steps[Index], Objects )
524         Объявляет — TArray< UDataprepParameterizableObject* > ParameterizableObjects;
525         Вызывает ParameterizableObjects.Reserve( Objects.Num() )
526         Перебор — for ( UObject* Object : Objects )
528           Если (UDataprepParameterizableObject* ParameterizableObject = Cast<UDataprepParameterizableObject>( Object ) )
530             Вызывает ParameterizableObjects.Add( ParameterizableObject )
534         Вызывает UDataprepAsset::FRestrictedToActionAsset::NotifyAssetOfTheRemovalOfSteps( *DataprepAsset, MakeArrayView<UDataprepParameterizableObject*>( ParameterizableObjects.GetData(), ParameterizableObjects.Num() ) )
538     Вызывает OnStepsAboutToBeRemoved.Broadcast( Steps[Index]->GetStepObject() )
539     Вызывает Steps.RemoveAt( Index )
543 Если (bSuccesfulRemoval)
545   Вызывает OnStepsOrderChanged.Broadcast()
546   Возвращает true
549 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepActionAsset::RemoveSteps: Invalid array of step indices" )
550 Возвращает false
```

<a id="sym-187468"></a>

## UDataprepActionAsset::RemoveSteps::__anone0431f200102

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 508 · function

```
bool UDataprepActionAsset::RemoveSteps::__anone0431f200102( int32 Idx0, int32 Idx1 )
```

Лямбда AST · строки 508–510

```
507 Захват лямбды — []
509 Возвращает Idx0 > Idx1
```

<a id="sym-187469"></a>

## UDataprepActionAsset::GetOnStepsOrderChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 553 · function

```
FOnStepsOrderChanged & UDataprepActionAsset::GetOnStepsOrderChanged()
```

Границы Ctags · строки 553–556

```
555 Возвращает OnStepsOrderChanged
```

<a id="sym-187470"></a>

## UDataprepActionAsset::GetOnStepAboutToBeRemoved

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 558 · function

```
FOnStepAboutToBeRemoved & UDataprepActionAsset::GetOnStepAboutToBeRemoved()
```

Границы Ctags · строки 558–561

```
560 Возвращает OnStepsAboutToBeRemoved
```

<a id="sym-187471"></a>

## UDataprepActionAsset::GetOnStepWasEdited

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 563 · function

```
FOnStepWasEdited & UDataprepActionAsset::GetOnStepWasEdited()
```

Границы Ctags · строки 563–566

```
565 Возвращает OnStepWasEdited
```

<a id="sym-187472"></a>

## UDataprepActionAsset::GetAppearance

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 568 · function

```
UDataprepActionAppearance * UDataprepActionAsset::GetAppearance()
```

AST · строки 568–579

```
570 Если (nullptr == Appearance)
572   Записывает в Appearance значение NewObject<UDataprepActionAppearance>(this, UDataprepActionAppearance::StaticClass(), NAME_None, RF_Transactional)
573   Записывает в Appearance->bIsExpanded значение true
574   Записывает в Appearance->GroupId значение INDEX_NONE
575   Вызывает GetOutermost()->SetDirtyFlag(true)
578 Возвращает Appearance
```

<a id="sym-187473"></a>

## UDataprepActionAsset::NotifyDataprepSystemsOfRemoval

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 581 · function

```
void UDataprepActionAsset::NotifyDataprepSystemsOfRemoval()
```

AST · строки 581–603

```
583 Если ( UDataprepAsset* DataprepAsset = FDataprepCoreUtils::GetDataprepAssetOfObject( this ) )
586   Объявляет — TArray< UObject* > Objects;
587   Объявляет — TArray< UDataprepParameterizableObject* > ParameterizableObjects;
588   Перебор — for ( UDataprepActionStep* Step : Steps )
590     Вызывает GetObjectsWithOuter( Step, Objects )
591     Вызывает ParameterizableObjects.Reserve( Objects.Num() )
592     Перебор — for ( UObject* Object : Objects )
594       Если ( UDataprepParameterizableObject* ParameterizableObject = Cast<UDataprepParameterizableObject>( Object ) )
596         Вызывает ParameterizableObjects.Add( ParameterizableObject )
601   Вызывает UDataprepAsset::FRestrictedToActionAsset::NotifyAssetOfTheRemovalOfSteps( *DataprepAsset, MakeArrayView<UDataprepParameterizableObject*>( ParameterizableObjects.GetData(), ParameterizableObjects.Num() ) )
```

<a id="sym-187474"></a>

## UDataprepActionAsset::ExecuteAction

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 605 · function

```
void UDataprepActionAsset::ExecuteAction(const TSharedPtr<FDataprepActionContext> & InActionsContext,UDataprepActionStep * SpecificStep,bool bSpecificStepOnly)
```

AST · строки 605–726

```
607 Записывает в ContextPtr значение InActionsContext
608 Вызывает check(ContextPtr.IsValid())
610 Объявляет — TArray<TObjectPtr<UObject>>& SelectedObjects = OperationContext->Context->Objects;
613 Если (PackageForTexture.IsValid() && !PackageForTexture->GetName().StartsWith(ContextPtr->TransientContentFolder))
615   Вызывает PackageForTexture.Reset()
618 Если (PackageForMaterial.IsValid() && !PackageForMaterial->GetName().StartsWith(ContextPtr->TransientContentFolder))
620   Вызывает PackageForMaterial.Reset()
623 Если (PackageForStaticMesh.IsValid() && !PackageForStaticMesh->GetName().StartsWith(ContextPtr->TransientContentFolder))
625   Вызывает PackageForStaticMesh.Reset()
628 Если (PackageForAnimation.IsValid() && !PackageForAnimation->GetName().StartsWith(ContextPtr->TransientContentFolder))
630   Вызывает PackageForAnimation.Reset()
634 Вызывает SelectedObjects.Empty( ContextPtr->Assets.Num() )
635 Перебор — for(TWeakObjectPtr<UObject>& ObjectPtr : ContextPtr->Assets)
637   Если (UObject* Object = ObjectPtr.Get())
639     Вызывает SelectedObjects.Add( Object )
643 Вызывает FDataprepCoreUtils::GetActorsFromWorld( ContextPtr->WorldPtr.Get(), MutableView(SelectedObjects) )
645 Записывает в OperationContext->DataprepLogger значение ContextPtr->LoggerPtr
646 Записывает в OperationContext->DataprepProgressReporter значение ContextPtr->ProgressReporterPtr
648 Объявляет — auto ExecuteOneStep = [this, &SelectedObjects](UDataprepActionStep* Step) { UDataprepParameterizableObject* StepObject = Step->GetStepObject(); UClass* StepType = FDataprepCoreUtils::GetTypeOfActionStep( StepObject ); if ( StepType == UDataprepOperation::StaticClass() ) { UDataprepOperation* Operation = static_cast<UDataprepOperation*>( StepObject ); // Cache number of assets and objects before execution int32 AssetsDiffCount = ContextPtr->Assets.Num(); int32 ActorsDiffCount = OperationContext->Context->Objects.Num(); TSharedRef<FDataprepOperationContext> OperationContextPtr = this->OperationContext.ToSharedRef(); Operation->ExecuteOperation( OperationContextPtr ); // Process the changes in the context if applicable this->ProcessWorkingSetChanged(); } else if ( StepType == UDataprepFilter::StaticClass() ) { UDataprepFilter* Filter = static_cast<UDataprepFilter*>( StepObject ); SelectedObjects = Filter->FilterObjects( SelectedObjects ); } else if ( StepType == UDataprepFilterNoFetcher::StaticClass() ) { UDataprepFilterNoFetcher* Filter = static_cast<UDataprepFilterNoFetcher*>( StepObject ); SelectedObjects = Filter->FilterObjects( SelectedObjects ); } else if ( StepType == UDataprepSelectionTransform::StaticClass() ) { UDataprepSelectionTransform* SelectionTransform = static_cast<UDataprepSelectionTransform*>(StepObject); TArray<UObject*> TransformResult; SelectionTransform->Execute(SelectedObjects, TransformResult); SelectedObjects = TransformResult; } };
685 Если (SpecificStep && bSpecificStepOnly == true)
687   Если ( SpecificStep->bIsEnabled )
689     Вызывает ExecuteOneStep( SpecificStep )
693 Иначе
695   Перебор — for ( UDataprepActionStep* Step : Steps )
697     Если (Step != nullptr)
699       Записывает в bWorkingSetHasChanged значение false
701       Если ( Step && Step->bIsEnabled )
703         Вызывает ExecuteOneStep( Step )
706       Если ( ContextPtr->ProgressReporterPtr && ContextPtr->ProgressReporterPtr->IsWorkCancelled() )
708         Выходит из ближайшего цикла или switch — break;
711       Если ( ContextPtr->ContinueCallback && !ContextPtr->ContinueCallback( this ) )
713         Выходит из ближайшего цикла или switch — break;
716       Если ( Step == SpecificStep )
718         Выходит из ближайшего цикла или switch — break;
724 Вызывает SelectedObjects.Empty()
725 Вызывает ContextPtr.Reset()
```

<a id="sym-187475"></a>

## UDataprepActionAsset::ExecuteAction::__anone0431f200202

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 649 · function

```
UDataprepActionAsset::ExecuteAction::__anone0431f200202(UDataprepActionStep* Step)
```

Лямбда AST · строки 649–683

```
648 Захват лямбды — [this, &SelectedObjects]
650 Объявляет — UDataprepParameterizableObject* StepObject = Step->GetStepObject();
651 Объявляет — UClass* StepType = FDataprepCoreUtils::GetTypeOfActionStep( StepObject );
652 Если ( StepType == UDataprepOperation::StaticClass() )
654   Объявляет — UDataprepOperation* Operation = static_cast<UDataprepOperation*>( StepObject );
657   Объявляет — int32 AssetsDiffCount = ContextPtr->Assets.Num();
658   Объявляет — int32 ActorsDiffCount = OperationContext->Context->Objects.Num();
660   Объявляет — TSharedRef<FDataprepOperationContext> OperationContextPtr = this->OperationContext.ToSharedRef();
661   Вызывает Operation->ExecuteOperation( OperationContextPtr )
664   Вызывает this->ProcessWorkingSetChanged()
666 Иначе
666   Если ( StepType == UDataprepFilter::StaticClass() )
668     Объявляет — UDataprepFilter* Filter = static_cast<UDataprepFilter*>( StepObject );
669     Записывает в SelectedObjects значение Filter->FilterObjects( SelectedObjects )
671   Иначе
671     Если ( StepType == UDataprepFilterNoFetcher::StaticClass() )
673       Объявляет — UDataprepFilterNoFetcher* Filter = static_cast<UDataprepFilterNoFetcher*>( StepObject );
674       Записывает в SelectedObjects значение Filter->FilterObjects( SelectedObjects )
676     Иначе
676       Если ( StepType == UDataprepSelectionTransform::StaticClass() )
678         Объявляет — UDataprepSelectionTransform* SelectionTransform = static_cast<UDataprepSelectionTransform*>(StepObject);
679         Объявляет — TArray<UObject*> TransformResult;
680         Вызывает SelectionTransform->Execute(SelectedObjects, TransformResult)
681         Записывает в SelectedObjects значение TransformResult
```

<a id="sym-187476"></a>

## UDataprepActionAsset::OnAddAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 728 · function

```
UObject * UDataprepActionAsset::OnAddAsset(const UObject * Asset,const TCHAR * AssetName)
```

AST · строки 728–743

```
730 Объявляет — UObject* NewAsset = nullptr;
732 Если (ContextPtr != nullptr && Asset != nullptr)
734   Объявляет — UObject* Outer = GetAssetOuterByClass( Asset->GetClass() );
736   Записывает в NewAsset значение DuplicateObject< UObject >( Asset, Outer, NAME_None )
737   Вызывает check( NewAsset )
739   Вызывает AddAssetToContext( NewAsset, AssetName )
742 Возвращает NewAsset
```

<a id="sym-187477"></a>

## UDataprepActionAsset::OnCreateAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 745 · function

```
UObject * UDataprepActionAsset::OnCreateAsset(UClass * AssetClass,const TCHAR * AssetName)
```

AST · строки 745–760

```
747 Объявляет — UObject* NewAsset = nullptr;
749 Если (ContextPtr != nullptr && AssetClass != nullptr)
751   Объявляет — UObject* Outer = GetAssetOuterByClass( AssetClass );
753   Записывает в NewAsset значение NewObject<UObject>( Outer, AssetClass, NAME_None, RF_Public )
754   Вызывает check( NewAsset )
756   Вызывает AddAssetToContext( NewAsset, AssetName )
759 Возвращает NewAsset
```

<a id="sym-187478"></a>

## UDataprepActionAsset::AddAssetToContext

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 762 · function

```
void UDataprepActionAsset::AddAssetToContext(UObject * NewAsset,const TCHAR * DesiredName)
```

AST · строки 762–784

```
764 Вызывает check( NewAsset )
766 Если (DesiredName != nullptr)
769   Объявляет — FString AssetName = ObjectTools::SanitizeObjectName( DesiredName );
770   Если ( !NewAsset->Rename( *AssetName, nullptr, REN_Test ) )
772     Записывает в AssetName значение MakeUniqueObjectName( GetOuter(), GetClass(), *AssetName ).ToString()
775   Вызывает FDataprepCoreUtils::RenameObject( NewAsset, *AssetName )
779 Вызывает ContextPtr->Assets.Add( NewAsset )
780 Вызывает OperationContext->Context->Objects.Add( NewAsset )
782 Вызывает AddedObjects.Add( NewAsset )
783 Записывает в bWorkingSetHasChanged значение true
```

<a id="sym-187479"></a>

## UDataprepActionAsset::OnCreateActor

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 786 · function

```
AActor * UDataprepActionAsset::OnCreateActor(UClass * ActorClass,const TCHAR * ActorName)
```

AST · строки 786–808

```
788 Если (ActorClass != nullptr && ContextPtr != nullptr)
790   Объявляет — AActor* Actor = ContextPtr->WorldPtr->SpawnActor<AActor>( ActorClass, FTransform::Identity );
792   Если (ActorName != nullptr)
794     Объявляет — FName UniqueName = MakeUniqueObjectName( Actor->GetOuter(), ActorClass, ActorName );
795     Вызывает FDataprepCoreUtils::RenameObject( Actor, *UniqueName.ToString() )
799   Вызывает OperationContext->Context->Objects.Add( Actor )
801   Вызывает AddedObjects.Add( Actor )
802   Записывает в bWorkingSetHasChanged значение true
804   Возвращает Actor
807 Возвращает nullptr
```

<a id="sym-187480"></a>

## UDataprepActionAsset::OnRemoveObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 810 · function

```
void UDataprepActionAsset::OnRemoveObject(UObject * Object,bool bLocalContext)
```

AST · строки 810–818

```
812 Если (Object != nullptr && ContextPtr != nullptr)
814   Вызывает ObjectsToRemove.Emplace(Object, bLocalContext)
816   Записывает в bWorkingSetHasChanged значение true
```

<a id="sym-187481"></a>

## UDataprepActionAsset::OnAssetsModified

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 820 · function

```
void UDataprepActionAsset::OnAssetsModified(TArray<UObject * > Assets)
```

AST · строки 820–832

```
822 Если (ContextPtr != nullptr)
824   Перебор — for(UObject* Asset : Assets)
826     Если (Asset != nullptr)
828       Вызывает ModifiedAssets.Add( Asset )
```

<a id="sym-187482"></a>

## UDataprepActionAsset::OnDeleteObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 834 · function

```
void UDataprepActionAsset::OnDeleteObjects(TArray<UObject * > Objects)
```

AST · строки 834–853

```
836 Если (ContextPtr != nullptr)
838   Перебор — for(UObject* Object : Objects)
841     Если (Object != nullptr)
843       Если ( FDataprepCoreUtils::IsAsset( Object ) && ModifiedAssets.Contains( Object ) )
845         Вызывает ModifiedAssets.Remove( Object )
848       Вызывает ObjectsToDelete.Add(Object)
849       Записывает в bWorkingSetHasChanged значение true
```

<a id="sym-187483"></a>

## UDataprepActionAsset::ProcessWorkingSetChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 855 · function

```
void UDataprepActionAsset::ProcessWorkingSetChanged()
```

AST · строки 855–956

```
857 Если ((bWorkingSetHasChanged || ModifiedAssets.Num() > 0) && ContextPtr != nullptr)
859   Объявляет — bool bAssetsChanged = ModifiedAssets.Num() > 0;
860   Объявляет — bool bWorldChanged = false;
862   Перебор — for(UObject* Object : AddedObjects)
864     Объявляет — const AActor* Actor = Cast<AActor>(Object);
865     Обновляет bAssetsChanged операцией |= с Actor == nullptr
866     Обновляет bWorldChanged операцией |= с Actor != nullptr
869   Объявляет — TSet<UObject*> SelectedObjectSet( OperationContext->Context->Objects );
871   Если (ObjectsToRemove.Num() > 0)
873     Перебор — for(TPair<UObject*, bool>& Pair : ObjectsToRemove)
875       Если (SelectedObjectSet.Contains(Pair.Key))
877         Вызывает SelectedObjectSet.Remove( Pair.Key )
880         Если (!Pair.Value)
882           Если (AActor* Actor = Cast<AActor>(Pair.Key))
884             Вызывает ContextPtr->WorldPtr->RemoveActor( Actor, false )
885             Записывает в bWorldChanged значение true
887           Иначе
887             Если ( FDataprepCoreUtils::IsAsset(Pair.Key) )
889               Записывает в bAssetsChanged значение true
890               Вызывает ContextPtr->Assets.Remove( Pair.Key )
896     Вызывает ObjectsToRemove.Empty( ObjectsToRemove.Num() )
899   Если (ObjectsToDelete.Num() > 0)
902     Перебор — for(UObject* Object : ObjectsToDelete)
904       Если (AActor* Actor = Cast<AActor>(Object))
906         Если (UWorld* World = Actor->GetWorld())
908           Вызывает World->EditorDestroyActor( Actor, false )
912       Вызывает FDataprepCoreUtils::MoveToTransientPackage( Object )
913       Если (SelectedObjectSet.Contains(Object))
915         Вызывает SelectedObjectSet.Remove( Object )
918         Если (FDataprepCoreUtils::IsAsset(Object))
920           Записывает в bAssetsChanged значение true
921           Вызывает ContextPtr->Assets.Remove( Object )
923         Иначе
925           Записывает в bWorldChanged значение true
930     Вызывает FDataprepCoreUtils::PurgeObjects( MoveTemp(ObjectsToDelete) )
934   Вызывает DataprepCorePrivateUtils::ClearAssets( ModifiedAssets.Array() )
935   Вызывает ModifiedAssets.Reserve( ModifiedAssets.Num() + AddedObjects.Num() )
936   Перебор — for(UObject* Object : AddedObjects)
938     Вызывает ModifiedAssets.Add( Object )
940   Вызывает FDataprepCoreUtils::BuildAssets( ModifiedAssets.Array(), ContextPtr->ProgressReporterPtr )
943   Записывает в OperationContext->Context->Objects значение SelectedObjectSet.Array()
945   Если ( ContextPtr->ContextChangedCallback && (bAssetsChanged || bWorldChanged))
947     Вызывает ContextPtr->ContextChangedCallback( this, bWorldChanged, bAssetsChanged, ContextPtr->Assets.Array() )
950   Записывает в bWorkingSetHasChanged значение false
951   Вызывает ModifiedAssets.Empty()
952   Вызывает AddedObjects.Empty()
955 Записывает в bWorkingSetHasChanged значение false
```

<a id="sym-187484"></a>

## UDataprepActionAsset::GetAssetOuterByClass

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepActionAsset.cpp, строка 958 · function

```
UObject * UDataprepActionAsset::GetAssetOuterByClass(UClass * AssetClass)
```

AST · строки 958–1009

```
960 Если (AssetClass == nullptr)
962   Возвращает nullptr
965 Объявляет — UPackage* Package = nullptr;
967 Если ( AssetClass->IsChildOf( UStaticMesh::StaticClass() ) )
969   Записывает в Package значение PackageForStaticMesh.Get()
970   Если (Package == nullptr)
972     Записывает в PackageForStaticMesh значение TWeakObjectPtr< UPackage >( NewObject< UPackage >( nullptr, *FPaths::Combine( ContextPtr->TransientContentFolder, TEXT("Geometries") ), RF_Transient ) )
973     Вызывает PackageForStaticMesh->FullyLoad()
974     Записывает в Package значение PackageForStaticMesh.Get()
977 Иначе
977   Если ( AssetClass->IsChildOf( UMaterialInterface::StaticClass() ) )
979     Записывает в Package значение PackageForMaterial.Get()
980     Если (Package == nullptr)
982       Записывает в PackageForMaterial значение TWeakObjectPtr< UPackage >( NewObject< UPackage >( nullptr, *FPaths::Combine( ContextPtr->TransientContentFolder, TEXT("Materials") ), RF_Transient ) )
983       Вызывает PackageForMaterial->FullyLoad()
984       Записывает в Package значение PackageForMaterial.Get()
987   Иначе
987     Если ( AssetClass->IsChildOf( UTexture::StaticClass() ) )
989       Записывает в Package значение PackageForTexture.Get()
990       Если (Package == nullptr)
992         Записывает в PackageForTexture значение TWeakObjectPtr< UPackage >( NewObject< UPackage >( nullptr, *FPaths::Combine( ContextPtr->TransientContentFolder, TEXT("Textures") ), RF_Transient ) )
993         Вызывает PackageForTexture->FullyLoad()
994         Записывает в Package значение PackageForTexture.Get()
997     Иначе
997       Если ( AssetClass->IsChildOf( ULevelSequence::StaticClass() ) )
999         Записывает в Package значение PackageForAnimation.Get()
1000         Если (Package == nullptr)
1002           Записывает в PackageForAnimation значение TWeakObjectPtr< UPackage >( NewObject< UPackage >( nullptr, *FPaths::Combine( ContextPtr->TransientContentFolder, TEXT("Animations") ), RF_Transient ) )
1003           Вызывает PackageForAnimation->FullyLoad()
1004           Записывает в Package значение PackageForAnimation.Get()
1008 Возвращает Package
```

<a id="sym-187485"></a>

## UDataprepAsset::PostLoad

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 20 · function

```
void UDataprepAsset::PostLoad()
```

AST · строки 20–79

```
22 Вызывает UDataprepAssetInterface::PostLoad()
25 Если (HasAnyFlags(RF_WasLoaded))
27   Объявляет — bool bMarkDirty = false;
28   Если (Producers_DEPRECATED.Num() > 0)
30     Вызывает Inputs->AssetProducers.Reserve(Producers_DEPRECATED.Num())
32     Цикл с условием — while(Producers_DEPRECATED.Num() > 0)
34       Если (Inputs->AddAssetProducer( Producers_DEPRECATED.Pop(EAllowShrinking::No) ) == INDEX_NONE)
40     Вызывает Producers_DEPRECATED.Empty()
41     Записывает в bMarkDirty значение true
44   Если (Consumer_DEPRECATED)
46     Записывает в Output значение Consumer_DEPRECATED
47     Записывает в Consumer_DEPRECATED значение nullptr
48     Записывает в bMarkDirty значение true
52   Если (DataprepRecipeBP_DEPRECATED != nullptr)
54     Записывает в DataprepRecipeBP_DEPRECATED значение nullptr
55     Записывает в StartNode_DEPRECATED значение nullptr
56     Записывает в bMarkDirty значение true
61     Вызывает FCoreUObjectDelegates::OnAssetLoaded.AddUObject(this, &UDataprepAsset::OnOldAssetLoaded)
64   Если ( !Parameterization )
66     Записывает в Parameterization значение NewObject<UDataprepParameterization>( this, FName(), RF_Public | RF_Transactional )
67     Записывает в bMarkDirty значение true
70   Если (bMarkDirty)
73     Объявляет — const FText AssetName = FText::FromString( GetName() );
74     Объявляет — const FText WarningMessage = FText::Format( LOCTEXT( "DataprepAssetOldVersion", "{0} is from an old version and has been updated. Please save asset to complete update."), AssetName );
75     Объявляет — const FText NotificationText = FText::Format( LOCTEXT( "DataprepAssetOldVersionNotif", "{0} is from an old version and has been updated."), AssetName );
76     Вызывает DataprepCorePrivateUtils::LogMessage( EMessageSeverity::Warning, WarningMessage, NotificationText )
```

<a id="sym-187486"></a>

## UDataprepAsset::Rename

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 81 · function

```
bool UDataprepAsset::Rename(const TCHAR * NewName,UObject * NewOuter,ERenameFlags Flags)
```

AST · строки 81–93

```
83 Объявляет — bool bWasRename = Super::Rename( NewName, NewOuter, Flags );
84 Если ( bWasRename )
86   Если ( Parameterization )
88     Обновляет bWasRename операцией &= с Parameterization->OnAssetRename( Flags )
92 Возвращает bWasRename
```

<a id="sym-187487"></a>

## UDataprepAsset::HashActionsAppearance

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 95 · function

```
FString UDataprepAsset::HashActionsAppearance() const
```

AST · строки 95–132

```
97 Объявляет — TArray<UDataprepActionAsset*> TempArrayActions(ActionAssets);
98 Вызывает Algo::Sort(TempArrayActions)
100 Объявляет — TArray<int32> TempArrayGroups;
101 Объявляет — TArray<bool> TempArrayGroupsEnabled;
102 Вызывает TempArrayGroups.Reserve(TempArrayActions.Num())
103 Вызывает TempArrayGroupsEnabled.Reserve(TempArrayActions.Num())
104 Перебор — for (UDataprepActionAsset* Action : TempArrayActions)
106   Объявляет — UDataprepActionAppearance* Appearance = Action->GetAppearance();
107   Вызывает TempArrayGroups.Add(Appearance->GroupId)
108   Вызывает TempArrayGroupsEnabled.Add(Appearance->bGroupIsEnabled)
110 Объявляет — TArray<FVector2D> TempArrayNodeSizes;
111 Вызывает TempArrayNodeSizes.Reserve(TempArrayActions.Num())
112 Перебор — for (UDataprepActionAsset* Action : TempArrayActions)
114   Вызывает TempArrayNodeSizes.Add(Action->GetAppearance()->NodeSize)
117 Объявляет — uint8 Digest[16];
119 Объявляет — FMD5 AppearanceHash;
120 Вызывает AppearanceHash.Update((uint8*)TempArrayGroups.GetData(), TempArrayGroups.Num() * sizeof(int32))
121 Вызывает AppearanceHash.Update((uint8*)TempArrayGroupsEnabled.GetData(), TempArrayGroupsEnabled.Num() * sizeof(bool))
122 Вызывает AppearanceHash.Update((uint8*)TempArrayNodeSizes.GetData(), TempArrayNodeSizes.Num() * sizeof(FVector2D))
123 Вызывает AppearanceHash.Final(Digest)
125 Объявляет — FString Result;
126 Цикл — for (int32 i = 0; i < 16; i++)
128   Обновляет Result операцией += с FString::Printf(TEXT("%02x"), Digest[i])
131 Возвращает Result
```

<a id="sym-187488"></a>

## UDataprepAsset::PreEditUndo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 134 · function

```
void UDataprepAsset::PreEditUndo()
```

AST · строки 134–145

```
136 Вызывает UDataprepAssetInterface::PreEditUndo()
139 Объявляет — TArray<UDataprepActionAsset*> TempArray(ActionAssets);
140 Вызывает Algo::Sort(TempArray)
142 Записывает в SignatureBeforeUndoRedo значение FMD5::HashBytes((uint8*)TempArray.GetData(), TempArray.Num() * sizeof(UDataprepActionAsset*))
144 Записывает в AppearanceSignatureBeforeUndoRedo значение HashActionsAppearance()
```

<a id="sym-187489"></a>

## UDataprepAsset::PostEditUndo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 147 · function

```
void UDataprepAsset::PostEditUndo()
```

AST · строки 147–177

```
149 Вызывает UDataprepAssetInterface::PostEditUndo()
152 Объявляет — TArray<UDataprepActionAsset*> TempArray(ActionAssets);
153 Вызывает Algo::Sort(TempArray)
155 Объявляет — const FString SignatureAfterUndoRedo = FMD5::HashBytes((uint8*)TempArray.GetData(), TempArray.Num() * sizeof(UDataprepActionAsset*));
156 Объявляет — const FString AppearanceSignatureAfterUndoRedo = HashActionsAppearance();
158 Если (!SignatureBeforeUndoRedo.IsEmpty())
160   Если (SignatureAfterUndoRedo != SignatureBeforeUndoRedo)
162     Вызывает OnActionChanged.Broadcast(nullptr, FDataprepAssetChangeType::ActionRemoved)
164   Иначе
167     Вызывает OnActionChanged.Broadcast(nullptr, (AppearanceSignatureBeforeUndoRedo != AppearanceSignatureAfterUndoRedo) ? FDataprepAssetChangeType::ActionAppearanceModified : FDataprepAssetChangeType::ActionMoved)
170 Иначе
172   Вызывает ensure(false)
175 Вызывает SignatureBeforeUndoRedo.Reset(0)
176 Вызывает AppearanceSignatureBeforeUndoRedo.Reset(0)
```

<a id="sym-187490"></a>

## UDataprepAsset::PostDuplicate

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 179 · function

```
void UDataprepAsset::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 179–189

```
181 Вызывает UDataprepAssetInterface::PostDuplicate(DuplicateMode)
183 Если (Output)
186   Объявляет — FText OutReason;
187   Вызывает Output->SetLevelName(GetName() + "_MAP", OutReason)
```

<a id="sym-187491"></a>

## UDataprepAsset::GetAction

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 191 · function

```
const UDataprepActionAsset * UDataprepAsset::GetAction(int32 Index) const
```

AST · строки 191–209

```
193 Если ( ActionAssets.IsValidIndex( Index ) )
195   Возвращает ActionAssets[Index]
197 Иначе
199   Вызывает UE_LOGF( LogDataprepCore , Error , "The action to retrieve is out of bound. (Passed index: %d, Number of actions: %d, Dataprepsset: %ls)" , Index , ActionAssets.Num() , *GetPathName() )
208 Возвращает nullptr
```

<a id="sym-187492"></a>

## UDataprepAsset::CreateParameterization

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 211 · function

```
bool UDataprepAsset::CreateParameterization()
```

AST · строки 211–221

```
213 Если ( !Parameterization )
215   Записывает в Parameterization значение NewObject<UDataprepParameterization>( this, FName(), RF_Public | RF_Transactional )
216   Вызывает MarkPackageDirty()
217   Возвращает true
220 Возвращает false
```

<a id="sym-187493"></a>

## UDataprepAsset::ExecuteRecipe

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 223 · function

```
void UDataprepAsset::ExecuteRecipe(const TSharedPtr<FDataprepActionContext> & InActionsContext)
```

Передаёт управление ExecuteRecipe_Internal с аргументами  InActionsContext, ActionAssets . Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает ExecuteRecipe_Internal( InActionsContext, ActionAssets )
```

<a id="sym-187494"></a>

## UDataprepAsset::GetCopyOfActions

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 228 · function

```
TArray<UDataprepActionAsset * > UDataprepAsset::GetCopyOfActions(TMap<UObject *,UObject * > & OutOriginalToCopy) const
```

AST · строки 228–246

```
230 Объявляет — TArray<UDataprepActionAsset*> CopyOfActionAssets;
231 Вызывает CopyOfActionAssets.Reserve( ActionAssets.Num() )
232 Перебор — for ( UDataprepActionAsset* ActionAsset : ActionAssets )
234   Объявляет — FObjectDuplicationParameters DuplicationParameter( ActionAsset, GetTransientPackage() );
235   Записывает в DuplicationParameter.CreatedObjects значение &OutOriginalToCopy
237   Объявляет — UDataprepActionAsset* CopyOfAction = static_cast<UDataprepActionAsset*>( StaticDuplicateObjectEx( DuplicationParameter ) );
238   Вызывает CopyOfAction->SetFlags(EObjectFlags::RF_Transactional)
239   Вызывает check( CopyOfAction )
241   Вызывает OutOriginalToCopy.Add( ActionAsset, CopyOfAction )
242   Вызывает CopyOfActionAssets.Add( CopyOfAction )
245 Возвращает CopyOfActionAssets
```

<a id="sym-187495"></a>

## UDataprepAsset::GetParameterizationObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 248 · function

```
UObject * UDataprepAsset::GetParameterizationObject()
```

Возвращает результат Parameterization->GetDefaultObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–251

```
250 Возвращает Parameterization->GetDefaultObject()
```

<a id="sym-187496"></a>

## UDataprepAsset::BindObjectPropertyToParameterization

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 253 · function

```
void UDataprepAsset::BindObjectPropertyToParameterization(UDataprepParameterizableObject * Object,const TArray<struct FDataprepPropertyLink> & InPropertyChain,const FName & Name)
```

AST · строки 253–273

```
255 Объявляет — bool bPassConditionCheck = false;
257 Если ( InPropertyChain.Num() > 0 )
260   Объявляет — UObject* Outer = Object;
261   Цикл с условием — while ( Outer && !bPassConditionCheck )
263     Записывает в Outer значение Outer->GetOuter()
264     Записывает в bPassConditionCheck значение Outer == this
268 Если ( bPassConditionCheck )
270   Вызывает Parameterization->BindObjectProperty( Object, InPropertyChain, Name )
```

<a id="sym-187497"></a>

## UDataprepAsset::IsObjectPropertyBinded

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 275 · function

```
bool UDataprepAsset::IsObjectPropertyBinded(UDataprepParameterizableObject * Object,const TArray<struct FDataprepPropertyLink> & InPropertyChain) const
```

Возвращает результат Parameterization->IsObjectPropertyBinded с аргументами  Object, InPropertyChain . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает Parameterization->IsObjectPropertyBinded( Object, InPropertyChain )
```

<a id="sym-187498"></a>

## UDataprepAsset::GetNameOfParameterForObjectProperty

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 280 · function

```
FName UDataprepAsset::GetNameOfParameterForObjectProperty(UDataprepParameterizableObject * Object,const TArray<struct FDataprepPropertyLink> & InPropertyChain) const
```

Возвращает результат Parameterization->GetNameOfParameterForObjectProperty с аргументами  Object, InPropertyChain . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает Parameterization->GetNameOfParameterForObjectProperty( Object, InPropertyChain )
```

<a id="sym-187499"></a>

## UDataprepAsset::RemoveObjectPropertyFromParameterization

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 285 · function

```
void UDataprepAsset::RemoveObjectPropertyFromParameterization(UDataprepParameterizableObject * Object,const TArray<struct FDataprepPropertyLink> & InPropertyChain)
```

Передаёт управление Parameterization->RemoveBindedObjectProperty с аргументами  Object, InPropertyChain . Сам вызов записан как отдельная инструкция.

AST · строки 285–288

```
287 Вызывает Parameterization->RemoveBindedObjectProperty( Object, InPropertyChain )
```

<a id="sym-187500"></a>

## UDataprepAsset::GetExistingParameterNamesForType

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 290 · function

```
void UDataprepAsset::GetExistingParameterNamesForType(FProperty * Property,bool bIsDescribingFullProperty,TSet<FString> & OutValidExistingNames,TSet<FString> & OutInvalidNames) const
```

Передаёт управление Parameterization->GetExistingParameterNamesForType с аргументами  Property, bIsDescribingFullProperty, OutValidExistingNames, OutInvalidNames . Сам вызов записан как отдельная инструкция.

AST · строки 290–293

```
292 Вызывает Parameterization->GetExistingParameterNamesForType( Property, bIsDescribingFullProperty, OutValidExistingNames, OutInvalidNames )
```

<a id="sym-187501"></a>

## UDataprepAsset::FRestrictedToActionAsset::NotifyAssetOfTheRemovalOfSteps

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 295 · function

```
void UDataprepAsset::FRestrictedToActionAsset::NotifyAssetOfTheRemovalOfSteps(UDataprepAsset & DataprepAsset,const TArrayView<UDataprepParameterizableObject * > & StepObjects)
```

Границы Ctags · строки 295–303

```
297 Если ( DataprepAsset.Parameterization )
299   Вызывает DataprepAsset.Parameterization->RemoveBindingFromObjects( StepObjects )
302 Вызывает DataprepAsset.OnStepObjectsAboutToBeRemoved.Broadcast( StepObjects )
```

<a id="sym-187502"></a>

## UDataprepAsset::AddAction

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 305 · function

```
int32 UDataprepAsset::AddAction(const UDataprepActionAsset * InAction)
```

AST · строки 305–327

```
307 Объявляет — UDataprepActionAsset* Action = InAction ? DuplicateObject<UDataprepActionAsset>( InAction, this) : NewObject<UDataprepActionAsset>( this, UDataprepActionAsset::StaticClass(), NAME_None, RF_Transactional );
309 Если ( Action )
311   Вызывает Modify()
313   Вызывает Action->SetFlags(EObjectFlags::RF_Transactional)
314   Вызывает Action->SetLabel( InAction ? InAction->GetLabel() : TEXT("New Action") )
316   Вызывает ActionAssets.Add( Action )
317   Вызывает OnActionChanged.Broadcast(Action, FDataprepAssetChangeType::ActionAdded)
319   Возвращает ActionAssets.Num() - 1
322 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepAsset::AddAction: The action is invalid" )
323 Вызывает ensure(false)
326 Возвращает INDEX_NONE
```

<a id="sym-187503"></a>

## UDataprepAsset::AddActions

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 329 · function

```
int32 UDataprepAsset::AddActions(const TArray<const UDataprepActionAsset * > & InActions)
```

AST · строки 329–391

```
331 Если ( InActions.Num() > 0 && InActions[0] != nullptr )
333   Вызывает Modify()
335   Объявляет — int32 PreviousActionCount = ActionAssets.Num();
337   Перебор — for(const UDataprepActionAsset* InAction : InActions)
339     Если (InAction)
341       Объявляет — UDataprepActionAsset* Action = DuplicateObject<UDataprepActionAsset>( InAction, this);
342       Вызывает Action->SetFlags(EObjectFlags::RF_Transactional)
343       Вызывает Action->SetLabel( InAction->GetLabel() )
345       Если ( Action->GetAppearance()->GroupId != INDEX_NONE )
347         Объявляет — int32 InsertIndex = INDEX_NONE;
350         Цикл — for( int32 ActionIndex = 0; ActionIndex < ActionAssets.Num(); ++ActionIndex )
352           Если ( ActionAssets[ActionIndex]->GetAppearance()->GroupId == Action->GetAppearance()->GroupId )
354             Записывает в InsertIndex значение ActionIndex + 1
356           Иначе
356             Если ( InsertIndex != INDEX_NONE )
358               Выходит из ближайшего цикла или switch — break;
362         Если ( InsertIndex != INDEX_NONE )
364           Вызывает ActionAssets.Insert( Action, InsertIndex )
366         Иначе
368           Вызывает ActionAssets.Add( Action )
371       Иначе
373         Вызывает ActionAssets.Add( Action )
378   Если (PreviousActionCount != ActionAssets.Num())
380     Вызывает OnActionChanged.Broadcast(ActionAssets.Last(), FDataprepAssetChangeType::ActionAdded)
382     Возвращает ActionAssets.Num() - 1
386 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepAsset::AddActions: None of the action steps is invalid" )
387 Вызывает ensure(false)
390 Возвращает INDEX_NONE
```

<a id="sym-187504"></a>

## UDataprepAsset::AddAction

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 393 · function

```
int32 UDataprepAsset::AddAction(const TArray<const UDataprepActionStep * > & InActionSteps)
```

AST · строки 393–416

```
395 Если ( InActionSteps.Num() > 0 && InActionSteps[0] != nullptr )
397   Вызывает Modify()
399   Объявляет — UDataprepActionAsset* Action = NewObject<UDataprepActionAsset>(this, UDataprepActionAsset::StaticClass(), NAME_None, RF_Transactional);
400   Вызывает Action->SetLabel(TEXT("New Action"))
402   Вызывает ActionAssets.Add(Action)
404   Вызывает Action->AddSteps(InActionSteps)
406   Вызывает OnActionChanged.Broadcast(Action, FDataprepAssetChangeType::ActionAdded)
408   Возвращает ActionAssets.Num() - 1
411 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepAsset::AddActionSteps: None of the action steps is invalid" )
412 Вызывает ensure(false)
415 Возвращает INDEX_NONE
```

<a id="sym-187505"></a>

## UDataprepAsset::InsertAction

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 418 · function

```
bool UDataprepAsset::InsertAction(const UDataprepActionAsset * InAction,int32 Index)
```

AST · строки 418–446

```
420 Если ( !( Index >= 0 && Index <= ActionAssets.Num() ) )
422   Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepAsset::InsertAction: The index is invalid" )
423   Возвращает false
426 Если ( InAction )
428   Вызывает Modify()
430   Объявляет — UDataprepActionAsset* Action = DuplicateObject<UDataprepActionAsset>( InAction, this );
431   Вызывает Action->SetFlags( EObjectFlags::RF_Transactional )
432   Вызывает Action->SetLabel( InAction->GetLabel() )
434   Вызывает ActionAssets.Insert( Action, Index )
436   Вызывает OnActionChanged.Broadcast( Action, FDataprepAssetChangeType::ActionAdded )
438   Возвращает true
441 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepAsset::InsertAction: The action is invalid" )
442 Вызывает ensure(false)
445 Возвращает false
```

<a id="sym-187506"></a>

## UDataprepAsset::InsertActions

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 448 · function

```
bool UDataprepAsset::InsertActions(const TArray<const UDataprepActionAsset * > & InActions,int32 Index)
```

AST · строки 448–492

```
450 Если (!ActionAssets.IsValidIndex(Index))
452   Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepAsset::InsertActions: The index is invalid" )
453   Возвращает false
456 Если ( InActions.Num() > 0 && InActions[0] != nullptr )
458   Вызывает Modify()
460   Объявляет — int32 PreviousActionCount = ActionAssets.Num();
462   Объявляет — int32 InsertIndex = Index;
463   Объявляет — UDataprepActionAsset* Action = nullptr;
465   Перебор — for(const UDataprepActionAsset* InAction : InActions)
467     Если (InAction)
469       Записывает в Action значение DuplicateObject<UDataprepActionAsset>( InAction, this)
470       Вызывает Action->SetFlags(EObjectFlags::RF_Transactional)
471       Вызывает Action->SetLabel( InAction->GetLabel() )
473       Вызывает ActionAssets.Insert( Action, InsertIndex )
475       Операция — ++InsertIndex
479   Если (Action != nullptr)
481     Вызывает OnActionChanged.Broadcast(Action, FDataprepAssetChangeType::ActionAdded)
483     Возвращает true
487 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepAsset::InsertActions: one of the actions is invalid" )
488 Вызывает ensure(false)
491 Возвращает false
```

<a id="sym-187507"></a>

## UDataprepAsset::InsertAction

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 494 · function

```
bool UDataprepAsset::InsertAction(int32 Index)
```

AST · строки 494–512

```
496 Если ( Index >= 0 && Index <= ActionAssets.Num() )
498   Вызывает Modify()
500   Объявляет — UDataprepActionAsset* Action = NewObject<UDataprepActionAsset>( this, UDataprepActionAsset::StaticClass(), NAME_None, RF_Transactional );
501   Вызывает Action->SetLabel( TEXT("New Action") )
503   Вызывает ActionAssets.Insert( Action, Index )
505   Вызывает OnActionChanged.Broadcast( Action, FDataprepAssetChangeType::ActionAdded )
506   Возвращает true
509 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepAsset::AddAction: The index is invalid" )
510 Вызывает ensure(false)
511 Возвращает false
```

<a id="sym-187508"></a>

## UDataprepAsset::InsertAction

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 514 · function

```
bool UDataprepAsset::InsertAction(const TArray<const UDataprepActionStep * > & InActionSteps,int32 Index)
```

AST · строки 514–541

```
516 Если ( InActionSteps.Num() > 0 && InActionSteps[0] != nullptr )
518   Если ( Index >= 0 && Index <= ActionAssets.Num() )
520     Вызывает Modify()
522     Объявляет — int32 PreviousActionCount = ActionAssets.Num();
524     Объявляет — UDataprepActionAsset* Action = NewObject<UDataprepActionAsset>( this, UDataprepActionAsset::StaticClass(), NAME_None, RF_Transactional );
525     Вызывает Action->SetLabel( TEXT("New Action") )
527     Вызывает ActionAssets.Insert( Action, Index )
529     Вызывает Action->AddSteps( InActionSteps )
531     Вызывает OnActionChanged.Broadcast( Action, FDataprepAssetChangeType::ActionAdded )
532     Возвращает true
536 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepAsset::InsertAction: One of the action steps is invalid or the index is invalid" )
537 Вызывает ensure(false)
540 Возвращает false
```

<a id="sym-187509"></a>

## UDataprepAsset::MoveAction

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 543 · function

```
bool UDataprepAsset::MoveAction(int32 SourceIndex,int32 DestinationIndex)
```

AST · строки 543–575

```
545 Если ( SourceIndex == DestinationIndex )
547   Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepAsset::MoveAction: Nothing done. Moving to current location" )
548   Возвращает true
551 Если ( !ActionAssets.IsValidIndex( SourceIndex ) || !ActionAssets.IsValidIndex( DestinationIndex ) )
553   Если ( !ActionAssets.IsValidIndex( SourceIndex ) )
555     Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepAsset::MoveAction: The source index is out of range" )
558   Если ( !ActionAssets.IsValidIndex( DestinationIndex ) )
560     Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepAsset::MoveAction: The destination index is out of range" )
562   Возвращает false
565 Вызывает Modify()
567 Если ( DataprepCorePrivateUtils::MoveArrayElement( ActionAssets, SourceIndex, DestinationIndex ) )
569   Вызывает OnActionChanged.Broadcast(ActionAssets[DestinationIndex], FDataprepAssetChangeType::ActionMoved)
570   Возвращает true
573 Вызывает ensure( false )
574 Возвращает false
```

<a id="sym-187510"></a>

## UDataprepAsset::MoveActions

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 577 · function

```
bool UDataprepAsset::MoveActions(int32 FirstIndex,int32 Count,int32 MovePositions)
```

AST · строки 577–616

```
579 Если ( MovePositions == 0 )
581   Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepAsset::MoveAction: Nothing done. Moving to current location" )
582   Возвращает true
585 Если ( !ActionAssets.IsValidIndex( FirstIndex ) || !ActionAssets.IsValidIndex( FirstIndex + Count - 1 ) )
587   Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepAsset::MoveAction: The source index is out of range" )
588   Возвращает false
590 Иначе
590   Если ( ( MovePositions > 0 && !ActionAssets.IsValidIndex( FirstIndex + Count - 1 + MovePositions ) ) || !ActionAssets.IsValidIndex( FirstIndex + MovePositions ) )
592     Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepAsset::MoveAction: The destination index is out of range" )
593     Возвращает false
596 Вызывает Modify()
598 Если (MovePositions > 0)
600   Цикл — for (int SourceIndex = FirstIndex + Count - 1; SourceIndex >= FirstIndex; --SourceIndex)
602     Вызывает DataprepCorePrivateUtils::MoveArrayElement( ActionAssets, SourceIndex, SourceIndex + MovePositions )
605 Иначе
607   Цикл — for (int SourceIndex = FirstIndex; SourceIndex < FirstIndex + Count; ++SourceIndex)
609     Вызывает DataprepCorePrivateUtils::MoveArrayElement( ActionAssets, SourceIndex, SourceIndex + MovePositions )
613 Вызывает OnActionChanged.Broadcast(ActionAssets[FirstIndex + MovePositions], FDataprepAssetChangeType::ActionMoved)
615 Возвращает true
```

<a id="sym-187511"></a>

## UDataprepAsset::SwapActions

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 618 · function

```
bool UDataprepAsset::SwapActions(int32 FirstActionIndex,int32 SecondActionIndex)
```

AST · строки 618–649

```
620 Если ( FirstActionIndex == SecondActionIndex )
622   Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepAsset::SwapAction: Nothing done. First and second indices are identical" )
623   Возвращает true
626 Если ( !ActionAssets.IsValidIndex( FirstActionIndex ) || !ActionAssets.IsValidIndex( SecondActionIndex ) )
628   Если ( !ActionAssets.IsValidIndex( FirstActionIndex ) )
630     Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepAsset::SwapAction: The first index is out of range" )
633   Если ( !ActionAssets.IsValidIndex( SecondActionIndex ) )
635     Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepAsset::SwapAction: The second index is out of range" )
638   Возвращает false
641 Вызывает Modify()
644 Вызывает ActionAssets.SwapMemory(FirstActionIndex, SecondActionIndex)
646 Вызывает OnActionChanged.Broadcast(ActionAssets[FirstActionIndex], FDataprepAssetChangeType::ActionMoved)
648 Возвращает true
```

<a id="sym-187512"></a>

## UDataprepAsset::RemoveAction

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 651 · function

```
bool UDataprepAsset::RemoveAction(int32 Index,bool bDiscardParametrization)
```

AST · строки 651–674

```
653 Если ( ActionAssets.IsValidIndex( Index ) )
655   Вызывает Modify()
657   Объявляет — UDataprepActionAsset* ActionAsset = ActionAssets[Index];
658   Если (ActionAsset && bDiscardParametrization)
660     Вызывает ActionAsset->NotifyDataprepSystemsOfRemoval()
663   Вызывает ActionAssets.RemoveAt( Index )
665   Вызывает OnActionChanged.Broadcast(ActionAsset, FDataprepAssetChangeType::ActionRemoved)
667   Возвращает true
670 Вызывает ensure( false )
671 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepAsset::RemoveAction: The Index is out of range" )
673 Возвращает false
```

<a id="sym-187513"></a>

## UDataprepAsset::RemoveActions

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 676 · function

```
bool UDataprepAsset::RemoveActions(const TArray<int32> & Indices,bool bDiscardParametrization)
```

AST · строки 676–724

```
678 Объявляет — bool bHasValidIndices = false;
679 Перебор — for(int32 Index : Indices)
681   Если (ActionAssets.IsValidIndex( Index ))
683     Записывает в bHasValidIndices значение true
684     Выходит из ближайшего цикла или switch — break;
688 Если ( bHasValidIndices )
690   Вызывает Modify()
693   Объявляет — UDataprepActionAsset* ActionAsset = nullptr;
696   Объявляет — TArray<int32> LocalIndices = Indices;
697   Вызывает LocalIndices.Sort(TGreater<int32>())
700   Перебор — for(int32 Index : LocalIndices)
702     Если (ActionAssets.IsValidIndex( Index ))
704       Записывает в ActionAsset значение ActionAssets[Index]
705       Если (ActionAsset && bDiscardParametrization)
707         Вызывает ActionAsset->NotifyDataprepSystemsOfRemoval()
710       Вызывает ActionAssets.RemoveAt(Index)
715   Вызывает OnActionChanged.Broadcast(ActionAsset, FDataprepAssetChangeType::ActionRemoved)
717   Возвращает true
720 Вызывает ensure( false )
721 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepAsset::RemoveActions: None of the indices are in range" )
723 Возвращает false
```

<a id="sym-187514"></a>

## UDataprepAsset::OnOldAssetLoaded

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAsset.cpp, строка 726 · function

```
void UDataprepAsset::OnOldAssetLoaded(UObject * Asset)
```

AST · строки 726–742

```
728 Если (Asset == this)
731   Перебор — for(UDataprepActionAsset* ActionAsset : ActionAssets)
733     Если (ActionAsset && ActionAsset->GetOuter() != this)
735       Вызывает ActionAsset->Rename(nullptr, this, REN_NonTransactional | REN_DontCreateRedirectors)
740   Вызывает FCoreUObjectDelegates::OnAssetLoaded.RemoveAll(this)
```

<a id="sym-187515"></a>

## UDataprepAssetInstance::PostEditChangeProperty

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetInstance.cpp, строка 12 · function

```
void UDataprepAssetInstance::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 12–36

```
15 Объявляет — bool bParentHasChanged = PropertyChangedEvent.ChangeType == EPropertyChangeType::Redirected && PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetName() == TEXT("Parent");
17 Если (bParentHasChanged)
19   Если (Parent != nullptr)
21     Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepAssetInstance::PostEditChangeProperty: Reparenting to non null parent is not supported yet." )
22     Записывает в Parent значение nullptr
26   Записывает в Parameterization значение NewObject<UDataprepParameterizationInstance>( this, NAME_None, RF_Public | RF_Transactional )
29   Объявляет — UDataprepParameterization* SourceParameterization = NewObject<UDataprepParameterization>( GetTransientPackage(), FName(), RF_Public );
30   Вызывает Parameterization->SetParameterizationSource( *SourceParameterization )
32   Вызывает ActionsFromDataprepAsset.Empty()
35 Вызывает UDataprepAssetInterface::PostEditChangeProperty( PropertyChangedEvent )
```

<a id="sym-187516"></a>

## UDataprepAssetInstance::ExecuteRecipe

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetInstance.cpp, строка 40 · function

```
void UDataprepAssetInstance::ExecuteRecipe(const TSharedPtr<FDataprepActionContext> & InActionsContext)
```

AST · строки 40–53

```
42 Если (Parent != nullptr)
45   Объявляет — TMap<UObject*,UObject*> SourceToCopy;
46   Записывает в ActionsFromDataprepAsset значение GetCopyOfActions( SourceToCopy )
47   Вызывает Parameterization->ApplyParameterization( SourceToCopy )
49   Вызывает ExecuteRecipe_Internal( InActionsContext, ActionsFromDataprepAsset )
51   Вызывает ActionsFromDataprepAsset.Empty()
```

<a id="sym-187517"></a>

## UDataprepAssetInstance::GetParameterizationObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetInstance.cpp, строка 55 · function

```
UObject * UDataprepAssetInstance::GetParameterizationObject()
```

Возвращает результат Parameterization->GetParameterizationInstance без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает Parameterization->GetParameterizationInstance()
```

<a id="sym-187518"></a>

## UDataprepAssetInstance::GetCopyOfActions

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetInstance.cpp, строка 60 · function

```
TArray<UDataprepActionAsset * > UDataprepAssetInstance::GetCopyOfActions(TMap<UObject *,UObject * > & OutOriginalToCopy) const
```

AST · строки 60–63

```
62 Возвращает Parent ? Parent->GetCopyOfActions( OutOriginalToCopy ) : TArray<UDataprepActionAsset*>()
```

<a id="sym-187519"></a>

## UDataprepAssetInstance::GetActions

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetInstance.cpp, строка 65 · function

```
const TArray<UDataprepActionAsset * > & UDataprepAssetInstance::GetActions() const
```

Границы Ctags · строки 65–70

```
67 Объявляет — static TArray<UDataprepActionAsset*> Dummy;
69 Возвращает Parent ? Parent->GetActions() : Dummy
```

<a id="sym-187520"></a>

## UDataprepAssetInstance::SetParent

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetInstance.cpp, строка 73 · function

```
bool UDataprepAssetInstance::SetParent(UDataprepAssetInterface * InParent,bool bNotifyChanges)
```

AST · строки 73–126

```
76 Вызывает check(InParent)
78 Если (bNotifyChanges)
80   Вызывает Modify()
84 Если (Inputs == nullptr || Inputs->GetProducersCount() == 0)
86   Если (Inputs != nullptr)
88     Вызывает Inputs->GetOnChanged().RemoveAll( this )
89     Вызывает DataprepCorePrivateUtils::DeleteRegisteredAsset( Inputs )
92   Записывает в Inputs значение DuplicateObject<UDataprepAssetProducers>( InParent->GetProducers(), this )
96 Если (Output == nullptr)
98   Записывает в Output значение DuplicateObject<UDataprepContentConsumer>( InParent->GetConsumer(), this )
102 Записывает в Parent значение GetRootParent( InParent )
104 Записывает в Parameterization значение NewObject<UDataprepParameterizationInstance>( this, NAME_None, RF_Public | RF_Transactional )
107 Если ( UDataprepAsset* RootParent = Cast<UDataprepAsset>(Parent) )
109   Вызывает Parameterization->SetParameterizationSource( *( RootParent->GetDataprepParameterization() ) )
111 Иначе
114   Объявляет — UDataprepParameterization* SourceParameterization = NewObject<UDataprepParameterization>( GetTransientPackage(), FName(), RF_Public );
115   Вызывает Parameterization->SetParameterizationSource( *SourceParameterization )
118 Если (bNotifyChanges)
120   Вызывает OnChanged.Broadcast( FDataprepAssetChangeType::ProducerModified )
121   Вызывает OnChanged.Broadcast( FDataprepAssetChangeType::ConsumerModified )
122   Вызывает OnParentChanged.Broadcast()
125 Возвращает true
```

<a id="sym-187521"></a>

## UDataprepAssetInstance::GetRootParent

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetInstance.cpp, строка 128 · function

```
UDataprepAsset * UDataprepAssetInstance::GetRootParent(UDataprepAssetInterface * InParent)
```

AST · строки 128–147

```
130 Объявляет — UDataprepAsset* RootParent = Cast<UDataprepAsset>(InParent);
132 Цикл с условием — while(RootParent == nullptr)
134   Если (UDataprepAssetInstance* InstanceOfInstance = Cast<UDataprepAssetInstance>(InParent))
136     Если (InstanceOfInstance->Parent == nullptr)
138       Выходит из ближайшего цикла или switch — break;
141     Записывает в InParent значение Cast<UDataprepAssetInstance>(InstanceOfInstance->Parent)
142     Записывает в RootParent значение Cast<UDataprepAsset>(InParent)
146 Возвращает RootParent
```

<a id="sym-187522"></a>

## UDataprepAssetInterface::UDataprepAssetInterface

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetInterface.cpp, строка 21 · function

```
UDataprepAssetInterface::UDataprepAssetInterface()
```

AST · строки 21–28

```
23 Ветка препроцессора — #if WITH_EDITORONLY_DATA
24   Записывает в Inputs значение nullptr
25   Записывает в Output значение nullptr
26   Записывает в Recipe значение nullptr
```

<a id="sym-187523"></a>

## UDataprepAssetInterface::PostLoad

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetInterface.cpp, строка 30 · function

```
void UDataprepAssetInterface::PostLoad()
```

AST · строки 30–74

```
32 Вызывает Super::PostLoad()
35 Если (Inputs == nullptr)
37   Записывает в Inputs значение NewObject< UDataprepAssetProducers >( this, NAME_None, RF_Transactional )
38   Вызывает check( Inputs )
40   Вызывает FAssetRegistryModule::AssetCreated( Inputs )
41   Вызывает Inputs->MarkPackageDirty()
44 Вызывает ensure(Inputs)
45 Вызывает Inputs->GetOnChanged().AddUObject(this, &UDataprepAssetInterface::OnProducersChanged)
47 Если (Output != nullptr)
49   Вызывает Output->GetOnChanged().AddUObject( this, &UDataprepAssetInterface::OnConsumerChanged )
51 Иначе
54   Цикл — for( TObjectIterator< UClass > It ; It ; ++It )
56     Объявляет — UClass* CurrentClass = (*It);
58     Если ( !CurrentClass->HasAnyClassFlags( CLASS_Abstract ) )
60       Если ( CurrentClass->IsChildOf( UDataprepContentConsumer::StaticClass() ) )
62         Вызывает UE_LOGF( LogDataprepCore, Warning, "Default Dataprep consumer was assigned" )
63         Вызывает SetConsumer( CurrentClass )
64         Выходит из ближайшего цикла или switch — break;
70 Если (Recipe != nullptr)
72   Вызывает Recipe->GetOnChanged().AddUObject( this, &UDataprepAssetInterface::OnRecipeChanged )
```

<a id="sym-187524"></a>

## UDataprepAssetInterface::PostInitProperties

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetInterface.cpp, строка 76 · function

```
void UDataprepAssetInterface::PostInitProperties()
```

AST · строки 76–91

```
78 Вызывает Super::PostInitProperties()
81 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_NeedLoad))
83   Записывает в Inputs значение NewObject< UDataprepAssetProducers >( this, NAME_None, RF_Transactional )
84   Вызывает check( Inputs )
86   Вызывает Inputs->GetOnChanged().AddUObject( this, &UDataprepAssetInterface::OnProducersChanged )
88   Вызывает FAssetRegistryModule::AssetCreated( Inputs )
89   Вызывает Inputs->MarkPackageDirty()
```

<a id="sym-187525"></a>

## UDataprepAssetInterface::SetConsumer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetInterface.cpp, строка 93 · function

```
UDataprepContentConsumer * UDataprepAssetInterface::SetConsumer(UClass * NewConsumerClass,bool bNotifyChanges)
```

AST · строки 93–128

```
95 Если ( NewConsumerClass && NewConsumerClass->IsChildOf(UDataprepContentConsumer::StaticClass()))
97   Если (Output != nullptr)
99     Вызывает Output->GetOnChanged().RemoveAll( this )
100     Вызывает DataprepCorePrivateUtils::DeleteRegisteredAsset( Output )
103   Вызывает Modify()
105   Объявляет — FString BaseName = GetName() + TEXT("_Consumer");
106   Объявляет — FName ConsumerName = MakeUniqueObjectName( this, NewConsumerClass, *BaseName );
107   Записывает в Output значение NewObject< UDataprepContentConsumer >( this, NewConsumerClass, ConsumerName, RF_Transactional )
108   Вызывает check( Output )
111   Объявляет — FText OutText;
112   Вызывает Output->SetLevelName(GetName() + TEXT("_Map"), OutText)
114   Вызывает FAssetRegistryModule::AssetCreated( Output )
115   Вызывает Output->MarkPackageDirty()
117   Вызывает Output->GetOnChanged().AddUObject( this, &UDataprepAssetInterface::OnConsumerChanged )
119   Если (bNotifyChanges)
121     Вызывает OnChanged.Broadcast( FDataprepAssetChangeType::ConsumerModified )
124   Возвращает Output
127 Возвращает nullptr
```

<a id="sym-187526"></a>

## UDataprepAssetInterface::RunProducers

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetInterface.cpp, строка 130 · function

```
TArray<TWeakObjectPtr<UObject>> UDataprepAssetInterface::RunProducers(const FDataprepProducerContext & InContext)
```

Возвращает результат Inputs->Produce с аргументами InContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает Inputs->Produce(InContext)
```

<a id="sym-187527"></a>

## UDataprepAssetInterface::RunConsumer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetInterface.cpp, строка 135 · function

```
bool UDataprepAssetInterface::RunConsumer(const FDataprepConsumerContext & InContext)
```

AST · строки 135–138

```
137 Возвращает Output ? Output->Consume( InContext ) : false
```

<a id="sym-187528"></a>

## UDataprepAssetInterface::OnConsumerChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetInterface.cpp, строка 140 · function

```
void UDataprepAssetInterface::OnConsumerChanged()
```

AST · строки 140–149

```
142 Если (Output)
144   Вызывает MarkPackageDirty()
147   Вызывает OnChanged.Broadcast( FDataprepAssetChangeType::ConsumerModified )
```

<a id="sym-187529"></a>

## UDataprepAssetInterface::OnProducersChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetInterface.cpp, строка 151 · function

```
void UDataprepAssetInterface::OnProducersChanged(FDataprepAssetChangeType ChangeType,int32)
```

AST · строки 151–157

```
153 Вызывает MarkPackageDirty()
156 Вызывает OnChanged.Broadcast( ChangeType )
```

<a id="sym-187530"></a>

## UDataprepAssetInterface::OnRecipeChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetInterface.cpp, строка 159 · function

```
void UDataprepAssetInterface::OnRecipeChanged()
```

AST · строки 159–168

```
161 Если (Recipe)
163   Вызывает MarkPackageDirty()
166   Вызывает OnChanged.Broadcast( FDataprepAssetChangeType::RecipeModified )
```

<a id="sym-187531"></a>

## UDataprepAssetInterface::ExecuteRecipe_Internal

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetInterface.cpp, строка 170 · function

```
void UDataprepAssetInterface::ExecuteRecipe_Internal(const TSharedPtr<FDataprepActionContext> & InActionsContext,const TArray<UDataprepActionAsset * > & ActionAssets)
```

AST · строки 170–202

```
172 Если (ActionAssets.Num() == 0)
174   Завершает вызов без значения
177 Объявляет — FDataprepWorkReporter Task(InActionsContext->ProgressReporterPtr, LOCTEXT("RunActions", "Executing pipeline ..."), (float)ActionAssets.Num(), 1.0f);
179 Перебор — for (UDataprepActionAsset* ActionAsset : ActionAssets)
181   Если (ActionAsset != nullptr)
183     Объявляет — const bool bGroupEnabled = ActionAsset->GetAppearance()->GroupId != INDEX_NONE ? ActionAsset->GetAppearance()->bGroupIsEnabled : true;
185     Если (ActionAsset->bIsEnabled && bGroupEnabled)
187       Вызывает Task.ReportNextStep(FText::Format(LOCTEXT("ExecutingAction", "Executing \"{0}\" ..."), FText::FromString(ActionAsset->GetLabel())))
189       Вызывает ActionAsset->ExecuteAction(InActionsContext)
190       Если (Task.IsWorkCancelled())
192         Вызывает Task.ReportNextStep(LOCTEXT("InterruptedExecution", "Execution interrupted ..."))
193         Выходит из ближайшего цикла или switch — break;
197   Иначе
199     Вызывает Task.ReportNextStep(LOCTEXT("SkippingAction", "Skipping null action ..."))
```

<a id="sym-187532"></a>

## UDataprepAssetInterface::GetActions

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetInterface.cpp, строка 204 · function

```
const TArray<UDataprepActionAsset * > & UDataprepAssetInterface::GetActions() const
```

Границы Ctags · строки 204–211

```
206 Объявляет — static TArray<UDataprepActionAsset*> Dummy;
208 Вызывает unimplemented()
210 Возвращает Dummy
```

<a id="sym-187533"></a>

## UDataprepAssetProducers::Serialize

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetProducers.cpp, строка 18 · function

```
void UDataprepAssetProducers::Serialize(FArchive & Ar)
```

AST · строки 18–32

```
20 Вызывает Super::Serialize( Ar )
22 Если ( Ar.IsLoading() )
24   Перебор — for( FDataprepAssetProducer& Producer : AssetProducers )
26     Если (Producer.Producer)
28       Вызывает Producer.Producer->GetOnChanged().AddUObject( this, &UDataprepAssetProducers::OnProducerChanged )
```

<a id="sym-187534"></a>

## UDataprepAssetProducers::PostEditUndo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetProducers.cpp, строка 34 · function

```
void UDataprepAssetProducers::PostEditUndo()
```

AST · строки 34–39

```
36 Вызывает Super::PostEditUndo()
38 Вызывает OnChanged.Broadcast( FDataprepAssetChangeType::ProducerModified, INDEX_NONE )
```

<a id="sym-187535"></a>

## UDataprepAssetProducers::Produce

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetProducers.cpp, строка 41 · function

```
TArray<TWeakObjectPtr<UObject>> UDataprepAssetProducers::Produce(const FDataprepProducerContext & InContext)
```

AST · строки 41–122

```
43 Если ( AssetProducers.Num() == 0 )
45   Возвращает TArray< TWeakObjectPtr< UObject > >()
48 Объявляет — TArray< TWeakObjectPtr< UObject > > OutAssets;
50 Объявляет — FDataprepWorkReporter Task( InContext.ProgressReporterPtr, LOCTEXT( "ProducerReport_Importing", "Importing ..." ), (float)AssetProducers.Num(), 1.0f );
52 Объявляет — TArray< TWeakObjectPtr< UObject > > ProducerAssets;
54 Перебор — for ( FDataprepAssetProducer& AssetProducer : AssetProducers )
56   Если ( UDataprepContentProducer* Producer = AssetProducer.Producer )
58     Вызывает Task.ReportNextStep( FText::Format( LOCTEXT( "ProducerReport_ImportingX", "Importing {0} ..."), FText::FromString( Producer->GetName() ) ) )
61     Объявляет — const bool bIsOkToRun = AssetProducer.bIsEnabled && ( AssetProducer.SupersededBy == INDEX_NONE || !AssetProducers[AssetProducer.SupersededBy].bIsEnabled );
63     Если ( bIsOkToRun )
65       Если ( !Producer->Produce( InContext, OutAssets ) )
67         Если ( Task.IsWorkCancelled() )
69           Объявляет — FText Report = FText::Format(LOCTEXT( "ProducerReport_Cancelled", "Producer {0} was cancelled during execution."), FText::FromString( Producer->GetName() ) );
70           Вызывает InContext.LoggerPtr->LogInfo( Report, *Producer )
71           Выходит из ближайшего цикла или switch — break;
73         Иначе
75           Объявляет — FText Report = FText::Format(LOCTEXT( "ProducerReport_Failed", "Producer {0} failed to execute."), FText::FromString( Producer->GetName() ) );
76           Вызывает InContext.LoggerPtr->LogError( Report, *Producer )
81   Иначе
83     Вызывает Task.ReportNextStep( LOCTEXT( "ProducerReport_Skipped", "Skipped invalid producer ...") )
88 Если (IDataprepProgressReporter* ProgressReporter = InContext.ProgressReporterPtr.Get())
90   Если (ProgressReporter->IsWorkCancelled())
92     Объявляет — TArray<UObject*> ObjectsToDelete;
93     Перебор — for ( TWeakObjectPtr<UObject> WeakObjectPtr : OutAssets )
95       Если ( UObject* Object = WeakObjectPtr.Get() )
97         Вызывает ObjectsToDelete.Add( Object )
101     Вызывает FDataprepCoreUtils::PurgeObjects( MoveTemp( ObjectsToDelete ) )
103     Вызывает OutAssets.Empty()
105     Возвращает OutAssets
109 Перебор — for ( TWeakObjectPtr<UObject> WeakObjectPtr : OutAssets )
111   Если ( UObject* Object = WeakObjectPtr.Get() )
114     Вызывает Object->SetFlags( RF_Public )
119 Вызывает FDataprepCoreUtils::BuildAssets( OutAssets, InContext.ProgressReporterPtr )
121 Возвращает OutAssets
```

<a id="sym-187536"></a>

## UDataprepAssetProducers::AddProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetProducers.cpp, строка 124 · function

```
UDataprepContentProducer * UDataprepAssetProducers::AddProducer(UClass * ProducerClass)
```

AST · строки 124–128

```
126 Объявляет — constexpr bool bIsAutomated = false;
127 Возвращает AddProducer_Internal( ProducerClass, bIsAutomated )
```

<a id="sym-187537"></a>

## UDataprepAssetProducers::AddProducerAutomated

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetProducers.cpp, строка 130 · function

```
UDataprepContentProducer * UDataprepAssetProducers::AddProducerAutomated(UClass * ProducerClass)
```

AST · строки 130–134

```
132 Объявляет — constexpr bool bIsAutomated = true;
133 Возвращает AddProducer_Internal( ProducerClass, bIsAutomated )
```

<a id="sym-187538"></a>

## UDataprepAssetProducers::CopyProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetProducers.cpp, строка 136 · function

```
UDataprepContentProducer * UDataprepAssetProducers::CopyProducer(const UDataprepContentProducer * InProducer)
```

AST · строки 136–166

```
138 Если ( InProducer )
140   Объявляет — UDataprepContentProducer* Producer = DuplicateObject<UDataprepContentProducer>( InProducer, this );
141   Вызывает Producer->SetFlags( RF_Transactional )
143   Вызывает Producer->GetOnChanged().AddUObject(this, &UDataprepAssetProducers::OnProducerChanged)
145   Вызывает Producer->MarkPackageDirty()
147   Вызывает Modify()
149   Объявляет — int32 ProducerNextIndex = AssetProducers.Num();
150   Вызывает AssetProducers.Emplace( Producer, true )
152   Объявляет — bool bChangeAll = false;
153   Вызывает ValidateProducerChanges( ProducerNextIndex, bChangeAll )
155   Вызывает OnChanged.Broadcast( FDataprepAssetChangeType::ProducerAdded, ProducerNextIndex )
157   Если (bChangeAll)
159     Вызывает OnChanged.Broadcast( FDataprepAssetChangeType::ProducerModified, INDEX_NONE )
162   Возвращает Producer
165 Возвращает nullptr
```

<a id="sym-187539"></a>

## UDataprepAssetProducers::AddAssetProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetProducers.cpp, строка 168 · function

```
int32 UDataprepAssetProducers::AddAssetProducer(const FDataprepAssetProducer & AssetProducer)
```

AST · строки 168–184

```
170 Если ( AssetProducer.Producer )
172   Объявляет — UDataprepContentProducer* Producer = DuplicateObject<UDataprepContentProducer>(AssetProducer.Producer, this);
174   Вызывает Producer->GetOnChanged().AddUObject(this, &UDataprepAssetProducers::OnProducerChanged)
176   Вызывает Producer->MarkPackageDirty()
178   Вызывает Modify()
180   Возвращает AssetProducers.Emplace( Producer, AssetProducer.bIsEnabled, AssetProducer.SupersededBy )
183 Возвращает INDEX_NONE
```

<a id="sym-187540"></a>

## UDataprepAssetProducers::RemoveProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetProducers.cpp, строка 186 · function

```
bool UDataprepAssetProducers::RemoveProducer(int32 IndexToRemove)
```

AST · строки 186–273

```
188 Если ( AssetProducers.IsValidIndex( IndexToRemove ) )
191   Объявляет — bool bChangeAll = false;
194   Объявляет — TArray<int32> ProducersToRevisit;
195   Вызывает ProducersToRevisit.Reserve(AssetProducers.Num())
198   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Producers_RemoveProducer", "Remove Producer"));
200   Вызывает Modify()
202   Если (UDataprepContentProducer* Producer = AssetProducers[IndexToRemove].Producer)
204     Вызывает Producer->GetOnChanged().RemoveAll(this)
206     Вызывает Producer->PreEditChange(nullptr)
207     Вызывает Producer->Modify()
209     Вызывает DataprepCorePrivateUtils::DeleteRegisteredAsset(Producer)
211     Вызывает Producer->PostEditChange()
214   Вызывает AssetProducers.RemoveAt(IndexToRemove)
216   Если (AssetProducers.Num() == 1)
218     Записывает в AssetProducers[0].SupersededBy значение INDEX_NONE
220   Иначе
220     Если (AssetProducers.Num() > 1)
223       Цикл — for (int32 Index = 0; Index < AssetProducers.Num(); ++Index)
225         Объявляет — FDataprepAssetProducer& AssetProducer = AssetProducers[Index];
227         Если (AssetProducer.SupersededBy == IndexToRemove)
229           Записывает в AssetProducer.SupersededBy значение INDEX_NONE
230           Вызывает ProducersToRevisit.Add(Index)
232         Иначе
232           Если (AssetProducer.SupersededBy > IndexToRemove)
234             Операция — --AssetProducer.SupersededBy
239   Перебор — for (int32 ProducerIndex : ProducersToRevisit)
241     Объявляет — bool bLocalChangeAll = false;
242     Вызывает ValidateProducerChanges(ProducerIndex, bLocalChangeAll)
243     Обновляет bChangeAll операцией |= с bLocalChangeAll
247   Вызывает OnChanged.Broadcast( FDataprepAssetChangeType::ProducerRemoved, IndexToRemove )
250   Если ( bChangeAll )
252     Вызывает OnChanged.Broadcast( FDataprepAssetChangeType::ProducerModified, INDEX_NONE )
254   Иначе
256     Перебор — for( int32 ProducerIndex : ProducersToRevisit )
258       Вызывает OnChanged.Broadcast( FDataprepAssetChangeType::ProducerModified, ProducerIndex )
262   Возвращает true
265 Вызывает UE_LOGF( LogDataprepCore , Error , "The producer to remove is out of bound. (Passed index: %d, Number of producer: %d, DataprepAssetProducers: %ls)" , IndexToRemove , AssetProducers.Num() , *GetPathName() )
272 Возвращает false
```

<a id="sym-187541"></a>

## UDataprepAssetProducers::RemoveAllProducers

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetProducers.cpp, строка 275 · function

```
void UDataprepAssetProducers::RemoveAllProducers()
```

AST · строки 275–293

```
277 Перебор — for ( FDataprepAssetProducer& AssetProducer : AssetProducers )
279   Если ( UDataprepContentProducer* Producer = AssetProducer.Producer )
281     Вызывает Producer->GetOnChanged().RemoveAll( this )
283     Вызывает DataprepCorePrivateUtils::DeleteRegisteredAsset( Producer )
287 Вызывает Modify()
289 Вызывает AssetProducers.Empty( AssetProducers.Num() )
292 Вызывает OnChanged.Broadcast( FDataprepAssetChangeType::ProducerRemoved, INDEX_NONE )
```

<a id="sym-187542"></a>

## UDataprepAssetProducers::EnableProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetProducers.cpp, строка 295 · function

```
void UDataprepAssetProducers::EnableProducer(int32 Index,bool bValue)
```

AST · строки 295–306

```
297 Если ( AssetProducers.IsValidIndex( Index ) )
299   Вызывает Modify()
301   Записывает в AssetProducers[Index].bIsEnabled значение bValue
304   Вызывает OnChanged.Broadcast( FDataprepAssetChangeType::ProducerModified, Index )
```

<a id="sym-187543"></a>

## UDataprepAssetProducers::EnableAllProducers

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetProducers.cpp, строка 308 · function

```
bool UDataprepAssetProducers::EnableAllProducers(bool bValue)
```

AST · строки 308–325

```
310 Если ( AssetProducers.Num() > 0 )
312   Вызывает Modify()
314   Перебор — for( FDataprepAssetProducer& Producer : AssetProducers )
316     Записывает в Producer.bIsEnabled значение bValue
319   Вызывает OnChanged.Broadcast( FDataprepAssetChangeType::ProducerModified, INDEX_NONE )
321   Возвращает true
324 Возвращает false
```

<a id="sym-187544"></a>

## UDataprepAssetProducers::GetProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetProducers.cpp, строка 327 · function

```
const UDataprepContentProducer * UDataprepAssetProducers::GetProducer(int32 Index) const
```

AST · строки 327–342

```
329 Если ( AssetProducers.IsValidIndex( Index ) )
331   Возвращает AssetProducers[Index].Producer
334 Вызывает UE_LOGF(LogDataprepCore , Error , "The producer to retrive is out of bound. (Passed index: %d, Number of producer: %d, DataprepAssetProducers: %ls)" , Index , AssetProducers.Num() , *GetPathName() )
341 Возвращает nullptr
```

<a id="sym-187545"></a>

## UDataprepAssetProducers::OnProducerChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetProducers.cpp, строка 344 · function

```
void UDataprepAssetProducers::OnProducerChanged(const UDataprepContentProducer * InProducer)
```

AST · строки 344–368

```
346 Объявляет — int32 FoundIndex = 0;
347 Перебор — for( FDataprepAssetProducer& AssetProducer : AssetProducers )
349   Если ( AssetProducer.Producer == InProducer )
351     Выходит из ближайшего цикла или switch — break;
354   Операция — ++FoundIndex
358 Если ( FoundIndex < AssetProducers.Num() )
360   Вызывает Modify()
362   Объявляет — bool bChangeAll = false;
363   Вызывает ValidateProducerChanges( FoundIndex, bChangeAll )
366   Вызывает OnChanged.Broadcast( FDataprepAssetChangeType::ProducerModified, bChangeAll ? INDEX_NONE : FoundIndex )
```

<a id="sym-187546"></a>

## UDataprepAssetProducers::ValidateProducerChanges

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetProducers.cpp, строка 370 · function

```
void UDataprepAssetProducers::ValidateProducerChanges(int32 InIndex,bool & bChangeAll)
```

AST · строки 370–431

```
372 Записывает в bChangeAll значение false
374 Если ( AssetProducers.IsValidIndex( InIndex ) && AssetProducers.Num() > 1 )
376   Объявляет — FDataprepAssetProducer& InAssetProducer = AssetProducers[InIndex];
379   Если ( InAssetProducer.SupersededBy != INDEX_NONE )
381     Объявляет — FDataprepAssetProducer& SupersedingAssetProducer = AssetProducers[ InAssetProducer.SupersededBy ];
383     Если ( SupersedingAssetProducer.Producer != nullptr && !SupersedingAssetProducer.Producer->Supersede( InAssetProducer.Producer ) )
385       Записывает в InAssetProducer.SupersededBy значение INDEX_NONE
390   Объявляет — int32 SupersederIndex = 0;
391   Перебор — for( FDataprepAssetProducer& AssetProducer : AssetProducers )
393     Если ( AssetProducer.Producer != nullptr && AssetProducer.Producer != InAssetProducer.Producer && AssetProducer.bIsEnabled == true && AssetProducer.SupersededBy == INDEX_NONE && AssetProducer.Producer->Supersede( InAssetProducer.Producer ) )
400       Записывает в InAssetProducer.SupersededBy значение SupersederIndex
401       Выходит из ближайшего цикла или switch — break;
403     Операция — SupersederIndex++
408   Если ( InAssetProducer.Producer != nullptr )
410     Перебор — for( FDataprepAssetProducer& AssetProducer : AssetProducers )
412       Если ( AssetProducer.Producer != InAssetProducer.Producer )
414         Если ( AssetProducer.SupersededBy == InIndex )
416           Если ( !InAssetProducer.Producer->Supersede( AssetProducer.Producer ) )
418             Записывает в bChangeAll значение true
419             Записывает в AssetProducer.SupersededBy значение INDEX_NONE
422         Иначе
422           Если ( InAssetProducer.SupersededBy == INDEX_NONE && InAssetProducer.Producer->Supersede( AssetProducer.Producer ) )
424             Записывает в bChangeAll значение true
425             Записывает в AssetProducer.SupersededBy значение InIndex
```

<a id="sym-187547"></a>

## UDataprepAssetProducers::AddProducer_Internal

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepAssetProducers.cpp, строка 433 · function

```
UDataprepContentProducer * UDataprepAssetProducers::AddProducer_Internal(UClass * ProducerClass,bool bIsAutomated)
```

AST · строки 433–467

```
435 Если ( ProducerClass && ProducerClass->IsChildOf( UDataprepContentProducer::StaticClass() ) )
437   Вызывает Modify()
439   Объявляет — UDataprepContentProducer* Producer = NewObject< UDataprepContentProducer >( this, ProducerClass, NAME_None, RF_Transactional );
441   Если ( Producer->CanAddToProducersArray( bIsAutomated ) )
443     Вызывает Producer->GetOnChanged().AddUObject(this, &UDataprepAssetProducers::OnProducerChanged)
445     Объявляет — int32 ProducerNextIndex = AssetProducers.Num();
446     Вызывает AssetProducers.Emplace( Producer, true )
448     Объявляет — bool bChangeAll = false;
449     Вызывает ValidateProducerChanges( ProducerNextIndex, bChangeAll )
451     Вызывает OnChanged.Broadcast( FDataprepAssetChangeType::ProducerAdded, ProducerNextIndex )
453     Если (bChangeAll)
455       Вызывает OnChanged.Broadcast( FDataprepAssetChangeType::ProducerModified, INDEX_NONE )
458     Возвращает Producer
460   Иначе
462     Вызывает Producer->MarkAsGarbage()
466 Возвращает nullptr
```

<a id="sym-187548"></a>

## UDataprepConsumerUserData::GetMarker

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepContentConsumer.cpp, строка 16 · function

```
const FString & UDataprepConsumerUserData::GetMarker(const FString & MarkerName) const
```

Границы Ctags · строки 16–22

```
18 Объявляет — static FString NullString;
20 Объявляет — const FString* ValuePtr = Markers.Find(MarkerName);
21 Возвращает ValuePtr ? *ValuePtr : NullString
```

<a id="sym-187549"></a>

## UDataprepContentConsumer::UDataprepContentConsumer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepContentConsumer.cpp, строка 24 · function

```
UDataprepContentConsumer::UDataprepContentConsumer()
```

AST · строки 24–27

```
26 Записывает в TargetContentFolder значение FPaths::GetPath( GetOutermost()->GetPathName() )
```

<a id="sym-187550"></a>

## UDataprepContentConsumer::PostEditUndo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepContentConsumer.cpp, строка 29 · function

```
void UDataprepContentConsumer::PostEditUndo()
```

AST · строки 29–33

```
31 Вызывает Super::PostEditUndo()
32 Вызывает OnChanged.Broadcast()
```

<a id="sym-187551"></a>

## UDataprepContentConsumer::Consume

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepContentConsumer.cpp, строка 35 · function

```
bool UDataprepContentConsumer::Consume(const FDataprepConsumerContext & InContext)
```

AST · строки 35–69

```
37 Если (!InContext.WorldPtr.IsValid())
39   Возвращает false
42 Объявляет — bool bSuccessful = false;
44 Записывает в Context значение InContext
47 Если ( TargetContentFolder.IsEmpty() )
49   Записывает в TargetContentFolder значение FPaths::GetPath( GetOutermost()->GetPathName() )
52 Если ( Initialize() )
55   Вызывает AddDataprepAssetUserData()
56   Записывает в bSuccessful значение Run()
59 Вызывает Reset()
61 Вызывает Context.WorldPtr.Reset()
62 Вызывает Context.ProgressReporterPtr.Reset()
63 Вызывает Context.LoggerPtr.Reset()
64 Вызывает Context.Assets.Empty()
66 Записывает в Context значение FDataprepConsumerContext()
68 Возвращает bSuccessful
```

<a id="sym-187552"></a>

## UDataprepContentConsumer::SetTargetContentFolder

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepContentConsumer.cpp, строка 71 · function

```
bool UDataprepContentConsumer::SetTargetContentFolder(const FString & InTargetContentFolder,FText & OutFailureReason)
```

AST · строки 71–75

```
73 Объявляет — constexpr bool bIsAutomated = false;
74 Возвращает SetTargetContentFolderImplementation( InTargetContentFolder, OutFailureReason, bIsAutomated )
```

<a id="sym-187553"></a>

## UDataprepContentConsumer::SetTargetContentFolderAutomated

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepContentConsumer.cpp, строка 77 · function

```
bool UDataprepContentConsumer::SetTargetContentFolderAutomated(const FString & InTargetContentFolder,FText & OutFailureReason)
```

AST · строки 77–81

```
79 Объявляет — constexpr bool bIsAutomated = true;
80 Возвращает SetTargetContentFolderImplementation(InTargetContentFolder, OutFailureReason, bIsAutomated)
```

<a id="sym-187554"></a>

## UDataprepContentConsumer::SetTargetContentFolderImplementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepContentConsumer.cpp, строка 83 · function

```
bool UDataprepContentConsumer::SetTargetContentFolderImplementation(const FString & InTargetContentFolder,FText & OutFailureReason,const bool bIsAutomated)
```

AST · строки 83–109

```
85 Объявляет — bool bValidContentFolder = true;
87 Если (!InTargetContentFolder.IsEmpty())
90   Записывает в bValidContentFolder значение FPackageName::IsValidLongPackageName(InTargetContentFolder / TEXT("DummyPackageName"), false, &OutFailureReason)
93 Если (bValidContentFolder)
95   Вызывает Modify()
97   Записывает в TargetContentFolder значение !InTargetContentFolder.IsEmpty() ? InTargetContentFolder : FPaths::GetPath(GetOutermost()->GetPathName())
100   Если (TargetContentFolder[TargetContentFolder.Len() - 1] == L'/')
102     Вызывает TargetContentFolder.RemoveAt(TargetContentFolder.Len() - 1, 1)
105   Вызывает OnChanged.Broadcast()
108 Возвращает bValidContentFolder
```

<a id="sym-187555"></a>

## UDataprepContentConsumer::GetTargetPackagePath

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepContentConsumer.cpp, строка 111 · function

```
FString UDataprepContentConsumer::GetTargetPackagePath() const
```

AST · строки 111–134

```
113 Объявляет — FString TargetPackagePath(TargetContentFolder);
115 Если ( TargetPackagePath.IsEmpty() )
117   Записывает в TargetPackagePath значение TEXT("/Game/")
119 Иначе
119   Если ( TargetPackagePath.StartsWith( TEXT("/Content") ) )
121     Записывает в TargetPackagePath значение TargetPackagePath.Replace( TEXT("/Content"), TEXT("/Game") )
125 Объявляет — int32 Index = INDEX_NONE;
126 Вызывает TargetPackagePath.FindLastChar(L'/', Index)
127 Вызывает check(Index >= 0)
128 Если (Index == 0)
130   Вызывает TargetPackagePath.Append( TEXT("/") )
133 Возвращает TargetPackagePath
```

<a id="sym-187556"></a>

## UDataprepContentConsumer::SetLevelName

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepContentConsumer.cpp, строка 136 · function

```
bool UDataprepContentConsumer::SetLevelName(const FString & InLevelName,FText & OutFailureReason)
```

AST · строки 136–140

```
138 Объявляет — constexpr bool bIsAutomated = false;
139 Возвращает SetLevelNameImplementation( InLevelName, OutFailureReason, bIsAutomated )
```

<a id="sym-187557"></a>

## UDataprepContentConsumer::SetLevelNameAutomated

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepContentConsumer.cpp, строка 142 · function

```
bool UDataprepContentConsumer::SetLevelNameAutomated(const FString & InLevelName,FText & OutFailureReason)
```

AST · строки 142–146

```
144 Объявляет — constexpr bool bIsAutomated = true;
145 Возвращает SetLevelNameImplementation( InLevelName, OutFailureReason, bIsAutomated )
```

<a id="sym-187558"></a>

## UDataprepContentConsumer::SetLevelNameImplementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepContentConsumer.cpp, строка 148 · function

```
bool UDataprepContentConsumer::SetLevelNameImplementation(const FString & InLevelName,FText & OutFailureReason,const bool bIsAutomated)
```

AST · строки 148–153

```
150 Записывает в OutFailureReason значение LOCTEXT("DataprepContentConsumer_SetLevelName", "Not implemented")
151 Вызывает ensure( false )
152 Возвращает false
```

<a id="sym-187559"></a>

## UDataprepContentConsumer::AddDataprepAssetUserData

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepContentConsumer.cpp, строка 155 · function

```
void UDataprepContentConsumer::AddDataprepAssetUserData()
```

AST · строки 155–198

```
157 Объявляет — UDataprepAssetInterface* DataprepAssetInterface = Cast<UDataprepAssetInterface>( GetOuter() );
158 Вызывает check( DataprepAssetInterface )
160 Объявляет — auto AddUserData = [&DataprepAssetInterface](UObject* Object) { if (Object && Object->GetClass()->ImplementsInterface( UInterface_AssetUserData::StaticClass() ) ) { if(IInterface_AssetUserData* AssetUserDataInterface = Cast< IInterface_AssetUserData >(Object)) { UDataprepAssetUserData* DataprepAssetUserData = AssetUserDataInterface->GetAssetUserData< UDataprepAssetUserData >(); if(!DataprepAssetUserData) { EObjectFlags Flags = RF_Public /*| RF_Transactional*/; // RF_Transactional Disabled as it can cause a crash in the transaction system for blueprints DataprepAssetUserData = NewObject< UDataprepAssetUserData >( Object, NAME_None, Flags ); AssetUserDataInterface->AddAssetUserData( DataprepAssetUserData ); } DataprepAssetUserData->DataprepAssetPtr = DataprepAssetInterface; } } };
183 Перебор — for( TWeakObjectPtr< UObject >& AssetPtr : Context.Assets )
185   Вызывает AddUserData( AssetPtr.Get() )
188 Объявляет — TArray< AActor* > ActorsInWorld;
189 Вызывает FDataprepCoreUtils::GetActorsFromWorld( Context.WorldPtr.Get(), ActorsInWorld )
191 Перебор — for( AActor* Actor : ActorsInWorld )
193   Если ( Actor )
195     Вызывает AddUserData( Actor->GetRootComponent() )
```

<a id="sym-187560"></a>

## UDataprepContentConsumer::AddDataprepAssetUserData::__anon677b20690102

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepContentConsumer.cpp, строка 161 · function

```
UDataprepContentConsumer::AddDataprepAssetUserData::__anon677b20690102(UObject* Object)
```

Лямбда AST · строки 161–180

```
160 Захват лямбды — [&DataprepAssetInterface]
162 Если (Object && Object->GetClass()->ImplementsInterface( UInterface_AssetUserData::StaticClass() ) )
164   Если (IInterface_AssetUserData* AssetUserDataInterface = Cast< IInterface_AssetUserData >(Object))
166     Объявляет — UDataprepAssetUserData* DataprepAssetUserData = AssetUserDataInterface->GetAssetUserData< UDataprepAssetUserData >();
168     Если (!DataprepAssetUserData)
170       Объявляет — EObjectFlags Flags = RF_Public /*| RF_Transactional*/;
172       Записывает в DataprepAssetUserData значение NewObject< UDataprepAssetUserData >( Object, NAME_None, Flags )
174       Вызывает AssetUserDataInterface->AddAssetUserData( DataprepAssetUserData )
177     Записывает в DataprepAssetUserData->DataprepAssetPtr значение DataprepAssetInterface
```

<a id="sym-187561"></a>

## UDataprepContentProducer::GetNamespace

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepContentProducer.cpp, строка 18 · function

```
FString UDataprepContentProducer::GetNamespace() const
```

AST · строки 18–21

```
20 Возвращает DefaultNamespace
```

<a id="sym-187562"></a>

## UDataprepContentProducer::Produce

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepContentProducer.cpp, строка 23 · function

```
bool UDataprepContentProducer::Produce(const FDataprepProducerContext & InContext,TArray<TWeakObjectPtr<UObject>> & OutAssets)
```

AST · строки 23–118

```
25 Записывает в Context значение InContext
27 Если ( !IsValid() || !Initialize() )
29   Вызывает Terminate()
30   Возвращает false
33 Объявляет — TSet< AActor* > ExistingActors;
34 Вызывает ExistingActors.Reserve( Context.WorldPtr->GetCurrentLevel()->Actors.Num() )
37 Объявляет — const EActorIteratorFlags Flags = EActorIteratorFlags::SkipPendingKill;
38 Цикл — for (TActorIterator<AActor> It(Context.WorldPtr.Get(), AActor::StaticClass(), Flags); It; ++It)
40   Если (*It != nullptr)
42     Вызывает ExistingActors.Add( *It )
47 Объявляет — int32 LastAssetCount = OutAssets.Num();
49 Если (!Execute( OutAssets ))
51   Вызывает Terminate()
52   Возвращает false
57 Объявляет — TSet< UPackage* > PackagesToCheck;
58 Цикл — for(int32 Index = LastAssetCount; Index < OutAssets.Num(); ++Index)
60   Если (UObject* Asset = OutAssets[Index].Get())
63     Объявляет — FString PackageName = Asset->GetOutermost()->GetName();
64     Объявляет — FString AssetName = Asset->GetName();
65     Если (AssetName != FPaths::GetBaseFilename(PackageName))
67       Объявляет — UPackage* NewPackage = NewObject<UPackage>( nullptr, *FPaths::Combine( PackageName, AssetName ), Asset->GetOutermost()->GetFlags() );
68       Вызывает NewPackage->FullyLoad()
70       Вызывает Asset->Rename( nullptr, NewPackage, REN_NonTransactional | REN_DontCreateRedirectors )
73     Если ( ULevelSequence* LevelSequence = Cast<ULevelSequence>(Asset) )
75       Вызывает PackagesToCheck.Add( LevelSequence->GetOutermost() )
77     Иначе
77       Если ( ULevelVariantSets* ThisLevelVariantSets = Cast<ULevelVariantSets>(Asset) )
79         Вызывает PackagesToCheck.Add( ThisLevelVariantSets->GetOutermost() )
85 Объявляет — TMap< FSoftObjectPath, FSoftObjectPath > ActorRedirectorMap;
88 Объявляет — const FString Namespace = GetNamespace();
90 Если (Namespace.Len() > 0)
92   Цикл — for (TActorIterator<AActor> It(Context.WorldPtr.Get(), AActor::StaticClass(), Flags); It; ++It)
94     Если (*It != nullptr && ExistingActors.Find(*It) == nullptr)
96       Объявляет — AActor* Actor = *It;
98       Объявляет — FSoftObjectPath PreviousActorSoftPath(Actor);
100       Объявляет — const FString ActorName = Namespace + TEXT("_") + Actor->GetName();
101       Вызывает FDataprepCoreUtils::RenameObject(Actor, *ActorName)
103       Вызывает ActorRedirectorMap.Emplace(PreviousActorSoftPath, Actor)
109 Если (PackagesToCheck.Num() > 0)
111   Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
112   Вызывает AssetTools.RenameReferencingSoftObjectPaths( PackagesToCheck.Array(), ActorRedirectorMap )
115 Вызывает Terminate()
117 Возвращает true
```

<a id="sym-187563"></a>

## DEFINE_LOG_CATEGORY

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreLogCategory.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogDataprepCore)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-187564"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreLogCategory.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogDataprepCore,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-187565"></a>

## FDataprepCoreModule::StartupModule

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreModule.cpp, строка 12 · function

```
void FDataprepCoreModule::StartupModule()
```

AST · строки 12–18

```
14 Вызывает IFileManager::Get().MakeDirectory( *DataprepCorePrivateUtils::GetRootTemporaryDir(), true )
17 Вызывает FPackageName::RegisterMountPoint( DataprepCorePrivateUtils::GetRootPackagePath() + TEXT("/"), DataprepCorePrivateUtils::GetRootTemporaryDir() )
```

<a id="sym-187566"></a>

## FDataprepCoreModule::ShutdownModule

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreModule.cpp, строка 20 · function

```
void FDataprepCoreModule::ShutdownModule()
```

AST · строки 20–24

```
23 Вызывает FPackageName::UnRegisterMountPoint( DataprepCorePrivateUtils::GetRootPackagePath() + TEXT("/"), DataprepCorePrivateUtils::GetRootTemporaryDir() )
```

<a id="sym-187567"></a>

## DataprepCorePrivateUtils::DeleteRegisteredAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCorePrivateUtils.cpp, строка 25 · function

```
void DataprepCorePrivateUtils::DeleteRegisteredAsset(UObject * Asset)
```

AST · строки 25–37

```
27 Если (Asset != nullptr)
29   Вызывает FDataprepCoreUtils::MoveToTransientPackage( Asset )
31   Вызывает Asset->ClearFlags(RF_Standalone | RF_Public)
32   Вызывает Asset->RemoveFromRoot()
33   Вызывает Asset->MarkAsGarbage()
35   Вызывает FAssetRegistryModule::AssetDeleted( Asset )
```

<a id="sym-187568"></a>

## DataprepCorePrivateUtils::GetRootTemporaryDir

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCorePrivateUtils.cpp, строка 40 · function

```
const FString & DataprepCorePrivateUtils::GetRootTemporaryDir()
```

Границы Ctags · строки 40–44

```
42 Объявляет — static FString RootTemporaryDir = FPaths::Combine(FPaths::ProjectIntermediateDir(), TEXT("DataprepTemp") );
43 Возвращает RootTemporaryDir
```

<a id="sym-187569"></a>

## DataprepCorePrivateUtils::GetRootPackagePath

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCorePrivateUtils.cpp, строка 46 · function

```
const FString & DataprepCorePrivateUtils::GetRootPackagePath()
```

Границы Ctags · строки 46–50

```
48 Объявляет — static FString RootPackagePath( TEXT("/DataprepTransient") );
49 Возвращает RootPackagePath
```

<a id="sym-187570"></a>

## DataprepCorePrivateUtils::LogMessage

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCorePrivateUtils.cpp, строка 52 · function

```
void DataprepCorePrivateUtils::LogMessage(EMessageSeverity::Type Severity,const FText & Message,const FText & NotificationText)
```

AST · строки 52–65

```
54 Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
56 Объявляет — TSharedPtr<IMessageLogListing> LogListing = MessageLogModule.GetLogListing( TEXT("DataprepCore") );
57 Вызывает LogListing->SetLabel( LOCTEXT("MessageLogger", "Dataprep Core") )
59 Вызывает LogListing->AddMessage( FTokenizedMessage::Create( Severity, Message ), /*bMirrorToOutputLog*/ true )
61 Если ( !NotificationText.IsEmpty() )
63   Вызывает LogListing->NotifyIfAnyMessages( NotificationText, EMessageSeverity::Info)
```

<a id="sym-187571"></a>

## DataprepCorePrivateUtils::BuildStaticMeshes

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCorePrivateUtils.cpp, строка 67 · function

```
void DataprepCorePrivateUtils::BuildStaticMeshes(TSet<UStaticMesh * > & StaticMeshes,TFunction<bool (UStaticMesh *)> ProgressFunction,bool bForceBuild)
```

AST · строки 67–173

```
69 Объявляет — TArray<UStaticMesh*> BuiltMeshes;
70 Вызывает BuiltMeshes.Reserve( StaticMeshes.Num() )
72 Если (bForceBuild)
74   Вызывает BuiltMeshes.Append( StaticMeshes.Array() )
76 Иначе
78   Перебор — for(UStaticMesh* StaticMesh : StaticMeshes)
80     Если (StaticMesh && (!StaticMesh->GetRenderData() || !StaticMesh->GetRenderData()->IsInitialized()))
82       Вызывает BuiltMeshes.Add( StaticMesh )
87 Если (BuiltMeshes.Num() > 0)
90   Вызывает BuiltMeshes.Sort( [](const UStaticMesh& Lhs, const UStaticMesh& Rhs) { int32 LhsVerticesNum = Lhs.IsMeshDescriptionValid(0) ? Lhs.GetMeshDescription(0)->Vertices().Num() : 0; int32 RhsVerticesNum = Rhs.IsMeshDescriptionValid(0) ? Rhs.GetMeshDescription(0)->Vertices().Num() : 0; return LhsVerticesNum > RhsVerticesNum; } )
100   Объявляет — TArray< TArray<FMeshBuildSettings> > StaticMeshesSettings;
101   Вызывает StaticMeshesSettings.Reserve( BuiltMeshes.Num() )
104   Перебор — for (UStaticMesh* StaticMesh : BuiltMeshes)
106     Объявляет — int32 NumSourceModels = StaticMesh->GetNumSourceModels();
107     Объявляет — TArray<FMeshBuildSettings> BuildSettings;
108     Вызывает BuildSettings.Reserve(NumSourceModels)
110     Цикл — for(int32 Index = 0; Index < NumSourceModels; ++Index)
112       Объявляет — FStaticMeshSourceModel& SourceModel = StaticMesh->GetSourceModel(Index);
114       Вызывает BuildSettings.Add( SourceModel.BuildSettings )
116       Если (FMeshDescription* MeshDescription = StaticMesh->GetMeshDescription(Index))
118         Объявляет — FStaticMeshAttributes Attributes(*MeshDescription);
119         Если (SourceModel.BuildSettings.DstLightmapIndex != -1)
121           Объявляет — TVertexInstanceAttributesConstRef<FVector2f> VertexInstanceUVs = Attributes.GetVertexInstanceUVs();
123           Обновляет SourceModel.BuildSettings.bGenerateLightmapUVs операцией |= с VertexInstanceUVs.IsValid() && VertexInstanceUVs.GetNumChannels() > SourceModel.BuildSettings.SrcLightmapIndex
125         Иначе
127           Записывает в SourceModel.BuildSettings.bGenerateLightmapUVs значение false
130         Записывает в SourceModel.BuildSettings.bRecomputeNormals значение !(Attributes.GetVertexInstanceNormals().IsValid() && Attributes.GetVertexInstanceNormals().GetNumChannels() > 0)
131         Записывает в SourceModel.BuildSettings.bRecomputeTangents значение false
132         Записывает в SourceModel.BuildSettings.DistanceFieldResolutionScale значение 0
138       Вызывает StaticMesh->ClearMeshDescription(Index)
141     Вызывает StaticMeshesSettings.Add(MoveTemp(BuildSettings))
145   Объявляет — ELogVerbosity::Type PrevLogStaticMeshVerbosity = LogStaticMesh.GetVerbosity();
146   Вызывает LogStaticMesh.SetVerbosity( ELogVerbosity::Error )
148   Вызывает UStaticMesh::BatchBuild(BuiltMeshes, true, ProgressFunction)
151   Вызывает LogStaticMesh.SetVerbosity( PrevLogStaticMeshVerbosity )
153   Цикл — for(int32 Index = 0; Index < BuiltMeshes.Num(); ++Index)
155     Объявляет — UStaticMesh* StaticMesh = BuiltMeshes[Index];
156     Объявляет — TArray<FMeshBuildSettings>& PrevBuildSettings = StaticMeshesSettings[Index];
158     Объявляет — int32 NumSourceModels = StaticMesh->GetNumSourceModels();
159     Цикл — for(int32 SourceModelIndex = 0; SourceModelIndex < NumSourceModels; ++SourceModelIndex)
161       Записывает в StaticMesh->GetSourceModel(SourceModelIndex).BuildSettings значение PrevBuildSettings[SourceModelIndex]
164     Если (FStaticMeshRenderData* RenderData = StaticMesh->GetRenderData())
166       Перебор — for ( FStaticMeshLODResources& LODResources : RenderData->LODResources )
168         Записывает в LODResources.bHasColorVertexData значение true
```

<a id="sym-187572"></a>

## DataprepCorePrivateUtils::BuildStaticMeshes::__anon9096b7d70102

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCorePrivateUtils.cpp, строка 92 · function

```
DataprepCorePrivateUtils::BuildStaticMeshes::__anon9096b7d70102(const UStaticMesh& Lhs, const UStaticMesh& Rhs)
```

Лямбда AST · строки 92–97

```
91 Захват лямбды — []
93 Объявляет — int32 LhsVerticesNum = Lhs.IsMeshDescriptionValid(0) ? Lhs.GetMeshDescription(0)->Vertices().Num() : 0;
94 Объявляет — int32 RhsVerticesNum = Rhs.IsMeshDescriptionValid(0) ? Rhs.GetMeshDescription(0)->Vertices().Num() : 0;
96 Возвращает LhsVerticesNum > RhsVerticesNum
```

<a id="sym-187573"></a>

## DataprepCorePrivateUtils::ClearAssets

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCorePrivateUtils.cpp, строка 175 · function

```
void DataprepCorePrivateUtils::ClearAssets(const TArray<TWeakObjectPtr<UObject>> & Assets)
```

AST · строки 175–185

```
177 Перебор — for(const TWeakObjectPtr<UObject>& ObjectPtr : Assets)
179   Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(ObjectPtr.Get()))
181     Вызывает StaticMesh->PreEditChange( nullptr )
182     Вызывает StaticMesh->SetRenderData( nullptr )
```

<a id="sym-187574"></a>

## DataprepCorePrivateUtils::CompileMaterial

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCorePrivateUtils.cpp, строка 187 · function

```
void DataprepCorePrivateUtils::CompileMaterial(UMaterialInterface * MaterialInterface)
```

AST · строки 187–224

```
189 Если (MaterialInterface == nullptr)
191   Завершает вызов без значения
194 Объявляет — FMaterialUpdateContext MaterialUpdateContext;
196 Вызывает MaterialUpdateContext.AddMaterialInterface( MaterialInterface )
198 Если ( UMaterialInstanceConstant* ConstantMaterialInstance = Cast< UMaterialInstanceConstant >( MaterialInterface ) )
201   Если ( ConstantMaterialInstance->BasePropertyOverrides.bOverride_BlendMode == true )
203     Вызывает ConstantMaterialInstance->ForceRecompileForRendering()
205   Иначе
208     Объявляет — FStaticParameterSet StaticParameters;
209     Вызывает ConstantMaterialInstance->GetStaticParameterValues( StaticParameters )
211     Перебор — for ( FStaticSwitchParameter& Switch : StaticParameters.StaticSwitchParameters )
213       Если ( Switch.bOverride )
215         Вызывает ConstantMaterialInstance->ForceRecompileForRendering()
216         Выходит из ближайшего цикла или switch — break;
222 Вызывает MaterialInterface->PreEditChange( nullptr )
223 Вызывает MaterialInterface->PostEditChange()
```

<a id="sym-187575"></a>

## DataprepCorePrivateUtils::Analytics::RecipeExecuted

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCorePrivateUtils.cpp, строка 226 · function

```
void DataprepCorePrivateUtils::Analytics::RecipeExecuted(UDataprepAssetInterface * InDataprepAsset)
```

Границы Ctags · строки 226–250

```
228 Если ( FEngineAnalytics::IsAvailable() )
230   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
232   Вызывает EventAttributes.Emplace( TEXT("EngineVersion"), FEngineVersion::Current().ToString( EVersionComponent::Patch ) )
234   Объявляет — const TArray<UDataprepActionAsset*>& Actions = InDataprepAsset->GetActions();
235   Объявляет — int32 NumStepsTotal = 0;
237   Перебор — for( const UDataprepActionAsset* Action : Actions )
239     Обновляет NumStepsTotal операцией += с Action->GetStepsCount()
242   Вызывает EventAttributes.Emplace( TEXT("ActionsCount"), Actions.Num() )
243   Вызывает EventAttributes.Emplace( TEXT("StepsCount"), NumStepsTotal )
245   Объявляет — const bool bIsDataprepInstance = InDataprepAsset->IsA<UDataprepAssetInstance>();
246   Объявляет — const FString EventText = bIsDataprepInstance ? TEXT("Editor.Dataprep.Executed.Instance") : TEXT("Editor.Dataprep.Executed.Asset");
248   Вызывает FEngineAnalytics::GetProvider().RecordEvent( EventText, EventAttributes )
```

<a id="sym-187576"></a>

## DataprepCorePrivateUtils::Analytics::DataprepAssetCreated

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCorePrivateUtils.cpp, строка 252 · function

```
void DataprepCorePrivateUtils::Analytics::DataprepAssetCreated(UDataprepAssetInterface * InDataprepAsset)
```

Границы Ctags · строки 252–265

```
254 Если ( FEngineAnalytics::IsAvailable() )
256   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
258   Вызывает EventAttributes.Emplace( TEXT("EngineVersion"), FEngineVersion::Current().ToString( EVersionComponent::Patch ) )
260   Объявляет — const bool bIsDataprepInstance = InDataprepAsset->IsA<UDataprepAssetInstance>();
261   Объявляет — const FString EventText = bIsDataprepInstance ? TEXT("Editor.Dataprep.Created.Instance") : TEXT("Editor.Dataprep.Created.Asset");
263   Вызывает FEngineAnalytics::GetProvider().RecordEvent( EventText, EventAttributes )
```

<a id="sym-187577"></a>

## DataprepCorePrivateUtils::Analytics::DataprepEditorOpened

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCorePrivateUtils.cpp, строка 267 · function

```
void DataprepCorePrivateUtils::Analytics::DataprepEditorOpened(UDataprepAssetInterface * InDataprepAsset)
```

Границы Ctags · строки 267–277

```
269 Если ( FEngineAnalytics::IsAvailable() )
271   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
273   Вызывает EventAttributes.Emplace( TEXT("EngineVersion"), FEngineVersion::Current().ToString( EVersionComponent::Patch ) )
275   Вызывает FEngineAnalytics::GetProvider().RecordEvent( TEXT("Editor.Dataprep.EditorOpened"), EventAttributes )
```

<a id="sym-187578"></a>

## DataprepCorePrivateUtils::Analytics::ExecuteTriggered

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCorePrivateUtils.cpp, строка 279 · function

```
void DataprepCorePrivateUtils::Analytics::ExecuteTriggered(UDataprepAssetInterface * InDataprepAsset)
```

Границы Ctags · строки 279–289

```
281 Если ( FEngineAnalytics::IsAvailable() )
283   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
285   Вызывает EventAttributes.Emplace( TEXT("EngineVersion"), FEngineVersion::Current().ToString( EVersionComponent::Patch ) )
287   Вызывает FEngineAnalytics::GetProvider().RecordEvent( TEXT("Editor.Dataprep.ExecuteTriggered"), EventAttributes )
```

<a id="sym-187579"></a>

## DataprepCorePrivateUtils::Analytics::ImportTriggered

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCorePrivateUtils.cpp, строка 291 · function

```
void DataprepCorePrivateUtils::Analytics::ImportTriggered(UDataprepAssetInterface * InDataprepAsset)
```

Границы Ctags · строки 291–301

```
293 Если ( FEngineAnalytics::IsAvailable() )
295   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
297   Вызывает EventAttributes.Emplace( TEXT("EngineVersion"), FEngineVersion::Current().ToString( EVersionComponent::Patch ) )
299   Вызывает FEngineAnalytics::GetProvider().RecordEvent( TEXT("Editor.Dataprep.ImportTriggered"), EventAttributes )
```

<a id="sym-187580"></a>

## DataprepCorePrivateUtils::Analytics::CommitTriggered

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCorePrivateUtils.cpp, строка 303 · function

```
void DataprepCorePrivateUtils::Analytics::CommitTriggered(UDataprepAssetInterface * InDataprepAsset)
```

Границы Ctags · строки 303–313

```
305 Если ( FEngineAnalytics::IsAvailable() )
307   Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
309   Вызывает EventAttributes.Emplace( TEXT("EngineVersion"), FEngineVersion::Current().ToString( EVersionComponent::Patch ) )
311   Вызывает FEngineAnalytics::GetProvider().RecordEvent( TEXT("Editor.Dataprep.CommitTriggered"), EventAttributes )
```

<a id="sym-187581"></a>

## DataprepCoreUtilsPrivate::GetActorsFromWorld

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 49 · function

```
void DataprepCoreUtilsPrivate::GetActorsFromWorld(const UWorld * World,TArray<ArrayOfClass * > & OutActors)
```

AST · строки 49–79

```
51 Если ( World != nullptr )
53   Объявляет — int32 ActorsCount = 0;
54   Перебор — for ( ULevel* Level : World->GetLevels() )
56     Обновляет ActorsCount операцией += с Level->Actors.Num()
59   Вызывает OutActors.Reserve( ActorsCount )
61   Перебор — for ( ULevel* Level : World->GetLevels() )
63     Перебор — for ( AActor* Actor : Level->Actors )
65       Объявляет — const bool bIsValidActor = IsValid(Actor) && Actor->IsEditable() && !Actor->IsTemplate() && !FActorEditorUtils::IsABuilderBrush( Actor ) && !Actor->IsA( AWorldSettings::StaticClass() ) && !Actor->HasAnyFlags( RF_Transient );
72       Если ( bIsValidActor )
74         Вызывает OutActors.Add( Actor )
```

<a id="sym-187582"></a>

## FDataprepCoreUtils::GetDataprepAssetOfObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 83 · function

```
UDataprepAsset * FDataprepCoreUtils::GetDataprepAssetOfObject(UObject * Object)
```

AST · строки 83–95

```
85 Цикл с условием — while ( Object )
87   Если ( UDataprepAsset::StaticClass() == Object->GetClass() )
89     Возвращает static_cast<UDataprepAsset*>( Object )
91   Записывает в Object значение Object->GetOuter()
94 Возвращает nullptr
```

<a id="sym-187583"></a>

## FDataprepCoreUtils::GetDataprepActionAssetOf

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 97 · function

```
UDataprepActionAsset * FDataprepCoreUtils::GetDataprepActionAssetOf(UObject * Object)
```

AST · строки 97–109

```
99 Цикл с условием — while (Object)
101   Если (UDataprepActionAsset::StaticClass() == Object->GetClass())
103     Возвращает static_cast<UDataprepActionAsset*>(Object)
105   Записывает в Object значение Object->GetOuter()
108 Возвращает nullptr
```

<a id="sym-187584"></a>

## FDataprepCoreUtils::PurgeObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 111 · function

```
void FDataprepCoreUtils::PurgeObjects(TArray<UObject * > InObjects)
```

AST · строки 111–208

```
113 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDataprepCoreUtils::PurgeObjects)
116 Объявляет — TSet<UObject*> ObjectsSet;
117 Вызывает ObjectsSet.Reserve( InObjects.Num() )
118 Вызывает ObjectsSet.Append( InObjects )
119 Объявляет — TArray<UObject*> Objects( ObjectsSet.Array() );
121 Объявляет — TArray<UObject*> ObjectsToPurge;
122 Вызывает ObjectsToPurge.Reserve( Objects.Num() )
123 Ветка препроцессора — #if WITH_EDITOR
124   Объявляет — TArray<UObject*> PublicObjectsToPurge;
125   Вызывает PublicObjectsToPurge.Reserve( Objects.Num() )
128 Объявляет — auto MakeObjectPurgeable = [&ObjectsToPurge](UObject* InObject) { #if WITH_EDITOR if ( InObject->IsAsset() ) { GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset( InObject ); } #endif // WITH_EDITOR if ( InObject->IsRooted() ) { InObject->RemoveFromRoot(); } InObject->ClearFlags( RF_Public | RF_Standalone ); InObject->MarkAsGarbage(); ObjectsToPurge.Add( InObject ); };
146 Объявляет — auto MakeSourceObjectPurgeable = [MakeObjectPurgeable](UObject* InSourceObject) { MakeObjectPurgeable( InSourceObject ); ForEachObjectWithOuter( InSourceObject, [MakeObjectPurgeable](UObject* InObject) { MakeObjectPurgeable( InObject ); }); };
156 Объявляет — ELogVerbosity::Type PrevLogStaticMeshVerbosity = LogStaticMesh.GetVerbosity();
157 Вызывает LogStaticMesh.SetVerbosity( ELogVerbosity::Error )
158 Перебор — for ( UObject* Object : Objects )
160   Если (Object)
162     Ветка препроцессора — #if WITH_EDITOR
168       Если ( Object->HasAnyFlags( RF_Public ) )
170         Вызывает PublicObjectsToPurge.Add( Object )
174     Вызывает MakeSourceObjectPurgeable( Object )
178 Вызывает LogStaticMesh.SetVerbosity( PrevLogStaticMeshVerbosity )
186 Ветка препроцессора — #if WITH_EDITOR
187   Если ( PublicObjectsToPurge.Num() > 0 )
193     Объявляет — FGlobalComponentRecreateRenderStateContext RefreshRendering;
194     Вызывает ObjectTools::ForceReplaceReferences(nullptr, PublicObjectsToPurge)
197     Вызывает FlushRenderingCommands()
202 Если ( ObjectsToPurge.Num() > 0 )
204   Вызывает FlushRenderingCommands()
206   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
```

<a id="sym-187585"></a>

## FDataprepCoreUtils::PurgeObjects::__anon6293411c0102

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 129 · function

```
FDataprepCoreUtils::PurgeObjects::__anon6293411c0102(UObject* InObject)
```

Лямбда AST · строки 129–144

```
128 Захват лямбды — [&ObjectsToPurge]
130 Ветка препроцессора — #if WITH_EDITOR
131   Если ( InObject->IsAsset() )
133     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseAllEditorsForAsset( InObject )
136 Если ( InObject->IsRooted() )
138   Вызывает InObject->RemoveFromRoot()
141 Вызывает InObject->ClearFlags( RF_Public | RF_Standalone )
142 Вызывает InObject->MarkAsGarbage()
143 Вызывает ObjectsToPurge.Add( InObject )
```

<a id="sym-187586"></a>

## FDataprepCoreUtils::PurgeObjects::__anon6293411c0202

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 147 · function

```
FDataprepCoreUtils::PurgeObjects::__anon6293411c0202(UObject* InSourceObject)
```

Лямбда AST · строки 147–153

```
146 Захват лямбды — [MakeObjectPurgeable]
148 Вызывает MakeObjectPurgeable( InSourceObject )
149 Вызывает ForEachObjectWithOuter( InSourceObject, [MakeObjectPurgeable](UObject* InObject) { MakeObjectPurgeable( InObject ); })
```

<a id="sym-187587"></a>

## FDataprepCoreUtils::PurgeObjects::__anon6293411c0202::__anon6293411c0302

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 150 · function

```
FDataprepCoreUtils::PurgeObjects::__anon6293411c0202::__anon6293411c0302(UObject* InObject)
```

Лямбда AST · строки 150–152

```
149 Захват лямбды — [MakeObjectPurgeable]
151 Вызывает MakeObjectPurgeable( InObject )
```

<a id="sym-187588"></a>

## FDataprepCoreUtils::IsAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 210 · function

```
bool FDataprepCoreUtils::IsAsset(UObject * Object)
```

AST · строки 210–221

```
212 Объявляет — const bool bHasValidObjectFlags = Object && IsValidChecked(Object) && !Object->HasAnyFlags(RF_ClassDefaultObject) && Object->HasAnyFlags(RF_Public);
214 Если (!bHasValidObjectFlags)
217   Возвращает Object && (Object->IsA<UStaticMesh>() || Object->IsA<UMaterialInterface>() || Object->IsA<UTexture>() || Object->IsA<ULevelSequence>() || Object->IsAsset())
220 Возвращает true
```

<a id="sym-187589"></a>

## FDataprepCoreUtils::ExecuteDataprep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 223 · function

```
bool FDataprepCoreUtils::ExecuteDataprep(UDataprepAssetInterface * DataprepAssetInterface,const TSharedPtr<IDataprepLogger> & Logger,const TSharedPtr<IDataprepProgressReporter> & Reporter)
```

AST · строки 223–383

```
225 Если ( DataprepAssetInterface != nullptr )
228   Объявляет — static FString RelativeTempFolder = FString::FromInt( FPlatformProcess::GetCurrentProcessId() ) / FGuid::NewGuid().ToString();
229   Объявляет — static FString TransientContentFolder = DataprepCorePrivateUtils::GetRootPackagePath() / RelativeTempFolder;
232   Объявляет — FName UniqueWorldName = MakeUniqueObjectName( GetTransientPackage(), UWorld::StaticClass(), FName( *( LOCTEXT("TransientWorld", "Preview").ToString() ) ) );
233   Объявляет — TStrongObjectPtr<UWorld> TransientWorld = TStrongObjectPtr<UWorld>( NewObject<UWorld>( GetTransientPackage(), UniqueWorldName ) );
234   Записывает в TransientWorld->WorldType значение EWorldType::EditorPreview
236   Объявляет — FWorldContext& WorldContext = GEngine->CreateNewWorldContext( TransientWorld->WorldType );
237   Вызывает WorldContext.SetCurrentWorld( TransientWorld.Get() )
239   Вызывает TransientWorld->InitializeNewWorld( UWorld::InitializationValues() .AllowAudioPlayback( false ) .CreatePhysicsScene( false ) .RequiresHitProxies( false ) .CreateNavigation( false ) .CreateAISystem( false ) .ShouldSimulatePhysics( false ) .SetTransactional( false ) )
249   Объявляет — TArray<TWeakObjectPtr<UObject>> Assets;
251   Объявляет — FText DataprepAssetTextName = FText::FromString( DataprepAssetInterface->GetName() );
252   Объявляет — FText TaskDescription = FText::Format( LOCTEXT("ExecutingDataprepAsset", "Executing Dataprep Asset \"{0}\" ..."), DataprepAssetTextName );
253   Объявляет — FDataprepWorkReporter ProgressTask( Reporter, TaskDescription, 3.0f, 1.0f );
255   Объявляет — bool bSuccessfulExecute = true;
260   Объявляет — UPackage* TransientPackage = NewObject<UPackage>( nullptr, *TransientContentFolder, RF_Transient );
261   Вызывает TransientPackage->FullyLoad()
263   Объявляет — TSharedPtr<FDataprepCoreUtils::FDataprepFeedbackContext> FeedbackContext = MakeShared<FDataprepCoreUtils::FDataprepFeedbackContext>();
265   Объявляет — FDataprepProducerContext Context;
266   Вызывает Context.SetWorld( TransientWorld.Get() ) .SetRootPackage( TransientPackage ) .SetLogger( Logger ) .SetProgressReporter( Reporter )
271   Объявляет — FText Message = FText::Format( LOCTEXT("Running_Producers", "Running \"{0}\'s Producers ..."), DataprepAssetTextName );
272   Вызывает ProgressTask.ReportNextStep( Message )
273   Записывает в Assets значение DataprepAssetInterface->GetProducers()->Produce( Context )
277   Объявляет — TSet<TWeakObjectPtr<UObject>> CachedAssets;
279   Объявляет — DataprepActionAsset::FCanExecuteNextStepFunc CanExecuteNextStepFunc = [](UDataprepActionAsset* ActionAsset) -> bool { return true; };
285   Объявляет — TSharedPtr<FDataprepActionContext> ActionsContext = MakeShared<FDataprepActionContext>();
287   Вызывает ActionsContext->SetTransientContentFolder( TransientContentFolder / TEXT("Pipeline") ) .SetLogger( Logger ) .SetProgressReporter( Reporter ) .SetCanExecuteNextStep( CanExecuteNextStepFunc ) .SetWorld( TransientWorld.Get() ) .SetAssets( Assets )
294   Объявляет — FText Message = FText::Format( LOCTEXT("Executing_Recipe", "Executing \"{0}\'s Recipe ..."), DataprepAssetTextName );
295   Вызывает ProgressTask.ReportNextStep( Message )
296   Вызывает DataprepAssetInterface->ExecuteRecipe( ActionsContext )
299   Записывает в Assets значение ActionsContext->Assets.Array()
301   Перебор — for ( TWeakObjectPtr<UObject>& Asset : Assets )
303     Если ( Asset.IsValid() )
305       Вызывает CachedAssets.Add( Asset )
313   Объявляет — FDataprepConsumerContext Context;
314   Вызывает Context.SetWorld( TransientWorld.Get() ) .SetAssets( Assets ) .SetTransientContentFolder( TransientContentFolder ) .SetSilentMode(true) .SetLogger( Logger ) .SetProgressReporter( Reporter )
321   Объявляет — FText Message = FText::Format( LOCTEXT("Running_Consumer", "Running \"{0}\'s Consumer ..."), DataprepAssetTextName );
322   Вызывает ProgressTask.ReportNextStep( Message )
324   Записывает в bSuccessfulExecute значение DataprepAssetInterface->RunConsumer( Context )
330   Объявляет — TArray<AActor*> TransientActors;
331   Вызывает FDataprepCoreUtils::GetActorsFromWorld( TransientWorld.Get(), TransientActors )
332   Перебор — for ( AActor* Actor : TransientActors )
334     Если ( IsValid(Actor) )
336       Вызывает TransientWorld->EditorDestroyActor( Actor, true )
340       Вызывает Actor->UObject::Rename( nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
345   Объявляет — TArray<UObject*> ObjectsToDelete;
346   Перебор — for ( TWeakObjectPtr<UObject>& Asset : CachedAssets )
348     Если ( UObject* ObjectToDelete = Asset.Get() )
350       Объявляет — FString PackagePath = ObjectToDelete->GetOutermost()->GetName();
351       Если ( PackagePath.StartsWith( TransientContentFolder ) )
353         Вызывает FDataprepCoreUtils::MoveToTransientPackage( ObjectToDelete )
354         Вызывает ObjectsToDelete.Add( ObjectToDelete )
360   Объявляет — ELogVerbosity::Type PrevLogStaticMeshVerbosity = LogStaticMesh.GetVerbosity();
361   Вызывает LogStaticMesh.SetVerbosity( ELogVerbosity::Error )
363   Вызывает FDataprepCoreUtils::PurgeObjects( MoveTemp( ObjectsToDelete ) )
366   Вызывает DeleteTemporaryFolders( TransientContentFolder )
369   Вызывает LogStaticMesh.SetVerbosity( PrevLogStaticMeshVerbosity )
372   Вызывает DataprepCorePrivateUtils::Analytics::RecipeExecuted( DataprepAssetInterface )
375   Вызывает GEngine->DestroyWorldContext(TransientWorld.Get())
376   Вызывает TransientWorld->DestroyWorld(true)
377   Вызывает TransientWorld.Reset()
379   Возвращает bSuccessfulExecute
382 Возвращает false
```

<a id="sym-187590"></a>

## FDataprepCoreUtils::ExecuteDataprep::__anon6293411c0402

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 280 · function

```
bool FDataprepCoreUtils::ExecuteDataprep::__anon6293411c0402(UDataprepActionAsset* ActionAsset)
```

Лямбда AST · строки 280–282

```
279 Захват лямбды — []
281 Возвращает true
```

<a id="sym-187591"></a>

## FDataprepCoreUtils::IsClassValidForStepCreation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 385 · function

```
bool FDataprepCoreUtils::IsClassValidForStepCreation(const TSubclassOf<UDataprepParameterizableObject> & StepType,UClass * & OutValidRootClass,FText & OutMessageIfInvalid)
```

AST · строки 385–461

```
387 Объявляет — UClass* Class = StepType.Get();
388 Если ( !Class )
390   Записывает в OutMessageIfInvalid значение LOCTEXT("StepTypeNull", "The class to use for the step is none.")
391   Возвращает false
394 Если ( Class->HasAnyClassFlags( CLASS_Abstract ) )
396   Записывает в OutMessageIfInvalid значение LOCTEXT("StepTypeIsAbstract", "The class to use for the creation of the step is abstract. We can use that to create a step.")
397   Возвращает false
400 Если ( Class->HasAnyClassFlags( CLASS_Transient ) )
402   Записывает в OutMessageIfInvalid значение LOCTEXT("StepTypeIsTransient", "The class to use for the creation of the step is transient. We can't save transient types. So we can't use them .")
403   Возвращает false
406 Если ( Class->HasAnyClassFlags( CLASS_NewerVersionExists ) )
408   Записывает в OutMessageIfInvalid значение LOCTEXT("StepTypeHasBeenRemplaced", "The class to use for the creation of the step is a old version of newer class.")
409   Возвращает false
412 Объявляет — UClass* DataprepFilterClass = UDataprepFilter::StaticClass();
413 Объявляет — UClass* DataprepFilterNoFetcherClass = UDataprepFilterNoFetcher::StaticClass();
414 Объявляет — UClass* DataprepTopLevelClass = UDataprepParameterizableObject::StaticClass();
415 Объявляет — UClass* DataprepOperationClass = UDataprepOperation::StaticClass();
416 Объявляет — UClass* DataprepFetcherClass = UDataprepFetcher::StaticClass();
417 Объявляет — UClass* DataprepTransformClass = UDataprepSelectionTransform::StaticClass();
419 Цикл с условием — while ( Class )
421   Если ( Class == DataprepFilterClass )
423     Записывает в OutMessageIfInvalid значение LOCTEXT("StepTypeIsAFilter", "The class to use for the creation of the step is filter. Please use the desired fetcher for the filter instead.")
424     Возвращает false
427   Если ( Class == DataprepFilterNoFetcherClass )
429     Записывает в OutValidRootClass значение DataprepFilterNoFetcherClass
430     Возвращает true
433   Если ( Class == DataprepTopLevelClass )
435     Записывает в OutMessageIfInvalid значение LOCTEXT("StepTypeIsUnknow", "The class to use for the creation of the step is unknow to the dataprep ecosystem.")
436     Возвращает false
439   Если ( Class == DataprepOperationClass )
441     Записывает в OutValidRootClass значение DataprepOperationClass
442     Возвращает true
445   Если ( Class == DataprepFetcherClass )
447     Записывает в OutValidRootClass значение DataprepFetcherClass
448     Возвращает true
451   Если ( Class == DataprepTransformClass )
453     Записывает в OutValidRootClass значение DataprepTransformClass
454     Возвращает true
457   Записывает в Class значение Class->GetSuperClass()
460 Возвращает false
```

<a id="sym-187592"></a>

## FDataprepCoreUtils::GetTypeOfActionStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 463 · function

```
UClass * FDataprepCoreUtils::GetTypeOfActionStep(const UDataprepParameterizableObject * Object)
```

AST · строки 463–487

```
465 Объявляет — UClass* CurrentClass = Object ? Object->GetClass() : nullptr;
467 Объявляет — const UClass* DataprepFilterClass = UDataprepFilter::StaticClass();
468 Объявляет — const UClass* DataprepFilterNoFetcherClass = UDataprepFilterNoFetcher::StaticClass();
469 Объявляет — const UClass* DataprepOperationClass = UDataprepOperation::StaticClass();
470 Объявляет — const UClass* DataprepTransformClass = UDataprepSelectionTransform::StaticClass();
472 Цикл с условием — while ( CurrentClass )
474   Если ( CurrentClass == DataprepFilterClass || CurrentClass == DataprepOperationClass || CurrentClass == DataprepTransformClass || CurrentClass == DataprepFilterNoFetcherClass )
480     Выходит из ближайшего цикла или switch — break;
483   Записывает в CurrentClass значение CurrentClass->GetSuperClass()
486 Возвращает CurrentClass
```

<a id="sym-187593"></a>

## FDataprepWorkReporter::FDataprepWorkReporter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 489 · function

```
FDataprepWorkReporter::FDataprepWorkReporter(const TSharedPtr<IDataprepProgressReporter> & InReporter,const FText & InDescription,float InAmountOfWork,float InIncrementOfWork,bool bInterruptible)
```

AST · строки 489–497

```
490 Инициализирует — : Reporter( InReporter ) , DefaultIncrementOfWork( InIncrementOfWork )
493 Если ( Reporter.IsValid())
495   Вызывает Reporter->BeginWork( InDescription, InAmountOfWork, bInterruptible )
```

<a id="sym-187594"></a>

## FDataprepWorkReporter::~FDataprepWorkReporter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 499 · function

```
FDataprepWorkReporter::~FDataprepWorkReporter()
```

AST · строки 499–505

```
501 Если ( Reporter.IsValid() )
503   Вызывает Reporter->EndWork()
```

<a id="sym-187595"></a>

## FDataprepWorkReporter::ReportNextStep

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 507 · function

```
void FDataprepWorkReporter::ReportNextStep(const FText & InMessage,float InIncrementOfWork)
```

AST · строки 507–513

```
509 Если ( Reporter.IsValid() )
511   Вызывает Reporter->ReportProgress( InIncrementOfWork, InMessage )
```

<a id="sym-187596"></a>

## FDataprepWorkReporter::IsWorkCancelled

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 515 · function

```
bool FDataprepWorkReporter::IsWorkCancelled() const
```

AST · строки 515–522

```
517 Если ( Reporter.IsValid() )
519   Возвращает Reporter->IsWorkCancelled()
521 Возвращает false
```

<a id="sym-187597"></a>

## FDataprepCoreUtils::AddDataprepAssetUserData

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 525 · function

```
void FDataprepCoreUtils::AddDataprepAssetUserData(UObject * Target,UDataprepAssetInterface * DataprepAssetInterface)
```

AST · строки 525–553

```
527 Если (!Target || !Target->GetClass()->ImplementsInterface(UInterface_AssetUserData::StaticClass()))
529   Завершает вызов без значения
532 Если (Target->GetClass()->IsChildOf(AActor::StaticClass()))
535   Записывает в Target значение Cast<AActor>(Target)->GetRootComponent()
538 Если (IInterface_AssetUserData* AssetUserDataInterface = Cast< IInterface_AssetUserData >( Target ))
540   Объявляет — UDataprepAssetUserData* UserData = AssetUserDataInterface->GetAssetUserData< UDataprepAssetUserData >();
542   Если (!UserData)
544     Объявляет — EObjectFlags Flags = RF_Public /*| RF_Transactional*/;
546     Записывает в UserData значение NewObject< UDataprepAssetUserData >(Target, NAME_None, Flags)
548     Вызывает AssetUserDataInterface->AddAssetUserData( UserData )
551   Записывает в UserData->DataprepAssetPtr значение DataprepAssetInterface
```

<a id="sym-187598"></a>

## FDataprepCoreUtils::FDataprepLogger::LogInfo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 556 · function

```
void FDataprepCoreUtils::FDataprepLogger::LogInfo(const FText & InLogText,const UObject & InObject)
```

Границы Ctags · строки 556–559

```
558 Вызывает UE_LOGF( LogDataprepCore, Log, "%ls : %ls", *InObject.GetName(), *InLogText.ToString() )
```

<a id="sym-187599"></a>

## FDataprepCoreUtils::FDataprepLogger::LogWarning

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 561 · function

```
void FDataprepCoreUtils::FDataprepLogger::LogWarning(const FText & InLogText,const UObject & InObject)
```

Границы Ctags · строки 561–564

```
563 Вызывает UE_LOGF( LogDataprepCore, Warning, "%ls : %ls", *InObject.GetName(), *InLogText.ToString() )
```

<a id="sym-187600"></a>

## FDataprepCoreUtils::FDataprepLogger::LogError

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 566 · function

```
void FDataprepCoreUtils::FDataprepLogger::LogError(const FText & InLogText,const UObject & InObject)
```

Границы Ctags · строки 566–569

```
568 Вызывает UE_LOGF( LogDataprepCore, Error, "%ls : %ls", *InObject.GetName(), *InLogText.ToString() )
```

<a id="sym-187601"></a>

## FDataprepCoreUtils::FDataprepProgressUIReporter::BeginWork

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 571 · function

```
void FDataprepCoreUtils::FDataprepProgressUIReporter::BeginWork(const FText & InTitle,float InAmountOfWork,bool bInterruptible)
```

Границы Ctags · строки 571–575

```
573 Вызывает ProgressTasks.Emplace( new FScopedSlowTask( InAmountOfWork, InTitle, true, FeedbackContext.IsValid() ? *FeedbackContext.Get() : *GWarn ) )
574 Вызывает ProgressTasks.Last()->MakeDialog( bInterruptible )
```

<a id="sym-187602"></a>

## FDataprepCoreUtils::FDataprepProgressUIReporter::EndWork

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 577 · function

```
void FDataprepCoreUtils::FDataprepProgressUIReporter::EndWork()
```

Границы Ctags · строки 577–583

```
579 Если (ProgressTasks.Num() > 0)
581   Вызывает ProgressTasks.Pop()
```

<a id="sym-187603"></a>

## FDataprepCoreUtils::FDataprepProgressUIReporter::ReportProgress

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 585 · function

```
void FDataprepCoreUtils::FDataprepProgressUIReporter::ReportProgress(float Progress,const FText & InMessage)
```

Границы Ctags · строки 585–592

```
587 Если ( ProgressTasks.Num() > 0 )
589   Объявляет — TSharedPtr<FScopedSlowTask>& ProgressTask = ProgressTasks.Last();
590   Вызывает ProgressTask->EnterProgressFrame( Progress, InMessage )
```

<a id="sym-187604"></a>

## FDataprepCoreUtils::FDataprepProgressUIReporter::IsWorkCancelled

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 594 · function

```
bool FDataprepCoreUtils::FDataprepProgressUIReporter::IsWorkCancelled()
```

Границы Ctags · строки 594–602

```
596 Если ( !bIsCancelled && ProgressTasks.Num() > 0 )
598   Объявляет — const TSharedPtr<FScopedSlowTask>& ProgressTask = ProgressTasks.Last();
599   Обновляет bIsCancelled операцией |= с ProgressTask->ShouldCancel()
601 Возвращает bIsCancelled
```

<a id="sym-187605"></a>

## FDataprepCoreUtils::FDataprepProgressUIReporter::GetFeedbackContext

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 604 · function

```
FFeedbackContext * FDataprepCoreUtils::FDataprepProgressUIReporter::GetFeedbackContext() const
```

Границы Ctags · строки 604–607

```
606 Возвращает FeedbackContext.IsValid() ? FeedbackContext.Get() : GWarn
```

<a id="sym-187606"></a>

## FDataprepCoreUtils::FDataprepProgressTextReporter::BeginWork

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 609 · function

```
void FDataprepCoreUtils::FDataprepProgressTextReporter::BeginWork(const FText & InTitle,float InAmountOfWork,bool)
```

Границы Ctags · строки 609–613

```
611 Вызывает UE_LOGF( LogDataprepCore, Log, "Start: %ls ...", *InTitle.ToString() )
612 Операция — ++TaskDepth
```

<a id="sym-187607"></a>

## FDataprepCoreUtils::FDataprepProgressTextReporter::EndWork

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 615 · function

```
void FDataprepCoreUtils::FDataprepProgressTextReporter::EndWork()
```

Границы Ctags · строки 615–621

```
617 Если (TaskDepth > 0)
619   Операция — --TaskDepth
```

<a id="sym-187608"></a>

## FDataprepCoreUtils::FDataprepProgressTextReporter::ReportProgress

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 623 · function

```
void FDataprepCoreUtils::FDataprepProgressTextReporter::ReportProgress(float Progress,const FText & InMessage)
```

Границы Ctags · строки 623–629

```
625 Если ( TaskDepth > 0 )
627   Вызывает UE_LOGF( LogDataprepCore, Log, "Doing %ls ...", *InMessage.ToString() )
```

<a id="sym-187609"></a>

## FDataprepCoreUtils::FDataprepProgressTextReporter::IsWorkCancelled

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 631 · function

```
bool FDataprepCoreUtils::FDataprepProgressTextReporter::IsWorkCancelled()
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 631–634

```
633 Возвращает false
```

<a id="sym-187610"></a>

## FDataprepCoreUtils::FDataprepProgressTextReporter::GetFeedbackContext

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 636 · function

```
FFeedbackContext * FDataprepCoreUtils::FDataprepProgressTextReporter::GetFeedbackContext() const
```

Возвращает результат FeedbackContext.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 636–639

```
638 Возвращает FeedbackContext.Get()
```

<a id="sym-187611"></a>

## FDataprepCoreUtils::BuildAssets

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 641 · function

```
void FDataprepCoreUtils::BuildAssets(const TArray<TWeakObjectPtr<UObject>> & Assets,const TSharedPtr<IDataprepProgressReporter> & ProgressReporterPtr)
```

AST · строки 641–694

```
643 Объявляет — TSet<UStaticMesh*> StaticMeshes;
644 Объявляет — TSet<UMaterialInterface*> MaterialInterfaces;
647 Цикл — for (TObjectIterator<AActor> ActorIterator; ActorIterator; ++ActorIterator)
649   Если (ActorIterator->GetWorld())
651     Вызывает ActorIterator->UnregisterAllComponents( /* bForReregister = */true)
655 Перебор — for( const TWeakObjectPtr<UObject>& AssetPtr : Assets )
657   Объявляет — UObject* AssetObject = AssetPtr.Get();
658   Если ( AssetObject )
660     Если (UMaterialInterface* MaterialInterface = Cast<UMaterialInterface>(AssetObject))
662       Если (!MaterialInterfaces.Contains(MaterialInterface))
665         Вызывает DataprepCorePrivateUtils::CompileMaterial(MaterialInterface)
666         Вызывает MaterialInterfaces.Add(MaterialInterface)
669     Иначе
669       Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(AssetObject))
671         Вызывает StaticMeshes.Add( StaticMesh )
677 Цикл — for (TObjectIterator<AActor> ActorIterator; ActorIterator; ++ActorIterator)
679   Если (ActorIterator->GetWorld())
681     Вызывает ActorIterator->RegisterAllComponents()
685 Объявляет — FDataprepWorkReporter Task( ProgressReporterPtr, LOCTEXT( "BuildAssets_Building", "Building static meshes ..." ), (float)StaticMeshes.Num(), 1.0f, false );
688 Объявляет — int32 AssetBuiltCount = 0;
689 Вызывает DataprepCorePrivateUtils::BuildStaticMeshes(StaticMeshes, [&](UStaticMesh* StaticMesh) -> bool { ++AssetBuiltCount; Task.ReportNextStep(FText::Format(LOCTEXT( "BuildAssets_Building_Meshes", "Building static meshes ({0} / {1})" ), AssetBuiltCount, StaticMeshes.Num()), 1.0f); return true; })
```

<a id="sym-187612"></a>

## FDataprepCoreUtils::BuildAssets::__anon6293411c0502

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 689 · function

```
bool FDataprepCoreUtils::BuildAssets::__anon6293411c0502(UStaticMesh* StaticMesh)
```

Лямбда AST · строки 689–693

```
689 Захват лямбды — [&]
690 Операция — ++AssetBuiltCount
691 Вызывает Task.ReportNextStep(FText::Format(LOCTEXT( "BuildAssets_Building_Meshes", "Building static meshes ({0} / {1})" ), AssetBuiltCount, StaticMeshes.Num()), 1.0f)
692 Возвращает true
```

<a id="sym-187613"></a>

## FDataprepCoreUtils::RemoveSteps

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 696 · function

```
bool FDataprepCoreUtils::RemoveSteps(UDataprepActionAsset * ActionAsset,const TArray<int32> & Indices,int32 & ActionIndex,bool bDiscardParametrization)
```

AST · строки 696–713

```
698 Записывает в ActionIndex значение INDEX_NONE
700 Объявляет — UDataprepAsset* DataprepAsset = FDataprepCoreUtils::GetDataprepAssetOfObject(ActionAsset);
701 Вызывает check(DataprepAsset)
703 Если (ActionAsset->GetStepsCount() == Indices.Num())
706   Записывает в ActionIndex значение DataprepAsset->GetActionIndex(ActionAsset)
707   Вызывает ensure(ActionIndex != INDEX_NONE)
709   Возвращает DataprepAsset->RemoveAction(ActionIndex, bDiscardParametrization)
712 Возвращает ActionAsset->RemoveSteps( Indices, bDiscardParametrization )
```

<a id="sym-187614"></a>

## FDataprepCoreUtils::GetActorsFromWorld

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 715 · function

```
void FDataprepCoreUtils::GetActorsFromWorld(const UWorld * World,TArray<UObject * > & OutActors)
```

Передаёт управление DataprepCoreUtilsPrivate::GetActorsFromWorld с аргументами  World, OutActors . Сам вызов записан как отдельная инструкция.

AST · строки 715–718

```
717 Вызывает DataprepCoreUtilsPrivate::GetActorsFromWorld( World, OutActors )
```

<a id="sym-187615"></a>

## FDataprepCoreUtils::GetActorsFromWorld

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 720 · function

```
void FDataprepCoreUtils::GetActorsFromWorld(const UWorld * World,TArray<AActor * > & OutActors)
```

Передаёт управление DataprepCoreUtilsPrivate::GetActorsFromWorld с аргументами  World, OutActors . Сам вызов записан как отдельная инструкция.

AST · строки 720–723

```
722 Вызывает DataprepCoreUtilsPrivate::GetActorsFromWorld( World, OutActors )
```

<a id="sym-187616"></a>

## FDataprepCoreUtils::DeleteTemporaryFolders

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 725 · function

```
void FDataprepCoreUtils::DeleteTemporaryFolders(const FString & BaseTemporaryPath)
```

AST · строки 725–826

```
727 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDataprepCoreUtils::DeleteTemporaryFolders)
729 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>( TEXT("AssetRegistry") );
730 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
732 Объявляет — TArray< UObject* > ObjectsToDelete;
737 Объявляет — FARFilter Filter;
738 Записывает в Filter.bRecursivePaths значение true
739 Вызывает Filter.PackagePaths.Emplace( *BaseTemporaryPath )
741 Объявляет — TArray<FAssetData> AssetDataList;
742 Вызывает AssetRegistry.GetAssets( Filter, AssetDataList )
744 Вызывает ObjectsToDelete.Reserve( AssetDataList.Num() )
745 Перебор — for(const FAssetData& AssetData : AssetDataList)
747   Объявляет — FSoftObjectPath ObjectPath( AssetData.GetSoftObjectPath() );
749   Если (UObject* Object = ObjectPath.ResolveObject())
751     Вызывает ObjectsToDelete.Add( Object )
758 Цикл — for (TObjectIterator<UPackage> It; It; ++It)
760   Объявляет — UPackage* Package = *It;
762   Если (Package->GetName().StartsWith( BaseTemporaryPath ))
764     Если (AssetRegistry.PathExists(Package->GetPathName()))
767       Вызывает AssetRegistry.RemovePath(Package->GetPathName())
770     Вызывает ObjectsToDelete.Add( Package )
775 Если (ObjectsToDelete.Num() > 0)
777   Вызывает PurgeObjects( MoveTemp( ObjectsToDelete ) )
780 Иначе
782   Вызывает CollectGarbage( GARBAGE_COLLECTION_KEEPFLAGS )
787 Операция — struct FEmptyFolderVisitor : public IPlatformFile::FDirectoryVisitor { bool bIsEmpty; FEmptyFolderVisitor() : bIsEmpty( true ) { } virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) override { if ( !bIsDirectory ) { bIsEmpty = false; return false; // abort searching } return true; // continue searching } }
808 Объявляет — IFileManager& FileManager = IFileManager::Get();
810 Объявляет — FString PathToDeleteOnDisk;
811 Если ( FPackageName::TryConvertLongPackageNameToFilename( BaseTemporaryPath, PathToDeleteOnDisk ) )
813   Если ( FileManager.DirectoryExists( *PathToDeleteOnDisk ) )
816     Объявляет — FEmptyFolderVisitor EmptyFolderVisitor;
817     Вызывает FileManager.IterateDirectoryRecursively( *PathToDeleteOnDisk, EmptyFolderVisitor )
819     Если ( EmptyFolderVisitor.bIsEmpty && IFileManager::Get().DeleteDirectory( *PathToDeleteOnDisk, false, true ) )
821       Вызывает AssetRegistry.RemovePath( BaseTemporaryPath )
```

<a id="sym-187617"></a>

## FDataprepCoreUtils::DeleteTemporaryFolders::FEmptyFolderVisitor::FEmptyFolderVisitor

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 791 · function

```
FDataprepCoreUtils::DeleteTemporaryFolders::FEmptyFolderVisitor::FEmptyFolderVisitor()
```

AST · строки 791–794

```
792 Инициализирует — : bIsEmpty( true )
793 Пустое тело функции.
```

<a id="sym-187618"></a>

## FDataprepCoreUtils::DeleteTemporaryFolders::FEmptyFolderVisitor::Visit

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepCoreUtils.cpp, строка 796 · function

```
bool FDataprepCoreUtils::DeleteTemporaryFolders::FEmptyFolderVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 796–805

```
798 Если ( !bIsDirectory )
800   Записывает в bIsEmpty значение false
801   Возвращает false
804 Возвращает true
```

<a id="sym-187619"></a>

## UDataprepAssetFactory::UDataprepAssetFactory

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepFactories.cpp, строка 14 · function

```
UDataprepAssetFactory::UDataprepAssetFactory()
```

AST · строки 14–21

```
16 Записывает в SupportedClass значение UDataprepAsset::StaticClass()
18 Записывает в bCreateNew значение true
19 Записывает в bText значение false
20 Записывает в bEditorImport значение false
```

<a id="sym-187620"></a>

## UDataprepAssetFactory::ShouldShowInNewMenu

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepFactories.cpp, строка 23 · function

```
bool UDataprepAssetFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–26

```
25 Возвращает true
```

<a id="sym-187621"></a>

## UDataprepAssetFactory::FactoryCreateNew

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepFactories.cpp, строка 28 · function

```
UObject * UDataprepAssetFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 28–85

```
30 Если ( !InClass )
33   Записывает в InClass значение UDataprepAsset::StaticClass()
35 Иначе
35   Если ( !InClass->IsChildOf( UDataprepAsset::StaticClass() ) )
37     Возвращает nullptr
41 Объявляет — TArray<UClass*> ConsumerClasses;
42 Цикл — for( TObjectIterator< UClass > It ; It ; ++It )
44   Объявляет — UClass* CurrentClass = (*It);
46   Если ( !CurrentClass->HasAnyClassFlags( CLASS_Abstract ) )
48     Если ( CurrentClass->IsChildOf( UDataprepContentConsumer::StaticClass() ) )
50       Вызывает ConsumerClasses.Add( CurrentClass )
55 Объявляет — UDataprepAsset* DataprepAsset = NewObject<UDataprepAsset>(InParent, InClass, InName, Flags | RF_Transactional);
56 Вызывает check(DataprepAsset)
58 Если (ConsumerClasses.Num() > 0)
61   Если (ConsumerClasses.Num() == 1)
63     Вызывает DataprepAsset->SetConsumer( ConsumerClasses[0], /* bNotifyChanges = */ false )
65   Иначе
68     Вызывает DataprepAsset->SetConsumer( ConsumerClasses[0], /* bNotifyChanges = */ false )
70   Вызывает check( DataprepAsset->GetConsumer() )
72 Иначе
74   Вызывает UE_LOGF( LogDataprepCore, Warning, "no Dataprep content consumers found" )
77 Вызывает DataprepAsset->CreateParameterization()
79 Вызывает FAssetRegistryModule::AssetCreated( DataprepAsset )
80 Вызывает DataprepAsset->MarkPackageDirty()
82 Вызывает DataprepCorePrivateUtils::Analytics::DataprepAssetCreated( DataprepAsset )
84 Возвращает DataprepAsset
```

<a id="sym-187622"></a>

## UDataprepAssetInstanceFactory::UDataprepAssetInstanceFactory

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepFactories.cpp, строка 87 · function

```
UDataprepAssetInstanceFactory::UDataprepAssetInstanceFactory()
```

AST · строки 87–94

```
89 Записывает в SupportedClass значение UDataprepAssetInstance::StaticClass()
91 Записывает в bCreateNew значение false
92 Записывает в bText значение false
93 Записывает в bEditorImport значение false
```

<a id="sym-187623"></a>

## UDataprepAssetInstanceFactory::FactoryCreateNew

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepFactories.cpp, строка 96 · function

```
UObject * UDataprepAssetInstanceFactory::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 96–122

```
98 Если ( Parent )
100   Объявляет — UDataprepAssetInstance* DataprepAssetInstance = NewObject<UDataprepAssetInstance>(InParent, InClass, InName, Flags);
102   Если (DataprepAssetInstance)
104     Если (!Parent->GetConsumer())
106       Вызывает UE_LOGF( LogDataprepCore, Warning, "no Dataprep content consumers found" )
109     Если (DataprepAssetInstance->SetParent(Parent, /* bNotifyChanges = */ false))
111       Вызывает FAssetRegistryModule::AssetCreated( DataprepAssetInstance )
112       Вызывает DataprepAssetInstance->MarkPackageDirty()
114       Вызывает DataprepCorePrivateUtils::Analytics::DataprepAssetCreated( DataprepAssetInstance )
116       Возвращает DataprepAssetInstance
121 Возвращает nullptr
```

<a id="sym-187624"></a>

## UDataprepOperation::Execute

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepOperation.cpp, строка 16 · function

```
void UDataprepOperation::Execute(const TArray<UObject * > & InObjects)
```

AST · строки 16–21

```
18 Объявляет — FDataprepContext Context;
19 Записывает в Context.Objects значение InObjects
20 Вызывает OnExecution( Context )
```

<a id="sym-187625"></a>

## UDataprepOperation::OnExecution_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepOperation.cpp, строка 23 · function

```
void UDataprepOperation::OnExecution_Implementation(const FDataprepContext & InContext)
```

AST · строки 23–27

```
26 Вызывает LogError( LOCTEXT("OnExecutionNotOverrided","Please define an implementation to OnExecution for your operation.") )
```

<a id="sym-187626"></a>

## UDataprepOperation::LogInfo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepOperation.cpp, строка 29 · function

```
void UDataprepOperation::LogInfo(const FText & InLogText)
```

AST · строки 29–35

```
31 Если ( OperationContext && OperationContext->DataprepLogger )
33   Вызывает OperationContext->DataprepLogger->LogInfo( InLogText, *this )
```

<a id="sym-187627"></a>

## UDataprepOperation::LogWarning

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepOperation.cpp, строка 37 · function

```
void UDataprepOperation::LogWarning(const FText & InLogText)
```

AST · строки 37–43

```
39 Если ( OperationContext && OperationContext->DataprepLogger )
41   Вызывает OperationContext->DataprepLogger->LogWarning( InLogText, *this )
```

<a id="sym-187628"></a>

## UDataprepOperation::LogError

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepOperation.cpp, строка 45 · function

```
void UDataprepOperation::LogError(const FText & InLogText)
```

AST · строки 45–51

```
47 Если ( OperationContext && OperationContext->DataprepLogger )
49   Вызывает OperationContext->DataprepLogger->LogError( InLogText, *this )
```

<a id="sym-187629"></a>

## UDataprepOperation::BeginWork

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepOperation.cpp, строка 53 · function

```
void UDataprepOperation::BeginWork(const FText & InDescription,float InAmountOfWork)
```

AST · строки 53–59

```
55 Если ( OperationContext && OperationContext->DataprepProgressReporter )
57   Вызывает OperationContext->DataprepProgressReporter->BeginWork( InDescription, InAmountOfWork )
```

<a id="sym-187630"></a>

## UDataprepOperation::EndWork

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepOperation.cpp, строка 61 · function

```
void UDataprepOperation::EndWork()
```

AST · строки 61–67

```
63 Если ( OperationContext && OperationContext->DataprepProgressReporter )
65   Вызывает OperationContext->DataprepProgressReporter->EndWork()
```

<a id="sym-187631"></a>

## UDataprepOperation::ReportProgress

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepOperation.cpp, строка 69 · function

```
void UDataprepOperation::ReportProgress(float IncrementOfWork,const FText & InMessage)
```

AST · строки 69–75

```
71 Если ( OperationContext && OperationContext->DataprepProgressReporter )
73   Вызывает OperationContext->DataprepProgressReporter->ReportProgress( IncrementOfWork, InMessage )
```

<a id="sym-187632"></a>

## UDataprepOperation::CreateTask

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepOperation.cpp, строка 77 · function

```
TSharedPtr<FDataprepWorkReporter> UDataprepOperation::CreateTask(const FText & InDescription,float InAmountOfWork,float InIncrementOfWork)
```

AST · строки 77–85

```
79 Если ( OperationContext )
81   Возвращает TSharedPtr<FDataprepWorkReporter>( new FDataprepWorkReporter( OperationContext->DataprepProgressReporter, InDescription, InAmountOfWork, InIncrementOfWork ) )
84 Возвращает TSharedPtr<FDataprepWorkReporter>()
```

<a id="sym-187633"></a>

## UDataprepOperation::IsCancelled

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepOperation.cpp, строка 87 · function

```
bool UDataprepOperation::IsCancelled()
```

AST · строки 87–90

```
89 Возвращает OperationContext && OperationContext->DataprepProgressReporter ? OperationContext->DataprepProgressReporter->IsWorkCancelled() : false
```

<a id="sym-187634"></a>

## UDataprepOperation::ExecuteOperation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepOperation.cpp, строка 93 · function

```
void UDataprepOperation::ExecuteOperation(TSharedRef<FDataprepOperationContext> & InOperationContext)
```

AST · строки 93–104

```
95 Записывает в OperationContext значение InOperationContext
96 Если ( OperationContext->Context.IsValid() )
98   Вызывает OnExecution( *OperationContext->Context )
100 Иначе
102   Вызывает ensureMsgf( false, TEXT("ExcuteOperation should never be called with an operation context without a context!") )
```

<a id="sym-187635"></a>

## UDataprepOperation::GetDisplayOperationName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepOperation.cpp, строка 106 · function

```
FText UDataprepOperation::GetDisplayOperationName_Implementation() const
```

AST · строки 106–109

```
108 Возвращает this->GetClass()->GetDisplayNameText()
```

<a id="sym-187636"></a>

## UDataprepOperation::GetTooltip_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepOperation.cpp, строка 111 · function

```
FText UDataprepOperation::GetTooltip_Implementation() const
```

AST · строки 111–114

```
113 Возвращает this->GetClass()->GetToolTipText()
```

<a id="sym-187637"></a>

## UDataprepOperation::GetCategory_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepOperation.cpp, строка 116 · function

```
FText UDataprepOperation::GetCategory_Implementation() const
```

Возвращает результат LOCTEXT с аргументами "DefaultOperationCategory", "User-defined". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает LOCTEXT("DefaultOperationCategory", "User-defined")
```

<a id="sym-187638"></a>

## UDataprepOperation::GetAdditionalKeyword_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepOperation.cpp, строка 121 · function

```
FText UDataprepOperation::GetAdditionalKeyword_Implementation() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает FText()
```

<a id="sym-187639"></a>

## UDataprepOperation::AssetsModified

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepOperation.cpp, строка 126 · function

```
void UDataprepOperation::AssetsModified(TArray<UObject * > Assets)
```

AST · строки 126–132

```
128 Если ( OperationContext && OperationContext->AssetsModifiedDelegate.IsBound() )
130   Вызывает OperationContext->AssetsModifiedDelegate.Execute( MoveTemp( Assets ) )
```

<a id="sym-187640"></a>

## UDataprepEditingOperation::AddAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepOperation.cpp, строка 134 · function

```
UObject * UDataprepEditingOperation::AddAsset(const UObject * Asset,const FString & AssetName)
```

AST · строки 134–144

```
136 Если ( OperationContext && OperationContext->AddAssetDelegate.IsBound() )
138   Возвращает OperationContext->AddAssetDelegate.Execute( Asset, AssetName.Len() > 0 ? *AssetName : nullptr )
141 Вызывает UE_LOGF( LogDataprepCore, Log, "UDataprepEditingOperation::AddAsset called without context" )
143 Возвращает nullptr
```

<a id="sym-187641"></a>

## UDataprepEditingOperation::CreateAsset

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepOperation.cpp, строка 146 · function

```
UObject * UDataprepEditingOperation::CreateAsset(UClass * AssetClass,const FString & AssetName)
```

AST · строки 146–156

```
148 Если ( OperationContext && OperationContext->CreateAssetDelegate.IsBound() )
150   Возвращает OperationContext->CreateAssetDelegate.Execute( AssetClass, AssetName.Len() > 0 ? *AssetName : nullptr )
153 Вызывает UE_LOGF( LogDataprepCore, Log, "UDataprepEditingOperation::CreateAsset called without context" )
155 Возвращает nullptr
```

<a id="sym-187642"></a>

## UDataprepEditingOperation::CreateActor

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepOperation.cpp, строка 158 · function

```
AActor * UDataprepEditingOperation::CreateActor(UClass * ActorClass,const FString & ActorName)
```

AST · строки 158–168

```
160 Если ( OperationContext && OperationContext->CreateActorDelegate.IsBound() )
162   Возвращает OperationContext->CreateActorDelegate.Execute( ActorClass, ActorName.Len() > 0 ? *ActorName : nullptr )
165 Вызывает UE_LOGF( LogDataprepCore, Log, "UDataprepEditingOperation::CreateActor called without context" )
167 Возвращает nullptr
```

<a id="sym-187643"></a>

## UDataprepEditingOperation::RemoveObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepOperation.cpp, строка 170 · function

```
void UDataprepEditingOperation::RemoveObject(UObject * Object,bool bLocalContext)
```

AST · строки 170–179

```
172 Если ( OperationContext && OperationContext->RemoveObjectDelegate.IsBound() )
174   Вызывает OperationContext->RemoveObjectDelegate.Execute( Object, bLocalContext )
175   Завершает вызов без значения
178 Вызывает UE_LOGF( LogDataprepCore, Log, "UDataprepEditingOperation::RemoveObject called without context" )
```

<a id="sym-187644"></a>

## UDataprepEditingOperation::RemoveObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepOperation.cpp, строка 181 · function

```
void UDataprepEditingOperation::RemoveObjects(TArray<UObject * > Objects,bool bLocalContext)
```

AST · строки 181–193

```
183 Если ( OperationContext && OperationContext->RemoveObjectDelegate.IsBound() )
185   Перебор — for(UObject* Object : Objects)
187     Вызывает OperationContext->RemoveObjectDelegate.Execute( Object, bLocalContext )
189   Завершает вызов без значения
192 Вызывает UE_LOGF( LogDataprepCore, Log, "UDataprepEditingOperation::RemoveObjects called without context" )
```

<a id="sym-187645"></a>

## UDataprepEditingOperation::DeleteObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepOperation.cpp, строка 195 · function

```
void UDataprepEditingOperation::DeleteObject(UObject * Object)
```

AST · строки 195–206

```
197 Если ( OperationContext && OperationContext->DeleteObjectsDelegate.IsBound() )
199   Объявляет — TArray<UObject*> Objects;
200   Вызывает Objects.Add( Object )
201   Вызывает OperationContext->DeleteObjectsDelegate.Execute( MoveTemp( Objects ) )
202   Завершает вызов без значения
205 Вызывает UE_LOGF( LogDataprepCore, Log, "UDataprepEditingOperation::DeleteObject called without context" )
```

<a id="sym-187646"></a>

## UDataprepEditingOperation::DeleteObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepOperation.cpp, строка 208 · function

```
void UDataprepEditingOperation::DeleteObjects(TArray<UObject * > Objects)
```

AST · строки 208–216

```
210 Если ( OperationContext && OperationContext->DeleteObjectsDelegate.IsBound() )
212   Вызывает OperationContext->DeleteObjectsDelegate.Execute( MoveTemp( Objects ) )
215 Вызывает UE_LOGF( LogDataprepCore, Log, "UDataprepEditingOperation::DeleteObjects called without context" )
```

<a id="sym-187647"></a>

## UDataprepParameterizableObject::PostEditChangeChainProperty

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizableObject.cpp, строка 7 · function

```
void UDataprepParameterizableObject::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 7–15

```
9 Вызывает Super::PostEditChangeChainProperty( PropertyChangedEvent )
11 Если ( !bool( PropertyChangedEvent.ChangeType & ( EPropertyChangeType::Interactive ) ) )
13   Вызывает OnPostEdit.Broadcast( *this, PropertyChangedEvent )
```

<a id="sym-187648"></a>

## FDataprepParameterizationWriter::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.cpp, строка 15 · function

```
FArchive & FDataprepParameterizationWriter::operator <<(FName & Value)
```

Границы Ctags · строки 15–20

```
17 Объявляет — FString NameAsString = Value.ToString();
18 Операция — *this << (NameAsString)
19 Возвращает *this
```

<a id="sym-187649"></a>

## FDataprepParameterizationWriter::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.cpp, строка 22 · function

```
FArchive & FDataprepParameterizationWriter::operator <<(UObject * & Value)
```

Границы Ctags · строки 22–36

```
24 Объявляет — FString Path;
25 Если ( Value && Value->IsValidLowLevelFast() )
27   Если ( UObject* Outer = Value->GetOuter() )
29     Вызывает checkf( Outer->GetClass() != UDataprepParameterization::StaticClass(), TEXT("A dataprep parameterization can't have a Subobject") )
32   Записывает в Path значение Value->GetPathName()
35 Возвращает *this << Path
```

<a id="sym-187650"></a>

## FDataprepParameterizationWriter::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.cpp, строка 38 · function

```
FArchive & FDataprepParameterizationWriter::operator <<(FLazyObjectPtr & Value)
```

Границы Ctags · строки 38–42

```
40 Объявляет — UObject* Object = Value.Get();
41 Возвращает *this << Object
```

<a id="sym-187651"></a>

## FDataprepParameterizationWriter::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.cpp, строка 44 · function

```
FArchive & FDataprepParameterizationWriter::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 44–48

```
46 Объявляет — UObject* Object = Value.Get();
47 Возвращает *this << Object
```

<a id="sym-187652"></a>

## FDataprepParameterizationWriter::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.cpp, строка 50 · function

```
FArchive & FDataprepParameterizationWriter::operator <<(FSoftObjectPtr & Value)
```

Границы Ctags · строки 50–54

```
52 Объявляет — FSoftObjectPath SoftObjectPath = Value.ToSoftObjectPath();
53 Возвращает *this << SoftObjectPath
```

<a id="sym-187653"></a>

## FDataprepParameterizationWriter::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.cpp, строка 56 · function

```
FArchive & FDataprepParameterizationWriter::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 56–60

```
58 Объявляет — FString PathInString = Value.ToString();
59 Возвращает *this << PathInString
```

<a id="sym-187654"></a>

## FDataprepParameterizationWriter::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.cpp, строка 62 · function

```
FArchive & FDataprepParameterizationWriter::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags · строки 62–66

```
64 Объявляет — UObject* Object = Value.Get();
65 Возвращает *this << Object
```

<a id="sym-187655"></a>

## FDataprepParameterizationWriter::GetArchiveName

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.cpp, строка 68 · function

```
FString FDataprepParameterizationWriter::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FDataprepParameterizationWriter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает TEXT("FDataprepParameterizationWriter")
```

<a id="sym-187656"></a>

## FDataprepParameterizationReader::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.cpp, строка 79 · function

```
FArchive & FDataprepParameterizationReader::operator <<(FName & Value)
```

Границы Ctags · строки 79–85

```
81 Объявляет — FString NameAsString;
82 Операция — *this << NameAsString
83 Записывает в Value значение FName(*NameAsString)
84 Возвращает *this
```

<a id="sym-187657"></a>

## FDataprepParameterizationReader::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.cpp, строка 87 · function

```
FArchive & FDataprepParameterizationReader::operator <<(UObject * & Value)
```

Границы Ctags · строки 87–117

```
89 Объявляет — FString ObjectPath;
90 Операция — *this << ObjectPath
92 Если ( ObjectPath.IsEmpty() )
94   Записывает в Value значение nullptr
96 Иначе
99   Записывает в Value значение StaticFindObject( UObject::StaticClass(), nullptr, *ObjectPath )
101   Если ( !Value )
105     Если ( FPackageName::IsValidLongPackageName( ObjectPath ) )
107       Записывает в Value значение LoadPackage( nullptr, *ObjectPath, LOAD_NoWarn )
109     Иначе
111       Записывает в Value значение StaticLoadObject( UObject::StaticClass(), nullptr, *ObjectPath )
116 Возвращает *this
```

<a id="sym-187658"></a>

## FDataprepParameterizationReader::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.cpp, строка 119 · function

```
FArchive & FDataprepParameterizationReader::operator <<(FLazyObjectPtr & Value)
```

Границы Ctags · строки 119–125

```
121 Объявляет — UObject* Object = nullptr;
122 Операция — *this << Object
123 Записывает в Value значение Object != nullptr ? FUniqueObjectGuid(Object) : FUniqueObjectGuid()
124 Возвращает *this
```

<a id="sym-187659"></a>

## FDataprepParameterizationReader::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.cpp, строка 127 · function

```
FArchive & FDataprepParameterizationReader::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 127–133

```
129 Объявляет — UObject* Object = nullptr;
130 Операция — *this << Object
131 Записывает в Value значение Object
132 Возвращает *this
```

<a id="sym-187660"></a>

## FDataprepParameterizationReader::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.cpp, строка 135 · function

```
FArchive & FDataprepParameterizationReader::operator <<(FSoftObjectPtr & Value)
```

Границы Ctags · строки 135–141

```
137 Объявляет — FSoftObjectPath SoftObjectPath;
138 Операция — *this << SoftObjectPath
139 Записывает в Value значение SoftObjectPath
140 Возвращает *this
```

<a id="sym-187661"></a>

## FDataprepParameterizationReader::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.cpp, строка 143 · function

```
FArchive & FDataprepParameterizationReader::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 143–149

```
145 Объявляет — FString String;
146 Операция — *this << String
147 Вызывает Value.SetPath( String )
148 Возвращает *this
```

<a id="sym-187662"></a>

## FDataprepParameterizationReader::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.cpp, строка 151 · function

```
FArchive & FDataprepParameterizationReader::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags · строки 151–157

```
153 Объявляет — UObject* Object = nullptr;
154 Операция — *this << Object
155 Записывает в Value значение Object
156 Возвращает *this
```

<a id="sym-187663"></a>

## FDataprepParameterizationReader::GetArchiveName

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.cpp, строка 159 · function

```
FString FDataprepParameterizationReader::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FDataprepParameterizationReader". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает TEXT("FDataprepParameterizationReader")
```

<a id="sym-187664"></a>

## FDataprepParameterizationWriter::FDataprepParameterizationWriter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.h, строка 15 · function

```
FDataprepParameterizationWriter::FDataprepParameterizationWriter(UObject * Object,TArray<uint8> & InBytes)
```

AST · строки 15–33

```
16 Инициализирует — : FMemoryWriter(InBytes, true)
18 Вызывает InBytes.Empty( InBytes.Num() )
20 Записывает в ArIgnoreClassRef значение true
21 Записывает в ArIgnoreArchetypeRef значение true
22 Записывает в ArNoDelta значение true
23 Обновляет ArPortFlags операцией |= с PPF_ForceTaggedSerialization
25 Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
26   Если (GIsEditor && !(ArPortFlags & (PPF_DuplicateVerbatim | PPF_DuplicateForPIE)))
28     Вызывает SetLocalizationNamespace(TextNamespaceUtil::EnsurePackageNamespace(Object))
32 Вызывает Object->Serialize(*this)
```

<a id="sym-187665"></a>

## FDataprepParameterizationWriter::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.h, строка 38 · prototype

```
FArchive & FDataprepParameterizationWriter::operator <<(FName & Value)
```

[Разбор связанной реализации](symbols-0188.md#sym-187648)

<a id="sym-187666"></a>

## FDataprepParameterizationWriter::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.h, строка 40 · prototype

```
FArchive & FDataprepParameterizationWriter::operator <<(UObject * & Value)
```

[Разбор связанной реализации](symbols-0188.md#sym-187649)

<a id="sym-187667"></a>

## FDataprepParameterizationWriter::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.h, строка 42 · function

```
FArchive & FDataprepParameterizationWriter::operator <<(FText & Value)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 42–46

```
45 Возвращает *this
```

<a id="sym-187668"></a>

## FDataprepParameterizationWriter::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.h, строка 48 · prototype

```
FArchive & FDataprepParameterizationWriter::operator <<(struct FLazyObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0188.md#sym-187650)

<a id="sym-187669"></a>

## FDataprepParameterizationWriter::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.h, строка 50 · prototype

```
FArchive & FDataprepParameterizationWriter::operator <<(struct FObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0188.md#sym-187651)

<a id="sym-187670"></a>

## FDataprepParameterizationWriter::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.h, строка 52 · prototype

```
FArchive & FDataprepParameterizationWriter::operator <<(struct FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0188.md#sym-187652)

<a id="sym-187671"></a>

## FDataprepParameterizationWriter::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.h, строка 54 · prototype

```
FArchive & FDataprepParameterizationWriter::operator <<(struct FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-0188.md#sym-187653)

<a id="sym-187672"></a>

## FDataprepParameterizationWriter::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.h, строка 56 · prototype

```
FArchive & FDataprepParameterizationWriter::operator <<(struct FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0188.md#sym-187654)

<a id="sym-187673"></a>

## FDataprepParameterizationWriter::GetArchiveName

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.h, строка 58 · prototype

```
FString FDataprepParameterizationWriter::GetArchiveName() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187655)

<a id="sym-187674"></a>

## FDataprepParameterizationReader::FDataprepParameterizationReader

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.h, строка 65 · function

```
FDataprepParameterizationReader::FDataprepParameterizationReader(UObject * Object,TArray<uint8> & InBytes)
```

AST · строки 65–84

```
66 Инициализирует — : FMemoryReader(InBytes, true)
68 Если ( InBytes.Num() > 0 )
70   Вызывает this->SetIsLoading(true)
71   Вызывает this->SetIsPersistent(false)
72   Записывает в ArIgnoreClassRef значение true
73   Записывает в ArIgnoreArchetypeRef значение true
75   Ветка препроцессора — #if USE_STABLE_LOCALIZATION_KEYS
76     Если (GIsEditor && !(ArPortFlags & (PPF_DuplicateVerbatim | PPF_DuplicateForPIE)))
78       Вызывает SetLocalizationNamespace(TextNamespaceUtil::EnsurePackageNamespace(Object))
82   Вызывает Object->Serialize(*this)
```

<a id="sym-187675"></a>

## FDataprepParameterizationReader::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.h, строка 90 · prototype

```
FArchive & FDataprepParameterizationReader::operator <<(FName & Value)
```

[Разбор связанной реализации](symbols-0188.md#sym-187656)

<a id="sym-187676"></a>

## FDataprepParameterizationReader::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.h, строка 92 · prototype

```
FArchive & FDataprepParameterizationReader::operator <<(UObject * & Value)
```

[Разбор связанной реализации](symbols-0188.md#sym-187657)

<a id="sym-187677"></a>

## FDataprepParameterizationReader::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.h, строка 94 · function

```
FArchive & FDataprepParameterizationReader::operator <<(FText & Value)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 94–98

```
97 Возвращает *this
```

<a id="sym-187678"></a>

## FDataprepParameterizationReader::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.h, строка 100 · prototype

```
FArchive & FDataprepParameterizationReader::operator <<(struct FLazyObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0188.md#sym-187658)

<a id="sym-187679"></a>

## FDataprepParameterizationReader::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.h, строка 102 · prototype

```
FArchive & FDataprepParameterizationReader::operator <<(struct FObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0188.md#sym-187659)

<a id="sym-187680"></a>

## FDataprepParameterizationReader::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.h, строка 104 · prototype

```
FArchive & FDataprepParameterizationReader::operator <<(struct FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0188.md#sym-187660)

<a id="sym-187681"></a>

## FDataprepParameterizationReader::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.h, строка 106 · prototype

```
FArchive & FDataprepParameterizationReader::operator <<(struct FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-0188.md#sym-187661)

<a id="sym-187682"></a>

## FDataprepParameterizationReader::operator <<

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.h, строка 108 · prototype

```
FArchive & FDataprepParameterizationReader::operator <<(struct FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0188.md#sym-187662)

<a id="sym-187683"></a>

## FDataprepParameterizationReader::GetArchiveName

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/DataprepParameterizationArchive.h, строка 110 · prototype

```
FString FDataprepParameterizationReader::GetArchiveName() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187663)

<a id="sym-187684"></a>

## UInterchangeDataprepLevelPipeline::ExecutePipeline

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeDataprepPipeline.cpp, строка 14 · function

```
void UInterchangeDataprepLevelPipeline::ExecutePipeline(UInterchangeBaseNodeContainer * NodeContainer,const TArray<UInterchangeSourceData * > & InSourceDatas,const FString & ContentBasePath)
```

AST · строки 14–75

```
16 Если (!NodeContainer)
18   Завершает вызов без значения
21 Вызывает Super::ExecutePipeline(NodeContainer, InSourceDatas, ContentBasePath)
24 Объявляет — const FString PackageSubPath = FPaths::GetBaseFilename(InSourceDatas[0]->GetFilename());
26 Объявляет — auto UpdateFactoryNodes = [this,&PackageSubPath](const FString& NodeUid, UInterchangeFactoryBaseNode* FactoryNode) { // Append prefix to prevent actor's name collision in Dataprep world if (UInterchangeActorFactoryNode* ActorFactoryNode = Cast< UInterchangeActorFactoryNode>(FactoryNode)) { FString NewLabel = PackageSubPath + TEXT("_") + ActorFactoryNode->GetDisplayLabel(); ActorFactoryNode->SetDisplayLabel(NewLabel); } else if (UInterchangeTextureFactoryNode* TextureFactoryNode = Cast<UInterchangeTextureFactoryNode>(FactoryNode)) { TextureFactoryNode->SetCustomSubPath(TEXT("Textures")); } else if (UInterchangeBaseMaterialFactoryNode* MaterialFactoryNode = Cast<UInterchangeBaseMaterialFactoryNode>(FactoryNode)) { if (MaterialFactoryNode->IsA<UInterchangeMaterialFactoryNode>()) { MaterialFactoryNode->SetCustomSubPath(TEXT("Materials/References")); } else if (MaterialFactoryNode->IsA<UInterchangeMaterialFunctionFactoryNode>()) { MaterialFactoryNode->SetCustomSubPath(TEXT("Materials/References/Functions")); } else { MaterialFactoryNode->SetCustomSubPath(TEXT("Materials")); } } else if (UInterchangeStaticMeshFactoryNode* MeshFactoryNode = Cast<UInterchangeStaticMeshFactoryNode>(FactoryNode)) { MeshFactoryNode->SetCustomSubPath(TEXT("Geometries")); } else if (UInterchangeLevelSequenceFactoryNode* SequenceFactoryNode = Cast<UInterchangeLevelSequenceFactoryNode>(FactoryNode)) { SequenceFactoryNode->SetCustomSubPath(TEXT("Animations")); } else if (UInterchangeSceneVariantSetsFactoryNode* VariantFactoryNode = Cast<UInterchangeSceneVariantSetsFactoryNode>(FactoryNode)) { VariantFactoryNode->SetCustomSubPath(TEXT("Variants")); } // Remove UInterchangeSceneImportAssetFactoryNode from the import // #dataprep_todo : Revisit when consumer will have been updated. else if (UInterchangeSceneImportAssetFactoryNode* SceneImportFactoryNode = Cast<UInterchangeSceneImportAssetFactoryNode>(FactoryNode)) { SceneImportFactoryNode->SetEnabled(false); } };
74 Вызывает NodeContainer->IterateNodesOfType<UInterchangeFactoryBaseNode>(UpdateFactoryNodes)
```

<a id="sym-187685"></a>

## UInterchangeDataprepLevelPipeline::ExecutePipeline::__anon129957c00102

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeDataprepPipeline.cpp, строка 27 · function

```
UInterchangeDataprepLevelPipeline::ExecutePipeline::__anon129957c00102(const FString& NodeUid, UInterchangeFactoryBaseNode* FactoryNode)
```

Лямбда AST · строки 27–71

```
26 Захват лямбды — [this,&PackageSubPath]
29 Если (UInterchangeActorFactoryNode* ActorFactoryNode = Cast< UInterchangeActorFactoryNode>(FactoryNode))
31   Объявляет — FString NewLabel = PackageSubPath + TEXT("_") + ActorFactoryNode->GetDisplayLabel();
32   Вызывает ActorFactoryNode->SetDisplayLabel(NewLabel)
34 Иначе
34   Если (UInterchangeTextureFactoryNode* TextureFactoryNode = Cast<UInterchangeTextureFactoryNode>(FactoryNode))
36     Вызывает TextureFactoryNode->SetCustomSubPath(TEXT("Textures"))
38   Иначе
38     Если (UInterchangeBaseMaterialFactoryNode* MaterialFactoryNode = Cast<UInterchangeBaseMaterialFactoryNode>(FactoryNode))
40       Если (MaterialFactoryNode->IsA<UInterchangeMaterialFactoryNode>())
42         Вызывает MaterialFactoryNode->SetCustomSubPath(TEXT("Materials/References"))
44       Иначе
44         Если (MaterialFactoryNode->IsA<UInterchangeMaterialFunctionFactoryNode>())
46           Вызывает MaterialFactoryNode->SetCustomSubPath(TEXT("Materials/References/Functions"))
48         Иначе
50           Вызывает MaterialFactoryNode->SetCustomSubPath(TEXT("Materials"))
53     Иначе
53       Если (UInterchangeStaticMeshFactoryNode* MeshFactoryNode = Cast<UInterchangeStaticMeshFactoryNode>(FactoryNode))
55         Вызывает MeshFactoryNode->SetCustomSubPath(TEXT("Geometries"))
57       Иначе
57         Если (UInterchangeLevelSequenceFactoryNode* SequenceFactoryNode = Cast<UInterchangeLevelSequenceFactoryNode>(FactoryNode))
59           Вызывает SequenceFactoryNode->SetCustomSubPath(TEXT("Animations"))
61         Иначе
61           Если (UInterchangeSceneVariantSetsFactoryNode* VariantFactoryNode = Cast<UInterchangeSceneVariantSetsFactoryNode>(FactoryNode))
63             Вызывает VariantFactoryNode->SetCustomSubPath(TEXT("Variants"))
67           Иначе
67             Если (UInterchangeSceneImportAssetFactoryNode* SceneImportFactoryNode = Cast<UInterchangeSceneImportAssetFactoryNode>(FactoryNode))
69               Вызывает SceneImportFactoryNode->SetEnabled(false)
```

<a id="sym-187686"></a>

## UInterchangeDataprepLevelPipeline::ExecutePostImportPipeline

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeDataprepPipeline.cpp, строка 77 · function

```
void UInterchangeDataprepLevelPipeline::ExecutePostImportPipeline(const UInterchangeBaseNodeContainer * NodeContainer,const FString & FactoryNodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

AST · строки 77–88

```
79 Если (!NodeContainer || !CreatedAsset)
81   Завершает вызов без значения
84 Вызывает Super::ExecutePostImportPipeline(NodeContainer, FactoryNodeKey, CreatedAsset, bIsAReimport)
86 Вызывает CreatedAsset->ClearFlags(RF_Public)
87 Вызывает CreatedAsset->SetFlags(RF_Transactional|RF_Standalone)
```

<a id="sym-187687"></a>

## UInterchangeDataprepLevelPipeline::ExecutePipeline

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeDataprepPipeline.h, строка 18 · prototype

```
void UInterchangeDataprepLevelPipeline::ExecutePipeline(UInterchangeBaseNodeContainer * BaseNodeContainer,const TArray<UInterchangeSourceData * > & SourceDatas,const FString & ContentBasePath)
```

[Разбор связанной реализации](symbols-0188.md#sym-187684)

<a id="sym-187688"></a>

## UInterchangeDataprepLevelPipeline::ExecutePostImportPipeline

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeDataprepPipeline.h, строка 19 · prototype

```
void UInterchangeDataprepLevelPipeline::ExecutePostImportPipeline(const UInterchangeBaseNodeContainer * BaseNodeContainer,const FString & NodeKey,UObject * CreatedAsset,bool bIsAReimport)
```

[Разбор связанной реализации](symbols-0188.md#sym-187686)

<a id="sym-187689"></a>

## FInterchangeFileProducerUtils::DeletePackagePath

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 54 · prototype

```
void FInterchangeFileProducerUtils::DeletePackagePath(const FString & PathToDelete)
```

[Разбор связанной реализации](symbols-0188.md#sym-187726)

Комментарий исходника

```
Delete all the assets stored under the specified path
```

<a id="sym-187690"></a>

## FInterchangeFileProducerUtils::DeletePackagesPath

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 57 · function

```
void FInterchangeFileProducerUtils::DeletePackagesPath(TSet<FString> & PathsToDelete)
```

AST · строки 57–63

```
59 Перебор — for(FString& PathToDelete : PathsToDelete)
61   Вызывает DeletePackagePath( PathToDelete )
```

<a id="sym-187691"></a>

## FInterchangeFileProducerUtils::SelectFileToImport

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 66 · prototype

```
FString FInterchangeFileProducerUtils::SelectFileToImport()
```

[Разбор связанной реализации](symbols-0188.md#sym-187729)

Комментарий исходника

```
Display OS browser, i.e. Windows explorer, to let user select a file
```

<a id="sym-187692"></a>

## FInterchangeFileProducerUtils::SelectDirectory

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 69 · prototype

```
FString FInterchangeFileProducerUtils::SelectDirectory()
```

[Разбор связанной реализации](symbols-0188.md#sym-187730)

Комментарий исходника

```
Display OS browser, i.e. Windows explorer, to let user select a directory
```

<a id="sym-187693"></a>

## FInterchangeFileProducerUtils::SFileProducerImportOptionsWindow::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 75 · function

```
FInterchangeFileProducerUtils::SFileProducerImportOptionsWindow::SLATE_BEGIN_ARGS(SFileProducerImportOptionsWindow)
```

AST · строки 75–76

```
76 Пустое тело функции.
```

<a id="sym-187694"></a>

## FInterchangeFileProducerUtils::SFileProducerImportOptionsWindow::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 84 · function

```
void FInterchangeFileProducerUtils::SFileProducerImportOptionsWindow::Construct(const FArguments & InArgs)
```

AST · строки 84–113

```
86 Записывает в ImportOptions значение InArgs._ImportOptions
87 Записывает в Window значение InArgs._WidgetWindow
89 Объявляет — TSharedPtr<SBox> DetailsViewBox;
91 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(2) [ SAssignNew(DetailsViewBox, SBox) .MinDesiredHeight(InArgs._MinDetailHeight) .MinDesiredWidth(InArgs._MinDetailWidth) ] ]
104 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
105 Объявляет — FDetailsViewArgs DetailsViewArgs;
106 Записывает в DetailsViewArgs.bAllowSearch значение false
107 Записывает в DetailsViewArgs.bAllowMultipleTopLevelObjects значение true
108 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
109 Объявляет — TSharedPtr<IDetailsView> DetailsView = PropertyEditorModule.CreateDetailView(DetailsViewArgs);
111 Вызывает DetailsViewBox->SetContent(DetailsView.ToSharedRef())
112 Вызывает DetailsView->SetObjects(ImportOptions)
```

<a id="sym-187695"></a>

## FInterchangeFileProducerUtils::SFileProducerImportOptionsWindow::SupportsKeyboardFocus

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 115 · function

```
bool FInterchangeFileProducerUtils::SFileProducerImportOptionsWindow::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 115–115

```
115 Возвращает true
```

<a id="sym-187696"></a>

## FInterchangeFileProducerUtils::SFileProducerImportOptionsWindow::OnKeyDown

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 117 · function

```
FReply FInterchangeFileProducerUtils::SFileProducerImportOptionsWindow::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 117–129

```
119 Если (InKeyEvent.GetKey() == EKeys::Escape)
121   Если (Window.IsValid())
123     Вызывает Window.Pin()->RequestDestroyWindow()
125   Возвращает FReply::Handled()
128 Возвращает FReply::Unhandled()
```

<a id="sym-187697"></a>

## FInterchangeFileProducerUtils::GetPipelinesFromSourceData

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 136 · function

```
void FInterchangeFileProducerUtils::GetPipelinesFromSourceData(UInterchangeSourceData & SourceData,TArray<FSoftObjectPath> & OutPipelines)
```

AST · строки 136–166

```
138 Объявляет — const FInterchangeImportSettings& InterchangeImportSettings = FInterchangeProjectSettingsUtils::GetDefaultImportSettings(true);
139 Объявляет — const TMap<FName, FInterchangePipelineStack>& DefaultPipelineStacks = InterchangeImportSettings.PipelineStacks;
140 Объявляет — FName DefaultStackName = FInterchangeProjectSettingsUtils::GetDefaultPipelineStackName(true, SourceData);
142 Вызывает OutPipelines.Empty()
144 Объявляет — UE::Interchange::FScopedTranslator ScopedTranslator(&SourceData);
146 Перебор — for (const TPair<FName, FInterchangePipelineStack>& PipelineStackInfo : DefaultPipelineStacks)
148   Если (PipelineStackInfo.Key == DefaultStackName)
150     Объявляет — const FInterchangePipelineStack& PipelineStack = PipelineStackInfo.Value;
151     Записывает в OutPipelines значение PipelineStack.Pipelines
153     Перебор — for (const FInterchangeTranslatorPipelines& TranslatorPipelines : PipelineStack.PerTranslatorPipelines)
155       Объявляет — const UClass* TranslatorClass = TranslatorPipelines.Translator.LoadSynchronous();
156       Если (ScopedTranslator.GetTranslator()->IsA(TranslatorClass))
158         Записывает в OutPipelines значение TranslatorPipelines.Pipelines
159         Выходит из ближайшего цикла или switch — break;
163     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-187698"></a>

## UInterchangeFileProducer::UInterchangeFileProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 169 · function

```
UInterchangeFileProducer::UInterchangeFileProducer()
```

AST · строки 169–171

```
170 Пустое тело функции.
```

<a id="sym-187699"></a>

## UInterchangeFileProducer::IsActive

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 173 · function

```
bool UInterchangeFileProducer::IsActive()
```

AST · строки 173–176

```
175 Возвращает bGEnableInterchangeProducer
```

<a id="sym-187700"></a>

## UInterchangeFileProducer::Initialize

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 178 · function

```
bool UInterchangeFileProducer::Initialize()
```

AST · строки 178–210

```
180 Объявляет — FText TaskDescription = FText::Format( LOCTEXT( "InterchangeFileProducer_LoadingFile", "Loading {0} ..."), FText::FromString( FilePath ) );
181 Записывает в ProgressTaskPtr значение MakeUnique< FDataprepWorkReporter >( Context.ProgressReporterPtr, TaskDescription, 10.0f, 1.0f )
183 Вызывает ProgressTaskPtr->ReportNextStep( TaskDescription, 7.0f )
185 Если ( FilePath.IsEmpty() )
187   Вызывает LogError( LOCTEXT( "InterchangeFileProducer_Incomplete", "No file has been selected." ) )
188   Возвращает false
192 Если (!FPaths::FileExists( FilePath ))
194   Вызывает LogError( FText::Format( LOCTEXT( "InterchangeFileProducer_NotFound", "File {0} does not exist." ), FText::FromString( FilePath ) ) )
195   Возвращает false
199 Если (!TransientPackage)
201   Записывает в TransientPackage значение NewObject< UPackage >(nullptr, *FPaths::Combine(Context.RootPackagePtr->GetPathName(), *GetName()), RF_Transient)
204 Вызывает TransientPackage->FullyLoad()
206 Объявляет — constexpr EObjectFlags LocalObjectFlags = RF_Public | RF_Standalone | RF_Transactional;
207 Объявляет — FFeedbackContext* InFeedbackContext = Context.ProgressReporterPtr ? Context.ProgressReporterPtr->GetFeedbackContext() : nullptr;
209 Возвращает true
```

<a id="sym-187701"></a>

## UInterchangeFileProducer::InitTranslator

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 212 · function

```
bool UInterchangeFileProducer::InitTranslator()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 212–215

```
214 Возвращает true
```

<a id="sym-187702"></a>

## UInterchangeFileProducer::Execute

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 217 · function

```
bool UInterchangeFileProducer::Execute(TArray<TWeakObjectPtr<UObject>> & OutAssets)
```

AST · строки 217–280

```
219 Объявляет — using namespace FInterchangeFileProducerUtils;
220 Объявляет — using namespace UE::Interchange;
221 Операция — using FInterchangeResults = TTuple<FAssetImportResultRef, FSceneImportResultRef>;
223 Если ( !IsValid() || IsCancelled() )
225   Возвращает false
228 Вызывает ProgressTaskPtr->ReportNextStep( FText::Format( LOCTEXT( "InterchangeFileProducer_ConvertingFile", "Converting {0} ..."), FText::FromString( FilePath ) ), 2.0f )
230 Объявляет — UInterchangeManager& InterchangeManager = UInterchangeManager::GetInterchangeManager();
232 Объявляет — FScopedSourceData ScopedSourceData(FilePath);
234 Объявляет — UInterchangeSourceData* SourceData = ScopedSourceData.GetSourceData();
236 Если (!InterchangeManager.CanTranslateSourceData(SourceData))
238   Возвращает false
241 Объявляет — FImportAssetParameters ImportAssetParameters;
243 Записывает в ImportAssetParameters.bIsAutomated значение true
244 Записывает в ImportAssetParameters.ImportLevel значение Context.WorldPtr.Get()->GetCurrentLevel()
246 Вызывает GetPipelinesFromSourceData(*SourceData, ImportAssetParameters.OverridePipelines)
247 Вызывает ImportAssetParameters.OverridePipelines.Add(FSoftObjectPath(TEXT("/DataprepEditor/DefaultDataprepPipeline.DefaultDataprepPipeline")))
249 Объявляет — const FString PackagePath = TransientPackage->GetPathName();
250 Объявляет — FInterchangeResults ImportResults = InterchangeManager.ImportSceneAsync(PackagePath, SourceData, ImportAssetParameters);
252 Вызывает ImportResults.Get<0>()->WaitUntilDone()
253 Вызывает ImportResults.Get<1>()->WaitUntilDone()
255 Если (!ImportResults.Key->IsValid() || !ImportResults.Value->IsValid())
257   Возвращает false
261 Объявляет — TSet<UObject*> AssetsToAdd;
262 Объявляет — auto AddAssets = [&AssetsToAdd, &PackagePath](const TArray<UObject*>& Objects) { for (UObject* Object : Objects) { if (Object && Object->GetPathName().StartsWith(PackagePath) && !Object->IsA<AActor>()) { AssetsToAdd.Add(Object); } } };
273 Вызывает AddAssets(ImportResults.Get<0>()->GetImportedObjects())
274 Вызывает AddAssets(ImportResults.Get<1>()->GetImportedObjects())
276 Вызывает OutAssets.Reserve(OutAssets.Num() + AssetsToAdd.Num())
277 Вызывает OutAssets.Append(AssetsToAdd.Array())
279 Возвращает !IsCancelled()
```

<a id="sym-187703"></a>

## UInterchangeFileProducer::Execute::__anond2af1f9d0102

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 263 · function

```
UInterchangeFileProducer::Execute::__anond2af1f9d0102(const TArray<UObject*>& Objects)
```

Лямбда AST · строки 263–271

```
262 Захват лямбды — [&AssetsToAdd, &PackagePath]
264 Перебор — for (UObject* Object : Objects)
266   Если (Object && Object->GetPathName().StartsWith(PackagePath) && !Object->IsA<AActor>())
268     Вызывает AssetsToAdd.Add(Object)
```

<a id="sym-187704"></a>

## UInterchangeFileProducer::OnFilePathChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 282 · function

```
void UInterchangeFileProducer::OnFilePathChanged()
```

AST · строки 282–287

```
284 Записывает в FilePath значение FPaths::ConvertRelativePathToFull( FilePath )
285 Вызывает UpdateName()
286 Вызывает OnChanged.Broadcast( this )
```

<a id="sym-187705"></a>

## UInterchangeFileProducer::Reset

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 289 · function

```
void UInterchangeFileProducer::Reset()
```

AST · строки 289–296

```
291 Вызывает ProgressTaskPtr.Reset()
292 Вызывает Assets.Empty()
293 Записывает в TransientPackage значение nullptr
295 Вызывает UDataprepContentProducer::Reset()
```

<a id="sym-187706"></a>

## UInterchangeFileProducer::GetLabel

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 298 · function

```
const FText & UInterchangeFileProducer::GetLabel() const
```

Границы Ctags · строки 298–301

```
300 Возвращает InterchangeFileProducerLabel
```

<a id="sym-187707"></a>

## UInterchangeFileProducer::GetDescription

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 303 · function

```
const FText & UInterchangeFileProducer::GetDescription() const
```

Границы Ctags · строки 303–306

```
305 Возвращает InterchangeFileProducerDescription
```

<a id="sym-187708"></a>

## UInterchangeFileProducer::GetNamespace

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 308 · function

```
FString UInterchangeFileProducer::GetNamespace() const
```

AST · строки 308–311

```
310 Возвращает {}
```

<a id="sym-187709"></a>

## UInterchangeFileProducer::SetFilePath

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 313 · function

```
void UInterchangeFileProducer::SetFilePath(const FString & InFilePath)
```

AST · строки 313–320

```
315 Вызывает Modify()
317 Записывает в FilePath значение InFilePath
319 Вызывает OnFilePathChanged()
```

<a id="sym-187710"></a>

## UInterchangeFileProducer::UpdateName

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 322 · function

```
void UInterchangeFileProducer::UpdateName()
```

AST · строки 322–335

```
324 Если (!FilePath.IsEmpty())
327   Объявляет — FString CleanName = ObjectTools::SanitizeObjectName( FPaths::GetCleanFilename( FilePath ) );
328   Если ( !Rename( *CleanName, nullptr, REN_Test ) )
330     Записывает в CleanName значение MakeUniqueObjectName( GetOuter(), GetClass(), *CleanName ).ToString()
333   Вызывает Rename( *CleanName, nullptr, REN_DontCreateRedirectors | REN_NonTransactional )
```

<a id="sym-187711"></a>

## UInterchangeFileProducer::Supersede

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 337 · function

```
bool UInterchangeFileProducer::Supersede(const UDataprepContentProducer * OtherProducer) const
```

AST · строки 337–344

```
339 Объявляет — const UInterchangeFileProducer* OtherFileProducer = Cast<const UInterchangeFileProducer>(OtherProducer);
341 Возвращает OtherFileProducer != nullptr && !OtherFileProducer->FilePath.IsEmpty() && FilePath == OtherFileProducer->FilePath
```

<a id="sym-187712"></a>

## UInterchangeFileProducer::CanAddToProducersArray

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 346 · function

```
bool UInterchangeFileProducer::CanAddToProducersArray(bool bIsAutomated)
```

AST · строки 346–361

```
348 Если ( bIsAutomated )
350   Возвращает true
353 Записывает в FilePath значение FInterchangeFileProducerUtils::SelectFileToImport()
354 Если ( !FilePath.IsEmpty() )
356   Вызывает UpdateName()
357   Возвращает true
360 Возвращает false
```

<a id="sym-187713"></a>

## UInterchangeFileProducer::PostEditUndo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 363 · function

```
void UInterchangeFileProducer::PostEditUndo()
```

AST · строки 363–368

```
365 Вызывает UDataprepContentProducer::PostEditUndo()
367 Вызывает OnChanged.Broadcast( this )
```

<a id="sym-187714"></a>

## UInterchangeFileProducer::PostEditChangeProperty

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 370 · function

```
void UInterchangeFileProducer::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 370–378

```
372 Объявляет — FProperty* EditedProperty = PropertyChangedEvent.Property;
374 Если ( !EditedProperty || EditedProperty->GetFName() == GET_MEMBER_NAME_CHECKED(UInterchangeFileProducer, FilePath) )
376   Вызывает OnFilePathChanged()
```

<a id="sym-187715"></a>

## SInterchangeFileProducerFileProperty::SLATE_BEGIN_ARGS

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 383 · function

```
SInterchangeFileProducerFileProperty::SLATE_BEGIN_ARGS(SInterchangeFileProducerFileProperty)
```

AST · строки 383–384

```
384 Пустое тело функции.
```

<a id="sym-187716"></a>

## SInterchangeFileProducerFileProperty::Construct

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 390 · function

```
void SInterchangeFileProducerFileProperty::Construct(const FArguments & InArgs)
```

AST · строки 390–422

```
392 Записывает в ProducerPtr значение TWeakObjectPtr< UInterchangeFileProducer >( InArgs._Producer )
394 Объявляет — FSlateFontInfo FontInfo = IDetailLayoutBuilder::GetDetailFont();
396 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SAssignNew(FileName, SEditableText) .IsReadOnly(true) .Text(this, &SInterchangeFileProducerFileProperty::GetFilenameText) .ToolTipText(this, &SInterchangeFileProducerFileProperty::GetFilenameText) .Font( FontInfo ) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .OnClicked(this, &SInterchangeFileProducerFileProperty::OnChangePathClicked ) .ToolTipText(LOCTEXT("ChangeSourcePath_Tooltip", "Browse for a new source file path")) [ SNew(STextBlock) .Text(LOCTEXT("...", "...")) .Font( FontInfo ) ] ] ]
```

<a id="sym-187717"></a>

## SInterchangeFileProducerFileProperty::OnChangePathClicked

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 425 · function

```
FReply SInterchangeFileProducerFileProperty::OnChangePathClicked() const
```

AST · строки 425–442

```
427 Если ( !ProducerPtr.IsValid() )
429   Возвращает FReply::Unhandled()
432 Объявляет — FString SelectedFile = FInterchangeFileProducerUtils::SelectFileToImport();
433 Если (!SelectedFile.IsEmpty())
435   Объявляет — const FScopedTransaction Transaction( LOCTEXT("Producer_SetFilename", "Set Filename") );
437   Вызывает ProducerPtr->SetFilePath( SelectedFile )
438   Вызывает FileName->SetText( GetFilenameText() )
441 Возвращает FReply::Handled()
```

<a id="sym-187718"></a>

## SInterchangeFileProducerFileProperty::GetFilenameText

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 444 · function

```
FText SInterchangeFileProducerFileProperty::GetFilenameText() const
```

AST · строки 444–447

```
446 Возвращает ProducerPtr->FilePath.IsEmpty() ? FText::FromString( TEXT("Select a file") ) : FText::FromString( ProducerPtr->FilePath )
```

<a id="sym-187719"></a>

## FInterchangeContentProducerDetails::CustomizeDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 454 · function

```
void FInterchangeContentProducerDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 454–475

```
456 Объявляет — TArray< TWeakObjectPtr< UObject > > Objects;
457 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
458 Вызывает check(Objects.Num() > 0)
460 Записывает в Producer значение Cast< UDataprepContentProducer >(Objects[0].Get())
461 Вызывает check(Producer)
463 Записывает в AssetProducers значение Cast<UDataprepAssetProducers>(Producer->GetOuter())
464 Вызывает check(AssetProducers)
466 Записывает в ProducerIndex значение INDEX_NONE
467 Цикл — for (int Index = 0; Index < AssetProducers->GetProducersCount(); ++Index)
469   Если (Producer == AssetProducers->GetProducer(Index))
471     Записывает в ProducerIndex значение Index
472     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-187720"></a>

## FInterchangeContentProducerDetails::GetStatusColorAndOpacity

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 477 · function

```
FSlateColor FInterchangeContentProducerDetails::GetStatusColorAndOpacity() const
```

AST · строки 477–480

```
479 Возвращает IsProducerSuperseded() ? FLinearColor::Red : FAppStyle::Get().GetSlateColor("DefaultForeground")
```

<a id="sym-187721"></a>

## FInterchangeContentProducerDetails::IsProducerSuperseded

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 482 · function

```
bool FInterchangeContentProducerDetails::IsProducerSuperseded() const
```

AST · строки 482–485

```
484 Возвращает ProducerIndex != INDEX_NONE ? AssetProducers->IsProducerSuperseded(ProducerIndex) : false
```

<a id="sym-187722"></a>

## FInterchangeFileProducerDetails::CustomizeDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 487 · function

```
void FInterchangeFileProducerDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 487–566

```
489 Вызывает FInterchangeContentProducerDetails::CustomizeDetails(DetailBuilder)
491 Объявляет — UInterchangeFileProducer* FileProducer = Cast< UInterchangeFileProducer >(Producer);
492 Вызывает check( FileProducer )
495 Объявляет — TArray<FName> CategoryNames;
496 Вызывает DetailBuilder.GetCategoryNames( CategoryNames )
497 Вызывает CategoryNames.Remove( FName(TEXT("Warning")) )
499 Вызывает DetailBuilder.HideCategory(FName( TEXT( "Warning" ) ) )
502 Объявляет — IDetailCategoryBuilder& ImportSettingsCategoryBuilder = DetailBuilder.EditCategory( NAME_None, FText::GetEmpty(), ECategoryPriority::Important );
504 Объявляет — TSharedRef<IPropertyHandle> PropertyHandle = DetailBuilder.GetProperty( TEXT("FilePath"), UInterchangeFileProducer::StaticClass() );
505 Вызывает PropertyHandle->MarkHiddenByCustomization()
507 Объявляет — FDetailWidgetRow& CustomAssetImportRow = ImportSettingsCategoryBuilder.AddCustomRow( FText::FromString( TEXT( "Import File" ) ) );
509 Объявляет — TSharedPtr<STextBlock> IconText;
511 Операция — CustomAssetImportRow.NameContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0, 0, 3, 0) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .IsFocusable(false) .IsEnabled(false) // Options button .OnClicked_Lambda( [FileProducer]() -> FReply { //FileProducer->OnChangeImportSettings(); return FReply::Handled(); }) .ToolTipText(LOCTEXT("ChangeImportSettings_Tooltip", "Import Settings")) [ SNew(STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .ColorAndOpacity(FLinearColor::White) .Text(FEditorFontGlyphs::Cog) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SAssignNew(IconText, STextBlock) .Font(FAppStyle::Get().GetFontStyle("FontAwesome.11")) .Text(MakeAttributeLambda([this] { return this->IsProducerSuperseded() ? FEditorFontGlyphs::Exclamation_Triangle : FEditorFontGlyphs::File; })) .ColorAndOpacity(this, &FInterchangeContentProducerDetails::GetStatusColorAndOpacity) ] ]
551 Вызывает IconText->SetToolTipText(MakeAttributeLambda([this] { if (IsProducerSuperseded()) { return LOCTEXT("FInterchangeFileProducerDetails_StatusTextTooltip_Superseded", "This producer is superseded by another one and will be skipped when run."); } return LOCTEXT("FInterchangeFileProducerDetails_StatusTextTooltip", "File input"); }))
560 Операция — CustomAssetImportRow.ValueContent() .MinDesiredWidth( 2000.0f ) [ SNew( SInterchangeFileProducerFileProperty ) .Producer( FileProducer ) ]
```

<a id="sym-187723"></a>

## FInterchangeFileProducerDetails::CustomizeDetails::__anond2af1f9d0202

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 524 · function

```
FReply FInterchangeFileProducerDetails::CustomizeDetails::__anond2af1f9d0202()
```

Лямбда AST · строки 524–527

```
523 Захват лямбды — [FileProducer]
526 Возвращает FReply::Handled()
```

<a id="sym-187724"></a>

## FInterchangeFileProducerDetails::CustomizeDetails::__anond2af1f9d0302

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 544 · function

```
FInterchangeFileProducerDetails::CustomizeDetails::__anond2af1f9d0302
```

Лямбда AST · строки 544–546

```
543 Захват лямбды — [this]
545 Возвращает this->IsProducerSuperseded() ? FEditorFontGlyphs::Exclamation_Triangle : FEditorFontGlyphs::File
```

<a id="sym-187725"></a>

## FInterchangeFileProducerDetails::CustomizeDetails::__anond2af1f9d0402

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 552 · function

```
FInterchangeFileProducerDetails::CustomizeDetails::__anond2af1f9d0402
```

Лямбда AST · строки 552–558

```
551 Захват лямбды — [this]
553 Если (IsProducerSuperseded())
555   Возвращает LOCTEXT("FInterchangeFileProducerDetails_StatusTextTooltip_Superseded", "This producer is superseded by another one and will be skipped when run.")
557 Возвращает LOCTEXT("FInterchangeFileProducerDetails_StatusTextTooltip", "File input")
```

<a id="sym-187726"></a>

## FInterchangeFileProducerUtils::DeletePackagePath

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 568 · function

```
void FInterchangeFileProducerUtils::DeletePackagePath(const FString & PathToDelete)
```

AST · строки 568–626

```
570 Если (PathToDelete.IsEmpty())
572   Завершает вызов без значения
579 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::Get().LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
581 Объявляет — FARFilter Filter;
582 Записывает в Filter.bRecursivePaths значение true
583 Операция — new (Filter.PackagePaths) FName(*PathToDelete)
586 Объявляет — TArray<FAssetData> AssetDataList;
587 Вызывает AssetRegistryModule.Get().GetAssets(Filter, AssetDataList)
589 Объявляет — bool bAllowFolderDelete = false;
592 Операция — struct FEmptyFolderVisitor : public IPlatformFile::FDirectoryVisitor { bool bIsEmpty; FEmptyFolderVisitor() : bIsEmpty(true) { } virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) override { if (!bIsDirectory) { bIsEmpty = false; return false; // abort searching } return true; // continue searching } }
613 Объявляет — FString PathToDeleteOnDisk;
614 Если (FPackageName::TryConvertLongPackageNameToFilename(PathToDelete, PathToDeleteOnDisk))
617   Объявляет — FEmptyFolderVisitor EmptyFolderVisitor;
618   Вызывает IFileManager::Get().IterateDirectoryRecursively(*PathToDeleteOnDisk, EmptyFolderVisitor)
620   Если (EmptyFolderVisitor.bIsEmpty && IFileManager::Get().DeleteDirectory(*PathToDeleteOnDisk, false, true))
622     Вызывает AssetRegistryModule.Get().RemovePath(PathToDelete)
```

<a id="sym-187727"></a>

## FInterchangeFileProducerUtils::DeletePackagePath::FEmptyFolderVisitor::FEmptyFolderVisitor

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 596 · function

```
FInterchangeFileProducerUtils::DeletePackagePath::FEmptyFolderVisitor::FEmptyFolderVisitor()
```

AST · строки 596–599

```
597 Инициализирует — : bIsEmpty(true)
598 Пустое тело функции.
```

<a id="sym-187728"></a>

## FInterchangeFileProducerUtils::DeletePackagePath::FEmptyFolderVisitor::Visit

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 601 · function

```
bool FInterchangeFileProducerUtils::DeletePackagePath::FEmptyFolderVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 601–610

```
603 Если (!bIsDirectory)
605   Записывает в bIsEmpty значение false
606   Возвращает false
609 Возвращает true
```

<a id="sym-187729"></a>

## FInterchangeFileProducerUtils::SelectFileToImport

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 628 · function

```
FString FInterchangeFileProducerUtils::SelectFileToImport()
```

AST · строки 628–691

```
630 Объявляет — TArray<FString> Formats = UInterchangeManager::GetInterchangeManager().GetSupportedFormats(EInterchangeTranslatorType::Scenes);
632 Объявляет — FString FileTypes;
633 Объявляет — FString AllExtensions;
635 Перебор — for( const FString& Format : Formats )
637   Объявляет — TArray<FString> FormatComponents;
638   Вызывает Format.ParseIntoArray( FormatComponents, TEXT( ";" ), false )
640   Цикл — for ( int32 ComponentIndex = 0; ComponentIndex < FormatComponents.Num(); ComponentIndex += 2 )
642     Вызывает check( FormatComponents.IsValidIndex( ComponentIndex + 1 ) )
643     Объявляет — const FString& Extension = FormatComponents[ComponentIndex];
644     Объявляет — const FString& Description = FormatComponents[ComponentIndex + 1];
646     Если ( !AllExtensions.IsEmpty() )
648       Вызывает AllExtensions.AppendChar( TEXT( ';' ) )
650     Вызывает AllExtensions.Append( TEXT( "*." ) )
651     Вызывает AllExtensions.Append( Extension )
653     Если ( !FileTypes.IsEmpty() )
655       Вызывает FileTypes.AppendChar( TEXT( '|' ) )
658     Вызывает FileTypes.Append( FString::Printf( TEXT( "%s (*.%s)|*.%s" ), *Description, *Extension, *Extension ) )
662 Объявляет — FString SupportedExtensions( FString::Printf( TEXT( "All Files (%s)|%s|%s" ), *AllExtensions, *AllExtensions, *FileTypes ) );
664 Объявляет — TArray<FString> OpenedFiles;
665 Объявляет — FString DefaultLocation( FEditorDirectories::Get().GetLastDirectory( ELastDirectory::GENERIC_IMPORT ) );
666 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
668 Объявляет — bool bOpened = false;
669 Если ( DesktopPlatform )
671   Записывает в bOpened значение DesktopPlatform->OpenFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs( nullptr ), LOCTEXT( "FileDialogTitle", "Import Interchange" ).ToString(), DefaultLocation, TEXT( "" ), SupportedExtensions, EFileDialogFlags::None, OpenedFiles )
682 Если ( bOpened && OpenedFiles.Num() > 0 )
684   Объявляет — const FString& OpenedFile = OpenedFiles[0];
685   Вызывает FEditorDirectories::Get().SetLastDirectory( ELastDirectory::GENERIC_IMPORT, FPaths::GetPath(OpenedFile) )
687   Возвращает FPaths::ConvertRelativePathToFull( OpenedFile )
690 Возвращает {}
```

<a id="sym-187730"></a>

## FInterchangeFileProducerUtils::SelectDirectory

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.cpp, строка 693 · function

```
FString FInterchangeFileProducerUtils::SelectDirectory()
```

AST · строки 693–696

```
695 Возвращает {}
```

<a id="sym-187731"></a>

## UInterchangeFileProducer::UInterchangeFileProducer

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.h, строка 23 · prototype

```
UInterchangeFileProducer::UInterchangeFileProducer()
```

[Разбор связанной реализации](symbols-0188.md#sym-187698)

<a id="sym-187732"></a>

## UInterchangeFileProducer::PostEditUndo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.h, строка 27 · prototype

```
void UInterchangeFileProducer::PostEditUndo()
```

[Разбор связанной реализации](symbols-0188.md#sym-187713)

Комментарий исходника

```
UObject interface
```

<a id="sym-187733"></a>

## UInterchangeFileProducer::PostEditChangeProperty

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.h, строка 28 · prototype

```
void UInterchangeFileProducer::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0188.md#sym-187714)

<a id="sym-187734"></a>

## UInterchangeFileProducer::SetFilePath

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.h, строка 32 · prototype

```
void UInterchangeFileProducer::SetFilePath(const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0188.md#sym-187709)

Комментарий исходника

```
Update producer with the desired file
```

<a id="sym-187735"></a>

## UInterchangeFileProducer::GetFilePath

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.h, строка 34 · function

```
const FString & UInterchangeFileProducer::GetFilePath() const
```

Границы Ctags · строки 34–34

```
34 Возвращает FilePath
```

<a id="sym-187736"></a>

## UInterchangeFileProducer::GetLabel

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.h, строка 37 · prototype

```
const FText & UInterchangeFileProducer::GetLabel() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187706)

Комментарий исходника

```
Begin UDataprepContentProducer overrides
```

<a id="sym-187737"></a>

## UInterchangeFileProducer::GetDescription

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.h, строка 38 · prototype

```
const FText & UInterchangeFileProducer::GetDescription() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187707)

<a id="sym-187738"></a>

## UInterchangeFileProducer::GetNamespace

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.h, строка 39 · prototype

```
FString UInterchangeFileProducer::GetNamespace() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187708)

<a id="sym-187739"></a>

## UInterchangeFileProducer::Supersede

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.h, строка 40 · prototype

```
bool UInterchangeFileProducer::Supersede(const UDataprepContentProducer * OtherProducer) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187711)

<a id="sym-187740"></a>

## UInterchangeFileProducer::CanAddToProducersArray

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.h, строка 41 · prototype

```
bool UInterchangeFileProducer::CanAddToProducersArray(bool bIsAutomated)
```

[Разбор связанной реализации](symbols-0188.md#sym-187712)

<a id="sym-187741"></a>

## UInterchangeFileProducer::Initialize

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.h, строка 44 · prototype

```
bool UInterchangeFileProducer::Initialize()
```

[Разбор связанной реализации](symbols-0188.md#sym-187700)

<a id="sym-187742"></a>

## UInterchangeFileProducer::Execute

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.h, строка 45 · prototype

```
bool UInterchangeFileProducer::Execute(TArray<TWeakObjectPtr<UObject>> & OutAssets)
```

[Разбор связанной реализации](symbols-0188.md#sym-187702)

<a id="sym-187743"></a>

## UInterchangeFileProducer::Reset

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.h, строка 46 · prototype

```
void UInterchangeFileProducer::Reset()
```

[Разбор связанной реализации](symbols-0188.md#sym-187705)

<a id="sym-187744"></a>

## UInterchangeFileProducer::IsActive

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.h, строка 47 · prototype

```
bool UInterchangeFileProducer::IsActive()
```

[Разбор связанной реализации](symbols-0188.md#sym-187699)

<a id="sym-187745"></a>

## UInterchangeFileProducer::OnFilePathChanged

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.h, строка 55 · prototype

```
void UInterchangeFileProducer::OnFilePathChanged()
```

[Разбор связанной реализации](symbols-0188.md#sym-187704)

Комментарий исходника

```
Does what is required after setting a new FilePath
```

<a id="sym-187746"></a>

## UInterchangeFileProducer::UpdateName

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.h, строка 58 · prototype

```
void UInterchangeFileProducer::UpdateName()
```

[Разбор связанной реализации](symbols-0188.md#sym-187710)

Комментарий исходника

```
Update the name of the producer based on the filename
```

<a id="sym-187747"></a>

## UInterchangeFileProducer::InitTranslator

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.h, строка 60 · prototype

```
bool UInterchangeFileProducer::InitTranslator()
```

[Разбор связанной реализации](symbols-0188.md#sym-187701)

<a id="sym-187748"></a>

## FInterchangeContentProducerDetails::CustomizeDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.h, строка 76 · prototype

```
void FInterchangeContentProducerDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0188.md#sym-187719)

<a id="sym-187749"></a>

## FInterchangeContentProducerDetails::GetStatusColorAndOpacity

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.h, строка 77 · prototype

```
FSlateColor FInterchangeContentProducerDetails::GetStatusColorAndOpacity() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187720)

<a id="sym-187750"></a>

## FInterchangeContentProducerDetails::IsProducerSuperseded

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.h, строка 78 · prototype

```
bool FInterchangeContentProducerDetails::IsProducerSuperseded() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187721)

<a id="sym-187751"></a>

## FInterchangeFileProducerDetails::MakeDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.h, строка 90 · function

```
TSharedRef<IDetailCustomization> FInterchangeFileProducerDetails::MakeDetails()
```

AST · строки 90–90

```
90 Возвращает MakeShared<FInterchangeFileProducerDetails>()
```

<a id="sym-187752"></a>

## FInterchangeFileProducerDetails::CustomizeDetails

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/InterchangeFileProducer.h, строка 93 · prototype

```
void FInterchangeFileProducerDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0188.md#sym-187722)

Комментарий исходника

```
Called when details should be customized
```

<a id="sym-187753"></a>

## DataprepParameterization::PopulateValueTypeValidationData

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 19 · prototype

```
void DataprepParameterization::PopulateValueTypeValidationData(FArrayProperty * CurrentProperty,FValueTypeValidationData & ValueTypeValidationData)
```

[Разбор связанной реализации](symbols-0188.md#sym-187762)

<a id="sym-187754"></a>

## DataprepParameterization::PopulateValueTypeValidationData

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 20 · prototype

```
void DataprepParameterization::PopulateValueTypeValidationData(FSetProperty * CurrentProperty,FValueTypeValidationData & ValueTypeValidationData)
```

[Разбор связанной реализации](symbols-0188.md#sym-187763)

<a id="sym-187755"></a>

## DataprepParameterization::PopulateValueTypeValidationData

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 21 · prototype

```
void DataprepParameterization::PopulateValueTypeValidationData(FMapProperty * CurrentProperty,FValueTypeValidationData & ValueTypeValidationData)
```

[Разбор связанной реализации](symbols-0188.md#sym-187764)

<a id="sym-187756"></a>

## DataprepParameterization::PopulateValueTypeValidationData

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 22 · prototype

```
void DataprepParameterization::PopulateValueTypeValidationData(FSoftClassProperty * CurrentProperty,FValueTypeValidationData & ValueTypeValidationData)
```

[Разбор связанной реализации](symbols-0188.md#sym-187765)

<a id="sym-187757"></a>

## DataprepParameterization::PopulateValueTypeValidationData

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 23 · prototype

```
void DataprepParameterization::PopulateValueTypeValidationData(FClassProperty * CurrentProperty,FValueTypeValidationData & ValueTypeValidationData)
```

[Разбор связанной реализации](symbols-0188.md#sym-187766)

<a id="sym-187758"></a>

## DataprepParameterization::PopulateValueTypeValidationData

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 24 · prototype

```
void DataprepParameterization::PopulateValueTypeValidationData(FObjectPropertyBase * CurrentProperty,FValueTypeValidationData & ValueTypeValidationData)
```

[Разбор связанной реализации](symbols-0188.md#sym-187767)

<a id="sym-187759"></a>

## DataprepParameterization::PopulateValueTypeValidationData

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 25 · prototype

```
void DataprepParameterization::PopulateValueTypeValidationData(FEnumProperty * CurrentProperty,FValueTypeValidationData & ValueTypeValidationData)
```

[Разбор связанной реализации](symbols-0188.md#sym-187768)

<a id="sym-187760"></a>

## DataprepParameterization::PopulateValueTypeValidationData

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 26 · prototype

```
void DataprepParameterization::PopulateValueTypeValidationData(FStructProperty * CurrentProperty,FValueTypeValidationData & ValueTypeValidationData)
```

[Разбор связанной реализации](symbols-0188.md#sym-187769)

<a id="sym-187761"></a>

## DataprepParameterization::PopulateValueTypeValidationData

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 27 · prototype

```
void DataprepParameterization::PopulateValueTypeValidationData(FProperty * CurrentProperty,FValueTypeValidationData & ValueTypeValidationData)
```

[Разбор связанной реализации](symbols-0188.md#sym-187770)

<a id="sym-187762"></a>

## DataprepParameterization::PopulateValueTypeValidationData

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 29 · function

```
void DataprepParameterization::PopulateValueTypeValidationData(FArrayProperty * CurrentProperty,FValueTypeValidationData & ValueTypeValidationData)
```

AST · строки 29–37

```
31 Если ( CurrentProperty )
33   Вызывает ValueTypeValidationData.Reserve( 2 )
34   Вызывает ValueTypeValidationData.Add( CurrentProperty->GetClass() )
35   Вызывает PopulateValueTypeValidationData( CurrentProperty->Inner, ValueTypeValidationData )
```

<a id="sym-187763"></a>

## DataprepParameterization::PopulateValueTypeValidationData

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 39 · function

```
void DataprepParameterization::PopulateValueTypeValidationData(FSetProperty * CurrentProperty,FValueTypeValidationData & ValueTypeValidationData)
```

AST · строки 39–47

```
41 Если ( CurrentProperty )
43   Вызывает ValueTypeValidationData.Reserve( 2 )
44   Вызывает ValueTypeValidationData.Add( CurrentProperty->GetClass() )
45   Вызывает PopulateValueTypeValidationData( CurrentProperty->ElementProp, ValueTypeValidationData )
```

<a id="sym-187764"></a>

## DataprepParameterization::PopulateValueTypeValidationData

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 49 · function

```
void DataprepParameterization::PopulateValueTypeValidationData(FMapProperty * CurrentProperty,FValueTypeValidationData & ValueTypeValidationData)
```

AST · строки 49–58

```
51 Если ( CurrentProperty )
53   Вызывает ValueTypeValidationData.Reserve( 3 )
54   Вызывает ValueTypeValidationData.Add( CurrentProperty->GetClass() )
55   Вызывает PopulateValueTypeValidationData( CurrentProperty->KeyProp, ValueTypeValidationData )
56   Вызывает PopulateValueTypeValidationData( CurrentProperty->ValueProp, ValueTypeValidationData )
```

<a id="sym-187765"></a>

## DataprepParameterization::PopulateValueTypeValidationData

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 60 · function

```
void DataprepParameterization::PopulateValueTypeValidationData(FSoftClassProperty * CurrentProperty,FValueTypeValidationData & ValueTypeValidationData)
```

AST · строки 60–69

```
62 Если ( CurrentProperty )
64   Вызывает ValueTypeValidationData.Reserve( 2 )
65   Вызывает ValueTypeValidationData.Add( CurrentProperty->GetClass() )
67   Вызывает ValueTypeValidationData.Add( CurrentProperty->MetaClass )
```

<a id="sym-187766"></a>

## DataprepParameterization::PopulateValueTypeValidationData

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 71 · function

```
void DataprepParameterization::PopulateValueTypeValidationData(FClassProperty * CurrentProperty,FValueTypeValidationData & ValueTypeValidationData)
```

AST · строки 71–80

```
73 Если ( CurrentProperty )
75   Вызывает ValueTypeValidationData.Reserve( 2 )
76   Вызывает ValueTypeValidationData.Add( CurrentProperty->GetClass() )
77   Вызывает ValueTypeValidationData.Add( CurrentProperty->PropertyClass )
78   Вызывает ValueTypeValidationData.Add( CurrentProperty->MetaClass )
```

<a id="sym-187767"></a>

## DataprepParameterization::PopulateValueTypeValidationData

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 82 · function

```
void DataprepParameterization::PopulateValueTypeValidationData(FObjectPropertyBase * CurrentProperty,FValueTypeValidationData & ValueTypeValidationData)
```

AST · строки 82–90

```
84 Если ( CurrentProperty )
86   Вызывает ValueTypeValidationData.Reserve( 2 )
87   Вызывает ValueTypeValidationData.Add( CurrentProperty->GetClass() )
88   Вызывает ValueTypeValidationData.Add( CurrentProperty->PropertyClass )
```

<a id="sym-187768"></a>

## DataprepParameterization::PopulateValueTypeValidationData

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 92 · function

```
void DataprepParameterization::PopulateValueTypeValidationData(FEnumProperty * CurrentProperty,FValueTypeValidationData & ValueTypeValidationData)
```

AST · строки 92–101

```
94 Если ( CurrentProperty )
96   Вызывает ValueTypeValidationData.Reserve( 3 )
97   Вызывает ValueTypeValidationData.Add( CurrentProperty->GetClass() )
98   Вызывает ValueTypeValidationData.Add( CurrentProperty->GetEnum() )
99   Вызывает PopulateValueTypeValidationData( CurrentProperty->GetUnderlyingProperty(), ValueTypeValidationData )
```

<a id="sym-187769"></a>

## DataprepParameterization::PopulateValueTypeValidationData

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 103 · function

```
void DataprepParameterization::PopulateValueTypeValidationData(FStructProperty * CurrentProperty,FValueTypeValidationData & ValueTypeValidationData)
```

AST · строки 103–111

```
105 Если ( CurrentProperty )
107   Вызывает ValueTypeValidationData.Reserve( 2 )
108   Вызывает ValueTypeValidationData.Add( CurrentProperty->GetClass() )
109   Вызывает ValueTypeValidationData.Add( CurrentProperty->Struct )
```

<a id="sym-187770"></a>

## DataprepParameterization::PopulateValueTypeValidationData

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 113 · function

```
void DataprepParameterization::PopulateValueTypeValidationData(FProperty * CurrentProperty,FValueTypeValidationData & ValueTypeValidationData)
```

AST · строки 113–162

```
115 Если ( CurrentProperty )
117   Объявляет — int32 NumberOfObject = ValueTypeValidationData.Num();
118   Объявляет — FFieldClass* CurrentClass = CurrentProperty->GetClass();
119   Цикл с условием — while ( CurrentClass && NumberOfObject == ValueTypeValidationData.Num() )
121     Если ( CurrentClass == FArrayProperty::StaticClass() )
123       Вызывает PopulateValueTypeValidationData( static_cast<FArrayProperty*>( CurrentProperty ), ValueTypeValidationData )
125     Иначе
125       Если ( CurrentClass == FSetProperty::StaticClass() )
127         Вызывает PopulateValueTypeValidationData( static_cast<FSetProperty*>( CurrentProperty ), ValueTypeValidationData )
129       Иначе
129         Если ( CurrentClass == FMapProperty::StaticClass() )
131           Вызывает PopulateValueTypeValidationData( static_cast<FMapProperty*>( CurrentProperty ), ValueTypeValidationData )
133         Иначе
133           Если ( CurrentClass == FSoftClassProperty::StaticClass() )
135             Вызывает PopulateValueTypeValidationData( static_cast<FSoftClassProperty*>( CurrentProperty ), ValueTypeValidationData )
137           Иначе
137             Если ( CurrentClass == FClassProperty::StaticClass() )
139               Вызывает PopulateValueTypeValidationData( static_cast<FClassProperty*>( CurrentProperty ), ValueTypeValidationData )
141             Иначе
141               Если ( CurrentClass == FObjectPropertyBase::StaticClass() )
143                 Вызывает PopulateValueTypeValidationData( static_cast<FObjectPropertyBase*>( CurrentProperty ), ValueTypeValidationData )
145               Иначе
145                 Если ( CurrentClass == FEnumProperty::StaticClass() )
147                   Вызывает PopulateValueTypeValidationData( static_cast<FEnumProperty*>( CurrentProperty ), ValueTypeValidationData )
149                 Иначе
149                   Если ( CurrentClass == FStructProperty::StaticClass() )
151                     Вызывает PopulateValueTypeValidationData( static_cast<FStructProperty*>( CurrentProperty ), ValueTypeValidationData )
154     Записывает в CurrentClass значение CurrentClass->GetSuperClass()
157   Если ( NumberOfObject == ValueTypeValidationData.Num() )
159     Вызывает ValueTypeValidationData.Add( CurrentProperty->GetClass() )
```

<a id="sym-187771"></a>

## DataprepParameterization::GetAddressOf

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 165 · function

```
void * DataprepParameterization::GetAddressOf(const FArrayProperty & Property,void * BaseAddress,int32 ContainerIndex)
```

AST · строки 165–181

```
167 Объявляет — void* AddressOfArray = Property.ContainerPtrToValuePtr<void*>( BaseAddress, 0 );
168 Если ( ContainerIndex == INDEX_NONE )
171   Возвращает AddressOfArray
174 Объявляет — FScriptArrayHelper ArrayHelper( &Property, AddressOfArray );
175 Если ( ArrayHelper.IsValidIndex(ContainerIndex) )
177   Возвращает ArrayHelper.GetRawPtr( ContainerIndex )
180 Возвращает nullptr
```

<a id="sym-187772"></a>

## DataprepParameterization::GetAddressOf

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 183 · function

```
void * DataprepParameterization::GetAddressOf(const FSetProperty & Property,void * BaseAddress,int32 ContainerIndex)
```

AST · строки 183–200

```
185 Объявляет — void* AddressOfSet = Property.ContainerPtrToValuePtr<void*>( BaseAddress, 0 );
186 Если ( ContainerIndex == INDEX_NONE )
189   Возвращает AddressOfSet
192 Объявляет — FScriptSetHelper SetHelper(&Property, Property.ContainerPtrToValuePtr<void*>( BaseAddress, 0 ) );
193 Объявляет — int32 RealIndex = SetHelper.FindInternalIndex( ContainerIndex );
194 Если ( SetHelper.IsValidIndex( RealIndex ) )
196   Возвращает SetHelper.GetElementPtr( RealIndex )
199 Возвращает nullptr
```

<a id="sym-187773"></a>

## DataprepParameterization::GetAddressOf

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 202 · function

```
void * DataprepParameterization::GetAddressOf(const FMapProperty & Property,void * BaseAddress,int32 ContainerIndex)
```

AST · строки 202–219

```
204 Объявляет — void* AddressOfMap = Property.ContainerPtrToValuePtr<void*>( BaseAddress, 0 );
205 Если ( ContainerIndex == INDEX_NONE )
208   Возвращает AddressOfMap
211 Объявляет — FScriptMapHelper MapHelper(&Property, Property.ContainerPtrToValuePtr<void*>( BaseAddress, 0 ) );
212 Объявляет — int32 RealIndex = MapHelper.FindInternalIndex( ContainerIndex );
213 Если ( MapHelper.IsValidIndex( RealIndex ) )
215   Возвращает MapHelper.GetPairPtr( RealIndex )
218 Возвращает nullptr
```

<a id="sym-187774"></a>

## DataprepParameterization::GetAddressOf

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 221 · function

```
void * DataprepParameterization::GetAddressOf(const FProperty & Property,void * BaseAddress,int32 ContainerIndex)
```

AST · строки 221–243

```
223 Объявляет — FFieldClass* Class = Property.GetClass();
224 Если ( Class == FArrayProperty::StaticClass() )
226   Возвращает GetAddressOf( static_cast<const FArrayProperty&>( Property ), BaseAddress, ContainerIndex )
228 Иначе
228   Если ( Class == FSetProperty::StaticClass() )
230     Возвращает GetAddressOf( static_cast<const FSetProperty&>( Property ), BaseAddress, ContainerIndex )
232   Иначе
232     Если ( Class == FMapProperty::StaticClass() )
234       Возвращает GetAddressOf( static_cast<const FMapProperty&>( Property ), BaseAddress, ContainerIndex )
237 Если ( Property.ArrayDim > ContainerIndex )
239   Возвращает Property.ContainerPtrToValuePtr<void*>( BaseAddress, FMath::Max( ContainerIndex, 0 ) )
242 Возвращает nullptr
```

<a id="sym-187775"></a>

## DataprepParameterization::GetOuterForPropertyFinding

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 249 · function

```
FFieldVariant DataprepParameterization::GetOuterForPropertyFinding(FProperty * Property)
```

AST · строки 249–291

```
251 Если ( !Property )
253   Возвращает nullptr
256 Объявляет — FFieldClass* PropertyClass = Property->GetClass();
257 Цикл с условием — while ( PropertyClass )
259   Если ( PropertyClass == FStructProperty::StaticClass() )
261     Объявляет — FStructProperty* StructProperty = static_cast<FStructProperty*>(Property);
262     Объявляет — UScriptStruct* ScriptStruct = StructProperty->Struct;
267     Если (ScriptStruct && ScriptStruct->GetName().StartsWith( TEXT("STRUCT_REINST_") ) )
270       Возвращает nullptr
272     Возвращает ScriptStruct
274   Иначе
274     Если (PropertyClass == FObjectPropertyBase::StaticClass())
276       Объявляет — FObjectPropertyBase* ObjectProperty = static_cast<FObjectPropertyBase*>(Property);
277       Объявляет — UClass* Class = ObjectProperty->PropertyClass;
279       Если ( Class && bool(Class->ClassFlags & (CLASS_NewerVersionExists | CLASS_Transient) ) )
282         Возвращает nullptr
284       Возвращает Class
287   Записывает в PropertyClass значение PropertyClass->GetSuperClass()
290 Возвращает Property
```

<a id="sym-187776"></a>

## DataprepParameterization::GetDeepestLevelOfValidCache

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 298 · function

```
int32 DataprepParameterization::GetDeepestLevelOfValidCache(const FDataprepParameterizationBinding & Binding,void * & OutPropertyValueAddress)
```

AST · строки 298–369

```
300 Объявляет — FFieldVariant CurrentOuter;
302 Если ( UObject* ObjectBinded = Binding.ObjectBinded )
305   Записывает в CurrentOuter значение ObjectBinded->GetClass()
306   Объявляет — void* CurrentPropertyValueAddresss = ObjectBinded;
307   Объявляет — void* LastValidValueAddress = ObjectBinded;
309   Объявляет — const TArray<FDataprepPropertyLink>& PropertyChain = Binding.PropertyChain;
311   Цикл — for ( int32 Level = 0; Level < PropertyChain.Num(); Level++ )
313     Объявляет — bool bAbortCacheValidation = true;
315     Объявляет — FProperty* CurentProperty = PropertyChain[Level].CachedProperty.Get();
316     Если ( CurentProperty )
318       Записывает в CurrentPropertyValueAddresss значение GetAddressOf( *CurentProperty, CurrentPropertyValueAddresss, PropertyChain[Level].ContainerIndex )
321       Объявляет — bool bPropertySeamsValid = false;
322       Если ( FFieldVariant CurrentPropertyOuter = CurentProperty->GetOwnerVariant() )
324         Если ( CurrentPropertyOuter == CurrentOuter )
326           Записывает в bPropertySeamsValid значение true
328         Иначе
328           Если ( UStruct* CurrentOuterAsStruct = CurrentOuter.Get<UStruct>() )
331             Объявляет — FFieldVariant PropertyOuter = CurentProperty->GetOwnerVariant();
332             Записывает в CurrentOuterAsStruct значение CurrentOuterAsStruct->GetSuperStruct()
333             Цикл с условием — while ( !bPropertySeamsValid && CurrentOuterAsStruct )
335               Записывает в bPropertySeamsValid значение (CurrentOuterAsStruct == PropertyOuter.ToUObject())
336               Записывает в CurrentOuterAsStruct значение CurrentOuterAsStruct->GetSuperStruct()
342       Записывает в CurrentOuter значение GetOuterForPropertyFinding( CurentProperty )
344       Записывает в bAbortCacheValidation значение !( CurrentPropertyValueAddresss && bPropertySeamsValid && CurrentOuter )
346     Иначе
348       Записывает в CurrentPropertyValueAddresss значение nullptr
351     Если ( bAbortCacheValidation )
353       Операция — Level--
354       Записывает в OutPropertyValueAddress значение LastValidValueAddress
355       Возвращает Level
358     Записывает в LastValidValueAddress значение CurrentPropertyValueAddresss
362   Записывает в OutPropertyValueAddress значение LastValidValueAddress
363   Возвращает PropertyChain.Num() - 1
367 Записывает в OutPropertyValueAddress значение nullptr
368 Возвращает INDEX_NONE
```

<a id="sym-187777"></a>

## DataprepParameterization::GetPropertyFromBinding

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 377 · function

```
FProperty * DataprepParameterization::GetPropertyFromBinding(FDataprepParameterizationBinding & Binding,void * & OutPropertyValueAddress)
```

AST · строки 377–450

```
379 Если ( !Binding.ObjectBinded )
381   Возвращает nullptr
385 Объявляет — int32 LevelIndex = GetDeepestLevelOfValidCache( Binding, OutPropertyValueAddress );
388 Объявляет — FFieldVariant CurrentOuter = Binding.ObjectBinded->GetClass();
389 Если ( LevelIndex != INDEX_NONE )
391   Записывает в CurrentOuter значение GetOuterForPropertyFinding( Binding.PropertyChain[LevelIndex].CachedProperty.Get() )
395 Операция — LevelIndex++
400 Объявляет — FProperty* PropertyAtCurrentLevel = nullptr;
401 Объявляет — TArray<FDataprepPropertyLink>& PropertyChain = Binding.PropertyChain;
402 Цикл с условием — while ( LevelIndex < PropertyChain.Num() && CurrentOuter )
404   Объявляет — FDataprepPropertyLink& PropertyLink = Binding.PropertyChain[LevelIndex];
405   Записывает в PropertyAtCurrentLevel значение FindFProperty<FProperty>(CurrentOuter.Get<UStruct>(), PropertyLink.PropertyName)
406   Если (!PropertyAtCurrentLevel)
408     Если ( UStruct* OuterAsStruct = CurrentOuter.Get<UStruct>() )
410       Записывает в OuterAsStruct значение OuterAsStruct->GetSuperStruct()
411       Цикл с условием — while ( !PropertyAtCurrentLevel && OuterAsStruct )
413         Записывает в PropertyAtCurrentLevel значение FindFProperty<FProperty>(OuterAsStruct, PropertyLink.PropertyName)
414         Записывает в OuterAsStruct значение OuterAsStruct->GetSuperStruct()
419   Записывает в PropertyLink.CachedProperty значение PropertyAtCurrentLevel
420   Записывает в CurrentOuter значение GetOuterForPropertyFinding( PropertyAtCurrentLevel)
421   Операция — LevelIndex++
425 Если ( LevelIndex == PropertyChain.Num() && CurrentOuter )
427   Записывает в PropertyAtCurrentLevel значение PropertyChain.Last().CachedProperty.Get()
428   Объявляет — FValueTypeValidationData ValueTypeValidationData;
429   Вызывает PopulateValueTypeValidationData( PropertyAtCurrentLevel, ValueTypeValidationData )
432   Если ( Binding.ValueTypeValidationData.Num() == 0 )
434     Записывает в Binding.ValueTypeValidationData значение ValueTypeValidationData
438   Если ( ValueTypeValidationData == Binding.ValueTypeValidationData )
440     Возвращает PropertyAtCurrentLevel
442   Иначе
444     Вызывает UE_LOGF( LogDataprepCore, Warning, "A binding was invalid because it's type changed" )
445     Записывает в OutPropertyValueAddress значение nullptr
449 Возвращает nullptr
```

<a id="sym-187778"></a>

## DataprepParameterization::GetPropertyFromBinding

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 456 · function

```
FProperty * DataprepParameterization::GetPropertyFromBinding(FDataprepParameterizationBinding & Binding)
```

AST · строки 456–460

```
458 Объявляет — void* DummyPointer;
459 Возвращает GetPropertyFromBinding( Binding, DummyPointer )
```

<a id="sym-187779"></a>

## DataprepParameterization::CopyValue

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 462 · function

```
void DataprepParameterization::CopyValue(FProperty & DestinationProperty,void * DestinationAddress,FProperty & SourceProperty,void * SourceAddress)
```

AST · строки 462–483

```
464 Объявляет — FFieldClass* PropertyClass = DestinationProperty.GetClass();
466 Вызывает check(PropertyClass == SourceProperty.GetClass() )
469 Если (PropertyClass == FBoolProperty::StaticClass())
471   Объявляет — const bool bSourceValue = static_cast<FBoolProperty&>( SourceProperty ).GetPropertyValue( SourceAddress );
472   Вызывает static_cast<FBoolProperty&>( DestinationProperty ).SetPropertyValue( DestinationAddress, bSourceValue )
474 Иначе
474   Если ( DestinationProperty.ArrayDim != SourceProperty.ArrayDim )
476     Объявляет — FProperty& SmallerProperty = DestinationProperty.ArrayDim > SourceProperty.ArrayDim ? SourceProperty : DestinationProperty;
477     Вызывает SmallerProperty.CopySingleValue( DestinationAddress, SourceAddress )
479   Иначе
481     Вызывает DestinationProperty.CopyCompleteValue( DestinationAddress, SourceAddress )
```

<a id="sym-187780"></a>

## FValueTypeValidationData::Serialize

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 486 · function

```
bool FValueTypeValidationData::Serialize(FArchive & Ar)
```

AST · строки 486–492

```
488 Операция — Ar << ObjectData
489 Операция — Ar << PropertyData
490 Операция — Ar << PropertyTypeData
491 Возвращает true
```

<a id="sym-187781"></a>

## FValueTypeValidationData::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 494 · function

```
void FValueTypeValidationData::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 494–501

```
496 Вызывает Collector.AddReferencedObjects(ObjectData)
497 Перебор — for (TFieldPath<FProperty>& Prop : PropertyData)
499   Вызывает Prop->AddReferencedObjects(Collector)
```

<a id="sym-187782"></a>

## FDataprepParameterizationBinding::FDataprepParameterizationBinding

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 503 · function

```
FDataprepParameterizationBinding::FDataprepParameterizationBinding(UDataprepParameterizableObject * InObjectBinded,TArray<FDataprepPropertyLink> InPropertyChain)
```

AST · строки 503–515

```
504 Инициализирует — : ObjectBinded( InObjectBinded ) , PropertyChain( MoveTemp( InPropertyChain ) ) , ValueTypeValidationData()
508 Если ( PropertyChain.Num() > 0 )
510   Если ( FProperty* Property = PropertyChain.Last().CachedProperty.Get() )
512     Вызывает DataprepParameterization::PopulateValueTypeValidationData( Property, ValueTypeValidationData )
```

<a id="sym-187783"></a>

## FDataprepParameterizationBinding::operator ==

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 517 · function

```
bool FDataprepParameterizationBinding::operator ==(const FDataprepParameterizationBinding & Other) const
```

AST · строки 517–521

```
520 Возвращает ObjectBinded == Other.ObjectBinded && PropertyChain == Other.PropertyChain
```

<a id="sym-187784"></a>

## GetTypeHash

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 523 · function

```
uint32 GetTypeHash(const FDataprepParameterizationBinding & Binding)
```

AST · строки 523–528

```
526 Возвращает HashCombine( GetTypeHash( Binding.ObjectBinded ), GetTypeHash( Binding.PropertyChain ) )
```

<a id="sym-187785"></a>

## GetTypeHash

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 530 · function

```
uint32 GetTypeHash(const TArray<FDataprepPropertyLink> & PropertyLinks)
```

AST · строки 530–539

```
532 Объявляет — uint32 Hash = GetTypeHash( PropertyLinks.Num() );
533 Перебор — for ( const FDataprepPropertyLink& PropertyLink : PropertyLinks )
535   Записывает в Hash значение HashCombine( Hash, GetTypeHash( PropertyLink ) )
538 Возвращает Hash
```

<a id="sym-187786"></a>

## UDataprepParameterizationBindings::ContainsBinding

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 541 · function

```
bool UDataprepParameterizationBindings::ContainsBinding(const TSharedRef<FDataprepParameterizationBinding> & Binding) const
```

Возвращает результат BindingToParameterName.Contains с аргументами  Binding . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 541–544

```
543 Возвращает BindingToParameterName.Contains( Binding )
```

<a id="sym-187787"></a>

## UDataprepParameterizationBindings::GetParameterNameForBinding

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 546 · function

```
FName UDataprepParameterizationBindings::GetParameterNameForBinding(const TSharedRef<FDataprepParameterizationBinding> & Binding) const
```

Возвращает результат BindingToParameterName.FindRef с аргументами  Binding . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 546–549

```
548 Возвращает BindingToParameterName.FindRef( Binding )
```

<a id="sym-187788"></a>

## UDataprepParameterizationBindings::GetBindingsFromObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 551 · function

```
const UDataprepParameterizationBindings::FSetOfBinding * UDataprepParameterizationBindings::GetBindingsFromObject(const UDataprepParameterizableObject * Object) const
```

Возвращает результат ObjectToBindings.Find с аргументами  Object . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 551–554

```
553 Возвращает ObjectToBindings.Find( Object )
```

<a id="sym-187789"></a>

## UDataprepParameterizationBindings::GetBindingsFromParameter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 556 · function

```
const UDataprepParameterizationBindings::FSetOfBinding * UDataprepParameterizationBindings::GetBindingsFromParameter(const FName & ParameterName) const
```

Возвращает результат NameToBindings.Find с аргументами  ParameterName . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 556–559

```
558 Возвращает NameToBindings.Find( ParameterName )
```

<a id="sym-187790"></a>

## UDataprepParameterizationBindings::HasBindingsForParameter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 561 · function

```
bool UDataprepParameterizationBindings::HasBindingsForParameter(const FName & ParameterName) const
```

Возвращает результат NameToBindings.Contains с аргументами  ParameterName . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 561–564

```
563 Возвращает NameToBindings.Contains( ParameterName )
```

<a id="sym-187791"></a>

## UDataprepParameterizationBindings::HasBindingsFromObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 566 · function

```
bool UDataprepParameterizationBindings::HasBindingsFromObject(UDataprepParameterizableObject * Object) const
```

Возвращает результат ObjectToBindings.Contains с аргументами  Object . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 566–569

```
568 Возвращает ObjectToBindings.Contains( Object )
```

<a id="sym-187792"></a>

## UDataprepParameterizationBindings::Add

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 571 · function

```
void UDataprepParameterizationBindings::Add(const TSharedRef<FDataprepParameterizationBinding> & Binding,const FName & ParamerterName,FSetOfBinding & OutBindingsContainedByNewBinding)
```

AST · строки 571–620

```
573 Вызывает Modify()
575 Объявляет — uint32 BindingHash = GetTypeHash( Binding.Get() );
577 Если ( FName* ExistingParameterName = BindingToParameterName.FindByHash( BindingHash, Binding ) )
579   Если ( *ExistingParameterName != ParamerterName )
582     Вызывает NameToBindings.FindRef( *ExistingParameterName ).RemoveByHash( BindingHash, Binding )
586 Вызывает BindingToParameterName.AddByHash( BindingHash, Binding, ParamerterName )
587 Вызывает NameToBindings.FindOrAdd( ParamerterName ).AddByHash( BindingHash, Binding )
589 Объявляет — FSetOfBinding& BindingsFromSameObject = ObjectToBindings.FindOrAdd( Binding->ObjectBinded );
591 Перебор — for ( TSharedRef<FDataprepParameterizationBinding>& PossibleSubBinding : BindingsFromSameObject )
593   Если ( PossibleSubBinding->PropertyChain.Num() >= Binding->PropertyChain.Num() )
595     Объявляет — TArray<FDataprepPropertyLink> PropertyChain = PossibleSubBinding->PropertyChain;
596     Цикл с условием — while ( PropertyChain.Num() > Binding->PropertyChain.Num() )
598       Вызывает PropertyChain.RemoveAt( PropertyChain.Num() - 1, EAllowShrinking::No )
601     Если ( PropertyChain == Binding->PropertyChain )
603       Вызывает OutBindingsContainedByNewBinding.Add( PossibleSubBinding )
605     Иначе
605       Если ( PropertyChain.Num() > 0 )
607         Записывает в PropertyChain.Last().ContainerIndex значение INDEX_NONE
608         Если ( PropertyChain == Binding->PropertyChain )
610           Вызывает OutBindingsContainedByNewBinding.Add( PossibleSubBinding )
617 Вызывает BindingsFromSameObject.AddByHash( BindingHash, Binding )
```

<a id="sym-187793"></a>

## UDataprepParameterizationBindings::RemoveBinding

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 622 · function

```
FName UDataprepParameterizationBindings::RemoveBinding(const TSharedRef<FDataprepParameterizationBinding> & Binding)
```

AST · строки 622–668

```
624 Объявляет — uint32 BindingHash = GetTypeHash( Binding.Get() );
625 Если ( FName* ParameterName = BindingToParameterName.FindByHash( BindingHash, Binding ) )
627   Вызывает Modify()
630   Вызывает BindingToParameterName.RemoveByHash( BindingHash, Binding )
634   Если ( FSetOfBinding* BindingsMappedToParameter = NameToBindings.Find( *ParameterName ) )
636     Если ( BindingsMappedToParameter->Num() <= 1 )
638       Вызывает NameToBindings.Remove( *ParameterName )
640     Иначе
642       Вызывает BindingsMappedToParameter->RemoveByHash( BindingHash, Binding )
649   Объявляет — UDataprepParameterizableObject* Object = Binding->ObjectBinded;
650   Объявляет — uint32 ObjectHash = GetTypeHash( Object );
651   Если ( FSetOfBinding* BindingsMappedToObject = ObjectToBindings.FindByHash( ObjectHash, Object ) )
653     Если ( BindingsMappedToObject->Num() <= 1 )
655       Вызывает ObjectToBindings.RemoveByHash( ObjectHash, Object )
657     Иначе
659       Вызывает BindingsMappedToObject->RemoveByHash( BindingHash, Binding )
664   Возвращает *ParameterName
667 Возвращает NAME_None
```

<a id="sym-187794"></a>

## UDataprepParameterizationBindings::RemoveAllBindingsFromObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 670 · function

```
TSet<FName> UDataprepParameterizationBindings::RemoveAllBindingsFromObject(UDataprepParameterizableObject * Object)
```

AST · строки 670–688

```
672 Если ( FSetOfBinding* Bindings = ObjectToBindings.Find( Object ) )
674   Вызывает Modify()
677   Объявляет — TSet<FName> ParameterNames;
678   Объявляет — TArray<TSharedRef<FDataprepParameterizationBinding>> BindingsToRemove( Bindings->Array() );
679   Перебор — for ( TSharedRef<FDataprepParameterizationBinding>& Binding : BindingsToRemove )
681     Вызывает ParameterNames.Add( RemoveBinding( Binding ) )
684   Возвращает ParameterNames
687 Возвращает {}
```

<a id="sym-187795"></a>

## UDataprepParameterizationBindings::GetContainingBinding

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 690 · function

```
TSharedPtr<FDataprepParameterizationBinding> UDataprepParameterizationBindings::GetContainingBinding(const TSharedRef<FDataprepParameterizationBinding> & Binding) const
```

AST · строки 690–718

```
692 Если ( Binding->ObjectBinded )
694   Объявляет — TSharedRef<FDataprepParameterizationBinding> PossibleContainingBinding = MakeShared<FDataprepParameterizationBinding>( Binding.Get() );
696   Цикл с условием — while ( PossibleContainingBinding->PropertyChain.Num() > 0 )
698     Если ( BindingToParameterName.Contains( PossibleContainingBinding ) )
700       Вызывает PossibleContainingBinding->ValueTypeValidationData.Empty()
701       Вызывает DataprepParameterization::PopulateValueTypeValidationData( PossibleContainingBinding->PropertyChain.Last().CachedProperty.Get(), PossibleContainingBinding->ValueTypeValidationData )
702       Возвращает PossibleContainingBinding
705     Объявляет — int32& ContainerIndex = PossibleContainingBinding->PropertyChain.Last().ContainerIndex;
706     Если ( ContainerIndex != INDEX_NONE )
708       Записывает в ContainerIndex значение INDEX_NONE
710     Иначе
712       Вызывает PossibleContainingBinding->PropertyChain.Pop( EAllowShrinking::No )
717 Возвращает {}
```

<a id="sym-187796"></a>

## UDataprepParameterizationBindings::GetBindingToParameterName

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 720 · function

```
const UDataprepParameterizationBindings::FBindingToParameterNameMap & UDataprepParameterizationBindings::GetBindingToParameterName() const
```

Границы Ctags · строки 720–723

```
722 Возвращает BindingToParameterName
```

<a id="sym-187797"></a>

## UDataprepParameterizationBindings::GetParameterizedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 725 · function

```
TArray<UDataprepParameterizableObject * > UDataprepParameterizationBindings::GetParameterizedObjects() const
```

AST · строки 725–730

```
727 Объявляет — TArray<UDataprepParameterizableObject*> Objects;
728 Вызывает ObjectPtrDecay(ObjectToBindings).GenerateKeyArray( Objects )
729 Возвращает Objects
```

<a id="sym-187798"></a>

## UDataprepParameterizationBindings::Serialize

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 732 · function

```
void UDataprepParameterizationBindings::Serialize(FArchive & Ar)
```

AST · строки 732–744

```
734 Вызывает Super::Serialize( Ar )
736 Если ( Ar.IsSaving() )
738   Вызывает Save( Ar )
740 Иначе
740   Если ( Ar.IsLoading() )
742     Вызывает Load( Ar )
```

<a id="sym-187799"></a>

## UDataprepParameterizationBindings::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 746 · function

```
void UDataprepParameterizationBindings::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 746–763

```
748 Объявляет — UDataprepParameterizationBindings* Bindings = CastChecked<UDataprepParameterizationBindings>( InThis );
750 Перебор — for ( auto& Pair : Bindings->ObjectToBindings )
752   Вызывает Collector.AddReferencedObject( Pair.Key )
754   Объявляет — FSetOfBinding& BindingSet = Pair.Value;
755   Перебор — for ( TSharedRef<FDataprepParameterizationBinding>& Binding : BindingSet )
757     Вызывает Collector.AddReferencedObject( Binding->ObjectBinded )
758     Вызывает Binding->ValueTypeValidationData.AddReferencedObjects(Collector)
762 Вызывает Super::AddReferencedObjects( InThis, Collector )
```

<a id="sym-187800"></a>

## UDataprepParameterizationBindings::Save

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 765 · function

```
void UDataprepParameterizationBindings::Save(FArchive & Ar)
```

AST · строки 765–808

```
769 Объявляет — int32 NumberOfParameter = NameToBindings.Num();
770 Операция — Ar << NumberOfParameter
771 Перебор — for ( const TPair<FName, FSetOfBinding>& PairNameAndBindings : NameToBindings )
773   Объявляет — FName ParameterName = PairNameAndBindings.Key;
774   Операция — Ar << ParameterName
775   Объявляет — int32 NumberOfBinding = PairNameAndBindings.Value.Num();
776   Операция — Ar << NumberOfBinding
782 Объявляет — int32 NumberOfObjectBinded = ObjectToBindings.Num();
783 Операция — Ar << NumberOfObjectBinded
784 Перебор — for ( const auto& PairObjectAndBindings : ObjectToBindings )
786   Объявляет — UDataprepParameterizableObject* Object = PairObjectAndBindings.Key;
787   Операция — Ar << Object
788   Объявляет — int32 NumberOfBinding = PairObjectAndBindings.Value.Num();
789   Операция — Ar << NumberOfBinding
795 Объявляет — int32 NumberOfBinding = BindingToParameterName.Num();
796 Операция — Ar << NumberOfBinding
797 Объявляет — UScriptStruct* StaticStruct = FDataprepParameterizationBinding::StaticStruct();
799 Перебор — for (const TPair<TSharedRef<FDataprepParameterizationBinding>, FName>& PairBindingToParameterName : BindingToParameterName)
801   Объявляет — FDataprepParameterizationBinding& Binding = PairBindingToParameterName.Key.Get();
802   Вызывает StaticStruct->SerializeItem( Ar, &Binding, nullptr )
804   Объявляет — FName ParameterName = PairBindingToParameterName.Value;
805   Операция — Ar << ParameterName
```

<a id="sym-187801"></a>

## UDataprepParameterizationBindings::Load

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 810 · function

```
void UDataprepParameterizationBindings::Load(FArchive & Ar)
```

AST · строки 810–878

```
814 Объявляет — int32 NumOfUniqueParameterName;
815 Операция — Ar << NumOfUniqueParameterName
816 Вызывает NameToBindings.Empty( NumOfUniqueParameterName )
818 Цикл — for ( int32 Index = 0; Index < NumOfUniqueParameterName; Index++ )
820   Объявляет — FName ParameterName;
821   Операция — Ar << ParameterName
822   Объявляет — FSetOfBinding& Bindings = NameToBindings.FindOrAdd( ParameterName );
824   Объявляет — int32 NumOfBindingForParameter;
825   Операция — Ar << NumOfBindingForParameter
826   Вызывает Bindings.Reserve( NumOfBindingForParameter )
832 Объявляет — int32 NumOfObjectBinded;
833 Операция — Ar << NumOfObjectBinded
834 Вызывает ObjectToBindings.Empty( NumOfObjectBinded )
836 Цикл — for ( int32 Index = 0; Index < NumOfObjectBinded; Index++ )
838   Объявляет — UDataprepParameterizableObject* Object = nullptr;
839   Операция — Ar << Object
841   Объявляет — FSetOfBinding& Bindings = ObjectToBindings.FindOrAdd( Object );
843   Объявляет — int32 NumOfBindingForObject;
844   Операция — Ar << NumOfBindingForObject
845   Вызывает Bindings.Reserve( NumOfBindingForObject )
851 Объявляет — int32 NumOfBindings;
852 Операция — Ar << NumOfBindings
853 Вызывает BindingToParameterName.Empty( NumOfBindings )
855 Объявляет — UScriptStruct* StaticStruct = FDataprepParameterizationBinding::StaticStruct();
857 Цикл — for (int32 Index = 0; Index < NumOfBindings; Index++)
859   Объявляет — TSharedRef<FDataprepParameterizationBinding> BindingPtr = MakeShared<FDataprepParameterizationBinding>();
860   Объявляет — FDataprepParameterizationBinding& Binding = BindingPtr.Get();
861   Вызывает StaticStruct->SerializeItem( Ar, &Binding, nullptr )
863   Объявляет — FName ParameterizationName;
864   Операция — Ar << ParameterizationName
866   Если ( Binding.ObjectBinded )
868     Объявляет — uint32 BindingHash = GetTypeHash( Binding );
870     Вызывает BindingToParameterName.AddByHash( BindingHash, BindingPtr, ParameterizationName )
872     Вызывает NameToBindings.FindOrAdd( ParameterizationName ).AddByHash( BindingHash, BindingPtr )
874     Вызывает ObjectToBindings.FindOrAdd( BindingPtr->ObjectBinded ).AddByHash( BindingHash, MoveTemp( BindingPtr ) )
```

<a id="sym-187802"></a>

## UDataprepParameterization::UDataprepParameterization

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 881 · function

```
UDataprepParameterization::UDataprepParameterization()
```

AST · строки 881–884

```
883 Записывает в OnObjectModifiedHandle значение FCoreUObjectDelegates::OnObjectModified.AddUObject( this, &UDataprepParameterization::OnObjectModified )
```

<a id="sym-187803"></a>

## UDataprepParameterization::PostInitProperties

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 886 · function

```
void UDataprepParameterization::PostInitProperties()
```

AST · строки 886–901

```
888 Вызывает Super::PostInitProperties()
890 Если ( !HasAnyFlags( RF_ClassDefaultObject | RF_NeedLoad ) )
892   Вызывает SetFlags( RF_Public )
894   Если ( !BindingsContainer )
896     Записывает в BindingsContainer значение NewObject<UDataprepParameterizationBindings>( this, NAME_None, RF_Transactional )
899   Вызывает GenerateClass()
```

<a id="sym-187804"></a>

## UDataprepParameterization::PostLoad

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 903 · function

```
void UDataprepParameterization::PostLoad()
```

AST · строки 903–938

```
905 Если ( !HasAnyFlags( RF_ClassDefaultObject | RF_NeedLoad ) )
907   Вызывает SetFlags( RF_Public )
909   Если ( !BindingsContainer )
911     Записывает в BindingsContainer значение NewObject<UDataprepParameterizationBindings>(this, NAME_None, RF_Transactional)
915   Вызывает PrepareCustomClassForNewClassGeneration()
916   Объявляет — UClass* OldClass = CustomContainerClass;
917   Записывает в CustomContainerClass значение nullptr
919   Вызывает LoadParameterization()
921   Если ( OldClass )
923     Вызывает DoReinstancing( OldClass, false )
924     Вызывает OnTellInstancesToReloadTheirSerializedData.Broadcast()
925     Вызывает CastChecked<UDataprepAsset>( GetOuter() )->OnParameterizedObjectsStatusChanged.Broadcast( nullptr )
928   Объявляет — TArray<UDataprepParameterizableObject*> ParameterizedObjects = BindingsContainer->GetParameterizedObjects();
929   Перебор — for ( UDataprepParameterizableObject* Object : ParameterizedObjects )
931     Если ( Object )
933       Вызывает AddBindingToPostEditOfParameterizableObject( *Object, false )
937 Вызывает Super::PostLoad()
```

<a id="sym-187805"></a>

## UDataprepParameterization::Serialize

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 940 · function

```
void UDataprepParameterization::Serialize(FArchive & Ar)
```

AST · строки 940–950

```
942 Если ( Ar.IsSaving() && !HasAnyFlags( RF_ClassDefaultObject ) )
945   Вызывает ParameterizationStorage.Empty(CustomContainerClass->GetMinAlignment())
946   Объявляет — FDataprepParameterizationWriter Writer(DefaultParameterisation, ParameterizationStorage);
949 Вызывает Super::Serialize( Ar )
```

<a id="sym-187806"></a>

## UDataprepParameterization::PostTransacted

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 952 · function

```
void UDataprepParameterization::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 952–974

```
954 Если ( TransactionEvent.GetChangedProperties().Contains( GET_MEMBER_NAME_CHECKED( UDataprepParameterization, ParameterizationStorage ) ) )
957   Вызывает PrepareCustomClassForNewClassGeneration()
958   Объявляет — UClass* OldClass = CustomContainerClass;
959   Записывает в CustomContainerClass значение nullptr
961   Вызывает LoadParameterization()
963   Вызывает DoReinstancing( OldClass, false )
965   Вызывает OnTellInstancesToReloadTheirSerializedData.Broadcast()
967   Вызывает CastChecked<UDataprepAsset>( GetOuter() )->OnParameterizedObjectsStatusChanged.Broadcast( nullptr )
970 Если ( TransactionEvent.GetChangedProperties().Contains( GET_MEMBER_NAME_CHECKED( UDataprepParameterization, BindingsContainer ) ) )
```

<a id="sym-187807"></a>

## UDataprepParameterization::FinishDestroy

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 976 · function

```
void UDataprepParameterization::FinishDestroy()
```

AST · строки 976–993

```
978 Вызывает FCoreUObjectDelegates::OnObjectModified.Remove( OnObjectModifiedHandle )
980 Если ( BindingsContainer )
982   Объявляет — TArray<UDataprepParameterizableObject*> ParameterizedObjects = BindingsContainer->GetParameterizedObjects();
983   Перебор — for ( UDataprepParameterizableObject* Object : ParameterizedObjects )
985     Если ( Object )
987       Вызывает RemoveBindingToPostEditOfParameterizableObject( *Object, false )
992 Вызывает Super::FinishDestroy()
```

<a id="sym-187808"></a>

## UDataprepParameterization::OnObjectModified

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 995 · function

```
void UDataprepParameterization::OnObjectModified(UObject * Object)
```

AST · строки 995–1001

```
997 Если ( Object == DefaultParameterisation )
999   Вызывает Modify()
```

<a id="sym-187809"></a>

## UDataprepParameterization::GetDefaultObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1003 · function

```
UObject * UDataprepParameterization::GetDefaultObject()
```

AST · строки 1003–1006

```
1005 Возвращает DefaultParameterisation
```

<a id="sym-187810"></a>

## UDataprepParameterization::BindObjectProperty

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1008 · function

```
bool UDataprepParameterization::BindObjectProperty(UDataprepParameterizableObject * Object,const TArray<FDataprepPropertyLink> & PropertyChain,const FName & Name)
```

AST · строки 1008–1100

```
1010 Если ( Object && FDataprepParameterizationUtils::IsPropertyChainValid( PropertyChain ) && !Name.IsNone() )
1012   Вызывает Modify()
1014   Объявляет — TSharedRef<FDataprepParameterizationBinding> Binding = MakeShared<FDataprepParameterizationBinding>( Object, PropertyChain );
1015   Объявляет — void* AddressOfTheValueFromBinding;
1017   Объявляет — FName OldParameterName = BindingsContainer->GetParameterNameForBinding( Binding );
1018   Если ( OldParameterName == Name )
1020     Возвращает !Name.IsNone()
1023   Объявляет — bool bClassNeedUpdate = false;
1024   Если ( OldParameterName != Name )
1026     Вызывает RemoveBinding( Binding, bClassNeedUpdate )
1029   Объявляет — bool bBindingWasAdded = false;
1030   Объявляет — bool bAddingFullProperty = PropertyChain.Last().ContainerIndex == INDEX_NONE;
1031   Объявляет — bool bIsFirstBindingFromObject = false;
1034   Если ( DataprepParameterization::GetDeepestLevelOfValidCache( Binding.Get(), AddressOfTheValueFromBinding) == PropertyChain.Num() - 1 )
1036     Записывает в bIsFirstBindingFromObject значение !BindingsContainer->HasBindingsFromObject( Object )
1037     Объявляет — UDataprepParameterizationBindings::FSetOfBinding BindingsToRemove;
1039     Если ( FProperty** PropertyPtr = NameToParameterizationProperty.Find( Name ) )
1041       Объявляет — FProperty* PropertyFromParameterization = *PropertyPtr;
1042       Объявляет — FProperty* PropertyFromBinding = PropertyChain.Last().CachedProperty.Get();
1044       Если ( !bAddingFullProperty || PropertyFromParameterization->ArrayDim == PropertyFromBinding->ArrayDim )
1046         Объявляет — FValueTypeValidationData ValueTypeValidationData;
1047         Вызывает DataprepParameterization::PopulateValueTypeValidationData( PropertyFromParameterization, ValueTypeValidationData )
1048         Если ( ValueTypeValidationData == Binding->ValueTypeValidationData )
1050           Вызывает BindingsContainer->Add( Binding, Name, BindingsToRemove )
1051           Записывает в bBindingWasAdded значение true
1055     Иначе
1057       Вызывает BindingsContainer->Add( Binding, Name, BindingsToRemove )
1059       Объявляет — FProperty* PropertyFromBinding = PropertyChain.Last().CachedProperty.Get();
1062       Объявляет — FProperty* NewProperty = AddPropertyToClass( Name, *PropertyFromBinding, bAddingFullProperty );
1064       Записывает в bClassNeedUpdate значение true
1065       Записывает в bBindingWasAdded значение true
1068     Перебор — for ( TSharedRef<FDataprepParameterizationBinding>& BindingToRemove : BindingsToRemove )
1070       Вызывает RemoveBinding( BindingToRemove, bClassNeedUpdate )
1074   Если ( bClassNeedUpdate )
1076     Вызывает UpdateClass()
1079   Если ( bBindingWasAdded )
1081     Вызывает UpdateParameterizationFromBinding( Binding )
1083     Если ( bIsFirstBindingFromObject )
1085       Вызывает AddBindingToPostEditOfParameterizableObject( *Object, true )
1088     Если ( bIsFirstBindingFromObject )
1090       Вызывает AddBindingToPostEditOfParameterizableObject( *Object, true )
1093     Объявляет — TSet<UObject*> Objects;
1094     Вызывает Objects.Add( Object )
1095     Вызывает CastChecked<UDataprepAsset>( GetOuter() )->OnParameterizedObjectsStatusChanged.Broadcast( &Objects )
1099 Возвращает false
```

<a id="sym-187811"></a>

## UDataprepParameterization::IsObjectPropertyBinded

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1102 · function

```
bool UDataprepParameterization::IsObjectPropertyBinded(UDataprepParameterizableObject * Object,const TArray<FDataprepPropertyLink> & PropertyChain) const
```

AST · строки 1102–1106

```
1104 Объявляет — TSharedRef<FDataprepParameterizationBinding> Binding= MakeShared<FDataprepParameterizationBinding>( Object, PropertyChain );
1105 Возвращает BindingsContainer->ContainsBinding( Binding )
```

<a id="sym-187812"></a>

## UDataprepParameterization::GetNameOfParameterForObjectProperty

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1108 · function

```
FName UDataprepParameterization::GetNameOfParameterForObjectProperty(UDataprepParameterizableObject * Object,const TArray<struct FDataprepPropertyLink> & PropertyChain) const
```

AST · строки 1108–1112

```
1110 Объявляет — TSharedRef<FDataprepParameterizationBinding> Binding = MakeShared<FDataprepParameterizationBinding>(Object, PropertyChain);
1111 Возвращает BindingsContainer->GetParameterNameForBinding(Binding)
```

<a id="sym-187813"></a>

## UDataprepParameterization::RemoveBindedObjectProperty

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1114 · function

```
void UDataprepParameterization::RemoveBindedObjectProperty(UDataprepParameterizableObject * Object,const TArray<FDataprepPropertyLink> & PropertyChain)
```

AST · строки 1114–1132

```
1116 Объявляет — TSharedRef<FDataprepParameterizationBinding> Binding = MakeShared<FDataprepParameterizationBinding>( Object, PropertyChain );
1118 Вызывает Modify()
1120 Объявляет — bool bClassWasModified;
1121 Если ( RemoveBinding( Binding, bClassWasModified ) )
1123   Если ( bClassWasModified )
1125     Вызывает UpdateClass()
1128   Объявляет — TSet<UObject*> Objects;
1129   Вызывает Objects.Add( Object )
1130   Вызывает CastChecked<UDataprepAsset>( GetOuter() )->OnParameterizedObjectsStatusChanged.Broadcast( &Objects )
```

<a id="sym-187814"></a>

## UDataprepParameterization::RemoveBindingFromObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1134 · function

```
void UDataprepParameterization::RemoveBindingFromObjects(const TArrayView<UDataprepParameterizableObject * > & Objects)
```

AST · строки 1134–1167

```
1136 Вызывает Modify()
1137 Объявляет — TSet<FName> ParameterPotentiallyRemoved;
1138 Объявляет — TSet<UObject*> UniqueObjects;
1139 Вызывает UniqueObjects.Reserve( Objects.Num() )
1141 Перебор — for ( UDataprepParameterizableObject* Object : Objects )
1143   Если ( Object )
1145     Вызывает ParameterPotentiallyRemoved.Append( BindingsContainer->RemoveAllBindingsFromObject( Object ) )
1146     Вызывает UniqueObjects.Add( Object )
1147     Вызывает RemoveBindingToPostEditOfParameterizableObject( *Object, true )
1151 Объявляет — bool bClassWasChanged = false;
1152 Перебор — for ( const FName& Name : ParameterPotentiallyRemoved )
1154   Если ( !BindingsContainer->HasBindingsForParameter( Name ) )
1156     Вызывает NameToParameterizationProperty.Remove( Name )
1157     Записывает в bClassWasChanged значение true
1161 Если ( bClassWasChanged )
1163   Вызывает UpdateClass()
1166 Вызывает CastChecked<UDataprepAsset>( GetOuter() )->OnParameterizedObjectsStatusChanged.Broadcast( &UniqueObjects )
```

<a id="sym-187815"></a>

## UDataprepParameterization::UpdateParameterizationFromBinding

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1169 · function

```
void UDataprepParameterization::UpdateParameterizationFromBinding(const TSharedRef<FDataprepParameterizationBinding> & Binding)
```

AST · строки 1169–1195

```
1171 Объявляет — FName ParameterModified = BindingsContainer->GetParameterNameForBinding( Binding );
1172 Объявляет — FProperty* ParameterizationProperty = NameToParameterizationProperty.FindRef( ParameterModified );
1173 Если ( ParameterizationProperty )
1175   Объявляет — void* AddressOfObjectValue = nullptr;
1176   Если ( FProperty * ObjectProperty = DataprepParameterization::GetPropertyFromBinding( Binding.Get(), AddressOfObjectValue ) )
1178     Вызывает Modify()
1179     Объявляет — void* AddressOfParameterizationValue = DataprepParameterization::GetAddressOf( *ParameterizationProperty, DefaultParameterisation, INDEX_NONE );
1180     Вызывает DataprepParameterization::CopyValue( *ParameterizationProperty, AddressOfParameterizationValue, *ObjectProperty, AddressOfObjectValue )
1183     Объявляет — FEditPropertyChain EditChain;
1184     Вызывает EditChain.AddHead( ParameterizationProperty )
1185     Вызывает EditChain.SetActivePropertyNode( ParameterizationProperty )
1186     Объявляет — FPropertyChangedEvent EditPropertyChangeEvent( ParameterizationProperty, EPropertyChangeType::ValueSet );
1187     Объявляет — FPropertyChangedChainEvent EditChangeChainEvent( EditChain, EditPropertyChangeEvent );
1188     Вызывает DefaultParameterisation->PostEditChangeChainProperty( EditChangeChainEvent )
1190     Объявляет — TSet<UObject*> Objects;
1191     Вызывает Objects.Add( DefaultParameterisation )
1192     Вызывает CastChecked<UDataprepAsset>( GetOuter() )->OnParameterizedObjectsStatusChanged.Broadcast( &Objects )
```

<a id="sym-187816"></a>

## UDataprepParameterization::GetExistingParameterNamesForType

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1197 · function

```
void UDataprepParameterization::GetExistingParameterNamesForType(FProperty * Property,bool bIsDescribingFullProperty,TSet<FString> & OutValidExistingNames,TSet<FString> & OutInvalidNames) const
```

AST · строки 1197–1227

```
1199 Вызывает OutValidExistingNames.Empty( NameToParameterizationProperty.Num() )
1200 Вызывает OutInvalidNames.Empty( NameToParameterizationProperty.Num() )
1202 Объявляет — FValueTypeValidationData ValidationData;
1203 Вызывает DataprepParameterization::PopulateValueTypeValidationData( Property, ValidationData )
1205 Перебор — for ( const TPair<FName, FProperty*>& Pair : NameToParameterizationProperty )
1207   Если ( FProperty* ParameterizationProperty = Pair.Value )
1209     Объявляет — bool bWasAdded = false;
1210     Если ( Property && ParameterizationProperty->GetClass() == Property->GetClass() && ( !bIsDescribingFullProperty || ParameterizationProperty->ArrayDim == Property->ArrayDim ) )
1212       Объявляет — FValueTypeValidationData ValidationDataForParameterizationProperty;
1213       Вызывает DataprepParameterization::PopulateValueTypeValidationData( ParameterizationProperty, ValidationDataForParameterizationProperty )
1214       Если ( ValidationDataForParameterizationProperty == ValidationData )
1216         Записывает в bWasAdded значение true
1217         Вызывает OutValidExistingNames.Add( Pair.Key.ToString() )
1221     Если ( !bWasAdded )
1223       Вызывает OutInvalidNames.Add( Pair.Key.ToString() )
```

<a id="sym-187817"></a>

## UDataprepParameterization::DuplicateObjectParamaterization

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1229 · function

```
void UDataprepParameterization::DuplicateObjectParamaterization(const UDataprepParameterizableObject * InObject,UDataprepParameterizableObject * OutObject)
```

AST · строки 1229–1241

```
1231 Если (const UDataprepParameterizationBindings::FSetOfBinding* BindingsSet = BindingsContainer->GetBindingsFromObject(InObject))
1233   Объявляет — TArray<TSharedRef<FDataprepParameterizationBinding>> OriginalBindings = BindingsSet->Array();
1235   Перебор — for (TSharedRef<FDataprepParameterizationBinding> Binding : OriginalBindings)
1237     Объявляет — const FName ParamName = BindingsContainer->GetParameterNameForBinding(Binding);
1238     Вызывает BindObjectProperty(OutObject, Binding->PropertyChain, ParamName)
```

<a id="sym-187818"></a>

## UDataprepParameterization::GenerateClass

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1243 · function

```
void UDataprepParameterization::GenerateClass()
```

AST · строки 1243–1278

```
1245 Если ( !CustomContainerClass )
1247   Вызывает CreateClassObject()
1250   Вызывает NameToParameterizationProperty.KeySort([](const FName& First, const FName& Second) { return !First.LexicalLess(Second); })
1255   Перебор — for ( TPair<FName, FProperty*>& Pair : NameToParameterizationProperty )
1257     Объявляет — FProperty* NewProperty = CastField<FProperty>(FField::Duplicate(Pair.Value, CustomContainerClass, Pair.Key));
1258     Записывает в NewProperty->PropertyFlags значение CPF_Edit
1262     Объявляет — FArchive Ar;
1263     Вызывает NewProperty->LinkWithoutChangingOffset( Ar )
1266     Вызывает CustomContainerClass->AddCppProperty( NewProperty )
1268     Записывает в Pair.Value значение NewProperty
1271   Вызывает CustomContainerClass->Bind()
1272   Вызывает CustomContainerClass->StaticLink( true )
1273   Вызывает CustomContainerClass->AssembleReferenceTokenStream( true )
1275   Записывает в DefaultParameterisation значение static_cast<UDataprepParameterizableObject*>( CustomContainerClass->GetDefaultObject( true ) )
1276   Записывает в OnParameterizationDefaultObjectPostEditHandle значение DefaultParameterisation->GetOnPostEdit().AddUObject( this, &UDataprepParameterization::OnParameterizationDefaultObjectPostEdit )
```

<a id="sym-187819"></a>

## UDataprepParameterization::GenerateClass::__anon820ba4af0102

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1251 · function

```
UDataprepParameterization::GenerateClass::__anon820ba4af0102(const FName& First, const FName& Second)
```

Лямбда AST · строки 1251–1253

```
1250 Захват лямбды — []
1252 Возвращает !First.LexicalLess(Second)
```

<a id="sym-187820"></a>

## UDataprepParameterization::UpdateClass

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1280 · function

```
void UDataprepParameterization::UpdateClass()
```

AST · строки 1280–1295

```
1282 Вызывает OnCustomClassAboutToBeUpdated.Broadcast()
1285 Вызывает PrepareCustomClassForNewClassGeneration()
1287 Объявляет — UClass* OldClass = CustomContainerClass;
1289 Записывает в CustomContainerClass значение nullptr
1292 Вызывает GenerateClass()
1294 Вызывает DoReinstancing( OldClass )
```

<a id="sym-187821"></a>

## UDataprepParameterization::LoadParameterization

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1297 · function

```
void UDataprepParameterization::LoadParameterization()
```

AST · строки 1297–1355

```
1299 Если ( !CustomContainerClass )
1301   Вызывает CreateClassObject()
1303   Объявляет — TSet<TSharedRef<FDataprepParameterizationBinding>> BindingToRemove;
1304   Вызывает NameToParameterizationProperty.Empty( NameToParameterizationProperty.Num() )
1306   Перебор — for ( const TPair<TSharedRef<FDataprepParameterizationBinding>, FName>& Binding : BindingsContainer->GetBindingToParameterName() )
1308     Объявляет — const FName& BindingName = Binding.Value;
1310     Объявляет — FProperty* PropertyFromChain = DataprepParameterization::GetPropertyFromBinding( Binding.Key.Get() );
1311     Объявляет — FProperty** PropertyFromParameterizationClass = NameToParameterizationProperty.Find( BindingName );
1313     Если ( PropertyFromChain && !PropertyFromParameterizationClass )
1315       Объявляет — FProperty* NewProperty = AddPropertyToClass( BindingName, *PropertyFromChain, Binding.Key->PropertyChain.Last().ContainerIndex == INDEX_NONE );
1317     Иначе
1317       Если ( !PropertyFromChain || PropertyFromChain->GetClass() != (*PropertyFromParameterizationClass)->GetClass() )
1319         Вызывает BindingToRemove.Add( Binding.Key )
1324   Объявляет — TSet<UObject*> ObjectsToNotify;
1325   Перебор — for ( const TSharedRef<FDataprepParameterizationBinding>& InvalidBinding : BindingToRemove )
1327     Вызывает BindingsContainer->RemoveBinding( InvalidBinding )
1328     Вызывает ObjectsToNotify.Add( InvalidBinding->ObjectBinded )
1332   Вызывает NameToParameterizationProperty.KeySort( [](const FName& First, const FName& Second) { return !First.LexicalLess( Second ); })
1337   Перебор — for ( const TPair<FName, FProperty*>& Pair : NameToParameterizationProperty )
1339     Вызывает CustomContainerClass->AddCppProperty( Pair.Value )
1342   Вызывает CustomContainerClass->Bind()
1343   Вызывает CustomContainerClass->StaticLink(true)
1344   Вызывает CustomContainerClass->AssembleReferenceTokenStream(true)
1346   Записывает в DefaultParameterisation значение static_cast<UDataprepParameterizableObject*>( CustomContainerClass->GetDefaultObject(true) )
1347   Объявляет — FDataprepParameterizationReader Reader( DefaultParameterisation, ParameterizationStorage );
1348   Записывает в OnParameterizationDefaultObjectPostEditHandle значение DefaultParameterisation->GetOnPostEdit().AddUObject( this, &UDataprepParameterization::OnParameterizationDefaultObjectPostEdit )
1350   Если ( ObjectsToNotify.Num() > 0 )
1352     Вызывает CastChecked<UDataprepAsset>( GetOuter() )->OnParameterizedObjectsStatusChanged.Broadcast( &ObjectsToNotify )
```

<a id="sym-187822"></a>

## UDataprepParameterization::LoadParameterization::__anon820ba4af0202

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1333 · function

```
UDataprepParameterization::LoadParameterization::__anon820ba4af0202(const FName& First, const FName& Second)
```

Лямбда AST · строки 1333–1335

```
1332 Захват лямбды — []
1334 Возвращает !First.LexicalLess( Second )
```

<a id="sym-187823"></a>

## UDataprepParameterization::PrepareCustomClassForNewClassGeneration

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1357 · function

```
void UDataprepParameterization::PrepareCustomClassForNewClassGeneration()
```

AST · строки 1357–1371

```
1359 Если ( CustomContainerClass )
1361   Объявляет — const FString OldClassName = MakeUniqueObjectName( GetTransientPackage(), CustomContainerClass->GetClass(), *FString::Printf(TEXT("%s_REINST"), *CustomContainerClass->GetName()) ).ToString();
1362   Обновляет CustomContainerClass->ClassFlags операцией |= с CLASS_NewerVersionExists
1363   Вызывает CustomContainerClass->ClearFlags( RF_Public | RF_Standalone )
1364   Вызывает CustomContainerClass->Rename( *OldClassName, GetTransientPackage(), REN_DontCreateRedirectors | REN_DoNotDirty )
1365   Вызывает CustomContainerClass->SetFlags( RF_Transient | RF_NewerVersionExists )
1366   Вызывает CustomContainerClass->GetDefaultObject()->SetFlags( RF_Transient | RF_NewerVersionExists )
1369   Вызывает DefaultParameterisation->GetOnPostEdit().Remove( OnParameterizationDefaultObjectPostEditHandle )
```

<a id="sym-187824"></a>

## UDataprepParameterization::CreateClassObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1373 · function

```
void UDataprepParameterization::CreateClassObject()
```

AST · строки 1373–1379

```
1375 Вызывает check( !CustomContainerClass )
1377 Записывает в CustomContainerClass значение NewObject<UClass>(GetOutermost(), FName(TEXT("Parameterization")), RF_Transient)
1378 Вызывает CustomContainerClass->SetSuperStruct( UDataprepParameterizableObject::StaticClass() )
```

<a id="sym-187825"></a>

## UDataprepParameterization::DoReinstancing

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1381 · function

```
void UDataprepParameterization::DoReinstancing(UClass * OldClass,bool bMigrateData)
```

AST · строки 1381–1437

```
1383 Если ( OldClass && CustomContainerClass )
1386   Объявляет — UObject* OldCDO = OldClass->GetDefaultObject();
1387   Объявляет — UObject* NewCDO = CustomContainerClass->GetDefaultObject();
1389   Если ( bMigrateData )
1391     Объявляет — UEngine::FCopyPropertiesForUnrelatedObjectsParams Options;
1392     Записывает в Options.bNotifyObjectReplacement значение true
1393     Вызывает UEngine::CopyPropertiesForUnrelatedObjects( OldClass->GetDefaultObject(), CustomContainerClass->GetDefaultObject(), Options )
1397   Объявляет — TArray<UObject*> Objects;
1398   Объявляет — constexpr bool bIncludeDerivedClasses = false;
1399   Вызывает GetObjectsOfClass( OldClass, Objects, bIncludeDerivedClasses )
1400   Объявляет — TMap<UObject*, UObject*> OldToNew;
1401   Вызывает OldToNew.Reserve( Objects.Num() + 1 )
1402   Перебор — for (UObject* OldObject : Objects)
1404     Если ( OldObject && OldObject->IsValidLowLevel() )
1406       Объявляет — FName ObjectName = OldObject->GetFName();
1407       Объявляет — UObject* Outer = OldObject->GetOuter();
1408       Вызывает OldObject->Rename( nullptr, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors )
1410       Записывает в ObjectName значение MakeUniqueObjectName( Outer, CustomContainerClass, ObjectName )
1411       Объявляет — UObject* Object = NewObject<UObject>( Outer, CustomContainerClass, ObjectName, OldObject->GetFlags() );
1413       Если ( bMigrateData )
1415         Объявляет — UEngine::FCopyPropertiesForUnrelatedObjectsParams Options;
1416         Записывает в Options.bNotifyObjectReplacement значение true
1417         Вызывает UEngine::CopyPropertiesForUnrelatedObjects( OldObject, Object, Options )
1420       Вызывает OldToNew.Add( OldObject, Object )
1424   Вызывает OldToNew.Add( OldCDO, NewCDO )
1430   Если ( !bMigrateData && GEngine)
1432     Вызывает GEngine->NotifyToolsOfObjectReplacement(OldToNew)
1435   Вызывает OnCustomClassWasUpdated.Broadcast( OldToNew )
```

<a id="sym-187826"></a>

## UDataprepParameterization::AddPropertyToClass

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1439 · function

```
FProperty * UDataprepParameterization::AddPropertyToClass(const FName & ParameterisationPropertyName,FProperty & Property,bool bAddFullProperty)
```

AST · строки 1439–1463

```
1441 Если ( !NameToParameterizationProperty.Find( ParameterisationPropertyName ) )
1443   Объявляет — FProperty* NewProperty = CastFieldChecked<FProperty>(FField::Duplicate(&Property, CustomContainerClass, ParameterisationPropertyName));
1444   Записывает в NewProperty->PropertyFlags значение CPF_Edit | CPF_NonTransactional
1446   Если ( !bAddFullProperty )
1448     Записывает в NewProperty->ArrayDim значение 1
1453   Объявляет — FArchive Ar;
1454   Вызывает NewProperty->LinkWithoutChangingOffset( Ar )
1457   Вызывает NameToParameterizationProperty.Add( ParameterisationPropertyName, NewProperty )
1459   Возвращает NewProperty
1462 Возвращает nullptr
```

<a id="sym-187827"></a>

## UDataprepParameterization::PushParametrizationValueToBindings

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1499 · function

```
void UDataprepParameterization::PushParametrizationValueToBindings(FName ParameterName)
```

AST с фрагментами · строки 1499–1561

```
1501 Если ( FProperty* ParameterizationProperty = NameToParameterizationProperty.FindRef( ParameterName ) )
1503   Объявляет — void* AddressOfParameterValue = DataprepParameterization::GetAddressOf( *ParameterizationProperty, DefaultParameterisation, INDEX_NONE );
1505   Если ( AddressOfParameterValue )
1507     Если ( const UDataprepParameterizationBindings::FSetOfBinding* Bindings = BindingsContainer->GetBindingsFromParameter( ParameterName ) )
1509       Объявляет — TSet<TSharedRef<FDataprepParameterizationBinding>> BindingToRemove;
1511       Объявляет — TSet<UObject*> ObjectsModified;
1512       Перебор — for ( const TSharedRef<FDataprepParameterizationBinding>& Binding : *Bindings )
1514         Объявляет — void* AddressOfBindingValue = nullptr;
1515         Если ( FProperty* BindingProperty = DataprepParameterization::GetPropertyFromBinding( Binding.Get(), AddressOfBindingValue ) )
1517           Объявляет — UDataprepParameterizableObject* ObjectBinded = Binding->ObjectBinded;
1518           Вызывает MAKEPROPERTYCHANGEDCHAINEVENT( Binding.Get() )
1519           Вызывает ObjectBinded->PreEditChange( PropertyChangedChainEvent.PropertyChain )
1520           Вызывает ObjectsModified.Add( Binding->ObjectBinded )
1521           Вызывает ObjectBinded->Modify()
1522           Вызывает DataprepParameterization::CopyValue( *BindingProperty, AddressOfBindingValue, *ParameterizationProperty, AddressOfParameterValue )
1523           Вызывает ObjectBinded->PostEditChangeChainProperty( PropertyChangedChainEvent )
1525         Иначе
1527           Вызывает BindingToRemove.Add( Binding )
1532       Вызывает CastChecked<UDataprepAsset>( GetOuter() )->OnParameterizedObjectsStatusChanged.Broadcast( &ObjectsModified )
1534       Объявляет — TSet<UObject*> ObjectsToNotify;
1535       Объявляет — bool bClassNeedUpdate = false;
1538       Перебор — for ( const TSharedRef<FDataprepParameterizationBinding>& Binding : BindingToRemove )
1540         Объявляет — bool bModifiedClass;
1541         Если ( RemoveBinding( Binding, bModifiedClass ) )
1543           Обновляет bClassNeedUpdate операцией |= с bModifiedClass
1544           Вызывает ObjectsToNotify.Add( Binding->ObjectBinded )
1548       Если ( bClassNeedUpdate )
1550         Вызывает Modify()
1551         Вызывает UpdateClass()
1554       Если ( ObjectsToNotify.Num() > 0 )
1556         Вызывает CastChecked<UDataprepAsset>( GetOuter() )->OnParameterizedObjectsStatusChanged.Broadcast( &ObjectsToNotify )
```

<a id="sym-187828"></a>

## UDataprepParameterization::RemoveBinding

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1566 · function

```
bool UDataprepParameterization::RemoveBinding(const TSharedRef<FDataprepParameterizationBinding> & Binding,bool & bOutClassNeedUpdate)
```

AST · строки 1566–1587

```
1568 Объявляет — FName ParameterOfRemovedBinding = BindingsContainer->RemoveBinding( Binding );
1569 Если ( !BindingsContainer->HasBindingsForParameter( ParameterOfRemovedBinding ) )
1571   Записывает в bOutClassNeedUpdate значение true
1572   Вызывает NameToParameterizationProperty.Remove(ParameterOfRemovedBinding)
1575 Объявляет — bool bBindingWasRemoved = !ParameterOfRemovedBinding.IsNone();
1577 Если ( bBindingWasRemoved )
1579   Объявляет — UDataprepParameterizableObject* Object = Binding->ObjectBinded;
1580   Если ( !BindingsContainer->HasBindingsFromObject( Object ) && Object )
1582     Вызывает RemoveBindingToPostEditOfParameterizableObject( *Object, true )
1586 Возвращает bBindingWasRemoved
```

<a id="sym-187829"></a>

## UDataprepParameterization::OnParameterizationDefaultObjectPostEdit

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1589 · function

```
void UDataprepParameterization::OnParameterizationDefaultObjectPostEdit(UDataprepParameterizableObject & Object,FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

AST · строки 1589–1600

```
1592 Если ( !bool( PropertyChangedChainEvent.ChangeType & EPropertyChangeType::Redirected ) )
1594   Объявляет — TArray<FDataprepPropertyLink> PropertyChain = FDataprepParameterizationUtils::MakePropertyChain( PropertyChangedChainEvent );
1595   Если ( PropertyChain.Num() > 0 )
1597     Вызывает PushParametrizationValueToBindings( PropertyChain[0].PropertyName )
```

<a id="sym-187830"></a>

## UDataprepParameterization::OnParameterizedObjectPostEdit

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1602 · function

```
void UDataprepParameterization::OnParameterizedObjectPostEdit(UDataprepParameterizableObject & Object,FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

AST · строки 1602–1617

```
1604 Если ( !bool( PropertyChangedChainEvent.ChangeType & EPropertyChangeType::Redirected ) )
1606   Объявляет — TArray<FDataprepPropertyLink> PropertyChain = FDataprepParameterizationUtils::MakePropertyChain( PropertyChangedChainEvent );
1607   Если (PropertyChain.Num() > 0)
1609     Объявляет — TSharedRef<FDataprepParameterizationBinding> BindingForModifiedProperty = MakeShared<FDataprepParameterizationBinding>(&Object, PropertyChain);
1610     Объявляет — TSharedPtr<FDataprepParameterizationBinding> Binding = BindingsContainer->GetContainingBinding(BindingForModifiedProperty);
1611     Если ( Binding )
1613       Вызывает UpdateParameterizationFromBinding(Binding.ToSharedRef())
```

<a id="sym-187831"></a>

## UDataprepParameterization::OnAddedBindingToPostEditOfParameterizableObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1619 · function

```
void UDataprepParameterization::OnAddedBindingToPostEditOfParameterizableObject(UDataprepParameterizableObject & Object,const FDelegateHandle & Handle)
```

Передаёт управление ObservedObjects.Add с аргументами  &Object, Handle . Сам вызов записан как отдельная инструкция.

AST · строки 1619–1622

```
1621 Вызывает ObservedObjects.Add( &Object, Handle )
```

<a id="sym-187832"></a>

## UDataprepParameterization::OnRemovedBindingToPostEditOfParameterizableObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1624 · function

```
void UDataprepParameterization::OnRemovedBindingToPostEditOfParameterizableObject(UDataprepParameterizableObject & Object,const FDelegateHandle & Handle)
```

Передаёт управление ObservedObjects.Remove с аргументами  &Object . Сам вызов записан как отдельная инструкция.

AST · строки 1624–1627

```
1626 Вызывает ObservedObjects.Remove( &Object )
```

<a id="sym-187833"></a>

## UDataprepParameterization::AddBindingToPostEditOfParameterizableObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1629 · function

```
void UDataprepParameterization::AddBindingToPostEditOfParameterizableObject(UDataprepParameterizableObject & Object,bool bShouldAddToTransaction)
```

AST · строки 1629–1656

```
1631 Объявляет — UDataprepParameterizableObject::FOnPostEdit& OnPostEdit = Object.GetOnPostEdit();
1633 Операция — using FPostEditDelegate = UDataprepParameterizableObject::FOnPostEdit::FDelegate;
1634 Объявляет — FPostEditDelegate PostEditDelegate = FPostEditDelegate::CreateUObject( this, &UDataprepParameterization::OnParameterizedObjectPostEdit );
1636 Объявляет — FDelegateHandle Handle = OnPostEdit.Add( PostEditDelegate );
1637 Вызывает OnAddedBindingToPostEditOfParameterizableObject( Object, Handle )
1639 Операция — using FBindingCommandChange = TDataprepBindingCommandChange<UDataprepParameterizableObject, UDataprepParameterizableObject::FOnPostEdit>;
1640 Операция — using FOnBindingChange = FBindingCommandChange::OnUndoRedoDelegateType;
1642 Если ( GUndo && bShouldAddToTransaction )
1644   Объявляет — constexpr bool bIsAddingBinding = true;
1645   Вызывает GUndo->StoreUndo( &Object , MakeUnique<FBindingCommandChange>( bIsAddingBinding , Object , MoveTemp( PostEditDelegate ) , FBindingCommandChange::FDelegateAccessor::CreateUObject( &Object, &UDataprepParameterizableObject::GetOnPostEdit ) , FOnBindingChange::CreateUObject( this, &UDataprepParameterization::OnAddedBindingToPostEditOfParameterizableObject ) , FOnBindingChange::CreateUObject( this, &UDataprepParameterization::OnRemovedBindingToPostEditOfParameterizableObject ) , Handle ) )
```

<a id="sym-187834"></a>

## UDataprepParameterization::RemoveBindingToPostEditOfParameterizableObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1658 · function

```
void UDataprepParameterization::RemoveBindingToPostEditOfParameterizableObject(UDataprepParameterizableObject & Object,bool bShouldAddToTransaction)
```

AST · строки 1658–1688

```
1660 Если ( FDelegateHandle* HandlePtr = ObservedObjects.Find( &Object ) )
1662   Объявляет — FDelegateHandle Handle = *HandlePtr;
1663   Объявляет — UDataprepParameterizableObject::FOnPostEdit& OnPostEdit = Object.GetOnPostEdit();
1664   Вызывает OnPostEdit.Remove( Handle )
1665   Вызывает OnRemovedBindingToPostEditOfParameterizableObject( Object, Handle )
1667   Операция — using FBindingCommandChange = TDataprepBindingCommandChange<UDataprepParameterizableObject, UDataprepParameterizableObject::FOnPostEdit>;
1668   Операция — using FOnBindingChange = FBindingCommandChange::OnUndoRedoDelegateType;
1670   Если ( GUndo && bShouldAddToTransaction )
1672     Операция — using FPostEditDelegate = UDataprepParameterizableObject::FOnPostEdit::FDelegate;
1673     Объявляет — FPostEditDelegate PostEditDelegate = FPostEditDelegate::CreateUObject( this, &UDataprepParameterization::OnParameterizedObjectPostEdit );
1675     Объявляет — constexpr bool bIsAddingBinding = false;
1676     Вызывает GUndo->StoreUndo( &Object , MakeUnique<FBindingCommandChange>( bIsAddingBinding , Object , MoveTemp( PostEditDelegate ) , FBindingCommandChange::FDelegateAccessor::CreateUObject( &Object, &UDataprepParameterizableObject::GetOnPostEdit ) , FOnBindingChange::CreateUObject( this, &UDataprepParameterization::OnRemovedBindingToPostEditOfParameterizableObject ) , FOnBindingChange::CreateUObject( this, &UDataprepParameterization::OnAddedBindingToPostEditOfParameterizableObject ) , Handle ) )
```

<a id="sym-187835"></a>

## UDataprepParameterization::OnAssetRename

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1690 · function

```
bool UDataprepParameterization::OnAssetRename(ERenameFlags Flags)
```

AST · строки 1690–1699

```
1692 Если ( CustomContainerClass )
1694   Объявляет — const FString NewClassName = MakeUniqueObjectName( GetOutermost(), CustomContainerClass->GetClass(), *CustomContainerClass->GetName() ).ToString();
1695   Возвращает CustomContainerClass->Rename( *NewClassName, GetOutermost(), Flags )
1698 Возвращает true
```

<a id="sym-187836"></a>

## UDataprepParameterizationInstance::UDataprepParameterizationInstance

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1702 · function

```
UDataprepParameterizationInstance::UDataprepParameterizationInstance()
```

AST · строки 1702–1705

```
1704 Записывает в OnObjectModifiedHandle значение FCoreUObjectDelegates::OnObjectModified.AddUObject(this, &UDataprepParameterizationInstance::OnObjectModified )
```

<a id="sym-187837"></a>

## UDataprepParameterizationInstance::~UDataprepParameterizationInstance

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1707 · function

```
UDataprepParameterizationInstance::~UDataprepParameterizationInstance()
```

Передаёт управление FCoreUObjectDelegates::OnObjectModified.Remove с аргументами  OnObjectModifiedHandle . Сам вызов записан как отдельная инструкция.

AST · строки 1707–1710

```
1709 Вызывает FCoreUObjectDelegates::OnObjectModified.Remove( OnObjectModifiedHandle )
```

<a id="sym-187838"></a>

## UDataprepParameterization::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1712 · function

```
void UDataprepParameterization::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 1712–1732

```
1714 Вызывает Super::AddReferencedObjects(InThis, Collector)
1715 Объявляет — UDataprepParameterization* This = CastChecked<UDataprepParameterization>(InThis);
1717 Перебор — for ( TPair<FName, FProperty*>& Pair : This->NameToParameterizationProperty )
1719   Если ( Pair.Value )
1721     Вызывает Pair.Value->AddReferencedObjects( Collector )
1725 Перебор — for ( auto& Pair : This->ObservedObjects)
1727   Если ( Pair.Key )
1729     Вызывает Collector.AddReferencedObject( Pair.Key )
```

<a id="sym-187839"></a>

## UDataprepParameterizationInstance::PostLoad

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1734 · function

```
void UDataprepParameterizationInstance::PostLoad()
```

AST · строки 1734–1749

```
1736 Если ( !HasAnyFlags( RF_ClassDefaultObject | RF_NeedLoad ) )
1739   Если (SourceParameterization == nullptr)
1741     Вызывает ensure( Cast<UDataprepAssetInstance>( GetOuter()) && Cast<UDataprepAssetInstance>( GetOuter())->GetParent() == nullptr )
1742     Записывает в SourceParameterization значение NewObject<UDataprepParameterization>( GetTransientPackage(), FName(), RF_Public )
1744   Вызывает SetFlags( RF_Public )
1745   Вызывает LoadParameterization()
1746   Вызывает SetupCallbacksFromSourceParameterisation()
1748 Вызывает Super::PostLoad()
```

<a id="sym-187840"></a>

## UDataprepParameterizationInstance::Serialize

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1751 · function

```
void UDataprepParameterizationInstance::Serialize(FArchive & Ar)
```

AST · строки 1751–1762

```
1753 Если ( Ar.IsSaving() && !HasAnyFlags( RF_ClassDefaultObject ) )
1755   Вызывает check( SourceParameterization )
1757   Вызывает ParameterizationInstanceStorage.Empty( ParameterizationInstanceStorage.Num() )
1758   Объявляет — FDataprepParameterizationWriter Writer( ParameterizationInstance, ParameterizationInstanceStorage );
1761 Вызывает Super::Serialize( Ar )
```

<a id="sym-187841"></a>

## UDataprepParameterizationInstance::PostEditUndo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1764 · function

```
void UDataprepParameterizationInstance::PostEditUndo()
```

Передаёт управление LoadParameterization без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1764–1767

```
1766 Вызывает LoadParameterization()
```

<a id="sym-187842"></a>

## UDataprepParameterizationInstance::OnObjectModified

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1769 · function

```
void UDataprepParameterizationInstance::OnObjectModified(UObject * Object)
```

AST · строки 1769–1775

```
1771 Если ( Object == ParameterizationInstance )
1773   Вызывает Modify()
```

<a id="sym-187843"></a>

## UDataprepParameterizationInstance::ApplyParameterization

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1777 · function

```
void UDataprepParameterizationInstance::ApplyParameterization(const TMap<UObject *,UObject * > & SourceToCopy)
```

AST · строки 1777–1796

```
1779 Вызывает check( SourceParameterization )
1780 Перебор — for ( const TPair<TSharedRef<FDataprepParameterizationBinding>, FName>& BindingPair : SourceParameterization->BindingsContainer->GetBindingToParameterName() )
1782   Объявляет — const TSharedRef<FDataprepParameterizationBinding>& Binding = BindingPair.Key;
1783   Если ( UDataprepParameterizableObject* Object = Cast<UDataprepParameterizableObject>( SourceToCopy.FindRef( Binding->ObjectBinded ) ) )
1785     Объявляет — TGuardValue<decltype(Binding->ObjectBinded)> GuardObjectBinded( Binding->ObjectBinded, Object );
1787     Объявляет — void* DestinationAddress = nullptr;
1788     Если ( FProperty* DestinationProperty = DataprepParameterization::GetPropertyFromBinding( Binding.Get(), DestinationAddress ) )
1790       Объявляет — FProperty* ParameterizationProperty = FindFProperty<FProperty>( SourceParameterization->CustomContainerClass, BindingPair.Value );
1791       Объявляет — void* ParameterizationAddress = DataprepParameterization::GetAddressOf( *ParameterizationProperty, ParameterizationInstance, INDEX_NONE );
1792       Вызывает DataprepParameterization::CopyValue( *DestinationProperty, DestinationAddress, *ParameterizationProperty, ParameterizationAddress )
```

<a id="sym-187844"></a>

## UDataprepParameterizationInstance::CustomClassAboutToBeUpdated

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1798 · function

```
void UDataprepParameterizationInstance::CustomClassAboutToBeUpdated()
```

Передаёт управление Modify без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1798–1802

```
1801 Вызывает Modify()
```

<a id="sym-187845"></a>

## UDataprepParameterizationInstance::CustomClassWasUpdated

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1804 · function

```
void UDataprepParameterizationInstance::CustomClassWasUpdated(const TMap<UObject *,UObject * > & OldToNew)
```

AST · строки 1804–1810

```
1806 Если ( UObject* NewInstance = OldToNew.FindRef( ParameterizationInstance ) )
1808   Записывает в ParameterizationInstance значение NewInstance
```

<a id="sym-187846"></a>

## UDataprepParameterizationInstance::LoadParameterization

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1812 · function

```
void UDataprepParameterizationInstance::LoadParameterization()
```

AST · строки 1812–1827

```
1814 Вызывает check( SourceParameterization )
1816 Если ( !SourceParameterization->CustomContainerClass )
1818   Вызывает SourceParameterization->ConditionalPostLoad()
1821 Если ( !ParameterizationInstance )
1823   Записывает в ParameterizationInstance значение NewObject<UObject>( this, SourceParameterization->CustomContainerClass, FName(TEXT("Parameterization")), RF_Transient )
1826 Объявляет — FDataprepParameterizationReader Reader( ParameterizationInstance, ParameterizationInstanceStorage );
```

<a id="sym-187847"></a>

## UDataprepParameterizationInstance::SetParameterizationSource

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1829 · function

```
void UDataprepParameterizationInstance::SetParameterizationSource(UDataprepParameterization & Parameterization)
```

AST · строки 1829–1838

```
1831 Вызывает UndoSetupForCallbacksFromParameterization()
1833 Записывает в SourceParameterization значение &Parameterization
1834 Вызывает SetupCallbacksFromSourceParameterisation()
1837 Вызывает LoadParameterization()
```

<a id="sym-187848"></a>

## UDataprepParameterizationInstance::SetupCallbacksFromSourceParameterisation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1840 · function

```
void UDataprepParameterizationInstance::SetupCallbacksFromSourceParameterisation()
```

AST · строки 1840–1847

```
1842 Вызывает check( SourceParameterization )
1844 Вызывает SourceParameterization->OnCustomClassAboutToBeUpdated.AddUObject( this, &UDataprepParameterizationInstance::CustomClassAboutToBeUpdated )
1845 Вызывает SourceParameterization->OnCustomClassWasUpdated.AddUObject( this, &UDataprepParameterizationInstance::CustomClassWasUpdated )
1846 Вызывает SourceParameterization->OnTellInstancesToReloadTheirSerializedData.AddUObject( this, &UDataprepParameterizationInstance::LoadParameterization )
```

<a id="sym-187849"></a>

## UDataprepParameterizationInstance::UndoSetupForCallbacksFromParameterization

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.cpp, строка 1849 · function

```
void UDataprepParameterizationInstance::UndoSetupForCallbacksFromParameterization()
```

AST · строки 1849–1857

```
1851 Если (SourceParameterization)
1853   Вызывает SourceParameterization->OnCustomClassAboutToBeUpdated.RemoveAll( this )
1854   Вызывает SourceParameterization->OnCustomClassWasUpdated.RemoveAll( this )
1855   Вызывает SourceParameterization->OnTellInstancesToReloadTheirSerializedData.RemoveAll( this )
```

<a id="sym-187850"></a>

## FValueTypeValidationData::Serialize

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 22 · prototype

```
bool FValueTypeValidationData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0188.md#sym-187780)

<a id="sym-187851"></a>

## FValueTypeValidationData::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 23 · prototype

```
void FValueTypeValidationData::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0188.md#sym-187781)

<a id="sym-187852"></a>

## FValueTypeValidationData::Add

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 25 · function

```
void FValueTypeValidationData::Add(UObject * InObj)
```

Передаёт управление ObjectData.Add с аргументами InObj. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает ObjectData.Add(InObj)
```

<a id="sym-187853"></a>

## FValueTypeValidationData::Add

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 29 · function

```
void FValueTypeValidationData::Add(FProperty * InProp)
```

AST · строки 29–32

```
31 Вызывает PropertyData.Add(TFieldPath<FProperty>(InProp))
```

<a id="sym-187854"></a>

## FValueTypeValidationData::Add

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 33 · function

```
void FValueTypeValidationData::Add(FFieldClass * InClass)
```

Передаёт управление PropertyTypeData.Add с аргументами InClass. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает PropertyTypeData.Add(InClass)
```

<a id="sym-187855"></a>

## FValueTypeValidationData::Reserve

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 37 · function

```
void FValueTypeValidationData::Reserve(int32 Count)
```

AST · строки 37–40

```
38 Пустое тело функции.
```

<a id="sym-187856"></a>

## FValueTypeValidationData::Num

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 41 · function

```
int32 FValueTypeValidationData::Num() const
```

AST · строки 41–44

```
43 Возвращает ObjectData.Num() + PropertyData.Num() + PropertyTypeData.Num()
```

<a id="sym-187857"></a>

## FValueTypeValidationData::Empty

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 45 · function

```
void FValueTypeValidationData::Empty()
```

AST · строки 45–50

```
47 Вызывает ObjectData.Empty()
48 Вызывает PropertyData.Empty()
49 Вызывает PropertyTypeData.Empty()
```

<a id="sym-187858"></a>

## FValueTypeValidationData::operator ==

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 51 · function

```
bool FValueTypeValidationData::operator ==(const FValueTypeValidationData & Other) const
```

AST · строки 51–54

```
53 Возвращает ObjectData == Other.ObjectData && PropertyData == Other.PropertyData && PropertyTypeData == Other.PropertyTypeData
```

<a id="sym-187859"></a>

## FDataprepParameterizationBinding::FDataprepParameterizationBinding

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 66 · function

```
FDataprepParameterizationBinding::FDataprepParameterizationBinding()
```

AST · строки 66–68

```
67 Инициализирует — : ValueTypeValidationData()
68 Пустое тело функции.
```

<a id="sym-187860"></a>

## FDataprepParameterizationBinding::FDataprepParameterizationBinding

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 70 · prototype

```
FDataprepParameterizationBinding::FDataprepParameterizationBinding(UDataprepParameterizableObject * InObjectBinded,TArray<FDataprepPropertyLink> InPropertyChain)
```

[Разбор связанной реализации](symbols-0188.md#sym-187782)

<a id="sym-187861"></a>

## FDataprepParameterizationBinding::FDataprepParameterizationBinding

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 72 · prototype

```
FDataprepParameterizationBinding::FDataprepParameterizationBinding(FDataprepParameterizationBinding &&)
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-187862"></a>

## FDataprepParameterizationBinding::FDataprepParameterizationBinding

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 73 · prototype

```
FDataprepParameterizationBinding::FDataprepParameterizationBinding(const FDataprepParameterizationBinding &)
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-187863"></a>

## FDataprepParameterizationBinding::operator =

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 74 · prototype

```
FDataprepParameterizationBinding & FDataprepParameterizationBinding::operator =(FDataprepParameterizationBinding &&)
```

Явное объявление · строки 74–74

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-187864"></a>

## FDataprepParameterizationBinding::operator =

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 75 · prototype

```
FDataprepParameterizationBinding & FDataprepParameterizationBinding::operator =(const FDataprepParameterizationBinding &)
```

Явное объявление · строки 75–75

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-187865"></a>

## FDataprepParameterizationBinding::operator ==

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 77 · prototype

```
bool FDataprepParameterizationBinding::operator ==(const FDataprepParameterizationBinding & Other) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187783)

<a id="sym-187866"></a>

## GetTypeHash

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 90 · prototype

```
uint32 GetTypeHash(const FDataprepParameterizationBinding & Binding)
```

[Разбор связанной реализации](symbols-0188.md#sym-187784)

<a id="sym-187867"></a>

## GetTypeHash

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 92 · prototype

```
uint32 GetTypeHash(const TArray<FDataprepPropertyLink> & PropertyLinks)
```

[Разбор связанной реализации](symbols-0188.md#sym-187785)

<a id="sym-187868"></a>

## FDataprepParametrizationBindingMapKeyFuncs::Matches

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 100 · function

```
bool FDataprepParametrizationBindingMapKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

AST · строки 100–103

```
102 Возвращает A.Get() == B.Get()
```

<a id="sym-187869"></a>

## FDataprepParametrizationBindingMapKeyFuncs::GetKeyHash

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 105 · function

```
uint32 FDataprepParametrizationBindingMapKeyFuncs::GetKeyHash(KeyInitType Key)
```

AST · строки 105–108

```
107 Возвращает GetTypeHash( Key.Get() )
```

<a id="sym-187870"></a>

## FDataprepParametrizationBindingSetKeyFuncs::Matches

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 118 · function

```
bool FDataprepParametrizationBindingSetKeyFuncs::Matches(KeyInitType A,ComparableKey B)
```

AST · строки 118–121

```
120 Возвращает A.Get() == B.Get()
```

<a id="sym-187871"></a>

## FDataprepParametrizationBindingSetKeyFuncs::GetKeyHash

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 123 · function

```
uint32 FDataprepParametrizationBindingSetKeyFuncs::GetKeyHash(KeyInitType Key)
```

AST · строки 123–126

```
125 Возвращает GetTypeHash(Key.Get())
```

<a id="sym-187872"></a>

## UDataprepParameterizationBindings::ContainsBinding

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 145 · prototype

```
bool UDataprepParameterizationBindings::ContainsBinding(const TSharedRef<FDataprepParameterizationBinding> & Binding) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187786)

Комментарий исходника

```
Does the data structure contains this binding
```

<a id="sym-187873"></a>

## UDataprepParameterizationBindings::GetParameterNameForBinding

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 150 · prototype

```
FName UDataprepParameterizationBindings::GetParameterNameForBinding(const TSharedRef<FDataprepParameterizationBinding> & Binding) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187787)

Комментарий исходника

```
Return the name of the parameter for a binding
```

<a id="sym-187874"></a>

## UDataprepParameterizationBindings::GetBindingsFromObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 155 · prototype

```
const FSetOfBinding * UDataprepParameterizationBindings::GetBindingsFromObject(const UDataprepParameterizableObject * Object) const
```

Комментарий исходника

```
Return a valid ptr if the object had some bindings
```

<a id="sym-187875"></a>

## UDataprepParameterizationBindings::GetBindingsFromParameter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 161 · prototype

```
const FSetOfBinding * UDataprepParameterizationBindings::GetBindingsFromParameter(const FName & ParameterName) const
```

Комментарий исходника

```
Get the bindings from a parameter
Return nullptr if the parameter doesn't exist
```

<a id="sym-187876"></a>

## UDataprepParameterizationBindings::HasBindingsForParameter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 166 · prototype

```
bool UDataprepParameterizationBindings::HasBindingsForParameter(const FName & ParameterName) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187790)

Комментарий исходника

```
Does the data structure has some bindings for the parameter name
```

<a id="sym-187877"></a>

## UDataprepParameterizationBindings::HasBindingsFromObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 171 · prototype

```
bool UDataprepParameterizationBindings::HasBindingsFromObject(UDataprepParameterizableObject * Object) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187791)

Комментарий исходника

```
Does the data structure has some bindings from the specified object
```

<a id="sym-187878"></a>

## UDataprepParameterizationBindings::Add

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 176 · prototype

```
void UDataprepParameterizationBindings::Add(const TSharedRef<FDataprepParameterizationBinding> & Binding,const FName & ParameterName,FSetOfBinding & OutBindingsContainedByNewBinding)
```

[Разбор связанной реализации](symbols-0188.md#sym-187792)

Комментарий исходника

```
Add a binding and map it to the parameter
```

<a id="sym-187879"></a>

## UDataprepParameterizationBindings::RemoveBinding

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 182 · prototype

```
FName UDataprepParameterizationBindings::RemoveBinding(const TSharedRef<FDataprepParameterizationBinding> & Binding)
```

[Разбор связанной реализации](symbols-0188.md#sym-187793)

Комментарий исходника

```
Remove a binding.
@return The name of the parameter the binding was associated with
```

<a id="sym-187880"></a>

## UDataprepParameterizationBindings::RemoveAllBindingsFromObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 188 · prototype

```
TSet<FName> UDataprepParameterizationBindings::RemoveAllBindingsFromObject(UDataprepParameterizableObject * Object)
```

[Разбор связанной реализации](symbols-0188.md#sym-187794)

Комментарий исходника

```
Remove all the bindings from a object
@return The name of the parameters that were associated to the binding of the object
```

<a id="sym-187881"></a>

## UDataprepParameterizationBindings::GetContainingBinding

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 193 · prototype

```
TSharedPtr<FDataprepParameterizationBinding> UDataprepParameterizationBindings::GetContainingBinding(const TSharedRef<FDataprepParameterizationBinding> & Binding) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187795)

Комментарий исходника

```
@return A valid pointer if the binding is a part of an existing binding
```

<a id="sym-187882"></a>

## UDataprepParameterizationBindings::GetBindingToParameterName

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 195 · prototype

```
const FBindingToParameterNameMap & UDataprepParameterizationBindings::GetBindingToParameterName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-187883"></a>

## UDataprepParameterizationBindings::GetParameterizedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 197 · prototype

```
TArray<UDataprepParameterizableObject * > UDataprepParameterizationBindings::GetParameterizedObjects() const
```

[Разбор связанной реализации](symbols-0188.md#sym-187797)

<a id="sym-187884"></a>

## UDataprepParameterizationBindings::Serialize

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 200 · prototype

```
void UDataprepParameterizationBindings::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0188.md#sym-187798)

Комментарий исходника

```
UObject interface
```

<a id="sym-187885"></a>

## UDataprepParameterizationBindings::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 201 · prototype

```
void UDataprepParameterizationBindings::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0188.md#sym-187799)

<a id="sym-187886"></a>

## UDataprepParameterizationBindings::Save

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 208 · prototype

```
void UDataprepParameterizationBindings::Save(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0188.md#sym-187800)

Комментарий исходника

```
Do the actual serialization when saving
```

<a id="sym-187887"></a>

## UDataprepParameterizationBindings::Load

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 213 · prototype

```
void UDataprepParameterizationBindings::Load(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0188.md#sym-187801)

Комментарий исходника

```
Do the actual serialization when reloading
```

<a id="sym-187888"></a>

## UDataprepParameterization::UDataprepParameterization

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 235 · prototype

```
UDataprepParameterization::UDataprepParameterization()
```

[Разбор связанной реализации](symbols-0188.md#sym-187802)

<a id="sym-187889"></a>

## UDataprepParameterization::PostInitProperties

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 238 · prototype

```
void UDataprepParameterization::PostInitProperties()
```

[Разбор связанной реализации](symbols-0188.md#sym-187803)

Комментарий исходника

```
UObject interface
```

<a id="sym-187890"></a>

## UDataprepParameterization::PostLoad

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 239 · prototype

```
void UDataprepParameterization::PostLoad()
```

[Разбор связанной реализации](symbols-0188.md#sym-187804)

<a id="sym-187891"></a>

## UDataprepParameterization::Serialize

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 240 · prototype

```
void UDataprepParameterization::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0188.md#sym-187805)

<a id="sym-187892"></a>

## UDataprepParameterization::AddReferencedObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 241 · prototype

```
void UDataprepParameterization::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0188.md#sym-187838)

<a id="sym-187893"></a>

## UDataprepParameterization::PostTransacted

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 242 · prototype

```
void UDataprepParameterization::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0188.md#sym-187806)

<a id="sym-187894"></a>

## UDataprepParameterization::FinishDestroy

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 243 · prototype

```
void UDataprepParameterization::FinishDestroy()
```

[Разбор связанной реализации](symbols-0188.md#sym-187807)

<a id="sym-187895"></a>

## UDataprepParameterization::OnObjectModified

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 246 · prototype

```
void UDataprepParameterization::OnObjectModified(UObject * Object)
```

[Разбор связанной реализации](symbols-0188.md#sym-187808)

<a id="sym-187896"></a>

## UDataprepParameterization::GetDefaultObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 248 · prototype

```
UObject * UDataprepParameterization::GetDefaultObject()
```

[Разбор связанной реализации](symbols-0188.md#sym-187809)

<a id="sym-187897"></a>

## UDataprepParameterization::BindObjectProperty

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 250 · prototype

```
bool UDataprepParameterization::BindObjectProperty(UDataprepParameterizableObject * Object,const TArray<FDataprepPropertyLink> & PropertyChain,const FName & Name)
```

[Разбор связанной реализации](symbols-0188.md#sym-187810)

<a id="sym-187898"></a>

## UDataprepParameterization::IsObjectPropertyBinded

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 252 · prototype

```
bool UDataprepParameterization::IsObjectPropertyBinded(UDataprepParameterizableObject * Object,const TArray<FDataprepPropertyLink> & PropertyChain) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187811)

<a id="sym-187899"></a>

## UDataprepParameterization::GetNameOfParameterForObjectProperty

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 254 · prototype

```
FName UDataprepParameterization::GetNameOfParameterForObjectProperty(UDataprepParameterizableObject * Object,const TArray<struct FDataprepPropertyLink> & PropertyChain) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187812)

<a id="sym-187900"></a>

## UDataprepParameterization::RemoveBindedObjectProperty

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 256 · prototype

```
void UDataprepParameterization::RemoveBindedObjectProperty(UDataprepParameterizableObject * Object,const TArray<FDataprepPropertyLink> & PropertyChain)
```

[Разбор связанной реализации](symbols-0188.md#sym-187813)

<a id="sym-187901"></a>

## UDataprepParameterization::RemoveBindingFromObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 258 · prototype

```
void UDataprepParameterization::RemoveBindingFromObjects(const TArrayView<UDataprepParameterizableObject * > & Objects)
```

[Разбор связанной реализации](symbols-0188.md#sym-187814)

<a id="sym-187902"></a>

## UDataprepParameterization::GetExistingParameterNamesForType

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 260 · prototype

```
void UDataprepParameterization::GetExistingParameterNamesForType(FProperty * Property,bool bIsDescribingFullProperty,TSet<FString> & OutValidExistingNames,TSet<FString> & OutInvalidNames) const
```

[Разбор связанной реализации](symbols-0188.md#sym-187816)

<a id="sym-187903"></a>

## UDataprepParameterization::DuplicateObjectParamaterization

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 262 · prototype

```
void UDataprepParameterization::DuplicateObjectParamaterization(const UDataprepParameterizableObject * InObject,UDataprepParameterizableObject * OutObject)
```

[Разбор связанной реализации](symbols-0188.md#sym-187817)

<a id="sym-187904"></a>

## UDataprepParameterization::GenerateClass

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 269 · prototype

```
void UDataprepParameterization::GenerateClass()
```

[Разбор связанной реализации](symbols-0188.md#sym-187818)

Комментарий исходника

```
Generate the Custom Container Class
```

<a id="sym-187905"></a>

## UDataprepParameterization::UpdateClass

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 274 · prototype

```
void UDataprepParameterization::UpdateClass()
```

[Разбор связанной реализации](symbols-0188.md#sym-187820)

Комментарий исходника

```
Update the Custom Container Class to a newer version
```

<a id="sym-187906"></a>

## UDataprepParameterization::LoadParameterization

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 279 · prototype

```
void UDataprepParameterization::LoadParameterization()
```

[Разбор связанной реализации](symbols-0188.md#sym-187821)

Комментарий исходника

```
Do the process of regenerating the Custom Container Class and the data of its default object from the serialized data
```

<a id="sym-187907"></a>

## UDataprepParameterization::PrepareCustomClassForNewClassGeneration

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 284 · prototype

```
void UDataprepParameterization::PrepareCustomClassForNewClassGeneration()
```

[Разбор связанной реализации](symbols-0188.md#sym-187823)

Комментарий исходника

```
Remove the current Custom Container Class so that we can create a new one
```

<a id="sym-187908"></a>

## UDataprepParameterization::CreateClassObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 289 · prototype

```
void UDataprepParameterization::CreateClassObject()
```

[Разбор связанной реализации](symbols-0188.md#sym-187824)

Комментарий исходника

```
Do the actual creation of the class object
```

<a id="sym-187909"></a>

## UDataprepParameterization::DoReinstancing

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 296 · prototype

```
void UDataprepParameterization::DoReinstancing(UClass * OldClass,bool bMigrateData=true)
```

[Разбор связанной реализации](symbols-0188.md#sym-187825)

Комментарий исходника

```
Do reinstancing of the objects created from the Custom Container Class
@param OldClass The previous Custom Constainer Class
@param bMigrateData Should we migrate the data from the old instances to the new instances
```

<a id="sym-187910"></a>

## UDataprepParameterization::AddPropertyToClass

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 301 · prototype

```
FProperty * UDataprepParameterization::AddPropertyToClass(const FName & ParameterisationPropertyName,FProperty & Property,bool bAddFullProperty)
```

[Разбор связанной реализации](symbols-0188.md#sym-187826)

Комментарий исходника

```
Try adding a binded property to the parameterization class
```

<a id="sym-187911"></a>

## UDataprepParameterization::UpdateParameterizationFromBinding

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 306 · prototype

```
void UDataprepParameterization::UpdateParameterizationFromBinding(const TSharedRef<FDataprepParameterizationBinding> & Binding)
```

[Разбор связанной реализации](symbols-0188.md#sym-187815)

Комментарий исходника

```
Get a new value for the parameterization from it's associated binding
```

<a id="sym-187912"></a>

## UDataprepParameterization::PushParametrizationValueToBindings

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 311 · prototype

```
void UDataprepParameterization::PushParametrizationValueToBindings(FName ParameterName)
```

[Разбор связанной реализации](symbols-0188.md#sym-187827)

Комментарий исходника

```
Push the value of the parametrization to the bindings
```

<a id="sym-187913"></a>

## UDataprepParameterization::RemoveBinding

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 317 · prototype

```
bool UDataprepParameterization::RemoveBinding(const TSharedRef<FDataprepParameterizationBinding> & Binding,bool & bOutClassNeedUpdate)
```

[Разбор связанной реализации](symbols-0188.md#sym-187828)

Комментарий исходника

```
Do the actual removing of a binding
@return True if binding was remove
```

<a id="sym-187914"></a>

## UDataprepParameterization::OnParameterizationDefaultObjectPostEdit

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 322 · prototype

```
void UDataprepParameterization::OnParameterizationDefaultObjectPostEdit(UDataprepParameterizableObject & Object,FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

[Разбор связанной реализации](symbols-0188.md#sym-187829)

Комментарий исходника

```
Functions for the tracking of the post edit change
```

<a id="sym-187915"></a>

## UDataprepParameterization::OnParameterizedObjectPostEdit

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 323 · prototype

```
void UDataprepParameterization::OnParameterizedObjectPostEdit(UDataprepParameterizableObject & Object,FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

[Разбор связанной реализации](symbols-0188.md#sym-187830)

<a id="sym-187916"></a>

## UDataprepParameterization::OnAddedBindingToPostEditOfParameterizableObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 324 · prototype

```
void UDataprepParameterization::OnAddedBindingToPostEditOfParameterizableObject(UDataprepParameterizableObject & Object,const FDelegateHandle & Handle)
```

[Разбор связанной реализации](symbols-0188.md#sym-187831)

<a id="sym-187917"></a>

## UDataprepParameterization::OnRemovedBindingToPostEditOfParameterizableObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 325 · prototype

```
void UDataprepParameterization::OnRemovedBindingToPostEditOfParameterizableObject(UDataprepParameterizableObject & Object,const FDelegateHandle & Handle)
```

[Разбор связанной реализации](symbols-0188.md#sym-187832)

<a id="sym-187918"></a>

## UDataprepParameterization::AddBindingToPostEditOfParameterizableObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 326 · prototype

```
void UDataprepParameterization::AddBindingToPostEditOfParameterizableObject(UDataprepParameterizableObject & Object,bool bShouldAddToTransaction)
```

[Разбор связанной реализации](symbols-0188.md#sym-187833)

<a id="sym-187919"></a>

## UDataprepParameterization::RemoveBindingToPostEditOfParameterizableObject

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 327 · prototype

```
void UDataprepParameterization::RemoveBindingToPostEditOfParameterizableObject(UDataprepParameterizableObject & Object,bool bShouldAddToTransaction)
```

[Разбор связанной реализации](symbols-0188.md#sym-187834)

<a id="sym-187920"></a>

## UDataprepParameterization::OnAssetRename

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 335 · prototype

```
bool UDataprepParameterization::OnAssetRename(ERenameFlags Flags)
```

[Разбор связанной реализации](symbols-0188.md#sym-187835)

Комментарий исходника

```
Update the package of the generated class
Return if it can be rename
```

<a id="sym-187921"></a>

## UDataprepParameterization::DECLARE_EVENT

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 364 · prototype

```
UDataprepParameterization::DECLARE_EVENT(UDataprepParameterization,FOnCustomClassAboutToBeUpdated)
```

Явное объявление · строки 364–364

```
Объявляет событие. Аргументы объявления — (UDataprepParameterization,FOnCustomClassAboutToBeUpdated). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-187922"></a>

## UDataprepParameterization::DECLARE_EVENT_OneParam

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 368 · prototype

```
UDataprepParameterization::DECLARE_EVENT_OneParam(UDataprepParameterization,FOnCustomClassWasUpdated,const FMapOldToNewObjects &)
```

Явное объявление · строки 368–368

```
Объявляет событие. Аргументы объявления — (UDataprepParameterization,FOnCustomClassWasUpdated,const FMapOldToNewObjects &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-187923"></a>

## UDataprepParameterization::DECLARE_EVENT

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 371 · prototype

```
UDataprepParameterization::DECLARE_EVENT(UDataprepParameterization,FOnTellInstancesToReloadTheirSerializedData)
```

Явное объявление · строки 371–371

```
Объявляет событие. Аргументы объявления — (UDataprepParameterization,FOnTellInstancesToReloadTheirSerializedData). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-187924"></a>

## UDataprepParameterizationInstance::UDataprepParameterizationInstance

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 389 · prototype

```
UDataprepParameterizationInstance::UDataprepParameterizationInstance()
```

[Разбор связанной реализации](symbols-0188.md#sym-187836)

<a id="sym-187925"></a>

## UDataprepParameterizationInstance::~UDataprepParameterizationInstance

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 390 · prototype

```
UDataprepParameterizationInstance::~UDataprepParameterizationInstance()
```

[Разбор связанной реализации](symbols-0188.md#sym-187837)

<a id="sym-187926"></a>

## UDataprepParameterizationInstance::PostLoad

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 393 · prototype

```
void UDataprepParameterizationInstance::PostLoad()
```

[Разбор связанной реализации](symbols-0188.md#sym-187839)

Комментарий исходника

```
UObject interface
```

<a id="sym-187927"></a>

## UDataprepParameterizationInstance::Serialize

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 394 · prototype

```
void UDataprepParameterizationInstance::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0188.md#sym-187840)

<a id="sym-187928"></a>

## UDataprepParameterizationInstance::PostEditUndo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 395 · prototype

```
void UDataprepParameterizationInstance::PostEditUndo()
```

[Разбор связанной реализации](symbols-0188.md#sym-187841)

<a id="sym-187929"></a>

## UDataprepParameterizationInstance::OnObjectModified

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 398 · prototype

```
void UDataprepParameterizationInstance::OnObjectModified(UObject * Object)
```

[Разбор связанной реализации](symbols-0188.md#sym-187842)

<a id="sym-187930"></a>

## UDataprepParameterizationInstance::ApplyParameterization

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 401 · prototype

```
void UDataprepParameterizationInstance::ApplyParameterization(const TMap<UObject *,UObject * > & SourceToCopy)
```

[Разбор связанной реализации](symbols-0188.md#sym-187843)

Комментарий исходника

```
Apply the parameterization to a copy of the source pipeline
```

<a id="sym-187931"></a>

## UDataprepParameterizationInstance::SetParameterizationSource

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 403 · prototype

```
void UDataprepParameterizationInstance::SetParameterizationSource(UDataprepParameterization & Parameterization)
```

[Разбор связанной реализации](symbols-0188.md#sym-187847)

<a id="sym-187932"></a>

## UDataprepParameterizationInstance::GetParameterizationInstance

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 405 · function

```
UObject * UDataprepParameterizationInstance::GetParameterizationInstance()
```

AST · строки 405–405

```
405 Возвращает ParameterizationInstance
```

<a id="sym-187933"></a>

## UDataprepParameterizationInstance::CustomClassAboutToBeUpdated

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 409 · prototype

```
void UDataprepParameterizationInstance::CustomClassAboutToBeUpdated()
```

[Разбор связанной реализации](symbols-0188.md#sym-187844)

<a id="sym-187934"></a>

## UDataprepParameterizationInstance::CustomClassWasUpdated

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 415 · prototype

```
void UDataprepParameterizationInstance::CustomClassWasUpdated(const TMap<UObject *,UObject * > & OldToNew)
```

[Разбор связанной реализации](symbols-0188.md#sym-187845)

Комментарий исходника

```
Used as call back for event coming from the source parameterization
Change the parametrization instance to the new object after a reinstancing
```

<a id="sym-187935"></a>

## UDataprepParameterizationInstance::LoadParameterization

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 420 · prototype

```
void UDataprepParameterizationInstance::LoadParameterization()
```

[Разбор связанной реализации](symbols-0188.md#sym-187846)

Комментарий исходника

```
Load the parameterization data on the instance from the ParameterizationInstanceStorage
```

<a id="sym-187936"></a>

## UDataprepParameterizationInstance::SetupCallbacksFromSourceParameterisation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 425 · prototype

```
void UDataprepParameterizationInstance::SetupCallbacksFromSourceParameterisation()
```

[Разбор связанной реализации](symbols-0188.md#sym-187848)

Комментарий исходника

```
Setup the parameterization instance so that we can react to event coming from the source parameterization
```

<a id="sym-187937"></a>

## UDataprepParameterizationInstance::UndoSetupForCallbacksFromParameterization

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterization.h, строка 430 · prototype

```
void UDataprepParameterizationInstance::UndoSetupForCallbacksFromParameterization()
```

[Разбор связанной реализации](symbols-0188.md#sym-187849)

Комментарий исходника

```
Clean the parameterization instance so that we can bind to a new source parameterization
```

<a id="sym-187938"></a>

## DataprepParameterizationUtils::IsAContainerProperty

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterizationUtils.cpp, строка 12 · function

```
bool DataprepParameterizationUtils::IsAContainerProperty(FProperty * Property)
```

AST · строки 12–28

```
14 Если ( Property )
16   Если ( FFieldClass* PropertyClass = Property->GetClass() )
18     Если ( PropertyClass == FArrayProperty::StaticClass() || PropertyClass == FSetProperty::StaticClass() || PropertyClass == FMapProperty::StaticClass() )
22       Возвращает true
27 Возвращает false
```

<a id="sym-187939"></a>

## DataprepParameterizationUtils::IsASupportedClassForParameterization

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterizationUtils.cpp, строка 30 · function

```
bool DataprepParameterizationUtils::IsASupportedClassForParameterization(UClass * Class)
```

AST · строки 30–33

```
32 Возвращает Class->IsChildOf<UDataprepParameterizableObject>()
```

<a id="sym-187940"></a>

## operator ==

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterizationUtils.cpp, строка 37 · function

```
bool operator ==(const FDataprepPropertyLink & A,const FDataprepPropertyLink & B)
```

AST · строки 37–40

```
39 Возвращает A.PropertyName == B.PropertyName && A.ContainerIndex == B.ContainerIndex
```

<a id="sym-187941"></a>

## GetTypeHash

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterizationUtils.cpp, строка 42 · function

```
uint32 GetTypeHash(const FDataprepPropertyLink & PropertyLink)
```

AST · строки 42–45

```
44 Возвращает HashCombine( GetTypeHash( PropertyLink.PropertyName ), GetTypeHash( PropertyLink.ContainerIndex ) )
```

<a id="sym-187942"></a>

## FDataprepParameterizationUtils::MakePropertyChain

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterizationUtils.cpp, строка 47 · function

```
TArray<FDataprepPropertyLink> FDataprepParameterizationUtils::MakePropertyChain(TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 47–119

```
49 Объявляет — TArray<FDataprepPropertyLink> PropertyChain;
51 Если ( PropertyHandle.IsValid() )
53   Объявляет — TSharedPtr<IPropertyHandle> CurrentHandle = PropertyHandle;
54   Объявляет — FProperty* Property = CurrentHandle->GetProperty();
56   Объявляет — TSharedPtr<IPropertyHandle> ParentHandle;
58   Цикл с условием — while ( CurrentHandle.IsValid() && Property )
60     Объявляет — bool bWasProccess = false;
61     Записывает в ParentHandle значение CurrentHandle->GetParentHandle()
63     Если ( ParentHandle.IsValid() )
65       Объявляет — FProperty* ParentProperty = ParentHandle->GetProperty();
68       Если ( DataprepParameterizationUtils::IsAContainerProperty( ParentProperty ) )
70         Вызывает PropertyChain.Emplace( Property, Property->GetFName(), INDEX_NONE )
71         Вызывает PropertyChain.Emplace( ParentProperty, ParentProperty->GetFName(), CurrentHandle->GetIndexInArray() )
72         Записывает в CurrentHandle значение ParentHandle->GetParentHandle()
73         Записывает в bWasProccess значение true
77     Если ( !bWasProccess )
79       Вызывает PropertyChain.Emplace( Property, Property->GetFName(), CurrentHandle->GetIndexInArray() )
80       Записывает в CurrentHandle значение CurrentHandle->GetParentHandle()
83     Если ( CurrentHandle )
85       Объявляет — FProperty* NextProperty = CurrentHandle->GetProperty();
88       Цикл с условием — while ( CurrentHandle && NextProperty == Property )
91         Записывает в CurrentHandle значение CurrentHandle->GetParentHandle()
92         Если ( CurrentHandle.IsValid() )
94           Записывает в NextProperty значение CurrentHandle->GetProperty()
96         Иначе
98           Записывает в NextProperty значение nullptr
102       Записывает в Property значение NextProperty
109 Объявляет — int32 Lower = 0;
110 Объявляет — int32 Top = PropertyChain.Num() - 1;
111 Цикл с условием — while ( Lower < Top )
113   Вызывает PropertyChain.Swap( Lower, Top )
114   Операция — Lower++
115   Операция — Top--
118 Возвращает PropertyChain
```

<a id="sym-187943"></a>

## FDataprepParameterizationUtils::MakePropertyChain

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterizationUtils.cpp, строка 121 · function

```
TArray<FDataprepPropertyLink> FDataprepParameterizationUtils::MakePropertyChain(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 121–185

```
124 Объявляет — const FEditPropertyChain& EditPropertyChain = PropertyChangedEvent.PropertyChain;
126 Объявляет — TArray<FDataprepPropertyLink> DataprepPropertyChain;
127 Вызывает DataprepPropertyChain.Reserve( EditPropertyChain.Num() + 1 )
129 Объявляет — const TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* CurrentNode = EditPropertyChain.GetHead();
131 Объявляет — FProperty* Property = nullptr;
132 Цикл с условием — while( CurrentNode )
134   Записывает в Property значение CurrentNode->GetValue()
135   Если ( Property )
137     Объявляет — int32 ContainerIndex = PropertyChangedEvent.GetArrayIndex( Property->GetName() );
138     Вызывает DataprepPropertyChain.Emplace( Property, Property->GetFName(), ContainerIndex)
141     Объявляет — FProperty* PossibleNextProperty = nullptr;
143     Если ( Property->GetClass() == FArrayProperty::StaticClass() )
145       Объявляет — FArrayProperty* ArrayProperty = static_cast<FArrayProperty*>( Property );
146       Объявляет — FProperty* ArrayTypeProperty = ArrayProperty->Inner;
147       Вызывает DataprepPropertyChain.Emplace( ArrayTypeProperty, ArrayTypeProperty->GetFName(), INDEX_NONE )
148       Записывает в PossibleNextProperty значение ArrayTypeProperty
150     Иначе
150       Если ( Property->GetClass() == FSetProperty::StaticClass() )
152         Объявляет — FSetProperty* SetProperty = static_cast<FSetProperty*>(Property);
153         Объявляет — FProperty* SetTypeProperty = SetProperty->ElementProp;
154         Вызывает DataprepPropertyChain.Emplace(SetTypeProperty, SetTypeProperty->GetFName(), INDEX_NONE)
155         Записывает в PossibleNextProperty значение SetTypeProperty
161     Если ( PossibleNextProperty )
163       Объявляет — const TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* NextNode = CurrentNode->GetNextNode();
164       Если ( NextNode && PossibleNextProperty == NextNode->GetValue() )
167         Записывает в CurrentNode значение NextNode->GetNextNode()
171   Иначе
173     Возвращает {}
176   Записывает в CurrentNode значение CurrentNode->GetNextNode()
179 Если ( Property != PropertyChangedEvent.Property )
181   Вызывает DataprepPropertyChain.Emplace( PropertyChangedEvent.Property, PropertyChangedEvent.Property->GetFName(), INDEX_NONE )
184 Возвращает DataprepPropertyChain
```

<a id="sym-187944"></a>

## FDataprepParameterizationUtils::CreateContext

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterizationUtils.cpp, строка 187 · function

```
FDataprepParameterizationContext FDataprepParameterizationUtils::CreateContext(TSharedPtr<IPropertyHandle> PropertyHandle,const FDataprepParameterizationContext & ParameterisationContext)
```

AST · строки 187–204

```
189 Объявляет — FDataprepParameterizationContext NewContext;
190 Записывает в NewContext.State значение ParameterisationContext.State
192 Если ( NewContext.State == EParametrizationState::CanBeParameterized || NewContext.State == EParametrizationState::InvalidForParameterization )
195   Записывает в NewContext.PropertyChain значение MakePropertyChain( PropertyHandle )
196   Записывает в NewContext.State значение IsPropertyChainValid( NewContext.PropertyChain ) ? EParametrizationState::CanBeParameterized : EParametrizationState::InvalidForParameterization
198 Иначе
198   Если ( NewContext.State == EParametrizationState::IsParameterized )
200     Записывает в NewContext.State значение EParametrizationState::ParentIsParameterized
203 Возвращает NewContext
```

<a id="sym-187945"></a>

## FDataprepParameterizationUtils::GetDataprepAssetForParameterization

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterizationUtils.cpp, строка 206 · function

```
UDataprepAsset * FDataprepParameterizationUtils::GetDataprepAssetForParameterization(UObject * Object)
```

AST · строки 206–241

```
208 Если ( Object )
211   Объявляет — UClass* Class = Object->GetClass();
212   Цикл с условием — while ( Class )
214     Если ( DataprepParameterizationUtils::IsASupportedClassForParameterization( Class ) )
216       Выходит из ближайшего цикла или switch — break;
219     Записывает в Class значение Class->GetSuperClass()
223   Если ( Class )
225     Записывает в Object значение Object->GetOuter()
226     Объявляет — const UClass* DataprepAssetClass = UDataprepAsset::StaticClass();
227     Цикл с условием — while ( Object )
229       Если ( Object->GetClass() == DataprepAssetClass )
232         Возвращает static_cast<UDataprepAsset*>( Object )
235       Записывает в Object значение Object->GetOuter()
240 Возвращает nullptr
```

<a id="sym-187946"></a>

## FDataprepParameterizationUtils::IsPropertyChainValid

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/Parameterization/DataprepParameterizationUtils.cpp, строка 243 · function

```
bool FDataprepParameterizationUtils::IsPropertyChainValid(const TArray<FDataprepPropertyLink> & PropertyChain)
```

AST · строки 243–289

```
245 Если ( PropertyChain.Num() == 0 )
247   Возвращает false
250 Объявляет — bool bParentWasAContainer = false;
251 Перебор — for ( const FDataprepPropertyLink& PropertyLink : PropertyChain )
253   Объявляет — FProperty* Property = PropertyLink.CachedProperty.Get();
254   Если ( !Property )
256     Возвращает false
260   Если ( !bParentWasAContainer && !bool( Property->PropertyFlags & CPF_Edit ) )
262     Возвращает false
265   Если ( Property->ArrayDim <= PropertyLink.ContainerIndex )
267     Возвращает false
273   Если ( bParentWasAContainer )
275     Возвращает false
279   Если ( Property->GetClass() == FTextProperty::StaticClass() )
281     Возвращает false
284   Записывает в bParentWasAContainer значение DataprepParameterizationUtils::IsAContainerProperty( Property )
288 Возвращает true
```

<a id="sym-187947"></a>

## UDataprepBoolFilter::Filter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepBoolFilter.cpp, строка 10 · function

```
bool UDataprepBoolFilter::Filter(const bool bResult) const
```

AST · строки 10–14

```
13 Возвращает bResult
```

<a id="sym-187948"></a>

## UDataprepBoolFilter::FilterObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepBoolFilter.cpp, строка 16 · function

```
TArray<UObject * > UDataprepBoolFilter::FilterObjects(const TArrayView<UObject * const> & Objects) const
```

AST · строки 16–25

```
18 Если ( BoolFetcher )
20   Возвращает DataprepSelectionSystemUtils::FilterObjects< UDataprepBoolFilter, UDataprepBoolFetcher, bool >( *this, * BoolFetcher, Objects )
23 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepBoolFilter::FilterObjects: There was no Fetcher" )
24 Возвращает {}
```

<a id="sym-187949"></a>

## UDataprepBoolFilter::FilterAndGatherInfo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepBoolFilter.cpp, строка 27 · function

```
void UDataprepBoolFilter::FilterAndGatherInfo(const TArrayView<UObject * > & InObjects,const TArrayView<FDataprepSelectionInfo> & OutFilterResults) const
```

AST · строки 27–35

```
29 Если ( BoolFetcher )
31   Возвращает DataprepSelectionSystemUtils::FilterAndGatherInfo< UDataprepBoolFilter, UDataprepBoolFetcher, bool >( *this, *BoolFetcher, InObjects, OutFilterResults )
34 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepBoolFilter::FilterAndGatherInfo: There was no Fetcher" )
```

<a id="sym-187950"></a>

## UDataprepBoolFilter::FilterAndStoreInArrayView

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepBoolFilter.cpp, строка 37 · function

```
void UDataprepBoolFilter::FilterAndStoreInArrayView(const TArrayView<UObject * > & InObjects,const TArrayView<bool> & OutFilterResults) const
```

AST · строки 37–45

```
39 Если ( BoolFetcher )
41   Возвращает DataprepSelectionSystemUtils::FilterAndStoreInArrayView< UDataprepBoolFilter, UDataprepBoolFetcher, bool >( *this, *BoolFetcher, InObjects, OutFilterResults )
44 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepBoolFilter::FilterAndStoreInArrayView: There was no Fetcher" )
```

<a id="sym-187951"></a>

## UDataprepBoolFilter::GetFilterCategoryText

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepBoolFilter.cpp, строка 47 · function

```
FText UDataprepBoolFilter::GetFilterCategoryText() const
```

Возвращает результат NSLOCTEXT с аргументами "DataprepBoolFilter", "BoolFilterCategory", "Condition". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает NSLOCTEXT("DataprepBoolFilter", "BoolFilterCategory", "Condition")
```

<a id="sym-187952"></a>

## UDataprepBoolFilter::GetAcceptedFetcherClass

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepBoolFilter.cpp, строка 52 · function

```
TSubclassOf<UDataprepFetcher> UDataprepBoolFilter::GetAcceptedFetcherClass() const
```

Возвращает результат UDataprepBoolFetcher::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает UDataprepBoolFetcher::StaticClass()
```

<a id="sym-187953"></a>

## UDataprepBoolFilter::SetFetcher

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepBoolFilter.cpp, строка 57 · function

```
void UDataprepBoolFilter::SetFetcher(const TSubclassOf<UDataprepFetcher> & FetcherClass)
```

AST · строки 57–75

```
59 Объявляет — UClass* NewFetcherClass = FetcherClass;
61 Если ( NewFetcherClass && NewFetcherClass->IsChildOf( GetAcceptedFetcherClass() ) )
63   Объявляет — UClass* OldFetcherClass = BoolFetcher ? BoolFetcher->GetClass() : nullptr;
64   Если ( NewFetcherClass != OldFetcherClass )
66     Вызывает Modify()
67     Записывает в BoolFetcher значение NewObject< UDataprepBoolFetcher >( this, NewFetcherClass, NAME_None, RF_Transactional )
70 Иначе
72   Вызывает ensure( false )
73   Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepBoolFilter::SetFetcher: The Fetcher Class is not compatible" )
```

<a id="sym-187954"></a>

## UDataprepBoolFilter::GetFetcherImplementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepBoolFilter.cpp, строка 77 · function

```
const UDataprepFetcher * UDataprepBoolFilter::GetFetcherImplementation() const
```

AST · строки 77–80

```
79 Возвращает BoolFetcher
```

<a id="sym-187955"></a>

## UDataprepFetcher::GetDisplayFetcherName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepFetcher.cpp, строка 5 · function

```
FText UDataprepFetcher::GetDisplayFetcherName_Implementation() const
```

AST · строки 5–8

```
7 Возвращает GetClass()->GetDisplayNameText()
```

<a id="sym-187956"></a>

## UDataprepFetcher::GetNodeDisplayFetcherName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepFetcher.cpp, строка 10 · function

```
FText UDataprepFetcher::GetNodeDisplayFetcherName_Implementation() const
```

AST · строки 10–13

```
12 Возвращает GetClass()->GetDisplayNameText()
```

<a id="sym-187957"></a>

## UDataprepFetcher::GetTooltipText_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepFetcher.cpp, строка 15 · function

```
FText UDataprepFetcher::GetTooltipText_Implementation() const
```

AST · строки 15–18

```
17 Возвращает GetClass()->GetToolTipText()
```

<a id="sym-187958"></a>

## UDataprepFetcher::GetAdditionalKeyword_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepFetcher.cpp, строка 20 · function

```
FText UDataprepFetcher::GetAdditionalKeyword_Implementation() const
```

AST · строки 20–23

```
22 Возвращает {}
```

<a id="sym-187959"></a>

## UDataprepFilter::PostCDOContruct

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepFilter.cpp, строка 7 · function

```
void UDataprepFilter::PostCDOContruct()
```

AST · строки 7–18

```
9 Вызывает Super::PostCDOContruct()
10 Объявляет — UClass* ThisClass = GetClass();
11 Если ( !ThisClass->HasAnyClassFlags( CLASS_Abstract ) )
14   Объявляет — UClass* FetcherClass = GetAcceptedFetcherClass().Get();
15   Объявляет — uint32 ClassHash = GetTypeHash(FetcherClass);
16   Вызывает FetcherClassToFilterClass.AddByHash(ClassHash, FetcherClass, ThisClass)
```

<a id="sym-187960"></a>

## UDataprepFilter::GetFilterTypeForFetcherType

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepFilter.cpp, строка 20 · function

```
UClass * UDataprepFilter::GetFilterTypeForFetcherType(UClass * FetcherClass)
```

AST · строки 20–33

```
22 Цикл с условием — while (FetcherClass)
24   Если (UClass** FilterClass = FetcherClassToFilterClass.Find(FetcherClass))
26     Возвращает *FilterClass
29   Записывает в FetcherClass значение FetcherClass->GetSuperClass()
32 Возвращает nullptr
```

<a id="sym-187961"></a>

## UDataprepFilterNoFetcher::GetDisplayFilterName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepFilter.cpp, строка 35 · function

```
FText UDataprepFilterNoFetcher::GetDisplayFilterName_Implementation() const
```

AST · строки 35–38

```
37 Возвращает GetClass()->GetDisplayNameText()
```

<a id="sym-187962"></a>

## UDataprepFilterNoFetcher::GetNodeDisplayFilterName_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepFilter.cpp, строка 40 · function

```
FText UDataprepFilterNoFetcher::GetNodeDisplayFilterName_Implementation() const
```

AST · строки 40–43

```
42 Возвращает GetClass()->GetDisplayNameText()
```

<a id="sym-187963"></a>

## UDataprepFilterNoFetcher::GetTooltipText_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepFilter.cpp, строка 45 · function

```
FText UDataprepFilterNoFetcher::GetTooltipText_Implementation() const
```

AST · строки 45–48

```
47 Возвращает GetClass()->GetToolTipText()
```

<a id="sym-187964"></a>

## UDataprepFilterNoFetcher::GetAdditionalKeyword_Implementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepFilter.cpp, строка 50 · function

```
FText UDataprepFilterNoFetcher::GetAdditionalKeyword_Implementation() const
```

AST · строки 50–53

```
52 Возвращает {}
```

<a id="sym-187965"></a>

## UDataprepFloatFilter::Filter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepFloatFilter.cpp, строка 10 · function

```
bool UDataprepFloatFilter::Filter(float Float) const
```

AST · строки 10–26

```
12 Выбор ветви — switch ( FloatMatchingCriteria )
14   Ветка EDataprepFloatMatchType::LessThan
15     Возвращает Float < EqualValue
16   Ветка EDataprepFloatMatchType::GreatherThan
17     Возвращает Float > EqualValue
18   Ветка EDataprepFloatMatchType::IsNearlyEqual
19     Возвращает FMath::IsNearlyEqual( Float, EqualValue, Tolerance )
20   Ветка default
21     Вызывает check( false )
22     Выходит из ближайшего цикла или switch — break;
25 Возвращает false
```

<a id="sym-187966"></a>

## UDataprepFloatFilter::FilterObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepFloatFilter.cpp, строка 28 · function

```
TArray<UObject * > UDataprepFloatFilter::FilterObjects(const TArrayView<UObject * const> & Objects) const
```

AST · строки 28–37

```
30 Если ( FloatFetcher )
32   Возвращает DataprepSelectionSystemUtils::FilterObjects< UDataprepFloatFilter, UDataprepFloatFetcher, float >( *this, *FloatFetcher, Objects )
35 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepFloatFilter::FilterObjects: There was no Fetcher" )
36 Возвращает {}
```

<a id="sym-187967"></a>

## UDataprepFloatFilter::FilterAndGatherInfo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepFloatFilter.cpp, строка 39 · function

```
void UDataprepFloatFilter::FilterAndGatherInfo(const TArrayView<UObject * > & InObjects,const TArrayView<FDataprepSelectionInfo> & OutFilterResults) const
```

AST · строки 39–47

```
41 Если ( FloatFetcher )
43   Возвращает DataprepSelectionSystemUtils::FilterAndGatherInfo< UDataprepFloatFilter, UDataprepFloatFetcher, float >( *this, *FloatFetcher, InObjects, OutFilterResults )
46 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepFloatFilter::FilterAndGatherInfo: There was no Fetcher" )
```

<a id="sym-187968"></a>

## UDataprepFloatFilter::FilterAndStoreInArrayView

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepFloatFilter.cpp, строка 49 · function

```
void UDataprepFloatFilter::FilterAndStoreInArrayView(const TArrayView<UObject * > & InObjects,const TArrayView<bool> & OutFilterResults) const
```

AST · строки 49–57

```
51 Если ( FloatFetcher )
53   Возвращает DataprepSelectionSystemUtils::FilterAndStoreInArrayView< UDataprepFloatFilter, UDataprepFloatFetcher, float >( *this, *FloatFetcher, InObjects, OutFilterResults )
56 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepFloatFilter::FilterAndStoreInArrayView: There was no Fetcher" )
```

<a id="sym-187969"></a>

## UDataprepFloatFilter::GetFilterCategoryText

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepFloatFilter.cpp, строка 59 · function

```
FText UDataprepFloatFilter::GetFilterCategoryText() const
```

Возвращает результат NSLOCTEXT с аргументами "DataprepFloatFilter", "FloatFilterCategory", "Float". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает NSLOCTEXT("DataprepFloatFilter", "FloatFilterCategory", "Float")
```

<a id="sym-187970"></a>

## UDataprepFloatFilter::GetAcceptedFetcherClass

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepFloatFilter.cpp, строка 64 · function

```
TSubclassOf<UDataprepFetcher> UDataprepFloatFilter::GetAcceptedFetcherClass() const
```

Возвращает результат UDataprepFloatFetcher::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает UDataprepFloatFetcher::StaticClass()
```

<a id="sym-187971"></a>

## UDataprepFloatFilter::SetFetcher

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepFloatFilter.cpp, строка 69 · function

```
void UDataprepFloatFilter::SetFetcher(const TSubclassOf<UDataprepFetcher> & FetcherClass)
```

AST · строки 69–86

```
71 Объявляет — UClass* NewFetcherClass = FetcherClass;
72 Если ( NewFetcherClass && NewFetcherClass->IsChildOf( GetAcceptedFetcherClass() ) )
74   Объявляет — UClass* OldFetcherClass = FloatFetcher ? FloatFetcher->GetClass() : nullptr;
75   Если ( NewFetcherClass != OldFetcherClass )
77     Вызывает Modify()
78     Записывает в FloatFetcher значение NewObject< UDataprepFloatFetcher >( this, NewFetcherClass, NAME_None, RF_Transactional )
81 Иначе
83   Вызывает ensure( false )
84   Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepFloatFilter::SetFetcher: The Fetcher Class is not compatible" )
```

<a id="sym-187972"></a>

## UDataprepFloatFilter::GetFetcherImplementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepFloatFilter.cpp, строка 88 · function

```
const UDataprepFetcher * UDataprepFloatFilter::GetFetcherImplementation() const
```

AST · строки 88–91

```
90 Возвращает FloatFetcher
```

<a id="sym-187973"></a>

## UDataprepFloatFilter::GetFloatMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepFloatFilter.cpp, строка 93 · function

```
EDataprepFloatMatchType UDataprepFloatFilter::GetFloatMatchingCriteria() const
```

AST · строки 93–96

```
95 Возвращает FloatMatchingCriteria
```

<a id="sym-187974"></a>

## UDataprepFloatFilter::GetEqualValue

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepFloatFilter.cpp, строка 98 · function

```
float UDataprepFloatFilter::GetEqualValue() const
```

AST · строки 98–101

```
100 Возвращает EqualValue
```

<a id="sym-187975"></a>

## UDataprepFloatFilter::GetTolerance

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepFloatFilter.cpp, строка 103 · function

```
float UDataprepFloatFilter::GetTolerance() const
```

AST · строки 103–106

```
105 Возвращает Tolerance
```

<a id="sym-187976"></a>

## UDataprepFloatFilter::SetFloatMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepFloatFilter.cpp, строка 108 · function

```
void UDataprepFloatFilter::SetFloatMatchingCriteria(EDataprepFloatMatchType InFloatMatchingCriteria)
```

AST · строки 108–115

```
110 Если ( FloatMatchingCriteria != InFloatMatchingCriteria )
112   Вызывает Modify()
113   Записывает в FloatMatchingCriteria значение InFloatMatchingCriteria
```

<a id="sym-187977"></a>

## UDataprepFloatFilter::SetEqualValue

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepFloatFilter.cpp, строка 117 · function

```
void UDataprepFloatFilter::SetEqualValue(float InEqualValue)
```

AST · строки 117–124

```
119 Если ( EqualValue != InEqualValue )
121   Вызывает Modify()
122   Записывает в EqualValue значение InEqualValue
```

<a id="sym-187978"></a>

## UDataprepFloatFilter::SetTolerance

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepFloatFilter.cpp, строка 126 · function

```
void UDataprepFloatFilter::SetTolerance(float InTolerance)
```

AST · строки 126–133

```
128 Если ( Tolerance != InTolerance )
130   Вызывает Modify()
131   Записывает в Tolerance значение InTolerance
```

<a id="sym-187979"></a>

## UDataprepIntegerFilter::Filter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepIntegerFilter.cpp, строка 10 · function

```
bool UDataprepIntegerFilter::Filter(int Integer) const
```

AST · строки 10–28

```
12 Выбор ветви — switch ( IntegerMatchingCriteria )
14   Ветка EDataprepIntegerMatchType::LessThan
15     Возвращает Integer < EqualValue
16   Ветка EDataprepIntegerMatchType::GreatherThan
17     Возвращает Integer > EqualValue
18   Ветка EDataprepIntegerMatchType::IsEqual
19     Возвращает Integer == EqualValue
20   Ветка EDataprepIntegerMatchType::InBetween
21     Возвращает Integer >= FromValue && Integer <= ToValue
22   Ветка default
23     Вызывает check( false )
24     Выходит из ближайшего цикла или switch — break;
27 Возвращает false
```

<a id="sym-187980"></a>

## UDataprepIntegerFilter::FilterObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepIntegerFilter.cpp, строка 30 · function

```
TArray<UObject * > UDataprepIntegerFilter::FilterObjects(const TArrayView<UObject * const> & Objects) const
```

AST · строки 30–39

```
32 Если ( IntFetcher )
34   Возвращает DataprepSelectionSystemUtils::FilterObjects< UDataprepIntegerFilter, UDataprepIntegerFetcher, int32 >( *this, *IntFetcher, Objects )
37 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepIntegerFilter::FilterObjects: There was no Fetcher" )
38 Возвращает {}
```

<a id="sym-187981"></a>

## UDataprepIntegerFilter::FilterAndGatherInfo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepIntegerFilter.cpp, строка 41 · function

```
void UDataprepIntegerFilter::FilterAndGatherInfo(const TArrayView<UObject * > & InObjects,const TArrayView<FDataprepSelectionInfo> & OutFilterResults) const
```

AST · строки 41–49

```
43 Если ( IntFetcher )
45   Возвращает DataprepSelectionSystemUtils::FilterAndGatherInfo< UDataprepIntegerFilter, UDataprepIntegerFetcher, int32 >( *this, *IntFetcher, InObjects, OutFilterResults )
48 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepIntegerFilter::FilterAndGatherInfo: There was no Fetcher" )
```

<a id="sym-187982"></a>

## UDataprepIntegerFilter::FilterAndStoreInArrayView

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepIntegerFilter.cpp, строка 51 · function

```
void UDataprepIntegerFilter::FilterAndStoreInArrayView(const TArrayView<UObject * > & InObjects,const TArrayView<bool> & OutFilterResults) const
```

AST · строки 51–59

```
53 Если ( IntFetcher )
55   Возвращает DataprepSelectionSystemUtils::FilterAndStoreInArrayView< UDataprepIntegerFilter, UDataprepIntegerFetcher, int32 >( *this, *IntFetcher, InObjects, OutFilterResults )
58 Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepIntegerFilter::FilterAndStoreInArrayView: There was no Fetcher" )
```

<a id="sym-187983"></a>

## UDataprepIntegerFilter::GetFilterCategoryText

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepIntegerFilter.cpp, строка 61 · function

```
FText UDataprepIntegerFilter::GetFilterCategoryText() const
```

Возвращает результат NSLOCTEXT с аргументами "DataprepIntegerFilter", "IntegerFilterCategory", "Integer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает NSLOCTEXT("DataprepIntegerFilter", "IntegerFilterCategory", "Integer")
```

<a id="sym-187984"></a>

## UDataprepIntegerFilter::GetAcceptedFetcherClass

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepIntegerFilter.cpp, строка 66 · function

```
TSubclassOf<UDataprepFetcher> UDataprepIntegerFilter::GetAcceptedFetcherClass() const
```

Возвращает результат UDataprepIntegerFetcher::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает UDataprepIntegerFetcher::StaticClass()
```

<a id="sym-187985"></a>

## UDataprepIntegerFilter::SetFetcher

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepIntegerFilter.cpp, строка 71 · function

```
void UDataprepIntegerFilter::SetFetcher(const TSubclassOf<UDataprepFetcher> & FetcherClass)
```

AST · строки 71–88

```
73 Объявляет — UClass* NewFetcherClass = FetcherClass;
74 Если ( NewFetcherClass && NewFetcherClass->IsChildOf( GetAcceptedFetcherClass() ) )
76   Объявляет — UClass* OldFetcherClass = IntFetcher ? IntFetcher->GetClass() : nullptr;
77   Если ( NewFetcherClass != OldFetcherClass )
79     Вызывает Modify()
80     Записывает в IntFetcher значение NewObject< UDataprepIntegerFetcher >( this, NewFetcherClass, NAME_None, RF_Transactional )
83 Иначе
85   Вызывает ensure( false )
86   Вызывает UE_LOGF( LogDataprepCore, Error, "UDataprepIntegerFilter::SetFetcher: The Fetcher Class is not compatible" )
```

<a id="sym-187986"></a>

## UDataprepIntegerFilter::GetFetcherImplementation

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepIntegerFilter.cpp, строка 90 · function

```
const UDataprepFetcher * UDataprepIntegerFilter::GetFetcherImplementation() const
```

AST · строки 90–93

```
92 Возвращает IntFetcher
```

<a id="sym-187987"></a>

## UDataprepIntegerFilter::GetIntegerMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepIntegerFilter.cpp, строка 95 · function

```
EDataprepIntegerMatchType UDataprepIntegerFilter::GetIntegerMatchingCriteria() const
```

AST · строки 95–98

```
97 Возвращает IntegerMatchingCriteria
```

<a id="sym-187988"></a>

## UDataprepIntegerFilter::GetEqualValue

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepIntegerFilter.cpp, строка 100 · function

```
int UDataprepIntegerFilter::GetEqualValue() const
```

AST · строки 100–103

```
102 Возвращает EqualValue
```

<a id="sym-187989"></a>

## UDataprepIntegerFilter::GetFromValue

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepIntegerFilter.cpp, строка 105 · function

```
int UDataprepIntegerFilter::GetFromValue() const
```

AST · строки 105–108

```
107 Возвращает FromValue
```

<a id="sym-187990"></a>

## UDataprepIntegerFilter::GetToValue

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepIntegerFilter.cpp, строка 110 · function

```
int UDataprepIntegerFilter::GetToValue() const
```

AST · строки 110–113

```
112 Возвращает ToValue
```

<a id="sym-187991"></a>

## UDataprepIntegerFilter::SetIntegerMatchingCriteria

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepIntegerFilter.cpp, строка 115 · function

```
void UDataprepIntegerFilter::SetIntegerMatchingCriteria(EDataprepIntegerMatchType InIntegerMatchingCriteria)
```

AST · строки 115–122

```
117 Если ( IntegerMatchingCriteria != InIntegerMatchingCriteria )
119   Вызывает Modify()
120   Записывает в IntegerMatchingCriteria значение InIntegerMatchingCriteria
```

<a id="sym-187992"></a>

## UDataprepIntegerFilter::SetEqualValue

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepIntegerFilter.cpp, строка 124 · function

```
void UDataprepIntegerFilter::SetEqualValue(int InValue)
```

AST · строки 124–131

```
126 Если ( EqualValue != InValue )
128   Вызывает Modify()
129   Записывает в EqualValue значение InValue
```

<a id="sym-187993"></a>

## UDataprepIntegerFilter::SetFromValue

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepIntegerFilter.cpp, строка 133 · function

```
void UDataprepIntegerFilter::SetFromValue(int InValue)
```

AST · строки 133–140

```
135 Если (FromValue != InValue)
137   Вызывает Modify()
138   Записывает в FromValue значение InValue
```

<a id="sym-187994"></a>

## UDataprepIntegerFilter::SetToValue

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepIntegerFilter.cpp, строка 142 · function

```
void UDataprepIntegerFilter::SetToValue(int InValue)
```

AST · строки 142–149

```
144 Если (ToValue != InValue)
146   Вызывает Modify()
147   Записывает в ToValue значение InValue
```

<a id="sym-187995"></a>

## UDataprepObjectSelectionFilter::FilterObjects

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepObjectSelectionFilter.cpp, строка 12 · function

```
TArray<UObject * > UDataprepObjectSelectionFilter::FilterObjects(const TArrayView<UObject * const> & Objects) const
```

AST · строки 12–19

```
14 Объявляет — TArray<UObject*> FilteredObjects;
16 Вызывает RunFilter(Objects, FilteredObjects, nullptr)
18 Возвращает FilteredObjects
```

<a id="sym-187996"></a>

## UDataprepObjectSelectionFilter::FilterAndGatherInfo

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepObjectSelectionFilter.cpp, строка 21 · function

```
void UDataprepObjectSelectionFilter::FilterAndGatherInfo(const TArrayView<UObject * > & InObjects,const TArrayView<FDataprepSelectionInfo> & OutFilterResults) const
```

AST · строки 21–36

```
23 Объявляет — TArray<UObject*> FilteredObjects;
24 Объявляет — TArray<bool> FilterResults;
25 Вызывает FilterResults.Init(false, InObjects.Num())
26 Объявляет — TArrayView<bool> FilterResultsView(FilterResults);
28 Вызывает RunFilter(InObjects, FilteredObjects, &FilterResultsView)
30 Цикл — for (int Index = 0; Index < InObjects.Num(); ++Index)
32   Объявляет — FDataprepSelectionInfo& SelectionInfo = OutFilterResults[Index];
33   Записывает в SelectionInfo.bHasPassFilter значение FilterResultsView[Index]
34   Записывает в SelectionInfo.bWasDataFetchedAndCached значение false
```

<a id="sym-187997"></a>

## UDataprepObjectSelectionFilter::FilterAndStoreInArrayView

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepObjectSelectionFilter.cpp, строка 38 · function

```
void UDataprepObjectSelectionFilter::FilterAndStoreInArrayView(const TArrayView<UObject * > & InObjects,const TArrayView<bool> & OutFilterResults) const
```

AST · строки 38–42

```
40 Объявляет — TArray<UObject*> FilteredObjects;
41 Вызывает RunFilter(InObjects, FilteredObjects, &OutFilterResults)
```

<a id="sym-187998"></a>

## UDataprepObjectSelectionFilter::SetSelection

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepObjectSelectionFilter.cpp, строка 44 · function

```
void UDataprepObjectSelectionFilter::SetSelection(const FString & InTransientContentPath,const TArray<UObject * > & InSelectedObjects)
```

AST · строки 44–96

```
46 Записывает в NumAssets значение 0
47 Записывает в NumActors значение 0
49 Объявляет — TFunction<bool( UObject* )> IsAsset = []( const UObject* InObject ) -> bool { return Cast<UMaterialInterface>( InObject ) || Cast<UStaticMesh>( InObject ) || Cast<UTexture>( InObject ); };
57 Перебор — for( UObject* Obj : InSelectedObjects )
59   Объявляет — FString ObjectName;
61   Если ( IsAsset( Obj ) )
63     Операция — ++NumAssets
66     Объявляет — FString PartialPath = Obj->GetPathName();
67     Вызывает PartialPath.RemoveFromStart( InTransientContentPath )
69     Вызывает SelectedObjectPaths.Add( PartialPath )
71     Записывает в ObjectName значение Obj->GetName()
74   Иначе
74     Если ( AActor* Actor = Cast<AActor>( Obj ) )
77       Цикл — for( UObject* Outer = Obj->GetOuter(); Outer; Outer = Outer->GetOuter() )
79         Если ( ULevel* LevelOuter = Cast<ULevel>( Outer ) )
81           Операция — ++NumActors
82           Вызывает SelectedObjectPaths.Add( Obj->GetPathName( Outer ) )
84           Записывает в ObjectName значение Actor->GetActorLabel()
86           Выходит из ближайшего цикла или switch — break;
91   Если ( ObjectName.Len() > 0 )
93     Вызывает CachedNames.Add( ObjectName )
```

<a id="sym-187999"></a>

## UDataprepObjectSelectionFilter::SetSelection::__anon296068ff0102

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepObjectSelectionFilter.cpp, строка 50 · function

```
bool UDataprepObjectSelectionFilter::SetSelection::__anon296068ff0102( const UObject* InObject )
```

Лямбда AST · строки 50–55

```
49 Захват лямбды — []
51 Возвращает Cast<UMaterialInterface>( InObject ) || Cast<UStaticMesh>( InObject ) || Cast<UTexture>( InObject )
```

<a id="sym-188000"></a>

## UDataprepObjectSelectionFilter::RunFilter

Plugins/Enterprise/DataprepEditor/Source/DataprepCore/Private/SelectionSystem/DataprepObjectSelectionFilter.cpp, строка 98 · function

```
void UDataprepObjectSelectionFilter::RunFilter(const TArrayView<UObject * const> & InputObjects,TArray<UObject * > & FilteredObjects,const TArrayView<bool> * OutFilterResults) const
```

AST · строки 98–131

```
100 Объявляет — TArray<AActor*> InputActors;
102 Вызывает FilteredObjects.Empty()
104 Перебор — for (UObject* Object : InputObjects)
106   Перебор — for( const FString& SelPath : SelectedObjectPaths )
108     Если ( Object->GetPathName().EndsWith( SelPath ) )
110       Вызывает FilteredObjects.Add( Object )
111       Выходит из ближайшего цикла или switch — break;
116 Если (OutFilterResults != nullptr)
118   Вызывает check(OutFilterResults->Num() >= InputObjects.Num())
120   Цикл — for (int ObjectIndex = 0; ObjectIndex < InputObjects.Num(); ++ObjectIndex)
122     Объявляет — bool& bFiltered = (*OutFilterResults)[ObjectIndex];
123     Записывает в bFiltered значение (INDEX_NONE != FilteredObjects.Find(InputObjects[ObjectIndex]))
125     Если (IsExcludingResult())
127       Записывает в bFiltered значение !bFiltered
```

