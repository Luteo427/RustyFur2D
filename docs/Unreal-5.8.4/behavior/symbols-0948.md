# Записи 947001–948000

[По модулям](README.md) · [Предыдущий том](symbols-0947.md) · [Следующий том](symbols-0949.md)

<a id="sym-947001"></a>

## UGroundTruthData::SaveObject

Source/Developer/FunctionalTesting/Private/GroundTruthData.cpp, строка 39 · function

```
void UGroundTruthData::SaveObject(UObject * GroundTruth)
```

AST · строки 39–93

```
41 Объявляет — FAssetData GroundTruthAssetData(this);
43 Объявляет — UPackage* GroundTruthPackage = GetOutermost();
44 Объявляет — FString GroundTruthPackageName = GroundTruthAssetData.PackageName.ToString();
46 Ветка препроцессора — #if WITH_EDITOR
47   Если (!CanModify())
49     Вызывает UE_LOGF(GroundTruthLog, Warning, "Ground Truth, '%ls' already set, unable to save changes.  Open and use bResetGroundTruth to reset the ground truth.", *GroundTruthPackageName)
50     Завершает вызов без значения
53   Если (GroundTruth == nullptr)
55     Вызывает UE_LOGF(GroundTruthLog, Error, "Ground Truth, '%ls' can not store a null object.", *GroundTruthPackageName)
56     Завершает вызов без значения
59   Если (GIsBuildMachine)
61     Вызывает UE_LOGF(GroundTruthLog, Error, "Ground Truth, '%ls' can not be modified on the build machine.", *GroundTruthPackageName)
62     Завершает вызов без значения
65   Если (ISourceControlModule::Get().IsEnabled())
67     Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
68     Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FMarkForAdd>(), GroundTruthPackage)
69     Вызывает SourceControlProvider.Execute(ISourceControlOperation::Create<FCheckOut>(), GroundTruthPackage)
74   Записывает в ObjectData значение DuplicateObject(GroundTruth, nullptr)
75   Вызывает ObjectData->Rename(nullptr, this, REN_SkipComponentRegWork)
76   Вызывает MarkPackageDirty()
78   Объявляет — FSavePackageArgs SaveArgs;
79   Записывает в SaveArgs.TopLevelFlags значение RF_Standalone
80   Записывает в SaveArgs.SaveFlags значение SAVE_NoError
81   Если (!UPackage::SavePackage(GroundTruthPackage, nullptr, *FPackageName::LongPackageNameToFilename(GroundTruthPackageName, FPackageName::GetAssetPackageExtension()), SaveArgs))
85     Вызывает UE_LOGF(GroundTruthLog, Error, "Failed to save ground truth data! %ls", *GroundTruthPackageName)
88   Вызывает UE_LOGF(GroundTruthLog, Log, "Saved Ground Truth, '%ls'.", *GroundTruthPackageName)
90   Ветка препроцессора — #else
91     Вызывает UE_LOGF(GroundTruthLog, Error, "Can't save ground truth data outside of the editor, '%ls'.", *GroundTruthPackageName)
```

<a id="sym-947002"></a>

## UGroundTruthData::PostEditChangeProperty

Source/Developer/FunctionalTesting/Private/GroundTruthData.cpp, строка 97 · function

```
void UGroundTruthData::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 97–113

```
99 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
101 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UGroundTruthData, bResetGroundTruth))
103   Записывает в bResetGroundTruth значение false
105   Если (ObjectData)
107     Вызывает ObjectData->Rename(nullptr, GetTransientPackage())
108     Записывает в ObjectData значение nullptr
111   Вызывает MarkPackageDirty()
```

<a id="sym-947003"></a>

## UGroundTruthData::ResetObject

Source/Developer/FunctionalTesting/Private/GroundTruthData.cpp, строка 117 · function

```
void UGroundTruthData::ResetObject()
```

AST · строки 117–135

```
119 Ветка препроцессора — #if WITH_EDITOR
121   Если (ObjectData)
123     Вызывает ObjectData->Rename(nullptr, GetTransientPackage())
124     Записывает в ObjectData значение nullptr
126     Вызывает MarkPackageDirty()
129   Ветка препроцессора — #else
130     Объявляет — FAssetData GroundTruthAssetData(this);
131     Объявляет — FString GroundTruthPackageName = GroundTruthAssetData.PackageName.ToString();
133     Вызывает UE_LOGF(GroundTruthLog, Error, "Can't reset ground truth data outside of the editor, '%ls'.", *GroundTruthPackageName)
```

<a id="sym-947004"></a>

## AScreenshotFunctionalTest::AScreenshotFunctionalTest

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTest.cpp, строка 22 · function

```
AScreenshotFunctionalTest::AScreenshotFunctionalTest(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–28

```
23 Инициализирует — : AScreenshotFunctionalTestBase(ObjectInitializer) , bCameraCutOnScreenshotPrep(true) , RequestedVariants(false, EVariantType::Num) , bVariantQueued(false)
27 Пустое тело функции.
```

<a id="sym-947005"></a>

## AScreenshotFunctionalTest::Serialize

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTest.cpp, строка 30 · function

```
void AScreenshotFunctionalTest::Serialize(FArchive & Ar)
```

AST · строки 30–40

```
32 Вызывает Super::Serialize(Ar)
34 Вызывает Ar.UsingCustomVersion(FAutomationObjectVersion::GUID)
36 Если (Ar.CustomVer(FAutomationObjectVersion::GUID) < FAutomationObjectVersion::DefaultToScreenshotCameraCutAndFixedTonemapping)
38   Записывает в bCameraCutOnScreenshotPrep значение true
```

<a id="sym-947006"></a>

## AScreenshotFunctionalTest::RunTest

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTest.cpp, строка 42 · function

```
bool AScreenshotFunctionalTest::RunTest(const TArray<FString> & Params)
```

AST · строки 42–64

```
45 Вызывает check(!RequestedVariants.Contains(true))
47 Если (FAutomationTestFramework::NeedPerformStereoTestVariants())
49   Записывает в RequestedVariants[EVariantType::Baseline] значение !FAutomationTestFramework::NeedUseLightweightStereoTestVariants()
50   Записывает в RequestedVariants[EVariantType::ViewRectOffset] значение true
53 Иначе
55   Записывает в RequestedVariants[EVariantType::Baseline] значение true
56   Записывает в RequestedVariants[EVariantType::ViewRectOffset] значение false
60 Вызывает SetupNextVariant()
63 Возвращает Super::RunTest()
```

<a id="sym-947007"></a>

## AScreenshotFunctionalTest::PrepareTest

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTest.cpp, строка 66 · function

```
void AScreenshotFunctionalTest::PrepareTest()
```

AST · строки 66–90

```
69 Вызывает UAutomationBlueprintFunctionLibrary::FinishLoadingBeforeScreenshot()
71 Вызывает Super::PrepareTest()
74 Если (bCameraCutOnScreenshotPrep)
76   Объявляет — APlayerController* PlayerController = UGameplayStatics::GetPlayerController(GetWorld(), 0);
78   Если (PlayerController && PlayerController->PlayerCameraManager)
80     Вызывает PlayerController->PlayerCameraManager->SetGameCameraCutThisFrame()
81     Если (ScreenshotCamera)
83       Вызывает ScreenshotCamera->NotifyCameraCut()
89 Вызывает UAutomationBlueprintFunctionLibrary::FinishLoadingBeforeScreenshot()
```

<a id="sym-947008"></a>

## AScreenshotFunctionalTest::RequestScreenshot

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTest.cpp, строка 92 · function

```
void AScreenshotFunctionalTest::RequestScreenshot()
```

AST · строки 92–152

```
94 Вызывает Super::RequestScreenshot()
96 Если (IsMobilePlatform(GShaderPlatformForFeatureLevel[GMaxRHIFeatureLevel]) && !GEngine->IsStereoscopic3D())
100   Объявляет — FHighResScreenshotConfig& Config = GetHighResScreenshotConfig();
101   Объявляет — FIntPoint Size = UAutomationBlueprintFunctionLibrary::GetAutomationScreenshotSize(ScreenshotOptions);
102   Если (Config.SetResolution(Size.X, Size.Y, 1.0f))
104     Объявляет — UGameViewportClient* GameViewportClient = AutomationCommon::GetAnyGameViewportClient();
105     Вызывает check(GameViewportClient)
106     Вызывает GameViewportClient->GetGameViewport()->TakeHighResScreenShot()
109 Иначе
121   Объявляет — FIntRect ViewRect = FIntRect();
123   Если (ScreenshotOptions.bAllowEmulatingSplitscreen)
125     Объявляет — static const TConsoleVariableData<int32>* CVarEmulateSplitscreenMode = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.ScreenshotTest.EmulateSplitscreenMode"));
126     Объявляет — const int32 EmulateSplitscreenMode = CVarEmulateSplitscreenMode ? CVarEmulateSplitscreenMode->GetValueOnAnyThread() : 0;
127     Объявляет — const FIntPoint Size = UAutomationBlueprintFunctionLibrary::GetAutomationScreenshotSize(ScreenshotOptions);
129     Выбор ветви — switch (EmulateSplitscreenMode)
131       Ветка 0
132         Выходит из ближайшего цикла или switch — break;
133       Ветка 1
134         Записывает в ViewRect значение FIntRect(Size.X, 0, Size.X * 2, Size.Y)
135         Выходит из ближайшего цикла или switch — break;
136       Ветка 2
137         Записывает в ViewRect значение FIntRect(0, Size.Y, Size.X, Size.Y * 2)
138         Выходит из ближайшего цикла или switch — break;
139       Ветка 3
140         Записывает в ViewRect значение FIntRect(Size, Size * 2)
141         Выходит из ближайшего цикла или switch — break;
142       Ветка default
144         Выходит из ближайшего цикла или switch — break;
147     Вызывает checkf(ViewRect.Size() == Size || ViewRect.IsEmpty(), TEXT("Screenshot view rect should either match the expected automation screenshot size, or be empty (which requests a screenshot of the entire render target)."))
150   Вызывает FScreenshotRequest::RequestScreenshot(TEXT(""), /*bInShowUI*/ false, /*bAddUniqueSuffix*/ true, /*bHdrScreenshot*/ false, ViewRect)
```

<a id="sym-947009"></a>

## AScreenshotFunctionalTest::OnScreenShotCaptured

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTest.cpp, строка 154 · function

```
void AScreenshotFunctionalTest::OnScreenShotCaptured(int32 InSizeX,int32 InSizeY,const TArray<FColor> & InImageData)
```

AST · строки 154–207

```
156 Объявляет — UGameViewportClient* GameViewportClient = AutomationCommon::GetAnyGameViewportClient();
157 Вызывает check(GameViewportClient)
159 Вызывает GameViewportClient->OnScreenshotCaptured().RemoveAll(this)
161 Ветка препроцессора — #if WITH_AUTOMATION_TESTS
162   Если (!IsRunning())
165     Завершает вызов без значения
168   Объявляет — const FString Context = AutomationCommon::GetWorldContext(GetWorld());
170   Объявляет — TArray<uint8> CapturedFrameTrace = AutomationCommon::CaptureFrameTrace(Context, TestLabel);
172   Объявляет — FAutomationScreenshotData Data = UAutomationBlueprintFunctionLibrary::BuildScreenshotData(Context, TestLabel, InSizeX, InSizeY);
175   Записывает в Data.bHasComparisonRules значение true
176   Записывает в Data.ToleranceRed значение ScreenshotOptions.ToleranceAmount.Red
177   Записывает в Data.ToleranceGreen значение ScreenshotOptions.ToleranceAmount.Green
178   Записывает в Data.ToleranceBlue значение ScreenshotOptions.ToleranceAmount.Blue
179   Записывает в Data.ToleranceAlpha значение ScreenshotOptions.ToleranceAmount.Alpha
180   Записывает в Data.ToleranceMinBrightness значение ScreenshotOptions.ToleranceAmount.MinBrightness
181   Записывает в Data.ToleranceMaxBrightness значение ScreenshotOptions.ToleranceAmount.MaxBrightness
182   Записывает в Data.bIgnoreAntiAliasing значение ScreenshotOptions.bIgnoreAntiAliasing
183   Записывает в Data.bIgnoreColors значение ScreenshotOptions.bIgnoreColors
184   Записывает в Data.MaximumLocalError значение ScreenshotOptions.MaximumLocalError
185   Записывает в Data.MaximumGlobalError значение ScreenshotOptions.MaximumGlobalError
188   Записывает в Data.Notes значение Notes
191   Записывает в Data.VariantName значение CurrentVariantName
192   Если (VariantRestoreCommand)
194     Вызывает GEngine->Exec(nullptr, VariantRestoreCommand)
195     Записывает в VariantRestoreCommand значение nullptr
198   Если (GIsAutomationTesting)
200     Вызывает FAutomationTestFramework::Get().OnScreenshotCompared.AddUObject(this, &AScreenshotFunctionalTest::OnComparisonComplete)
203   Вызывает FAutomationTestFramework::Get().OnScreenshotAndTraceCaptured().ExecuteIfBound(InImageData, CapturedFrameTrace, Data)
205   Вызывает UE_LOGF(LogScreenshotFunctionalTest, Log, "Screenshot captured as %ls", *Data.ScreenshotPath)
```

<a id="sym-947010"></a>

## AScreenshotFunctionalTest::OnScreenshotTakenAndCompared

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTest.cpp, строка 209 · function

```
void AScreenshotFunctionalTest::OnScreenshotTakenAndCompared()
```

AST · строки 209–225

```
211 Объявляет — FAutomationTestBase* CurrentTest = FAutomationTestFramework::Get().GetCurrentTest();
212 Объявляет — bool bSkipRemainingVariants = FAutomationTestFramework::Get().NeedUseLightweightStereoTestVariants() && (!CurrentTest || CurrentTest->HasAnyErrors());
215 Если (!bSkipRemainingVariants && SetupNextVariant())
217   Вызывает ReprepareTest()
221 Иначе
223   Вызывает Super::OnScreenshotTakenAndCompared()
```

<a id="sym-947011"></a>

## AScreenshotFunctionalTest::SetupNextVariant

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTest.cpp, строка 227 · function

```
bool AScreenshotFunctionalTest::SetupNextVariant()
```

AST · строки 227–243

```
230 Объявляет — int32 Index = RequestedVariants.Find(true);
232 Если (Index == INDEX_NONE)
234   Возвращает false
236 Иначе
239   Записывает в RequestedVariants[Index] значение false
240   Вызывает SetupVariant(static_cast<EVariantType>(Index))
241   Возвращает true
```

<a id="sym-947012"></a>

## AScreenshotFunctionalTest::SetupVariant

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTest.cpp, строка 245 · function

```
void AScreenshotFunctionalTest::SetupVariant(EVariantType VariantType)
```

AST · строки 245–268

```
248 Объявляет — static const TArray<FVariantInfo> VariantInfoArray = { FVariantInfo{ TEXT(""), nullptr, nullptr }, // Baseline FVariantInfo{ TEXT("ViewRectOffset"), TEXT("r.Test.ViewRectOffset 5"), TEXT("r.Test.ViewRectOffset 0") } // ViewRectOffset };
254 Объявляет — const FVariantInfo* VariantInfo = &VariantInfoArray[VariantType];
257 Если (VariantInfo->SetupCommand)
259   Вызывает GEngine->Exec(nullptr, VariantInfo->SetupCommand)
263 Записывает в CurrentVariantName значение VariantInfo->Name
264 Если (VariantInfo->RestoreCommand)
266   Записывает в VariantRestoreCommand значение VariantInfo->RestoreCommand
```

<a id="sym-947013"></a>

## AScreenshotFunctionalTest::ReprepareTest

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTest.cpp, строка 270 · function

```
void AScreenshotFunctionalTest::ReprepareTest()
```

AST · строки 270–284

```
273 Вызывает OnTestFinished.Broadcast()
275 Вызывает RestoreViewSettings()
279 Записывает в VariantFrame значение GFrameNumber
280 Записывает в VariantTime значение (float)GetWorld()->GetTimeSeconds()
281 Записывает в bVariantQueued значение true
283 Вызывает PrepareTest()
```

<a id="sym-947014"></a>

## AScreenshotFunctionalTest::IsReady_Implementation

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTest.cpp, строка 288 · function

```
bool AScreenshotFunctionalTest::IsReady_Implementation()
```

AST · строки 288–303

```
290 Если (bVariantQueued)
292   Если ((GetWorld()->GetTimeSeconds() - VariantTime) > ScreenshotOptions.Delay)
294     Возвращает int32(GFrameNumber - VariantFrame) > ScreenshotOptions.FrameDelay
297   Возвращает false
299 Иначе
301   Возвращает Super::IsReady_Implementation()
```

<a id="sym-947015"></a>

## AScreenshotFunctionalTest::Tick

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTest.cpp, строка 305 · function

```
void AScreenshotFunctionalTest::Tick(float DeltaSeconds)
```

AST · строки 305–326

```
308 Если (bVariantQueued)
310   Если (IsReady())
312     Записывает в bVariantQueued значение false
313     Вызывает StartTest()
317 Иначе
319   Если (PreparationTimeLimit > 0.f && TotalTime > PreparationTimeLimit)
321     Вызывает OnTimeout()
325 Вызывает Super::Tick(DeltaSeconds)
```

<a id="sym-947016"></a>

## AScreenshotFunctionalTestBase::AScreenshotFunctionalTestBase

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTestBase.cpp, строка 46 · function

```
AScreenshotFunctionalTestBase::AScreenshotFunctionalTestBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 46–60

```
47 Инициализирует — : AFunctionalTest(ObjectInitializer) , ScreenshotOptions(EComparisonTolerance::Low) , bNeedsViewSettingsRestore(false) , bNeedsViewportRestore(false) , bScreenshotCompleted(false)
53 Записывает в ScreenshotCamera значение CreateDefaultSubobject<UCameraComponent>(TEXT("Camera"))
54 Вызывает ScreenshotCamera->SetupAttachment(RootComponent)
55 Записывает в ScreenshotCamera->bLockToHmd значение false
57 Ветка препроцессора — #if WITH_AUTOMATION_TESTS
58   Записывает в ScreenshotEnvSetup значение MakeShareable(new FAutomationTestScreenshotEnvSetup())
```

<a id="sym-947017"></a>

## AScreenshotFunctionalTestBase::PrepareTest

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTestBase.cpp, строка 62 · function

```
void AScreenshotFunctionalTestBase::PrepareTest()
```

AST · строки 62–87

```
64 Вызывает Super::PrepareTest()
66 Объявляет — UGameViewportClient* GameViewportClient = AutomationCommon::GetAnyGameViewportClient();
67 Вызывает check(GameViewportClient)
69 Объявляет — APlayerController* PlayerController = UGameplayStatics::GetPlayerController(GameViewportClient->GetWorld(), 0);
70 Если (PlayerController)
73   Записывает в PlayerController->bAutoManageActiveCameraTarget значение false
74   Вызывает PlayerController->SetViewTarget(this, FViewTargetTransitionParams())
76   Если (ScreenshotOptions.bAllowEmulatingSplitscreen)
78     Объявляет — const int32 EmulateSplitscreenMode = CVarEmulateSplitscreenMode.GetValueOnAnyThread();
79     Если (EmulateSplitscreenMode >= 1 && EmulateSplitscreenMode <= 3)
81       Записывает в PlayerController->GetLocalPlayer()->bEmulateSplitscreen значение true
86 Вызывает PrepareForScreenshot()
```

<a id="sym-947018"></a>

## AScreenshotFunctionalTestBase::IsReady_Implementation

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTestBase.cpp, строка 89 · function

```
bool AScreenshotFunctionalTestBase::IsReady_Implementation()
```

AST · строки 89–97

```
91 Если ((GetWorld()->GetTimeSeconds() - RunTime) > ScreenshotOptions.Delay)
93   Возвращает int32(GFrameNumber - RunFrame) > ScreenshotOptions.FrameDelay
96 Возвращает false
```

<a id="sym-947019"></a>

## AScreenshotFunctionalTestBase::StartTest

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTestBase.cpp, строка 99 · function

```
void AScreenshotFunctionalTestBase::StartTest()
```

AST · строки 99–106

```
101 Вызывает Super::StartTest()
103 Вызывает FAutomationTestFramework::Get().OnScreenshotTakenAndCompared.AddUObject(this, &AScreenshotFunctionalTestBase::OnScreenshotTakenAndCompared)
105 Вызывает RequestScreenshot()
```

<a id="sym-947020"></a>

## AScreenshotFunctionalTestBase::OnScreenshotTakenAndCompared

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTestBase.cpp, строка 108 · function

```
void AScreenshotFunctionalTestBase::OnScreenshotTakenAndCompared()
```

AST · строки 108–113

```
110 Записывает в bScreenshotCompleted значение true
112 Вызывает FinishTest(EFunctionalTestResult::Succeeded, TEXT(""))
```

<a id="sym-947021"></a>

## AScreenshotFunctionalTestBase::FinishTest

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTestBase.cpp, строка 115 · function

```
void AScreenshotFunctionalTestBase::FinishTest(EFunctionalTestResult TestResult,const FString & Message)
```

AST · строки 115–131

```
117 Если (!IsReady() || bScreenshotCompleted)
119   Вызывает RestoreViewSettings()
121   Вызывает FAutomationTestFramework::Get().OnScreenshotTakenAndCompared.RemoveAll(this)
123   Вызывает Super::FinishTest(TestResult, Message)
125 Иначе
125   Если (TestResult == EFunctionalTestResult::Error || TestResult == EFunctionalTestResult::Failed || TestResult == EFunctionalTestResult::Invalid)
129     Вызывает AddError(Message)
```

<a id="sym-947022"></a>

## AScreenshotFunctionalTestBase::PrepareForScreenshot

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTestBase.cpp, строка 133 · function

```
void AScreenshotFunctionalTestBase::PrepareForScreenshot()
```

AST · строки 133–219

```
135 Объявляет — UGameViewportClient* GameViewportClient = AutomationCommon::GetAnyGameViewportClient();
136 Вызывает check(GameViewportClient)
137 Вызывает check(IsInGameThread())
138 Вызывает check(!bNeedsViewSettingsRestore && !bNeedsViewportRestore)
140 Записывает в bScreenshotCompleted значение false
142 Ветка препроцессора — #if WITH_AUTOMATION_TESTS
143   Объявляет — bool bApplyScreenshotSettings = true;
144   Объявляет — FSceneViewport* GameViewport = GameViewportClient->GetGameViewport();
146   Ветка препроцессора — #if WITH_EDITOR_AUTOMATION_TESTS
148     Объявляет — UWorld* World = GameViewportClient->GetWorld();
149     Объявляет — UEditorEngine* EditorEngine = Cast<UEditorEngine>(GEngine);
151     Объявляет — const bool bIsPIEViewport = GameViewport->IsPlayInEditorViewport();
152     Объявляет — const bool bIsNewViewport = World && EditorEngine && EditorEngine->WorldIsPIEInNewViewport(World);
154     Записывает в bApplyScreenshotSettings значение !bIsPIEViewport || bIsNewViewport
157   Если (bApplyScreenshotSettings)
159     Вызывает ScreenshotEnvSetup->Setup(GameViewportClient->GetWorld(), ScreenshotOptions)
160     Вызывает FlushRenderingCommands()
161     Записывает в bNeedsViewSettingsRestore значение true
165     Если (!FPlatformProperties::HasFixedResolution())
167       Записывает в ViewportRestoreSize значение GameViewport->GetSize()
168       Объявляет — FIntPoint ScreenshotViewportSize = UAutomationBlueprintFunctionLibrary::GetAutomationScreenshotSize(ScreenshotOptions);
170       Если (ScreenshotOptions.bAllowEmulatingSplitscreen)
172         Объявляет — const int32 EmulateSplitscreenMode = CVarEmulateSplitscreenMode->GetInt();
174         Если (EmulateSplitscreenMode >= 1 && EmulateSplitscreenMode <= 3)
176           Объявляет — FIntPoint QuantizedScreenshotViewportSize;
177           Вызывает QuantizeSceneBufferSize(ScreenshotViewportSize, QuantizedScreenshotViewportSize)
179           Если (ScreenshotViewportSize != QuantizedScreenshotViewportSize)
181             Вызывает UE_LOGF(LogScreenshotFunctionalTest, Warning, "Screenshot size %ls does not match quantized screenshot size %ls, emulated splitscreen rendering may behave incorrectly.", *ScreenshotViewportSize.ToString(), *QuantizedScreenshotViewportSize.ToString())
186         Выбор ветви — switch (EmulateSplitscreenMode)
188           Ветка 0
189             Выходит из ближайшего цикла или switch — break;
190           Ветка 1
191             Обновляет ScreenshotViewportSize.X операцией *= с 2
192             Выходит из ближайшего цикла или switch — break;
193           Ветка 2
194             Обновляет ScreenshotViewportSize.Y операцией *= с 2
195             Выходит из ближайшего цикла или switch — break;
196           Ветка 3
197             Обновляет ScreenshotViewportSize операцией *= с 2
198             Выходит из ближайшего цикла или switch — break;
199           Ветка default
200             Вызывает ensureMsgf(false, TEXT("Selected r.ScreenshotTest.EmulateSplitscreenMode of %d is invalid. Defaulting to 0 (off)."), EmulateSplitscreenMode)
201             Выходит из ближайшего цикла или switch — break;
205       Вызывает GameViewport->SetViewportSize(ScreenshotViewportSize.X, ScreenshotViewportSize.Y)
206       Записывает в bNeedsViewportRestore значение true
210   Ветка препроцессора — #if WITH_DUMPGPU
212     Если (GDumpGPUDumpOnScreenshotTest.GetValueOnGameThread() != 0)
214       Вызывает FlushRenderingCommands()
215       Вызывает UKismetSystemLibrary::ExecuteConsoleCommand(GameViewportClient->GetWorld(), TEXT("r.ResetRenderTargetsExtent"), nullptr)
```

<a id="sym-947023"></a>

## AScreenshotFunctionalTestBase::OnScreenShotCaptured

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTestBase.cpp, строка 221 · function

```
void AScreenshotFunctionalTestBase::OnScreenShotCaptured(int32 InSizeX,int32 InSizeY,const TArray<FColor> & InImageData)
```

AST · строки 221–266

```
223 Объявляет — UGameViewportClient* GameViewportClient = AutomationCommon::GetAnyGameViewportClient();
224 Вызывает check(GameViewportClient)
226 Вызывает GameViewportClient->OnScreenshotCaptured().RemoveAll(this)
228 Ветка препроцессора — #if WITH_AUTOMATION_TESTS
229   Если (!IsRunning())
232     Завершает вызов без значения
235   Объявляет — const FString Context = AutomationCommon::GetWorldContext(GetWorld());
237   Объявляет — TArray<uint8> CapturedFrameTrace = AutomationCommon::CaptureFrameTrace(Context, TestLabel);
239   Объявляет — FAutomationScreenshotData Data = UAutomationBlueprintFunctionLibrary::BuildScreenshotData(Context, TestLabel, InSizeX, InSizeY);
242   Записывает в Data.bHasComparisonRules значение true
243   Записывает в Data.ToleranceRed значение ScreenshotOptions.ToleranceAmount.Red
244   Записывает в Data.ToleranceGreen значение ScreenshotOptions.ToleranceAmount.Green
245   Записывает в Data.ToleranceBlue значение ScreenshotOptions.ToleranceAmount.Blue
246   Записывает в Data.ToleranceAlpha значение ScreenshotOptions.ToleranceAmount.Alpha
247   Записывает в Data.ToleranceMinBrightness значение ScreenshotOptions.ToleranceAmount.MinBrightness
248   Записывает в Data.ToleranceMaxBrightness значение ScreenshotOptions.ToleranceAmount.MaxBrightness
249   Записывает в Data.bIgnoreAntiAliasing значение ScreenshotOptions.bIgnoreAntiAliasing
250   Записывает в Data.bIgnoreColors значение ScreenshotOptions.bIgnoreColors
251   Записывает в Data.MaximumLocalError значение ScreenshotOptions.MaximumLocalError
252   Записывает в Data.MaximumGlobalError значение ScreenshotOptions.MaximumGlobalError
255   Записывает в Data.Notes значение Notes
257   Если (GIsAutomationTesting)
259     Вызывает FAutomationTestFramework::Get().OnScreenshotCompared.AddUObject(this, &AScreenshotFunctionalTestBase::OnComparisonComplete)
262   Вызывает FAutomationTestFramework::Get().OnScreenshotAndTraceCaptured().ExecuteIfBound(InImageData, CapturedFrameTrace, Data)
264   Вызывает UE_LOGF(LogScreenshotFunctionalTest, Log, "Screenshot captured as %ls", *Data.ScreenshotPath)
```

<a id="sym-947024"></a>

## AScreenshotFunctionalTestBase::RequestScreenshot

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTestBase.cpp, строка 268 · function

```
void AScreenshotFunctionalTestBase::RequestScreenshot()
```

AST · строки 268–285

```
270 Вызывает check(IsInGameThread())
271 Объявляет — UGameViewportClient* GameViewportClient = AutomationCommon::GetAnyGameViewportClient();
272 Вызывает check(GameViewportClient)
275 Вызывает FlushRenderingCommands()
277 Вызывает GameViewportClient->OnScreenshotCaptured().AddUObject(this, &AScreenshotFunctionalTestBase::OnScreenShotCaptured)
279 Ветка препроцессора — #if WITH_AUTOMATION_TESTS && WITH_DUMPGPU
280   Если (GDumpGPUDumpOnScreenshotTest.GetValueOnGameThread() != 0)
282     Вызывает FRDGBuilder::BeginResourceDump(TEXT(""), TEXT("ScreenshotTest"))
```

<a id="sym-947025"></a>

## AScreenshotFunctionalTestBase::OnComparisonComplete

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTestBase.cpp, строка 287 · function

```
void AScreenshotFunctionalTestBase::OnComparisonComplete(const FAutomationScreenshotCompareResults & CompareResults)
```

AST · строки 287–302

```
289 Вызывает FAutomationTestFramework::Get().OnScreenshotCompared.RemoveAll(this)
291 Если (!bIsRunning)
293   Завершает вызов без значения
296 Если (FAutomationTestBase* CurrentTest = FAutomationTestFramework::Get().GetCurrentTest())
298   Вызывает CurrentTest->AddEvent(CompareResults.ToAutomationEvent())
301 Вызывает FAutomationTestFramework::Get().NotifyScreenshotTakenAndCompared()
```

<a id="sym-947026"></a>

## AScreenshotFunctionalTestBase::RestoreViewSettings

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTestBase.cpp, строка 304 · function

```
void AScreenshotFunctionalTestBase::RestoreViewSettings()
```

AST · строки 304–325

```
306 Объявляет — UGameViewportClient* GameViewportClient = AutomationCommon::GetAnyGameViewportClient();
307 Вызывает check(GameViewportClient && GameViewportClient->GetGameViewport())
308 Вызывает check(IsInGameThread())
310 Ветка препроцессора — #if WITH_AUTOMATION_TESTS
311   Если (bNeedsViewSettingsRestore)
313     Вызывает ScreenshotEnvSetup->Restore()
316   Если (!FPlatformProperties::HasFixedResolution() && bNeedsViewportRestore)
318     Объявляет — FSceneViewport* GameViewport = GameViewportClient->GetGameViewport();
319     Вызывает GameViewport->SetViewportSize(ViewportRestoreSize.X, ViewportRestoreSize.Y)
323 Записывает в bNeedsViewSettingsRestore значение false
324 Записывает в bNeedsViewportRestore значение false
```

<a id="sym-947027"></a>

## AScreenshotFunctionalTestBase::OnTimeout

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTestBase.cpp, строка 327 · function

```
void AScreenshotFunctionalTestBase::OnTimeout()
```

AST · строки 327–333

```
330 Записывает в bScreenshotCompleted значение true
332 Вызывает Super::OnTimeout()
```

<a id="sym-947028"></a>

## AScreenshotFunctionalTestBase::CanEditChange

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTestBase.cpp, строка 337 · function

```
bool AScreenshotFunctionalTestBase::CanEditChange(const FProperty * InProperty) const
```

AST · строки 337–356

```
339 Объявляет — bool bIsEditable = Super::CanEditChange(InProperty);
340 Если (bIsEditable && InProperty)
342   Объявляет — const FName PropertyName = InProperty->GetFName();
344   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAutomationScreenshotOptions, ToleranceAmount))
346     Записывает в bIsEditable значение ScreenshotOptions.Tolerance == EComparisonTolerance::Custom
348   Иначе
348     Если (PropertyName == TEXT("ObservationPoint"))
351       Записывает в bIsEditable значение false
355 Возвращает bIsEditable
```

<a id="sym-947029"></a>

## AScreenshotFunctionalTestBase::PostEditChangeProperty

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTestBase.cpp, строка 358 · function

```
void AScreenshotFunctionalTestBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 358–371

```
360 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
362 Если (PropertyChangedEvent.Property)
364   Объявляет — const FName PropertyName = PropertyChangedEvent.Property->GetFName();
366   Если (PropertyName == GET_MEMBER_NAME_CHECKED(FAutomationScreenshotOptions, Tolerance))
368     Вызывает ScreenshotOptions.SetToleranceAmounts(ScreenshotOptions.Tolerance)
```

<a id="sym-947030"></a>

## AScreenshotFunctionalTestBase::Serialize

Source/Developer/FunctionalTesting/Private/ScreenshotFunctionalTestBase.cpp, строка 375 · function

```
void AScreenshotFunctionalTestBase::Serialize(FArchive & Ar)
```

AST · строки 375–385

```
377 Вызывает Super::Serialize(Ar)
379 Вызывает Ar.UsingCustomVersion(FAutomationObjectVersion::GUID)
381 Если (Ar.CustomVer(FAutomationObjectVersion::GUID) < FAutomationObjectVersion::DefaultToScreenshotCameraCutAndFixedTonemapping)
383   Записывает в ScreenshotOptions.bDisableTonemapping значение true
```

<a id="sym-947031"></a>

## FTakeScreenshotAfterTimeLatentAction::FTakeScreenshotAfterTimeLatentAction

Source/Developer/FunctionalTesting/Private/TakeScreenshotAfterTimeLatentAction.cpp, строка 10 · function

```
FTakeScreenshotAfterTimeLatentAction::FTakeScreenshotAfterTimeLatentAction(const FLatentActionInfo & LatentInfo,const FString & InScreenshotName,const FString & InNotes,FAutomationScreenshotOptions InOptions)
```

AST · строки 10–23

```
11 Инициализирует — : ExecutionFunction(LatentInfo.ExecutionFunction) , OutputLink(LatentInfo.Linkage) , CallbackTarget(LatentInfo.CallbackTarget) , ScreenshotName(InScreenshotName) , Notes(InNotes) , SecondsRemaining(InOptions.Delay) , FinishedLoading(false) , IssuedScreenshotCapture(false) , TakenScreenshot(false) , Options(InOptions)
21 Пустое тело функции.
```

<a id="sym-947032"></a>

## FTakeScreenshotAfterTimeLatentAction::~FTakeScreenshotAfterTimeLatentAction

Source/Developer/FunctionalTesting/Private/TakeScreenshotAfterTimeLatentAction.cpp, строка 25 · function

```
FTakeScreenshotAfterTimeLatentAction::~FTakeScreenshotAfterTimeLatentAction()
```

AST · строки 25–28

```
27 Вызывает FAutomationTestFramework::Get().OnScreenshotTakenAndCompared.RemoveAll(this)
```

<a id="sym-947033"></a>

## FTakeScreenshotAfterTimeLatentAction::OnScreenshotTakenAndCompared

Source/Developer/FunctionalTesting/Private/TakeScreenshotAfterTimeLatentAction.cpp, строка 30 · function

```
void FTakeScreenshotAfterTimeLatentAction::OnScreenshotTakenAndCompared()
```

Выполняет присваивание TakenScreenshot из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в TakenScreenshot значение true
```

<a id="sym-947034"></a>

## FTakeScreenshotAfterTimeLatentAction::UpdateOperation

Source/Developer/FunctionalTesting/Private/TakeScreenshotAfterTimeLatentAction.cpp, строка 35 · function

```
void FTakeScreenshotAfterTimeLatentAction::UpdateOperation(FLatentResponse & Response)
```

AST · строки 35–72

```
37 Если (!FinishedLoading)
39   Вызывает UAutomationBlueprintFunctionLibrary::FinishLoadingBeforeScreenshot()
40   Записывает в FinishedLoading значение true
43 Если ( !TakenScreenshot )
45   Если ( !IssuedScreenshotCapture )
47     Вызывает UAutomationBlueprintFunctionLibrary::FinishLoadingBeforeScreenshot()
49     Обновляет SecondsRemaining операцией -= с Response.ElapsedTime()
50     Если ( SecondsRemaining <= 0.0f )
52       Объявляет — UObject* Caller = CallbackTarget.IsValid() ? CallbackTarget.Get() : nullptr;
53       Вызывает FAutomationTestFramework::Get().OnScreenshotTakenAndCompared.AddRaw(this, &FTakeScreenshotAfterTimeLatentAction::OnScreenshotTakenAndCompared)
55       Если ( UAutomationBlueprintFunctionLibrary::TakeAutomationScreenshotInternal(Caller, ScreenshotName, Notes, Options) )
57         Записывает в IssuedScreenshotCapture значение true
59       Иначе
62         Записывает в TakenScreenshot значение true
67 Иначе
69   Вызывает FAutomationTestFramework::Get().OnScreenshotTakenAndCompared.RemoveAll(this)
70   Вызывает Response.FinishAndTriggerIf(true, ExecutionFunction, OutputLink, CallbackTarget)
```

<a id="sym-947035"></a>

## FTakeScreenshotAfterTimeLatentAction::GetDescription

Source/Developer/FunctionalTesting/Private/TakeScreenshotAfterTimeLatentAction.cpp, строка 75 · function

```
FString FTakeScreenshotAfterTimeLatentAction::GetDescription() const
```

AST · строки 75–78

```
77 Возвращает FString::Printf(TEXT("Take screenshot named %s after %f seconds"), *ScreenshotName, SecondsRemaining)
```

<a id="sym-947036"></a>

## FWaitForScreenshotComparisonLatentAction::FWaitForScreenshotComparisonLatentAction

Source/Developer/FunctionalTesting/Private/TakeScreenshotAfterTimeLatentAction.cpp, строка 86 · function

```
FWaitForScreenshotComparisonLatentAction::FWaitForScreenshotComparisonLatentAction(const FLatentActionInfo & LatentInfo)
```

AST · строки 86–93

```
87 Инициализирует — : ExecutionFunction(LatentInfo.ExecutionFunction) , OutputLink(LatentInfo.Linkage) , CallbackTarget(LatentInfo.CallbackTarget) , TakenScreenshot(false)
92 Вызывает FAutomationTestFramework::Get().OnScreenshotTakenAndCompared.AddRaw(this, &FWaitForScreenshotComparisonLatentAction::OnScreenshotTakenAndCompared)
```

<a id="sym-947037"></a>

## FWaitForScreenshotComparisonLatentAction::~FWaitForScreenshotComparisonLatentAction

Source/Developer/FunctionalTesting/Private/TakeScreenshotAfterTimeLatentAction.cpp, строка 95 · function

```
FWaitForScreenshotComparisonLatentAction::~FWaitForScreenshotComparisonLatentAction()
```

AST · строки 95–98

```
97 Вызывает FAutomationTestFramework::Get().OnScreenshotTakenAndCompared.RemoveAll(this)
```

<a id="sym-947038"></a>

## FWaitForScreenshotComparisonLatentAction::OnScreenshotTakenAndCompared

Source/Developer/FunctionalTesting/Private/TakeScreenshotAfterTimeLatentAction.cpp, строка 100 · function

```
void FWaitForScreenshotComparisonLatentAction::OnScreenshotTakenAndCompared()
```

Выполняет присваивание TakenScreenshot из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 100–103

```
102 Записывает в TakenScreenshot значение true
```

<a id="sym-947039"></a>

## FWaitForScreenshotComparisonLatentAction::UpdateOperation

Source/Developer/FunctionalTesting/Private/TakeScreenshotAfterTimeLatentAction.cpp, строка 105 · function

```
void FWaitForScreenshotComparisonLatentAction::UpdateOperation(FLatentResponse & Response)
```

AST · строки 105–112

```
107 Если ( TakenScreenshot )
109   Вызывает FAutomationTestFramework::Get().OnScreenshotTakenAndCompared.RemoveAll(this)
110   Вызывает Response.FinishAndTriggerIf(true, ExecutionFunction, OutputLink, CallbackTarget)
```

<a id="sym-947040"></a>

## FWaitForScreenshotComparisonLatentAction::GetDescription

Source/Developer/FunctionalTesting/Private/TakeScreenshotAfterTimeLatentAction.cpp, строка 115 · function

```
FString FWaitForScreenshotComparisonLatentAction::GetDescription() const
```

AST · строки 115–118

```
117 Возвращает FString(TEXT(""))
```

<a id="sym-947041"></a>

## UTestPhaseComponent::UTestPhaseComponent

Source/Developer/FunctionalTesting/Private/TestPhaseComponent.cpp, строка 7 · function

```
UTestPhaseComponent::UTestPhaseComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-947042"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/FunctionalTesting/Private/Tests/ClientFuncTestPerforming.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFunctionalTesting,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-947043"></a>

## FClientFunctionalTestingMapsBase::FClientFunctionalTestingMapsBase

Source/Developer/FunctionalTesting/Private/Tests/ClientFuncTestPerforming.cpp, строка 30 · function

```
FClientFunctionalTestingMapsBase::FClientFunctionalTestingMapsBase(const FString & InName,const bool bInComplexTask)
```

AST · строки 30–33

```
31 Инициализирует — : FFunctionalTestBase(InName, bInComplexTask)
32 Пустое тело функции.
```

<a id="sym-947044"></a>

## FClientFunctionalTestingMapsBase::ParseTestMapInfo

Source/Developer/FunctionalTesting/Private/Tests/ClientFuncTestPerforming.cpp, строка 38 · function

```
void FClientFunctionalTestingMapsBase::ParseTestMapInfo(const FString & Parameters,FString & MapObjectPath,FString & MapPackageName,FString & MapTestName)
```

AST · строки 38–46

```
40 Объявляет — TArray<FString> ParamArray;
41 Вызывает Parameters.ParseIntoArray(ParamArray, TEXT(";"), true)
43 Записывает в MapObjectPath значение ParamArray[0]
44 Записывает в MapPackageName значение ParamArray[1]
45 Записывает в MapTestName значение (ParamArray.Num() > 2) ? ParamArray[2] : TEXT("")
```

<a id="sym-947045"></a>

## FClientFunctionalTestingMapsBase::GetAnyGameWorld

Source/Developer/FunctionalTesting/Private/Tests/ClientFuncTestPerforming.cpp, строка 50 · function

```
UWorld * FClientFunctionalTestingMapsBase::GetAnyGameWorld()
```

AST · строки 50–64

```
52 Объявляет — UWorld* TestWorld = nullptr;
53 Объявляет — const TIndirectArray<FWorldContext>& WorldContexts = GEngine->GetWorldContexts();
54 Перебор — for (const FWorldContext& Context : WorldContexts)
56   Если (((Context.WorldType == EWorldType::PIE) || (Context.WorldType == EWorldType::Game)) && (Context.World() != NULL))
58     Записывает в TestWorld значение Context.World()
59     Выходит из ближайшего цикла или switch — break;
63 Возвращает TestWorld
```

<a id="sym-947046"></a>

## FClientFunctionalTestingMapsBase::GetTestOpenCommand

Source/Developer/FunctionalTesting/Private/Tests/ClientFuncTestPerforming.cpp, строка 66 · function

```
FString FClientFunctionalTestingMapsBase::GetTestOpenCommand(const FString & Parameters) const
```

AST · строки 66–72

```
68 Объявляет — FString MapObjectPath, MapPackageName, MapTestName;
69 Вызывает ParseTestMapInfo(Parameters, MapObjectPath, MapPackageName, MapTestName)
71 Возвращает FString::Printf(TEXT("Automate.OpenMapAndFocusActor %s %s"), *MapObjectPath, *MapTestName)
```

<a id="sym-947047"></a>

## FClientFunctionalTestingMapsBase::GetTestAssetPath

Source/Developer/FunctionalTesting/Private/Tests/ClientFuncTestPerforming.cpp, строка 74 · function

```
FString FClientFunctionalTestingMapsBase::GetTestAssetPath(const FString & Parameters) const
```

AST · строки 74–80

```
76 Объявляет — FString MapObjectPath, MapPackageName, MapTestName;
77 Вызывает ParseTestMapInfo(Parameters, MapObjectPath, MapPackageName, MapTestName)
79 Возвращает MapObjectPath
```

<a id="sym-947048"></a>

## FClientFunctionalTestingMapsBase::GetTests

Source/Developer/FunctionalTesting/Private/Tests/ClientFuncTestPerforming.cpp, строка 85 · function

```
void FClientFunctionalTestingMapsBase::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 85–102

```
87 Объявляет — bool bEditorOnlyTests = !(GetTestFlags() & EAutomationTestFlags::ClientContext);
88 Объявляет — TArray<FString> MapAssetsUnused;
89 Объявляет — TArray<FFunctionalTestInfo> AllTestInfo;
90 Вызывает IFunctionalTestingModule::Get().GetMapTests(bEditorOnlyTests, AllTestInfo, MapAssetsUnused)
91 Объявляет — FAutomationTestFramework& Framework = FAutomationTestFramework::Get();
92 Перебор — for (const FFunctionalTestInfo& TestInfo : AllTestInfo)
94   Вызывает OutBeautifiedNames.Add(TestInfo.BeautifiedName)
95   Вызывает OutTestCommands.Add(TestInfo.TestCommand)
96   Если (!TestInfo.TestTags.IsEmpty())
99     Вызывает Framework.RegisterComplexAutomationTestTags(this, TestInfo.BeautifiedName, TestInfo.TestTags)
```

<a id="sym-947049"></a>

## FClientFunctionalTestingMapsBase::RunTest

Source/Developer/FunctionalTesting/Private/Tests/ClientFuncTestPerforming.cpp, строка 110 · function

```
bool FClientFunctionalTestingMapsBase::RunTest(const FString & Parameters)
```

AST · строки 110–154

```
112 Объявляет — FString MapObjectPath, MapPackageName, MapTestName;
113 Вызывает ParseTestMapInfo(Parameters, MapObjectPath, MapPackageName, MapTestName)
115 Объявляет — bool bCanProceed = false;
117 Вызывает IFunctionalTestingModule::Get().MarkPendingActivation()
120 Вызывает SetLogErrorAndWarningHandlingToDefault()
122 Объявляет — UWorld* TestWorld = GetAnyGameWorld();
123 Если (TestWorld && TestWorld->GetMapName() == MapPackageName)
126   Записывает в bCanProceed значение true
128 Иначе
130   Записывает в bCanProceed значение AutomationOpenMap(MapPackageName)
133 Если (bCanProceed)
135   Если (MapTestName.IsEmpty())
137     Вызывает ADD_LATENT_AUTOMATION_COMMAND(FStartFTestsOnMap())
139   Иначе
141     Вызывает ADD_LATENT_AUTOMATION_COMMAND(FStartFTestOnMap(MapTestName))
144   Возвращает true
152 Вызывает UE_LOGF(LogFunctionalTest, Error, "Failed to start the %ls map (possibly due to BP compilation issues)", *MapPackageName)
153 Возвращает false
```

<a id="sym-947050"></a>

## FClientFunctionalTestingMapsRuntime::GetTests

Source/Developer/FunctionalTesting/Private/Tests/ClientFuncTestPerforming.cpp, строка 161 · function

```
IMPLEMENT_CUSTOM_COMPLEX_AUTOMATION_TEST (FClientFunctionalTestingMapsRuntime,FClientFunctionalTestingMapsBase,"Project.Functional Tests",(EAutomationTestFlags::ClientContext|EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProductFilter))void FClientFunctionalTestingMapsRuntime::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

Передаёт управление FClientFunctionalTestingMapsBase::GetTests с аргументами OutBeautifiedNames, OutTestCommands. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает FClientFunctionalTestingMapsBase::GetTests(OutBeautifiedNames, OutTestCommands)
```

<a id="sym-947051"></a>

## FClientFunctionalTestingMapsRuntime::RunTest

Source/Developer/FunctionalTesting/Private/Tests/ClientFuncTestPerforming.cpp, строка 166 · function

```
bool FClientFunctionalTestingMapsRuntime::RunTest(const FString & Parameters)
```

Возвращает результат FClientFunctionalTestingMapsBase::RunTest с аргументами Parameters. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает FClientFunctionalTestingMapsBase::RunTest(Parameters)
```

<a id="sym-947052"></a>

## FClientFunctionalTestingMapsEditor::GetTests

Source/Developer/FunctionalTesting/Private/Tests/ClientFuncTestPerforming.cpp, строка 174 · function

```
IMPLEMENT_CUSTOM_COMPLEX_AUTOMATION_TEST (FClientFunctionalTestingMapsEditor,FClientFunctionalTestingMapsBase,"Project.Functional Tests",(EAutomationTestFlags::EditorContext|EAutomationTestFlags::ProductFilter))void FClientFunctionalTestingMapsEditor::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

Передаёт управление FClientFunctionalTestingMapsBase::GetTests с аргументами OutBeautifiedNames, OutTestCommands. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает FClientFunctionalTestingMapsBase::GetTests(OutBeautifiedNames, OutTestCommands)
```

<a id="sym-947053"></a>

## FClientFunctionalTestingMapsEditor::RunTest

Source/Developer/FunctionalTesting/Private/Tests/ClientFuncTestPerforming.cpp, строка 179 · function

```
bool FClientFunctionalTestingMapsEditor::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 179–259

```
181 Ветка препроцессора — #if WITH_EDITOR
182   Объявляет — extern UNREALED_API UEditorEngine* GEditor;
183   Объявляет — FString MapObjectPath, MapPackageName, MapTestName;
184   Вызывает ParseTestMapInfo(Parameters, MapObjectPath, MapPackageName, MapTestName)
187   Объявляет — const TIndirectArray<FWorldContext>& WorldContexts = GEngine->GetWorldContexts();
188   Объявляет — const UWorld* WorldToUse = nullptr;
189   Перебор — for (const FWorldContext& Context : WorldContexts)
192     Если (((Context.WorldType == EWorldType::PIE) || (Context.WorldType == EWorldType::Game)) && Context.LastURL.Map == MapPackageName )
194       Если (const UWorld* World = Context.World())
196         Записывает в WorldToUse значение World
197         Выходит из ближайшего цикла или switch — break;
202   Если (WorldToUse)
205     Объявляет — AFunctionalTest* Test = FindObjectFast<AFunctionalTest>(WorldToUse->PersistentLevel, FName(MapTestName));
206     Если (Test && (!IsEditorOnlyObject(Test) || Test->IsEditorOnlyLoadedInPIE() || !IsEditorOnlyObject(Test->GetClass())))
210       Возвращает FClientFunctionalTestingMapsBase::RunTest(Parameters)
214   Вызывает IFunctionalTestingModule::Get().MarkPendingActivation()
217   Вызывает SetLogErrorAndWarningHandlingToDefault()
219   Вызывает AddCommand(new FOpenEditorForAssetCommand(MapPackageName))
220   Вызывает AddCommand(new FFunctionLatentCommand([]() { // wait for editor world return GEditor->GetEditorWorldContext().World() != nullptr; }))
226   Если (!MapTestName.IsEmpty())
228     Вызывает AddCommand(new FFunctionLatentCommand([MapTestName, MapPackageName]() { UWorld* World = GEditor->GetEditorWorldContext().World(); AFunctionalTest* Test = FindObjectFast<AFunctionalTest>(World->PersistentLevel, FName(MapTestName)); // Actors that indicate they are editor only but want IsNonPIEEditorOnly or are of a class // that is not editor only should run in PIE: if(ensure(Test) && (Test->IsEditorOnlyLoadedInPIE() || !IsEditorOnlyObject(Test->GetClass()))) { // request PIE, as this test actor claims it supports PIE: const bool bCanProceed = AutomationOpenMap(MapPackageName); if(!bCanProceed) { UE_LOGF(LogFunctionalTest, Error, "Failed to start the %ls map (possibly due to BP compilation issues)", *MapPackageName); } } return true; }))
251   Вызывает ADD_LATENT_AUTOMATION_COMMAND(FStartFTestOnMap(MapTestName))
253   Возвращает true
254   Ветка препроцессора — #else
257     Возвращает FClientFunctionalTestingMapsBase::RunTest(Parameters)
```

<a id="sym-947054"></a>

## FClientFunctionalTestingMapsEditor::RunTest::__anon1f63b93b0102

Source/Developer/FunctionalTesting/Private/Tests/ClientFuncTestPerforming.cpp, строка 220 · function

```
FClientFunctionalTestingMapsEditor::RunTest::__anon1f63b93b0102()
```

Лямбда AST · строки 220–223

```
220 Захват лямбды — []
222 Возвращает GEditor->GetEditorWorldContext().World() != nullptr
```

<a id="sym-947055"></a>

## FClientFunctionalTestingMapsEditor::RunTest::__anon1f63b93b0202

Source/Developer/FunctionalTesting/Private/Tests/ClientFuncTestPerforming.cpp, строка 228 · function

```
FClientFunctionalTestingMapsEditor::RunTest::__anon1f63b93b0202()
```

Лямбда AST · строки 228–243

```
228 Захват лямбды — [MapTestName, MapPackageName]
229 Объявляет — UWorld* World = GEditor->GetEditorWorldContext().World();
230 Объявляет — AFunctionalTest* Test = FindObjectFast<AFunctionalTest>(World->PersistentLevel, FName(MapTestName));
233 Если (ensure(Test) && (Test->IsEditorOnlyLoadedInPIE() || !IsEditorOnlyObject(Test->GetClass())))
236   Объявляет — const bool bCanProceed = AutomationOpenMap(MapPackageName);
237   Если (!bCanProceed)
239     Вызывает UE_LOGF(LogFunctionalTest, Error, "Failed to start the %ls map (possibly due to BP compilation issues)", *MapPackageName)
242 Возвращает true
```

<a id="sym-947056"></a>

## FTraceQueryTestNames::ToString

Source/Developer/FunctionalTesting/Private/TraceQueryTestResults.cpp, строка 10 · function

```
FString FTraceQueryTestNames::ToString() const
```

AST · строки 10–13

```
12 Возвращает FString::Printf(TEXT("Component:%s, Actor:%s, PhysicalMaterial:%s"), *ComponentName.ToString(), *ActorName.ToString(), *PhysicalMaterialName.ToString())
```

<a id="sym-947057"></a>

## FTraceQueryTestResultsInnerMost::ToString

Source/Developer/FunctionalTesting/Private/TraceQueryTestResults.cpp, строка 15 · function

```
FString FTraceQueryTestResultsInnerMost::ToString() const
```

AST · строки 15–26

```
17 Объявляет — FString OutSingle = FString::Printf(TEXT("----SingleResult:%d %s {%s}"), bSingleResult, *SingleNames.ToString(), *SingleHit.ToString());
18 Объявляет — FString OutMulti = FString::Printf(TEXT("\n----MultiResult:%d"), bMultiResult);
20 Цикл — for(int32 Counter = 0; Counter < MultiHits.Num(); ++Counter)
22   Вызывает OutMulti.Append(FString::Printf(TEXT("\n----[%d] %s {%s}"), Counter, *MultiNames[Counter].ToString(), *MultiHits[Counter].ToString()))
25 Возвращает OutSingle.Append(OutMulti)
```

<a id="sym-947058"></a>

## FTraceQueryTestResultsInner::ToString

Source/Developer/FunctionalTesting/Private/TraceQueryTestResults.cpp, строка 28 · function

```
FString FTraceQueryTestResultsInner::ToString(const FTraceChannelTestBatchOptions & BatchOptions) const
```

AST · строки 28–36

```
30 Объявляет — FString LineResultsStr = BatchOptions.bLineTrace ? FString::Printf(TEXT("--LineResults:\n%s\n\n"), *LineResults.ToString()) : "";
31 Объявляет — FString SphereResultsStr = BatchOptions.bSphereTrace ? FString::Printf(TEXT("--SphereResults:\n%s\n\n"), *SphereResults.ToString()) : "";
32 Объявляет — FString CapsuleResultsStr = BatchOptions.bCapsuleTrace ? FString::Printf(TEXT("--CapsuleResults:\n%s\n\n"), *CapsuleResults.ToString()) : "";
33 Объявляет — FString BoxResultsStr = BatchOptions.bBoxTrace ? FString::Printf(TEXT("--BoxResults:\n%s\n\n"), *BoxResults.ToString()) : "";
35 Возвращает FString::Printf(TEXT("%s%s%s%s"), *LineResultsStr, *SphereResultsStr, *CapsuleResultsStr, *BoxResultsStr)
```

<a id="sym-947059"></a>

## UTraceQueryTestResults::ToString

Source/Developer/FunctionalTesting/Private/TraceQueryTestResults.cpp, строка 38 · function

```
FString UTraceQueryTestResults::ToString()
```

AST · строки 38–47

```
40 Вызывает CaptureNames()
42 Объявляет — FString ChannelResultsStr = BatchOptions.bChannelTrace ? FString::Printf(TEXT("ChannelResults:\n%s\n\n"), *ChannelResults.ToString(BatchOptions)) : "";
43 Объявляет — FString ObjectResultsStr = BatchOptions.bObjectsTrace ? FString::Printf(TEXT("ObjectResults:\n%s\n\n"), *ObjectResults.ToString(BatchOptions)) : "";
44 Объявляет — FString ProfileResultsStr = BatchOptions.bProfileTrace ? FString::Printf(TEXT("ProfileResults:\n%s\n\n"), *ProfileResults.ToString(BatchOptions)) : "";
46 Возвращает FString::Printf(TEXT("%s%s%s"), *ChannelResultsStr, *ObjectResultsStr, *ProfileResultsStr)
```

<a id="sym-947060"></a>

## CaptureNameHelper

Source/Developer/FunctionalTesting/Private/TraceQueryTestResults.cpp, строка 49 · function

```
void CaptureNameHelper(FTraceQueryTestNames & Names,FHitResult & HitResult)
```

AST · строки 49–57

```
51 Объявляет — UPrimitiveComponent* HitComp = HitResult.GetComponent();
52 Объявляет — UPhysicalMaterial* PhysMat = HitResult.PhysMaterial.Get();
54 Записывает в Names.ComponentName значение HitComp ? HitComp->GetFName() : NAME_None
55 Записывает в Names.ActorName значение HitResult.HitObjectHandle.IsValid() ? HitResult.HitObjectHandle.GetFName() : NAME_None
56 Записывает в Names.PhysicalMaterialName значение PhysMat ? PhysMat->GetFName() : NAME_None
```

<a id="sym-947061"></a>

## FTraceQueryTestResultsInnerMost::CaptureNames

Source/Developer/FunctionalTesting/Private/TraceQueryTestResults.cpp, строка 59 · function

```
void FTraceQueryTestResultsInnerMost::CaptureNames()
```

AST · строки 59–70

```
61 Вызывает CaptureNameHelper(SingleNames, SingleHit)
63 Вызывает MultiNames.Reset()
64 Вызывает MultiNames.AddZeroed(MultiHits.Num())
66 Цикл — for(int32 HitIdx = 0; HitIdx < MultiHits.Num(); ++HitIdx)
68   Вызывает CaptureNameHelper(MultiNames[HitIdx], MultiHits[HitIdx])
```

<a id="sym-947062"></a>

## FTraceQueryTestResultsInner::CaptureNames

Source/Developer/FunctionalTesting/Private/TraceQueryTestResults.cpp, строка 72 · function

```
void FTraceQueryTestResultsInner::CaptureNames()
```

AST · строки 72–78

```
74 Вызывает LineResults.CaptureNames()
75 Вызывает SphereResults.CaptureNames()
76 Вызывает CapsuleResults.CaptureNames()
77 Вызывает BoxResults.CaptureNames()
```

<a id="sym-947063"></a>

## UTraceQueryTestResults::CaptureNames

Source/Developer/FunctionalTesting/Private/TraceQueryTestResults.cpp, строка 80 · function

```
void UTraceQueryTestResults::CaptureNames()
```

AST · строки 80–85

```
82 Вызывает ChannelResults.CaptureNames()
83 Вызывает ObjectResults.CaptureNames()
84 Вызывает ProfileResults.CaptureNames()
```

<a id="sym-947064"></a>

## FTraceChannelTestBatchOptions::ToString

Source/Developer/FunctionalTesting/Private/TraceQueryTestResults.cpp, строка 87 · function

```
FString FTraceChannelTestBatchOptions::ToString() const
```

AST · строки 87–90

```
89 Возвращает FString::Printf(TEXT("bLineTrace:%d, bSphereTrace:%d, bCapsuleTrace:%d, bBoxTrace:%d, bChannelTrace:%d, bObjectsTrace:%d, bProfileTrace:%d"), bLineTrace, bSphereTrace, bCapsuleTrace, bBoxTrace, bChannelTrace, bObjectsTrace, bProfileTrace)
```

<a id="sym-947065"></a>

## HelperAssertNamesEqual

Source/Developer/FunctionalTesting/Private/TraceQueryTestResults.cpp, строка 100 · function

```
bool HelperAssertNamesEqual(const FTraceQueryTestNames & Actual,const FTraceQueryTestNames & Expected,const FString & What,const UObject * ContextObject,AFunctionalTest & FunctionalTest)
```

AST · строки 100–117

```
102 Объявляет — bool bResults[] = { TEST_NAME(ComponentName), TEST_NAME(ActorName), TEST_NAME(PhysicalMaterialName) };
108 Перебор — for (bool bSuccess : bResults)
110   Если (!bSuccess)
112     Возвращает false
116 Возвращает true
```

<a id="sym-947066"></a>

## HelperAssertFHitResultEqual

Source/Developer/FunctionalTesting/Private/TraceQueryTestResults.cpp, строка 119 · function

```
bool HelperAssertFHitResultEqual(const FHitResult & Actual,const FHitResult & Expected,const FString & What,const UObject * ContextObject,AFunctionalTest & FunctionalTest)
```

AST · строки 119–147

```
121 Объявляет — bool bResults[] = { TEST_BOOL(bBlockingHit), TEST_BOOL(bStartPenetrating), TEST_FLOAT(Time), TEST_FLOAT(Distance), TEST_VECTOR(Location), TEST_VECTOR(ImpactPoint), TEST_VECTOR(Normal), TEST_VECTOR(ImpactNormal), TEST_VECTOR(TraceStart), TEST_VECTOR(TraceEnd), TEST_FLOAT(PenetrationDepth), TEST_INT(Item), TEST_NAME(BoneName), TEST_INT(FaceIndex) };
138 Перебор — for(bool bSuccess : bResults)
140   Если (!bSuccess)
142     Возвращает false
146 Возвращает true
```

<a id="sym-947067"></a>

## FTraceQueryTestResultsInnerMost::AssertEqual

Source/Developer/FunctionalTesting/Private/TraceQueryTestResults.cpp, строка 156 · function

```
bool FTraceQueryTestResultsInnerMost::AssertEqual(const FTraceQueryTestResultsInnerMost & Expected,const FString & What,const UObject * ContextObject,AFunctionalTest & FunctionalTest) const
```

AST · строки 156–190

```
158 Объявляет — bool bSuccess = true;
159 Если (FunctionalTest.AssertEqual_Bool(bSingleResult, Expected.bSingleResult, FString::Printf(TEXT("%s:bSingleResult"), *What), ContextObject))
161   Записывает в bSuccess значение HelperAssertFHitResultEqual(SingleHit, Expected.SingleHit, FString::Printf(TEXT("%s_SingleHit"), *What), ContextObject, FunctionalTest)
162   Обновляет bSuccess операцией &= с HelperAssertNamesEqual(SingleNames, Expected.SingleNames, FString::Printf(TEXT("%s_SingleHit"), *What), ContextObject, FunctionalTest)
164 Иначе
166   Записывает в bSuccess значение false
169 Если (FunctionalTest.AssertEqual_Bool(bMultiResult, Expected.bMultiResult, FString::Printf(TEXT("%s:bMultiResult"), *What), ContextObject))
171   Если (FunctionalTest.AssertValue_Int(MultiHits.Num(), EComparisonMethod::Equal_To, Expected.MultiHits.Num(), FString::Printf(TEXT("%s:MultiHitsNum"), *What), ContextObject))
173     Цикл — for (int32 HitIdx = 0; HitIdx < MultiHits.Num(); ++HitIdx)
175       Обновляет bSuccess операцией &= с HelperAssertFHitResultEqual(MultiHits[HitIdx], Expected.MultiHits[HitIdx], FString::Printf(TEXT("%s_MultiHit[%d]"), *What, HitIdx), ContextObject, FunctionalTest)
176       Обновляет bSuccess операцией &= с HelperAssertNamesEqual(MultiNames[HitIdx], Expected.MultiNames[HitIdx], FString::Printf(TEXT("%s_MultiHitHit[%d]"), *What, HitIdx), ContextObject, FunctionalTest)
179   Иначе
181     Записывает в bSuccess значение false
184 Иначе
186   Записывает в bSuccess значение false
189 Возвращает bSuccess
```

<a id="sym-947068"></a>

## FTraceQueryTestResultsInner::AssertEqual

Source/Developer/FunctionalTesting/Private/TraceQueryTestResults.cpp, строка 192 · function

```
bool FTraceQueryTestResultsInner::AssertEqual(const FTraceQueryTestResultsInner & Expected,const FString & What,const UObject * ContextObject,AFunctionalTest & FunctionalTest) const
```

AST · строки 192–200

```
194 Объявляет — const bool bLineResults = LineResults.AssertEqual(Expected.LineResults, FString::Printf(TEXT("%s_Line"), *What), ContextObject, FunctionalTest);
195 Объявляет — const bool bSphereResults = SphereResults.AssertEqual(Expected.SphereResults, FString::Printf(TEXT("%s_Sphere"), *What), ContextObject, FunctionalTest);
196 Объявляет — const bool bCapsuleResults = CapsuleResults.AssertEqual(Expected.CapsuleResults, FString::Printf(TEXT("%s_Capsule"), *What), ContextObject, FunctionalTest);
197 Объявляет — const bool bBoxResults = BoxResults.AssertEqual(Expected.BoxResults, FString::Printf(TEXT("%s_Box"), *What), ContextObject, FunctionalTest);
199 Возвращает bLineResults && bSphereResults && bCapsuleResults && bBoxResults
```

<a id="sym-947069"></a>

## UTraceQueryTestResults::AssertEqual

Source/Developer/FunctionalTesting/Private/TraceQueryTestResults.cpp, строка 202 · function

```
bool UTraceQueryTestResults::AssertEqual(const UTraceQueryTestResults * Expected,const FString & What,const UObject * ContextObject,AFunctionalTest & FunctionalTest) const
```

AST · строки 202–231

```
204 Если (Expected == nullptr)
206   Вызывает FunctionalTest.LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' 'Expected != nullptr' for context '%s'"), *What, ContextObject ? *ContextObject->GetName() : TEXT("")))
207   Возвращает false
209 Иначе
209   Если (Expected->BatchOptions != BatchOptions)
211     Вызывает FunctionalTest.LogStep(ELogVerbosity::Error, FString::Printf(TEXT("Expected '%s' to be {%s} but it was {%s} for context '%s'"), *What, *Expected->BatchOptions.ToString(), *BatchOptions.ToString(), ContextObject ? *ContextObject->GetName() : TEXT("")))
212     Возвращает false
214   Иначе
217     Объявляет — const bool bChannelResults = ChannelResults.AssertEqual(Expected->ChannelResults, FString::Printf(TEXT("%s_Channel"), *What), ContextObject, FunctionalTest);
218     Объявляет — const bool bObjectResults = ObjectResults.AssertEqual(Expected->ObjectResults, FString::Printf(TEXT("%s_Object"), *What), ContextObject, FunctionalTest);
219     Объявляет — const bool bProfileResults = ProfileResults.AssertEqual(Expected->ProfileResults, FString::Printf(TEXT("%s_Profile"), *What), ContextObject, FunctionalTest);
220     Если ( bChannelResults && bObjectResults && bProfileResults)
222       Вызывает FunctionalTest.LogStep(ELogVerbosity::Log, FString::Printf(TEXT("TraceQueryTestResults assertion passed (%s)"), *What))
223       Возвращает true
225     Иначе
227       Вызывает FunctionalTest.LogStep(ELogVerbosity::Error, FString::Printf(TEXT("'%s' comparison failed for context '%s'"), *What, ContextObject ? *ContextObject->GetName() : TEXT("")))
228       Возвращает false
```

<a id="sym-947070"></a>

## FAutomationTaskStatusBase::~FAutomationTaskStatusBase

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 25 · prototype

```
FAutomationTaskStatusBase::~FAutomationTaskStatusBase()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-947071"></a>

## FAutomationTaskStatusBase::IsDone

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 27 · function

```
bool FAutomationTaskStatusBase::IsDone() const
```

AST · строки 27–27

```
27 Возвращает Done
```

<a id="sym-947072"></a>

## FAutomationTaskStatusBase::SetDone

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 28 · function

```
void FAutomationTaskStatusBase::SetDone()
```

Выполняет присваивание Done из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–28

```
28 Записывает в Done значение true
```

<a id="sym-947073"></a>

## UAutomationEditorTask::~UAutomationEditorTask

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 43 · prototype

```
UAutomationEditorTask::~UAutomationEditorTask()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-947074"></a>

## UAutomationEditorTask::IsTaskDone

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 47 · prototype

```
UE_API bool UAutomationEditorTask::IsTaskDone() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946664)

Комментарий исходника

```
Query if the Editor task is done
```

<a id="sym-947075"></a>

## UAutomationEditorTask::IsValidTask

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 51 · prototype

```
UE_API bool UAutomationEditorTask::IsValidTask() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946662)

Комментарий исходника

```
Query if a task was setup
```

<a id="sym-947076"></a>

## UAutomationEditorTask::BindTask

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 53 · prototype

```
UE_API void UAutomationEditorTask::BindTask(TUniquePtr<FAutomationTaskStatusBase> inTask)
```

[Разбор связанной реализации](symbols-0947.md#sym-946663)

<a id="sym-947077"></a>

## UAutomationBlueprintFunctionLibrary::FinishLoadingBeforeScreenshot

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 80 · prototype

```
UE_API void UAutomationBlueprintFunctionLibrary::FinishLoadingBeforeScreenshot()
```

[Разбор связанной реализации](symbols-0947.md#sym-946696)

<a id="sym-947078"></a>

## UAutomationBlueprintFunctionLibrary::TakeAutomationScreenshotInternal

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 82 · prototype

```
UE_API bool UAutomationBlueprintFunctionLibrary::TakeAutomationScreenshotInternal(UObject * WorldContextObject,const FString & ScreenShotName,const FString & Notes,FAutomationScreenshotOptions Options)
```

[Разбор связанной реализации](symbols-0947.md#sym-946700)

<a id="sym-947079"></a>

## UAutomationBlueprintFunctionLibrary::BuildScreenshotData

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 84 · prototype

```
UE_API FAutomationScreenshotData UAutomationBlueprintFunctionLibrary::BuildScreenshotData(const FString & MapOrContext,const FString & ScreenShotName,int32 Width,int32 Height)
```

[Разбор связанной реализации](symbols-0947.md#sym-946698)

<a id="sym-947080"></a>

## UAutomationBlueprintFunctionLibrary::BuildScreenshotData

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 85 · prototype

```
UE_API FAutomationScreenshotData UAutomationBlueprintFunctionLibrary::BuildScreenshotData(UWorld * InWorld,const FString & ScreenShotName,int32 Width,int32 Height)
```

[Разбор связанной реализации](symbols-0947.md#sym-946699)

<a id="sym-947081"></a>

## UAutomationBlueprintFunctionLibrary::GetAutomationScreenshotSize

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 87 · prototype

```
UE_API FIntPoint UAutomationBlueprintFunctionLibrary::GetAutomationScreenshotSize(const FAutomationScreenshotOptions & Options)
```

[Разбор связанной реализации](symbols-0947.md#sym-946697)

<a id="sym-947082"></a>

## UAutomationBlueprintFunctionLibrary::TakeAutomationScreenshot

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 93 · prototype

```
UE_API void UAutomationBlueprintFunctionLibrary::TakeAutomationScreenshot(UObject * WorldContextObject,FLatentActionInfo LatentInfo,const FString & Name,const FString & Notes,const FAutomationScreenshotOptions & Options)
```

[Разбор связанной реализации](symbols-0947.md#sym-946701)

Комментарий исходника

```
Takes a screenshot of the game's viewport.  Does not capture any UI.
```

<a id="sym-947083"></a>

## UAutomationBlueprintFunctionLibrary::TakeAutomationScreenshotAtCamera

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 99 · prototype

```
UE_API void UAutomationBlueprintFunctionLibrary::TakeAutomationScreenshotAtCamera(UObject * WorldContextObject,FLatentActionInfo LatentInfo,ACameraActor * Camera,const FString & NameOverride,const FString & Notes,const FAutomationScreenshotOptions & Options)
```

[Разбор связанной реализации](symbols-0947.md#sym-946702)

Комментарий исходника

```
Takes a screenshot of the game's viewport, from a particular camera actors POV.  Does not capture any UI.
```

<a id="sym-947084"></a>

## UAutomationBlueprintFunctionLibrary::TakeAutomationScreenshotOfUI_Immediate

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 104 · prototype

```
UE_API bool UAutomationBlueprintFunctionLibrary::TakeAutomationScreenshotOfUI_Immediate(UObject * WorldContextObject,const FString & Name,const FAutomationScreenshotOptions & Options)
```

[Разбор связанной реализации](symbols-0947.md#sym-946703)

<a id="sym-947085"></a>

## UAutomationBlueprintFunctionLibrary::TakeAutomationScreenshotOfUI

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 107 · prototype

```
UE_API void UAutomationBlueprintFunctionLibrary::TakeAutomationScreenshotOfUI(UObject * WorldContextObject,FLatentActionInfo LatentInfo,const FString & Name,const FAutomationScreenshotOptions & Options)
```

[Разбор связанной реализации](symbols-0947.md#sym-946704)

<a id="sym-947086"></a>

## UAutomationBlueprintFunctionLibrary::EnableStatGroup

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 110 · prototype

```
UE_API void UAutomationBlueprintFunctionLibrary::EnableStatGroup(UObject * WorldContextObject,FName GroupName)
```

[Разбор связанной реализации](symbols-0947.md#sym-946705)

<a id="sym-947087"></a>

## UAutomationBlueprintFunctionLibrary::DisableStatGroup

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 113 · prototype

```
UE_API void UAutomationBlueprintFunctionLibrary::DisableStatGroup(UObject * WorldContextObject,FName GroupName)
```

[Разбор связанной реализации](symbols-0947.md#sym-946706)

<a id="sym-947088"></a>

## UAutomationBlueprintFunctionLibrary::GetStatIncAverage

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 116 · prototype

```
UE_API float UAutomationBlueprintFunctionLibrary::GetStatIncAverage(FName StatName)
```

[Разбор связанной реализации](symbols-0947.md#sym-946708)

<a id="sym-947089"></a>

## UAutomationBlueprintFunctionLibrary::GetStatIncMax

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 119 · prototype

```
UE_API float UAutomationBlueprintFunctionLibrary::GetStatIncMax(FName StatName)
```

[Разбор связанной реализации](symbols-0947.md#sym-946709)

<a id="sym-947090"></a>

## UAutomationBlueprintFunctionLibrary::GetStatExcAverage

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 122 · prototype

```
UE_API float UAutomationBlueprintFunctionLibrary::GetStatExcAverage(FName StatName)
```

[Разбор связанной реализации](symbols-0947.md#sym-946710)

<a id="sym-947091"></a>

## UAutomationBlueprintFunctionLibrary::GetStatExcMax

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 125 · prototype

```
UE_API float UAutomationBlueprintFunctionLibrary::GetStatExcMax(FName StatName)
```

[Разбор связанной реализации](symbols-0947.md#sym-946711)

<a id="sym-947092"></a>

## UAutomationBlueprintFunctionLibrary::GetStatCallCount

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 128 · prototype

```
UE_API float UAutomationBlueprintFunctionLibrary::GetStatCallCount(FName StatName)
```

[Разбор связанной реализации](symbols-0947.md#sym-946712)

<a id="sym-947093"></a>

## UAutomationBlueprintFunctionLibrary::AreAutomatedTestsRunning

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 134 · prototype

```
UE_API bool UAutomationBlueprintFunctionLibrary::AreAutomatedTestsRunning()
```

[Разбор связанной реализации](symbols-0947.md#sym-946713)

Комментарий исходника

```
Lets you know if any automated tests are running, or are about to run and the automation system is spinning up tests.
```

<a id="sym-947094"></a>

## UAutomationBlueprintFunctionLibrary::AutomationWaitForLoading

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 137 · prototype

```
UE_API void UAutomationBlueprintFunctionLibrary::AutomationWaitForLoading(UObject * WorldContextObject,FLatentActionInfo LatentInfo,FAutomationWaitForLoadingOptions Options)
```

[Разбор связанной реализации](symbols-0947.md#sym-946721)

<a id="sym-947095"></a>

## UAutomationBlueprintFunctionLibrary::TakeHighResScreenshot

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 143 · prototype

```
UE_API UAutomationEditorTask * UAutomationBlueprintFunctionLibrary::TakeHighResScreenshot(int32 ResX,int32 ResY,FString Filename,ACameraActor * Camera=nullptr,bool bMaskEnabled=false,bool bCaptureHDR=false,EComparisonTolerance ComparisonTolerance=EComparisonTolerance::Low,FString ComparisonNotes=TEXT (""),float Delay=0.0,bool bForceGameView=true)
```

[Разбор связанной реализации](symbols-0947.md#sym-946722)

Комментарий исходника

```
take high res screenshot in editor.
```

<a id="sym-947096"></a>

## UAutomationBlueprintFunctionLibrary::CompareImageAgainstReference

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 152 · prototype

```
UE_API bool UAutomationBlueprintFunctionLibrary::CompareImageAgainstReference(FString ImageFilePath,FString ComparisonName=TEXT (""),EComparisonTolerance ComparisonTolerance=EComparisonTolerance::Low,FString ComparisonNotes=TEXT (""),UObject * WorldContextObject=nullptr)
```

[Разбор связанной реализации](symbols-0947.md#sym-946724)

Комментарий исходника

```
request image comparison.
@param ImageFilePath	Absolute path to the image location. All 8bit RGBA channels supported formats by the engine are accepted.
@param ComparisonName	Optional name for the comparison, by default the basename of ImageFilePath is used
@return				True if comparison was successfully enqueued
```

<a id="sym-947097"></a>

## UAutomationBlueprintFunctionLibrary::AddTestTelemetryData

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 158 · prototype

```
UE_API void UAutomationBlueprintFunctionLibrary::AddTestTelemetryData(FString DataPoint,float Measurement,FString Context=TEXT (""))
```

[Разбор связанной реализации](symbols-0947.md#sym-946725)

Комментарий исходника

```
Add Telemetry data to currently running automated test.
```

<a id="sym-947098"></a>

## UAutomationBlueprintFunctionLibrary::SetTestTelemetryStorage

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 164 · prototype

```
UE_API void UAutomationBlueprintFunctionLibrary::SetTestTelemetryStorage(FString StorageName)
```

[Разбор связанной реализации](symbols-0947.md#sym-946726)

Комментарий исходника

```
Set Telemetry data storage name of currently running automated test.
```

<a id="sym-947099"></a>

## UAutomationBlueprintFunctionLibrary::GetDefaultScreenshotOptionsForGameplay

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 170 · prototype

```
UE_API FAutomationScreenshotOptions UAutomationBlueprintFunctionLibrary::GetDefaultScreenshotOptionsForGameplay(EComparisonTolerance Tolerance=EComparisonTolerance::Low,float Delay=0.2)
```

[Разбор связанной реализации](symbols-0947.md#sym-946727)

<a id="sym-947100"></a>

## UAutomationBlueprintFunctionLibrary::GetDefaultScreenshotOptionsForRendering

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 176 · prototype

```
UE_API FAutomationScreenshotOptions UAutomationBlueprintFunctionLibrary::GetDefaultScreenshotOptionsForRendering(EComparisonTolerance Tolerance=EComparisonTolerance::Low,float Delay=0.2)
```

[Разбор связанной реализации](symbols-0947.md#sym-946728)

<a id="sym-947101"></a>

## UAutomationBlueprintFunctionLibrary::AddExpectedLogError

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 183 · prototype

```
UE_API void UAutomationBlueprintFunctionLibrary::AddExpectedLogError(FString ExpectedPatternString,int32 Occurrences=1,bool ExactMatch=false,bool IsRegex=true)
```

[Разбор связанной реализации](symbols-0947.md#sym-946729)

Комментарий исходника

```
Mute the report of log error and warning matching a pattern during an automated test. Treat the pattern as regex by default.
@param ExpectedPatternString	Expects a Regex pattern.
```

<a id="sym-947102"></a>

## UAutomationBlueprintFunctionLibrary::AddExpectedPlainLogError

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 189 · prototype

```
UE_API void UAutomationBlueprintFunctionLibrary::AddExpectedPlainLogError(FString ExpectedString,int32 Occurrences=1,bool ExactMatch=false)
```

[Разбор связанной реализации](symbols-0947.md#sym-946730)

Комментарий исходника

```
Mute the report of log error and warning matching a plain string during an automated test
```

<a id="sym-947103"></a>

## UAutomationBlueprintFunctionLibrary::AddExpectedLogMessage

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 195 · prototype

```
UE_API void UAutomationBlueprintFunctionLibrary::AddExpectedLogMessage(FString ExpectedPatternString,int32 Occurrences=1,bool ExactMatch=false,bool IsRegex=true)
```

[Разбор связанной реализации](symbols-0947.md#sym-946731)

Комментарий исходника

```
Expect a specific log message to match a pattern during an automated test regardless of its verbosity. Treat the pattern as regex by default.
```

<a id="sym-947104"></a>

## UAutomationBlueprintFunctionLibrary::AddExpectedPlainLogMessage

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 201 · prototype

```
UE_API void UAutomationBlueprintFunctionLibrary::AddExpectedPlainLogMessage(FString ExpectedString,int32 Occurrences=1,bool ExactMatch=false)
```

[Разбор связанной реализации](symbols-0947.md#sym-946732)

Комментарий исходника

```
Expect a specific log message to match a plain string during an automated test regardless of its verbosity
```

<a id="sym-947105"></a>

## UAutomationBlueprintFunctionLibrary::SetScalabilityQualityLevelRelativeToMax

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 208 · prototype

```
UE_API void UAutomationBlueprintFunctionLibrary::SetScalabilityQualityLevelRelativeToMax(UObject * WorldContextObject,int32 Value=1)
```

[Разбор связанной реализации](symbols-0947.md#sym-946733)

Комментарий исходника

```
Sets all other settings based on an overall value
@param Value 0:Cinematic, 1:Epic...etc.
```

<a id="sym-947106"></a>

## UAutomationBlueprintFunctionLibrary::SetScalabilityQualityToEpic

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 211 · prototype

```
UE_API void UAutomationBlueprintFunctionLibrary::SetScalabilityQualityToEpic(UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-0947.md#sym-946734)

<a id="sym-947107"></a>

## UAutomationBlueprintFunctionLibrary::SetScalabilityQualityToLow

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 214 · prototype

```
UE_API void UAutomationBlueprintFunctionLibrary::SetScalabilityQualityToLow(UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-0947.md#sym-946735)

<a id="sym-947108"></a>

## UAutomationBlueprintFunctionLibrary::SetEditorViewportViewMode

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 218 · prototype

```
UE_API void UAutomationBlueprintFunctionLibrary::SetEditorViewportViewMode(EViewModeIndex Index)
```

[Разбор связанной реализации](symbols-0947.md#sym-946736)

Комментарий исходника

```
Sets all viewports of the first found level editor to have the given ViewMode (Lit/Unlit/etc.) *
```

<a id="sym-947109"></a>

## UAutomationBlueprintFunctionLibrary::SetEditorActiveViewportViewMode

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 222 · prototype

```
UE_API void UAutomationBlueprintFunctionLibrary::SetEditorActiveViewportViewMode(EViewModeIndex Index)
```

[Разбор связанной реализации](symbols-0947.md#sym-946737)

Комментарий исходника

```
Sets ViewMode (Lit/Unlit/etc.) of the first active viewport found *
```

<a id="sym-947110"></a>

## UAutomationBlueprintFunctionLibrary::GetEditorActiveViewportViewMode

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 226 · prototype

```
UE_API EViewModeIndex UAutomationBlueprintFunctionLibrary::GetEditorActiveViewportViewMode()
```

[Разбор связанной реализации](symbols-0947.md#sym-946738)

Комментарий исходника

```
Get the ViewMode (Lit/Unlit/etc.) of the active viewport. Returns VMI_Unknown if fails to get the active viewport view mode index. *
```

<a id="sym-947111"></a>

## UAutomationBlueprintFunctionLibrary::SetEditorActiveViewportWireframeOpacity

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 230 · prototype

```
UE_API void UAutomationBlueprintFunctionLibrary::SetEditorActiveViewportWireframeOpacity(float Opacity)
```

[Разбор связанной реализации](symbols-0947.md#sym-946739)

Комментарий исходника

```
Sets the opacity for wireframe viewport view modes of the active viewport. *
```

<a id="sym-947112"></a>

## UAutomationBlueprintFunctionLibrary::GetEditorActiveViewportWireframeOpacity

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 234 · prototype

```
UE_API float UAutomationBlueprintFunctionLibrary::GetEditorActiveViewportWireframeOpacity()
```

[Разбор связанной реализации](symbols-0947.md#sym-946740)

Комментарий исходника

```
Retrieves the opacity for wireframe viewport view modes of the active viewport. *
```

<a id="sym-947113"></a>

## UAutomationBlueprintFunctionLibrary::SetEditorViewportVisualizeBuffer

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 238 · prototype

```
UE_API void UAutomationBlueprintFunctionLibrary::SetEditorViewportVisualizeBuffer(FName BufferName)
```

[Разбор связанной реализации](symbols-0947.md#sym-946741)

Комментарий исходника

```
Sets all viewports of the first found level editor to have the VisualizeBuffer ViewMode and also display a given buffer (BaseColor/Metallic/Roughness/etc.) *
```

<a id="sym-947114"></a>

## UAutomationBlueprintFunctionLibrary::AddTestInfo

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 244 · prototype

```
UE_API void UAutomationBlueprintFunctionLibrary::AddTestInfo(const FString & InLogItem)
```

[Разбор связанной реализации](symbols-0947.md#sym-946742)

Комментарий исходника

```
Add info to currently running automated test.
```

<a id="sym-947115"></a>

## UAutomationBlueprintFunctionLibrary::AddTestWarning

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 250 · prototype

```
UE_API void UAutomationBlueprintFunctionLibrary::AddTestWarning(const FString & InLogItem)
```

[Разбор связанной реализации](symbols-0947.md#sym-946743)

Комментарий исходника

```
Add warning to currently running automated test.
```

<a id="sym-947116"></a>

## UAutomationBlueprintFunctionLibrary::AddTestError

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 256 · prototype

```
UE_API void UAutomationBlueprintFunctionLibrary::AddTestError(const FString & InLogItem)
```

[Разбор связанной реализации](symbols-0947.md#sym-946744)

Комментарий исходника

```
Add error to currently running automated test.
```

<a id="sym-947117"></a>

## FConsoleVariableSwapperTempl::FConsoleVariableSwapperTempl

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 265 · prototype

```
FConsoleVariableSwapperTempl::FConsoleVariableSwapperTempl(FString InConsoleVariableName)
```

[Разбор связанной реализации](symbols-0947.md#sym-946665)

<a id="sym-947118"></a>

## FConsoleVariableSwapperTempl::Set

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 267 · prototype

```
void FConsoleVariableSwapperTempl::Set(T Value)
```

[Разбор связанной реализации](symbols-0947.md#sym-946666)

<a id="sym-947119"></a>

## FConsoleVariableSwapperTempl::Restore

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 269 · prototype

```
void FConsoleVariableSwapperTempl::Restore()
```

[Разбор связанной реализации](symbols-0947.md#sym-946668)

<a id="sym-947120"></a>

## FAutomationTestScreenshotEnvSetup::FAutomationTestScreenshotEnvSetup

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 281 · prototype

```
FAutomationTestScreenshotEnvSetup::FAutomationTestScreenshotEnvSetup()
```

[Разбор связанной реализации](symbols-0947.md#sym-946673)

<a id="sym-947121"></a>

## FAutomationTestScreenshotEnvSetup::~FAutomationTestScreenshotEnvSetup

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 282 · prototype

```
FAutomationTestScreenshotEnvSetup::~FAutomationTestScreenshotEnvSetup()
```

[Разбор связанной реализации](symbols-0947.md#sym-946674)

<a id="sym-947122"></a>

## FAutomationTestScreenshotEnvSetup::Setup

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 287 · prototype

```
void FAutomationTestScreenshotEnvSetup::Setup(UWorld * InWorld,FAutomationScreenshotOptions & InOutOptions)
```

[Разбор связанной реализации](symbols-0947.md#sym-946675)

Комментарий исходника

```
Disable AA, auto-exposure, motion blur, contact shadow if InOutOptions.bDisableNoisyRenderingFeatures.
Update screenshot comparison tolerance stored in InOutOptions.
Set visualization buffer name if required.
```

<a id="sym-947123"></a>

## FAutomationTestScreenshotEnvSetup::Restore

Source/Developer/FunctionalTesting/Public/AutomationBlueprintFunctionLibrary.h, строка 290 · prototype

```
void FAutomationTestScreenshotEnvSetup::Restore()
```

[Разбор связанной реализации](symbols-0947.md#sym-946676)

Комментарий исходника

```
Restore the old settings.
```

<a id="sym-947124"></a>

## FComparisonToleranceAmount::FComparisonToleranceAmount

Source/Developer/FunctionalTesting/Public/AutomationScreenshotOptions.h, строка 27 · function

```
FComparisonToleranceAmount::FComparisonToleranceAmount()
```

AST · строки 27–35

```
28 Инициализирует — : Red(0) , Green(0) , Blue(0) , Alpha(0) , MinBrightness(0) , MaxBrightness(255)
34 Пустое тело функции.
```

<a id="sym-947125"></a>

## FComparisonToleranceAmount::FComparisonToleranceAmount

Source/Developer/FunctionalTesting/Public/AutomationScreenshotOptions.h, строка 37 · function

```
FComparisonToleranceAmount::FComparisonToleranceAmount(uint8 R,uint8 G,uint8 B,uint8 A,uint8 InMinBrightness,uint8 InMaxBrightness)
```

AST · строки 37–45

```
38 Инициализирует — : Red(R) , Green(G) , Blue(B) , Alpha(A) , MinBrightness(InMinBrightness) , MaxBrightness(InMaxBrightness)
44 Пустое тело функции.
```

<a id="sym-947126"></a>

## FAutomationScreenshotOptions::FAutomationScreenshotOptions

Source/Developer/FunctionalTesting/Public/AutomationScreenshotOptions.h, строка 73 · function

```
FAutomationScreenshotOptions::FAutomationScreenshotOptions()
```

AST · строки 73–91

```
74 Инициализирует — : Resolution(ForceInit) , Delay(0.2f) , FrameDelay(5) , bOverride_OverrideTimeTo(false) , OverrideTimeTo(0.0f) , bDisableNoisyRenderingFeatures(true) , bDisableTonemapping(true) , ViewSettings(nullptr) , VisualizeBuffer(NAME_None) , Tolerance(EComparisonTolerance::Zero) , ToleranceAmount() , MaximumLocalError(0.10f) , MaximumGlobalError(0.02f) , bIgnoreAntiAliasing(true) , bIgnoreColors(false) , bAllowEmulatingSplitscreen(true)
90 Пустое тело функции.
```

<a id="sym-947127"></a>

## FAutomationScreenshotOptions::FAutomationScreenshotOptions

Source/Developer/FunctionalTesting/Public/AutomationScreenshotOptions.h, строка 93 · function

```
FAutomationScreenshotOptions::FAutomationScreenshotOptions(EComparisonTolerance InTolerance)
```

AST · строки 93–112

```
94 Инициализирует — : Resolution(ForceInit) , Delay(0.2f) , FrameDelay(5) , bOverride_OverrideTimeTo(false) , OverrideTimeTo(0.0f) , bDisableNoisyRenderingFeatures(true) , bDisableTonemapping(true) , ViewSettings(nullptr) , VisualizeBuffer(NAME_None) , Tolerance(InTolerance) , ToleranceAmount() , MaximumLocalError(0.10f) , MaximumGlobalError(0.02f) , bIgnoreAntiAliasing(true) , bIgnoreColors(false) , bAllowEmulatingSplitscreen(true)
111 Вызывает SetToleranceAmounts(InTolerance)
```

<a id="sym-947128"></a>

## FAutomationScreenshotOptions::SetToleranceAmounts

Source/Developer/FunctionalTesting/Public/AutomationScreenshotOptions.h, строка 228 · function

```
void FAutomationScreenshotOptions::SetToleranceAmounts(EComparisonTolerance InTolerance)
```

AST · строки 228–245

```
230 Выбор ветви — switch ( InTolerance )
232   Ветка EComparisonTolerance::Zero
233     Записывает в ToleranceAmount значение FComparisonToleranceAmount(0, 0, 0, 0, 0, 255)
234     Выходит из ближайшего цикла или switch — break;
235   Ветка EComparisonTolerance::Low
236     Записывает в ToleranceAmount значение FComparisonToleranceAmount(16, 16, 16, 16, 16, 240)
237     Выходит из ближайшего цикла или switch — break;
238   Ветка EComparisonTolerance::Medium
239     Записывает в ToleranceAmount значение FComparisonToleranceAmount(24, 24, 24, 24, 24, 220)
240     Выходит из ближайшего цикла или switch — break;
241   Ветка EComparisonTolerance::High
242     Записывает в ToleranceAmount значение FComparisonToleranceAmount(32, 32, 32, 32, 64, 96)
243     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-947129"></a>

## UAutomationViewSettings::UAutomationViewSettings

Source/Developer/FunctionalTesting/Public/AutomationViewSettings.h, строка 17 · function

```
UAutomationViewSettings::UAutomationViewSettings()
```

AST · строки 17–28

```
18 Инициализирует — : AntiAliasing(true) , MotionBlur(true) , TemporalAA(true) , ScreenSpaceReflections(true) , ScreenSpaceAO(true) , DistanceFieldAO(true) , ContactShadows(true) , EyeAdaptation(true) , Bloom(true)
27 Пустое тело функции.
```

<a id="sym-947130"></a>

## FDelayForFramesLatentAction::FDelayForFramesLatentAction

Source/Developer/FunctionalTesting/Public/DelayForFramesLatentAction.h, строка 16 · prototype

```
FDelayForFramesLatentAction::FDelayForFramesLatentAction(const FLatentActionInfo & LatentInfo,int32 NumFrames)
```

[Разбор связанной реализации](symbols-0947.md#sym-946745)

<a id="sym-947131"></a>

## FDelayForFramesLatentAction::~FDelayForFramesLatentAction

Source/Developer/FunctionalTesting/Public/DelayForFramesLatentAction.h, строка 17 · prototype

```
FDelayForFramesLatentAction::~FDelayForFramesLatentAction()
```

[Разбор связанной реализации](symbols-0947.md#sym-946746)

<a id="sym-947132"></a>

## FDelayForFramesLatentAction::UpdateOperation

Source/Developer/FunctionalTesting/Public/DelayForFramesLatentAction.h, строка 19 · prototype

```
void FDelayForFramesLatentAction::UpdateOperation(FLatentResponse & Response)
```

[Разбор связанной реализации](symbols-0947.md#sym-946747)

<a id="sym-947133"></a>

## FDelayForFramesLatentAction::GetDescription

Source/Developer/FunctionalTesting/Public/DelayForFramesLatentAction.h, строка 23 · prototype

```
FString FDelayForFramesLatentAction::GetDescription() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946748)

Комментарий исходника

```
Returns a human readable description of the latent operation's current state
```

<a id="sym-947134"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/FunctionalTesting/Public/FunctionalTestingModule.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogFunctionalTest,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-947135"></a>

## IFunctionalTestingModule::RunAllTestsOnMap

Source/Developer/FunctionalTesting/Public/FunctionalTestingModule.h, строка 16 · prototype

```
void IFunctionalTestingModule::RunAllTestsOnMap(bool bClearLog,bool bRunLooped)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947136"></a>

## IFunctionalTestingModule::RunTestOnMap

Source/Developer/FunctionalTesting/Public/FunctionalTestingModule.h, строка 19 · prototype

```
void IFunctionalTestingModule::RunTestOnMap(const FString & TestName,bool bClearLog,bool bRunLooped)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947137"></a>

## IFunctionalTestingModule::MarkPendingActivation

Source/Developer/FunctionalTesting/Public/FunctionalTestingModule.h, строка 22 · prototype

```
void IFunctionalTestingModule::MarkPendingActivation()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947138"></a>

## IFunctionalTestingModule::IsActivationPending

Source/Developer/FunctionalTesting/Public/FunctionalTestingModule.h, строка 25 · prototype

```
bool IFunctionalTestingModule::IsActivationPending() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947139"></a>

## IFunctionalTestingModule::IsRunning

Source/Developer/FunctionalTesting/Public/FunctionalTestingModule.h, строка 28 · prototype

```
bool IFunctionalTestingModule::IsRunning() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947140"></a>

## IFunctionalTestingModule::IsFinished

Source/Developer/FunctionalTesting/Public/FunctionalTestingModule.h, строка 31 · prototype

```
bool IFunctionalTestingModule::IsFinished() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947141"></a>

## IFunctionalTestingModule::SetManager

Source/Developer/FunctionalTesting/Public/FunctionalTestingModule.h, строка 34 · prototype

```
void IFunctionalTestingModule::SetManager(class UFunctionalTestingManager * NewManager)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947142"></a>

## IFunctionalTestingModule::GetCurrentManager

Source/Developer/FunctionalTesting/Public/FunctionalTestingModule.h, строка 37 · prototype

```
class:UFunctionalTestingManager * IFunctionalTestingModule::GetCurrentManager()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947143"></a>

## IFunctionalTestingModule::SetLooping

Source/Developer/FunctionalTesting/Public/FunctionalTestingModule.h, строка 40 · prototype

```
void IFunctionalTestingModule::SetLooping(const bool bLoop)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947144"></a>

## IFunctionalTestingModule::GetMapTests

Source/Developer/FunctionalTesting/Public/FunctionalTestingModule.h, строка 44 · prototype

```
void IFunctionalTestingModule::GetMapTests(bool bEditorOnlyTests,TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands,TArray<FString> & OutTestMapAssets) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947145"></a>

## IFunctionalTestingModule::GetMapTests

Source/Developer/FunctionalTesting/Public/FunctionalTestingModule.h, строка 52 · prototype

```
void IFunctionalTestingModule::GetMapTests(bool bEditorOnlyTests,TArray<FFunctionalTestInfo> & OutTestInfo,TArray<FString> & OutTestMapAssets) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947146"></a>

## IFunctionalTestingModule::Get

Source/Developer/FunctionalTesting/Public/FunctionalTestingModule.h, строка 55 · function

```
IFunctionalTestingModule & IFunctionalTestingModule::Get()
```

Границы Ctags · строки 55–59

```
57 Объявляет — static const FName FunctionalTesting(TEXT("FunctionalTesting"));
58 Возвращает FModuleManager::Get().LoadModuleChecked<IFunctionalTestingModule>(FunctionalTesting)
```

<a id="sym-947147"></a>

## UGroundTruthData::UGroundTruthData

Source/Developer/FunctionalTesting/Public/GroundTruthData.h, строка 27 · prototype

```
UE_API UGroundTruthData::UGroundTruthData()
```

Реализация для этой записи пока не установлена.

<a id="sym-947148"></a>

## UGroundTruthData::SaveObject

Source/Developer/FunctionalTesting/Public/GroundTruthData.h, строка 30 · prototype

```
UE_API void UGroundTruthData::SaveObject(UObject * GroundTruth)
```

[Разбор связанной реализации](symbols-0948.md#sym-947001)

<a id="sym-947149"></a>

## UGroundTruthData::LoadObject

Source/Developer/FunctionalTesting/Public/GroundTruthData.h, строка 33 · prototype

```
UE_API UObject * UGroundTruthData::LoadObject()
```

[Разбор связанной реализации](symbols-0947.md#sym-947000)

<a id="sym-947150"></a>

## UGroundTruthData::CanModify

Source/Developer/FunctionalTesting/Public/GroundTruthData.h, строка 36 · prototype

```
UE_API bool UGroundTruthData::CanModify() const
```

[Разбор связанной реализации](symbols-0947.md#sym-946999)

<a id="sym-947151"></a>

## UGroundTruthData::ResetObject

Source/Developer/FunctionalTesting/Public/GroundTruthData.h, строка 39 · prototype

```
UE_API void UGroundTruthData::ResetObject()
```

[Разбор связанной реализации](symbols-0948.md#sym-947003)

<a id="sym-947152"></a>

## UGroundTruthData::PostEditChangeProperty

Source/Developer/FunctionalTesting/Public/GroundTruthData.h, строка 42 · prototype

```
UE_API void UGroundTruthData::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0948.md#sym-947002)

<a id="sym-947153"></a>

## FTakeScreenshotAfterTimeLatentAction::FTakeScreenshotAfterTimeLatentAction

Source/Developer/FunctionalTesting/Public/TakeScreenshotAfterTimeLatentAction.h, строка 14 · prototype

```
FTakeScreenshotAfterTimeLatentAction::FTakeScreenshotAfterTimeLatentAction(const FLatentActionInfo & LatentInfo,const FString & InScreenshotName,const FString & InNotes,FAutomationScreenshotOptions InOptions)
```

[Разбор связанной реализации](symbols-0948.md#sym-947031)

<a id="sym-947154"></a>

## FTakeScreenshotAfterTimeLatentAction::~FTakeScreenshotAfterTimeLatentAction

Source/Developer/FunctionalTesting/Public/TakeScreenshotAfterTimeLatentAction.h, строка 15 · prototype

```
FTakeScreenshotAfterTimeLatentAction::~FTakeScreenshotAfterTimeLatentAction()
```

[Разбор связанной реализации](symbols-0948.md#sym-947032)

<a id="sym-947155"></a>

## FTakeScreenshotAfterTimeLatentAction::UpdateOperation

Source/Developer/FunctionalTesting/Public/TakeScreenshotAfterTimeLatentAction.h, строка 17 · prototype

```
void FTakeScreenshotAfterTimeLatentAction::UpdateOperation(FLatentResponse & Response)
```

[Разбор связанной реализации](symbols-0948.md#sym-947034)

<a id="sym-947156"></a>

## FTakeScreenshotAfterTimeLatentAction::GetDescription

Source/Developer/FunctionalTesting/Public/TakeScreenshotAfterTimeLatentAction.h, строка 21 · prototype

```
FString FTakeScreenshotAfterTimeLatentAction::GetDescription() const
```

[Разбор связанной реализации](symbols-0948.md#sym-947035)

Комментарий исходника

```
Returns a human readable description of the latent operation's current state
```

<a id="sym-947157"></a>

## FTakeScreenshotAfterTimeLatentAction::OnScreenshotTakenAndCompared

Source/Developer/FunctionalTesting/Public/TakeScreenshotAfterTimeLatentAction.h, строка 25 · prototype

```
void FTakeScreenshotAfterTimeLatentAction::OnScreenshotTakenAndCompared()
```

[Разбор связанной реализации](symbols-0948.md#sym-947033)

<a id="sym-947158"></a>

## FWaitForScreenshotComparisonLatentAction::FWaitForScreenshotComparisonLatentAction

Source/Developer/FunctionalTesting/Public/TakeScreenshotAfterTimeLatentAction.h, строка 43 · prototype

```
FWaitForScreenshotComparisonLatentAction::FWaitForScreenshotComparisonLatentAction(const FLatentActionInfo & LatentInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947036)

<a id="sym-947159"></a>

## FWaitForScreenshotComparisonLatentAction::~FWaitForScreenshotComparisonLatentAction

Source/Developer/FunctionalTesting/Public/TakeScreenshotAfterTimeLatentAction.h, строка 44 · prototype

```
FWaitForScreenshotComparisonLatentAction::~FWaitForScreenshotComparisonLatentAction()
```

[Разбор связанной реализации](symbols-0948.md#sym-947037)

<a id="sym-947160"></a>

## FWaitForScreenshotComparisonLatentAction::UpdateOperation

Source/Developer/FunctionalTesting/Public/TakeScreenshotAfterTimeLatentAction.h, строка 46 · prototype

```
void FWaitForScreenshotComparisonLatentAction::UpdateOperation(FLatentResponse & Response)
```

[Разбор связанной реализации](symbols-0948.md#sym-947039)

<a id="sym-947161"></a>

## FWaitForScreenshotComparisonLatentAction::GetDescription

Source/Developer/FunctionalTesting/Public/TakeScreenshotAfterTimeLatentAction.h, строка 50 · prototype

```
FString FWaitForScreenshotComparisonLatentAction::GetDescription() const
```

[Разбор связанной реализации](symbols-0948.md#sym-947040)

Комментарий исходника

```
Returns a human readable description of the latent operation's current state
```

<a id="sym-947162"></a>

## FWaitForScreenshotComparisonLatentAction::OnScreenshotTakenAndCompared

Source/Developer/FunctionalTesting/Public/TakeScreenshotAfterTimeLatentAction.h, строка 54 · prototype

```
void FWaitForScreenshotComparisonLatentAction::OnScreenshotTakenAndCompared()
```

[Разбор связанной реализации](symbols-0948.md#sym-947038)

<a id="sym-947163"></a>

## IMPLEMENT_MODULE

Source/Developer/GeometryProcessingInterfaces/Private/GeometryProcessingInterfacesModule.cpp, строка 12 · prototype

```
IMPLEMENT_MODULE(FGeometryProcessingInterfacesModule,GeometryProcessingInterfaces)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-947164"></a>

## FGeometryProcessingInterfacesModule::StartupModule

Source/Developer/GeometryProcessingInterfaces/Private/GeometryProcessingInterfacesModule.cpp, строка 15 · function

```
void FGeometryProcessingInterfacesModule::StartupModule()
```

AST · строки 15–18

```
16 Пустое тело функции.
```

<a id="sym-947165"></a>

## FGeometryProcessingInterfacesModule::ShutdownModule

Source/Developer/GeometryProcessingInterfaces/Private/GeometryProcessingInterfacesModule.cpp, строка 20 · function

```
void FGeometryProcessingInterfacesModule::ShutdownModule()
```

AST · строки 20–25

```
22 Записывает в ApproximateActors значение nullptr
23 Записывает в CombineMeshInstances значение nullptr
24 Записывает в MeshAutoUV значение nullptr
```

<a id="sym-947166"></a>

## __anon561fe5a40111::GetModularFeatureImplementation

Source/Developer/GeometryProcessingInterfaces/Private/GeometryProcessingInterfacesModule.cpp, строка 30 · function

```
TModularFeatureInterface * __anon561fe5a40111::GetModularFeatureImplementation()
```

AST · строки 30–36

```
32 Объявляет — TArray<TModularFeatureInterface*> AvailableImplementations = IModularFeatures::Get().GetModularFeatureImplementations<TModularFeatureInterface>(TModularFeatureInterface::GetModularFeatureName());
35 Возвращает (AvailableImplementations.Num() > 0) ? AvailableImplementations[0] : nullptr
```

<a id="sym-947167"></a>

## FGeometryProcessingInterfacesModule::GetApproximateActorsImplementation

Source/Developer/GeometryProcessingInterfaces/Private/GeometryProcessingInterfacesModule.cpp, строка 39 · function

```
IGeometryProcessing_ApproximateActors * FGeometryProcessingInterfacesModule::GetApproximateActorsImplementation()
```

AST · строки 39–46

```
41 Если (ApproximateActors == nullptr)
43   Записывает в ApproximateActors значение GetModularFeatureImplementation<IGeometryProcessing_ApproximateActors>()
45 Возвращает ApproximateActors
```

<a id="sym-947168"></a>

## FGeometryProcessingInterfacesModule::GetMeshAutoUVImplementation

Source/Developer/GeometryProcessingInterfaces/Private/GeometryProcessingInterfacesModule.cpp, строка 48 · function

```
IGeometryProcessing_MeshAutoUV * FGeometryProcessingInterfacesModule::GetMeshAutoUVImplementation()
```

AST · строки 48–55

```
50 Если (MeshAutoUV == nullptr)
52   Записывает в MeshAutoUV значение GetModularFeatureImplementation<IGeometryProcessing_MeshAutoUV>()
54 Возвращает MeshAutoUV
```

<a id="sym-947169"></a>

## FGeometryProcessingInterfacesModule::StartupModule

Source/Developer/GeometryProcessingInterfaces/Private/GeometryProcessingInterfacesModule.h, строка 21 · prototype

```
void FGeometryProcessingInterfacesModule::StartupModule()
```

[Разбор связанной реализации](symbols-0948.md#sym-947164)

<a id="sym-947170"></a>

## FGeometryProcessingInterfacesModule::ShutdownModule

Source/Developer/GeometryProcessingInterfaces/Private/GeometryProcessingInterfacesModule.h, строка 22 · prototype

```
void FGeometryProcessingInterfacesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0948.md#sym-947165)

<a id="sym-947171"></a>

## FGeometryProcessingInterfacesModule::GetApproximateActorsImplementation

Source/Developer/GeometryProcessingInterfaces/Private/GeometryProcessingInterfacesModule.h, строка 28 · prototype

```
IGeometryProcessing_ApproximateActors * FGeometryProcessingInterfacesModule::GetApproximateActorsImplementation()
```

[Разбор связанной реализации](symbols-0948.md#sym-947167)

Комментарий исходника

```
@return implementation of IGeometryProcessing_ApproximateActors, if available, or nullptr (result is cached internally)
```

<a id="sym-947172"></a>

## FGeometryProcessingInterfacesModule::GetMeshAutoUVImplementation

Source/Developer/GeometryProcessingInterfaces/Private/GeometryProcessingInterfacesModule.h, строка 33 · prototype

```
IGeometryProcessing_MeshAutoUV * FGeometryProcessingInterfacesModule::GetMeshAutoUVImplementation()
```

[Разбор связанной реализации](symbols-0948.md#sym-947168)

Комментарий исходника

```
@return implementation of IGeometryProcessing_MeshAutoUV, if available, or nullptr (result is cached internally)
```

<a id="sym-947173"></a>

## IGeometryProcessing_ApproximateActors::~IGeometryProcessing_ApproximateActors

Source/Developer/GeometryProcessingInterfaces/Public/GeometryProcessingInterfaces/ApproximateActors.h, строка 34 · prototype

```
IGeometryProcessing_ApproximateActors::~IGeometryProcessing_ApproximateActors()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-947174"></a>

## IGeometryProcessing_ApproximateActors::ConstructOptions

Source/Developer/GeometryProcessingInterfaces/Public/GeometryProcessingInterfaces/ApproximateActors.h, строка 310 · function

```
FOptions IGeometryProcessing_ApproximateActors::ConstructOptions(const FMeshApproximationSettings & MeshApproximationSettings)
```

AST · строки 310–314

```
312 Вызывает check(false)
313 Возвращает FOptions()
```

<a id="sym-947175"></a>

## IGeometryProcessing_ApproximateActors::ApproximateActors

Source/Developer/GeometryProcessingInterfaces/Public/GeometryProcessingInterfaces/ApproximateActors.h, строка 319 · function

```
void IGeometryProcessing_ApproximateActors::ApproximateActors(const FInput & Input,const FOptions & Options,FResults & ResultsOut)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 319–322

```
321 Вызывает check(false)
```

<a id="sym-947176"></a>

## IGeometryProcessing_ApproximateActors::GetModularFeatureName

Source/Developer/GeometryProcessingInterfaces/Public/GeometryProcessingInterfaces/ApproximateActors.h, строка 326 · function

```
const FName IGeometryProcessing_ApproximateActors::GetModularFeatureName()
```

Возвращает результат TEXT с аргументами "GeometryProcessing_ApproximateActors". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–329

```
328 Возвращает TEXT("GeometryProcessing_ApproximateActors")
```

<a id="sym-947177"></a>

## IGeometryProcessing_ApproximateActors::DECLARE_DELEGATE_OneParam

Source/Developer/GeometryProcessingInterfaces/Public/GeometryProcessingInterfaces/ApproximateActors.h, строка 333 · prototype

```
IGeometryProcessing_ApproximateActors::DECLARE_DELEGATE_OneParam(FApproximateActorsCompleteDelegate,FResults &)
```

Явное объявление · строки 333–333

```
Объявляет одноадресный делегат. Аргументы объявления — (FApproximateActorsCompleteDelegate,FResults &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-947178"></a>

## IStaticMeshAssetEditorModularFeature::~IStaticMeshAssetEditorModularFeature

Source/Developer/GeometryProcessingInterfaces/Public/GeometryProcessingInterfaces/IStaticMeshAssetEditorModularFeature.h, строка 15 · function

```
IStaticMeshAssetEditorModularFeature::~IStaticMeshAssetEditorModularFeature()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-947179"></a>

## IStaticMeshAssetEditorModularFeature::LaunchStaticMeshAssetEditor

Source/Developer/GeometryProcessingInterfaces/Public/GeometryProcessingInterfaces/IStaticMeshAssetEditorModularFeature.h, строка 17 · function

```
void IStaticMeshAssetEditorModularFeature::LaunchStaticMeshAssetEditor(const TArray<TObjectPtr<UObject>> & Objects)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает check(false)
```

<a id="sym-947180"></a>

## IStaticMeshAssetEditorModularFeature::CanLaunchStaticMeshAssetEditor

Source/Developer/GeometryProcessingInterfaces/Public/GeometryProcessingInterfaces/IStaticMeshAssetEditorModularFeature.h, строка 22 · function

```
bool IStaticMeshAssetEditorModularFeature::CanLaunchStaticMeshAssetEditor(const TArray<TObjectPtr<UObject>> & Objects)
```

AST · строки 22–26

```
24 Вызывает check(false)
25 Возвращает false
```

<a id="sym-947181"></a>

## IStaticMeshAssetEditorModularFeature::GetModularFeatureName

Source/Developer/GeometryProcessingInterfaces/Public/GeometryProcessingInterfaces/IStaticMeshAssetEditorModularFeature.h, строка 29 · function

```
const FName IStaticMeshAssetEditorModularFeature::GetModularFeatureName()
```

Возвращает результат TEXT с аргументами "StaticMeshAssetEditorModularFeature". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает TEXT("StaticMeshAssetEditorModularFeature")
```

<a id="sym-947182"></a>

## IUVEditorModularFeature::~IUVEditorModularFeature

Source/Developer/GeometryProcessingInterfaces/Public/GeometryProcessingInterfaces/IUVEditorModularFeature.h, строка 15 · prototype

```
IUVEditorModularFeature::~IUVEditorModularFeature()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-947183"></a>

## IUVEditorModularFeature::LaunchUVEditor

Source/Developer/GeometryProcessingInterfaces/Public/GeometryProcessingInterfaces/IUVEditorModularFeature.h, строка 17 · function

```
void IUVEditorModularFeature::LaunchUVEditor(const TArray<TObjectPtr<UObject>> & Objects)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает check(false)
```

<a id="sym-947184"></a>

## IUVEditorModularFeature::CanLaunchUVEditor

Source/Developer/GeometryProcessingInterfaces/Public/GeometryProcessingInterfaces/IUVEditorModularFeature.h, строка 22 · function

```
bool IUVEditorModularFeature::CanLaunchUVEditor(const TArray<TObjectPtr<UObject>> & Objects)
```

AST · строки 22–26

```
24 Вызывает check(false)
25 Возвращает false
```

<a id="sym-947185"></a>

## IUVEditorModularFeature::GetModularFeatureName

Source/Developer/GeometryProcessingInterfaces/Public/GeometryProcessingInterfaces/IUVEditorModularFeature.h, строка 29 · function

```
const FName IUVEditorModularFeature::GetModularFeatureName()
```

Возвращает результат TEXT с аргументами "UVEditorModularFeature". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает TEXT("UVEditorModularFeature")
```

<a id="sym-947186"></a>

## IGeometryProcessing_MeshAutoUV::~IGeometryProcessing_MeshAutoUV

Source/Developer/GeometryProcessingInterfaces/Public/GeometryProcessingInterfaces/MeshAutoUV.h, строка 20 · prototype

```
IGeometryProcessing_MeshAutoUV::~IGeometryProcessing_MeshAutoUV()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-947187"></a>

## IGeometryProcessing_MeshAutoUV::ConstructDefaultOptions

Source/Developer/GeometryProcessingInterfaces/Public/GeometryProcessingInterfaces/MeshAutoUV.h, строка 63 · prototype

```
FOptions IGeometryProcessing_MeshAutoUV::ConstructDefaultOptions()
```

Явное объявление · строки 63–63

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-947188"></a>

## IGeometryProcessing_MeshAutoUV::GenerateUVs

Source/Developer/GeometryProcessingInterfaces/Public/GeometryProcessingInterfaces/MeshAutoUV.h, строка 65 · prototype

```
void IGeometryProcessing_MeshAutoUV::GenerateUVs(FMeshDescription & InOutMesh,const FOptions & Options,FResults & ResultsOut)
```

Явное объявление · строки 65–65

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-947189"></a>

## IGeometryProcessing_MeshAutoUV::GetModularFeatureName

Source/Developer/GeometryProcessingInterfaces/Public/GeometryProcessingInterfaces/MeshAutoUV.h, строка 68 · function

```
const FName IGeometryProcessing_MeshAutoUV::GetModularFeatureName()
```

Возвращает результат TEXT с аргументами "GeometryProcessing_MeshAutoUV". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает TEXT("GeometryProcessing_MeshAutoUV")
```

<a id="sym-947190"></a>

## IGeometryProcessingInterfacesModule::GetApproximateActorsImplementation

Source/Developer/GeometryProcessingInterfaces/Public/IGeometryProcessingInterfacesModule.h, строка 31 · prototype

```
IGeometryProcessing_ApproximateActors * IGeometryProcessingInterfacesModule::GetApproximateActorsImplementation()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947191"></a>

## IGeometryProcessingInterfacesModule::GetMeshAutoUVImplementation

Source/Developer/GeometryProcessingInterfaces/Public/IGeometryProcessingInterfacesModule.h, строка 36 · prototype

```
IGeometryProcessing_MeshAutoUV * IGeometryProcessingInterfacesModule::GetMeshAutoUVImplementation()
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947192"></a>

## IMPLEMENT_MODULE

Source/Developer/GraphColor/Private/GraphColor.cpp, строка 9 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,GraphColor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-947193"></a>

## GraphColorMesh

Source/Developer/GraphColor/Private/GraphColor.cpp, строка 11 · function

```
void GraphColorMesh(TArray<uint8> & VertColors,const TArray<uint32> & Indexes)
```

AST · строки 11–39

```
13 Объявляет — graphP Graph = gp_New();
14 Объявляет — int r = gp_InitGraph( Graph, VertColors.Num() );
16 Цикл — for( int i = 0; i < Indexes.Num(); i += 3 )
18   Цикл — for( int k = 0; k < 3; k++ )
20     Объявляет — uint32 k1 = (1 << k) & 3;
22     Объявляет — int u = gp_GetFirstVertex( Graph ) + Indexes[ i + k ];
23     Объявляет — int v = gp_GetFirstVertex( Graph ) + Indexes[ i + k1 ];
25     Если ( !gp_IsNeighbor( Graph, u, v ) )
27       Записывает в r значение gp_AddEdge( Graph, u, 0, v, 0 )
28       Вызывает check( r == OK )
33 Записывает в r значение gp_ColorVertices( Graph )
34 Вызывает check( r == OK )
36 Вызывает gp_CopyColors( Graph, VertColors.GetData() )
38 Вызывает gp_Free( &Graph )
```

<a id="sym-947194"></a>

## gp_New

Source/Developer/GraphColor/Private/graph.h, строка 59 · prototype

```
graphP gp_New()
```

[Разбор связанной реализации](symbols-0948.md#sym-947302)

<a id="sym-947195"></a>

## gp_InitGraph

Source/Developer/GraphColor/Private/graph.h, строка 61 · prototype

```
int gp_InitGraph(graphP theGraph,int N)
```

[Разбор связанной реализации](symbols-0948.md#sym-947304)

<a id="sym-947196"></a>

## gp_ReinitializeGraph

Source/Developer/GraphColor/Private/graph.h, строка 62 · prototype

```
void gp_ReinitializeGraph(graphP theGraph)
```

Реализация для этой записи пока не установлена.

<a id="sym-947197"></a>

## gp_CopyAdjacencyLists

Source/Developer/GraphColor/Private/graph.h, строка 63 · prototype

```
int gp_CopyAdjacencyLists(graphP dstGraph,graphP srcGraph)
```

Реализация для этой записи пока не установлена.

<a id="sym-947198"></a>

## gp_CopyGraph

Source/Developer/GraphColor/Private/graph.h, строка 64 · prototype

```
int gp_CopyGraph(graphP dstGraph,graphP srcGraph)
```

[Разбор связанной реализации](symbols-0948.md#sym-947314)

<a id="sym-947199"></a>

## gp_Free

Source/Developer/GraphColor/Private/graph.h, строка 66 · prototype

```
void gp_Free(graphP * pGraph)
```

[Разбор связанной реализации](symbols-0948.md#sym-947313)

<a id="sym-947200"></a>

## gp_IsNeighbor

Source/Developer/GraphColor/Private/graph.h, строка 68 · prototype

```
int gp_IsNeighbor(graphP theGraph,int u,int v)
```

[Разбор связанной реализации](symbols-0948.md#sym-947315)

<a id="sym-947201"></a>

## gp_GetNeighborEdgeRecord

Source/Developer/GraphColor/Private/graph.h, строка 69 · prototype

```
int gp_GetNeighborEdgeRecord(graphP theGraph,int u,int v)
```

[Разбор связанной реализации](symbols-0948.md#sym-947316)

<a id="sym-947202"></a>

## gp_GetVertexDegree

Source/Developer/GraphColor/Private/graph.h, строка 70 · prototype

```
int gp_GetVertexDegree(graphP theGraph,int v)
```

[Разбор связанной реализации](symbols-0948.md#sym-947317)

<a id="sym-947203"></a>

## gp_GetArcCapacity

Source/Developer/GraphColor/Private/graph.h, строка 72 · prototype

```
int gp_GetArcCapacity(graphP theGraph)
```

[Разбор связанной реализации](symbols-0948.md#sym-947308)

<a id="sym-947204"></a>

## gp_EnsureArcCapacity

Source/Developer/GraphColor/Private/graph.h, строка 73 · prototype

```
int gp_EnsureArcCapacity(graphP theGraph,int requiredArcCapacity)
```

[Разбор связанной реализации](symbols-0948.md#sym-947309)

<a id="sym-947205"></a>

## gp_AddEdge

Source/Developer/GraphColor/Private/graph.h, строка 75 · prototype

```
int gp_AddEdge(graphP theGraph,int u,int ulink,int v,int vlink)
```

[Разбор связанной реализации](symbols-0948.md#sym-947320)

<a id="sym-947206"></a>

## gp_HideEdge

Source/Developer/GraphColor/Private/graph.h, строка 77 · prototype

```
void gp_HideEdge(graphP theGraph,int e)
```

[Разбор связанной реализации](symbols-0948.md#sym-947322)

<a id="sym-947207"></a>

## gp_RestoreEdge

Source/Developer/GraphColor/Private/graph.h, строка 78 · prototype

```
void gp_RestoreEdge(graphP theGraph,int e)
```

[Разбор связанной реализации](symbols-0948.md#sym-947324)

<a id="sym-947208"></a>

## gp_HideVertex

Source/Developer/GraphColor/Private/graph.h, строка 79 · prototype

```
int gp_HideVertex(graphP theGraph,int vertex)
```

[Разбор связанной реализации](symbols-0948.md#sym-947326)

<a id="sym-947209"></a>

## gp_ContractEdge

Source/Developer/GraphColor/Private/graph.h, строка 81 · prototype

```
int gp_ContractEdge(graphP theGraph,int e)
```

[Разбор связанной реализации](symbols-0948.md#sym-947328)

<a id="sym-947210"></a>

## gp_IdentifyVertices

Source/Developer/GraphColor/Private/graph.h, строка 82 · prototype

```
int gp_IdentifyVertices(graphP theGraph,int u,int v,int eBefore)
```

[Разбор связанной реализации](symbols-0948.md#sym-947329)

<a id="sym-947211"></a>

## gp_RestoreVertices

Source/Developer/GraphColor/Private/graph.h, строка 83 · prototype

```
int gp_RestoreVertices(graphP theGraph)
```

[Разбор связанной реализации](symbols-0948.md#sym-947333)

<a id="sym-947212"></a>

## _ClearVertexVisitedFlags

Source/Developer/GraphColor/Private/graphColorVertices.cpp, строка 59 · prototype

```
void _ClearVertexVisitedFlags(graphP theGraph,int)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 142](symbols-0948.md#sym-947220) · [строка 346](symbols-0948.md#sym-947310)

<a id="sym-947213"></a>

## _TestSubgraph

Source/Developer/GraphColor/Private/graphColorVertices.cpp, строка 60 · prototype

```
int _TestSubgraph(graphP theSubgraph,graphP theGraph)
```

Реализация для этой записи пока не установлена.

<a id="sym-947214"></a>

## _AddVertexToDegList

Source/Developer/GraphColor/Private/graphColorVertices.cpp, строка 64 · prototype

```
void _AddVertexToDegList(ColorVerticesContext * context,graphP theGraph,int v,int deg)
```

[Разбор связанной реализации](symbols-0948.md#sym-947221)

<a id="sym-947215"></a>

## _RemoveVertexFromDegList

Source/Developer/GraphColor/Private/graphColorVertices.cpp, строка 65 · prototype

```
void _RemoveVertexFromDegList(ColorVerticesContext * context,graphP theGraph,int v,int deg)
```

[Разбор связанной реализации](symbols-0948.md#sym-947225)

<a id="sym-947216"></a>

## _AssignColorToVertex

Source/Developer/GraphColor/Private/graphColorVertices.cpp, строка 66 · prototype

```
int _AssignColorToVertex(ColorVerticesContext * context,graphP theGraph,int v)
```

[Разбор связанной реализации](symbols-0948.md#sym-947227)

<a id="sym-947217"></a>

## _GetVertexToReduce

Source/Developer/GraphColor/Private/graphColorVertices.cpp, строка 70 · prototype

```
int _GetVertexToReduce(ColorVerticesContext * context,graphP theGraph)
```

[Разбор связанной реализации](symbols-0948.md#sym-947226)

<a id="sym-947218"></a>

## _IsConstantTimeContractible

Source/Developer/GraphColor/Private/graphColorVertices.cpp, строка 71 · prototype

```
int _IsConstantTimeContractible(ColorVerticesContext * context,int v)
```

[Разбор связанной реализации](symbols-0948.md#sym-947223)

<a id="sym-947219"></a>

## _GetContractibleNeighbors

Source/Developer/GraphColor/Private/graphColorVertices.cpp, строка 72 · prototype

```
int _GetContractibleNeighbors(ColorVerticesContext * context,int v,int * pu,int * pw)
```

[Разбор связанной реализации](symbols-0948.md#sym-947224)

<a id="sym-947220"></a>

## gp_ColorVertices

Source/Developer/GraphColor/Private/graphColorVertices.cpp, строка 93 · function

```
int gp_ColorVertices(graphP theGraph)
```

AST · строки 93–179

```
96 Вызывает CA_ASSUME(theGraph)
97 Вызывает CA_ASSUME(theGraph->E)
98 Вызывает CA_ASSUME(theGraph->V)
100 Объявляет — ColorVerticesContext *context = NULL;
101 Объявляет — int v, deg;
102 Объявляет — int u=0, w=0, contractible;
105 Если (gp_AttachColorVertices(theGraph) != OK)
106   Возвращает NOTOK
113 Если (sp_NonEmpty(theGraph->theStack))
114   Возвращает NOTOK
116 Если (sp_GetCapacity(theGraph->theStack) < 7*theGraph->N + theGraph->M)
118   Объявляет — stackP newStack = sp_New(7*theGraph->N + theGraph->M);
119   Если (newStack == NULL)
120     Возвращает NOTOK
121   Вызывает sp_Free(&theGraph->theStack)
122   Записывает в theGraph->theStack значение newStack
126 Вызывает gp_FindExtension(theGraph, COLORVERTICES_ID, (void **)&context)
132 Цикл — for (v = gp_GetFirstVertex(theGraph); gp_VertexInRange(theGraph, v); v++)
134   Записывает в deg значение gp_GetVertexDegree(theGraph, v)
135   Вызывает _AddVertexToDegList(context, theGraph, v, deg)
137   Если (deg == 0)
138     Записывает в context->color[v] значение 0
142 Вызывает _ClearVertexVisitedFlags(theGraph, FALSE)
145 Цикл с условием — while (context->numVerticesToReduce > 0)
147   Записывает в v значение _GetVertexToReduce(context, theGraph)
150   Записывает в contractible значение _GetContractibleNeighbors(context, v, &u, &w)
155   Если (gp_HideVertex(theGraph, v) != OK)
156     Возвращает NOTOK
159   Если (contractible)
161     Если (gp_IdentifyVertices(theGraph, u, w, NIL) != OK)
162       Возвращает NOTOK
168 Записывает в context->colorDetector значение (int *) calloc(theGraph->N, sizeof(int))
169 Если (context->colorDetector == NULL)
170   Возвращает NOTOK
172 Если (gp_RestoreVertices(theGraph) != OK)
173   Возвращает NOTOK
175 Вызывает free(context->colorDetector)
176 Записывает в context->colorDetector значение NULL
178 Возвращает OK
```

<a id="sym-947221"></a>

## _AddVertexToDegList

Source/Developer/GraphColor/Private/graphColorVertices.cpp, строка 198 · function

```
void _AddVertexToDegList(ColorVerticesContext * context,graphP theGraph,int v,int deg)
```

AST · строки 198–210

```
200 Если (deg > 0)
202   Если (_IsConstantTimeContractible(context, v))
203     Записывает в context->degListHeads[deg] значение LCPrepend(context->degLists, context->degListHeads[deg], v)
204   Иначе
205     Записывает в context->degListHeads[deg] значение LCAppend(context->degLists, context->degListHeads[deg], v)
207   Операция — context->numVerticesToReduce++
209 Записывает в context->degree[v] значение deg
```

<a id="sym-947222"></a>

## _GetVertexDegree

Source/Developer/GraphColor/Private/graphColorVertices.cpp, строка 216 · function

```
int _GetVertexDegree(ColorVerticesContext * context,int v)
```

Возвращает результат индексирования context->degree значением v. Проверка допустимости индекса внутри оператора [] зависит от типа context->degree.

AST · строки 216–225

```
218 Возвращает context->degree[v]
```

<a id="sym-947223"></a>

## _IsConstantTimeContractible

Source/Developer/GraphColor/Private/graphColorVertices.cpp, строка 234 · function

```
int _IsConstantTimeContractible(ColorVerticesContext * context,int v)
```

AST · строки 234–238

```
236 Объявляет — int u, w;
237 Возвращает _GetContractibleNeighbors(context, v, &u, &w)
```

<a id="sym-947224"></a>

## _GetContractibleNeighbors

Source/Developer/GraphColor/Private/graphColorVertices.cpp, строка 282 · function

```
int _GetContractibleNeighbors(ColorVerticesContext * context,int v,int * pu,int * pw)
```

AST · строки 282–318

```
285 Объявляет — int lowDegreeNeighbors[5], i, j, n=0, e;
286 Объявляет — graphP theGraph = context->theGraph;
289 Вызывает CA_ASSUME(theGraph)
290 Вызывает CA_ASSUME(theGraph->E)
291 Вызывает CA_ASSUME(theGraph->V)
294 Если (_GetVertexDegree(context, v) != 5)
295   Возвращает FALSE
296 Если (gp_GetVertexDegree(context->theGraph, v) != 5)
297   Возвращает FALSE
300 Цикл — for( e = gp_GetFirstArc(theGraph, v); gp_IsArc(e); e = gp_GetNextArc(theGraph, e) )
302   Если (_GetVertexDegree(context, gp_GetNeighbor(theGraph, e)) <= 7)
303     Записывает в lowDegreeNeighbors[n++] значение gp_GetNeighbor(theGraph, e)
307 Цикл — for (i=0; i < (n-1); i++)
308   Цикл — for (j=i+1; j < n; j++)
309     Если (!gp_IsNeighbor(theGraph, lowDegreeNeighbors[i], lowDegreeNeighbors[j]))
311       Записывает в *pu значение lowDegreeNeighbors[i]
312       Записывает в *pw значение lowDegreeNeighbors[j]
313       Возвращает TRUE
317 Возвращает FALSE
```

<a id="sym-947225"></a>

## _RemoveVertexFromDegList

Source/Developer/GraphColor/Private/graphColorVertices.cpp, строка 325 · function

```
void _RemoveVertexFromDegList(ColorVerticesContext * context,graphP theGraph,int v,int deg)
```

AST · строки 325–332

```
327 Если (deg > 0)
329   Записывает в context->degListHeads[deg] значение LCDelete(context->degLists, context->degListHeads[deg], v)
330   Операция — context->numVerticesToReduce--
```

<a id="sym-947226"></a>

## _GetVertexToReduce

Source/Developer/GraphColor/Private/graphColorVertices.cpp, строка 338 · function

```
int _GetVertexToReduce(ColorVerticesContext * context,graphP theGraph)
```

AST · строки 338–353

```
340 Объявляет — int v = NIL, deg;
342 Цикл — for (deg = 1; deg < theGraph->N; deg++)
344   Если (gp_IsVertex(context->degListHeads[deg]))
347     Записывает в v значение context->degListHeads[deg]
348     Выходит из ближайшего цикла или switch — break;
352 Возвращает v
```

<a id="sym-947227"></a>

## _AssignColorToVertex

Source/Developer/GraphColor/Private/graphColorVertices.cpp, строка 359 · function

```
int _AssignColorToVertex(ColorVerticesContext * context,graphP theGraph,int v)
```

AST · строки 359–405

```
362 Вызывает CA_ASSUME(theGraph)
363 Вызывает CA_ASSUME(theGraph->E)
364 Вызывает CA_ASSUME(theGraph->V)
366 Объявляет — int e, w, color;
369 Записывает в e значение gp_GetFirstArc(theGraph, v)
370 Цикл с условием — while (gp_IsArc(e))
372   Записывает в w значение gp_GetNeighbor(theGraph, e)
373   Записывает в context->colorDetector[context->color[w]] значение 1
375   Записывает в e значение gp_GetNextArc(theGraph, e)
380 Цикл — for (color = 0; color < theGraph->N; color++)
382   Если (context->colorDetector[color] == 0)
384     Записывает в context->color[v] значение color
385     Если (context->highestColorUsed < color)
386       Записывает в context->highestColorUsed значение color
387     Выходит из ближайшего цикла или switch — break;
391 Если (context->color[v] < 0)
392   Возвращает NOTOK
395 Записывает в e значение gp_GetFirstArc(theGraph, v)
396 Цикл с условием — while (gp_IsArc(e))
398   Записывает в w значение gp_GetNeighbor(theGraph, e)
399   Записывает в context->colorDetector[context->color[w]] значение 0
401   Записывает в e значение gp_GetNextArc(theGraph, e)
404 Возвращает OK
```

<a id="sym-947228"></a>

## gp_GetNumColorsUsed

Source/Developer/GraphColor/Private/graphColorVertices.cpp, строка 411 · function

```
int gp_GetNumColorsUsed(graphP theGraph)
```

AST · строки 411–415

```
413 Объявляет — ColorVerticesContext *context = (ColorVerticesContext *) gp_GetExtension(theGraph, COLORVERTICES_ID);
414 Возвращает context == NULL ? 0 : context->highestColorUsed+1
```

<a id="sym-947229"></a>

## gp_CopyColors

Source/Developer/GraphColor/Private/graphColorVertices.cpp, строка 419 · function

```
void gp_CopyColors(graphP theGraph,unsigned char * colors)
```

AST · строки 419–433

```
422 Вызывает CA_ASSUME(theGraph)
423 Вызывает CA_ASSUME(theGraph->E)
424 Вызывает CA_ASSUME(theGraph->V)
426 Объявляет — ColorVerticesContext *context = (ColorVerticesContext *) gp_GetExtension(theGraph, COLORVERTICES_ID);
428 Цикл — for ( int v = gp_GetFirstVertex(theGraph); gp_VertexInRange(theGraph, v); v++)
430   Объявляет — int i = v - gp_GetFirstVertex(theGraph);
431   Записывает в colors[i] значение (unsigned char)context->color[v]
```

<a id="sym-947230"></a>

## gp_AttachColorVertices

Source/Developer/GraphColor/Private/graphColorVertices.h, строка 56 · prototype

```
int gp_AttachColorVertices(graphP theGraph)
```

[Разбор связанной реализации](symbols-0948.md#sym-947251)

<a id="sym-947231"></a>

## gp_DetachColorVertices

Source/Developer/GraphColor/Private/graphColorVertices.h, строка 57 · prototype

```
int gp_DetachColorVertices(graphP theGraph)
```

[Разбор связанной реализации](symbols-0948.md#sym-947252)

<a id="sym-947232"></a>

## gp_ColorVertices

Source/Developer/GraphColor/Private/graphColorVertices.h, строка 59 · prototype

```
int gp_ColorVertices(graphP theGraph)
```

[Разбор связанной реализации](symbols-0948.md#sym-947220)

<a id="sym-947233"></a>

## gp_GetNumColorsUsed

Source/Developer/GraphColor/Private/graphColorVertices.h, строка 60 · prototype

```
int gp_GetNumColorsUsed(graphP theGraph)
```

[Разбор связанной реализации](symbols-0948.md#sym-947228)

<a id="sym-947234"></a>

## gp_CopyColors

Source/Developer/GraphColor/Private/graphColorVertices.h, строка 62 · prototype

```
void gp_CopyColors(graphP theGraph,unsigned char * Colors)
```

[Разбор связанной реализации](symbols-0948.md#sym-947229)

<a id="sym-947235"></a>

## _AddVertexToDegList

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 55 · prototype

```
void _AddVertexToDegList(ColorVerticesContext * context,graphP theGraph,int v,int deg)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 135](symbols-0948.md#sym-947220) · [строка 406](symbols-0948.md#sym-947259) · [строка 459](symbols-0948.md#sym-947260)

<a id="sym-947236"></a>

## _RemoveVertexFromDegList

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 56 · prototype

```
void _RemoveVertexFromDegList(ColorVerticesContext * context,graphP theGraph,int v,int deg)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 395](symbols-0948.md#sym-947259) · [строка 454](symbols-0948.md#sym-947260)

<a id="sym-947237"></a>

## _AssignColorToVertex

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 57 · prototype

```
int _AssignColorToVertex(ColorVerticesContext * context,graphP theGraph,int v)
```

Реализация для этой записи пока не установлена.

<a id="sym-947238"></a>

## _GetVertexDegree

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 58 · prototype

```
int _GetVertexDegree(ColorVerticesContext * context,int v)
```

Реализация для этой записи пока не установлена.

<a id="sym-947239"></a>

## _ColorVertices_ClearStructures

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 62 · prototype

```
void _ColorVertices_ClearStructures(ColorVerticesContext * context)
```

[Разбор связанной реализации](symbols-0948.md#sym-947253)

<a id="sym-947240"></a>

## _ColorVertices_CreateStructures

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 63 · prototype

```
int _ColorVertices_CreateStructures(ColorVerticesContext * context)
```

[Разбор связанной реализации](symbols-0948.md#sym-947254)

<a id="sym-947241"></a>

## _ColorVertices_InitStructures

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 64 · prototype

```
int _ColorVertices_InitStructures(ColorVerticesContext * context)
```

[Разбор связанной реализации](symbols-0948.md#sym-947255)

<a id="sym-947242"></a>

## _ColorVertices_InitGraph

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 68 · prototype

```
int _ColorVertices_InitGraph(graphP theGraph,int N)
```

[Разбор связанной реализации](symbols-0948.md#sym-947258)

<a id="sym-947243"></a>

## _ColorVertices_ReinitializeGraph

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 69 · prototype

```
void _ColorVertices_ReinitializeGraph(graphP theGraph)
```

Реализация для этой записи пока не установлена.

<a id="sym-947244"></a>

## _ColorVertices_ReadPostprocess

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 71 · prototype

```
int _ColorVertices_ReadPostprocess(graphP theGraph,void * extraData,long extraDataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-947245"></a>

## _ColorVertices_WritePostprocess

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 72 · prototype

```
int _ColorVertices_WritePostprocess(graphP theGraph,void ** pExtraData,long * pExtraDataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-947246"></a>

## _ColorVertices_HideEdge

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 74 · prototype

```
void _ColorVertices_HideEdge(graphP theGraph,int e)
```

[Разбор связанной реализации](symbols-0948.md#sym-947259)

<a id="sym-947247"></a>

## _ColorVertices_IdentifyVertices

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 75 · prototype

```
int _ColorVertices_IdentifyVertices(graphP theGraph,int u,int v,int eBefore)
```

[Разбор связанной реализации](symbols-0948.md#sym-947260)

<a id="sym-947248"></a>

## _ColorVertices_RestoreVertex

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 76 · prototype

```
int _ColorVertices_RestoreVertex(graphP theGraph)
```

[Разбор связанной реализации](symbols-0948.md#sym-947261)

<a id="sym-947249"></a>

## _ColorVertices_DupContext

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 80 · prototype

```
void * _ColorVertices_DupContext(void * pContext,void * theGraph)
```

[Разбор связанной реализации](symbols-0948.md#sym-947256)

<a id="sym-947250"></a>

## _ColorVertices_FreeContext

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 81 · prototype

```
void _ColorVertices_FreeContext(void *)
```

[Разбор связанной реализации](symbols-0948.md#sym-947257)

<a id="sym-947251"></a>

## gp_AttachColorVertices

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 110 · function

```
int gp_AttachColorVertices(graphP theGraph)
```

AST · строки 110–177

```
112 Объявляет — ColorVerticesContext *context = NULL;
116 Вызывает gp_FindExtension(theGraph, COLORVERTICES_ID, (void **)&context)
117 Если (context != NULL)
119   Возвращает OK
123 Записывает в context значение (ColorVerticesContext *) malloc(sizeof(ColorVerticesContext))
124 Если (context == NULL)
126   Возвращает NOTOK
130 Записывает в context->initialized значение 0
133 Записывает в context->theGraph значение theGraph
138 Вызывает memset(&context->functions, 0, sizeof(graphFunctionTable))
140 Записывает в context->functions.fpInitGraph значение _ColorVertices_InitGraph
142 Записывает в context->functions.fpHideEdge значение _ColorVertices_HideEdge
143 Записывает в context->functions.fpIdentifyVertices значение _ColorVertices_IdentifyVertices
144 Записывает в context->functions.fpRestoreVertex значение _ColorVertices_RestoreVertex
146 Вызывает _ColorVertices_ClearStructures(context)
150 Если (gp_AddExtension(theGraph, &COLORVERTICES_ID, (void **) context, _ColorVertices_DupContext, _ColorVertices_FreeContext, &context->functions) != OK)
154   Вызывает _ColorVertices_FreeContext(context)
155   Возвращает NOTOK
166 Если (theGraph->N > 0)
168   Если (_ColorVertices_CreateStructures(context) != OK || _ColorVertices_InitStructures(context) != OK)
171     Вызывает _ColorVertices_FreeContext(context)
172     Возвращает NOTOK
176 Возвращает OK
```

<a id="sym-947252"></a>

## gp_DetachColorVertices

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 183 · function

```
int gp_DetachColorVertices(graphP theGraph)
```

Возвращает результат gp_RemoveExtension с аргументами theGraph, COLORVERTICES_ID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает gp_RemoveExtension(theGraph, COLORVERTICES_ID)
```

<a id="sym-947253"></a>

## _ColorVertices_ClearStructures

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 192 · function

```
void _ColorVertices_ClearStructures(ColorVerticesContext * context)
```

AST · строки 192–233

```
194 Если (!context->initialized)
198   Записывает в context->degLists значение NULL
199   Записывает в context->degListHeads значение NULL
200   Записывает в context->degree значение NULL
201   Записывает в context->color значение NULL
202   Записывает в context->numVerticesToReduce значение 0
203   Записывает в context->highestColorUsed значение -1
204   Записывает в context->colorDetector значение NULL
206   Записывает в context->initialized значение 1
208 Иначе
210   Если (context->degLists != NULL)
212     Вызывает LCFree(&context->degLists)
214   Если (context->degListHeads != NULL)
216     Вызывает free(context->degListHeads)
217     Записывает в context->degListHeads значение NULL
219   Если (context->degree != NULL)
221     Вызывает free(context->degree)
222     Записывает в context->degree значение NULL
224   Если (context->color != NULL)
226     Вызывает free(context->color)
227     Записывает в context->color значение NULL
229   Записывает в context->numVerticesToReduce значение 0
230   Записывает в context->highestColorUsed значение -1
231   Записывает в context->colorDetector значение NULL
```

<a id="sym-947254"></a>

## _ColorVertices_CreateStructures

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 240 · function

```
int _ColorVertices_CreateStructures(ColorVerticesContext * context)
```

AST · строки 240–276

```
242 Объявляет — graphP theGraph = context->theGraph;
244 Если (theGraph->N <= 0 || theGraph->N == INT_MAX)
246   Возвращает NOTOK
249 Объявляет — int VIsize = gp_PrimaryVertexIndexBound(theGraph);
250 Объявляет — int v;
252 Если ((context->degLists = LCNew(VIsize)) == NULL || (context->degListHeads = (int *) malloc(VIsize*sizeof(int))) == NULL || (context->degree = (int *) malloc(VIsize*sizeof(int))) == NULL || (context->color = (int *) malloc(VIsize*sizeof(int))) == NULL )
258   Возвращает NOTOK
262 Вызывает check(VIsize == gp_GetFirstVertex(theGraph) + theGraph->N)
264 Цикл — for (v = gp_GetFirstVertex(theGraph); v < VIsize; v++)
266   Записывает в context->degListHeads[v] значение NIL
267   Записывает в context->degree[v] значение 0
268   Записывает в context->color[v] значение 0
271 Записывает в context->numVerticesToReduce значение 0
272 Записывает в context->highestColorUsed значение -1
273 Записывает в context->colorDetector значение NULL
275 Возвращает OK
```

<a id="sym-947255"></a>

## _ColorVertices_InitStructures

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 284 · function

```
int _ColorVertices_InitStructures(ColorVerticesContext * context)
```

AST · строки 284–287

```
286 Возвращает OK
```

<a id="sym-947256"></a>

## _ColorVertices_DupContext

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 293 · function

```
void * _ColorVertices_DupContext(void * pContext,void * pGraph)
```

AST · строки 293–331

```
295 Объявляет — ColorVerticesContext *context = (ColorVerticesContext *) pContext;
296 Объявляет — ColorVerticesContext *newContext = (ColorVerticesContext *) malloc(sizeof(ColorVerticesContext));
297 Объявляет — graphP theGraph = (graphP) pGraph;
299 Если (newContext != NULL)
301   Записывает в *newContext значение *context
302   Записывает в newContext->theGraph значение theGraph
304   Записывает в newContext->initialized значение 0
305   Вызывает _ColorVertices_ClearStructures(newContext)
306   Если (theGraph->N > 0)
308     Объявляет — int v;
310     Если (_ColorVertices_CreateStructures(newContext) != OK)
312       Вызывает _ColorVertices_FreeContext(newContext)
313       Возвращает NULL
317     Вызывает LCCopy(newContext->degLists, context->degLists)
318     Цикл — for (v = gp_GetFirstVertex(theGraph); gp_VertexInRange(theGraph, v); v++)
320       Записывает в newContext->degListHeads[v] значение context->degListHeads[v]
321       Записывает в newContext->degree[v] значение context->degree[v]
322       Записывает в newContext->color[v] значение context->color[v]
324     Записывает в newContext->numVerticesToReduce значение context->numVerticesToReduce
325     Записывает в newContext->highestColorUsed значение context->highestColorUsed
326     Записывает в newContext->colorDetector значение NULL
330 Возвращает newContext
```

<a id="sym-947257"></a>

## _ColorVertices_FreeContext

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 337 · function

```
void _ColorVertices_FreeContext(void * pContext)
```

AST · строки 337–343

```
339 Объявляет — ColorVerticesContext *context = (ColorVerticesContext *) pContext;
341 Вызывает _ColorVertices_ClearStructures(context)
342 Вызывает free(pContext)
```

<a id="sym-947258"></a>

## _ColorVertices_InitGraph

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 348 · function

```
int _ColorVertices_InitGraph(graphP theGraph,int N)
```

AST · строки 348–369

```
350 Объявляет — ColorVerticesContext *context = NULL;
351 Вызывает gp_FindExtension(theGraph, COLORVERTICES_ID, (void **)&context)
353 Если (context == NULL)
355   Возвращает NOTOK
358 Записывает в theGraph->N значение N
359 Если (theGraph->arcCapacity == 0)
360   Записывает в theGraph->arcCapacity значение 2*DEFAULT_EDGE_LIMIT*N
362 Если (_ColorVertices_CreateStructures(context) != OK || _ColorVertices_InitStructures(context) != OK)
364   Возвращает NOTOK
366 Вызывает context->functions.fpInitGraph(theGraph, N)
368 Возвращает OK
```

<a id="sym-947259"></a>

## _ColorVertices_HideEdge

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 378 · function

```
void _ColorVertices_HideEdge(graphP theGraph,int e)
```

AST · строки 378–409

```
380 Объявляет — ColorVerticesContext *context = (ColorVerticesContext *) gp_GetExtension(theGraph, COLORVERTICES_ID);
382 Если (context != NULL)
384   Объявляет — int u, v, udeg, vdeg;
387   Записывает в u значение gp_GetNeighbor(theGraph, e)
388   Записывает в v значение gp_GetNeighbor(theGraph, gp_GetTwinArc(theGraph, e))
391   Записывает в udeg значение _GetVertexDegree(context, u)
392   Записывает в vdeg значение _GetVertexDegree(context, v)
395   Вызывает _RemoveVertexFromDegList(context, theGraph, u, udeg)
396   Вызывает _RemoveVertexFromDegList(context, theGraph, v, vdeg)
399   Вызывает context->functions.fpHideEdge(theGraph, e)
402   Операция — udeg--
403   Операция — vdeg--
406   Вызывает _AddVertexToDegList(context, theGraph, u, udeg)
407   Вызывает _AddVertexToDegList(context, theGraph, v, vdeg)
```

<a id="sym-947260"></a>

## _ColorVertices_IdentifyVertices

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 423 · function

```
int _ColorVertices_IdentifyVertices(graphP theGraph,int u,int v,int eBefore)
```

AST · строки 423–466

```
425 Объявляет — ColorVerticesContext *context = (ColorVerticesContext *) gp_GetExtension(theGraph, COLORVERTICES_ID);
427 Если (context != NULL)
429   Объявляет — int e_v_last, e_v_first;
434   Если (context->functions.fpIdentifyVertices(theGraph, u, v, eBefore) != OK)
435     Возвращает NOTOK
440   Записывает в e_v_first значение sp_Get(theGraph->theStack, sp_GetCurrentSize(theGraph->theStack)-4)
441   Записывает в e_v_last значение sp_Get(theGraph->theStack, sp_GetCurrentSize(theGraph->theStack)-5)
445   Если (gp_IsArc(e_v_first))
447     Объявляет — int e, K, degu;
449     Цикл — for (e=e_v_first, K=1; e != e_v_last; e=gp_GetNextArc(theGraph, e))
450       Операция — K++
454     Вызывает _RemoveVertexFromDegList(context, theGraph, v, K)
457     Записывает в degu значение gp_GetVertexDegree(theGraph, u)
458     Вызывает _RemoveVertexFromDegList(context, theGraph, u, degu-K)
459     Вызывает _AddVertexToDegList(context, theGraph, u, degu)
462   Возвращает OK
465 Возвращает NOTOK
```

<a id="sym-947261"></a>

## _ColorVertices_RestoreVertex

Source/Developer/GraphColor/Private/graphColorVertices_Extensions.cpp, строка 475 · function

```
int _ColorVertices_RestoreVertex(graphP theGraph)
```

AST · строки 475–513

```
477 Объявляет — ColorVerticesContext *context = (ColorVerticesContext *) gp_GetExtension(theGraph, COLORVERTICES_ID);
479 Если (context != NULL)
481   Объявляет — int u, v;
484   Записывает в u значение sp_Get(theGraph->theStack, sp_GetCurrentSize(theGraph->theStack)-2)
485   Записывает в v значение sp_Get(theGraph->theStack, sp_GetCurrentSize(theGraph->theStack)-1)
488   Если (context->functions.fpRestoreVertex(theGraph) != OK)
489     Возвращает NOTOK
493   Если (gp_IsNotVertex(u))
495     Если (_AssignColorToVertex(context, theGraph, v) != OK)
496       Возвращает NOTOK
498     Если (context->color[v] < 0)
499       Возвращает NOTOK
504   Иначе
506     Записывает в context->color[v] значение context->color[u]
509   Возвращает OK
512 Возвращает NOTOK
```

<a id="sym-947262"></a>

## _InitFunctionTable

Source/Developer/GraphColor/Private/graphExtensions.cpp, строка 60 · prototype

```
void _InitFunctionTable(graphP theGraph)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 575](symbols-0948.md#sym-947275) · [строка 112](symbols-0948.md#sym-947302)

<a id="sym-947263"></a>

## _FreeExtension

Source/Developer/GraphColor/Private/graphExtensions.cpp, строка 64 · prototype

```
void _FreeExtension(graphExtensionP extension)
```

[Разбор связанной реализации](symbols-0948.md#sym-947276)

<a id="sym-947264"></a>

## _OverloadFunctions

Source/Developer/GraphColor/Private/graphExtensions.cpp, строка 65 · prototype

```
void _OverloadFunctions(graphP theGraph,graphFunctionTableP functions)
```

[Разбор связанной реализации](symbols-0948.md#sym-947268)

<a id="sym-947265"></a>

## _FixupFunctionTables

Source/Developer/GraphColor/Private/graphExtensions.cpp, строка 66 · prototype

```
void _FixupFunctionTables(graphP theGraph,graphExtensionP curr)
```

[Разбор связанной реализации](symbols-0948.md#sym-947272)

<a id="sym-947266"></a>

## _FindNearestOverload

Source/Developer/GraphColor/Private/graphExtensions.cpp, строка 67 · prototype

```
graphExtensionP _FindNearestOverload(graphP theGraph,graphExtensionP target,int functionIndex)
```

[Разбор связанной реализации](symbols-0948.md#sym-947273)

<a id="sym-947267"></a>

## gp_AddExtension

Source/Developer/GraphColor/Private/graphExtensions.cpp, строка 238 · function

```
int gp_AddExtension(graphP theGraph,int * pModuleID,void * context,void * (* dupContext)(void *,void *),void (* freeContext)(void *),graphFunctionTableP functions)
```

AST · строки 238–288

```
245 Объявляет — graphExtensionP newExtension = NULL;
247 Если (theGraph == NULL || pModuleID == NULL || context == NULL || dupContext == NULL || freeContext == NULL || functions == NULL)
251   Возвращает NOTOK
255 Если (gp_FindExtension(theGraph, *pModuleID, NULL) == TRUE)
257   Возвращает NOTOK
261 Если (*pModuleID == 0)
263   Записывает в *pModuleID значение ++moduleIDGenerator
267 Если ((newExtension = (graphExtensionP) malloc(sizeof(graphExtension))) == NULL)
269   Возвращает NOTOK
273 Записывает в newExtension->moduleID значение *pModuleID
274 Записывает в newExtension->context значение context
275 Записывает в newExtension->dupContext значение dupContext
276 Записывает в newExtension->freeContext значение freeContext
277 Записывает в newExtension->functions значение functions
279 Вызывает _OverloadFunctions(theGraph, functions)
282 Записывает в newExtension->next значение (struct graphExtension *) theGraph->extensions
283 Записывает в theGraph->extensions значение newExtension
286 Возвращает OK
```

<a id="sym-947268"></a>

## _OverloadFunctions

Source/Developer/GraphColor/Private/graphExtensions.cpp, строка 306 · function

```
void _OverloadFunctions(graphP theGraph,graphFunctionTableP functions)
```

AST · строки 306–322

```
308 Объявляет — void **graphFunctionTable = (void **) &theGraph->functions;
309 Объявляет — void **newFunctionTable = (void **) functions;
310 Объявляет — int numFunctions = sizeof(theGraph->functions) / sizeof(void *);
311 Объявляет — int K;
313 Цикл — for (K = 0; K < numFunctions; K++)
315   Если (newFunctionTable[K] != NULL)
317     Объявляет — void *fp = graphFunctionTable[K];
318     Записывает в graphFunctionTable[K] значение newFunctionTable[K]
319     Записывает в newFunctionTable[K] значение fp
```

<a id="sym-947269"></a>

## gp_FindExtension

Source/Developer/GraphColor/Private/graphExtensions.cpp, строка 338 · function

```
int gp_FindExtension(graphP theGraph,int moduleID,void ** pContext)
```

AST · строки 338–369

```
340 Объявляет — graphExtensionP first = NULL, next = NULL;
342 Если (pContext != NULL)
344   Записывает в *pContext значение NULL
347 Если (theGraph==NULL || moduleID==0)
349   Возвращает FALSE
352 Записывает в first значение theGraph->extensions
354 Цикл с условием — while (first != NULL)
356   Записывает в next значение (graphExtensionP) first->next
357   Если (first->moduleID == moduleID)
359     Если (pContext != NULL)
361       Записывает в *pContext значение first->context
363     Возвращает TRUE
365   Записывает в first значение next
368 Возвращает FALSE
```

<a id="sym-947270"></a>

## gp_GetExtension

Source/Developer/GraphColor/Private/graphExtensions.cpp, строка 391 · function

```
void * gp_GetExtension(graphP theGraph,int moduleID)
```

AST · строки 391–396

```
393 Объявляет — void *context = NULL;
394 Объявляет — int result = gp_FindExtension(theGraph, moduleID, &context);
395 Возвращает result ? context : NULL
```

<a id="sym-947271"></a>

## gp_RemoveExtension

Source/Developer/GraphColor/Private/graphExtensions.cpp, строка 405 · function

```
int gp_RemoveExtension(graphP theGraph,int moduleID)
```

AST · строки 405–444

```
407 Объявляет — graphExtensionP prev, curr, next;
409 Если (theGraph==NULL || moduleID==0)
410   Возвращает NOTOK
412 Записывает в prev значение NULL
413 Записывает в curr значение theGraph->extensions
414 Записывает в next значение NULL
416 Цикл с условием — while (curr != NULL)
418   Записывает в next значение (graphExtensionP) curr->next
420   Если (curr->moduleID == moduleID)
421     Выходит из ближайшего цикла или switch — break;
423   Записывает в prev значение curr
424   Записывает в curr значение next
430 Если (curr != NULL)
432   Вызывает _FixupFunctionTables(theGraph, curr)
435   Если (prev != NULL)
436     Записывает в prev->next значение (struct graphExtension *) next
437   Иначе
437     Записывает в theGraph->extensions значение next
440   Вызывает _FreeExtension(curr)
443 Возвращает OK
```

<a id="sym-947272"></a>

## _FixupFunctionTables

Source/Developer/GraphColor/Private/graphExtensions.cpp, строка 466 · function

```
void _FixupFunctionTables(graphP theGraph,graphExtensionP curr)
```

AST · строки 466–485

```
468 Объявляет — void **currFunctionTable = (void **) (curr->functions);
469 Объявляет — int numFunctions = sizeof(*(curr->functions)) / sizeof(void *);
470 Объявляет — int K;
472 Цикл — for (K = 0; K < numFunctions; K++)
474   Если (currFunctionTable[K] != NULL)
476     Объявляет — void **nearestOverloadFunctionTable = (void **) &theGraph->functions;
477     Объявляет — graphExtensionP pred = _FindNearestOverload(theGraph, curr, K);
479     Если (pred != NULL)
480       Записывает в nearestOverloadFunctionTable значение (void **) pred->functions
482     Записывает в nearestOverloadFunctionTable[K] значение currFunctionTable[K]
```

<a id="sym-947273"></a>

## _FindNearestOverload

Source/Developer/GraphColor/Private/graphExtensions.cpp, строка 491 · function

```
graphExtensionP _FindNearestOverload(graphP theGraph,graphExtensionP target,int functionIndex)
```

AST · строки 491–507

```
493 Объявляет — graphExtensionP curr = theGraph->extensions;
494 Объявляет — graphExtensionP found = NULL;
495 Объявляет — void **functionTable;
497 Цикл с условием — while (curr != target)
499   Записывает в functionTable значение (void **) curr->functions
500   Если (functionTable[functionIndex] != NULL)
501     Записывает в found значение curr
503   Записывает в curr значение (graphExtensionP) curr->next
506 Возвращает found
```

<a id="sym-947274"></a>

## gp_CopyExtensions

Source/Developer/GraphColor/Private/graphExtensions.cpp, строка 513 · function

```
int gp_CopyExtensions(graphP dstGraph,graphP srcGraph)
```

AST · строки 513–549

```
515 Объявляет — graphExtensionP next = NULL, newNext = NULL, newLast = NULL;
517 Если (srcGraph == NULL || dstGraph == NULL)
518   Возвращает NOTOK
520 Вызывает gp_FreeExtensions(dstGraph)
522 Записывает в next значение srcGraph->extensions
524 Цикл с условием — while (next != NULL)
526   Если ((newNext = (graphExtensionP) malloc(sizeof(graphExtension))) == NULL)
528     Вызывает gp_FreeExtensions(dstGraph)
529     Возвращает NOTOK
532   Записывает в newNext->moduleID значение next->moduleID
533   Записывает в newNext->context значение next->dupContext(next->context, dstGraph)
534   Записывает в newNext->dupContext значение next->dupContext
535   Записывает в newNext->freeContext значение next->freeContext
536   Записывает в newNext->functions значение next->functions
537   Записывает в newNext->next значение NULL
539   Если (newLast != NULL)
540     Записывает в newLast->next значение (struct graphExtension *) newNext
541   Иначе
542     Записывает в dstGraph->extensions значение newNext
544   Записывает в newLast значение newNext
545   Записывает в next значение (graphExtensionP) next->next
548 Возвращает OK
```

<a id="sym-947275"></a>

## gp_FreeExtensions

Source/Developer/GraphColor/Private/graphExtensions.cpp, строка 560 · function

```
void gp_FreeExtensions(graphP theGraph)
```

AST · строки 560–577

```
562 Если (theGraph != NULL)
564   Объявляет — graphExtensionP curr = theGraph->extensions;
565   Объявляет — graphExtensionP next = NULL;
567   Цикл с условием — while (curr != NULL)
569     Записывает в next значение (graphExtensionP) curr->next
570     Вызывает _FreeExtension(curr)
571     Записывает в curr значение next
574   Записывает в theGraph->extensions значение NULL
575   Вызывает _InitFunctionTable(theGraph)
```

<a id="sym-947276"></a>

## _FreeExtension

Source/Developer/GraphColor/Private/graphExtensions.cpp, строка 582 · function

```
void _FreeExtension(graphExtensionP extension)
```

AST · строки 582–589

```
584 Если (extension->context != NULL && extension->freeContext != NULL)
586   Вызывает extension->freeContext(extension->context)
588 Вызывает free(extension)
```

<a id="sym-947277"></a>

## gp_AddExtension

Source/Developer/GraphColor/Private/graphExtensions.h, строка 54 · prototype

```
int gp_AddExtension(graphP theGraph,int * pModuleID,void * context,void * (* dupContext)(void *,void *),void (* freeContext)(void *),graphFunctionTableP overloadTable)
```

[Разбор связанной реализации](symbols-0948.md#sym-947267)

<a id="sym-947278"></a>

## gp_FindExtension

Source/Developer/GraphColor/Private/graphExtensions.h, строка 61 · prototype

```
int gp_FindExtension(graphP theGraph,int moduleID,void ** pContext)
```

[Разбор связанной реализации](symbols-0948.md#sym-947269)

<a id="sym-947279"></a>

## gp_GetExtension

Source/Developer/GraphColor/Private/graphExtensions.h, строка 62 · prototype

```
void * gp_GetExtension(graphP theGraph,int moduleID)
```

[Разбор связанной реализации](symbols-0948.md#sym-947270)

<a id="sym-947280"></a>

## gp_RemoveExtension

Source/Developer/GraphColor/Private/graphExtensions.h, строка 64 · prototype

```
int gp_RemoveExtension(graphP theGraph,int moduleID)
```

[Разбор связанной реализации](symbols-0948.md#sym-947271)

<a id="sym-947281"></a>

## gp_CopyExtensions

Source/Developer/GraphColor/Private/graphExtensions.h, строка 66 · prototype

```
int gp_CopyExtensions(graphP dstGraph,graphP srcGraph)
```

[Разбор связанной реализации](symbols-0948.md#sym-947274)

<a id="sym-947282"></a>

## gp_FreeExtensions

Source/Developer/GraphColor/Private/graphExtensions.h, строка 68 · prototype

```
void gp_FreeExtensions(graphP theGraph)
```

[Разбор связанной реализации](symbols-0948.md#sym-947275)

<a id="sym-947283"></a>

## gp_AttachArc

Source/Developer/GraphColor/Private/graphStructures.h, строка 277 · prototype

```
void gp_AttachArc(graphP theGraph,int v,int e,int link,int newArc)
```

[Разбор связанной реализации](symbols-0948.md#sym-947318)

Комментарий исходника

```
Methods for attaching an arc into the adjacency list or detaching an arc from it.
The terms AddArc, InsertArc and DeleteArc are not used because the arcs are not
inserted or added to or deleted from storage (only whole edges are inserted or deleted)
```

<a id="sym-947284"></a>

## gp_DetachArc

Source/Developer/GraphColor/Private/graphStructures.h, строка 278 · prototype

```
void gp_DetachArc(graphP theGraph,int arc)
```

[Разбор связанной реализации](symbols-0948.md#sym-947319)

<a id="sym-947285"></a>

## _HideVertex

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 57 · prototype

```
int _HideVertex(graphP theGraph,int vertex)
```

[Разбор связанной реализации](symbols-0948.md#sym-947327)

<a id="sym-947286"></a>

## _HideEdge

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 58 · prototype

```
void _HideEdge(graphP theGraph,int arcPos)
```

[Разбор связанной реализации](symbols-0948.md#sym-947323)

<a id="sym-947287"></a>

## _RestoreEdge

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 59 · prototype

```
void _RestoreEdge(graphP theGraph,int arcPos)
```

Реализация для этой записи пока не установлена.

<a id="sym-947288"></a>

## _IdentifyVertices

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 60 · prototype

```
int _IdentifyVertices(graphP theGraph,int u,int v,int eBefore)
```

[Разбор связанной реализации](symbols-0948.md#sym-947330)

<a id="sym-947289"></a>

## _RestoreVertex

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 61 · prototype

```
int _RestoreVertex(graphP theGraph)
```

[Разбор связанной реализации](symbols-0948.md#sym-947332)

<a id="sym-947290"></a>

## _ClearVisitedFlags

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 67 · prototype

```
void _ClearVisitedFlags(graphP theGraph)
```

[Разбор связанной реализации](symbols-0948.md#sym-947310)

<a id="sym-947291"></a>

## _ClearVertexVisitedFlags

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 68 · prototype

```
void _ClearVertexVisitedFlags(graphP theGraph,int)
```

[Разбор связанной реализации](symbols-0948.md#sym-947311)

<a id="sym-947292"></a>

## _HideInternalEdges

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 70 · prototype

```
int _HideInternalEdges(graphP theGraph,int vertex)
```

Реализация для этой записи пока не установлена.

<a id="sym-947293"></a>

## _RestoreInternalEdges

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 71 · prototype

```
int _RestoreInternalEdges(graphP theGraph,int stackBottom)
```

Реализация для этой записи пока не установлена.

<a id="sym-947294"></a>

## _RestoreHiddenEdges

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 72 · prototype

```
int _RestoreHiddenEdges(graphP theGraph,int stackBottom)
```

[Разбор связанной реализации](symbols-0948.md#sym-947325)

<a id="sym-947295"></a>

## _InitFunctionTable

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 74 · prototype

```
void _InitFunctionTable(graphP theGraph)
```

[Разбор связанной реализации](symbols-0948.md#sym-947303)

<a id="sym-947296"></a>

## _InitVertices

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 80 · prototype

```
void _InitVertices(graphP theGraph)
```

[Разбор связанной реализации](symbols-0948.md#sym-947306)

<a id="sym-947297"></a>

## _InitEdges

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 81 · prototype

```
void _InitEdges(graphP theGraph)
```

[Разбор связанной реализации](symbols-0948.md#sym-947307)

<a id="sym-947298"></a>

## _ClearGraph

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 83 · prototype

```
void _ClearGraph(graphP theGraph)
```

[Разбор связанной реализации](symbols-0948.md#sym-947312)

<a id="sym-947299"></a>

## _InitGraph

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 87 · prototype

```
int _InitGraph(graphP theGraph,int N)
```

[Разбор связанной реализации](symbols-0948.md#sym-947305)

<a id="sym-947300"></a>

## _ReinitializeGraph

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 88 · prototype

```
void _ReinitializeGraph(graphP theGraph)
```

Реализация для этой записи пока не установлена.

<a id="sym-947301"></a>

## _EnsureArcCapacity

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 89 · prototype

```
int _EnsureArcCapacity(graphP theGraph,int requiredArcCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-947302"></a>

## gp_New

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 97 · function

```
graphP gp_New()
```

AST · строки 97–118

```
99 Объявляет — graphP theGraph = (graphP) malloc(sizeof(baseGraphStructure));
101 Если (theGraph != NULL)
103   Записывает в theGraph->E значение NULL
104   Записывает в theGraph->V значение NULL
106   Записывает в theGraph->theStack значение NULL
108   Записывает в theGraph->edgeHoles значение NULL
110   Записывает в theGraph->extensions значение NULL
112   Вызывает _InitFunctionTable(theGraph)
114   Вызывает _ClearGraph(theGraph)
117 Возвращает theGraph
```

<a id="sym-947303"></a>

## _InitFunctionTable

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 134 · function

```
void _InitFunctionTable(graphP theGraph)
```

AST · строки 134–141

```
136 Записывает в theGraph->functions.fpInitGraph значение _InitGraph
138 Записывает в theGraph->functions.fpHideEdge значение _HideEdge
139 Записывает в theGraph->functions.fpRestoreVertex значение _RestoreVertex
140 Записывает в theGraph->functions.fpIdentifyVertices значение _IdentifyVertices
```

<a id="sym-947304"></a>

## gp_InitGraph

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 168 · function

```
int gp_InitGraph(graphP theGraph,int N)
```

AST · строки 168–179

```
171 Если (theGraph == NULL || N <= 0)
172   Возвращает NOTOK
175 Если (theGraph->N)
176   Возвращает NOTOK
178 Возвращает theGraph->functions.fpInitGraph(theGraph, N)
```

<a id="sym-947305"></a>

## _InitGraph

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 181 · function

```
int _InitGraph(graphP theGraph,int N)
```

AST · строки 181–213

```
183 Объявляет — int Vsize, VIsize, Esize, stackSize;
186 Записывает в theGraph->N значение N
187 Записывает в theGraph->NV значение N
188 Записывает в theGraph->arcCapacity значение theGraph->arcCapacity > 0 ? theGraph->arcCapacity : 2*DEFAULT_EDGE_LIMIT*N
189 Записывает в VIsize значение gp_PrimaryVertexIndexBound(theGraph)
190 Записывает в Vsize значение gp_VertexIndexBound(theGraph)
191 Записывает в Esize значение gp_EdgeIndexBound(theGraph)
194 Записывает в stackSize значение 2 * Esize
195 Записывает в stackSize значение stackSize < 6*N ? 6*N : stackSize
198 Если ((theGraph->V = (vertexRecP) calloc(Vsize, sizeof(vertexRec))) == NULL || (theGraph->E = (edgeRecP) calloc(Esize, sizeof(edgeRec))) == NULL || (theGraph->theStack = sp_New(stackSize)) == NULL || (theGraph->edgeHoles = sp_New(Esize / 2)) == NULL || 0)
204   Вызывает _ClearGraph(theGraph)
205   Возвращает NOTOK
209 Вызывает _InitVertices(theGraph)
210 Вызывает _InitEdges(theGraph)
212 Возвращает OK
```

<a id="sym-947306"></a>

## _InitVertices

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 218 · function

```
void _InitVertices(graphP theGraph)
```

AST · строки 218–232

```
220 Ветка препроцессора — #if NIL == 0
221   Вызывает memset(theGraph->V, NIL_CHAR, gp_VertexIndexBound(theGraph) * sizeof(vertexRec))
222   Ветка препроцессора — #elif NIL == -1
223     Объявляет — int v;
225     Вызывает memset(theGraph->V, NIL_CHAR, gp_VertexIndexBound(theGraph) * sizeof(vertexRec))
227     Цикл — for (v = gp_GetFirstVertex(theGraph); gp_VertexInRange(theGraph, v); v++)
228       Вызывает gp_InitVertexFlags(theGraph, v)
229     Ветка препроцессора — #else
230       Операция — #error NIL must be 0 or -1
```

<a id="sym-947307"></a>

## _InitEdges

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 237 · function

```
void _InitEdges(graphP theGraph)
```

AST · строки 237–252

```
239 Ветка препроцессора — #if NIL == 0
240   Вызывает memset(theGraph->E, NIL_CHAR, gp_EdgeIndexBound(theGraph) * sizeof(edgeRec))
241   Ветка препроцессора — #elif NIL == -1
242     Объявляет — int e, Esize;
244     Вызывает memset(theGraph->E, NIL_CHAR, gp_EdgeIndexBound(theGraph) * sizeof(edgeRec))
246     Записывает в Esize значение gp_EdgeIndexBound(theGraph)
247     Цикл — for (e = gp_GetFirstEdge(theGraph); e < Esize; e++)
248       Вызывает gp_InitEdgeFlags(theGraph, e)
249     Ветка препроцессора — #else
250       Операция — #error NIL must be 0 or -1
```

<a id="sym-947308"></a>

## gp_GetArcCapacity

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 259 · function

```
int gp_GetArcCapacity(graphP theGraph)
```

AST · строки 259–262

```
261 Возвращает theGraph->arcCapacity - gp_GetFirstEdge(theGraph)
```

<a id="sym-947309"></a>

## gp_EnsureArcCapacity

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 315 · function

```
int gp_EnsureArcCapacity(graphP theGraph,int requiredArcCapacity)
```

AST · строки 315–338

```
317 Если (theGraph == NULL || requiredArcCapacity <= 0)
318   Возвращает NOTOK
322 Если (requiredArcCapacity & 1)
323   Возвращает NOTOK
325 Если (theGraph->arcCapacity >= requiredArcCapacity)
326   Возвращает OK
331 Если (theGraph->N == 0)
333   Записывает в theGraph->arcCapacity значение requiredArcCapacity
334   Возвращает OK
337 Возвращает NOTOK
```

<a id="sym-947310"></a>

## _ClearVisitedFlags

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 344 · function

```
void _ClearVisitedFlags(graphP theGraph)
```

Передаёт управление _ClearVertexVisitedFlags с аргументами theGraph, TRUE. Сам вызов записан как отдельная инструкция.

AST · строки 344–347

```
346 Вызывает _ClearVertexVisitedFlags(theGraph, TRUE)
```

<a id="sym-947311"></a>

## _ClearVertexVisitedFlags

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 353 · function

```
void _ClearVertexVisitedFlags(graphP theGraph,int includeVirtualVertices)
```

AST · строки 353–363

```
355 Объявляет — int v;
357 Цикл — for (v = gp_GetFirstVertex(theGraph); gp_VertexInRange(theGraph, v); v++)
358   Вызывает gp_ClearVertexVisited(theGraph, v)
360 Если (includeVirtualVertices)
361   Цикл — for (v = gp_GetFirstVirtualVertex(theGraph); gp_VirtualVertexInRange(theGraph, v); v++)
362     Вызывает gp_ClearVertexVisited(theGraph, v)
```

<a id="sym-947312"></a>

## _ClearGraph

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 371 · function

```
void _ClearGraph(graphP theGraph)
```

AST · строки 371–394

```
373 Если (theGraph->V != NULL)
375   Вызывает free(theGraph->V)
376   Записывает в theGraph->V значение NULL
378 Если (theGraph->E != NULL)
380   Вызывает free(theGraph->E)
381   Записывает в theGraph->E значение NULL
384 Записывает в theGraph->N значение 0
385 Записывает в theGraph->NV значение 0
386 Записывает в theGraph->M значение 0
387 Записывает в theGraph->arcCapacity значение 0
389 Вызывает sp_Free(&theGraph->theStack)
391 Вызывает sp_Free(&theGraph->edgeHoles)
393 Вызывает gp_FreeExtensions(theGraph)
```

<a id="sym-947313"></a>

## gp_Free

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 402 · function

```
void gp_Free(graphP * pGraph)
```

AST · строки 402–411

```
404 Если (pGraph == NULL)
404   Завершает вызов без значения
405 Если (*pGraph == NULL)
405   Завершает вызов без значения
407 Вызывает _ClearGraph(*pGraph)
409 Вызывает free(*pGraph)
410 Записывает в *pGraph значение NULL
```

<a id="sym-947314"></a>

## gp_CopyGraph

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 422 · function

```
int gp_CopyGraph(graphP dstGraph,graphP srcGraph)
```

AST · строки 422–494

```
424 Объявляет — int v, e, Esize;
427 Если (dstGraph == NULL || srcGraph == NULL)
429   Возвращает NOTOK
433 Если (dstGraph->N != srcGraph->N || dstGraph->N == 0)
435   Возвращает NOTOK
441 Если (gp_EnsureArcCapacity(dstGraph, srcGraph->arcCapacity) != OK)
443   Возвращает NOTOK
448 Цикл — for (v = gp_GetFirstVertex(srcGraph); gp_VertexInRange(srcGraph, v); v++)
450   Вызывает gp_CopyVertexRec(dstGraph, v, srcGraph, v)
455 Цикл — for (v = gp_GetFirstVirtualVertex(srcGraph); gp_VirtualVertexInRange(srcGraph, v); v++)
457   Вызывает gp_CopyVertexRec(dstGraph, v, srcGraph, v)
462 Записывает в Esize значение gp_EdgeIndexBound(srcGraph)
463 Цикл — for (e = gp_GetFirstEdge(theGraph); e < Esize; e++)
464   Вызывает gp_CopyEdgeRec(dstGraph, e, srcGraph, e)
467 Записывает в dstGraph->N значение srcGraph->N
468 Записывает в dstGraph->NV значение srcGraph->NV
469 Записывает в dstGraph->M значение srcGraph->M
471 Вызывает sp_Copy(dstGraph->theStack, srcGraph->theStack)
472 Вызывает sp_Copy(dstGraph->edgeHoles, srcGraph->edgeHoles)
476 Если (gp_CopyExtensions(dstGraph, srcGraph) != OK)
477   Возвращает NOTOK
491 Записывает в dstGraph->functions значение srcGraph->functions
493 Возвращает OK
```

<a id="sym-947315"></a>

## gp_IsNeighbor

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 507 · function

```
int gp_IsNeighbor(graphP theGraph,int u,int v)
```

AST · строки 507–521

```
509 Объявляет — int e = gp_GetFirstArc(theGraph, u);
511 Цикл с условием — while (gp_IsArc(e))
513   Если (gp_GetNeighbor(theGraph, e) == v)
516     Возвращает TRUE
518   Записывает в e значение gp_GetNextArc(theGraph, e)
520 Возвращает FALSE
```

<a id="sym-947316"></a>

## gp_GetNeighborEdgeRecord

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 538 · function

```
int gp_GetNeighborEdgeRecord(graphP theGraph,int u,int v)
```

AST · строки 538–554

```
540 Объявляет — int e;
542 Если (gp_IsNotVertex(u) || gp_IsNotVertex(v))
543   Возвращает NIL + NOTOK - NOTOK
545 Записывает в e значение gp_GetFirstArc(theGraph, u)
546 Цикл с условием — while (gp_IsArc(e))
548   Если (gp_GetNeighbor(theGraph, e) == v)
549     Возвращает e
551   Записывает в e значение gp_GetNextArc(theGraph, e)
553 Возвращает NIL
```

<a id="sym-947317"></a>

## gp_GetVertexDegree

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 572 · function

```
int gp_GetVertexDegree(graphP theGraph,int v)
```

AST · строки 572–589

```
574 Объявляет — int e, degree;
576 Если (theGraph==NULL || gp_IsNotVertex(v))
577   Возвращает 0 + NOTOK - NOTOK
579 Записывает в degree значение 0
581 Записывает в e значение gp_GetFirstArc(theGraph, v)
582 Цикл с условием — while (gp_IsArc(e))
584   Операция — degree++
585   Записывает в e значение gp_GetNextArc(theGraph, e)
588 Возвращает degree
```

<a id="sym-947318"></a>

## gp_AttachArc

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 611 · function

```
void gp_AttachArc(graphP theGraph,int v,int e,int link,int newArc)
```

AST · строки 611–647

```
613 Если (gp_IsArc(e))
615   Объявляет — int e2 = gp_GetAdjacentArc(theGraph, e, link);
618   Вызывает gp_SetAdjacentArc(theGraph, e, link, newArc)
619   Вызывает gp_SetAdjacentArc(theGraph, newArc, 1^link, e)
622   Вызывает gp_SetAdjacentArc(theGraph, newArc, link, e2)
625   Если (gp_IsArc(e2))
626     Вызывает gp_SetAdjacentArc(theGraph, e2, 1^link, newArc)
627   Иначе
628     Вызывает gp_SetArc(theGraph, v, 1^link, newArc)
630 Иначе
632   Объявляет — int e2 = gp_GetArc(theGraph, v, link);
635   Вызывает gp_SetArc(theGraph, v, link, newArc)
636   Вызывает gp_SetAdjacentArc(theGraph, newArc, 1^link, NIL)
639   Вызывает gp_SetAdjacentArc(theGraph, newArc, link, e2)
642   Если (gp_IsArc(e2))
643     Вызывает gp_SetAdjacentArc(theGraph, e2, 1^link, newArc)
644   Иначе
645     Вызывает gp_SetArc(theGraph, v, 1^link, newArc)
```

<a id="sym-947319"></a>

## gp_DetachArc

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 669 · function

```
void gp_DetachArc(graphP theGraph,int arc)
```

AST · строки 669–683

```
671 Объявляет — int nextArc = gp_GetNextArc(theGraph, arc), prevArc = gp_GetPrevArc(theGraph, arc);
674 Если (gp_IsArc(nextArc))
675   Вызывает gp_SetPrevArc(theGraph, nextArc, prevArc)
676 Иначе
677   Вызывает gp_SetLastArc(theGraph, gp_GetNeighbor(theGraph, gp_GetTwinArc(theGraph, arc)), prevArc)
679 Если (gp_IsArc(prevArc))
680   Вызывает gp_SetNextArc(theGraph, prevArc, nextArc)
681 Иначе
682   Вызывает gp_SetFirstArc(theGraph, gp_GetNeighbor(theGraph, gp_GetTwinArc(theGraph, arc)), nextArc)
```

<a id="sym-947320"></a>

## gp_AddEdge

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 702 · function

```
int gp_AddEdge(graphP theGraph,int u,int ulink,int v,int vlink)
```

AST · строки 702–731

```
704 Объявляет — int upos, vpos;
706 Если (theGraph==NULL || u < gp_GetFirstVertex(theGraph) || v < gp_GetFirstVertex(theGraph) || !gp_VirtualVertexInRange(theGraph, u) || !gp_VirtualVertexInRange(theGraph, v))
708   Возвращает NOTOK
712 Если (theGraph->M >= theGraph->arcCapacity/2)
713   Возвращает NONEMBEDDABLE
715 Если (sp_NonEmpty(theGraph->edgeHoles))
717   Вызывает sp_Pop(theGraph->edgeHoles, vpos)
719 Иначе
720   Записывает в vpos значение gp_EdgeInUseIndexBound(theGraph)
722 Записывает в upos значение gp_GetTwinArc(theGraph, vpos)
724 Вызывает gp_SetNeighbor(theGraph, upos, v)
725 Вызывает gp_AttachArc(theGraph, u, NIL, ulink, upos)
726 Вызывает gp_SetNeighbor(theGraph, vpos, u)
727 Вызывает gp_AttachArc(theGraph, v, NIL, vlink, vpos)
729 Операция — theGraph->M++
730 Возвращает OK
```

<a id="sym-947321"></a>

## _RestoreArc

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 744 · function

```
void _RestoreArc(graphP theGraph,int arc)
```

AST · строки 744–758

```
746 Объявляет — int nextArc = gp_GetNextArc(theGraph, arc), prevArc = gp_GetPrevArc(theGraph, arc);
749 Если (gp_IsArc(nextArc))
750   Вызывает gp_SetPrevArc(theGraph, nextArc, arc)
751 Иначе
752   Вызывает gp_SetLastArc(theGraph, gp_GetNeighbor(theGraph, gp_GetTwinArc(theGraph, arc)), arc)
754 Если (gp_IsArc(prevArc))
755   Вызывает gp_SetNextArc(theGraph, prevArc, arc)
756 Иначе
757   Вызывает gp_SetFirstArc(theGraph, gp_GetNeighbor(theGraph, gp_GetTwinArc(theGraph, arc)), arc)
```

<a id="sym-947322"></a>

## gp_HideEdge

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 775 · function

```
void gp_HideEdge(graphP theGraph,int e)
```

Передаёт управление theGraph->functions.fpHideEdge с аргументами theGraph, e. Сам вызов записан как отдельная инструкция.

AST · строки 775–778

```
777 Вызывает theGraph->functions.fpHideEdge(theGraph, e)
```

<a id="sym-947323"></a>

## _HideEdge

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 780 · function

```
void _HideEdge(graphP theGraph,int e)
```

AST · строки 780–784

```
782 Вызывает gp_DetachArc(theGraph, e)
783 Вызывает gp_DetachArc(theGraph, gp_GetTwinArc(theGraph, e))
```

<a id="sym-947324"></a>

## gp_RestoreEdge

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 803 · function

```
void gp_RestoreEdge(graphP theGraph,int e)
```

AST · строки 803–807

```
805 Вызывает _RestoreArc(theGraph, gp_GetTwinArc(theGraph, e))
806 Вызывает _RestoreArc(theGraph, e)
```

<a id="sym-947325"></a>

## _RestoreHiddenEdges

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 820 · function

```
int _RestoreHiddenEdges(graphP theGraph,int stackBottom)
```

AST · строки 820–833

```
822 Объявляет — int e;
824 Цикл с условием — while (sp_GetCurrentSize(theGraph->theStack) > stackBottom)
826   Вызывает sp_Pop(theGraph->theStack, e)
827   Если (gp_IsNotArc(e))
828     Возвращает NOTOK
829   Вызывает gp_RestoreEdge(theGraph, e)
832 Возвращает OK
```

<a id="sym-947326"></a>

## gp_HideVertex

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 846 · function

```
int gp_HideVertex(graphP theGraph,int vertex)
```

AST · строки 846–852

```
848 Если (gp_IsNotVertex(vertex))
849   Возвращает NOTOK
851 Возвращает _HideVertex(theGraph, vertex)
```

<a id="sym-947327"></a>

## _HideVertex

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 854 · function

```
int _HideVertex(graphP theGraph,int vertex)
```

AST · строки 854–877

```
856 Объявляет — int hiddenEdgeStackBottom = sp_GetCurrentSize(theGraph->theStack);
857 Объявляет — int e = gp_GetFirstArc(theGraph, vertex);
860 Цикл с условием — while (gp_IsArc(e))
862   Вызывает sp_Push(theGraph->theStack, e)
863   Вызывает gp_HideEdge(theGraph, e)
864   Записывает в e значение gp_GetNextArc(theGraph, e)
868 Вызывает sp_Push(theGraph->theStack, hiddenEdgeStackBottom)
869 Вызывает sp_Push(theGraph->theStack, NIL)
870 Вызывает sp_Push(theGraph->theStack, NIL)
871 Вызывает sp_Push(theGraph->theStack, NIL)
872 Вызывает sp_Push(theGraph->theStack, NIL)
873 Вызывает sp_Push(theGraph->theStack, NIL)
874 Вызывает sp_Push(theGraph->theStack, vertex)
876 Возвращает OK
```

<a id="sym-947328"></a>

## gp_ContractEdge

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 889 · function

```
int gp_ContractEdge(graphP theGraph,int e)
```

AST · строки 889–904

```
891 Объявляет — int eBefore, u, v;
893 Если (gp_IsNotArc(e))
894   Возвращает NOTOK
896 Записывает в u значение gp_GetNeighbor(theGraph, gp_GetTwinArc(theGraph, e))
897 Записывает в v значение gp_GetNeighbor(theGraph, e)
899 Записывает в eBefore значение gp_GetNextArc(theGraph, e)
900 Вызывает sp_Push(theGraph->theStack, e)
901 Вызывает gp_HideEdge(theGraph, e)
903 Возвращает gp_IdentifyVertices(theGraph, u, v, eBefore)
```

<a id="sym-947329"></a>

## gp_IdentifyVertices

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 941 · function

```
int gp_IdentifyVertices(graphP theGraph,int u,int v,int eBefore)
```

Возвращает результат theGraph->functions.fpIdentifyVertices с аргументами theGraph, u, v, eBefore. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 941–944

```
943 Возвращает theGraph->functions.fpIdentifyVertices(theGraph, u, v, eBefore)
```

<a id="sym-947330"></a>

## _IdentifyVertices

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 946 · function

```
int _IdentifyVertices(graphP theGraph,int u,int v,int eBefore)
```

AST · строки 946–1077

```
948 Объявляет — int e = gp_GetNeighborEdgeRecord(theGraph, u, v);
949 Объявляет — int hiddenEdgeStackBottom, eBeforePred;
953 Если (gp_IsArc(e))
955   Объявляет — int result = gp_ContractEdge(theGraph, e);
968   Объявляет — int hiddenEdgesStackBottomIndex = sp_GetCurrentSize(theGraph->theStack)-7;
969   Объявляет — int hiddenEdgesStackBottomValue = sp_Get(theGraph->theStack, hiddenEdgesStackBottomIndex);
971   Вызывает sp_Set(theGraph->theStack, hiddenEdgesStackBottomIndex, hiddenEdgesStackBottomValue - 1)
973   Возвращает result
979 Записывает в hiddenEdgeStackBottom значение sp_GetCurrentSize(theGraph->theStack)
982 Записывает в e значение gp_GetFirstArc(theGraph, u)
983 Цикл с условием — while (gp_IsArc(e))
985   Если (gp_GetVertexVisited(theGraph, gp_GetNeighbor(theGraph, e)))
986     Возвращает NOTOK
988   Вызывает gp_SetVertexVisited(theGraph, gp_GetNeighbor(theGraph, e))
989   Записывает в e значение gp_GetNextArc(theGraph, e)
994 Записывает в e значение gp_GetFirstArc(theGraph, v)
995 Цикл с условием — while (gp_IsArc(e))
997   Если (gp_GetVertexVisited(theGraph, gp_GetNeighbor(theGraph, e)))
999     Вызывает sp_Push(theGraph->theStack, e)
1000     Вызывает gp_HideEdge(theGraph, e)
1002   Записывает в e значение gp_GetNextArc(theGraph, e)
1006 Записывает в e значение gp_GetFirstArc(theGraph, u)
1007 Цикл с условием — while (gp_IsArc(e))
1009   Вызывает gp_ClearVertexVisited(theGraph, gp_GetNeighbor(theGraph, e))
1010   Записывает в e значение gp_GetNextArc(theGraph, e)
1015 Вызывает sp_Push(theGraph->theStack, hiddenEdgeStackBottom)
1020 Записывает в eBeforePred значение gp_IsArc(eBefore) ? gp_GetPrevArc(theGraph, eBefore) : gp_GetLastArc(theGraph, u)
1026 Вызывает sp_Push(theGraph->theStack, eBefore)
1027 Вызывает sp_Push(theGraph->theStack, gp_GetLastArc(theGraph, v))
1028 Вызывает sp_Push(theGraph->theStack, gp_GetFirstArc(theGraph, v))
1029 Вызывает sp_Push(theGraph->theStack, eBeforePred)
1030 Вызывает sp_Push(theGraph->theStack, u)
1031 Вызывает sp_Push(theGraph->theStack, v)
1035 Записывает в e значение gp_GetFirstArc(theGraph, v)
1036 Цикл с условием — while (gp_IsArc(e))
1038   Вызывает gp_SetNeighbor(theGraph, gp_GetTwinArc(theGraph, e), u)
1039   Записывает в e значение gp_GetNextArc(theGraph, e)
1043 Если (gp_IsArc(gp_GetFirstArc(theGraph, v)))
1046   Если (gp_IsArc(eBeforePred))
1048     Если (gp_IsArc(gp_GetFirstArc(theGraph, v)))
1050       Вызывает gp_SetNextArc(theGraph, eBeforePred, gp_GetFirstArc(theGraph, v))
1051       Вызывает gp_SetPrevArc(theGraph, gp_GetFirstArc(theGraph, v), eBeforePred)
1054   Иначе
1056     Вызывает gp_SetFirstArc(theGraph, u, gp_GetFirstArc(theGraph, v))
1059   Если (gp_IsArc(eBefore))
1061     Если (gp_IsArc(gp_GetLastArc(theGraph, v)))
1063       Вызывает gp_SetNextArc(theGraph, gp_GetLastArc(theGraph, v), eBefore)
1064       Вызывает gp_SetPrevArc(theGraph, eBefore, gp_GetLastArc(theGraph, v))
1067   Иначе
1069     Вызывает gp_SetLastArc(theGraph, u, gp_GetLastArc(theGraph, v))
1072   Вызывает gp_SetFirstArc(theGraph, v, NIL)
1073   Вызывает gp_SetLastArc(theGraph, v, NIL)
1076 Возвращает OK
```

<a id="sym-947331"></a>

## gp_RestoreVertex

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 1121 · function

```
int gp_RestoreVertex(graphP theGraph)
```

Возвращает результат theGraph->functions.fpRestoreVertex с аргументами theGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1121–1124

```
1123 Возвращает theGraph->functions.fpRestoreVertex(theGraph)
```

<a id="sym-947332"></a>

## _RestoreVertex

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 1126 · function

```
int _RestoreVertex(graphP theGraph)
```

AST · строки 1126–1190

```
1128 Объявляет — int u, v, e_u_succ, e_u_pred, e_v_first, e_v_last, HESB, e;
1130 Если (sp_GetCurrentSize(theGraph->theStack) < 7)
1131   Возвращает NOTOK
1133 Вызывает sp_Pop(theGraph->theStack, v)
1134 Вызывает sp_Pop(theGraph->theStack, u)
1135 Вызывает sp_Pop(theGraph->theStack, e_u_pred)
1136 Вызывает sp_Pop(theGraph->theStack, e_v_first)
1137 Вызывает sp_Pop(theGraph->theStack, e_v_last)
1138 Вызывает sp_Pop(theGraph->theStack, e_u_succ)
1142 Если (gp_IsVertex(u))
1145   Если (gp_IsArc(e_u_pred))
1147     Вызывает gp_SetNextArc(theGraph, e_u_pred, e_u_succ)
1150     Если (gp_IsArc(e_u_succ))
1151       Вызывает gp_SetPrevArc(theGraph, e_u_succ, e_u_pred)
1152     Иначе
1153       Вызывает gp_SetLastArc(theGraph, u, e_u_pred)
1155   Иначе
1155     Если (gp_IsArc(e_u_succ))
1159       Вызывает gp_SetPrevArc(theGraph, e_u_succ, NIL)
1160       Вызывает gp_SetFirstArc(theGraph, u, e_u_succ)
1162     Иначе
1165       Вызывает gp_SetFirstArc(theGraph, u, NIL)
1166       Вызывает gp_SetLastArc(theGraph, u, NIL)
1170   Вызывает gp_SetFirstArc(theGraph, v, e_v_first)
1171   Вызывает gp_SetLastArc(theGraph, v, e_v_last)
1172   Если (gp_IsArc(e_v_first))
1173     Вызывает gp_SetPrevArc(theGraph, e_v_first, NIL)
1174   Если (gp_IsArc(e_v_last))
1175     Вызывает gp_SetPrevArc(theGraph, e_v_last, NIL)
1179   Записывает в e значение e_v_first
1180   Цикл с условием — while (gp_IsArc(e))
1182     Вызывает gp_SetNeighbor(theGraph, gp_GetTwinArc(theGraph, e), v)
1183     Записывает в e значение (e == e_v_last ? NIL : gp_GetNextArc(theGraph, e))
1188 Вызывает sp_Pop(theGraph->theStack, HESB)
1189 Возвращает _RestoreHiddenEdges(theGraph, HESB)
```

<a id="sym-947333"></a>

## gp_RestoreVertices

Source/Developer/GraphColor/Private/graphUtils.cpp, строка 1206 · function

```
int gp_RestoreVertices(graphP theGraph)
```

AST · строки 1206–1215

```
1208 Цикл с условием — while (sp_NonEmpty(theGraph->theStack))
1210   Если (gp_RestoreVertex(theGraph) != OK)
1211     Возвращает NOTOK
1214 Возвращает OK
```

<a id="sym-947334"></a>

## LCNew

Source/Developer/GraphColor/Private/listcoll.cpp, строка 115 · function

```
listCollectionP LCNew(int N)
```

AST · строки 115–137

```
117 Объявляет — listCollectionP theListColl = NULL;
119 Если (N <= 0)
119   Возвращает theListColl
121 Записывает в theListColl значение (listCollectionP) malloc(sizeof(listCollectionRec))
122 Если (theListColl != NULL)
124   Записывает в theListColl->List значение (lcnode *) malloc(N*sizeof(lcnode))
125   Если (theListColl->List == NULL)
127     Вызывает free(theListColl)
128     Записывает в theListColl значение NULL
130   Иначе
132     Записывает в theListColl->N значение N
133     Вызывает LCReset(theListColl)
136 Возвращает theListColl
```

<a id="sym-947335"></a>

## LCFree

Source/Developer/GraphColor/Private/listcoll.cpp, строка 143 · function

```
void LCFree(listCollectionP * pListColl)
```

AST · строки 143–152

```
145 Если (pListColl==NULL || *pListColl==NULL)
145   Завершает вызов без значения
147 Если ((*pListColl)->List != NULL)
148   Вызывает free((*pListColl)->List)
150 Вызывает free(*pListColl)
151 Записывает в *pListColl значение NULL
```

<a id="sym-947336"></a>

## LCInsertAfter

Source/Developer/GraphColor/Private/listcoll.cpp, строка 158 · function

```
void LCInsertAfter(listCollectionP listColl,int theAnchor,int theNewNode)
```

AST · строки 158–164

```
160 Записывает в listColl->List[theNewNode].prev значение theAnchor
161 Записывает в listColl->List[theNewNode].next значение listColl->List[theAnchor].next
162 Записывает в listColl->List[listColl->List[theAnchor].next].prev значение theNewNode
163 Записывает в listColl->List[theAnchor].next значение theNewNode
```

<a id="sym-947337"></a>

## LCInsertBefore

Source/Developer/GraphColor/Private/listcoll.cpp, строка 170 · function

```
void LCInsertBefore(listCollectionP listColl,int theAnchor,int theNewNode)
```

Передаёт управление LCPrepend с аргументами listColl, theAnchor, theNewNode. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает LCPrepend(listColl, theAnchor, theNewNode)
```

<a id="sym-947338"></a>

## LCNew

Source/Developer/GraphColor/Private/listcoll.h, строка 68 · prototype

```
listCollectionP LCNew(int N)
```

[Разбор связанной реализации](symbols-0948.md#sym-947334)

<a id="sym-947339"></a>

## LCFree

Source/Developer/GraphColor/Private/listcoll.h, строка 69 · prototype

```
void LCFree(listCollectionP * pListColl)
```

[Разбор связанной реализации](symbols-0948.md#sym-947335)

<a id="sym-947340"></a>

## LCInsertAfter

Source/Developer/GraphColor/Private/listcoll.h, строка 71 · prototype

```
void LCInsertAfter(listCollectionP listColl,int theAnchor,int theNewNode)
```

[Разбор связанной реализации](symbols-0948.md#sym-947336)

<a id="sym-947341"></a>

## LCInsertBefore

Source/Developer/GraphColor/Private/listcoll.h, строка 72 · prototype

```
void LCInsertBefore(listCollectionP listColl,int theAnchor,int theNewNode)
```

[Разбор связанной реализации](symbols-0948.md#sym-947337)

<a id="sym-947342"></a>

## LCReset

Source/Developer/GraphColor/Private/listcoll.h, строка 78 · function

```
void LCReset(listCollectionP listColl)
```

AST · строки 78–84

```
80 Объявляет — int K;
82 Цикл — for (K=0; K < listColl->N; K++)
83   Записывает в listColl->List[K].prev значение listColl->List[K].next = NIL
```

<a id="sym-947343"></a>

## LCCopy

Source/Developer/GraphColor/Private/listcoll.h, строка 90 · function

```
void LCCopy(listCollectionP dst,listCollectionP src)
```

AST · строки 90–99

```
92 Объявляет — int K;
94 Если (dst==NULL || src==NULL || dst->N != src->N)
94   Завершает вызов без значения
96 Цикл — for (K=0; K < dst->N; K++)
97   Записывает в dst->List[K] значение src->List[K]
```

<a id="sym-947344"></a>

## LCGetNext

Source/Developer/GraphColor/Private/listcoll.h, строка 105 · function

```
int LCGetNext(listCollectionP listColl,int theList,int theNode)
```

AST · строки 105–112

```
107 Объявляет — int next;
109 Если (listColl==NULL || theList==NIL || theNode==NIL)
109   Возвращает NIL
110 Записывает в next значение listColl->List[theNode].next
111 Возвращает next==theList ? NIL : next
```

<a id="sym-947345"></a>

## LCGetPrev

Source/Developer/GraphColor/Private/listcoll.h, строка 118 · function

```
int LCGetPrev(listCollectionP listColl,int theList,int theNode)
```

AST · строки 118–124

```
120 Если (listColl==NULL || theList==NIL)
120   Возвращает NIL
121 Если (theNode == NIL)
121   Возвращает listColl->List[theList].prev
122 Если (theNode == theList)
122   Возвращает NIL
123 Возвращает listColl->List[theNode].prev
```

<a id="sym-947346"></a>

## LCAppend

Source/Developer/GraphColor/Private/listcoll.h, строка 130 · function

```
int LCAppend(listCollectionP listColl,int theList,int theNode)
```

AST · строки 130–157

```
135 Если (theList == NIL)
137   Записывает в listColl->List[theNode].prev значение listColl->List[theNode].next = theNode
138   Записывает в theList значение theNode
144 Иначе
146   Объявляет — int pred = listColl->List[theList].prev;
148   Записывает в listColl->List[theList].prev значение theNode
149   Записывает в listColl->List[theNode].next значение theList
150   Записывает в listColl->List[theNode].prev значение pred
151   Записывает в listColl->List[pred].next значение theNode
156 Возвращает theList
```

<a id="sym-947347"></a>

## LCPrepend

Source/Developer/GraphColor/Private/listcoll.h, строка 163 · function

```
int LCPrepend(listCollectionP listColl,int theList,int theNode)
```

AST · строки 163–170

```
169 Возвращает listColl->List[LCAppend(listColl, theList, theNode)].prev
```

<a id="sym-947348"></a>

## LCDelete

Source/Developer/GraphColor/Private/listcoll.h, строка 176 · function

```
int LCDelete(listCollectionP listColl,int theList,int theNode)
```

AST · строки 176–206

```
181 Если (listColl->List[theList].next == theList)
183   Записывает в listColl->List[theList].prev значение listColl->List[theList].next = NIL
184   Записывает в theList значение NIL
191 Иначе
193   Объявляет — int pred=listColl->List[theNode].prev, succ=listColl->List[theNode].next;
196   Записывает в listColl->List[pred].next значение succ
197   Записывает в listColl->List[succ].prev значение pred
199   Записывает в listColl->List[theNode].prev значение listColl->List[theNode].next = NIL
201   Если (theList == theNode)
202     Записывает в theList значение succ
205 Возвращает theList
```

<a id="sym-947349"></a>

## sp_New

Source/Developer/GraphColor/Private/stack.cpp, строка 53 · function

```
stackP sp_New(int capacity)
```

AST · строки 53–76

```
55 Объявляет — stackP theStack;
57 Записывает в theStack значение (stackP) malloc(sizeof(stack))
59 Если (theStack != NULL)
61   Записывает в theStack->S значение (int *) malloc(capacity*sizeof(int))
62   Если (theStack->S == NULL)
64     Вызывает free(theStack)
65     Записывает в theStack значение NULL
69 Если (theStack != NULL)
71   Записывает в theStack->capacity значение capacity
72   Вызывает sp_ClearStack(theStack)
75 Возвращает theStack
```

<a id="sym-947350"></a>

## sp_Free

Source/Developer/GraphColor/Private/stack.cpp, строка 78 · function

```
void sp_Free(stackP * pStack)
```

AST · строки 78–90

```
80 Если (pStack == NULL || *pStack == NULL)
80   Завершает вызов без значения
82 Записывает в (*pStack)->capacity значение (*pStack)->size = 0
84 Если ((*pStack)->S != NULL)
85   Вызывает free((*pStack)->S)
86 Записывает в (*pStack)->S значение NULL
87 Вызывает free(*pStack)
89 Записывает в *pStack значение NULL
```

<a id="sym-947351"></a>

## sp_CopyContent

Source/Developer/GraphColor/Private/stack.cpp, строка 92 · function

```
int sp_CopyContent(stackP stackDst,stackP stackSrc)
```

AST · строки 92–102

```
94 Если (stackDst->capacity < stackSrc->size)
95   Возвращает NOTOK
97 Если (stackSrc->size > 0)
98   Вызывает memcpy(stackDst->S, stackSrc->S, stackSrc->size*sizeof(int))
100 Записывает в stackDst->size значение stackSrc->size
101 Возвращает OK
```

<a id="sym-947352"></a>

## sp_Duplicate

Source/Developer/GraphColor/Private/stack.cpp, строка 104 · function

```
stackP sp_Duplicate(stackP theStack)
```

AST · строки 104–118

```
106 Объявляет — stackP newStack = sp_New(theStack->capacity);
108 Если (newStack == NULL)
109   Возвращает NULL
111 Если (theStack->size > 0)
113   Вызывает memcpy(newStack->S, theStack->S, theStack->size*sizeof(int))
114   Записывает в newStack->size значение theStack->size
117 Возвращает newStack
```

<a id="sym-947353"></a>

## sp_Copy

Source/Developer/GraphColor/Private/stack.cpp, строка 120 · function

```
int sp_Copy(stackP stackDst,stackP stackSrc)
```

AST · строки 120–141

```
122 Если (sp_CopyContent(stackDst, stackSrc) != OK)
124   Объявляет — stackP newStack = sp_Duplicate(stackSrc);
125   Объявляет — int *p;
127   Если (newStack == NULL)
128     Возвращает NOTOK
130   Записывает в p значение stackDst->S
131   Записывает в stackDst->S значение newStack->S
132   Записывает в newStack->S значение p
133   Записывает в newStack->capacity значение stackDst->capacity
134   Вызывает sp_Free(&newStack)
136   Записывает в stackDst->size значение stackSrc->size
137   Записывает в stackDst->capacity значение stackSrc->capacity
140 Возвращает OK
```

<a id="sym-947354"></a>

## sp_New

Source/Developer/GraphColor/Private/stack.h, строка 63 · prototype

```
stackP sp_New(int)
```

[Разбор связанной реализации](symbols-0948.md#sym-947349)

<a id="sym-947355"></a>

## sp_Free

Source/Developer/GraphColor/Private/stack.h, строка 64 · prototype

```
void sp_Free(stackP *)
```

[Разбор связанной реализации](symbols-0948.md#sym-947350)

<a id="sym-947356"></a>

## sp_Copy

Source/Developer/GraphColor/Private/stack.h, строка 66 · prototype

```
int sp_Copy(stackP,stackP)
```

[Разбор связанной реализации](symbols-0948.md#sym-947353)

<a id="sym-947357"></a>

## sp_CopyContent

Source/Developer/GraphColor/Private/stack.h, строка 68 · prototype

```
int sp_CopyContent(stackP stackDst,stackP stackSrc)
```

[Разбор связанной реализации](symbols-0948.md#sym-947351)

<a id="sym-947358"></a>

## sp_Duplicate

Source/Developer/GraphColor/Private/stack.h, строка 69 · prototype

```
stackP sp_Duplicate(stackP theStack)
```

[Разбор связанной реализации](symbols-0948.md#sym-947352)

<a id="sym-947359"></a>

## sp_ClearStack

Source/Developer/GraphColor/Private/stack.h, строка 79 · function

```
int sp_ClearStack(stackP theStack)
```

AST · строки 79–83

```
81 Записывает в theStack->size значение 0
82 Возвращает OK
```

<a id="sym-947360"></a>

## sp_GetCurrentSize

Source/Developer/GraphColor/Private/stack.h, строка 85 · function

```
int sp_GetCurrentSize(stackP theStack)
```

AST · строки 85–88

```
87 Возвращает theStack->size
```

<a id="sym-947361"></a>

## sp_SetCurrentSize

Source/Developer/GraphColor/Private/stack.h, строка 90 · function

```
int sp_SetCurrentSize(stackP theStack,int size)
```

AST с фрагментами · строки 90–93

```
92 Возвращает size > theStack->capacity ? NOTOK : (theStack->size = size, OK)
```

<a id="sym-947362"></a>

## sp_IsEmpty

Source/Developer/GraphColor/Private/stack.h, строка 95 · function

```
int sp_IsEmpty(stackP theStack)
```

Возвращает результат применения оператора ! к theStack->size.

AST · строки 95–98

```
97 Возвращает !theStack->size
```

<a id="sym-947363"></a>

## sp_NonEmpty

Source/Developer/GraphColor/Private/stack.h, строка 100 · function

```
int sp_NonEmpty(stackP theStack)
```

AST · строки 100–103

```
102 Возвращает theStack->size
```

<a id="sym-947364"></a>

## sp__Push

Source/Developer/GraphColor/Private/stack.h, строка 105 · function

```
int sp__Push(stackP theStack,int a)
```

AST · строки 105–112

```
107 Если (theStack->size >= theStack->capacity)
108   Возвращает NOTOK
110 Записывает в theStack->S[theStack->size++] значение a
111 Возвращает OK
```

<a id="sym-947365"></a>

## sp__Push2

Source/Developer/GraphColor/Private/stack.h, строка 114 · function

```
int sp__Push2(stackP theStack,int a,int b)
```

AST · строки 114–122

```
116 Если (theStack->size + 1 >= theStack->capacity)
117   Возвращает NOTOK
119 Записывает в theStack->S[theStack->size++] значение a
120 Записывает в theStack->S[theStack->size++] значение b
121 Возвращает OK
```

<a id="sym-947366"></a>

## sp__Pop

Source/Developer/GraphColor/Private/stack.h, строка 124 · function

```
int sp__Pop(stackP theStack,int * pA)
```

AST · строки 124–131

```
126 Если (theStack->size <= 0)
127   Возвращает NOTOK
129 Записывает в *pA значение theStack->S[--theStack->size]
130 Возвращает OK
```

<a id="sym-947367"></a>

## sp__Pop2

Source/Developer/GraphColor/Private/stack.h, строка 133 · function

```
int sp__Pop2(stackP theStack,int * pA,int * pB)
```

AST · строки 133–142

```
135 Если (theStack->size <= 1)
136   Возвращает NOTOK
138 Записывает в *pB значение theStack->S[--theStack->size]
139 Записывает в *pA значение theStack->S[--theStack->size]
141 Возвращает OK
```

<a id="sym-947368"></a>

## sp_Top

Source/Developer/GraphColor/Private/stack.h, строка 144 · function

```
int sp_Top(stackP theStack)
```

AST · строки 144–147

```
146 Возвращает theStack->size ? theStack->S[theStack->size-1] : NIL
```

<a id="sym-947369"></a>

## sp_Get

Source/Developer/GraphColor/Private/stack.h, строка 149 · function

```
int sp_Get(stackP theStack,int pos)
```

AST · строки 149–155

```
151 Если (theStack == NULL || pos < 0 || pos >= theStack->size)
152   Возвращает NOTOK
154 Возвращает (theStack->S[pos])
```

<a id="sym-947370"></a>

## sp_Set

Source/Developer/GraphColor/Private/stack.h, строка 157 · function

```
int sp_Set(stackP theStack,int pos,int val)
```

AST · строки 157–163

```
159 Если (theStack == NULL || pos < 0 || pos >= theStack->size)
160   Возвращает NOTOK
162 Возвращает (theStack->S[pos] = val)
```

<a id="sym-947371"></a>

## GraphColorMesh

Source/Developer/GraphColor/Public/GraphColor.h, строка 9 · prototype

```
void GraphColorMesh(TArray<uint8> & VertColors,const TArray<uint32> & Indexes)
```

[Разбор связанной реализации](symbols-0948.md#sym-947193)

<a id="sym-947372"></a>

## FHierarchicalLODProxyProcessor::FHierarchicalLODProxyProcessor

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODProxyProcessor.cpp, строка 22 · function

```
FHierarchicalLODProxyProcessor::FHierarchicalLODProxyProcessor()
```

AST · строки 22–28

```
24 Ветка препроцессора — #if WITH_EDITOR
25   Вызывает FEditorDelegates::MapChange.AddRaw(this, &FHierarchicalLODProxyProcessor::OnMapChange)
26   Вызывает FEditorDelegates::NewCurrentLevel.AddRaw(this, &FHierarchicalLODProxyProcessor::OnNewCurrentLevel)
```

<a id="sym-947373"></a>

## FHierarchicalLODProxyProcessor::~FHierarchicalLODProxyProcessor

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODProxyProcessor.cpp, строка 30 · function

```
FHierarchicalLODProxyProcessor::~FHierarchicalLODProxyProcessor()
```

AST · строки 30–36

```
32 Ветка препроцессора — #if WITH_EDITOR
33   Вызывает FEditorDelegates::MapChange.RemoveAll(this)
34   Вызывает FEditorDelegates::NewCurrentLevel.RemoveAll(this)
```

<a id="sym-947374"></a>

## FHierarchicalLODProxyProcessor::Tick

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODProxyProcessor.cpp, строка 38 · function

```
bool FHierarchicalLODProxyProcessor::Tick(float DeltaTime)
```

AST · строки 38–133

```
40 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FHierarchicalLODProxyProcessor_Tick)
42 Объявляет — FScopeLock Lock(&StateLock);
44 Цикл с условием — while (ToProcessJobs.Num())
46   Объявляет — FProcessData* Data = ToProcessJobs.Pop();
47   Объявляет — UStaticMesh* MainMesh = nullptr;
48   Перебор — for (TStrongObjectPtr<UObject>& AssetObject : Data->AssetObjects)
51     Объявляет — UStaticMesh* StaticMesh = Cast<UStaticMesh>(AssetObject.Get());
52     Если (StaticMesh)
54       Вызывает check(StaticMesh != nullptr)
55       Записывает в MainMesh значение StaticMesh
58   Вызывает check(MainMesh != nullptr)
61   Вызывает MainMesh->SetLightMapCoordinateIndex(0)
63   Вызывает MainMesh->PostEditChange()
66   Объявляет — bool bDirtyPackage = false;
67   Объявляет — UStaticMesh* PreviousStaticMesh = Data->LODActor->GetStaticMeshComponent()->GetStaticMesh();
68   Обновляет bDirtyPackage операцией |= с (PreviousStaticMesh != MainMesh)
69   Вызывает Data->LODActor->SetStaticMesh(MainMesh)
70   Обновляет bDirtyPackage операцией |= с (Data->LODActor->GetActorLocation() != FVector::ZeroVector)
71   Вызывает Data->LODActor->SetActorLocation(FVector::ZeroVector)
74   Объявляет — FProjectStatus ProjectStatus;
75   Если (IProjectManager::Get().QueryStatusForCurrentProject(ProjectStatus) && (ProjectStatus.IsTargetPlatformSupported(TEXT("Android")) || ProjectStatus.IsTargetPlatformSupported(TEXT("IOS"))))
77     Если (MainMesh->GetRenderData() && MainMesh->GetRenderData()->LODResources.Num() && MainMesh->GetRenderData()->LODResources[0].IndexBuffer.Is32Bit())
79       Вызывает FMessageLog("HLODResults").Warning() ->AddToken(FUObjectToken::Create(Data->LODActor)) ->AddToken(FTextToken::Create(FText::FromString(TEXT(" Mesh has more that 65535 vertices, incompatible with mobile; forcing 16-bit (will probably cause rendering issues)."))))
83       Вызывает FMessageLog("HLODResults").Open()
89   Объявляет — static const float FOVRad = 90.0f * (float)PI / 360.0f;
90   Объявляет — static const FMatrix ProjectionMatrix = FPerspectiveMatrix(FOVRad, 1920, 1080, 0.01f);
91   Объявляет — FBoxSphereBounds Bounds = Data->LODActor->GetStaticMeshComponent()->CalcBounds(FTransform());
93   Объявляет — FHierarchicalLODUtilitiesModule& Module = FModuleManager::LoadModuleChecked<FHierarchicalLODUtilitiesModule>("HierarchicalLODUtilities");
94   Объявляет — IHierarchicalLODUtilities* Utilities = Module.GetUtilities();
96   Объявляет — float DrawDistance;
97   Если (Data->LODSetup.bUseOverrideDrawDistance)
99     Записывает в DrawDistance значение Data->LODSetup.OverrideDrawDistance
101   Иначе
103     Записывает в DrawDistance значение Utilities->CalculateDrawDistanceFromScreenSize(Bounds.SphereRadius, Data->LODSetup.TransitionScreenSize, ProjectionMatrix)
106   Обновляет bDirtyPackage операцией |= с (Data->LODActor->GetDrawDistance() != DrawDistance)
107   Вызывает Data->LODActor->SetDrawDistance(DrawDistance)
109   Вызывает Data->LODActor->DetermineShadowingFlags()
110   Вызывает Data->LODActor->UpdateSubActorLODParents()
113   Объявляет — UHLODProxy* PreviousProxy = Data->LODActor->GetProxy();
114   Вызывает Data->Proxy->AddMesh(Data->LODActor, MainMesh, UHLODProxy::GenerateKeyForActor(Data->LODActor))
115   Обновляет bDirtyPackage операцией |= с (Data->LODActor->GetProxy() != PreviousProxy)
117   Если (bDirtyPackage)
119     Вызывает Data->LODActor->MarkPackageDirty()
124   Вызывает Utilities->CleanStandaloneAssetsInPackage(Data->Proxy->GetOutermost())
127   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
129   Операция — delete Data
132 Возвращает true
```

<a id="sym-947375"></a>

## FHierarchicalLODProxyProcessor::AddProxyJob

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODProxyProcessor.cpp, строка 135 · function

```
FGuid FHierarchicalLODProxyProcessor::AddProxyJob(ALODActor * InLODActor,UHLODProxy * InProxy,const FHierarchicalSimplification & LODSetup)
```

AST · строки 135–150

```
137 Объявляет — FScopeLock Lock(&StateLock);
138 Вызывает check(InLODActor)
140 Объявляет — FGuid JobGuid = FGuid::NewGuid();
142 Объявляет — FProcessData* Data = new FProcessData();
143 Записывает в Data->LODActor значение InLODActor
144 Записывает в Data->Proxy значение InProxy
145 Записывает в Data->LODSetup значение LODSetup
147 Вызывает JobActorMap.Add(JobGuid, Data)
149 Возвращает JobGuid
```

<a id="sym-947376"></a>

## FHierarchicalLODProxyProcessor::ProcessProxy

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODProxyProcessor.cpp, строка 152 · function

```
void FHierarchicalLODProxyProcessor::ProcessProxy(const FGuid InGuid,TArray<UObject * > & InAssetsToSync)
```

AST · строки 152–169

```
154 Объявляет — FScopeLock Lock(&StateLock);
157 Объявляет — FProcessData** DataPtr = JobActorMap.Find(InGuid);
158 Если (DataPtr)
161   Объявляет — FProcessData* Data = *DataPtr;
162   Вызывает JobActorMap.Remove(InGuid)
163   Если (Data && Data->LODActor && InAssetsToSync.Num())
165     Вызывает Algo::Transform(InAssetsToSync, Data->AssetObjects, [](UObject* InItem){ return TStrongObjectPtr<UObject>(InItem); })
166     Вызывает ToProcessJobs.Push(Data)
```

<a id="sym-947377"></a>

## FHierarchicalLODProxyProcessor::ProcessProxy::__anonea7b269e0102

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODProxyProcessor.cpp, строка 165 · function

```
FHierarchicalLODProxyProcessor::ProcessProxy::__anonea7b269e0102(UObject* InItem)
```

Лямбда AST · строки 165–165

```
165 Захват лямбды — []
165 Возвращает TStrongObjectPtr<UObject>(InItem)
```

<a id="sym-947378"></a>

## FHierarchicalLODProxyProcessor::GetCallbackDelegate

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODProxyProcessor.cpp, строка 171 · function

```
FCreateProxyDelegate & FHierarchicalLODProxyProcessor::GetCallbackDelegate()
```

Границы Ctags · строки 171–180

```
174 Если (!CallbackDelegate.IsBound())
176   Вызывает CallbackDelegate.BindRaw(this, &FHierarchicalLODProxyProcessor::ProcessProxy)
179 Возвращает CallbackDelegate
```

<a id="sym-947379"></a>

## FHierarchicalLODProxyProcessor::IsProxyGenerationRunning

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODProxyProcessor.cpp, строка 182 · function

```
bool FHierarchicalLODProxyProcessor::IsProxyGenerationRunning() const
```

AST · строки 182–185

```
184 Возвращает JobActorMap.Num() > 0 || ToProcessJobs.Num() > 0
```

<a id="sym-947380"></a>

## FHierarchicalLODProxyProcessor::OnMapChange

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODProxyProcessor.cpp, строка 187 · function

```
void FHierarchicalLODProxyProcessor::OnMapChange(uint32 MapFlags)
```

Передаёт управление ClearProcessingData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает ClearProcessingData()
```

<a id="sym-947381"></a>

## FHierarchicalLODProxyProcessor::OnNewCurrentLevel

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODProxyProcessor.cpp, строка 192 · function

```
void FHierarchicalLODProxyProcessor::OnNewCurrentLevel()
```

Передаёт управление ClearProcessingData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает ClearProcessingData()
```

<a id="sym-947382"></a>

## FHierarchicalLODProxyProcessor::ClearProcessingData

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODProxyProcessor.cpp, строка 197 · function

```
void FHierarchicalLODProxyProcessor::ClearProcessingData()
```

AST · строки 197–202

```
199 Объявляет — FScopeLock Lock(&StateLock);
200 Вызывает JobActorMap.Empty()
201 Вызывает ToProcessJobs.Empty()
```

<a id="sym-947383"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 58 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogHierarchicalLODUtilities,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-947384"></a>

## FHierarchicalLODUtilities::ExtractSubActorsFromLODActor

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 62 · function

```
void FHierarchicalLODUtilities::ExtractSubActorsFromLODActor(AActor * Actor,TArray<AActor * > & InOutActors)
```

AST · строки 62–79

```
64 Объявляет — ALODActor* LODActor = CastChecked<ALODActor>(Actor);
65 Перебор — for (AActor* ChildActor : LODActor->SubActors)
67   Объявляет — TArray<AActor*> ChildActors;
68   Если (ChildActor->IsA<ALODActor>())
70     Вызывает ExtractSubActorsFromLODActor(ChildActor, ChildActors)
72   Иначе
74     Вызывает ChildActors.Add(ChildActor)
77   Вызывает InOutActors.Append(ChildActors)
```

<a id="sym-947385"></a>

## FHierarchicalLODUtilities::CalculateScreenSizeFromDrawDistance

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 81 · function

```
float FHierarchicalLODUtilities::CalculateScreenSizeFromDrawDistance(const float SphereRadius,const FMatrix & ProjectionMatrix,const float Distance)
```

AST · строки 81–84

```
83 Возвращает ComputeBoundsScreenSize(FVector::ZeroVector, SphereRadius, FVector(0.0f, 0.0f, Distance), ProjectionMatrix)
```

<a id="sym-947386"></a>

## FHierarchicalLODUtilities::CalculateDrawDistanceFromScreenSize

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 86 · function

```
float FHierarchicalLODUtilities::CalculateDrawDistanceFromScreenSize(const float SphereRadius,const float ScreenSize,const FMatrix & ProjectionMatrix)
```

Возвращает результат ComputeBoundsDrawDistance с аргументами ScreenSize, SphereRadius, ProjectionMatrix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает ComputeBoundsDrawDistance(ScreenSize, SphereRadius, ProjectionMatrix)
```

<a id="sym-947387"></a>

## GetHLODProxyName

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 91 · function

```
FString GetHLODProxyName(const FString & InLevelPackageName,const uint32 InHLODLevelIndex)
```

AST · строки 91–95

```
93 Объявляет — const FString BaseName = FPackageName::GetShortName(InLevelPackageName);
94 Возвращает FString::Printf(TEXT("%s_%i_HLOD"), *BaseName, InHLODLevelIndex)
```

<a id="sym-947388"></a>

## GetHLODProxyName

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 97 · function

```
FString GetHLODProxyName(const ULevel * InLevel,const uint32 InHLODLevelIndex)
```

AST · строки 97–102

```
99 Объявляет — UPackage* LevelOuterMost = InLevel->GetOutermost();
100 Объявляет — const FString PackageName = LevelOuterMost->GetPathName();
101 Возвращает GetHLODProxyName(PackageName, InHLODLevelIndex)
```

<a id="sym-947389"></a>

## GetHLODPackageName

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 104 · function

```
FString GetHLODPackageName(const FString & InLevelPackageName,const uint32 InHLODLevelIndex,FString & InOutHLODProxyName)
```

AST · строки 104–109

```
106 Объявляет — const FString PathName = FPackageName::GetLongPackagePath(InLevelPackageName);
107 Записывает в InOutHLODProxyName значение GetHLODProxyName(InLevelPackageName, InHLODLevelIndex)
108 Возвращает FString::Printf(TEXT("%s/HLOD/%s"), *PathName, *InOutHLODProxyName)
```

<a id="sym-947390"></a>

## FHierarchicalLODUtilities::GetWildcardOfHLODPackagesForPackage

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 111 · function

```
FString FHierarchicalLODUtilities::GetWildcardOfHLODPackagesForPackage(const FString & PackageName)
```

AST · строки 111–116

```
113 Объявляет — const FString PathName = FPackageName::GetLongPackagePath(PackageName);
114 Объявляет — const FString BaseName = FPackageName::GetShortName(PackageName);
115 Возвращает FString::Printf(TEXT("%s/HLOD/%s_*_HLOD"), *PathName, *BaseName)
```

<a id="sym-947391"></a>

## GetHLODPackageName

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 118 · function

```
FString GetHLODPackageName(const ULevel * InLevel,const uint32 InHLODLevelIndex,FString & InOutHLODProxyName)
```

AST · строки 118–138

```
121 Объявляет — FString LevelPackageName;
122 Если (ULevelStreaming* StreamingLevel = FLevelUtils::FindStreamingLevel(InLevel))
124   Записывает в LevelPackageName значение (StreamingLevel->PackageNameToLoad != NAME_None) ? StreamingLevel->PackageNameToLoad.ToString() : StreamingLevel->GetWorldAssetPackageName()
126 Иначе
128   Записывает в LevelPackageName значение InLevel->GetOutermost()->GetPathName()
131 Если (InLevel->GetWorld() && InLevel->GetWorld()->IsPlayInEditor())
133   Записывает в LevelPackageName значение UWorld::StripPIEPrefixFromPackageName(LevelPackageName, InLevel->GetWorld()->StreamingLevelsPrefix)
137 Возвращает GetHLODPackageName(LevelPackageName, InHLODLevelIndex, InOutHLODProxyName)
```

<a id="sym-947392"></a>

## FHierarchicalLODUtilities::CleanStandaloneAssetsInPackage

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 140 · function

```
void FHierarchicalLODUtilities::CleanStandaloneAssetsInPackage(UPackage * InPackage)
```

AST · строки 140–156

```
142 Объявляет — TArray<UObject*> Objects;
143 Вызывает GetObjectsWithOuter(InPackage, Objects)
144 Перебор — for(UObject* PackageObject : Objects)
146   Если (PackageObject->HasAnyFlags(RF_Standalone))
148     Если ( PackageObject->IsA<UStaticMesh>() || PackageObject->IsA<UTexture>() || PackageObject->IsA<UMaterialInterface>())
152       Вызывает PackageObject->ClearFlags(RF_Standalone)
```

<a id="sym-947393"></a>

## FHierarchicalLODUtilities::CreateOrRetrieveLevelHLODProxy

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 158 · function

```
UHLODProxy * FHierarchicalLODUtilities::CreateOrRetrieveLevelHLODProxy(const ULevel * InLevel,const uint32 HLODLevelIndex)
```

AST · строки 158–181

```
160 Объявляет — UPackage* HLODPackage = CreateOrRetrieveLevelHLODPackage(InLevel, HLODLevelIndex);
163 Объявляет — const FString HLODProxyName = GetHLODProxyName(InLevel, HLODLevelIndex);
164 Объявляет — UHLODProxy* Proxy = FindObject<UHLODProxy>(HLODPackage, *HLODProxyName);
167 Объявляет — UWorld* LevelWorld = UWorld::FindWorldInPackage(InLevel->GetOutermost());
170 Если (Proxy == nullptr || Proxy->GetMap() != LevelWorld)
173   Вызывает CleanStandaloneAssetsInPackage(HLODPackage)
176   Записывает в Proxy значение NewObject<UHLODProxy>(HLODPackage, *HLODProxyName, RF_Public | RF_Standalone)
177   Вызывает Proxy->SetMap(LevelWorld)
180 Возвращает Proxy
```

<a id="sym-947394"></a>

## FHierarchicalLODUtilities::CreateOrRetrieveLevelHLODPackage

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 183 · function

```
UPackage * FHierarchicalLODUtilities::CreateOrRetrieveLevelHLODPackage(const ULevel * InLevel,const uint32 HLODLevelIndex)
```

AST · строки 183–200

```
185 Вызывает checkf(InLevel != nullptr, TEXT("Invalid Level supplied"))
187 Объявляет — FString HLODProxyName;
188 Объявляет — const FString HLODLevelPackageName = GetHLODPackageName(InLevel, HLODLevelIndex, HLODProxyName);
191 Объявляет — bool bCreatedNewPackage = false;
192 Объявляет — UPackage* HLODPackage = CreatePackage( *HLODLevelPackageName);
193 Вызывает HLODPackage->FullyLoad()
194 Вызывает HLODPackage->SetPackageFlags(PKG_ContainsMapData)
197 Вызывает HLODPackage->SetLoadedPath(FPackagePath::FromPackageNameChecked(HLODLevelPackageName))
199 Возвращает HLODPackage
```

<a id="sym-947395"></a>

## FHierarchicalLODUtilities::RetrieveLevelHLODProxy

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 202 · function

```
UHLODProxy * FHierarchicalLODUtilities::RetrieveLevelHLODProxy(const ULevel * InLevel,const uint32 HLODLevelIndex)
```

AST · строки 202–211

```
204 Вызывает checkf(InLevel != nullptr, TEXT("Invalid Level supplied"))
205 Объявляет — FString HLODProxyName;
206 Объявляет — FCookLoadScope CookLoadScope(ECookLoadType::UsedInGame);
207 Объявляет — const FString HLODLevelPackageName = GetHLODPackageName(InLevel, HLODLevelIndex, HLODProxyName);
209 Объявляет — UHLODProxy* HLODProxy = LoadObject<UHLODProxy>(nullptr, *HLODLevelPackageName, nullptr, LOAD_Quiet | LOAD_NoWarn);
210 Возвращает HLODProxy
```

<a id="sym-947396"></a>

## FHierarchicalLODUtilities::RetrieveLevelHLODPackage

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 213 · function

```
UPackage * FHierarchicalLODUtilities::RetrieveLevelHLODPackage(const ULevel * InLevel,const uint32 HLODLevelIndex)
```

AST · строки 213–221

```
215 Объявляет — UHLODProxy* Proxy = RetrieveLevelHLODProxy(InLevel, HLODLevelIndex);
216 Если (Proxy)
218   Возвращает Proxy->GetOutermost()
220 Возвращает nullptr
```

<a id="sym-947397"></a>

## FHierarchicalLODUtilities::GetLevelHLODProxyName

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 223 · function

```
FString FHierarchicalLODUtilities::GetLevelHLODProxyName(const FString & InLevelPackageName,const uint32 InHLODLevelIndex)
```

AST · строки 223–228

```
225 Объявляет — FString HLODProxyName;
226 Объявляет — FString HLODPackageName = GetHLODPackageName(InLevelPackageName, InHLODLevelIndex, HLODProxyName);
227 Возвращает HLODPackageName + TEXT(".") + HLODProxyName
```

<a id="sym-947398"></a>

## GetImposterMeshName

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 230 · function

```
FString GetImposterMeshName(const UStaticMesh * InImposterMesh)
```

AST · строки 230–236

```
232 Объявляет — UPackage* MeshOuterMost = InImposterMesh->GetOutermost();
234 Объявляет — const FString BaseName = FPackageName::GetShortName(MeshOuterMost->GetPathName());
235 Возвращает FString::Printf(TEXT("%s_ImposterMesh"), *BaseName)
```

<a id="sym-947399"></a>

## GetImposterMeshPackageName

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 238 · function

```
FString GetImposterMeshPackageName(const UStaticMesh * InImposterMesh)
```

AST · строки 238–245

```
240 Объявляет — UPackage* MeshOuterMost = InImposterMesh->GetOutermost();
242 Объявляет — const FString PathName = FPackageName::GetLongPackagePath(MeshOuterMost->GetPathName());
243 Объявляет — const FString BaseName = FPackageName::GetShortName(MeshOuterMost->GetPathName());
244 Возвращает FString::Printf(TEXT("%s/%s_ImposterMesh"), *PathName, *BaseName)
```

<a id="sym-947400"></a>

## CreateOrRetrieveImposterMeshPackage

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 247 · function

```
UPackage * CreateOrRetrieveImposterMeshPackage(const UStaticMesh * InImposterMesh)
```

AST · строки 247–260

```
249 Вызывает checkf(InImposterMesh != nullptr, TEXT("Invalid mesh supplied"))
251 Объявляет — const FString MeshPackageName = GetImposterMeshPackageName(InImposterMesh);
253 Объявляет — UPackage* MeshPackage = CreatePackage( *MeshPackageName);
254 Вызывает MeshPackage->FullyLoad()
257 Вызывает MeshPackage->SetLoadedPath(FPackagePath::FromPackageNameChecked(MeshPackageName))
259 Возвращает MeshPackage
```

<a id="sym-947401"></a>

## GetImposterMaterial

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 262 · function

```
UMaterialInterface * GetImposterMaterial(UStaticMeshComponent * InComponent)
```

AST · строки 262–273

```
265 Объявляет — const int32 LODIndex = InComponent->GetStaticMesh()->GetNumLODs() - 1;
268 Объявляет — const FStaticMeshSectionArray& Sections = InComponent->GetStaticMesh()->GetRenderData()->LODResources[LODIndex].Sections;
269 Вызывает check(Sections.Num() == 1)
272 Возвращает InComponent->GetMaterial(Sections[0].MaterialIndex)
```

<a id="sym-947402"></a>

## CreateImposterStaticMesh

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 275 · function

```
UStaticMesh * CreateImposterStaticMesh(UStaticMeshComponent * InComponent,const FMeshProxySettings & InProxySettings)
```

AST · строки 275–394

```
277 Объявляет — UPackage* ImposterStaticMeshPackage = CreateOrRetrieveImposterMeshPackage(InComponent->GetStaticMesh());
279 Объявляет — const UStaticMesh* SourceImposterStaticMesh = InComponent->GetStaticMesh();
280 Объявляет — const FVector SourcePositiveBoundsExtension = SourceImposterStaticMesh->GetPositiveBoundsExtension();
281 Объявляет — const FVector SourceNegativeBoundsExtension = SourceImposterStaticMesh->GetNegativeBoundsExtension();
282 Объявляет — const bool SourceHasBoundsExtension = !SourcePositiveBoundsExtension.IsZero() || !SourceNegativeBoundsExtension.IsZero();
285 Объявляет — const FString ImposterStaticMeshName = GetImposterMeshName(SourceImposterStaticMesh);
286 Объявляет — UStaticMesh* ImposterStaticMesh = FindObject<UStaticMesh>(ImposterStaticMeshPackage, *ImposterStaticMeshName);
287 Объявляет — bool bMeshChanged = false;
289 Объявляет — FMeshDescription SourceMeshDesc;
290 Объявляет — const IMeshMergeUtilities& MeshMergeUtilities = FModuleManager::Get().LoadModuleChecked<IMeshMergeModule>("MeshMergeUtilities").GetUtilities();
291 Вызывает MeshMergeUtilities.RetrieveMeshDescription(InComponent->GetStaticMesh(), InComponent->GetStaticMesh()->GetNumLODs() - 1, SourceMeshDesc)
293 Если (ImposterStaticMesh == nullptr)
296   Записывает в ImposterStaticMesh значение NewObject<UStaticMesh>(ImposterStaticMeshPackage, *ImposterStaticMeshName, RF_Public | RF_Standalone)
297   Вызывает ImposterStaticMesh->InitResources()
300   Вызывает ImposterStaticMesh->SetLightingGuid()
303   Вызывает ImposterStaticMesh->SetLightMapResolution(InProxySettings.LightMapResolution)
304   Вызывает ImposterStaticMesh->SetLightMapCoordinateIndex(1)
307   Вызывает ImposterStaticMesh->SetNumSourceModels(0)
308   Объявляет — FStaticMeshSourceModel& SrcModel = ImposterStaticMesh->AddSourceModel();
310   Записывает в SrcModel.BuildSettings.bRecomputeNormals значение false
311   Записывает в SrcModel.BuildSettings.bRecomputeTangents значение false
312   Записывает в SrcModel.BuildSettings.bComputeWeightedNormals значение true
313   Записывает в SrcModel.BuildSettings.bRemoveDegenerates значение true
314   Записывает в SrcModel.BuildSettings.bUseHighPrecisionTangentBasis значение false
315   Записывает в SrcModel.BuildSettings.bUseFullPrecisionUVs значение false
316   Записывает в SrcModel.BuildSettings.bGenerateLightmapUVs значение InProxySettings.bGenerateLightmapUVs
317   Записывает в SrcModel.BuildSettings.bBuildReversedIndexBuffer значение false
318   Если (!InProxySettings.bAllowDistanceField)
320     Записывает в SrcModel.BuildSettings.DistanceFieldResolutionScale значение 0.0f
323   Вызывает ImposterStaticMesh->CreateMeshDescription(0, SourceMeshDesc)
326   Объявляет — FMeshSectionInfo Info = ImposterStaticMesh->GetSectionInfoMap().Get(0, 0);
327   Записывает в Info.bEnableCollision значение false
328   Вызывает ImposterStaticMesh->GetSectionInfoMap().Set(0, 0, Info)
330   Объявляет — UMaterialInterface* ImposterMaterial = GetImposterMaterial(InComponent);
332   Вызывает ImposterStaticMesh->SetStaticMaterials({ ImposterMaterial })
334   Записывает в bMeshChanged значение true
336 Иначе
339   Объявляет — FMeshDescription* ImposterMeshDesc = ImposterStaticMesh->GetMeshDescription(0);
340   Вызывает check(ImposterMeshDesc)
342   Объявляет — FSHAHash ImposterHash = FStaticMeshOperations::ComputeSHAHash(*ImposterMeshDesc, true);
343   Объявляет — FSHAHash SourceHash = FStaticMeshOperations::ComputeSHAHash(SourceMeshDesc, true);
345   Если (ImposterHash != SourceHash)
347     Записывает в *ImposterMeshDesc значение SourceMeshDesc
348     Записывает в bMeshChanged значение true
352   Если (!bMeshChanged && SourceHasBoundsExtension)
354     Записывает в bMeshChanged значение !SourcePositiveBoundsExtension.Equals(ImposterStaticMesh->GetNegativeBoundsExtension()) || !SourceNegativeBoundsExtension.Equals(ImposterStaticMesh->GetPositiveBoundsExtension())
359 Если (bMeshChanged)
362   Вызывает ImposterStaticMesh->CommitMeshDescription(0)
365   Вызывает ImposterStaticMesh->SetImportVersion(EImportStaticMeshVersion::LastVersion)
367   Вызывает ImposterStaticMesh->PostEditChange()
370   Если (SourceHasBoundsExtension)
372     Вызывает ImposterStaticMesh->SetPositiveBoundsExtension(SourceImposterStaticMesh->GetPositiveBoundsExtension())
373     Вызывает ImposterStaticMesh->SetNegativeBoundsExtension(SourceImposterStaticMesh->GetNegativeBoundsExtension())
375   Иначе
379     Если (ImposterStaticMesh->GetBoundingBox().GetVolume() == 0)
381       Объявляет — const FBox StaticMeshBox = ImposterStaticMesh->GetBoundingBox();
382       Объявляет — const FBox CombinedBox = StaticMeshBox + SourceImposterStaticMesh->GetBoundingBox();
383       Вызывает ImposterStaticMesh->SetPositiveBoundsExtension((CombinedBox.Max - StaticMeshBox.Max))
384       Вызывает ImposterStaticMesh->SetNegativeBoundsExtension((StaticMeshBox.Min - CombinedBox.Min))
388   Вызывает ImposterStaticMesh->CalculateExtendedBounds()
390   Вызывает ImposterStaticMesh->MarkPackageDirty()
393 Возвращает ImposterStaticMesh
```

<a id="sym-947403"></a>

## FHLODBuildParams::FHLODBuildParams

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 407 · function

```
FHLODBuildParams::FHLODBuildParams(const TArray<UPrimitiveComponent * > & InComponents,const FHierarchicalSimplification & InLODSetup)
```

AST · строки 407–420

```
408 Инициализирует — : Components(InComponents) , LODSetup(InLODSetup)
411 Объявляет — FMaterialProxySettings* MaterialProxySettings = LODSetup.GetSimplificationMethodMaterialSettings();
412 Если (MaterialProxySettings)
414   Вызывает MaterialProxySettings->ResolveTexelDensity(InComponents)
416 Иначе
418   Вызывает UE_LOGF(LogHierarchicalLODUtilities, Error, "Unsupported simplification method provided")
```

<a id="sym-947404"></a>

## GenerateHLODMesh_Simplify

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 430 · function

```
FHLODBuildResults GenerateHLODMesh_Simplify(const FHLODBuildParams & InBuildParams)
```

AST · строки 430–477

```
432 Объявляет — FHLODBuildResults HLODBuildResults;
434 Объявляет — const IMeshMergeUtilities& MeshMergeUtilities = FModuleManager::Get().LoadModuleChecked<IMeshMergeModule>("MeshMergeUtilities").GetUtilities();
437 Объявляет — IMeshReductionManagerModule& MeshReductionModule = FModuleManager::Get().LoadModuleChecked<IMeshReductionManagerModule>("MeshReductionInterface");
438 Объявляет — const bool bHasMeshReductionCapableModule = (MeshReductionModule.GetMeshMergingInterface() != nullptr);
440 Если (!bHasMeshReductionCapableModule)
442   Возвращает HLODBuildResults
445 Объявляет — FHierarchicalLODUtilitiesModule& Module = FModuleManager::LoadModuleChecked<FHierarchicalLODUtilitiesModule>("HierarchicalLODUtilities");
446 Объявляет — FHierarchicalLODProxyProcessor* Processor = Module.GetProxyProcessor();
448 Объявляет — FHierarchicalSimplification OverrideLODSetup = InBuildParams.LODSetup;
450 Объявляет — FMeshProxySettings ProxySettings = InBuildParams.LODSetup.ProxySetting;
451 Если (InBuildParams.LODActor->bOverrideMaterialMergeSettings)
453   Записывает в ProxySettings.MaterialSettings значение InBuildParams.LODActor->MaterialSettings
456 Если (InBuildParams.LODActor->bOverrideScreenSize)
458   Записывает в ProxySettings.ScreenSize значение InBuildParams.LODActor->ScreenSize
461 Если (InBuildParams.LODActor->bOverrideTransitionScreenSize)
463   Записывает в OverrideLODSetup.TransitionScreenSize значение InBuildParams.LODActor->TransitionScreenSize
466 Объявляет — FGuid JobID = Processor->AddProxyJob(InBuildParams.LODActor, InBuildParams.Proxy, OverrideLODSetup);
468 Объявляет — TArray<UStaticMeshComponent*> StaticMeshComponents;
469 Вызывает Algo::Transform(InBuildParams.Components, StaticMeshComponents, [](UPrimitiveComponent* InPrimitiveComponent) { return Cast<UStaticMeshComponent>(InPrimitiveComponent); })
471 Вызывает MeshMergeUtilities.CreateProxyMesh(StaticMeshComponents, ProxySettings, InBuildParams.BaseMaterial, InBuildParams.AssetsOuter, InBuildParams.PackageName, JobID, Processor->GetCallbackDelegate(), true, OverrideLODSetup.TransitionScreenSize)
474 Записывает в HLODBuildResults.bDeferredResults значение true
476 Возвращает HLODBuildResults
```

<a id="sym-947405"></a>

## GenerateHLODMesh_Simplify::__anon8d7bed580102

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 469 · function

```
GenerateHLODMesh_Simplify::__anon8d7bed580102(UPrimitiveComponent* InPrimitiveComponent)
```

Лямбда AST · строки 469–469

```
469 Захват лямбды — []
469 Возвращает Cast<UStaticMeshComponent>(InPrimitiveComponent)
```

<a id="sym-947406"></a>

## GenerateHLODMesh_Merge

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 479 · function

```
FHLODBuildResults GenerateHLODMesh_Merge(const FHLODBuildParams & InBuildParams)
```

AST · строки 479–508

```
481 Объявляет — const IMeshMergeUtilities& MeshMergeUtilities = FModuleManager::Get().LoadModuleChecked<IMeshMergeModule>("MeshMergeUtilities").GetUtilities();
483 Объявляет — FMeshMergingSettings MergeSettings = InBuildParams.LODSetup.MergeSetting;
484 Если (InBuildParams.LODActor->bOverrideMaterialMergeSettings)
486   Записывает в MergeSettings.MaterialSettings значение InBuildParams.LODActor->MaterialSettings
490 Вызывает InBuildParams.LODActor->UpdateSubActorLODParents()
492 Объявляет — FHLODBuildResults HLODBuildResults;
494 Объявляет — TArray<UObject*> OutAssets;
495 Вызывает MeshMergeUtilities.MergeComponentsToStaticMesh(InBuildParams.Components, InBuildParams.LODActor->GetWorld(), MergeSettings, InBuildParams.BaseMaterial, InBuildParams.AssetsOuter, InBuildParams.PackageName, OutAssets, HLODBuildResults.HLODLocation, InBuildParams.LODSetup.TransitionScreenSize, true)
498 Перебор — for (UObject* Asset : OutAssets)
500   Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(Asset))
502     Записывает в HLODBuildResults.HLODMesh значение StaticMesh
503     Выходит из ближайшего цикла или switch — break;
507 Возвращает HLODBuildResults
```

<a id="sym-947407"></a>

## GenerateHLODMesh_Approximate

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 510 · function

```
FHLODBuildResults GenerateHLODMesh_Approximate(const FHLODBuildParams & InBuildParams)
```

AST · строки 510–638

```
512 Объявляет — FHLODBuildResults HLODBuildResults;
514 Объявляет — IGeometryProcessingInterfacesModule* GeomProcInterfaces = FModuleManager::Get().LoadModulePtr<IGeometryProcessingInterfacesModule>("GeometryProcessingInterfaces");
515 Объявляет — IGeometryProcessing_ApproximateActors* ApproxActorsAPI = GeomProcInterfaces ? GeomProcInterfaces->GetApproximateActorsImplementation() : nullptr;
516 Объявляет — const bool bHasApproximateActorsModule = ApproxActorsAPI != nullptr;
518 Если (!ApproxActorsAPI)
520   Возвращает HLODBuildResults
523 Объявляет — const FMeshApproximationSettings& UseSettings = InBuildParams.LODSetup.ApproximateSettings;
524 Объявляет — UMaterialInterface* HLODMaterial = InBuildParams.BaseMaterial;
526 Объявляет — IGeometryProcessing_ApproximateActors::FOptions Options = ApproxActorsAPI->ConstructOptions(UseSettings);
527 Записывает в Options.bGenerateLightmapUVs значение false
528 Записывает в Options.bCreatePhysicsBody значение false
531 Записывает в Options.BakeMaterial значение HLODMaterial
532 Если (!FMaterialUtilities::IsValidFlattenMaterial(Options.BakeMaterial))
534   Записывает в Options.BakeMaterial значение GEngine->DefaultFlattenMaterial
536 Записывает в Options.BaseColorTexParamName значение FName(FMaterialUtilities::GetFlattenMaterialTextureName(EFlattenMaterialProperties::Diffuse, Options.BakeMaterial))
537 Записывает в Options.NormalTexParamName значение FName(FMaterialUtilities::GetFlattenMaterialTextureName(EFlattenMaterialProperties::Normal, Options.BakeMaterial))
538 Записывает в Options.MetallicTexParamName значение FName(FMaterialUtilities::GetFlattenMaterialTextureName(EFlattenMaterialProperties::Metallic, Options.BakeMaterial))
539 Записывает в Options.RoughnessTexParamName значение FName(FMaterialUtilities::GetFlattenMaterialTextureName(EFlattenMaterialProperties::Roughness, Options.BakeMaterial))
540 Записывает в Options.SpecularTexParamName значение FName(FMaterialUtilities::GetFlattenMaterialTextureName(EFlattenMaterialProperties::Specular, Options.BakeMaterial))
541 Записывает в Options.EmissiveTexParamName значение FName("EmissiveHDRTexture")
542 Записывает в Options.bUsePackedMRS значение true
543 Записывает в Options.PackedMRSTexParamName значение FName("PackedTexture")
546 Объявляет — const FString NewAssetNamePrefix(TEXT("NEWASSET_"));
547 Объявляет — FString PackageName = InBuildParams.AssetsOuter->GetPackage()->GetName();
548 Объявляет — FString PackagePath = FPackageName::GetLongPackagePath(PackageName);
549 Объявляет — FString AssetName = FPackageName::GetLongPackageAssetName(PackageName);
550 Записывает в Options.BasePackagePath значение PackagePath / NewAssetNamePrefix + AssetName
553 Объявляет — IGeometryProcessing_ApproximateActors::FInput Input;
554 Вызывает Algo::Transform(InBuildParams.Components, Input.Components, [](UPrimitiveComponent* PrimitiveComponent) { return PrimitiveComponent; })
556 Объявляет — IGeometryProcessing_ApproximateActors::FResults Results;
557 Вызывает ApproxActorsAPI->ApproximateActors(Input, Options, Results)
559 Объявляет — auto RenameNewAsset = [&PackagePath, &NewAssetNamePrefix, &InBuildParams](UObject* NewAsset) { FString AssetName = NewAsset->GetName(); AssetName.RemoveFromStart(NewAssetNamePrefix); // Add a prefix to the generated static mesh, otherwise it would share the same name as the HLOD Proxy object. if (NewAsset->IsA<UStaticMesh>()) { AssetName += TEXT("_Mesh"); } // Remplace existing asset UObject* AssetToReplace = StaticFindObjectFast(UObject::StaticClass(), InBuildParams.AssetsOuter, *AssetName); if (AssetToReplace) { // Replace references TArray<UObject*> ObjectsToReplace(&AssetToReplace, 1); ObjectTools::ForceReplaceReferences(NewAsset, ObjectsToReplace); // Move the previous asset to the transient package AssetToReplace->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_NonTransactional); } NewAsset->Rename(*AssetName, InBuildParams.AssetsOuter, REN_NonTransactional | REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch); };
585 Вызывает Algo::ForEach(Results.NewMeshAssets, RenameNewAsset)
586 Вызывает Algo::ForEach(Results.NewMaterials, RenameNewAsset)
587 Вызывает Algo::ForEach(Results.NewTextures, RenameNewAsset)
589 Если (Results.ResultCode == IGeometryProcessing_ApproximateActors::EResultCode::Success)
592   Если (ensure(Results.NewMeshAssets.Num() == 1))
594     Записывает в HLODBuildResults.HLODMesh значение Results.NewMeshAssets[0]
598   Перебор — for (UMaterialInterface* Material : Results.NewMaterials)
600     Объявляет — UMaterialInstance* MaterialInst = CastChecked<UMaterialInstance>(Material);
602     Объявляет — FStaticParameterSet StaticParameterSet;
604     Объявляет — auto SetStaticSwitch = [&StaticParameterSet](FName ParamName, bool bSet) { if (bSet) { FStaticSwitchParameter SwitchParameter; SwitchParameter.ParameterInfo.Name = ParamName; SwitchParameter.Value = true; SwitchParameter.bOverride = true; StaticParameterSet.StaticSwitchParameters.Add(SwitchParameter); } };
617     Вызывает SetStaticSwitch("UseBaseColor", Options.bBakeBaseColor)
618     Вызывает SetStaticSwitch("UseDiffuse", Options.bBakeBaseColor)
619     Вызывает SetStaticSwitch("UseRoughness", Options.bBakeRoughness)
620     Вызывает SetStaticSwitch("UseMetallic", Options.bBakeMetallic)
621     Вызывает SetStaticSwitch("UseSpecular", Options.bBakeSpecular)
622     Вызывает SetStaticSwitch("UseEmissive", Options.bBakeEmissive)
623     Вызывает SetStaticSwitch("UseEmissiveColor", Options.bBakeEmissive)
624     Вызывает SetStaticSwitch("UseEmissiveHDR", Options.bBakeEmissive)
625     Вызывает SetStaticSwitch("UseNormal", Options.bBakeNormalMap)
626     Вызывает SetStaticSwitch("PackMetallic", Options.bUsePackedMRS)
627     Вызывает SetStaticSwitch("PackSpecular", Options.bUsePackedMRS)
628     Вызывает SetStaticSwitch("PackRoughness", Options.bUsePackedMRS)
631     Вызывает MaterialInst->UpdateStaticPermutation(StaticParameterSet)
632     Вызывает MaterialInst->InitStaticPermutation()
633     Вызывает MaterialInst->PostEditChange()
637 Возвращает HLODBuildResults
```

<a id="sym-947408"></a>

## GenerateHLODMesh_Approximate::__anon8d7bed580202

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 554 · function

```
GenerateHLODMesh_Approximate::__anon8d7bed580202(UPrimitiveComponent* PrimitiveComponent)
```

Лямбда AST · строки 554–554

```
554 Захват лямбды — []
554 Возвращает PrimitiveComponent
```

<a id="sym-947409"></a>

## GenerateHLODMesh_Approximate::__anon8d7bed580302

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 560 · function

```
GenerateHLODMesh_Approximate::__anon8d7bed580302(UObject* NewAsset)
```

Лямбда AST · строки 560–583

```
559 Захват лямбды — [&PackagePath, &NewAssetNamePrefix, &InBuildParams]
561 Объявляет — FString AssetName = NewAsset->GetName();
562 Вызывает AssetName.RemoveFromStart(NewAssetNamePrefix)
565 Если (NewAsset->IsA<UStaticMesh>())
567   Обновляет AssetName операцией += с TEXT("_Mesh")
571 Объявляет — UObject* AssetToReplace = StaticFindObjectFast(UObject::StaticClass(), InBuildParams.AssetsOuter, *AssetName);
572 Если (AssetToReplace)
575   Объявляет — TArray<UObject*> ObjectsToReplace(&AssetToReplace, 1);
576   Вызывает ObjectTools::ForceReplaceReferences(NewAsset, ObjectsToReplace)
579   Вызывает AssetToReplace->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_NonTransactional)
582 Вызывает NewAsset->Rename(*AssetName, InBuildParams.AssetsOuter, REN_NonTransactional | REN_DontCreateRedirectors | REN_AllowPackageLinkerMismatch)
```

<a id="sym-947410"></a>

## GenerateHLODMesh_Approximate::__anon8d7bed580402

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 605 · function

```
GenerateHLODMesh_Approximate::__anon8d7bed580402(FName ParamName, bool bSet)
```

Лямбда AST · строки 605–614

```
604 Захват лямбды — [&StaticParameterSet]
606 Если (bSet)
608   Объявляет — FStaticSwitchParameter SwitchParameter;
609   Записывает в SwitchParameter.ParameterInfo.Name значение ParamName
610   Записывает в SwitchParameter.Value значение true
611   Записывает в SwitchParameter.bOverride значение true
612   Вызывает StaticParameterSet.StaticSwitchParameters.Add(SwitchParameter)
```

<a id="sym-947411"></a>

## FHierarchicalLODUtilities::BuildStaticMeshForLODActor

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 641 · function

```
bool FHierarchicalLODUtilities::BuildStaticMeshForLODActor(ALODActor * LODActor,UHLODProxy * Proxy,const FHierarchicalSimplification & LODSetup,UMaterialInterface * InBaseMaterial)
```

AST · строки 641–854

```
643 Если (!Proxy || !LODActor)
645   Возвращает false
648 Вызывает UE_LOGF(LogHierarchicalLODUtilities, Log, "Building Proxy Mesh for Cluster %ls", *LODActor->GetName())
649 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_BuildProxyMesh", "Building Proxy Mesh for Cluster"));
652 Вызывает LODActor->Modify(false)
653 Вызывает Proxy->Modify()
656 Вызывает Proxy->Clean()
657 Объявляет — UPackage* AssetsOuter = Proxy->GetOutermost();
659 Объявляет — TArray<UPrimitiveComponent*> AllComponents;
660 Вызывает UHLODProxy::ExtractComponents(LODActor, AllComponents)
663 Если (!ensure(AllComponents.Num() > 0))
665   Возвращает false
668 Объявляет — TArray<UStaticMeshComponent*> AllInstances;
669 Если (LODSetup.MergeSetting.bIncludeImposters)
672   Перебор — for (UPrimitiveComponent* Component : AllComponents)
674     Если (UStaticMeshComponent* StaticMeshComponent = Cast<UStaticMeshComponent>(Component))
676       Если (LODActor->ShouldUseInstancing(StaticMeshComponent))
678         Вызывает AllInstances.Add(StaticMeshComponent)
684   Вызывает AllComponents.RemoveAll([&](UPrimitiveComponent* Component) { return AllInstances.Contains(Component); })
687 Если (AllComponents.Num() > 0)
689   Объявляет — FHLODBuildParams HLODBuildParams(AllComponents, LODSetup);
690   Записывает в HLODBuildParams.LODActor значение LODActor
691   Записывает в HLODBuildParams.Proxy значение Proxy
692   Записывает в HLODBuildParams.BaseMaterial значение InBaseMaterial
693   Записывает в HLODBuildParams.AssetsOuter значение AssetsOuter
696   Объявляет — FString LODActorTag = LODActor->GetLODActorTag();
697   Если (LODActorTag.IsEmpty())
699     Объявляет — const AActor* FirstActor = UHLODProxy::FindFirstActor(LODActor);
700     Записывает в LODActorTag значение *FirstActor->GetName()
702   Записывает в HLODBuildParams.PackageName значение FString::Printf(TEXT("%s_%i_%s"), *(AssetsOuter->GetName()), LODActor->LODLevel - 1, *LODActorTag)
704   Объявляет — FHLODBuildResults HLODBuildResults;
705   Выбор ветви — switch (LODSetup.SimplificationMethod)
707     Ветка EHierarchicalSimplificationMethod::Merge
708       Записывает в HLODBuildResults значение GenerateHLODMesh_Merge(HLODBuildParams)
709       Выходит из ближайшего цикла или switch — break;
710     Ветка EHierarchicalSimplificationMethod::Simplify
711       Записывает в HLODBuildResults значение GenerateHLODMesh_Simplify(HLODBuildParams)
712       Выходит из ближайшего цикла или switch — break;
713     Ветка EHierarchicalSimplificationMethod::Approximate
714       Записывает в HLODBuildResults значение GenerateHLODMesh_Approximate(HLODBuildParams)
715       Выходит из ближайшего цикла или switch — break;
717     Ветка default
718       Вызывает UE_LOGF(LogHierarchicalLODUtilities, Error, "Unsupported simplification method provided")
719       Возвращает false
722   Если (!HLODBuildResults.bDeferredResults)
724     Если (!HLODBuildResults.HLODMesh)
726       Вызывает UE_LOGF(LogHierarchicalLODUtilities, Warning, "No HLOD mesh generated")
727       Возвращает false
730     Объявляет — UStaticMesh* MainMesh = HLODBuildResults.HLODMesh;
733     Вызывает MainMesh->MarkAsNotHavingNavigationData()
735     Объявляет — bool bDirtyPackage = false;
736     Объявляет — UStaticMesh* PreviousStaticMesh = LODActor->GetStaticMeshComponent()->GetStaticMesh();
737     Обновляет bDirtyPackage операцией |= с (MainMesh != PreviousStaticMesh)
738     Вызывает LODActor->SetStaticMesh(MainMesh)
739     Обновляет bDirtyPackage операцией |= с (LODActor->GetActorLocation() != HLODBuildResults.HLODLocation)
740     Вызывает LODActor->SetActorLocation(HLODBuildResults.HLODLocation)
743     Объявляет — FProjectStatus ProjectStatus;
744     Если (IProjectManager::Get().QueryStatusForCurrentProject(ProjectStatus) && (ProjectStatus.IsTargetPlatformSupported(TEXT("Android")) || ProjectStatus.IsTargetPlatformSupported(TEXT("IOS"))))
746       Если (MainMesh->GetRenderData() && MainMesh->GetRenderData()->LODResources.Num() && MainMesh->GetRenderData()->LODResources[0].IndexBuffer.Is32Bit())
748         Вызывает FMessageLog("HLODResults").Warning() ->AddToken(FUObjectToken::Create(LODActor)) ->AddToken(FTextToken::Create(LOCTEXT("HLODError_MeshNotBuildTwo", " Mesh has more that 65535 vertices, incompatible with mobile; forcing 16-bit (will probably cause rendering issues).")))
755     Объявляет — static const float FOVRad = 90.0f * (float)PI / 360.0f;
756     Объявляет — static const FMatrix ProjectionMatrix = FPerspectiveMatrix(FOVRad, 1920, 1080, 0.01f);
757     Объявляет — FBoxSphereBounds Bounds = LODActor->GetStaticMeshComponent()->CalcBounds(FTransform());
759     Объявляет — float DrawDistance;
760     Если (LODSetup.bUseOverrideDrawDistance)
762       Записывает в DrawDistance значение LODSetup.OverrideDrawDistance
764     Иначе
766       Записывает в DrawDistance значение CalculateDrawDistanceFromScreenSize(Bounds.SphereRadius, LODSetup.TransitionScreenSize, ProjectionMatrix)
769     Обновляет bDirtyPackage операцией |= с (LODActor->GetDrawDistance() != DrawDistance)
770     Вызывает LODActor->SetDrawDistance(DrawDistance)
772     Обновляет bDirtyPackage операцией |= с (LODActor->GetStaticMeshComponent()->bRayTracingFarField != true)
773     Записывает в LODActor->GetStaticMeshComponent()->bRayTracingFarField значение true
775     Вызывает LODActor->DetermineShadowingFlags()
778     Объявляет — const UHLODProxy* PreviousProxy = LODActor->GetProxy();
779     Вызывает Proxy->AddMesh(LODActor, MainMesh, UHLODProxy::GenerateKeyForActor(LODActor))
780     Обновляет bDirtyPackage операцией |= с (LODActor->GetProxy() != PreviousProxy)
782     Если (bDirtyPackage && !LODActor->WasBuiltFromHLODDesc())
784       Вызывает LODActor->MarkPackageDirty()
789     Вызывает CleanStandaloneAssetsInPackage(AssetsOuter)
792     Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
797 Вызывает LODActor->ClearInstances()
798 Если (AllInstances.Num() > 0)
800   Операция — struct FLODInstanceBatch { UStaticMesh* StaticMesh; TArray<FTransform> Transforms; TArray<FCustomPrimitiveData> CustomPrimitiveData; }
808   Объявляет — TMap<FHLODInstancingKey, FLODInstanceBatch> InstancesBatches;
809   Перебор — for (UStaticMeshComponent* SMC : AllInstances)
811     Объявляет — UStaticMesh* StaticMesh = SMC->GetStaticMesh();
812     Вызывает check(StaticMesh)
814     Объявляет — UMaterialInterface* InstanceMaterial = GetImposterMaterial(SMC);
816     Объявляет — FHLODInstancingKey Key(SMC->GetStaticMesh(), InstanceMaterial);
817     Вызывает check(Key.IsValid())
819     Объявляет — FLODInstanceBatch& LODInstanceBatch = InstancesBatches.FindOrAdd(Key);
821     Объявляет — FTransform ComponentTransformWS = SMC->GetComponentTransform();
824     Если (UInstancedStaticMeshComponent* InstancedSMC = Cast<UInstancedStaticMeshComponent>(SMC))
826       Вызывает LODInstanceBatch.Transforms.Reserve(LODInstanceBatch.Transforms.Num() + InstancedSMC->GetInstanceCount())
827       Перебор — for (const FInstancedStaticMeshInstanceData& InstanceData : InstancedSMC->PerInstanceSMData)
829         Объявляет — FTransform InstanceTransformWS = FTransform(InstanceData.Transform) * ComponentTransformWS;
830         Вызывает LODInstanceBatch.Transforms.Add(InstanceTransformWS)
833     Иначе
835       Вызывает LODInstanceBatch.Transforms.Add(ComponentTransformWS)
836       Вызывает LODInstanceBatch.CustomPrimitiveData.Add(SMC->GetCustomPrimitiveData())
840     Если (LODInstanceBatch.StaticMesh == nullptr)
842       Записывает в LODInstanceBatch.StaticMesh значение CreateImposterStaticMesh(SMC, LODSetup.ProxySetting)
847   Перебор — for (const auto& ImposterBatch : InstancesBatches)
849     Вызывает LODActor->AddInstances(ImposterBatch.Value.StaticMesh, ImposterBatch.Key.Material, ImposterBatch.Value.Transforms, ImposterBatch.Value.CustomPrimitiveData)
853 Возвращает true
```

<a id="sym-947412"></a>

## FHierarchicalLODUtilities::BuildStaticMeshForLODActor::__anon8d7bed580502

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 684 · function

```
FHierarchicalLODUtilities::BuildStaticMeshForLODActor::__anon8d7bed580502(UPrimitiveComponent* Component)
```

Лямбда AST · строки 684–684

```
684 Захват лямбды — [&]
684 Возвращает AllInstances.Contains(Component)
```

<a id="sym-947413"></a>

## FHierarchicalLODUtilities::ShouldGenerateCluster

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 856 · function

```
EClusterGenerationError FHierarchicalLODUtilities::ShouldGenerateCluster(AActor * Actor,const int32 HLODLevelIndex)
```

AST · строки 856–923

```
858 Если (!Actor)
860   Возвращает EClusterGenerationError::InvalidActor
863 Если (Actor->IsHidden())
865   Возвращает EClusterGenerationError::ActorHiddenInGame
868 Если (!Actor->bEnableAutoLODGeneration)
870   Возвращает EClusterGenerationError::ExcludedActor
873 Объявляет — ALODActor* LODActor = Cast<ALODActor>(Actor);
874 Если (LODActor)
876   Возвращает EClusterGenerationError::LODActor
879 Объявляет — FVector Origin, Extent;
880 Вызывает Actor->GetActorBounds(false, Origin, Extent)
881 Если (Extent.SizeSquared() <= 0.1)
883   Возвращает EClusterGenerationError::ActorTooSmall
887 Объявляет — TArray<UStaticMeshComponent*> Components;
888 Вызывает Actor->GetComponents(Components)
890 Объявляет — int32 ValidComponentCount = 0;
893 Объявляет — EClusterGenerationError ErrorType = EClusterGenerationError::None;
895 Если (Components.Num() > 0)
897   Перебор — for (UStaticMeshComponent* ComponentIter : Components)
899     Если (ComponentIter->GetLODParentPrimitive())
901       Возвращает EClusterGenerationError::AlreadyClustered
904     Если (ComponentIter->bHiddenInGame)
906       Возвращает EClusterGenerationError::ComponentHiddenInGame
910     Если (ComponentIter->ShouldGenerateAutoLOD(HLODLevelIndex))
912       Операция — ++ValidComponentCount
913       Обновляет ErrorType операцией |= с EClusterGenerationError::ValidActor
915     Иначе
917       Обновляет ErrorType операцией |= с (ComponentIter->bEnableAutoLODGeneration ? EClusterGenerationError::MoveableComponent: EClusterGenerationError::ExcludedComponent)
922 Возвращает ErrorType
```

<a id="sym-947414"></a>

## FHierarchicalLODUtilities::GetParentLODActor

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 925 · function

```
ALODActor * FHierarchicalLODUtilities::GetParentLODActor(const AActor * InActor)
```

AST · строки 925–945

```
927 Если (InActor)
929   Объявляет — TArray<UStaticMeshComponent*> ComponentArray;
930   Вызывает InActor->GetComponents(ComponentArray)
931   Перебор — for (auto Component : ComponentArray)
933     Объявляет — UPrimitiveComponent* ParentComponent = Component->GetLODParentPrimitive();
934     Если (ParentComponent)
936       Если (ALODActor* ParentActor = Cast<ALODActor>(ParentComponent->GetOwner()))
938         Возвращает ParentActor
944 Возвращает nullptr
```

<a id="sym-947415"></a>

## FHierarchicalLODUtilities::DestroyCluster

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 947 · function

```
void FHierarchicalLODUtilities::DestroyCluster(ALODActor * InActor)
```

AST · строки 947–982

```
950 Объявляет — AActor* Actor = InActor;
951 Объявляет — UWorld* World = Actor->GetWorld();
952 Объявляет — ALODActor* ParentLOD = GetParentLODActor(InActor);
955 Объявляет — bool bShouldDirtyLevel = !InActor->WasBuiltFromHLODDesc();
957 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_DeleteCluster", "Deleting a (invalid) Cluster"));
958 Вызывает Actor->Modify(bShouldDirtyLevel)
960 Объявляет — UHLODProxy* HLODProxy = InActor->GetProxy();
962 Если (ParentLOD != nullptr)
964   Вызывает ParentLOD->Modify(bShouldDirtyLevel)
965   Вызывает ParentLOD->RemoveSubActor(Actor)
969 Цикл с условием — while (InActor->SubActors.Num())
971   Объявляет — AActor* SubActor = InActor->SubActors[0];
972   Вызывает SubActor->Modify(bShouldDirtyLevel)
973   Вызывает InActor->RemoveSubActor(SubActor)
976 Вызывает World->DestroyActor(InActor, false)
978 Если (ParentLOD != nullptr && !ParentLOD->HasAnySubActors())
980   Вызывает DestroyCluster(ParentLOD)
```

<a id="sym-947416"></a>

## FHierarchicalLODUtilities::CreateNewClusterActor

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 984 · function

```
ALODActor * FHierarchicalLODUtilities::CreateNewClusterActor(UWorld * InWorld,const int32 InLODLevel,AWorldSettings * WorldSettings)
```

AST · строки 984–1007

```
987 Вызывает check(InWorld != nullptr && WorldSettings != nullptr && InLODLevel >= 0)
988 Объявляет — const TArray<struct FHierarchicalSimplification>& HierarchicalLODSetups = InWorld->GetWorldSettings()->GetHierarchicalLODSetup();
989 Если (HierarchicalLODSetups.Num() == 0 || HierarchicalLODSetups.Num() < InLODLevel)
991   Возвращает nullptr
995 Объявляет — FActorSpawnParameters ActorSpawnParams;
996 Записывает в ActorSpawnParams.ObjectFlags значение GetDefault<UHierarchicalLODSettings>()->bSaveLODActorsToHLODPackages ? EObjectFlags::RF_Transient | EObjectFlags::RF_DuplicateTransient : EObjectFlags::RF_NoFlags
999 Объявляет — ALODActor* NewActor = InWorld->SpawnActor<ALODActor>(ALODActor::StaticClass(), ActorSpawnParams);
1000 Записывает в NewActor->LODLevel значение InLODLevel + 1
1001 Записывает в NewActor->CachedNumHLODLevels значение WorldSettings->GetNumHierarchicalLODLevels()
1002 Вызывает NewActor->SetDrawDistance(0.0f)
1003 Вызывает NewActor->SetStaticMesh(nullptr)
1004 Вызывает NewActor->PostEditChange()
1006 Возвращает NewActor
```

<a id="sym-947417"></a>

## FHierarchicalLODUtilities::CreateNewClusterFromActors

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 1009 · function

```
ALODActor * FHierarchicalLODUtilities::CreateNewClusterFromActors(UWorld * InWorld,AWorldSettings * WorldSettings,const TArray<AActor * > & InActors,const int32 InLODLevel)
```

AST · строки 1009–1068

```
1011 Вызывает checkf(InWorld != nullptr, TEXT("Invalid world"))
1012 Вызывает checkf(InActors.Num() > 0, TEXT("Zero number of sub actors"))
1013 Вызывает checkf(WorldSettings != nullptr, TEXT("Invalid world settings"))
1015 Объявляет — const bool bWasWorldPackageDirty = InWorld->GetOutermost()->IsDirty();
1017 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_CreateNewCluster", "Create new Cluster"));
1018 Вызывает InWorld->Modify(false)
1021 Объявляет — ALODActor* NewCluster = CreateNewClusterActor(InWorld, InLODLevel, WorldSettings);
1022 Вызывает checkf(NewCluster != nullptr, TEXT("Failed to create a new cluster"))
1025 Перебор — for (AActor* Actor : InActors)
1027   Вызывает checkf(Actor != nullptr, TEXT("Invalid actor in InActors"))
1030   Объявляет — ALODActor* ParentActor = GetParentLODActor(Actor);
1031   Если (ParentActor != nullptr)
1034     Вызывает ParentActor->Modify()
1035     Вызывает ParentActor->RemoveSubActor(Actor)
1038     Если (!ParentActor->HasAnySubActors())
1040       Вызывает DestroyCluster(ParentActor)
1045   Вызывает NewCluster->AddSubActor(Actor)
1049 Вызывает NewCluster->UpdateSubActorLODParents()
1051 Если (GetDefault<UHierarchicalLODSettings>()->bSaveLODActorsToHLODPackages)
1053   Объявляет — UHLODProxy* Proxy = CreateOrRetrieveLevelHLODProxy(InWorld->PersistentLevel, NewCluster->LODLevel - 1);
1054   Вызывает Proxy->AddLODActor(NewCluster)
1057   Если (!bWasWorldPackageDirty)
1059     Вызывает InWorld->GetOutermost()->SetDirtyFlag(false)
1062 Иначе
1064   Вызывает NewCluster->MarkPackageDirty()
1067 Возвращает NewCluster
```

<a id="sym-947418"></a>

## FHierarchicalLODUtilities::RemoveActorFromCluster

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 1070 · function

```
const bool FHierarchicalLODUtilities::RemoveActorFromCluster(AActor * InActor)
```

AST · строки 1070–1092

```
1072 Вызывает checkf(InActor != nullptr, TEXT("Invalid InActor"))
1074 Объявляет — bool bSucces = false;
1076 Объявляет — ALODActor* ParentActor = GetParentLODActor(InActor);
1077 Если (ParentActor != nullptr)
1079   Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_RemoveActorFromCluster", "Remove Actor From Cluster"));
1080   Вызывает ParentActor->Modify()
1081   Вызывает InActor->Modify()
1083   Записывает в bSucces значение ParentActor->RemoveSubActor(InActor)
1085   Если (!ParentActor->HasAnySubActors())
1087     Вызывает DestroyCluster(ParentActor)
1091 Возвращает bSucces
```

<a id="sym-947419"></a>

## FHierarchicalLODUtilities::AddActorToCluster

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 1094 · function

```
const bool FHierarchicalLODUtilities::AddActorToCluster(AActor * InActor,ALODActor * InParentActor)
```

AST · строки 1094–1115

```
1096 Вызывает checkf(InActor != nullptr, TEXT("Invalid InActor"))
1097 Вызывает checkf(InParentActor != nullptr, TEXT("Invalid InParentActor"))
1100 Объявляет — const bool bActorWasClustered = RemoveActorFromCluster(InActor);
1103 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_AddActorToCluster", "Add Actor To Cluster"));
1104 Вызывает InParentActor->Modify()
1105 Вызывает InActor->Modify()
1108 Вызывает InParentActor->AddSubActor(InActor)
1110 Ветка препроцессора — #if WITH_EDITOR
1111   Вызывает GEditor->BroadcastHLODActorAdded(InActor, InParentActor)
1114 Возвращает true
```

<a id="sym-947420"></a>

## FHierarchicalLODUtilities::MergeClusters

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 1117 · function

```
const bool FHierarchicalLODUtilities::MergeClusters(ALODActor * TargetCluster,ALODActor * SourceCluster)
```

AST · строки 1117–1138

```
1119 Вызывает checkf(TargetCluster != nullptr&& TargetCluster->SubActors.Num() > 0, TEXT("Invalid InActor"))
1120 Вызывает checkf(SourceCluster != nullptr && SourceCluster->SubActors.Num() > 0, TEXT("Invalid InParentActor"))
1122 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_MergeClusters", "Merge Clusters"));
1123 Вызывает TargetCluster->Modify()
1124 Вызывает SourceCluster->Modify()
1126 Цикл с условием — while (SourceCluster->SubActors.Num())
1128   Объявляет — AActor* SubActor = SourceCluster->SubActors.Last();
1129   Вызывает AddActorToCluster(SubActor, TargetCluster)
1132 Если (!SourceCluster->HasAnySubActors())
1134   Вызывает DestroyCluster(SourceCluster)
1137 Возвращает true
```

<a id="sym-947421"></a>

## FHierarchicalLODUtilities::AreActorsInSamePersistingLevel

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 1140 · function

```
const bool FHierarchicalLODUtilities::AreActorsInSamePersistingLevel(const TArray<AActor * > & InActors)
```

AST · строки 1140–1160

```
1142 Объявляет — ULevel* Level = nullptr;
1143 Объявляет — bool bSameLevelInstance = true;
1144 Перебор — for (AActor* Actor : InActors)
1146   Если (Level == nullptr)
1148     Записывает в Level значение Actor->GetLevel()
1151   Обновляет bSameLevelInstance операцией &= с (Level == Actor->GetLevel())
1153   Если (!bSameLevelInstance)
1155     Выходит из ближайшего цикла или switch — break;
1159 Возвращает bSameLevelInstance
```

<a id="sym-947422"></a>

## FHierarchicalLODUtilities::AreClustersInSameHLODLevel

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 1162 · function

```
const bool FHierarchicalLODUtilities::AreClustersInSameHLODLevel(const TArray<ALODActor * > & InLODActors)
```

AST · строки 1162–1182

```
1164 Объявляет — int32 HLODLevel = -1;
1165 Объявляет — bool bSameHLODLevel = true;
1166 Перебор — for (ALODActor* LODActor : InLODActors)
1168   Если (HLODLevel == -1)
1170     Записывает в HLODLevel значение LODActor->LODLevel
1173   Обновляет bSameHLODLevel операцией &= с (HLODLevel == LODActor->LODLevel)
1175   Если (!bSameHLODLevel)
1177     Выходит из ближайшего цикла или switch — break;
1181 Возвращает bSameHLODLevel
```

<a id="sym-947423"></a>

## FHierarchicalLODUtilities::AreActorsInSameHLODLevel

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 1184 · function

```
const bool FHierarchicalLODUtilities::AreActorsInSameHLODLevel(const TArray<AActor * > & InActors)
```

AST · строки 1184–1213

```
1186 Объявляет — int32 HLODLevel = -1;
1187 Объявляет — bool bSameHLODLevel = true;
1188 Перебор — for (AActor* Actor : InActors)
1190   Объявляет — ALODActor* ParentActor = FHierarchicalLODUtilities::GetParentLODActor(Actor);
1192   Если (ParentActor != nullptr)
1194     Если (HLODLevel == -1)
1196       Записывает в HLODLevel значение ParentActor->LODLevel
1199     Обновляет bSameHLODLevel операцией &= с (HLODLevel == ParentActor->LODLevel)
1201   Иначе
1203     Записывает в bSameHLODLevel значение false
1206   Если (!bSameHLODLevel)
1208     Выходит из ближайшего цикла или switch — break;
1212 Возвращает bSameHLODLevel
```

<a id="sym-947424"></a>

## FHierarchicalLODUtilities::AreActorsClustered

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 1215 · function

```
const bool FHierarchicalLODUtilities::AreActorsClustered(const TArray<AActor * > & InActors)
```

AST · строки 1215–1229

```
1217 Объявляет — bool bClustered = true;
1218 Перебор — for (AActor* Actor : InActors)
1220   Обновляет bClustered операцией &= с (GetParentLODActor(Actor) != nullptr)
1222   Если (!bClustered)
1224     Выходит из ближайшего цикла или switch — break;
1228 Возвращает bClustered
```

<a id="sym-947425"></a>

## FHierarchicalLODUtilities::IsActorClustered

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 1231 · function

```
const bool FHierarchicalLODUtilities::IsActorClustered(const AActor * InActor)
```

AST · строки 1231–1235

```
1233 Объявляет — bool bClustered = (GetParentLODActor(InActor) != nullptr);
1234 Возвращает bClustered
```

<a id="sym-947426"></a>

## FHierarchicalLODUtilities::ExcludeActorFromClusterGeneration

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 1237 · function

```
void FHierarchicalLODUtilities::ExcludeActorFromClusterGeneration(AActor * InActor)
```

AST · строки 1237–1243

```
1239 Объявляет — const FScopedTransaction Transaction(LOCTEXT("UndoAction_ExcludeActorFromClusterGeneration", "Exclude Actor From Cluster Generation"));
1240 Вызывает InActor->Modify()
1241 Записывает в InActor->bEnableAutoLODGeneration значение false
1242 Вызывает RemoveActorFromCluster(InActor)
```

<a id="sym-947427"></a>

## FHierarchicalLODUtilities::DestroyLODActor

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 1245 · function

```
void FHierarchicalLODUtilities::DestroyLODActor(ALODActor * InActor)
```

Передаёт управление DestroyCluster с аргументами InActor. Сам вызов записан как отдельная инструкция.

AST · строки 1245–1248

```
1247 Вызывает DestroyCluster(InActor)
```

<a id="sym-947428"></a>

## FHierarchicalLODUtilities::ExtractStaticMeshActorsFromLODActor

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 1250 · function

```
void FHierarchicalLODUtilities::ExtractStaticMeshActorsFromLODActor(ALODActor * LODActor,TArray<AActor * > & InOutActors)
```

AST · строки 1250–1266

```
1252 Перебор — for (auto ChildActor : LODActor->SubActors)
1254   Если (ChildActor)
1256     Объявляет — TArray<AActor*> ChildActors;
1257     Если (ChildActor->IsA<ALODActor>())
1259       Вызывает ExtractStaticMeshActorsFromLODActor(Cast<ALODActor>(ChildActor), ChildActors)
1262     Вызывает ChildActors.Push(ChildActor)
1263     Вызывает InOutActors.Append(ChildActors)
```

<a id="sym-947429"></a>

## FHierarchicalLODUtilities::DeleteLODActorsInHLODLevel

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 1268 · function

```
void FHierarchicalLODUtilities::DeleteLODActorsInHLODLevel(UWorld * InWorld,const int32 HLODLevelIndex)
```

AST · строки 1268–1280

```
1271 Объявляет — TArray<UObject*> AssetsToDelete;
1272 Цикл — for (int32 ActorId = InWorld->PersistentLevel->Actors.Num() - 1; ActorId >= 0; --ActorId)
1274   Объявляет — ALODActor* LodActor = Cast<ALODActor>(InWorld->PersistentLevel->Actors[ActorId]);
1275   Если (LodActor && LodActor->LODLevel == (HLODLevelIndex + 1))
1277     Вызывает DestroyCluster(LodActor)
```

<a id="sym-947430"></a>

## FHierarchicalLODUtilities::ComputeStaticMeshLODLevel

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 1282 · function

```
int32 FHierarchicalLODUtilities::ComputeStaticMeshLODLevel(const TArray<FStaticMeshSourceModel> & SourceModels,const FStaticMeshRenderData * RenderData,const float ScreenSize)
```

AST · строки 1282–1299

```
1284 Объявляет — const int32 NumLODs = !SourceModels.IsEmpty() ? SourceModels.Num() : RenderData->LODResources.Num();
1287 Цикл — for (int32 LODIndex = NumLODs - 1; LODIndex >= 0; --LODIndex)
1289   Объявляет — const FPerPlatformFloat& LODSceenSize = SourceModels.IsValidIndex(LODIndex) && SourceModels[LODIndex].ScreenSize.Default != 0.0f ? SourceModels[LODIndex].ScreenSize : RenderData->ScreenSize[LODIndex];
1292   Если (LODSceenSize.Default > ScreenSize)
1294     Возвращает FMath::Max(LODIndex, 0)
1298 Возвращает 0
```

<a id="sym-947431"></a>

## FHierarchicalLODUtilities::GetLODLevelForScreenSize

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 1301 · function

```
int32 FHierarchicalLODUtilities::GetLODLevelForScreenSize(const UStaticMeshComponent * StaticMeshComponent,const float ScreenSize)
```

AST · строки 1301–1312

```
1303 Вызывает check(StaticMeshComponent != nullptr)
1305 Объявляет — const UStaticMesh* StaticMesh = StaticMeshComponent->GetStaticMesh();
1306 Вызывает check(StaticMesh != nullptr)
1308 Объявляет — const FStaticMeshRenderData* RenderData = StaticMesh->GetRenderData();
1309 Вызывает checkf(RenderData != nullptr, TEXT("StaticMesh %s referenced by StaticMeshComponent %s contains invalid render data"), *StaticMesh->GetName(), *StaticMeshComponent->GetName())
1311 Возвращает ComputeStaticMeshLODLevel(StaticMesh->GetSourceModels(), RenderData, ScreenSize)
```

<a id="sym-947432"></a>

## FHierarchicalLODUtilities::CreateVolumeForLODActor

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 1314 · function

```
AHierarchicalLODVolume * FHierarchicalLODUtilities::CreateVolumeForLODActor(ALODActor * InLODActor,UWorld * InWorld)
```

AST · строки 1314–1359

```
1316 Объявляет — FBox BoundingBox = InLODActor->GetComponentsBoundingBox(true);
1319 Объявляет — UWorld* WorldToSpawnIn = InWorld ? InWorld : InLODActor->GetWorld();
1320 Объявляет — FActorSpawnParameters ActorSpawnParameters;
1321 Записывает в ActorSpawnParameters.OverrideLevel значение InWorld == nullptr ? InLODActor->GetLevel() : nullptr
1323 Объявляет — AHierarchicalLODVolume* Volume = WorldToSpawnIn->SpawnActor<AHierarchicalLODVolume>(AHierarchicalLODVolume::StaticClass(), FTransform(BoundingBox.GetCenter()), ActorSpawnParameters);
1326 Вызывает Volume->PreEditChange(NULL)
1328 Записывает в Volume->PolyFlags значение 0
1329 Записывает в Volume->Brush значение NewObject<UModel>(Volume, NAME_None, RF_Transactional)
1330 Вызывает Volume->Brush->Initialize(nullptr, true)
1331 Записывает в Volume->Brush->Polys значение NewObject<UPolys>(Volume->Brush, NAME_None, RF_Transactional)
1332 Записывает в Volume->GetBrushComponent()->Brush значение Volume->Brush
1333 Записывает в Volume->BrushBuilder значение NewObject<UCubeBuilder>(Volume, NAME_None, RF_Transactional)
1335 Объявляет — UCubeBuilder* CubeBuilder = static_cast<UCubeBuilder*>(Volume->BrushBuilder);
1337 Записывает в CubeBuilder->X значение BoundingBox.GetSize().X * 1.5f
1338 Записывает в CubeBuilder->Y значение BoundingBox.GetSize().Y * 1.5f
1339 Записывает в CubeBuilder->Z значение BoundingBox.GetSize().Z * 1.5f
1341 Вызывает Volume->BrushBuilder->Build(WorldToSpawnIn, Volume)
1343 Вызывает FBSPOps::csgPrepMovingBrush(Volume)
1347 Если (Volume->Brush)
1349   Цикл — for (int32 poly = 0; poly < Volume->Brush->Polys->Element.Num(); ++poly)
1351     Объявляет — FPoly* Poly = &(Volume->Brush->Polys->Element[poly]);
1352     Записывает в Poly->Material значение NULL
1356 Вызывает Volume->PostEditChange()
1358 Возвращает Volume
```

<a id="sym-947433"></a>

## FHierarchicalLODUtilities::HandleActorModified

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 1361 · function

```
void FHierarchicalLODUtilities::HandleActorModified(AActor * InActor)
```

AST · строки 1361–1370

```
1363 Объявляет — ALODActor* ParentActor = GetParentLODActor(InActor);
1365 Если (ParentActor != nullptr )
1368   Вызывает ParentActor->Modify()
```

<a id="sym-947434"></a>

## FHierarchicalLODUtilities::IsWorldUsedForStreaming

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilities.cpp, строка 1372 · function

```
bool FHierarchicalLODUtilities::IsWorldUsedForStreaming(const UWorld * InWorld)
```

AST · строки 1372–1425

```
1377 Ветка препроцессора — #if 0
1379   Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
1380   Объявляет — TArray<FAssetIdentifier> ReferenceNames;
1381   Объявляет — const UPackage* OuterPackage = InWorld->GetOutermost();
1382   Вызывает AssetRegistryModule.Get().GetReferencers(FAssetIdentifier(OuterPackage->GetFName()), ReferenceNames)
1384   Перебор — for (const FAssetIdentifier& Identifier : ReferenceNames)
1387     Если (Identifier.PackageName != NAME_None)
1389       Объявляет — const FString PackageName = Identifier.PackageName.ToString();
1390       Объявляет — UPackage* ReferencingPackage = FindPackage(nullptr, *PackageName);
1391       Если (!ReferencingPackage)
1393         Записывает в ReferencingPackage значение LoadPackage(nullptr, *PackageName, LOAD_None)
1397       Если (ReferencingPackage && ReferencingPackage->ContainsMap())
1399         Объявляет — TArray<UPackage*> Packages;
1400         Вызывает Packages.Add(ReferencingPackage)
1401         Объявляет — TArray<UObject*> Objects;
1402         Вызывает UPackageTools::GetObjectsInPackages(&Packages, Objects)
1405         Перебор — for (UObject* Object : Objects)
1407           Если (UWorld* World = Cast<UWorld>(Object))
1410             Если (World->GetStreamingLevels().FindByPredicate([InWorld](const ULevelStreaming* StreamingLevel) { return StreamingLevel->GetWorldAsset() == InWorld; }))
1415               Возвращает true
1424 Возвращает false
```

<a id="sym-947435"></a>

## IMPLEMENT_MODULE

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilitiesModule.cpp, строка 8 · prototype

```
IMPLEMENT_MODULE(FHierarchicalLODUtilitiesModule,HierarchicalLODUtilities)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-947436"></a>

## FHierarchicalLODUtilitiesModule::StartupModule

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilitiesModule.cpp, строка 10 · function

```
void FHierarchicalLODUtilitiesModule::StartupModule()
```

AST · строки 10–14

```
12 Записывает в ProxyProcessor значение nullptr
13 Записывает в Utilities значение nullptr
```

<a id="sym-947437"></a>

## FHierarchicalLODUtilitiesModule::ShutdownModule

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilitiesModule.cpp, строка 16 · function

```
void FHierarchicalLODUtilitiesModule::ShutdownModule()
```

AST · строки 16–32

```
19 Если (ProxyProcessor)
21   Операция — delete ProxyProcessor
22   Записывает в ProxyProcessor значение nullptr
25 Если (Utilities)
27   Операция — delete Utilities
28   Записывает в Utilities значение nullptr
31 Записывает в ProxyProcessor значение nullptr
```

<a id="sym-947438"></a>

## FHierarchicalLODUtilitiesModule::GetProxyProcessor

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilitiesModule.cpp, строка 34 · function

```
FHierarchicalLODProxyProcessor * FHierarchicalLODUtilitiesModule::GetProxyProcessor()
```

AST · строки 34–42

```
36 Если (ProxyProcessor == nullptr)
38   Записывает в ProxyProcessor значение new FHierarchicalLODProxyProcessor()
41 Возвращает ProxyProcessor
```

<a id="sym-947439"></a>

## FHierarchicalLODUtilitiesModule::GetUtilities

Source/Developer/HierarchicalLODUtilities/Private/HierarchicalLODUtilitiesModule.cpp, строка 44 · function

```
IHierarchicalLODUtilities * FHierarchicalLODUtilitiesModule::GetUtilities()
```

AST · строки 44–52

```
46 Если (Utilities == nullptr)
48   Записывает в Utilities значение new FHierarchicalLODUtilities()
51 Возвращает Utilities
```

<a id="sym-947440"></a>

## FHierarchicalLODProxyProcessor::FHierarchicalLODProxyProcessor

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODProxyProcessor.h, строка 19 · prototype

```
FHierarchicalLODProxyProcessor::FHierarchicalLODProxyProcessor()
```

[Разбор связанной реализации](symbols-0948.md#sym-947372)

<a id="sym-947441"></a>

## FHierarchicalLODProxyProcessor::~FHierarchicalLODProxyProcessor

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODProxyProcessor.h, строка 20 · prototype

```
FHierarchicalLODProxyProcessor::~FHierarchicalLODProxyProcessor()
```

[Разбор связанной реализации](symbols-0948.md#sym-947373)

<a id="sym-947442"></a>

## FHierarchicalLODProxyProcessor::Tick

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODProxyProcessor.h, строка 23 · prototype

```
bool FHierarchicalLODProxyProcessor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0948.md#sym-947374)

Комментарий исходника

```
Begin FTSTickerObjectBase
```

<a id="sym-947443"></a>

## FHierarchicalLODProxyProcessor::AddProxyJob

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODProxyProcessor.h, строка 33 · prototype

```
FGuid FHierarchicalLODProxyProcessor::AddProxyJob(ALODActor * InLODActor,UHLODProxy * InProxy,const FHierarchicalSimplification & LODSetup)
```

[Разбор связанной реализации](symbols-0948.md#sym-947375)

Комментарий исходника

```
AddProxyJob
@param InLODActor - LODActor for which the mesh will be generated
@param InProxy - The proxy mesh used to store the mesh
@param LODSetup - Simplification settings structure
@return FGuid - Guid for the job
```

<a id="sym-947444"></a>

## FHierarchicalLODProxyProcessor::ProcessProxy

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODProxyProcessor.h, строка 39 · prototype

```
void FHierarchicalLODProxyProcessor::ProcessProxy(const FGuid InGuid,TArray<UObject * > & InAssetsToSync)
```

[Разбор связанной реализации](symbols-0948.md#sym-947376)

Комментарий исходника

```
Callback function used for processing finished mesh generation jobs	
@param InGuid - Guid of the finished job
@param InAssetsToSync - Assets data created by the job
```

<a id="sym-947445"></a>

## FHierarchicalLODProxyProcessor::GetCallbackDelegate

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODProxyProcessor.h, строка 42 · prototype

```
FCreateProxyDelegate & FHierarchicalLODProxyProcessor::GetCallbackDelegate()
```

[Разбор связанной реализации](symbols-0948.md#sym-947378)

Комментарий исходника

```
Returns the callback delegate which will be passed onto ProxyLOD function
```

<a id="sym-947446"></a>

## FHierarchicalLODProxyProcessor::IsProxyGenerationRunning

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODProxyProcessor.h, строка 44 · prototype

```
bool FHierarchicalLODProxyProcessor::IsProxyGenerationRunning() const
```

[Разбор связанной реализации](symbols-0948.md#sym-947379)

<a id="sym-947447"></a>

## FHierarchicalLODProxyProcessor::OnMapChange

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODProxyProcessor.h, строка 47 · prototype

```
void FHierarchicalLODProxyProcessor::OnMapChange(uint32 MapFlags)
```

[Разбор связанной реализации](symbols-0948.md#sym-947380)

Комментарий исходника

```
Called when the map has changed
```

<a id="sym-947448"></a>

## FHierarchicalLODProxyProcessor::OnNewCurrentLevel

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODProxyProcessor.h, строка 50 · prototype

```
void FHierarchicalLODProxyProcessor::OnNewCurrentLevel()
```

[Разбор связанной реализации](symbols-0948.md#sym-947381)

Комментарий исходника

```
Called when the current level has changed
```

<a id="sym-947449"></a>

## FHierarchicalLODProxyProcessor::ClearProcessingData

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODProxyProcessor.h, строка 53 · prototype

```
void FHierarchicalLODProxyProcessor::ClearProcessingData()
```

[Разбор связанной реализации](symbols-0948.md#sym-947382)

Комментарий исходника

```
Clears the processing data array/map
```

<a id="sym-947450"></a>

## FHierarchicalLODUtilities::~FHierarchicalLODUtilities

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 24 · prototype

```
FHierarchicalLODUtilities::~FHierarchicalLODUtilities()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-947451"></a>

## FHierarchicalLODUtilities::ExtractSubActorsFromLODActor

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 26 · prototype

```
void FHierarchicalLODUtilities::ExtractSubActorsFromLODActor(AActor * Actor,TArray<AActor * > & InOutActors)
```

[Разбор связанной реализации](symbols-0948.md#sym-947384)

<a id="sym-947452"></a>

## FHierarchicalLODUtilities::CalculateScreenSizeFromDrawDistance

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 27 · prototype

```
float FHierarchicalLODUtilities::CalculateScreenSizeFromDrawDistance(const float SphereRadius,const FMatrix & ProjectionMatrix,const float Distance)
```

[Разбор связанной реализации](symbols-0948.md#sym-947385)

<a id="sym-947453"></a>

## FHierarchicalLODUtilities::CalculateDrawDistanceFromScreenSize

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 28 · prototype

```
float FHierarchicalLODUtilities::CalculateDrawDistanceFromScreenSize(const float SphereRadius,const float ScreenSize,const FMatrix & ProjectionMatrix)
```

[Разбор связанной реализации](symbols-0948.md#sym-947386)

<a id="sym-947454"></a>

## FHierarchicalLODUtilities::CreateOrRetrieveLevelHLODPackage

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 29 · prototype

```
UPackage * FHierarchicalLODUtilities::CreateOrRetrieveLevelHLODPackage(const ULevel * InLevel,const uint32 HLODLevelIndex)
```

[Разбор связанной реализации](symbols-0948.md#sym-947394)

<a id="sym-947455"></a>

## FHierarchicalLODUtilities::RetrieveLevelHLODPackage

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 30 · prototype

```
UPackage * FHierarchicalLODUtilities::RetrieveLevelHLODPackage(const ULevel * InLevel,const uint32 HLODLevelIndex)
```

[Разбор связанной реализации](symbols-0948.md#sym-947396)

<a id="sym-947456"></a>

## FHierarchicalLODUtilities::CreateOrRetrieveLevelHLODProxy

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 31 · prototype

```
UHLODProxy * FHierarchicalLODUtilities::CreateOrRetrieveLevelHLODProxy(const ULevel * InLevel,const uint32 HLODLevelIndex)
```

[Разбор связанной реализации](symbols-0948.md#sym-947393)

<a id="sym-947457"></a>

## FHierarchicalLODUtilities::RetrieveLevelHLODProxy

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 32 · prototype

```
UHLODProxy * FHierarchicalLODUtilities::RetrieveLevelHLODProxy(const ULevel * InLevel,const uint32 HLODLevelIndex)
```

[Разбор связанной реализации](symbols-0948.md#sym-947395)

<a id="sym-947458"></a>

## FHierarchicalLODUtilities::GetWildcardOfHLODPackagesForPackage

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 33 · prototype

```
FString FHierarchicalLODUtilities::GetWildcardOfHLODPackagesForPackage(const FString & PackageName)
```

[Разбор связанной реализации](symbols-0948.md#sym-947390)

<a id="sym-947459"></a>

## FHierarchicalLODUtilities::GetLevelHLODProxyName

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 34 · prototype

```
FString FHierarchicalLODUtilities::GetLevelHLODProxyName(const FString & InLevelPackageName,const uint32 HLODLevelIndex)
```

[Разбор связанной реализации](symbols-0948.md#sym-947397)

<a id="sym-947460"></a>

## FHierarchicalLODUtilities::BuildStaticMeshForLODActor

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 35 · prototype

```
bool FHierarchicalLODUtilities::BuildStaticMeshForLODActor(ALODActor * LODActor,UHLODProxy * Proxy,const FHierarchicalSimplification & LODSetup,UMaterialInterface * InBaseMaterial)
```

[Разбор связанной реализации](symbols-0948.md#sym-947411)

<a id="sym-947461"></a>

## FHierarchicalLODUtilities::ShouldGenerateCluster

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 36 · prototype

```
EClusterGenerationError FHierarchicalLODUtilities::ShouldGenerateCluster(AActor * Actor,const int32 HLODLevelIndex)
```

[Разбор связанной реализации](symbols-0948.md#sym-947413)

<a id="sym-947462"></a>

## FHierarchicalLODUtilities::GetParentLODActor

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 37 · prototype

```
ALODActor * FHierarchicalLODUtilities::GetParentLODActor(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0948.md#sym-947414)

<a id="sym-947463"></a>

## FHierarchicalLODUtilities::DestroyCluster

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 38 · prototype

```
void FHierarchicalLODUtilities::DestroyCluster(ALODActor * InActor)
```

[Разбор связанной реализации](symbols-0948.md#sym-947415)

<a id="sym-947464"></a>

## FHierarchicalLODUtilities::CreateNewClusterActor

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 39 · prototype

```
ALODActor * FHierarchicalLODUtilities::CreateNewClusterActor(UWorld * InWorld,const int32 InLODLevel,AWorldSettings * WorldSettings)
```

[Разбор связанной реализации](symbols-0948.md#sym-947416)

<a id="sym-947465"></a>

## FHierarchicalLODUtilities::CreateNewClusterFromActors

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 40 · prototype

```
ALODActor * FHierarchicalLODUtilities::CreateNewClusterFromActors(UWorld * InWorld,AWorldSettings * WorldSettings,const TArray<AActor * > & InActors,const int32 InLODLevel=0)
```

[Разбор связанной реализации](symbols-0948.md#sym-947417)

<a id="sym-947466"></a>

## FHierarchicalLODUtilities::RemoveActorFromCluster

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 41 · prototype

```
const bool FHierarchicalLODUtilities::RemoveActorFromCluster(AActor * InActor)
```

[Разбор связанной реализации](symbols-0948.md#sym-947418)

<a id="sym-947467"></a>

## FHierarchicalLODUtilities::AddActorToCluster

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 42 · prototype

```
const bool FHierarchicalLODUtilities::AddActorToCluster(AActor * InActor,ALODActor * InParentActor)
```

[Разбор связанной реализации](symbols-0948.md#sym-947419)

<a id="sym-947468"></a>

## FHierarchicalLODUtilities::MergeClusters

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 43 · prototype

```
const bool FHierarchicalLODUtilities::MergeClusters(ALODActor * TargetCluster,ALODActor * SourceCluster)
```

[Разбор связанной реализации](symbols-0948.md#sym-947420)

<a id="sym-947469"></a>

## FHierarchicalLODUtilities::AreActorsInSamePersistingLevel

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 44 · prototype

```
const bool FHierarchicalLODUtilities::AreActorsInSamePersistingLevel(const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-0948.md#sym-947421)

<a id="sym-947470"></a>

## FHierarchicalLODUtilities::AreClustersInSameHLODLevel

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 45 · prototype

```
const bool FHierarchicalLODUtilities::AreClustersInSameHLODLevel(const TArray<ALODActor * > & InLODActors)
```

[Разбор связанной реализации](symbols-0948.md#sym-947422)

<a id="sym-947471"></a>

## FHierarchicalLODUtilities::AreActorsInSameHLODLevel

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 46 · prototype

```
const bool FHierarchicalLODUtilities::AreActorsInSameHLODLevel(const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-0948.md#sym-947423)

<a id="sym-947472"></a>

## FHierarchicalLODUtilities::AreActorsClustered

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 47 · prototype

```
const bool FHierarchicalLODUtilities::AreActorsClustered(const TArray<AActor * > & InActors)
```

[Разбор связанной реализации](symbols-0948.md#sym-947424)

<a id="sym-947473"></a>

## FHierarchicalLODUtilities::IsActorClustered

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 48 · prototype

```
const bool FHierarchicalLODUtilities::IsActorClustered(const AActor * InActor)
```

[Разбор связанной реализации](symbols-0948.md#sym-947425)

<a id="sym-947474"></a>

## FHierarchicalLODUtilities::ExcludeActorFromClusterGeneration

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 49 · prototype

```
void FHierarchicalLODUtilities::ExcludeActorFromClusterGeneration(AActor * InActor)
```

[Разбор связанной реализации](symbols-0948.md#sym-947426)

<a id="sym-947475"></a>

## FHierarchicalLODUtilities::DestroyLODActor

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 50 · prototype

```
void FHierarchicalLODUtilities::DestroyLODActor(ALODActor * InActor)
```

[Разбор связанной реализации](symbols-0948.md#sym-947427)

<a id="sym-947476"></a>

## FHierarchicalLODUtilities::ExtractStaticMeshActorsFromLODActor

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 51 · prototype

```
void FHierarchicalLODUtilities::ExtractStaticMeshActorsFromLODActor(ALODActor * LODActor,TArray<AActor * > & InOutActors)
```

[Разбор связанной реализации](symbols-0948.md#sym-947428)

<a id="sym-947477"></a>

## FHierarchicalLODUtilities::DeleteLODActorsInHLODLevel

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 52 · prototype

```
void FHierarchicalLODUtilities::DeleteLODActorsInHLODLevel(UWorld * InWorld,const int32 HLODLevelIndex)
```

[Разбор связанной реализации](symbols-0948.md#sym-947429)

<a id="sym-947478"></a>

## FHierarchicalLODUtilities::ComputeStaticMeshLODLevel

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 53 · prototype

```
int32 FHierarchicalLODUtilities::ComputeStaticMeshLODLevel(const TArray<FStaticMeshSourceModel> & SourceModels,const FStaticMeshRenderData * RenderData,const float ScreenSize)
```

[Разбор связанной реализации](symbols-0948.md#sym-947430)

<a id="sym-947479"></a>

## FHierarchicalLODUtilities::GetLODLevelForScreenSize

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 54 · prototype

```
int32 FHierarchicalLODUtilities::GetLODLevelForScreenSize(const UStaticMeshComponent * StaticMeshComponent,const float ScreenSize)
```

[Разбор связанной реализации](symbols-0948.md#sym-947431)

<a id="sym-947480"></a>

## FHierarchicalLODUtilities::CreateVolumeForLODActor

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 55 · prototype

```
AHierarchicalLODVolume * FHierarchicalLODUtilities::CreateVolumeForLODActor(ALODActor * InLODActor,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0948.md#sym-947432)

<a id="sym-947481"></a>

## FHierarchicalLODUtilities::HandleActorModified

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 56 · prototype

```
void FHierarchicalLODUtilities::HandleActorModified(AActor * InActor)
```

[Разбор связанной реализации](symbols-0948.md#sym-947433)

<a id="sym-947482"></a>

## FHierarchicalLODUtilities::IsWorldUsedForStreaming

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 57 · prototype

```
bool FHierarchicalLODUtilities::IsWorldUsedForStreaming(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0948.md#sym-947434)

<a id="sym-947483"></a>

## FHierarchicalLODUtilities::CleanStandaloneAssetsInPackage

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilities.h, строка 58 · prototype

```
void FHierarchicalLODUtilities::CleanStandaloneAssetsInPackage(UPackage * InPackage)
```

[Разбор связанной реализации](symbols-0948.md#sym-947392)

<a id="sym-947484"></a>

## IHierarchicalLODUtilitiesModule::GetProxyProcessor

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilitiesModule.h, строка 17 · prototype

```
FHierarchicalLODProxyProcessor * IHierarchicalLODUtilitiesModule::GetProxyProcessor()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947485"></a>

## IHierarchicalLODUtilitiesModule::GetUtilities

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilitiesModule.h, строка 18 · prototype

```
IHierarchicalLODUtilities * IHierarchicalLODUtilitiesModule::GetUtilities()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947486"></a>

## FHierarchicalLODUtilitiesModule::ShutdownModule

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilitiesModule.h, строка 27 · prototype

```
UE_API void FHierarchicalLODUtilitiesModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0948.md#sym-947437)

<a id="sym-947487"></a>

## FHierarchicalLODUtilitiesModule::StartupModule

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilitiesModule.h, строка 28 · prototype

```
UE_API void FHierarchicalLODUtilitiesModule::StartupModule()
```

[Разбор связанной реализации](symbols-0948.md#sym-947436)

<a id="sym-947488"></a>

## FHierarchicalLODUtilitiesModule::GetProxyProcessor

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilitiesModule.h, строка 31 · prototype

```
UE_API FHierarchicalLODProxyProcessor * FHierarchicalLODUtilitiesModule::GetProxyProcessor()
```

[Разбор связанной реализации](symbols-0948.md#sym-947438)

Комментарий исходника

```
Returns the Proxy processor instance from within this module
```

<a id="sym-947489"></a>

## FHierarchicalLODUtilitiesModule::GetUtilities

Source/Developer/HierarchicalLODUtilities/Public/HierarchicalLODUtilitiesModule.h, строка 32 · prototype

```
UE_API IHierarchicalLODUtilities * FHierarchicalLODUtilitiesModule::GetUtilities()
```

[Разбор связанной реализации](symbols-0948.md#sym-947439)

<a id="sym-947490"></a>

## ENUM_CLASS_FLAGS

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 33 · prototype

```
ENUM_CLASS_FLAGS(EClusterGenerationError)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-947491"></a>

## IHierarchicalLODUtilities::~IHierarchicalLODUtilities

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 41 · prototype

```
IHierarchicalLODUtilities::~IHierarchicalLODUtilities()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-947492"></a>

## IHierarchicalLODUtilities::ExtractSubActorsFromLODActor

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 49 · prototype

```
void IHierarchicalLODUtilities::ExtractSubActorsFromLODActor(AActor * Actor,TArray<AActor * > & InOutActors)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947493"></a>

## IHierarchicalLODUtilities::CalculateScreenSizeFromDrawDistance

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 52 · prototype

```
float IHierarchicalLODUtilities::CalculateScreenSizeFromDrawDistance(const float SphereRadius,const FMatrix & ProjectionMatrix,const float Distance)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947494"></a>

## IHierarchicalLODUtilities::CalculateDrawDistanceFromScreenSize

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 54 · prototype

```
float IHierarchicalLODUtilities::CalculateDrawDistanceFromScreenSize(const float SphereRadius,const float ScreenSize,const FMatrix & ProjectionMatrix)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947495"></a>

## IHierarchicalLODUtilities::CreateOrRetrieveLevelHLODPackage

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 57 · prototype

```
UPackage * IHierarchicalLODUtilities::CreateOrRetrieveLevelHLODPackage(const ULevel * InLevel,const uint32 HLODLevelIndex)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947496"></a>

## IHierarchicalLODUtilities::RetrieveLevelHLODPackage

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 60 · prototype

```
UPackage * IHierarchicalLODUtilities::RetrieveLevelHLODPackage(const ULevel * InLevel,const uint32 HLODLevelIndex)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947497"></a>

## IHierarchicalLODUtilities::CreateOrRetrieveLevelHLODProxy

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 63 · prototype

```
UHLODProxy * IHierarchicalLODUtilities::CreateOrRetrieveLevelHLODProxy(const ULevel * InLevel,const uint32 HLODLevelIndex)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947498"></a>

## IHierarchicalLODUtilities::RetrieveLevelHLODProxy

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 66 · prototype

```
UHLODProxy * IHierarchicalLODUtilities::RetrieveLevelHLODProxy(const ULevel * InLevel,const uint32 HLODLevelIndex)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947499"></a>

## IHierarchicalLODUtilities::GetWildcardOfHLODPackagesForPackage

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 69 · prototype

```
FString IHierarchicalLODUtilities::GetWildcardOfHLODPackagesForPackage(const FString & PackageName)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947500"></a>

## IHierarchicalLODUtilities::GetLevelHLODProxyName

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 72 · prototype

```
FString IHierarchicalLODUtilities::GetLevelHLODProxyName(const FString & InLevelPackageName,const uint32 HLODLevelIndex)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947501"></a>

## IHierarchicalLODUtilities::BuildStaticMeshForLODActor

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 81 · prototype

```
bool IHierarchicalLODUtilities::BuildStaticMeshForLODActor(ALODActor * LODActor,UHLODProxy * Proxy,const FHierarchicalSimplification & LODSetup,UMaterialInterface * InBaseMaterial)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947502"></a>

## IHierarchicalLODUtilities::ShouldGenerateCluster

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 89 · prototype

```
EClusterGenerationError IHierarchicalLODUtilities::ShouldGenerateCluster(AActor * Actor,const int32 HLODLevelIndex)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947503"></a>

## IHierarchicalLODUtilities::GetParentLODActor

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 92 · prototype

```
ALODActor * IHierarchicalLODUtilities::GetParentLODActor(const AActor * InActor)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947504"></a>

## IHierarchicalLODUtilities::DestroyCluster

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 95 · prototype

```
void IHierarchicalLODUtilities::DestroyCluster(ALODActor * InActor)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947505"></a>

## IHierarchicalLODUtilities::CreateNewClusterActor

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 98 · prototype

```
ALODActor * IHierarchicalLODUtilities::CreateNewClusterActor(UWorld * InWorld,const int32 InLODLevel,AWorldSettings * WorldSettings)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947506"></a>

## IHierarchicalLODUtilities::CreateNewClusterFromActors

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 101 · prototype

```
ALODActor * IHierarchicalLODUtilities::CreateNewClusterFromActors(UWorld * InWorld,AWorldSettings * WorldSettings,const TArray<AActor * > & InActors,const int32 InLODLevel=0)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947507"></a>

## IHierarchicalLODUtilities::RemoveActorFromCluster

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 104 · prototype

```
const bool IHierarchicalLODUtilities::RemoveActorFromCluster(AActor * InActor)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947508"></a>

## IHierarchicalLODUtilities::AddActorToCluster

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 107 · prototype

```
const bool IHierarchicalLODUtilities::AddActorToCluster(AActor * InActor,ALODActor * InParentActor)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947509"></a>

## IHierarchicalLODUtilities::MergeClusters

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 110 · prototype

```
const bool IHierarchicalLODUtilities::MergeClusters(ALODActor * TargetCluster,ALODActor * SourceCluster)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947510"></a>

## IHierarchicalLODUtilities::AreActorsInSamePersistingLevel

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 113 · prototype

```
const bool IHierarchicalLODUtilities::AreActorsInSamePersistingLevel(const TArray<AActor * > & InActors)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947511"></a>

## IHierarchicalLODUtilities::AreClustersInSameHLODLevel

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 116 · prototype

```
const bool IHierarchicalLODUtilities::AreClustersInSameHLODLevel(const TArray<ALODActor * > & InLODActors)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947512"></a>

## IHierarchicalLODUtilities::AreActorsInSameHLODLevel

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 119 · prototype

```
const bool IHierarchicalLODUtilities::AreActorsInSameHLODLevel(const TArray<AActor * > & InActors)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947513"></a>

## IHierarchicalLODUtilities::AreActorsClustered

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 122 · prototype

```
const bool IHierarchicalLODUtilities::AreActorsClustered(const TArray<AActor * > & InActors)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947514"></a>

## IHierarchicalLODUtilities::IsActorClustered

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 125 · prototype

```
const bool IHierarchicalLODUtilities::IsActorClustered(const AActor * InActor)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947515"></a>

## IHierarchicalLODUtilities::ExcludeActorFromClusterGeneration

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 128 · prototype

```
void IHierarchicalLODUtilities::ExcludeActorFromClusterGeneration(AActor * InActor)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947516"></a>

## IHierarchicalLODUtilities::DestroyLODActor

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 135 · prototype

```
void IHierarchicalLODUtilities::DestroyLODActor(ALODActor * InActor)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947517"></a>

## IHierarchicalLODUtilities::ExtractStaticMeshActorsFromLODActor

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 143 · prototype

```
void IHierarchicalLODUtilities::ExtractStaticMeshActorsFromLODActor(ALODActor * LODActor,TArray<AActor * > & InOutActors)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947518"></a>

## IHierarchicalLODUtilities::DeleteLODActorsInHLODLevel

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 146 · prototype

```
void IHierarchicalLODUtilities::DeleteLODActorsInHLODLevel(UWorld * InWorld,const int32 HLODLevelIndex)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947519"></a>

## IHierarchicalLODUtilities::ComputeStaticMeshLODLevel

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 149 · prototype

```
int32 IHierarchicalLODUtilities::ComputeStaticMeshLODLevel(const TArray<FStaticMeshSourceModel> & SourceModels,const FStaticMeshRenderData * RenderData,const float ScreenSize)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947520"></a>

## IHierarchicalLODUtilities::GetLODLevelForScreenSize

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 152 · prototype

```
int32 IHierarchicalLODUtilities::GetLODLevelForScreenSize(const UStaticMeshComponent * StaticMeshComponent,const float ScreenSize)
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947521"></a>

## IHierarchicalLODUtilities::CreateVolumeForLODActor

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 160 · prototype

```
AHierarchicalLODVolume * IHierarchicalLODUtilities::CreateVolumeForLODActor(ALODActor * InLODActor,UWorld * InWorld)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947522"></a>

## IHierarchicalLODUtilities::HandleActorModified

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 166 · prototype

```
void IHierarchicalLODUtilities::HandleActorModified(AActor * InActor)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947523"></a>

## IHierarchicalLODUtilities::IsWorldUsedForStreaming

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 171 · prototype

```
bool IHierarchicalLODUtilities::IsWorldUsedForStreaming(const UWorld * InWorld)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947524"></a>

## IHierarchicalLODUtilities::CleanStandaloneAssetsInPackage

Source/Developer/HierarchicalLODUtilities/Public/IHierarchicalLODUtilities.h, строка 177 · prototype

```
void IHierarchicalLODUtilities::CleanStandaloneAssetsInPackage(UPackage * InPackage)
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947525"></a>

## UE::HlslParser::FScopedDeclarations::FScopedDeclarations

Source/Developer/HlslParser/Internal/HlslParserInternal.h, строка 14 · function

```
UE::HlslParser::FScopedDeclarations::FScopedDeclarations(TConstArrayView<FStringView> InScope,TConstArrayView<FStringView> InSymbols)
```

AST · строки 14–18

```
15 Инициализирует — : Scope(InScope) , Symbols(InSymbols)
17 Пустое тело функции.
```

<a id="sym-947526"></a>

## UE::HlslParser::RemoveUnusedOutputs

Source/Developer/HlslParser/Internal/HlslParserInternal.h, строка 23 · prototype

```
bool UE::HlslParser::RemoveUnusedOutputs(FString & InOutSourceCode,TConstArrayView<FStringView> InUsedOutputs,TConstArrayView<FStringView> InExceptions,TConstArrayView<FScopedDeclarations> InScopedDeclarations,FString & InOutEntryPoint,TArray<FString> & OutErrors)
```

[Разбор связанной реализации](symbols-0949.md#sym-948012)

<a id="sym-947527"></a>

## UE::HlslParser::RemoveUnusedOutputs

Source/Developer/HlslParser/Internal/HlslParserInternal.h, строка 32 · prototype

```
bool UE::HlslParser::RemoveUnusedOutputs(FString & InOutSourceCode,const TArray<FString> & InUsedOutputs,const TArray<FString> & InExceptions,FString & InOutEntryPoint,TArray<FString> & OutErrors)
```

[Разбор связанной реализации](symbols-0949.md#sym-948014)

<a id="sym-947528"></a>

## UE::HlslParser::RemoveUnusedInputs

Source/Developer/HlslParser/Internal/HlslParserInternal.h, строка 34 · prototype

```
bool UE::HlslParser::RemoveUnusedInputs(FString & InOutSourceCode,TConstArrayView<FStringView> InUsedInputs,TConstArrayView<FScopedDeclarations> InScopedDeclarations,FString & InOutEntryPoint,TArray<FString> & OutErrors)
```

[Разбор связанной реализации](symbols-0949.md#sym-948025)

<a id="sym-947529"></a>

## UE::HlslParser::RemoveUnusedInputs

Source/Developer/HlslParser/Internal/HlslParserInternal.h, строка 42 · prototype

```
bool UE::HlslParser::RemoveUnusedInputs(FString & InOutSourceCode,const TArray<FString> & InUsedInputs,FString & InOutEntryPoint,TArray<FString> & OutErrors)
```

[Разбор связанной реализации](symbols-0949.md#sym-948027)

<a id="sym-947530"></a>

## UE::HlslParser::FindEntryPointParameters

Source/Developer/HlslParser/Internal/HlslParserInternal.h, строка 52 · prototype

```
bool UE::HlslParser::FindEntryPointParameters(const FString & InSourceCode,const FString & InEntryPoint,EShaderParameterStorageClass ParameterStorageClass,TConstArrayView<FScopedDeclarations> InScopedDeclarations,TArray<FString> & OutParameterSemantics,TArray<FString> & OutErrors)
```

[Разбор связанной реализации](symbols-0949.md#sym-948035)

Комментарий исходника

```
Returns the semantic names of all individual entry point parameters (i.e. all structure fields are inlined)
```

<a id="sym-947531"></a>

## UE::HlslParser::ForEachHlslIdentifier

Source/Developer/HlslParser/Internal/HlslParserInternal.h, строка 62 · prototype

```
bool UE::HlslParser::ForEachHlslIdentifier(const FString & InSourceCode,const FString & InFilename,const TFunction<bool (FStringView)> & InIdentifierCallback)
```

[Разбор связанной реализации](symbols-0949.md#sym-948037)

Комментарий исходника

```
Invokes the input callback for each identifier in the specified HLSL source code until the callback returns false.
```

<a id="sym-947532"></a>

## CrossCompiler::AST::WriteOptionArraySize

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 13 · function

```
void CrossCompiler::AST::WriteOptionArraySize(FASTWriter & Writer,bool bIsArray,const TLinearArray<FExpression * > & ArraySize)
```

AST · строки 13–31

```
15 Если (bIsArray && ArraySize.Num() == 0)
17   Операция — Writer << TEXT("[]")
19 Иначе
21   Перебор — for (const FExpression* Dimension : ArraySize)
23     Операция — Writer << TEXT('[')
24     Если (Dimension)
26       Вызывает Dimension->Write(Writer)
28     Операция — Writer << TEXT(']')
```

<a id="sym-947533"></a>

## CrossCompiler::AST::FNode::FNode

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 33 · function

```
CrossCompiler::AST::FNode::FNode(FLinearAllocator * Allocator,const FSourceInfo & InInfo)
```

AST · строки 33–39

```
33 Инициализирует — : SourceInfo(InInfo), Attributes(Allocator)
38 Пустое тело функции.
```

<a id="sym-947534"></a>

## CrossCompiler::AST::FASTWriter::DoIndent

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 41 · function

```
void CrossCompiler::AST::FASTWriter::DoIndent()
```

AST · строки 41–47

```
43 Цикл — for (int32 TabIndex = 0; TabIndex < Indent; ++TabIndex)
45   Операция — (*this) << TEXT('\t')
```

<a id="sym-947535"></a>

## CrossCompiler::AST::FNode::WriteAttributes

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 49 · function

```
void CrossCompiler::AST::FNode::WriteAttributes(FASTWriter & Writer) const
```

AST · строки 49–60

```
51 Если (Attributes.Num() > 0)
53   Перебор — for (auto* Attr : Attributes)
55     Вызывает Attr->Write(Writer)
58   Операция — Writer << TEXT(' ')
```

<a id="sym-947536"></a>

## CrossCompiler::AST::FPragma::FPragma

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 62 · function

```
CrossCompiler::AST::FPragma::FPragma(FLinearAllocator * InAllocator,const TCHAR * InPragma,const FSourceInfo & InInfo)
```

AST · строки 62–66

```
62 Инициализирует — : FNode(InAllocator, InInfo)
65 Записывает в Pragma значение InAllocator->Strdup(InPragma)
```

<a id="sym-947537"></a>

## CrossCompiler::AST::FPragma::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 68 · function

```
void CrossCompiler::AST::FPragma::Write(FASTWriter & Writer) const
```

AST · строки 68–71

```
70 Операция — Writer << Pragma << TEXT("\n")
```

<a id="sym-947538"></a>

## CrossCompiler::AST::FExpression::FExpression

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 73 · function

```
CrossCompiler::AST::FExpression::FExpression(FLinearAllocator * InAllocator,EOperators InOperator,const FSourceInfo & InInfo)
```

AST · строки 73–80

```
73 Инициализирует — : FNode(InAllocator, InInfo), Operator(InOperator), Identifier(nullptr), Expressions(InAllocator)
79 Записывает в TypeSpecifier значение nullptr
```

<a id="sym-947539"></a>

## CrossCompiler::AST::FExpression::FExpression

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 82 · function

```
CrossCompiler::AST::FExpression::FExpression(FLinearAllocator * InAllocator,EOperators InOperator,FExpression * E0,const FSourceInfo & InInfo)
```

AST · строки 82–91

```
82 Инициализирует — : FNode(InAllocator, InInfo), Operator(InOperator), Identifier(nullptr), Expressions(InAllocator)
88 Вызывает Expressions.SetNumUninitialized(1)
89 Записывает в Expressions[0] значение E0
90 Записывает в TypeSpecifier значение nullptr
```

<a id="sym-947540"></a>

## CrossCompiler::AST::FExpression::FExpression

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 93 · function

```
CrossCompiler::AST::FExpression::FExpression(FLinearAllocator * InAllocator,EOperators InOperator,FExpression * E0,FExpression * E1,const FSourceInfo & InInfo)
```

AST · строки 93–103

```
93 Инициализирует — : FNode(InAllocator, InInfo), Operator(InOperator), Identifier(nullptr), Expressions(InAllocator)
99 Вызывает Expressions.SetNumUninitialized(2)
100 Записывает в Expressions[0] значение E0
101 Записывает в Expressions[1] значение E1
102 Записывает в TypeSpecifier значение nullptr
```

<a id="sym-947541"></a>

## CrossCompiler::AST::FExpression::FExpression

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 105 · function

```
CrossCompiler::AST::FExpression::FExpression(FLinearAllocator * InAllocator,EOperators InOperator,FExpression * E0,FExpression * E1,FExpression * E2,const FSourceInfo & InInfo)
```

AST · строки 105–116

```
105 Инициализирует — : FNode(InAllocator, InInfo), Operator(InOperator), Identifier(nullptr), Expressions(InAllocator)
111 Вызывает Expressions.SetNumUninitialized(3)
112 Записывает в Expressions[0] значение E0
113 Записывает в Expressions[1] значение E1
114 Записывает в Expressions[2] значение E2
115 Записывает в TypeSpecifier значение nullptr
```

<a id="sym-947542"></a>

## CrossCompiler::AST::FExpression::WriteOperator

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 118 · function

```
void CrossCompiler::AST::FExpression::WriteOperator(FASTWriter & Writer) const
```

AST · строки 118–289

```
120 Выбор ветви — switch (Operator)
122   Ветка EOperators::Plus
123     Операция — Writer << TEXT("+")
124     Выходит из ближайшего цикла или switch — break;
126   Ветка EOperators::Minus
127     Операция — Writer << TEXT("-")
128     Выходит из ближайшего цикла или switch — break;
130   Ветка EOperators::Assign
131     Операция — Writer << TEXT("=")
132     Выходит из ближайшего цикла или switch — break;
134   Ветка EOperators::AddAssign
135     Операция — Writer << TEXT("+=")
136     Выходит из ближайшего цикла или switch — break;
138   Ветка EOperators::SubAssign
139     Операция — Writer << TEXT("-=")
140     Выходит из ближайшего цикла или switch — break;
142   Ветка EOperators::MulAssign
143     Операция — Writer << TEXT("*=")
144     Выходит из ближайшего цикла или switch — break;
146   Ветка EOperators::DivAssign
147     Операция — Writer << TEXT("/=")
148     Выходит из ближайшего цикла или switch — break;
150   Ветка EOperators::ModAssign
151     Операция — Writer << TEXT("%=")
152     Выходит из ближайшего цикла или switch — break;
154   Ветка EOperators::RSAssign
155     Операция — Writer << TEXT(">>=")
156     Выходит из ближайшего цикла или switch — break;
158   Ветка EOperators::LSAssign
159     Операция — Writer << TEXT("<<=")
160     Выходит из ближайшего цикла или switch — break;
162   Ветка EOperators::AndAssign
163     Операция — Writer << TEXT("&=")
164     Выходит из ближайшего цикла или switch — break;
166   Ветка EOperators::OrAssign
167     Операция — Writer << TEXT("|=")
168     Выходит из ближайшего цикла или switch — break;
170   Ветка EOperators::XorAssign
171     Операция — Writer << TEXT("^=")
172     Выходит из ближайшего цикла или switch — break;
174   Ветка EOperators::Conditional
175     Операция — Writer << TEXT("?")
176     Выходит из ближайшего цикла или switch — break;
178   Ветка EOperators::LogicOr
179     Операция — Writer << TEXT("||")
180     Выходит из ближайшего цикла или switch — break;
182   Ветка EOperators::LogicAnd
183     Операция — Writer << TEXT("&&")
184     Выходит из ближайшего цикла или switch — break;
186   Ветка EOperators::LogicNot
187     Операция — Writer << TEXT("!")
188     Выходит из ближайшего цикла или switch — break;
190   Ветка EOperators::BitOr
191     Операция — Writer << TEXT("|")
192     Выходит из ближайшего цикла или switch — break;
194   Ветка EOperators::BitXor
195     Операция — Writer << TEXT("^")
196     Выходит из ближайшего цикла или switch — break;
198   Ветка EOperators::BitAnd
199     Операция — Writer << TEXT("&")
200     Выходит из ближайшего цикла или switch — break;
202   Ветка EOperators::BitNeg
203     Операция — Writer << TEXT("~")
204     Выходит из ближайшего цикла или switch — break;
206   Ветка EOperators::Equal
207     Операция — Writer << TEXT("==")
208     Выходит из ближайшего цикла или switch — break;
210   Ветка EOperators::NEqual
211     Операция — Writer << TEXT("!=")
212     Выходит из ближайшего цикла или switch — break;
214   Ветка EOperators::Less
215     Операция — Writer << TEXT("<")
216     Выходит из ближайшего цикла или switch — break;
218   Ветка EOperators::Greater
219     Операция — Writer << TEXT(">")
220     Выходит из ближайшего цикла или switch — break;
222   Ветка EOperators::LEqual
223     Операция — Writer << TEXT("<=")
224     Выходит из ближайшего цикла или switch — break;
226   Ветка EOperators::GEqual
227     Операция — Writer << TEXT(">=")
228     Выходит из ближайшего цикла или switch — break;
230   Ветка EOperators::LShift
231     Операция — Writer << TEXT("<<")
232     Выходит из ближайшего цикла или switch — break;
234   Ветка EOperators::RShift
235     Операция — Writer << TEXT(">>")
236     Выходит из ближайшего цикла или switch — break;
238   Ветка EOperators::Add
239     Операция — Writer << TEXT("+")
240     Выходит из ближайшего цикла или switch — break;
242   Ветка EOperators::Sub
243     Операция — Writer << TEXT("-")
244     Выходит из ближайшего цикла или switch — break;
246   Ветка EOperators::Mul
247     Операция — Writer << TEXT("*")
248     Выходит из ближайшего цикла или switch — break;
250   Ветка EOperators::Div
251     Операция — Writer << TEXT("/")
252     Выходит из ближайшего цикла или switch — break;
254   Ветка EOperators::Mod
255     Операция — Writer << TEXT("%")
256     Выходит из ближайшего цикла или switch — break;
258   Ветка EOperators::PreInc
259     Операция — Writer << TEXT("++")
260     Выходит из ближайшего цикла или switch — break;
262   Ветка EOperators::PreDec
263     Операция — Writer << TEXT("--")
264     Выходит из ближайшего цикла или switch — break;
266   Ветка EOperators::PostInc
267   Ветка EOperators::PostDec
268   Ветка EOperators::FieldSelection
269   Ветка EOperators::ArrayIndex
270     Выходит из ближайшего цикла или switch — break;
272   Ветка EOperators::TypeCast
273     Операция — Writer << TEXT('(')
274     Вызывает TypeSpecifier->Write(Writer)
275     Операция — Writer << TEXT(')')
276     Выходит из ближайшего цикла или switch — break;
278   Ветка EOperators::SizeOf
279     Операция — Writer << TEXT("sizeof")
280     Выходит из ближайшего цикла или switch — break;
282   Ветка default
283     Операция — Writer << TEXT("*MISSING_")
284     Операция — Writer << (uint32)Operator
285     Операция — Writer << TEXT('*')
286     Вызывает checkf(0, TEXT("Unhandled AST Operator %d!"), (uint32)Operator)
287     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-947543"></a>

## CrossCompiler::AST::FExpression::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 291 · function

```
void CrossCompiler::AST::FExpression::Write(FASTWriter & Writer) const
```

AST · строки 291–320

```
293 Выбор ветви — switch (Operator)
295   Ветка EOperators::Conditional
296     Операция — Writer << TEXT('(')
297     Вызывает Expressions[0]->Write(Writer)
298     Операция — Writer << TEXT(" ? ")
299     Вызывает Expressions[1]->Write(Writer)
300     Операция — Writer << TEXT(" : ")
301     Вызывает Expressions[2]->Write(Writer)
302     Операция — Writer << TEXT(")")
303     Выходит из ближайшего цикла или switch — break;
305   Ветка EOperators::Literal
306     Операция — Writer << Identifier
307     Выходит из ближайшего цикла или switch — break;
309   Ветка EOperators::Identifier
310     Операция — Writer << Identifier
311     Выходит из ближайшего цикла или switch — break;
313   Ветка default
314     Операция — Writer << TEXT("*MISSING_")
315     Операция — Writer << (uint32)Operator
316     Операция — Writer << TEXT('*')
317     Вызывает checkf(0, TEXT("Unhandled AST Operator %d!"), (int32)Operator)
318     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-947544"></a>

## CrossCompiler::AST::FExpression::GetConstantIntValue

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 322 · function

```
bool CrossCompiler::AST::FExpression::GetConstantIntValue(int32 & OutValue) const
```

AST · строки 322–332

```
324 Если (IsConstant())
326   Вызывает checkf(Identifier!=nullptr, TEXT("Null identifier, literaltype %d"), (int32)LiteralType)
327   Записывает в OutValue значение (int32)FCString::Atoi(Identifier->GetData())
328   Возвращает true
331 Возвращает false
```

<a id="sym-947545"></a>

## CrossCompiler::AST::FExpression::~FExpression

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 334 · function

```
CrossCompiler::AST::FExpression::~FExpression()
```

AST · строки 334–340

```
336 Перебор — for (FExpression* Expr : Expressions)
338   Операция — delete Expr
```

<a id="sym-947546"></a>

## CrossCompiler::AST::FUnaryExpression::FUnaryExpression

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 342 · function

```
CrossCompiler::AST::FUnaryExpression::FUnaryExpression(FLinearAllocator * InAllocator,EOperators InOperator,FExpression * Expr,const FSourceInfo & InInfo)
```

AST · строки 342–345

```
342 Инициализирует — : FExpression(InAllocator, InOperator, Expr, InInfo)
344 Пустое тело функции.
```

<a id="sym-947547"></a>

## CrossCompiler::AST::FUnaryExpression::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 347 · function

```
void CrossCompiler::AST::FUnaryExpression::Write(FASTWriter & Writer) const
```

AST · строки 347–387

```
349 Вызывает WriteOperator(Writer)
351 Если (Writer.ExpressionScope != 0 && Operator != EOperators::FieldSelection)
353   Операция — Writer << TEXT('(')
356 Если (Expressions.Num() != 0)
358   Операция — ++Writer.ExpressionScope
359   Вызывает Expressions[0]->Write(Writer)
360   Операция — --Writer.ExpressionScope
364 Выбор ветви — switch (Operator)
366   Ветка EOperators::PostInc
367     Операция — Writer << TEXT("++")
368     Выходит из ближайшего цикла или switch — break;
370   Ветка EOperators::PostDec
371     Операция — Writer << TEXT("--")
372     Выходит из ближайшего цикла или switch — break;
374   Ветка EOperators::FieldSelection
375     Операция — Writer << TEXT('.')
376     Операция — Writer << Identifier
377     Выходит из ближайшего цикла или switch — break;
379   Ветка default
380     Выходит из ближайшего цикла или switch — break;
383 Если (Writer.ExpressionScope != 0 && Operator != EOperators::FieldSelection)
385   Операция — Writer << TEXT(')')
```

<a id="sym-947548"></a>

## CrossCompiler::AST::FBinaryExpression::FBinaryExpression

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 389 · function

```
CrossCompiler::AST::FBinaryExpression::FBinaryExpression(FLinearAllocator * InAllocator,EOperators InOperator,FExpression * E0,FExpression * E1,const FSourceInfo & InInfo)
```

AST · строки 389–392

```
389 Инициализирует — : FExpression(InAllocator, InOperator, E0, E1, InInfo)
391 Пустое тело функции.
```

<a id="sym-947549"></a>

## CrossCompiler::AST::FBinaryExpression::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 394 · function

```
void CrossCompiler::AST::FBinaryExpression::Write(FASTWriter & Writer) const
```

AST · строки 394–432

```
396 Выбор ветви — switch (Operator)
398   Ветка EOperators::ArrayIndex
399     Если (Expressions[0]->AsUnaryExpression() && Expressions[0]->Operator == EOperators::Identifier)
401       Вызывает Expressions[0]->Write(Writer)
403     Иначе
405       Операция — Writer << TEXT('(')
406       Вызывает Expressions[0]->Write(Writer)
407       Операция — Writer << TEXT(')')
409     Операция — Writer << TEXT('[')
410     Вызывает Expressions[1]->Write(Writer)
411     Операция — Writer << TEXT(']')
412     Выходит из ближайшего цикла или switch — break;
414   Ветка default
415     Если (Writer.ExpressionScope != 0 && !IsAssignmentOperator(Operator))
417       Операция — Writer << TEXT('(')
419     Операция — ++Writer.ExpressionScope
420     Вызывает Expressions[0]->Write(Writer)
421     Операция — Writer << TEXT(' ')
422     Вызывает WriteOperator(Writer)
423     Операция — Writer << TEXT(' ')
424     Вызывает Expressions[1]->Write(Writer)
425     Операция — --Writer.ExpressionScope
426     Если (Writer.ExpressionScope != 0 && !IsAssignmentOperator(Operator))
428       Операция — Writer << TEXT(')')
430     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-947550"></a>

## CrossCompiler::AST::FBinaryExpression::GetConstantIntValue

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 434 · function

```
bool CrossCompiler::AST::FBinaryExpression::GetConstantIntValue(int32 & OutValue) const
```

AST · строки 434–468

```
436 Объявляет — int32 LHS = 0;
437 Объявляет — int32 RHS = 0;
438 Если (!Expressions[0]->GetConstantIntValue(LHS) || !Expressions[1]->GetConstantIntValue(RHS))
440   Возвращает false
443 Выбор ветви — switch (Operator)
445   Ветка default
446     Возвращает false
448   Ветка EOperators::LogicOr
448     Записывает в OutValue значение LHS != 0 || RHS != 0
448     Выходит из ближайшего цикла или switch — break;
449   Ветка EOperators::LogicAnd
449     Записывает в OutValue значение LHS != 0 && RHS != 0
449     Выходит из ближайшего цикла или switch — break;
450   Ветка EOperators::BitOr
450     Записывает в OutValue значение LHS | RHS
450     Выходит из ближайшего цикла или switch — break;
451   Ветка EOperators::BitXor
451     Записывает в OutValue значение LHS ^ RHS
451     Выходит из ближайшего цикла или switch — break;
452   Ветка EOperators::BitAnd
452     Записывает в OutValue значение LHS & RHS
452     Выходит из ближайшего цикла или switch — break;
453   Ветка EOperators::Equal
453     Записывает в OutValue значение LHS == RHS
453     Выходит из ближайшего цикла или switch — break;
454   Ветка EOperators::NEqual
454     Записывает в OutValue значение LHS != RHS
454     Выходит из ближайшего цикла или switch — break;
455   Ветка EOperators::Less
455     Записывает в OutValue значение LHS < RHS
455     Выходит из ближайшего цикла или switch — break;
456   Ветка EOperators::Greater
456     Записывает в OutValue значение LHS > RHS
456     Выходит из ближайшего цикла или switch — break;
457   Ветка EOperators::LEqual
457     Записывает в OutValue значение LHS <= RHS
457     Выходит из ближайшего цикла или switch — break;
458   Ветка EOperators::GEqual
458     Записывает в OutValue значение LHS >= RHS
458     Выходит из ближайшего цикла или switch — break;
459   Ветка EOperators::LShift
459     Записывает в OutValue значение LHS << RHS
459     Выходит из ближайшего цикла или switch — break;
460   Ветка EOperators::RShift
460     Записывает в OutValue значение LHS >> RHS
460     Выходит из ближайшего цикла или switch — break;
461   Ветка EOperators::Add
461     Записывает в OutValue значение LHS + RHS
461     Выходит из ближайшего цикла или switch — break;
462   Ветка EOperators::Sub
462     Записывает в OutValue значение LHS - RHS
462     Выходит из ближайшего цикла или switch — break;
463   Ветка EOperators::Mul
463     Записывает в OutValue значение LHS * RHS
463     Выходит из ближайшего цикла или switch — break;
464   Ветка EOperators::Div
464     Записывает в OutValue значение LHS / RHS
464     Выходит из ближайшего цикла или switch — break;
465   Ветка EOperators::Mod
465     Записывает в OutValue значение LHS % RHS
465     Выходит из ближайшего цикла или switch — break;
467 Возвращает true
```

<a id="sym-947551"></a>

## CrossCompiler::AST::FExpressionStatement::FExpressionStatement

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 470 · function

```
CrossCompiler::AST::FExpressionStatement::FExpressionStatement(FLinearAllocator * InAllocator,FExpression * InExpr,const FSourceInfo & InInfo)
```

AST · строки 470–474

```
470 Инициализирует — : FNode(InAllocator, InInfo), Expression(InExpr)
473 Пустое тело функции.
```

<a id="sym-947552"></a>

## CrossCompiler::AST::FExpressionStatement::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 476 · function

```
void CrossCompiler::AST::FExpressionStatement::Write(FASTWriter & Writer) const
```

AST · строки 476–481

```
478 Вызывает Writer.DoIndent()
479 Вызывает Expression->Write(Writer)
480 Операция — Writer << TEXT(";\n")
```

<a id="sym-947553"></a>

## CrossCompiler::AST::FExpressionStatement::~FExpressionStatement

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 483 · function

```
CrossCompiler::AST::FExpressionStatement::~FExpressionStatement()
```

AST · строки 483–486

```
485 Операция — delete Expression
```

<a id="sym-947554"></a>

## CrossCompiler::AST::FCompoundStatement::FCompoundStatement

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 488 · function

```
CrossCompiler::AST::FCompoundStatement::FCompoundStatement(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

AST · строки 488–492

```
488 Инициализирует — : FNode(InAllocator, InInfo), Statements(InAllocator)
491 Пустое тело функции.
```

<a id="sym-947555"></a>

## CrossCompiler::AST::FCompoundStatement::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 494 · function

```
void CrossCompiler::AST::FCompoundStatement::Write(FASTWriter & Writer) const
```

AST · строки 494–505

```
496 Вызывает Writer.DoIndent()
497 Операция — Writer << TEXT("{\n")
498 Перебор — for (FNode* Statement : Statements)
500   Объявляет — FASTWriterIncrementScope Scope(Writer);
501   Вызывает Statement->Write(Writer)
503 Вызывает Writer.DoIndent()
504 Операция — Writer << TEXT("}\n")
```

<a id="sym-947556"></a>

## CrossCompiler::AST::FCompoundStatement::~FCompoundStatement

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 507 · function

```
CrossCompiler::AST::FCompoundStatement::~FCompoundStatement()
```

AST · строки 507–513

```
509 Перебор — for (FNode* Statement : Statements)
511   Операция — delete Statement
```

<a id="sym-947557"></a>

## CrossCompiler::AST::FStaticAssertStatement::FStaticAssertStatement

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 515 · function

```
CrossCompiler::AST::FStaticAssertStatement::FStaticAssertStatement(FLinearAllocator * InAllocator,const FSourceInfo & InInfo,const FString & InKeyword)
```

AST · строки 515–520

```
515 Инициализирует — : FNode(InAllocator, InInfo), Keyword(InKeyword), Condition(nullptr)
519 Пустое тело функции.
```

<a id="sym-947558"></a>

## CrossCompiler::AST::FStaticAssertStatement::~FStaticAssertStatement

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 522 · function

```
CrossCompiler::AST::FStaticAssertStatement::~FStaticAssertStatement()
```

AST · строки 522–525

```
524 Операция — delete Condition
```

<a id="sym-947559"></a>

## CrossCompiler::AST::FStaticAssertStatement::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 527 · function

```
void CrossCompiler::AST::FStaticAssertStatement::Write(FASTWriter & Writer) const
```

AST · строки 527–534

```
529 Вызывает Writer.DoIndent()
530 Операция — Writer << *Keyword << TEXT("(")
531 Вызывает checkf(Condition != nullptr, TEXT("Cannot write %s()-statement in HLSL without a conditional expression"), *Keyword)
532 Вызывает Condition->Write(Writer)
533 Операция — Writer << TEXT(", \"") << *Message << TEXT("\");\n")
```

<a id="sym-947560"></a>

## CrossCompiler::AST::FC99PragmaStatement::FC99PragmaStatement

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 536 · function

```
CrossCompiler::AST::FC99PragmaStatement::FC99PragmaStatement(FLinearAllocator * InAllocator,const FSourceInfo & InInfo,const FString & InArgument)
```

AST · строки 536–540

```
536 Инициализирует — : FNode(InAllocator, InInfo), Argument(InArgument)
539 Пустое тело функции.
```

<a id="sym-947561"></a>

## CrossCompiler::AST::FC99PragmaStatement::~FC99PragmaStatement

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 542 · function

```
CrossCompiler::AST::FC99PragmaStatement::~FC99PragmaStatement()
```

AST · строки 542–544

```
543 Пустое тело функции.
```

<a id="sym-947562"></a>

## CrossCompiler::AST::FC99PragmaStatement::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 546 · function

```
void CrossCompiler::AST::FC99PragmaStatement::Write(FASTWriter & Writer) const
```

AST · строки 546–549

```
548 Операция — Writer << TEXT("_Pragma(\"") << *Argument << TEXT("\")\n")
```

<a id="sym-947563"></a>

## CrossCompiler::AST::FFunctionDefinition::FFunctionDefinition

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 551 · function

```
CrossCompiler::AST::FFunctionDefinition::FFunctionDefinition(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

AST · строки 551–556

```
551 Инициализирует — : FNode(InAllocator, InInfo), Prototype(nullptr), Body(nullptr)
555 Пустое тело функции.
```

<a id="sym-947564"></a>

## CrossCompiler::AST::FFunctionDefinition::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 558 · function

```
void CrossCompiler::AST::FFunctionDefinition::Write(FASTWriter & Writer) const
```

AST · строки 558–566

```
560 Вызывает WriteAttributes(Writer)
561 Вызывает Prototype->Write(Writer)
562 Если (Body)
564   Вызывает Body->Write(Writer)
```

<a id="sym-947565"></a>

## CrossCompiler::AST::FFunctionDefinition::~FFunctionDefinition

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 568 · function

```
CrossCompiler::AST::FFunctionDefinition::~FFunctionDefinition()
```

AST · строки 568–572

```
570 Операция — delete Prototype
571 Операция — delete Body
```

<a id="sym-947566"></a>

## CrossCompiler::AST::FFunction::FFunction

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 574 · function

```
CrossCompiler::AST::FFunction::FFunction(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

AST · строки 574–585

```
574 Инициализирует — : FNode(InAllocator, InInfo), ReturnType(nullptr), ScopeIdentifier(nullptr), Identifier(nullptr), ReturnSemantic(nullptr), Parameters(InAllocator), bIsDefinition(false), bIsOperator(false), bIsStatic(false)
584 Пустое тело функции.
```

<a id="sym-947567"></a>

## CrossCompiler::AST::FFunction::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 587 · function

```
void CrossCompiler::AST::FFunction::Write(FASTWriter & Writer) const
```

AST · строки 587–638

```
589 Вызывает WriteAttributes(Writer)
590 Операция — Writer << TEXT("\n")
591 Если (bIsStatic)
593   Операция — Writer << TEXT("static ")
595 Вызывает ReturnType->Write(Writer)
596 Операция — Writer << (TCHAR)' '
597 Если (ScopeIdentifier)
599   Операция — Writer << ScopeIdentifier << TEXT("::")
601 Если (bIsOperator)
603   Операция — Writer << TEXT("operator")
605 Операция — Writer << Identifier
606 Операция — Writer << (TCHAR)'('
607 Объявляет — bool bFirst = true;
608 Объявляет — const int32 ParamsPerLine = 6;
609 Цикл — for (int32 Index = 0; Index < Parameters.Num(); ++Index)
611   Если (Index > 0)
613     Если ((Index % ParamsPerLine) == 0)
615       Операция — Writer << TEXT(",\n\t\t")
617     Иначе
619       Операция — Writer << TEXT(", ")
622   Вызывает Parameters[Index]->Write(Writer)
625 Операция — Writer << TEXT(")")
626 Если (ReturnSemantic)
628   Вызывает ReturnSemantic->Write(Writer)
630 Если (bIsDefinition)
632   Операция — Writer << TEXT(";\n")
634 Иначе
636   Операция — Writer << TEXT("\n")
```

<a id="sym-947568"></a>

## CrossCompiler::AST::FFunction::~FFunction

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 640 · function

```
CrossCompiler::AST::FFunction::~FFunction()
```

AST · строки 640–646

```
642 Перебор — for (FNode* Param : Parameters)
644   Операция — delete Param
```

<a id="sym-947569"></a>

## CrossCompiler::AST::FJumpStatement::FJumpStatement

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 648 · function

```
CrossCompiler::AST::FJumpStatement::FJumpStatement(FLinearAllocator * InAllocator,EJumpType InType,const FSourceInfo & InInfo)
```

AST · строки 648–653

```
648 Инициализирует — : FNode(InAllocator, InInfo), Type(InType), OptionalExpression(nullptr)
652 Пустое тело функции.
```

<a id="sym-947570"></a>

## CrossCompiler::AST::FJumpStatement::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 655 · function

```
void CrossCompiler::AST::FJumpStatement::Write(FASTWriter & Writer) const
```

AST · строки 655–687

```
657 Вызывает Writer.DoIndent()
659 Выбор ветви — switch (Type)
661   Ветка EJumpType::Return
662     Операция — Writer << TEXT("return")
663     Выходит из ближайшего цикла или switch — break;
665   Ветка EJumpType::Break
666     Операция — Writer << TEXT("break")
667     Выходит из ближайшего цикла или switch — break;
669   Ветка EJumpType::Continue
670     Операция — Writer << TEXT("continue")
671     Выходит из ближайшего цикла или switch — break;
673   Ветка default
674     Операция — Writer << TEXT("*MISSING_")
675     Операция — Writer << (uint32)Type
676     Операция — Writer << (TCHAR)'*'
677     Вызывает checkf(0, TEXT("Unhandled AST jump type %d!"), (int32)Type)
678     Выходит из ближайшего цикла или switch — break;
681 Если (OptionalExpression)
683   Операция — Writer << TEXT(" ")
684   Вызывает OptionalExpression->Write(Writer)
686 Операция — Writer << TEXT(";\n")
```

<a id="sym-947571"></a>

## CrossCompiler::AST::FJumpStatement::~FJumpStatement

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 689 · function

```
CrossCompiler::AST::FJumpStatement::~FJumpStatement()
```

AST · строки 689–692

```
691 Операция — delete OptionalExpression
```

<a id="sym-947572"></a>

## CrossCompiler::AST::FSelectionStatement::FSelectionStatement

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 694 · function

```
CrossCompiler::AST::FSelectionStatement::FSelectionStatement(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

AST · строки 694–700

```
694 Инициализирует — : FNode(InAllocator, InInfo), Condition(nullptr), ThenStatement(nullptr), ElseStatement(nullptr)
699 Пустое тело функции.
```

<a id="sym-947573"></a>

## CrossCompiler::AST::FSelectionStatement::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 702 · function

```
void CrossCompiler::AST::FSelectionStatement::Write(FASTWriter & Writer) const
```

AST · строки 702–716

```
704 Вызывает Writer.DoIndent()
705 Вызывает WriteAttributes(Writer)
706 Операция — Writer << TEXT("if (")
707 Вызывает Condition->Write(Writer)
708 Операция — Writer << TEXT(")\n")
709 Вызывает ThenStatement->Write(Writer)
710 Если (ElseStatement)
712   Вызывает Writer.DoIndent()
713   Операция — Writer << TEXT("else\n")
714   Вызывает ElseStatement->Write(Writer)
```

<a id="sym-947574"></a>

## CrossCompiler::AST::FSelectionStatement::~FSelectionStatement

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 718 · function

```
CrossCompiler::AST::FSelectionStatement::~FSelectionStatement()
```

AST · строки 718–723

```
720 Операция — delete Condition
721 Операция — delete ThenStatement
722 Операция — delete ElseStatement
```

<a id="sym-947575"></a>

## CrossCompiler::AST::FTypeSpecifier::FTypeSpecifier

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 725 · function

```
CrossCompiler::AST::FTypeSpecifier::FTypeSpecifier(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

AST · строки 725–735

```
725 Инициализирует — : FNode(InAllocator, InInfo), TypeName(nullptr), InnerType(nullptr), Structure(nullptr), TextureMSNumSamples(1), PatchSize(0), bIsArray(false), ArraySize(nullptr)
734 Пустое тело функции.
```

<a id="sym-947576"></a>

## CrossCompiler::AST::FTypeSpecifier::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 737 · function

```
void CrossCompiler::AST::FTypeSpecifier::Write(FASTWriter & Writer) const
```

AST · строки 737–777

```
739 Если (Structure)
741   Вызывает Structure->Write(Writer)
743 Иначе
745   Если (bPrecise)
747     Операция — Writer << TEXT("precise ")
749   Операция — Writer << TypeName
750   Если (TextureMSNumSamples > 1)
752     Операция — Writer << TEXT('<')
753     Операция — Writer << InnerType
754     Операция — Writer << TEXT(", ")
755     Операция — Writer << (uint32)TextureMSNumSamples
756     Операция — Writer << TEXT('>')
758   Иначе
758     Если (InnerType && *InnerType)
760       Операция — Writer << TEXT('<')
761       Операция — Writer << InnerType
762       Операция — Writer << TEXT('>')
766 Если (bIsArray)
768   Операция — Writer << TEXT('[')
770   Если (ArraySize)
772     Вызывает ArraySize->Write(Writer)
775   Операция — Writer << TEXT(']')
```

<a id="sym-947577"></a>

## CrossCompiler::AST::FTypeSpecifier::~FTypeSpecifier

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 779 · function

```
CrossCompiler::AST::FTypeSpecifier::~FTypeSpecifier()
```

AST · строки 779–783

```
781 Операция — delete Structure
782 Операция — delete ArraySize
```

<a id="sym-947578"></a>

## CrossCompiler::AST::FCBufferDeclaration::FCBufferDeclaration

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 785 · function

```
CrossCompiler::AST::FCBufferDeclaration::FCBufferDeclaration(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

AST · строки 785–790

```
785 Инициализирует — : FNode(InAllocator, InInfo), Name(nullptr), Declarations(InAllocator)
789 Пустое тело функции.
```

<a id="sym-947579"></a>

## CrossCompiler::AST::FCBufferDeclaration::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 792 · function

```
void CrossCompiler::AST::FCBufferDeclaration::Write(FASTWriter & Writer) const
```

AST · строки 792–810

```
794 Вызывает Writer.DoIndent()
795 Операция — Writer << TEXT("cbuffer ")
796 Операция — Writer << Name
797 Операция — Writer << TEXT('\n')
799 Вызывает Writer.DoIndent()
800 Операция — Writer << TEXT("{\n")
802 Перебор — for (FNode* Declaration : Declarations)
804   Объявляет — FASTWriterIncrementScope Scope(Writer);
805   Вызывает Declaration->Write(Writer)
808 Вызывает Writer.DoIndent()
809 Операция — Writer << TEXT("}\n\n")
```

<a id="sym-947580"></a>

## CrossCompiler::AST::FCBufferDeclaration::~FCBufferDeclaration

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 812 · function

```
CrossCompiler::AST::FCBufferDeclaration::~FCBufferDeclaration()
```

AST · строки 812–818

```
814 Перебор — for (FNode* Decl : Declarations)
816   Операция — delete Decl
```

<a id="sym-947581"></a>

## CrossCompiler::AST::FTypeQualifier::FTypeQualifier

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 820 · function

```
CrossCompiler::AST::FTypeQualifier::FTypeQualifier()
```

Выполняет присваивание Raw из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 820–823

```
822 Записывает в Raw значение 0
```

<a id="sym-947582"></a>

## CrossCompiler::AST::FTypeQualifier::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 825 · function

```
void CrossCompiler::AST::FTypeQualifier::Write(FASTWriter & Writer) const
```

AST · строки 825–887

```
827 Если (bIsStatic)
829   Операция — Writer << TEXT("static ")
832 Если (bConstant)
834   Операция — Writer << TEXT("const ")
837 Если (bShared)
839   Операция — Writer << TEXT("groupshared ")
841 Иначе
841   Если (bIn && bOut)
843     Операция — Writer << TEXT("inout ")
845   Иначе
845     Если (bIn)
847       Операция — Writer << TEXT("in ")
849     Иначе
849       Если (bOut)
851         Операция — Writer << TEXT("out ")
854 Если (bLinear)
856   Операция — Writer << TEXT("linear ")
858 Если (bCentroid)
860   Операция — Writer << TEXT("centroid ")
862 Если (NoInterpolatorType)
864   Операция — Writer << NoInterpolatorType
865   Операция — Writer << TEXT(' ')
867 Если (NoPerspectiveType)
869   Операция — Writer << NoPerspectiveType
870   Операция — Writer << TEXT(' ')
872 Если (bSample)
874   Операция — Writer << TEXT("sample ")
877 Если (bRowMajor)
879   Операция — Writer << TEXT("row_major ")
882 Если (PrimitiveType)
884   Операция — Writer << PrimitiveType
885   Операция — Writer << TEXT(' ')
```

<a id="sym-947583"></a>

## CrossCompiler::AST::FFullySpecifiedType::FFullySpecifiedType

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 889 · function

```
CrossCompiler::AST::FFullySpecifiedType::FFullySpecifiedType(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

AST · строки 889–893

```
889 Инициализирует — : FNode(InAllocator, InInfo), Specifier(nullptr)
892 Пустое тело функции.
```

<a id="sym-947584"></a>

## CrossCompiler::AST::FFullySpecifiedType::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 895 · function

```
void CrossCompiler::AST::FFullySpecifiedType::Write(FASTWriter & Writer) const
```

AST · строки 895–899

```
897 Вызывает Qualifier.Write(Writer)
898 Вызывает Specifier->Write(Writer)
```

<a id="sym-947585"></a>

## CrossCompiler::AST::FFullySpecifiedType::~FFullySpecifiedType

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 901 · function

```
CrossCompiler::AST::FFullySpecifiedType::~FFullySpecifiedType()
```

AST · строки 901–904

```
903 Операция — delete Specifier
```

<a id="sym-947586"></a>

## CrossCompiler::AST::FSemanticSpecifier::FSemanticSpecifier

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 906 · function

```
CrossCompiler::AST::FSemanticSpecifier::FSemanticSpecifier(FLinearAllocator * InAllocator,FSemanticSpecifier::ESpecType InType,const FSourceInfo & InInfo)
```

AST · строки 906–912

```
906 Инициализирует — : FNode(InAllocator, InInfo), Arguments(InAllocator), Type(InType), Semantic(nullptr)
911 Пустое тело функции.
```

<a id="sym-947587"></a>

## CrossCompiler::AST::FSemanticSpecifier::FSemanticSpecifier

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 914 · function

```
CrossCompiler::AST::FSemanticSpecifier::FSemanticSpecifier(FLinearAllocator * InAllocator,const TCHAR * InSemantic,const FSourceInfo & InInfo)
```

AST · строки 914–920

```
914 Инициализирует — : FNode(InAllocator, InInfo), Arguments(InAllocator), Type(FSemanticSpecifier::ESpecType::Semantic)
919 Записывает в Semantic значение InAllocator->Strdup(InSemantic)
```

<a id="sym-947588"></a>

## CrossCompiler::AST::FSemanticSpecifier::~FSemanticSpecifier

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 922 · function

```
CrossCompiler::AST::FSemanticSpecifier::~FSemanticSpecifier()
```

AST · строки 922–928

```
924 Перебор — for (FExpression* Expr : Arguments)
926   Операция — delete Expr
```

<a id="sym-947589"></a>

## CrossCompiler::AST::FSemanticSpecifier::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 930 · function

```
void CrossCompiler::AST::FSemanticSpecifier::Write(FASTWriter & Writer) const
```

AST · строки 930–961

```
932 Операция — Writer << TEXT(" : ")
933 Выбор ветви — switch (Type)
935   Ветка ESpecType::Semantic
936     Операция — Writer << Semantic
937     Операция — Writer << TEXT(" ")
938     Выходит из ближайшего цикла или switch — break;
939   Ветка ESpecType::Register
940     Операция — Writer << TEXT("register")
941     Выходит из ближайшего цикла или switch — break;
942   Ветка ESpecType::PackOffset
943     Операция — Writer << TEXT("packoffset")
944     Выходит из ближайшего цикла или switch — break;
945   Ветка default
946     Операция — Writer << *FString::Printf(TEXT("<Unknown Type value %d!>"), (int32)Type)
948 Если (Arguments.Num() > 0)
950   Операция — Writer << TEXT("(")
951   Цикл — for (int32 Index = 0, Num = Arguments.Num(); Index < Num; ++Index)
953     Вызывает Arguments[Index]->Write(Writer)
954     Если (Index + 1 < Num)
956       Операция — Writer << TEXT(", ")
959   Операция — Writer << TEXT(")")
```

<a id="sym-947590"></a>

## CrossCompiler::AST::FDeclaration::FDeclaration

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 963 · function

```
CrossCompiler::AST::FDeclaration::FDeclaration(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

AST · строки 963–971

```
963 Инициализирует — : FNode(InAllocator, InInfo), Identifier(nullptr), Semantic(nullptr), bIsArray(false), ArraySize(InAllocator), Initializer(nullptr)
970 Пустое тело функции.
```

<a id="sym-947591"></a>

## CrossCompiler::AST::FDeclaration::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 973 · function

```
void CrossCompiler::AST::FDeclaration::Write(FASTWriter & Writer) const
```

AST · строки 973–990

```
975 Вызывает WriteAttributes(Writer)
976 Операция — Writer << Identifier
978 Вызывает WriteOptionArraySize(Writer, bIsArray, ArraySize)
980 Если (Initializer)
982   Операция — Writer << TEXT(" = ")
983   Вызывает Initializer->Write(Writer)
986 Если (Semantic)
988   Вызывает Semantic->Write(Writer)
```

<a id="sym-947592"></a>

## CrossCompiler::AST::FDeclaration::~FDeclaration

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 992 · function

```
CrossCompiler::AST::FDeclaration::~FDeclaration()
```

AST · строки 992–999

```
994 Перебор — for (FExpression* Expr : ArraySize)
996   Операция — delete Expr
998 Операция — delete Initializer
```

<a id="sym-947593"></a>

## CrossCompiler::AST::FDeclaratorList::FDeclaratorList

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1001 · function

```
CrossCompiler::AST::FDeclaratorList::FDeclaratorList(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

AST · строки 1001–1006

```
1001 Инициализирует — : FNode(InAllocator, InInfo), Type(nullptr), Declarations(InAllocator)
1005 Пустое тело функции.
```

<a id="sym-947594"></a>

## CrossCompiler::AST::FDeclaratorList::WriteNoEOL

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1008 · function

```
void CrossCompiler::AST::FDeclaratorList::WriteNoEOL(FASTWriter & Writer) const
```

AST · строки 1008–1038

```
1010 Вызывает WriteAttributes(Writer)
1011 Если (bTypedef)
1013   Операция — Writer << TEXT("typedef ")
1016 Если (Type)
1018   Вызывает Type->Write(Writer)
1019   Операция — Writer << TEXT(" ")
1022 Объявляет — bool bFirst = true;
1023 Перебор — for (FNode* Decl : Declarations)
1025   Если (bFirst)
1027     Записывает в bFirst значение false
1029   Иначе
1031     Операция — Writer << TEXT(", ")
1034   Вызывает Decl->Write(Writer)
1037 Операция — Writer << TEXT(";")
```

<a id="sym-947595"></a>

## CrossCompiler::AST::FDeclaratorList::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1040 · function

```
void CrossCompiler::AST::FDeclaratorList::Write(FASTWriter & Writer) const
```

AST · строки 1040–1047

```
1042 Вызывает Writer.DoIndent()
1044 Вызывает WriteNoEOL(Writer)
1046 Операция — Writer << TEXT("\n")
```

<a id="sym-947596"></a>

## CrossCompiler::AST::FDeclaratorList::~FDeclaratorList

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1049 · function

```
CrossCompiler::AST::FDeclaratorList::~FDeclaratorList()
```

AST · строки 1049–1057

```
1051 Операция — delete Type
1053 Перебор — for (FNode* Decl : Declarations)
1055   Операция — delete Decl
```

<a id="sym-947597"></a>

## CrossCompiler::AST::FExpressionList::FExpressionList

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1059 · function

```
CrossCompiler::AST::FExpressionList::FExpressionList(FLinearAllocator * InAllocator,FExpressionList::EType InType,const FSourceInfo & InInfo)
```

AST · строки 1059–1063

```
1059 Инициализирует — : FExpression(InAllocator, EOperators::ExpressionList, InInfo), Type(InType)
1062 Пустое тело функции.
```

<a id="sym-947598"></a>

## CrossCompiler::AST::FExpressionList::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1065 · function

```
void CrossCompiler::AST::FExpressionList::Write(FASTWriter & Writer) const
```

AST · строки 1065–1095

```
1067 Выбор ветви — switch (Type)
1069   Ветка EType::Braced
1069     Операция — Writer << TEXT("{")
1069     Выходит из ближайшего цикла или switch — break;
1070   Ветка EType::Parenthesized
1070     Операция — Writer << TEXT("(")
1070     Выходит из ближайшего цикла или switch — break;
1071   Ветка EType::Templated
1071     Операция — Writer << TEXT("<")
1071     Выходит из ближайшего цикла или switch — break;
1072   Ветка default
1072     Выходит из ближайшего цикла или switch — break;
1074 Объявляет — bool bFirst = true;
1075 Перебор — for (FExpression* Expr : Expressions)
1077   Если (bFirst)
1079     Записывает в bFirst значение false
1081   Иначе
1083     Операция — Writer << TEXT(", ")
1086   Вызывает Expr->Write(Writer)
1088 Выбор ветви — switch (Type)
1090   Ветка EType::Braced
1090     Операция — Writer << TEXT("}")
1090     Выходит из ближайшего цикла или switch — break;
1091   Ветка EType::Parenthesized
1091     Операция — Writer << TEXT(")")
1091     Выходит из ближайшего цикла или switch — break;
1092   Ветка EType::Templated
1092     Операция — Writer << TEXT(">")
1092     Выходит из ближайшего цикла или switch — break;
1093   Ветка default
1093     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-947599"></a>

## CrossCompiler::AST::FParameterDeclarator::FParameterDeclarator

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1097 · function

```
CrossCompiler::AST::FParameterDeclarator::FParameterDeclarator(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

AST · строки 1097–1106

```
1097 Инициализирует — : FNode(InAllocator, InInfo), Type(nullptr), Identifier(nullptr), Semantic(nullptr), bIsArray(false), ArraySize(InAllocator), DefaultValue(nullptr)
1105 Пустое тело функции.
```

<a id="sym-947600"></a>

## CrossCompiler::AST::FParameterDeclarator::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1108 · function

```
void CrossCompiler::AST::FParameterDeclarator::Write(FASTWriter & Writer) const
```

AST · строки 1108–1126

```
1110 Вызывает WriteAttributes(Writer)
1111 Вызывает Type->Write(Writer)
1112 Операция — Writer << TEXT(' ') << Identifier
1114 Вызывает WriteOptionArraySize(Writer, bIsArray, ArraySize)
1116 Если (Semantic)
1118   Вызывает Semantic->Write(Writer)
1121 Если (DefaultValue)
1123   Операция — Writer << TEXT(" = ")
1124   Вызывает DefaultValue->Write(Writer)
```

<a id="sym-947601"></a>

## CrossCompiler::AST::FParameterDeclarator::CreateFromDeclaratorList

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1128 · function

```
FParameterDeclarator * CrossCompiler::AST::FParameterDeclarator::CreateFromDeclaratorList(FDeclaratorList * List,FLinearAllocator * Allocator)
```

AST · строки 1128–1142

```
1130 Вызывает check(List)
1131 Вызывает check(List->Declarations.Num() == 1)
1133 Объявляет — auto* Source = (FDeclaration*)List->Declarations[0];
1134 Объявляет — auto* New = new(Allocator) FParameterDeclarator(Allocator, Source->SourceInfo);
1135 Записывает в New->Type значение List->Type
1136 Записывает в New->Identifier значение Source->Identifier
1137 Записывает в New->Semantic значение Source->Semantic
1138 Записывает в New->bIsArray значение Source->bIsArray
1139 Записывает в New->ArraySize значение Source->ArraySize
1140 Записывает в New->DefaultValue значение Source->Initializer
1141 Возвращает New
```

<a id="sym-947602"></a>

## CrossCompiler::AST::FParameterDeclarator::~FParameterDeclarator

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1144 · function

```
CrossCompiler::AST::FParameterDeclarator::~FParameterDeclarator()
```

AST · строки 1144–1154

```
1146 Операция — delete Type
1148 Перебор — for (FExpression* Expr : ArraySize)
1150   Операция — delete Expr
1153 Операция — delete DefaultValue
```

<a id="sym-947603"></a>

## CrossCompiler::AST::FIterationStatement::FIterationStatement

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1156 · function

```
CrossCompiler::AST::FIterationStatement::FIterationStatement(FLinearAllocator * InAllocator,const FSourceInfo & InInfo,EIterationType InType)
```

AST · строки 1156–1164

```
1156 Инициализирует — : FNode(InAllocator, InInfo), Type(InType), InitStatement(nullptr), Condition(nullptr), RestExpression(nullptr), Body(nullptr)
1163 Пустое тело функции.
```

<a id="sym-947604"></a>

## CrossCompiler::AST::FIterationStatement::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1166 · function

```
void CrossCompiler::AST::FIterationStatement::Write(FASTWriter & Writer) const
```

AST · строки 1166–1252

```
1168 Вызывает Writer.DoIndent()
1169 Вызывает WriteAttributes(Writer)
1170 Выбор ветви — switch (Type)
1172   Ветка EIterationType::For
1173     Операция — Writer << TEXT("for (")
1174     Если (InitStatement)
1176       Объявляет — FDeclaratorList* DeclList = InitStatement->AsDeclaratorList();
1177       Если (DeclList)
1179         Вызывает DeclList->WriteNoEOL(Writer)
1181       Иначе
1183         Вызывает InitStatement->Write(Writer)
1184         Операция — Writer << TEXT(";")
1187     Иначе
1189       Операция — Writer << TEXT(" ;")
1191     Операция — Writer << TEXT(" ")
1192     Если (Condition)
1194       Вызывает Condition->Write(Writer)
1196     Операция — Writer << TEXT("; ")
1197     Если (RestExpression)
1199       Вызывает RestExpression->Write(Writer)
1202     Операция — Writer << TEXT(")\n")
1203     Если (Body)
1205       Вызывает Body->Write(Writer)
1207     Иначе
1209       Вызывает Writer.DoIndent()
1210       Операция — Writer << TEXT("{\n")
1211       Вызывает Writer.DoIndent()
1212       Операция — Writer << TEXT("}\n")
1214     Выходит из ближайшего цикла или switch — break;
1216   Ветка EIterationType::While
1217     Операция — Writer << TEXT("while (")
1218     Вызывает Condition->Write(Writer)
1219     Операция — Writer << TEXT(")\n")
1220     Вызывает Writer.DoIndent()
1221     Операция — Writer << TEXT("{\n")
1222     Если (Body)
1224       Объявляет — FASTWriterIncrementScope Scope(Writer);
1225       Вызывает Body->Write(Writer)
1227     Вызывает Writer.DoIndent()
1228     Операция — Writer << TEXT("}\n")
1229     Выходит из ближайшего цикла или switch — break;
1231   Ветка EIterationType::DoWhile
1232     Операция — Writer << TEXT("do\n")
1233     Вызывает Writer.DoIndent()
1234     Операция — Writer << TEXT("{\n")
1235     Если (Body)
1237       Объявляет — FASTWriterIncrementScope Scope(Writer);
1238       Вызывает Body->Write(Writer)
1240     Вызывает Writer.DoIndent()
1241     Операция — Writer << TEXT("}\n")
1242     Вызывает Writer.DoIndent()
1243     Операция — Writer << TEXT("while (")
1244     Вызывает Condition->Write(Writer)
1245     Операция — Writer << TEXT(");\n")
1246     Выходит из ближайшего цикла или switch — break;
1248   Ветка default
1249     Вызывает checkf(0, TEXT("Unhandled AST iteration type %d!"), (int32)Type)
1250     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-947605"></a>

## CrossCompiler::AST::FIterationStatement::~FIterationStatement

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1254 · function

```
CrossCompiler::AST::FIterationStatement::~FIterationStatement()
```

AST · строки 1254–1260

```
1256 Операция — delete InitStatement
1257 Операция — delete Condition
1258 Операция — delete RestExpression
1259 Операция — delete Body
```

<a id="sym-947606"></a>

## CrossCompiler::AST::FFunctionExpression::FFunctionExpression

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1262 · function

```
CrossCompiler::AST::FFunctionExpression::FFunctionExpression(FLinearAllocator * InAllocator,const FSourceInfo & InInfo,FExpression * InCallee)
```

AST · строки 1262–1266

```
1262 Инициализирует — : FExpression(InAllocator, EOperators::FunctionCall, InInfo) , Callee(InCallee)
1265 Пустое тело функции.
```

<a id="sym-947607"></a>

## CrossCompiler::AST::FFunctionExpression::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1268 · function

```
void CrossCompiler::AST::FFunctionExpression::Write(FASTWriter & Writer) const
```

AST · строки 1268–1286

```
1270 Вызывает Callee->Write(Writer)
1271 Операция — Writer << TEXT('(')
1272 Объявляет — bool bFirst = true;
1273 Перебор — for (FExpression* Expr : Expressions)
1275   Если (bFirst)
1277     Записывает в bFirst значение false
1279   Иначе
1281     Операция — Writer << TEXT(", ")
1283   Вызывает Expr->Write(Writer)
1285 Операция — Writer << TEXT(")")
```

<a id="sym-947608"></a>

## CrossCompiler::AST::FSwitchStatement::FSwitchStatement

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1288 · function

```
CrossCompiler::AST::FSwitchStatement::FSwitchStatement(FLinearAllocator * InAllocator,const FSourceInfo & InInfo,FExpression * InCondition,FSwitchBody * InBody)
```

AST · строки 1288–1293

```
1288 Инициализирует — : FNode(InAllocator, InInfo), Condition(InCondition), Body(InBody)
1292 Пустое тело функции.
```

<a id="sym-947609"></a>

## CrossCompiler::AST::FSwitchStatement::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1295 · function

```
void CrossCompiler::AST::FSwitchStatement::Write(FASTWriter & Writer) const
```

AST · строки 1295–1302

```
1297 Вызывает Writer.DoIndent()
1298 Операция — Writer << TEXT("switch (")
1299 Вызывает Condition->Write(Writer)
1300 Операция — Writer << TEXT(")\n")
1301 Вызывает Body->Write(Writer)
```

<a id="sym-947610"></a>

## CrossCompiler::AST::FSwitchStatement::~FSwitchStatement

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1304 · function

```
CrossCompiler::AST::FSwitchStatement::~FSwitchStatement()
```

AST · строки 1304–1308

```
1306 Операция — delete Condition
1307 Операция — delete Body
```

<a id="sym-947611"></a>

## CrossCompiler::AST::FSwitchBody::FSwitchBody

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1310 · function

```
CrossCompiler::AST::FSwitchBody::FSwitchBody(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

AST · строки 1310–1314

```
1310 Инициализирует — : FNode(InAllocator, InInfo), CaseList(nullptr)
1313 Пустое тело функции.
```

<a id="sym-947612"></a>

## CrossCompiler::AST::FSwitchBody::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1316 · function

```
void CrossCompiler::AST::FSwitchBody::Write(FASTWriter & Writer) const
```

AST · строки 1316–1326

```
1318 Вызывает Writer.DoIndent()
1319 Операция — Writer << TEXT("{\n")
1321 Объявляет — FASTWriterIncrementScope Scope(Writer);
1322 Вызывает CaseList->Write(Writer)
1324 Вызывает Writer.DoIndent()
1325 Операция — Writer << TEXT("}\n")
```

<a id="sym-947613"></a>

## CrossCompiler::AST::FSwitchBody::~FSwitchBody

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1328 · function

```
CrossCompiler::AST::FSwitchBody::~FSwitchBody()
```

AST · строки 1328–1331

```
1330 Операция — delete CaseList
```

<a id="sym-947614"></a>

## CrossCompiler::AST::FCaseLabel::FCaseLabel

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1333 · function

```
CrossCompiler::AST::FCaseLabel::FCaseLabel(FLinearAllocator * InAllocator,const FSourceInfo & InInfo,AST::FExpression * InExpression)
```

AST · строки 1333–1337

```
1333 Инициализирует — : FNode(InAllocator, InInfo), TestExpression(InExpression)
1336 Пустое тело функции.
```

<a id="sym-947615"></a>

## CrossCompiler::AST::FCaseLabel::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1339 · function

```
void CrossCompiler::AST::FCaseLabel::Write(FASTWriter & Writer) const
```

AST · строки 1339–1353

```
1341 Вызывает Writer.DoIndent()
1342 Если (TestExpression)
1344   Операция — Writer << TEXT("case ")
1345   Вызывает TestExpression->Write(Writer)
1347 Иначе
1349   Операция — Writer << TEXT("default")
1352 Операция — Writer << TEXT(":\n")
```

<a id="sym-947616"></a>

## CrossCompiler::AST::FCaseLabel::~FCaseLabel

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1355 · function

```
CrossCompiler::AST::FCaseLabel::~FCaseLabel()
```

AST · строки 1355–1358

```
1357 Операция — delete TestExpression
```

<a id="sym-947617"></a>

## CrossCompiler::AST::FCaseStatement::FCaseStatement

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1361 · function

```
CrossCompiler::AST::FCaseStatement::FCaseStatement(FLinearAllocator * InAllocator,const FSourceInfo & InInfo,FCaseLabelList * InLabels)
```

AST · строки 1361–1366

```
1361 Инициализирует — : FNode(InAllocator, InInfo), Labels(InLabels), Statements(InAllocator)
1365 Пустое тело функции.
```

<a id="sym-947618"></a>

## CrossCompiler::AST::FCaseStatement::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1368 · function

```
void CrossCompiler::AST::FCaseStatement::Write(FASTWriter & Writer) const
```

AST · строки 1368–1389

```
1370 Вызывает Labels->Write(Writer)
1372 Если (Statements.Num() > 1)
1374   Вызывает Writer.DoIndent()
1375   Операция — Writer << TEXT("{\n")
1376   Перебор — for (auto* Statement : Statements)
1378     Объявляет — FASTWriterIncrementScope Scope(Writer);
1379     Вызывает Statement->Write(Writer)
1381   Вызывает Writer.DoIndent()
1382   Операция — Writer << TEXT("}\n")
1384 Иначе
1384   Если (Statements.Num() > 0)
1386     Объявляет — FASTWriterIncrementScope Scope(Writer);
1387     Вызывает Statements[0]->Write(Writer)
```

<a id="sym-947619"></a>

## CrossCompiler::AST::FCaseStatement::~FCaseStatement

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1391 · function

```
CrossCompiler::AST::FCaseStatement::~FCaseStatement()
```

AST · строки 1391–1398

```
1393 Операция — delete Labels
1394 Перебор — for (FNode* Statement : Statements)
1396   Операция — delete Statement
```

<a id="sym-947620"></a>

## CrossCompiler::AST::FCaseLabelList::FCaseLabelList

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1400 · function

```
CrossCompiler::AST::FCaseLabelList::FCaseLabelList(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

AST · строки 1400–1404

```
1400 Инициализирует — : FNode(InAllocator, InInfo), Labels(InAllocator)
1403 Пустое тело функции.
```

<a id="sym-947621"></a>

## CrossCompiler::AST::FCaseLabelList::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1406 · function

```
void CrossCompiler::AST::FCaseLabelList::Write(FASTWriter & Writer) const
```

AST · строки 1406–1412

```
1408 Перебор — for (FCaseLabel* Label : Labels)
1410   Вызывает Label->Write(Writer)
```

<a id="sym-947622"></a>

## CrossCompiler::AST::FCaseLabelList::~FCaseLabelList

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1414 · function

```
CrossCompiler::AST::FCaseLabelList::~FCaseLabelList()
```

AST · строки 1414–1420

```
1416 Перебор — for (FCaseLabel* Label : Labels)
1418   Операция — delete Label
```

<a id="sym-947623"></a>

## CrossCompiler::AST::FCaseStatementList::FCaseStatementList

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1422 · function

```
CrossCompiler::AST::FCaseStatementList::FCaseStatementList(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

AST · строки 1422–1426

```
1422 Инициализирует — : FNode(InAllocator, InInfo), Cases(InAllocator)
1425 Пустое тело функции.
```

<a id="sym-947624"></a>

## CrossCompiler::AST::FCaseStatementList::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1428 · function

```
void CrossCompiler::AST::FCaseStatementList::Write(FASTWriter & Writer) const
```

AST · строки 1428–1434

```
1430 Перебор — for (FCaseStatement* Case : Cases)
1432   Вызывает Case->Write(Writer)
```

<a id="sym-947625"></a>

## CrossCompiler::AST::FCaseStatementList::~FCaseStatementList

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1436 · function

```
CrossCompiler::AST::FCaseStatementList::~FCaseStatementList()
```

AST · строки 1436–1442

```
1438 Перебор — for (FCaseStatement* Case : Cases)
1440   Операция — delete Case
```

<a id="sym-947626"></a>

## CrossCompiler::AST::FStructSpecifier::FStructSpecifier

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1444 · function

```
CrossCompiler::AST::FStructSpecifier::FStructSpecifier(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

AST · строки 1444–1451

```
1444 Инициализирует — : FNode(InAllocator, InInfo), Name(nullptr), ParentName(nullptr), Members(InAllocator), bForwardDeclaration(false)
1450 Пустое тело функции.
```

<a id="sym-947627"></a>

## CrossCompiler::AST::FStructSpecifier::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1453 · function

```
void CrossCompiler::AST::FStructSpecifier::Write(FASTWriter & Writer) const
```

AST · строки 1453–1481

```
1455 Операция — Writer << TEXT("struct ")
1456 Операция — Writer << (Name ? Name : TEXT(""))
1457 Если (ParentName && *ParentName)
1459   Операция — Writer << TEXT(" : ")
1460   Операция — Writer << ParentName
1462 Если (bForwardDeclaration)
1464   Операция — Writer << TEXT(";\n")
1466 Иначе
1468   Операция — Writer << TEXT('\n')
1469   Вызывает Writer.DoIndent()
1470   Операция — Writer << TEXT("{\n")
1472   Перебор — for (FNode* Member : Members)
1474     Объявляет — FASTWriterIncrementScope Scope(Writer);
1475     Вызывает Member->Write(Writer)
1478   Вызывает Writer.DoIndent()
1479   Операция — Writer << TEXT("}")
```

<a id="sym-947628"></a>

## CrossCompiler::AST::FStructSpecifier::~FStructSpecifier

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1483 · function

```
CrossCompiler::AST::FStructSpecifier::~FStructSpecifier()
```

AST · строки 1483–1489

```
1485 Перебор — for (FNode* Member : Members)
1487   Операция — delete Member
```

<a id="sym-947629"></a>

## CrossCompiler::AST::FAttribute::FAttribute

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1491 · function

```
CrossCompiler::AST::FAttribute::FAttribute(FLinearAllocator * InAllocator,const FSourceInfo & InInfo,const TCHAR * InName)
```

AST · строки 1491–1496

```
1491 Инициализирует — : FNode(InAllocator, InInfo), Name(InName), Arguments(InAllocator)
1495 Пустое тело функции.
```

<a id="sym-947630"></a>

## CrossCompiler::AST::FAttribute::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1498 · function

```
void CrossCompiler::AST::FAttribute::Write(FASTWriter & Writer) const
```

AST · строки 1498–1525

```
1500 Операция — Writer << (TCHAR)'['
1501 Операция — Writer << Name
1503 Объявляет — bool bFirst = true;
1504 Перебор — for (FAttributeArgument* Arg : Arguments)
1506   Если (bFirst)
1508     Операция — Writer << TEXT('(')
1509     Записывает в bFirst значение false
1511   Иначе
1513     Операция — Writer << TEXT(", ")
1516   Вызывает Arg->Write(Writer)
1519 Если (!bFirst)
1521   Операция — Writer << TEXT(")")
1524 Операция — Writer << TEXT("]")
```

<a id="sym-947631"></a>

## CrossCompiler::AST::FAttribute::~FAttribute

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1527 · function

```
CrossCompiler::AST::FAttribute::~FAttribute()
```

AST · строки 1527–1533

```
1529 Перебор — for (FAttributeArgument* Arg : Arguments)
1531   Операция — delete Arg
```

<a id="sym-947632"></a>

## CrossCompiler::AST::FAttributeArgument::FAttributeArgument

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1535 · function

```
CrossCompiler::AST::FAttributeArgument::FAttributeArgument(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

AST · строки 1535–1540

```
1535 Инициализирует — : FNode(InAllocator, InInfo), StringArgument(nullptr), ExpressionArgument(nullptr)
1539 Пустое тело функции.
```

<a id="sym-947633"></a>

## CrossCompiler::AST::FAttributeArgument::Write

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1542 · function

```
void CrossCompiler::AST::FAttributeArgument::Write(FASTWriter & Writer) const
```

AST · строки 1542–1554

```
1544 Если (ExpressionArgument)
1546   Вызывает ExpressionArgument->Write(Writer)
1548 Иначе
1550   Операция — Writer << TEXT('"')
1551   Операция — Writer << StringArgument
1552   Операция — Writer << TEXT('"')
```

<a id="sym-947634"></a>

## CrossCompiler::AST::FAttributeArgument::~FAttributeArgument

Source/Developer/HlslParser/Private/HlslAST.cpp, строка 1556 · function

```
CrossCompiler::AST::FAttributeArgument::~FAttributeArgument()
```

AST · строки 1556–1559

```
1558 Операция — delete ExpressionArgument
```

<a id="sym-947635"></a>

## CrossCompiler::AST::FIdentifier::FIdentifier

Source/Developer/HlslParser/Private/HlslAST.h, строка 37 · function

```
CrossCompiler::AST::FIdentifier::FIdentifier(const TCHAR * InString,int32 InLength)
```

AST · строки 37–40

```
38 Инициализирует — : StringView(InString, InLength)
39 Пустое тело функции.
```

<a id="sym-947636"></a>

## CrossCompiler::AST::FIdentifier::~FIdentifier

Source/Developer/HlslParser/Private/HlslAST.h, строка 41 · function

```
CrossCompiler::AST::FIdentifier::~FIdentifier()
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 41–45

```
44 Вызывает checkNoEntry()
```

<a id="sym-947637"></a>

## CrossCompiler::AST::FIdentifier::New

Source/Developer/HlslParser/Private/HlslAST.h, строка 50 · function

```
FIdentifier * CrossCompiler::AST::FIdentifier::New(FLinearAllocator * Allocator,const TCHAR * InString,int32 InLength=-1)
```

AST · строки 50–59

```
52 Если (InLength < 0)
54   Записывает в InLength значение FCString::Strlen(InString)
56 Объявляет — const TCHAR* DuplicatedString = Allocator->Strdup(InString, InLength);
57 Объявляет — void* IdentifierMemory = Allocator->Alloc(sizeof(FIdentifier), alignof(FIdentifier));
58 Возвращает new(IdentifierMemory) FIdentifier(DuplicatedString, InLength)
```

<a id="sym-947638"></a>

## CrossCompiler::AST::FIdentifier::New

Source/Developer/HlslParser/Private/HlslAST.h, строка 61 · function

```
FIdentifier * CrossCompiler::AST::FIdentifier::New(FLinearAllocator * Allocator,FStringView InString)
```

AST · строки 61–64

```
63 Возвращает FIdentifier::New(Allocator, InString.GetData(), InString.Len())
```

<a id="sym-947639"></a>

## CrossCompiler::AST::FIdentifier::ToStringView

Source/Developer/HlslParser/Private/HlslAST.h, строка 66 · function

```
FStringView CrossCompiler::AST::FIdentifier::ToStringView() const
```

AST · строки 66–69

```
68 Возвращает StringView
```

<a id="sym-947640"></a>

## CrossCompiler::AST::FIdentifier::ToString

Source/Developer/HlslParser/Private/HlslAST.h, строка 71 · function

```
FString CrossCompiler::AST::FIdentifier::ToString() const
```

Возвращает результат FString с аргументами StringView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает FString(StringView)
```

<a id="sym-947641"></a>

## CrossCompiler::AST::FIdentifier::GetData

Source/Developer/HlslParser/Private/HlslAST.h, строка 76 · function

```
const TCHAR * CrossCompiler::AST::FIdentifier::GetData() const
```

Возвращает результат StringView.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает StringView.GetData()
```

<a id="sym-947642"></a>

## CrossCompiler::AST::FIdentifier::Len

Source/Developer/HlslParser/Private/HlslAST.h, строка 81 · function

```
int32 CrossCompiler::AST::FIdentifier::Len() const
```

Возвращает результат StringView.Len без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает StringView.Len()
```

<a id="sym-947643"></a>

## CrossCompiler::AST::FIdentifier::Equals

Source/Developer/HlslParser/Private/HlslAST.h, строка 86 · function

```
bool CrossCompiler::AST::FIdentifier::Equals(FStringView Other) const
```

Возвращает результат Other.Equals с аргументами StringView, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает Other.Equals(StringView, ESearchCase::CaseSensitive)
```

<a id="sym-947644"></a>

## CrossCompiler::AST::FIdentifier::Rename

Source/Developer/HlslParser/Private/HlslAST.h, строка 91 · function

```
void CrossCompiler::AST::FIdentifier::Rename(FLinearAllocator * Allocator,FStringView InString)
```

AST · строки 91–96

```
93 Объявляет — int32 NewLength = InString.Len();
94 Объявляет — const TCHAR* NewData = Allocator->Strdup(InString.GetData(), InString.Len());
95 Записывает в StringView значение FStringView(NewData, NewLength)
```

<a id="sym-947645"></a>

## CrossCompiler::AST::FASTWriter::FASTWriter

Source/Developer/HlslParser/Private/HlslAST.h, строка 108 · function

```
CrossCompiler::AST::FASTWriter::FASTWriter(FString & FinalOutput)
```

AST · строки 108–111

```
108 Инициализирует — : Output(FinalOutput)
110 Пустое тело функции.
```

<a id="sym-947646"></a>

## CrossCompiler::AST::FASTWriter::FASTWriter

Source/Developer/HlslParser/Private/HlslAST.h, строка 114 · function

```
CrossCompiler::AST::FASTWriter::FASTWriter(FASTWriter & IndentedWriter)
```

AST · строки 114–117

```
114 Инициализирует — : Output(IndentedWriter.Output)
116 Пустое тело функции.
```

<a id="sym-947647"></a>

## CrossCompiler::AST::FASTWriter::DoIndent

Source/Developer/HlslParser/Private/HlslAST.h, строка 119 · prototype

```
void CrossCompiler::AST::FASTWriter::DoIndent()
```

[Разбор связанной реализации](symbols-0948.md#sym-947534)

<a id="sym-947648"></a>

## CrossCompiler::AST::FASTWriter::operator <<

Source/Developer/HlslParser/Private/HlslAST.h, строка 121 · function

```
FASTWriter & CrossCompiler::AST::FASTWriter::operator <<(const TCHAR * String)
```

Границы Ctags · строки 121–129

```
123 Если (String)
125   Обновляет Output операцией += с String
128 Возвращает *this
```

<a id="sym-947649"></a>

## CrossCompiler::AST::FASTWriter::operator <<

Source/Developer/HlslParser/Private/HlslAST.h, строка 131 · function

```
FASTWriter & CrossCompiler::AST::FASTWriter::operator <<(const FIdentifier * Identifier)
```

Границы Ctags · строки 131–139

```
133 Если (Identifier)
135   Обновляет Output операцией += с Identifier->ToStringView()
138 Возвращает *this
```

<a id="sym-947650"></a>

## CrossCompiler::AST::FASTWriter::operator <<

Source/Developer/HlslParser/Private/HlslAST.h, строка 141 · function

```
FASTWriter & CrossCompiler::AST::FASTWriter::operator <<(const TCHAR Char)
```

Границы Ctags · строки 141–149

```
143 Если (Char != 0)
145   Обновляет Output операцией += с Char
148 Возвращает *this
```

<a id="sym-947651"></a>

## CrossCompiler::AST::FASTWriter::operator <<

Source/Developer/HlslParser/Private/HlslAST.h, строка 151 · function

```
FASTWriter & CrossCompiler::AST::FASTWriter::operator <<(uint32 N)
```

Границы Ctags · строки 151–168

```
153 Объявляет — union { uint32 U; int32 I; } Alias;
158 Записывает в Alias.U значение N
159 Если (Alias.I < 0)
161   Операция — (*this) << *FString::Printf(TEXT("%uu"), N)
163 Иначе
165   Операция — (*this) << *FString::Printf(TEXT("%u"), N)
167 Возвращает *this
```

<a id="sym-947652"></a>

## CrossCompiler::AST::FASTWriter::operator <<

Source/Developer/HlslParser/Private/HlslAST.h, строка 170 · function

```
FASTWriter & CrossCompiler::AST::FASTWriter::operator <<(float F)
```

Границы Ctags · строки 170–189

```
172 Если (F == 0)
174   Операция — (*this) << TEXT("0.0")
176 Иначе
178   Объявляет — float Abs = FMath::Abs(F);
179   Если (Abs <= 1e-6 || Abs >= 1e6)
181     Операция — (*this) << *FString::Printf(TEXT("%g"), F)
183   Иначе
185     Операция — (*this) << *FString::Printf(TEXT("%f"), F)
188 Возвращает *this
```

<a id="sym-947653"></a>

## CrossCompiler::AST::FASTWriterIncrementScope::FASTWriterIncrementScope

Source/Developer/HlslParser/Private/HlslAST.h, строка 196 · function

```
CrossCompiler::AST::FASTWriterIncrementScope::FASTWriterIncrementScope(FASTWriter & InWriter)
```

AST · строки 196–200

```
196 Инициализирует — : Writer(InWriter)
199 Операция — ++Writer.Indent
```

<a id="sym-947654"></a>

## CrossCompiler::AST::FASTWriterIncrementScope::~FASTWriterIncrementScope

Source/Developer/HlslParser/Private/HlslAST.h, строка 202 · function

```
CrossCompiler::AST::FASTWriterIncrementScope::~FASTWriterIncrementScope()
```

AST · строки 202–205

```
204 Операция — --Writer.Indent
```

<a id="sym-947655"></a>

## CrossCompiler::AST::FASTWriterSkipExpressionScope::FASTWriterSkipExpressionScope

Source/Developer/HlslParser/Private/HlslAST.h, строка 213 · function

```
CrossCompiler::AST::FASTWriterSkipExpressionScope::FASTWriterSkipExpressionScope(FASTWriter & InWriter)
```

AST · строки 213–218

```
213 Инициализирует — : Writer(InWriter)
216 Записывает в OriginalScope значение Writer.ExpressionScope
217 Записывает в Writer.ExpressionScope значение 0
```

<a id="sym-947656"></a>

## CrossCompiler::AST::FASTWriterSkipExpressionScope::~FASTWriterSkipExpressionScope

Source/Developer/HlslParser/Private/HlslAST.h, строка 220 · function

```
CrossCompiler::AST::FASTWriterSkipExpressionScope::~FASTWriterSkipExpressionScope()
```

Выполняет присваивание Writer.ExpressionScope из OriginalScope. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 220–223

```
222 Записывает в Writer.ExpressionScope значение OriginalScope
```

<a id="sym-947657"></a>

## CrossCompiler::AST::FASTWriterClearIndentScope::FASTWriterClearIndentScope

Source/Developer/HlslParser/Private/HlslAST.h, строка 231 · function

```
CrossCompiler::AST::FASTWriterClearIndentScope::FASTWriterClearIndentScope(FASTWriter & InWriter)
```

AST · строки 231–236

```
231 Инициализирует — : Writer(InWriter)
234 Записывает в OriginalIndent значение Writer.Indent
235 Записывает в Writer.Indent значение 0
```

<a id="sym-947658"></a>

## CrossCompiler::AST::FASTWriterClearIndentScope::~FASTWriterClearIndentScope

Source/Developer/HlslParser/Private/HlslAST.h, строка 238 · function

```
CrossCompiler::AST::FASTWriterClearIndentScope::~FASTWriterClearIndentScope()
```

Выполняет присваивание Writer.Indent из OriginalIndent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 238–241

```
240 Записывает в Writer.Indent значение OriginalIndent
```

<a id="sym-947659"></a>

## CrossCompiler::AST::FNode::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 251 · prototype

```
void CrossCompiler::AST::FNode::Write(FASTWriter & Writer) const
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-947660"></a>

## CrossCompiler::AST::FNode::AsCBufferDeclaration

Source/Developer/HlslParser/Private/HlslAST.h, строка 254 · function

```
FCBufferDeclaration * CrossCompiler::AST::FNode::AsCBufferDeclaration()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 254–254

```
254 Возвращает nullptr
```

<a id="sym-947661"></a>

## CrossCompiler::AST::FNode::AsDeclaratorList

Source/Developer/HlslParser/Private/HlslAST.h, строка 255 · function

```
FDeclaratorList * CrossCompiler::AST::FNode::AsDeclaratorList()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 255–255

```
255 Возвращает nullptr
```

<a id="sym-947662"></a>

## CrossCompiler::AST::FNode::AsDeclaration

Source/Developer/HlslParser/Private/HlslAST.h, строка 256 · function

```
FDeclaration * CrossCompiler::AST::FNode::AsDeclaration()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 256–256

```
256 Возвращает nullptr
```

<a id="sym-947663"></a>

## CrossCompiler::AST::FNode::AsFunctionDefinition

Source/Developer/HlslParser/Private/HlslAST.h, строка 257 · function

```
FFunctionDefinition * CrossCompiler::AST::FNode::AsFunctionDefinition()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 257–257

```
257 Возвращает nullptr
```

<a id="sym-947664"></a>

## CrossCompiler::AST::FNode::AsParameterDeclarator

Source/Developer/HlslParser/Private/HlslAST.h, строка 258 · function

```
FParameterDeclarator * CrossCompiler::AST::FNode::AsParameterDeclarator()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 258–258

```
258 Возвращает nullptr
```

<a id="sym-947665"></a>

## CrossCompiler::AST::FNode::AsUnaryExpression

Source/Developer/HlslParser/Private/HlslAST.h, строка 259 · function

```
FUnaryExpression * CrossCompiler::AST::FNode::AsUnaryExpression()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 259–259

```
259 Возвращает nullptr
```

<a id="sym-947666"></a>

## CrossCompiler::AST::FNode::AsJumpStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 260 · function

```
FJumpStatement * CrossCompiler::AST::FNode::AsJumpStatement()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 260–260

```
260 Возвращает nullptr
```

<a id="sym-947667"></a>

## CrossCompiler::AST::FNode::AsSelectionStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 261 · function

```
FSelectionStatement * CrossCompiler::AST::FNode::AsSelectionStatement()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 261–261

```
261 Возвращает nullptr
```

<a id="sym-947668"></a>

## CrossCompiler::AST::FNode::AsSwitchStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 262 · function

```
FSwitchStatement * CrossCompiler::AST::FNode::AsSwitchStatement()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 262–262

```
262 Возвращает nullptr
```

<a id="sym-947669"></a>

## CrossCompiler::AST::FNode::AsIterationStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 263 · function

```
FIterationStatement * CrossCompiler::AST::FNode::AsIterationStatement()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 263–263

```
263 Возвращает nullptr
```

<a id="sym-947670"></a>

## CrossCompiler::AST::FNode::AsCompoundStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 264 · function

```
FCompoundStatement * CrossCompiler::AST::FNode::AsCompoundStatement()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 264–264

```
264 Возвращает nullptr
```

<a id="sym-947671"></a>

## CrossCompiler::AST::FNode::AsExpressionStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 265 · function

```
FExpressionStatement * CrossCompiler::AST::FNode::AsExpressionStatement()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 265–265

```
265 Возвращает nullptr
```

<a id="sym-947672"></a>

## CrossCompiler::AST::FNode::GetConstantIntValue

Source/Developer/HlslParser/Private/HlslAST.h, строка 268 · function

```
bool CrossCompiler::AST::FNode::GetConstantIntValue(int32 & OutValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 268–268

```
268 Возвращает false
```

<a id="sym-947673"></a>

## CrossCompiler::AST::FNode::operator new

Source/Developer/HlslParser/Private/HlslAST.h, строка 272 · function

```
void * CrossCompiler::AST::FNode::operator new(size_t Size,FLinearAllocator * Allocator)
```

AST · строки 272–280

```
274 Ветка препроцессора — #if USE_UNREAL_ALLOCATOR
275   Возвращает FMemory::Malloc(Size)
276   Ветка препроцессора — #else
277     Объявляет — auto* Ptr = Allocator->Alloc(Size);
278     Возвращает Ptr
```

<a id="sym-947674"></a>

## CrossCompiler::AST::FNode::operator delete

Source/Developer/HlslParser/Private/HlslAST.h, строка 284 · function

```
void CrossCompiler::AST::FNode::operator delete(void * Pointer)
```

AST · строки 284–291

```
286 Ветка препроцессора — #if USE_UNREAL_ALLOCATOR
287   Вызывает FMemory::Free(Pointer)
288   Ветка препроцессора — #else
```

<a id="sym-947675"></a>

## CrossCompiler::AST::FNode::~FNode

Source/Developer/HlslParser/Private/HlslAST.h, строка 293 · prototype

```
CrossCompiler::AST::FNode::~FNode()
```

Явное объявление · строки 293–293

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-947676"></a>

## CrossCompiler::AST::FNode::FNode

Source/Developer/HlslParser/Private/HlslAST.h, строка 297 · prototype

```
CrossCompiler::AST::FNode::FNode(FLinearAllocator * Allocator,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947533)

Комментарий исходника

```
FNode();
```

<a id="sym-947677"></a>

## CrossCompiler::AST::FNode::WriteAttributes

Source/Developer/HlslParser/Private/HlslAST.h, строка 299 · prototype

```
void CrossCompiler::AST::FNode::WriteAttributes(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947535)

<a id="sym-947678"></a>

## CrossCompiler::AST::TokenToASTOperator

Source/Developer/HlslParser/Private/HlslAST.h, строка 362 · function

```
EOperators CrossCompiler::AST::TokenToASTOperator(EHlslToken Token)
```

AST · строки 362–462

```
364 Выбор ветви — switch (Token)
366   Ветка EHlslToken::Equal
367     Возвращает AST::EOperators::Assign
369   Ветка EHlslToken::PlusEqual
370     Возвращает AST::EOperators::AddAssign
372   Ветка EHlslToken::MinusEqual
373     Возвращает AST::EOperators::SubAssign
375   Ветка EHlslToken::TimesEqual
376     Возвращает AST::EOperators::MulAssign
378   Ветка EHlslToken::DivEqual
379     Возвращает AST::EOperators::DivAssign
381   Ветка EHlslToken::ModEqual
382     Возвращает AST::EOperators::ModAssign
384   Ветка EHlslToken::GreaterGreaterEqual
385     Возвращает AST::EOperators::RSAssign
387   Ветка EHlslToken::LowerLowerEqual
388     Возвращает AST::EOperators::LSAssign
390   Ветка EHlslToken::AndEqual
391     Возвращает AST::EOperators::AndAssign
393   Ветка EHlslToken::OrEqual
394     Возвращает AST::EOperators::OrAssign
396   Ветка EHlslToken::XorEqual
397     Возвращает AST::EOperators::XorAssign
399   Ветка EHlslToken::Question
400     Возвращает AST::EOperators::Conditional
402   Ветка EHlslToken::OrOr
403     Возвращает AST::EOperators::LogicOr
405   Ветка EHlslToken::AndAnd
406     Возвращает AST::EOperators::LogicAnd
408   Ветка EHlslToken::Or
409     Возвращает AST::EOperators::BitOr
411   Ветка EHlslToken::Xor
412     Возвращает AST::EOperators::BitXor
414   Ветка EHlslToken::And
415     Возвращает AST::EOperators::BitAnd
417   Ветка EHlslToken::EqualEqual
418     Возвращает AST::EOperators::Equal
420   Ветка EHlslToken::NotEqual
421     Возвращает AST::EOperators::NEqual
423   Ветка EHlslToken::Lower
424     Возвращает AST::EOperators::Less
426   Ветка EHlslToken::Greater
427     Возвращает AST::EOperators::Greater
429   Ветка EHlslToken::LowerEqual
430     Возвращает AST::EOperators::LEqual
432   Ветка EHlslToken::GreaterEqual
433     Возвращает AST::EOperators::GEqual
435   Ветка EHlslToken::LowerLower
436     Возвращает AST::EOperators::LShift
438   Ветка EHlslToken::GreaterGreater
439     Возвращает AST::EOperators::RShift
441   Ветка EHlslToken::Plus
442     Возвращает AST::EOperators::Add
444   Ветка EHlslToken::Minus
445     Возвращает AST::EOperators::Sub
447   Ветка EHlslToken::Times
448     Возвращает AST::EOperators::Mul
450   Ветка EHlslToken::Div
451     Возвращает AST::EOperators::Div
453   Ветка EHlslToken::Mod
454     Возвращает AST::EOperators::Mod
456   Ветка default
457     Вызывает checkf(0, TEXT("Unhandled token %d"), (int32)Token)
458     Выходит из ближайшего цикла или switch — break;
461 Возвращает AST::EOperators::Plus
```

<a id="sym-947679"></a>

## CrossCompiler::AST::FPragma::FPragma

Source/Developer/HlslParser/Private/HlslAST.h, строка 466 · prototype

```
CrossCompiler::AST::FPragma::FPragma(FLinearAllocator * InAllocator,const TCHAR * InPragma,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947536)

<a id="sym-947680"></a>

## CrossCompiler::AST::FPragma::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 468 · prototype

```
void CrossCompiler::AST::FPragma::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947537)

<a id="sym-947681"></a>

## CrossCompiler::AST::FExpression::FExpression

Source/Developer/HlslParser/Private/HlslAST.h, строка 475 · prototype

```
CrossCompiler::AST::FExpression::FExpression(FLinearAllocator * InAllocator,EOperators InOperator,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947538)

<a id="sym-947682"></a>

## CrossCompiler::AST::FExpression::FExpression

Source/Developer/HlslParser/Private/HlslAST.h, строка 476 · prototype

```
CrossCompiler::AST::FExpression::FExpression(FLinearAllocator * InAllocator,EOperators InOperator,FExpression * E0,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947539)

<a id="sym-947683"></a>

## CrossCompiler::AST::FExpression::FExpression

Source/Developer/HlslParser/Private/HlslAST.h, строка 477 · prototype

```
CrossCompiler::AST::FExpression::FExpression(FLinearAllocator * InAllocator,EOperators InOperator,FExpression * E0,FExpression * E1,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947540)

<a id="sym-947684"></a>

## CrossCompiler::AST::FExpression::FExpression

Source/Developer/HlslParser/Private/HlslAST.h, строка 478 · prototype

```
CrossCompiler::AST::FExpression::FExpression(FLinearAllocator * InAllocator,EOperators InOperator,FExpression * E0,FExpression * E1,FExpression * E2,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947541)

<a id="sym-947685"></a>

## CrossCompiler::AST::FExpression::~FExpression

Source/Developer/HlslParser/Private/HlslAST.h, строка 479 · prototype

```
CrossCompiler::AST::FExpression::~FExpression()
```

[Разбор связанной реализации](symbols-0948.md#sym-947545)

<a id="sym-947686"></a>

## CrossCompiler::AST::FExpression::WriteOperator

Source/Developer/HlslParser/Private/HlslAST.h, строка 492 · prototype

```
void CrossCompiler::AST::FExpression::WriteOperator(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947542)

<a id="sym-947687"></a>

## CrossCompiler::AST::FExpression::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 493 · prototype

```
void CrossCompiler::AST::FExpression::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947543)

<a id="sym-947688"></a>

## CrossCompiler::AST::FExpression::GetConstantIntValue

Source/Developer/HlslParser/Private/HlslAST.h, строка 495 · prototype

```
bool CrossCompiler::AST::FExpression::GetConstantIntValue(int32 & OutValue) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947544)

<a id="sym-947689"></a>

## CrossCompiler::AST::FExpression::IsConstant

Source/Developer/HlslParser/Private/HlslAST.h, строка 497 · function

```
bool CrossCompiler::AST::FExpression::IsConstant() const
```

Результат определяет оператор == для левого операнда Operator и правого операнда EOperators::Literal.

AST · строки 497–500

```
499 Возвращает Operator == EOperators::Literal
```

<a id="sym-947690"></a>

## CrossCompiler::AST::FUnaryExpression::FUnaryExpression

Source/Developer/HlslParser/Private/HlslAST.h, строка 505 · prototype

```
CrossCompiler::AST::FUnaryExpression::FUnaryExpression(FLinearAllocator * InAllocator,EOperators InOperator,FExpression * Expr,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947546)

<a id="sym-947691"></a>

## CrossCompiler::AST::FUnaryExpression::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 507 · prototype

```
void CrossCompiler::AST::FUnaryExpression::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947547)

<a id="sym-947692"></a>

## CrossCompiler::AST::FUnaryExpression::AsUnaryExpression

Source/Developer/HlslParser/Private/HlslAST.h, строка 508 · function

```
FUnaryExpression * CrossCompiler::AST::FUnaryExpression::AsUnaryExpression()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 508–508

```
508 Возвращает this
```

<a id="sym-947693"></a>

## CrossCompiler::AST::FBinaryExpression::FBinaryExpression

Source/Developer/HlslParser/Private/HlslAST.h, строка 513 · prototype

```
CrossCompiler::AST::FBinaryExpression::FBinaryExpression(FLinearAllocator * InAllocator,EOperators InOperator,FExpression * E0,FExpression * E1,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947548)

<a id="sym-947694"></a>

## CrossCompiler::AST::FBinaryExpression::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 515 · prototype

```
void CrossCompiler::AST::FBinaryExpression::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947549)

<a id="sym-947695"></a>

## CrossCompiler::AST::FBinaryExpression::GetConstantIntValue

Source/Developer/HlslParser/Private/HlslAST.h, строка 516 · prototype

```
bool CrossCompiler::AST::FBinaryExpression::GetConstantIntValue(int32 & OutValue) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947550)

<a id="sym-947696"></a>

## CrossCompiler::AST::FFunctionExpression::FFunctionExpression

Source/Developer/HlslParser/Private/HlslAST.h, строка 521 · prototype

```
CrossCompiler::AST::FFunctionExpression::FFunctionExpression(FLinearAllocator * InAllocator,const FSourceInfo & InInfo,FExpression * InCallee)
```

[Разбор связанной реализации](symbols-0948.md#sym-947606)

<a id="sym-947697"></a>

## CrossCompiler::AST::FFunctionExpression::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 523 · prototype

```
void CrossCompiler::AST::FFunctionExpression::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947607)

<a id="sym-947698"></a>

## CrossCompiler::AST::FExpressionList::FExpressionList

Source/Developer/HlslParser/Private/HlslAST.h, строка 538 · prototype

```
CrossCompiler::AST::FExpressionList::FExpressionList(FLinearAllocator * InAllocator,EType InType,const FSourceInfo & InInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-947699"></a>

## CrossCompiler::AST::FExpressionList::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 542 · prototype

```
void CrossCompiler::AST::FExpressionList::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947598)

<a id="sym-947700"></a>

## CrossCompiler::AST::FCompoundStatement::FCompoundStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 547 · prototype

```
CrossCompiler::AST::FCompoundStatement::FCompoundStatement(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947554)

<a id="sym-947701"></a>

## CrossCompiler::AST::FCompoundStatement::~FCompoundStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 548 · prototype

```
CrossCompiler::AST::FCompoundStatement::~FCompoundStatement()
```

[Разбор связанной реализации](symbols-0948.md#sym-947556)

<a id="sym-947702"></a>

## CrossCompiler::AST::FCompoundStatement::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 552 · prototype

```
void CrossCompiler::AST::FCompoundStatement::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947555)

<a id="sym-947703"></a>

## CrossCompiler::AST::FCompoundStatement::AsCompoundStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 553 · function

```
FCompoundStatement * CrossCompiler::AST::FCompoundStatement::AsCompoundStatement()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 553–553

```
553 Возвращает this
```

<a id="sym-947704"></a>

## CrossCompiler::AST::FStaticAssertStatement::FStaticAssertStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 558 · prototype

```
CrossCompiler::AST::FStaticAssertStatement::FStaticAssertStatement(FLinearAllocator * InAllocator,const FSourceInfo & InInfo,const FString & InKeyword)
```

[Разбор связанной реализации](symbols-0948.md#sym-947557)

<a id="sym-947705"></a>

## CrossCompiler::AST::FStaticAssertStatement::~FStaticAssertStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 559 · prototype

```
CrossCompiler::AST::FStaticAssertStatement::~FStaticAssertStatement()
```

[Разбор связанной реализации](symbols-0948.md#sym-947558)

<a id="sym-947706"></a>

## CrossCompiler::AST::FStaticAssertStatement::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 561 · prototype

```
void CrossCompiler::AST::FStaticAssertStatement::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947559)

<a id="sym-947707"></a>

## CrossCompiler::AST::FC99PragmaStatement::FC99PragmaStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 570 · prototype

```
CrossCompiler::AST::FC99PragmaStatement::FC99PragmaStatement(FLinearAllocator * InAllocator,const FSourceInfo & InInfo,const FString & InArgument)
```

[Разбор связанной реализации](symbols-0948.md#sym-947560)

<a id="sym-947708"></a>

## CrossCompiler::AST::FC99PragmaStatement::~FC99PragmaStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 571 · prototype

```
CrossCompiler::AST::FC99PragmaStatement::~FC99PragmaStatement()
```

[Разбор связанной реализации](symbols-0948.md#sym-947561)

<a id="sym-947709"></a>

## CrossCompiler::AST::FC99PragmaStatement::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 573 · prototype

```
void CrossCompiler::AST::FC99PragmaStatement::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947562)

<a id="sym-947710"></a>

## CrossCompiler::AST::FSemanticSpecifier::FSemanticSpecifier

Source/Developer/HlslParser/Private/HlslAST.h, строка 587 · prototype

```
CrossCompiler::AST::FSemanticSpecifier::FSemanticSpecifier(FLinearAllocator * InAllocator,ESpecType InType,const FSourceInfo & InInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-947711"></a>

## CrossCompiler::AST::FSemanticSpecifier::FSemanticSpecifier

Source/Developer/HlslParser/Private/HlslAST.h, строка 588 · prototype

```
CrossCompiler::AST::FSemanticSpecifier::FSemanticSpecifier(FLinearAllocator * InAllocator,const TCHAR * InSemantic,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947587)

<a id="sym-947712"></a>

## CrossCompiler::AST::FSemanticSpecifier::~FSemanticSpecifier

Source/Developer/HlslParser/Private/HlslAST.h, строка 589 · prototype

```
CrossCompiler::AST::FSemanticSpecifier::~FSemanticSpecifier()
```

[Разбор связанной реализации](symbols-0948.md#sym-947588)

<a id="sym-947713"></a>

## CrossCompiler::AST::FSemanticSpecifier::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 591 · prototype

```
void CrossCompiler::AST::FSemanticSpecifier::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947589)

<a id="sym-947714"></a>

## CrossCompiler::AST::FDeclaration::FDeclaration

Source/Developer/HlslParser/Private/HlslAST.h, строка 600 · prototype

```
CrossCompiler::AST::FDeclaration::FDeclaration(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947590)

<a id="sym-947715"></a>

## CrossCompiler::AST::FDeclaration::~FDeclaration

Source/Developer/HlslParser/Private/HlslAST.h, строка 601 · prototype

```
CrossCompiler::AST::FDeclaration::~FDeclaration()
```

[Разбор связанной реализации](symbols-0948.md#sym-947592)

<a id="sym-947716"></a>

## CrossCompiler::AST::FDeclaration::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 603 · prototype

```
void CrossCompiler::AST::FDeclaration::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947591)

<a id="sym-947717"></a>

## CrossCompiler::AST::FDeclaration::AsDeclaration

Source/Developer/HlslParser/Private/HlslAST.h, строка 604 · function

```
FDeclaration * CrossCompiler::AST::FDeclaration::AsDeclaration()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 604–604

```
604 Возвращает this
```

<a id="sym-947718"></a>

## CrossCompiler::AST::FTypeQualifier::FTypeQualifier

Source/Developer/HlslParser/Private/HlslAST.h, строка 643 · prototype

```
CrossCompiler::AST::FTypeQualifier::FTypeQualifier()
```

[Разбор связанной реализации](symbols-0948.md#sym-947581)

<a id="sym-947719"></a>

## CrossCompiler::AST::FTypeQualifier::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 645 · prototype

```
void CrossCompiler::AST::FTypeQualifier::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947582)

<a id="sym-947720"></a>

## CrossCompiler::AST::FStructSpecifier::FStructSpecifier

Source/Developer/HlslParser/Private/HlslAST.h, строка 650 · prototype

```
CrossCompiler::AST::FStructSpecifier::FStructSpecifier(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947626)

<a id="sym-947721"></a>

## CrossCompiler::AST::FStructSpecifier::~FStructSpecifier

Source/Developer/HlslParser/Private/HlslAST.h, строка 651 · prototype

```
CrossCompiler::AST::FStructSpecifier::~FStructSpecifier()
```

[Разбор связанной реализации](symbols-0948.md#sym-947628)

<a id="sym-947722"></a>

## CrossCompiler::AST::FStructSpecifier::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 653 · prototype

```
void CrossCompiler::AST::FStructSpecifier::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947627)

<a id="sym-947723"></a>

## CrossCompiler::AST::FCBufferDeclaration::FCBufferDeclaration

Source/Developer/HlslParser/Private/HlslAST.h, строка 663 · prototype

```
CrossCompiler::AST::FCBufferDeclaration::FCBufferDeclaration(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947578)

<a id="sym-947724"></a>

## CrossCompiler::AST::FCBufferDeclaration::~FCBufferDeclaration

Source/Developer/HlslParser/Private/HlslAST.h, строка 664 · prototype

```
CrossCompiler::AST::FCBufferDeclaration::~FCBufferDeclaration()
```

[Разбор связанной реализации](symbols-0948.md#sym-947580)

<a id="sym-947725"></a>

## CrossCompiler::AST::FCBufferDeclaration::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 666 · prototype

```
void CrossCompiler::AST::FCBufferDeclaration::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947579)

<a id="sym-947726"></a>

## CrossCompiler::AST::FCBufferDeclaration::AsCBufferDeclaration

Source/Developer/HlslParser/Private/HlslAST.h, строка 667 · function

```
FCBufferDeclaration * CrossCompiler::AST::FCBufferDeclaration::AsCBufferDeclaration()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 667–667

```
667 Возвращает this
```

<a id="sym-947727"></a>

## CrossCompiler::AST::FTypeSpecifier::FTypeSpecifier

Source/Developer/HlslParser/Private/HlslAST.h, строка 675 · prototype

```
CrossCompiler::AST::FTypeSpecifier::FTypeSpecifier(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947575)

<a id="sym-947728"></a>

## CrossCompiler::AST::FTypeSpecifier::~FTypeSpecifier

Source/Developer/HlslParser/Private/HlslAST.h, строка 676 · prototype

```
CrossCompiler::AST::FTypeSpecifier::~FTypeSpecifier()
```

[Разбор связанной реализации](symbols-0948.md#sym-947577)

<a id="sym-947729"></a>

## CrossCompiler::AST::FTypeSpecifier::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 678 · prototype

```
void CrossCompiler::AST::FTypeSpecifier::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947576)

<a id="sym-947730"></a>

## CrossCompiler::AST::FFullySpecifiedType::FFullySpecifiedType

Source/Developer/HlslParser/Private/HlslAST.h, строка 695 · prototype

```
CrossCompiler::AST::FFullySpecifiedType::FFullySpecifiedType(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947583)

<a id="sym-947731"></a>

## CrossCompiler::AST::FFullySpecifiedType::~FFullySpecifiedType

Source/Developer/HlslParser/Private/HlslAST.h, строка 696 · prototype

```
CrossCompiler::AST::FFullySpecifiedType::~FFullySpecifiedType()
```

[Разбор связанной реализации](symbols-0948.md#sym-947585)

<a id="sym-947732"></a>

## CrossCompiler::AST::FFullySpecifiedType::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 698 · prototype

```
void CrossCompiler::AST::FFullySpecifiedType::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947584)

<a id="sym-947733"></a>

## CrossCompiler::AST::FDeclaratorList::FDeclaratorList

Source/Developer/HlslParser/Private/HlslAST.h, строка 706 · prototype

```
CrossCompiler::AST::FDeclaratorList::FDeclaratorList(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947593)

<a id="sym-947734"></a>

## CrossCompiler::AST::FDeclaratorList::~FDeclaratorList

Source/Developer/HlslParser/Private/HlslAST.h, строка 707 · prototype

```
CrossCompiler::AST::FDeclaratorList::~FDeclaratorList()
```

[Разбор связанной реализации](symbols-0948.md#sym-947596)

<a id="sym-947735"></a>

## CrossCompiler::AST::FDeclaratorList::WriteNoEOL

Source/Developer/HlslParser/Private/HlslAST.h, строка 709 · prototype

```
void CrossCompiler::AST::FDeclaratorList::WriteNoEOL(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947594)

<a id="sym-947736"></a>

## CrossCompiler::AST::FDeclaratorList::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 711 · prototype

```
void CrossCompiler::AST::FDeclaratorList::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947595)

<a id="sym-947737"></a>

## CrossCompiler::AST::FDeclaratorList::AsDeclaratorList

Source/Developer/HlslParser/Private/HlslAST.h, строка 712 · function

```
FDeclaratorList * CrossCompiler::AST::FDeclaratorList::AsDeclaratorList()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 712–712

```
712 Возвращает this
```

<a id="sym-947738"></a>

## CrossCompiler::AST::FParameterDeclarator::FParameterDeclarator

Source/Developer/HlslParser/Private/HlslAST.h, строка 722 · prototype

```
CrossCompiler::AST::FParameterDeclarator::FParameterDeclarator(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947599)

<a id="sym-947739"></a>

## CrossCompiler::AST::FParameterDeclarator::~FParameterDeclarator

Source/Developer/HlslParser/Private/HlslAST.h, строка 723 · prototype

```
CrossCompiler::AST::FParameterDeclarator::~FParameterDeclarator()
```

[Разбор связанной реализации](symbols-0948.md#sym-947602)

<a id="sym-947740"></a>

## CrossCompiler::AST::FParameterDeclarator::CreateFromDeclaratorList

Source/Developer/HlslParser/Private/HlslAST.h, строка 725 · prototype

```
FParameterDeclarator * CrossCompiler::AST::FParameterDeclarator::CreateFromDeclaratorList(FDeclaratorList * List,FLinearAllocator * Allocator)
```

[Разбор связанной реализации](symbols-0948.md#sym-947601)

<a id="sym-947741"></a>

## CrossCompiler::AST::FParameterDeclarator::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 727 · prototype

```
void CrossCompiler::AST::FParameterDeclarator::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947600)

<a id="sym-947742"></a>

## CrossCompiler::AST::FParameterDeclarator::AsParameterDeclarator

Source/Developer/HlslParser/Private/HlslAST.h, строка 728 · function

```
FParameterDeclarator * CrossCompiler::AST::FParameterDeclarator::AsParameterDeclarator()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 728–728

```
728 Возвращает this
```

<a id="sym-947743"></a>

## CrossCompiler::AST::FFunction::FFunction

Source/Developer/HlslParser/Private/HlslAST.h, строка 741 · prototype

```
CrossCompiler::AST::FFunction::FFunction(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947566)

<a id="sym-947744"></a>

## CrossCompiler::AST::FFunction::~FFunction

Source/Developer/HlslParser/Private/HlslAST.h, строка 742 · prototype

```
CrossCompiler::AST::FFunction::~FFunction()
```

[Разбор связанной реализации](symbols-0948.md#sym-947568)

<a id="sym-947745"></a>

## CrossCompiler::AST::FFunction::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 744 · prototype

```
void CrossCompiler::AST::FFunction::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947567)

<a id="sym-947746"></a>

## CrossCompiler::AST::FExpressionStatement::FExpressionStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 762 · prototype

```
CrossCompiler::AST::FExpressionStatement::FExpressionStatement(FLinearAllocator * InAllocator,FExpression * InExpr,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947551)

<a id="sym-947747"></a>

## CrossCompiler::AST::FExpressionStatement::~FExpressionStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 763 · prototype

```
CrossCompiler::AST::FExpressionStatement::~FExpressionStatement()
```

[Разбор связанной реализации](symbols-0948.md#sym-947553)

<a id="sym-947748"></a>

## CrossCompiler::AST::FExpressionStatement::AsExpressionStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 766 · function

```
FExpressionStatement * CrossCompiler::AST::FExpressionStatement::AsExpressionStatement()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 766–766

```
766 Возвращает this
```

<a id="sym-947749"></a>

## CrossCompiler::AST::FExpressionStatement::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 768 · prototype

```
void CrossCompiler::AST::FExpressionStatement::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947552)

<a id="sym-947750"></a>

## CrossCompiler::AST::FCaseLabel::FCaseLabel

Source/Developer/HlslParser/Private/HlslAST.h, строка 773 · prototype

```
CrossCompiler::AST::FCaseLabel::FCaseLabel(FLinearAllocator * InAllocator,const FSourceInfo & InInfo,AST::FExpression * InExpression)
```

[Разбор связанной реализации](symbols-0948.md#sym-947614)

<a id="sym-947751"></a>

## CrossCompiler::AST::FCaseLabel::~FCaseLabel

Source/Developer/HlslParser/Private/HlslAST.h, строка 774 · prototype

```
CrossCompiler::AST::FCaseLabel::~FCaseLabel()
```

[Разбор связанной реализации](symbols-0948.md#sym-947616)

<a id="sym-947752"></a>

## CrossCompiler::AST::FCaseLabel::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 776 · prototype

```
void CrossCompiler::AST::FCaseLabel::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947615)

<a id="sym-947753"></a>

## CrossCompiler::AST::FCaseLabelList::FCaseLabelList

Source/Developer/HlslParser/Private/HlslAST.h, строка 783 · prototype

```
CrossCompiler::AST::FCaseLabelList::FCaseLabelList(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947620)

<a id="sym-947754"></a>

## CrossCompiler::AST::FCaseLabelList::~FCaseLabelList

Source/Developer/HlslParser/Private/HlslAST.h, строка 784 · prototype

```
CrossCompiler::AST::FCaseLabelList::~FCaseLabelList()
```

[Разбор связанной реализации](symbols-0948.md#sym-947622)

<a id="sym-947755"></a>

## CrossCompiler::AST::FCaseLabelList::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 786 · prototype

```
void CrossCompiler::AST::FCaseLabelList::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947621)

<a id="sym-947756"></a>

## CrossCompiler::AST::FCaseStatement::FCaseStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 793 · prototype

```
CrossCompiler::AST::FCaseStatement::FCaseStatement(FLinearAllocator * InAllocator,const FSourceInfo & InInfo,FCaseLabelList * InLabels)
```

[Разбор связанной реализации](symbols-0948.md#sym-947617)

<a id="sym-947757"></a>

## CrossCompiler::AST::FCaseStatement::~FCaseStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 794 · prototype

```
CrossCompiler::AST::FCaseStatement::~FCaseStatement()
```

[Разбор связанной реализации](symbols-0948.md#sym-947619)

<a id="sym-947758"></a>

## CrossCompiler::AST::FCaseStatement::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 796 · prototype

```
void CrossCompiler::AST::FCaseStatement::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947618)

<a id="sym-947759"></a>

## CrossCompiler::AST::FCaseStatementList::FCaseStatementList

Source/Developer/HlslParser/Private/HlslAST.h, строка 804 · prototype

```
CrossCompiler::AST::FCaseStatementList::FCaseStatementList(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947623)

<a id="sym-947760"></a>

## CrossCompiler::AST::FCaseStatementList::~FCaseStatementList

Source/Developer/HlslParser/Private/HlslAST.h, строка 805 · prototype

```
CrossCompiler::AST::FCaseStatementList::~FCaseStatementList()
```

[Разбор связанной реализации](symbols-0948.md#sym-947625)

<a id="sym-947761"></a>

## CrossCompiler::AST::FCaseStatementList::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 807 · prototype

```
void CrossCompiler::AST::FCaseStatementList::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947624)

<a id="sym-947762"></a>

## CrossCompiler::AST::FSwitchBody::FSwitchBody

Source/Developer/HlslParser/Private/HlslAST.h, строка 814 · prototype

```
CrossCompiler::AST::FSwitchBody::FSwitchBody(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947611)

<a id="sym-947763"></a>

## CrossCompiler::AST::FSwitchBody::~FSwitchBody

Source/Developer/HlslParser/Private/HlslAST.h, строка 815 · prototype

```
CrossCompiler::AST::FSwitchBody::~FSwitchBody()
```

[Разбор связанной реализации](symbols-0948.md#sym-947613)

<a id="sym-947764"></a>

## CrossCompiler::AST::FSwitchBody::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 817 · prototype

```
void CrossCompiler::AST::FSwitchBody::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947612)

<a id="sym-947765"></a>

## CrossCompiler::AST::FSelectionStatement::FSelectionStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 824 · prototype

```
CrossCompiler::AST::FSelectionStatement::FSelectionStatement(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947572)

<a id="sym-947766"></a>

## CrossCompiler::AST::FSelectionStatement::~FSelectionStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 825 · prototype

```
CrossCompiler::AST::FSelectionStatement::~FSelectionStatement()
```

[Разбор связанной реализации](symbols-0948.md#sym-947574)

<a id="sym-947767"></a>

## CrossCompiler::AST::FSelectionStatement::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 827 · prototype

```
void CrossCompiler::AST::FSelectionStatement::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947573)

<a id="sym-947768"></a>

## CrossCompiler::AST::FSelectionStatement::AsSelectionStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 828 · function

```
FSelectionStatement * CrossCompiler::AST::FSelectionStatement::AsSelectionStatement()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 828–828

```
828 Возвращает this
```

<a id="sym-947769"></a>

## CrossCompiler::AST::FSwitchStatement::FSwitchStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 838 · prototype

```
CrossCompiler::AST::FSwitchStatement::FSwitchStatement(FLinearAllocator * InAllocator,const FSourceInfo & InInfo,FExpression * InCondition,FSwitchBody * InBody)
```

[Разбор связанной реализации](symbols-0948.md#sym-947608)

<a id="sym-947770"></a>

## CrossCompiler::AST::FSwitchStatement::~FSwitchStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 839 · prototype

```
CrossCompiler::AST::FSwitchStatement::~FSwitchStatement()
```

[Разбор связанной реализации](symbols-0948.md#sym-947610)

<a id="sym-947771"></a>

## CrossCompiler::AST::FSwitchStatement::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 841 · prototype

```
void CrossCompiler::AST::FSwitchStatement::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947609)

<a id="sym-947772"></a>

## CrossCompiler::AST::FSwitchStatement::AsSwitchStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 842 · function

```
FSwitchStatement * CrossCompiler::AST::FSwitchStatement::AsSwitchStatement()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 842–842

```
842 Возвращает this
```

<a id="sym-947773"></a>

## CrossCompiler::AST::FIterationStatement::FIterationStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 857 · prototype

```
CrossCompiler::AST::FIterationStatement::FIterationStatement(FLinearAllocator * InAllocator,const FSourceInfo & InInfo,EIterationType InType)
```

[Разбор связанной реализации](symbols-0948.md#sym-947603)

<a id="sym-947774"></a>

## CrossCompiler::AST::FIterationStatement::~FIterationStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 858 · prototype

```
CrossCompiler::AST::FIterationStatement::~FIterationStatement()
```

[Разбор связанной реализации](symbols-0948.md#sym-947605)

<a id="sym-947775"></a>

## CrossCompiler::AST::FIterationStatement::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 860 · prototype

```
void CrossCompiler::AST::FIterationStatement::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947604)

<a id="sym-947776"></a>

## CrossCompiler::AST::FIterationStatement::AsIterationStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 861 · function

```
FIterationStatement * CrossCompiler::AST::FIterationStatement::AsIterationStatement()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 861–861

```
861 Возвращает this
```

<a id="sym-947777"></a>

## CrossCompiler::AST::FJumpStatement::FJumpStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 882 · prototype

```
CrossCompiler::AST::FJumpStatement::FJumpStatement(FLinearAllocator * InAllocator,EJumpType InType,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947569)

<a id="sym-947778"></a>

## CrossCompiler::AST::FJumpStatement::~FJumpStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 883 · prototype

```
CrossCompiler::AST::FJumpStatement::~FJumpStatement()
```

[Разбор связанной реализации](symbols-0948.md#sym-947571)

<a id="sym-947779"></a>

## CrossCompiler::AST::FJumpStatement::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 888 · prototype

```
void CrossCompiler::AST::FJumpStatement::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947570)

<a id="sym-947780"></a>

## CrossCompiler::AST::FJumpStatement::AsJumpStatement

Source/Developer/HlslParser/Private/HlslAST.h, строка 889 · function

```
FJumpStatement * CrossCompiler::AST::FJumpStatement::AsJumpStatement()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 889–889

```
889 Возвращает this
```

<a id="sym-947781"></a>

## CrossCompiler::AST::FFunctionDefinition::FFunctionDefinition

Source/Developer/HlslParser/Private/HlslAST.h, строка 894 · prototype

```
CrossCompiler::AST::FFunctionDefinition::FFunctionDefinition(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947563)

<a id="sym-947782"></a>

## CrossCompiler::AST::FFunctionDefinition::~FFunctionDefinition

Source/Developer/HlslParser/Private/HlslAST.h, строка 895 · prototype

```
CrossCompiler::AST::FFunctionDefinition::~FFunctionDefinition()
```

[Разбор связанной реализации](symbols-0948.md#sym-947565)

<a id="sym-947783"></a>

## CrossCompiler::AST::FFunctionDefinition::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 900 · prototype

```
void CrossCompiler::AST::FFunctionDefinition::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947564)

<a id="sym-947784"></a>

## CrossCompiler::AST::FFunctionDefinition::AsFunctionDefinition

Source/Developer/HlslParser/Private/HlslAST.h, строка 901 · function

```
FFunctionDefinition * CrossCompiler::AST::FFunctionDefinition::AsFunctionDefinition()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 901–901

```
901 Возвращает this
```

<a id="sym-947785"></a>

## CrossCompiler::AST::FAttributeArgument::FAttributeArgument

Source/Developer/HlslParser/Private/HlslAST.h, строка 906 · prototype

```
CrossCompiler::AST::FAttributeArgument::FAttributeArgument(FLinearAllocator * InAllocator,const FSourceInfo & InInfo)
```

[Разбор связанной реализации](symbols-0948.md#sym-947632)

<a id="sym-947786"></a>

## CrossCompiler::AST::FAttributeArgument::~FAttributeArgument

Source/Developer/HlslParser/Private/HlslAST.h, строка 907 · prototype

```
CrossCompiler::AST::FAttributeArgument::~FAttributeArgument()
```

[Разбор связанной реализации](symbols-0948.md#sym-947634)

<a id="sym-947787"></a>

## CrossCompiler::AST::FAttributeArgument::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 909 · prototype

```
void CrossCompiler::AST::FAttributeArgument::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947633)

<a id="sym-947788"></a>

## CrossCompiler::AST::FAttribute::FAttribute

Source/Developer/HlslParser/Private/HlslAST.h, строка 917 · prototype

```
CrossCompiler::AST::FAttribute::FAttribute(FLinearAllocator * Allocator,const FSourceInfo & InInfo,const TCHAR * InName)
```

[Разбор связанной реализации](symbols-0948.md#sym-947629)

<a id="sym-947789"></a>

## CrossCompiler::AST::FAttribute::~FAttribute

Source/Developer/HlslParser/Private/HlslAST.h, строка 918 · prototype

```
CrossCompiler::AST::FAttribute::~FAttribute()
```

[Разбор связанной реализации](symbols-0948.md#sym-947631)

<a id="sym-947790"></a>

## CrossCompiler::AST::FAttribute::Write

Source/Developer/HlslParser/Private/HlslAST.h, строка 920 · prototype

```
void CrossCompiler::AST::FAttribute::Write(FASTWriter & Writer) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947630)

<a id="sym-947791"></a>

## CrossCompiler::AST::IsAssignmentOperator

Source/Developer/HlslParser/Private/HlslAST.h, строка 926 · function

```
bool CrossCompiler::AST::IsAssignmentOperator(EOperators Operator)
```

AST · строки 926–948

```
928 Выбор ветви — switch (Operator)
930   Ветка EOperators::Assign
931   Ветка EOperators::MulAssign
932   Ветка EOperators::DivAssign
933   Ветка EOperators::ModAssign
934   Ветка EOperators::AddAssign
935   Ветка EOperators::SubAssign
936   Ветка EOperators::LSAssign
937   Ветка EOperators::RSAssign
938   Ветка EOperators::AndAssign
939   Ветка EOperators::XorAssign
940   Ветка EOperators::OrAssign
941     Возвращает true
943   Ветка default
944     Выходит из ближайшего цикла или switch — break;
947 Возвращает false
```

<a id="sym-947792"></a>

## CrossCompiler::ParseResultError

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 20 · prototype

```
EParseResult CrossCompiler::ParseResultError()
```

[Разбор связанной реализации](symbols-0948.md#sym-947834)

<a id="sym-947793"></a>

## CrossCompiler::ComputeExpr

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 25 · prototype

```
EParseResult CrossCompiler::ComputeExpr(FHlslScanner & Scanner,int32 MinPrec,FSymbolScope * SymbolScope,int32 ExpressionFlags,FLinearAllocator * Allocator,AST::FExpression ** OutExpression,AST::FExpression ** OutTernaryExpression)
```

[Разбор связанной реализации](symbols-0948.md#sym-947830)

<a id="sym-947794"></a>

## CrossCompiler::ParseExpressionList

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 26 · prototype

```
EParseResult CrossCompiler::ParseExpressionList(EHlslToken EndListToken,FHlslScanner & Scanner,FSymbolScope * SymbolScope,EHlslToken NewStartListToken,FLinearAllocator * Allocator,AST::FExpression * OutExpression)
```

[Разбор связанной реализации](symbols-0948.md#sym-947833)

<a id="sym-947795"></a>

## CrossCompiler::ParseExpression

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 27 · prototype

```
EParseResult CrossCompiler::ParseExpression(FHlslScanner & Scanner,FSymbolScope * SymbolScope,int32 ExpressionFlags,FLinearAllocator * Allocator,AST::FExpression ** OutExpression)
```

[Разбор связанной реализации](symbols-0948.md#sym-947831)

<a id="sym-947796"></a>

## CrossCompiler::FSymbolScope::FIdentifierKeyFuncs::GetSetKey

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 56 · function

```
FStringView CrossCompiler::FSymbolScope::FIdentifierKeyFuncs::GetSetKey(FStringView K)
```

AST · строки 56–56

```
56 Возвращает K
```

<a id="sym-947797"></a>

## CrossCompiler::FSymbolScope::FIdentifierKeyFuncs::GetSetKey

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 58 · function

```
FStringView CrossCompiler::FSymbolScope::FIdentifierKeyFuncs::GetSetKey(const TPair<FStringView,T> & P)
```

AST · строки 58–58

```
58 Возвращает P.Key
```

<a id="sym-947798"></a>

## CrossCompiler::FSymbolScope::FIdentifierKeyFuncs::Matches

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 59 · function

```
bool CrossCompiler::FSymbolScope::FIdentifierKeyFuncs::Matches(FStringView A,FStringView B)
```

Возвращает результат A.Equals с аргументами B, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–59

```
59 Возвращает A.Equals(B, ESearchCase::CaseSensitive)
```

<a id="sym-947799"></a>

## CrossCompiler::FSymbolScope::FIdentifierKeyFuncs::GetKeyHash

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 60 · function

```
uint32 CrossCompiler::FSymbolScope::FIdentifierKeyFuncs::GetKeyHash(FStringView Key)
```

AST · строки 60–63

```
62 Возвращает FXxHash64::HashBuffer(Key.GetData(), Key.Len() * sizeof(*Key.GetData())).Hash
```

<a id="sym-947800"></a>

## CrossCompiler::FSymbolScope::FSymbolScope

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 68 · function

```
CrossCompiler::FSymbolScope::FSymbolScope(FLinearAllocator * InAllocator,FSymbolScope * InParent,EType InScopeType)
```

AST · строки 68–75

```
69 Инициализирует — : ScopeType(InScopeType) , Allocator(InAllocator) , Parent(InParent) , Name(nullptr) , Children(InAllocator)
74 Пустое тело функции.
```

<a id="sym-947801"></a>

## CrossCompiler::FSymbolScope::~FSymbolScope

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 76 · prototype

```
CrossCompiler::FSymbolScope::~FSymbolScope()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-947802"></a>

## CrossCompiler::FSymbolScope::Add

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 78 · function

```
FORCENOINLINE void CrossCompiler::FSymbolScope::Add(const FString & Type)
```

Передаёт управление Symbols.Emplace с аргументами Type. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает Symbols.Emplace(Type)
```

<a id="sym-947803"></a>

## CrossCompiler::FSymbolScope::Add

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 83 · function

```
FORCENOINLINE void CrossCompiler::FSymbolScope::Add(FStringView Type)
```

Передаёт управление Symbols.Emplace с аргументами Type. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает Symbols.Emplace(Type)
```

<a id="sym-947804"></a>

## CrossCompiler::FSymbolScope::Add

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 88 · function

```
FORCENOINLINE void CrossCompiler::FSymbolScope::Add(const TCHAR * Type)
```

Передаёт управление Symbols.Emplace с аргументами Type. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает Symbols.Emplace(Type)
```

<a id="sym-947805"></a>

## CrossCompiler::FSymbolScope::FindExistingIdentifier

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 93 · function

```
CrossCompiler::AST::FIdentifier * CrossCompiler::FSymbolScope::FindExistingIdentifier(uint32 IdentifierHash,FStringView Identifier,bool bSearchUpwards)
```

AST · строки 93–107

```
95 Если (auto ExistingEntry = Identifiers.FindByHash(IdentifierHash, Identifier))
97   Возвращает *ExistingEntry
99 Иначе
99   Если (bSearchUpwards && Parent)
101     Возвращает Parent->FindExistingIdentifier(IdentifierHash, Identifier, bSearchUpwards)
103   Иначе
105     Возвращает nullptr
```

<a id="sym-947806"></a>

## CrossCompiler::FSymbolScope::FindOrAddIdentifier

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 109 · function

```
CrossCompiler::AST::FIdentifier * CrossCompiler::FSymbolScope::FindOrAddIdentifier(FStringView IdentifierName)
```

AST · строки 109–124

```
111 Объявляет — const uint32 IdentifierHash = FIdentifierKeyFuncs::GetKeyHash(IdentifierName);
113 Объявляет — const bool bSearchUpwards = true;
114 Если (CrossCompiler::AST::FIdentifier* ExistingEntry = FindExistingIdentifier(IdentifierHash, IdentifierName, bSearchUpwards))
116   Возвращает ExistingEntry
118 Иначе
120   Объявляет — AST::FIdentifier* NewIdentifier = AST::FIdentifier::New(Allocator, IdentifierName);
121   Вызывает Identifiers.AddByHash(IdentifierHash, IdentifierName, NewIdentifier)
122   Возвращает NewIdentifier
```

<a id="sym-947807"></a>

## CrossCompiler::FSymbolScope::FindType

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 126 · function

```
bool CrossCompiler::FSymbolScope::FindType(const FSymbolScope * Scope,const FString & Type,bool bSearchUpwards=true)
```

AST · строки 126–144

```
128 Цикл с условием — while (Scope)
130   Если (Scope->Symbols.Contains(Type))
132     Возвращает true
135   Если (!bSearchUpwards)
137     Возвращает false
140   Записывает в Scope значение Scope->Parent
143 Возвращает false
```

<a id="sym-947808"></a>

## CrossCompiler::FSymbolScope::FindNamespace

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 146 · function

```
const FSymbolScope * CrossCompiler::FSymbolScope::FindNamespace(const TCHAR * Namespace) const
```

AST · строки 146–157

```
148 Перебор — for (auto& Child : Children)
150   Если (Child.Name && FCString::Strcmp(Child.Name, Namespace) == 0)
152     Возвращает &Child
156 Возвращает nullptr
```

<a id="sym-947809"></a>

## CrossCompiler::FSymbolScope::FindGlobalNamespace

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 159 · function

```
const FSymbolScope * CrossCompiler::FSymbolScope::FindGlobalNamespace(const TCHAR * Namespace,const FSymbolScope * Scope)
```

AST · строки 159–162

```
161 Возвращает Scope->GetGlobalScope()->FindNamespace(Namespace)
```

<a id="sym-947810"></a>

## CrossCompiler::FSymbolScope::GetGlobalScope

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 164 · function

```
const FSymbolScope * CrossCompiler::FSymbolScope::GetGlobalScope() const
```

AST · строки 164–173

```
166 Объявляет — const FSymbolScope* Scope = this;
167 Цикл с условием — while (Scope->Parent)
169   Записывает в Scope значение Scope->Parent
172 Возвращает Scope
```

<a id="sym-947811"></a>

## CrossCompiler::FindOrAddIdentifier

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 176 · function

```
AST::FIdentifier * CrossCompiler::FindOrAddIdentifier(FLinearAllocator * Allocator,FSymbolScope * SymbolScope,FStringView IdentifierName)
```

AST · строки 176–186

```
178 Если (SymbolScope)
180   Возвращает SymbolScope->FindOrAddIdentifier(IdentifierName)
182 Иначе
184   Возвращает AST::FIdentifier::New(Allocator, IdentifierName)
```

<a id="sym-947812"></a>

## CrossCompiler::FCreateSymbolScope::UE_NONCOPYABLE

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 190 · prototype

```
CrossCompiler::FCreateSymbolScope::UE_NONCOPYABLE(FCreateSymbolScope)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-947813"></a>

## CrossCompiler::FCreateSymbolScope::FCreateSymbolScope

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 195 · function

```
CrossCompiler::FCreateSymbolScope::FCreateSymbolScope(FLinearAllocator * InAllocator,FSymbolScope ** InCurrent,FSymbolScope::EType ScopeType)
```

AST · строки 195–201

```
195 Инициализирует — : Current(InCurrent)
198 Записывает в Original значение *InCurrent
199 Объявляет — auto& NewScope = Original->Children.Emplace_GetRef(InAllocator, Original, ScopeType);
200 Записывает в *Current значение &NewScope
```

<a id="sym-947814"></a>

## CrossCompiler::FCreateSymbolScope::~FCreateSymbolScope

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 203 · function

```
CrossCompiler::FCreateSymbolScope::~FCreateSymbolScope()
```

AST · строки 203–206

```
205 Записывает в *Current значение Original
```

<a id="sym-947815"></a>

## CrossCompiler::ParseGeneralTypeToken

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 280 · function

```
EParseResult CrossCompiler::ParseGeneralTypeToken(const FHlslToken * Token,int32 TypeFlags,int32 ExtraQualifierFlags,FLinearAllocator * Allocator,AST::FTypeSpecifier ** OutSpecifier)
```

AST · строки 280–531

```
282 Если (!Token)
284   Возвращает ParseResultError()
287 Объявляет — bool bMatched = false;
288 Объявляет — const TCHAR* InnerType = nullptr;
289 Выбор ветви — switch (Token->Token)
291   Ветка EHlslToken::Void
292     Если (TypeFlags & ETF_VOID)
294       Записывает в bMatched значение true
296     Выходит из ближайшего цикла или switch — break;
298   Ветка EHlslToken::Bool
299   Ветка EHlslToken::Bool1
300   Ветка EHlslToken::Bool2
301   Ветка EHlslToken::Bool3
302   Ветка EHlslToken::Bool4
303   Ветка EHlslToken::Bool1x1
304   Ветка EHlslToken::Bool1x2
305   Ветка EHlslToken::Bool1x3
306   Ветка EHlslToken::Bool1x4
307   Ветка EHlslToken::Bool2x1
308   Ветка EHlslToken::Bool2x2
309   Ветка EHlslToken::Bool2x3
310   Ветка EHlslToken::Bool2x4
311   Ветка EHlslToken::Bool3x1
312   Ветка EHlslToken::Bool3x2
313   Ветка EHlslToken::Bool3x3
314   Ветка EHlslToken::Bool3x4
315   Ветка EHlslToken::Bool4x1
316   Ветка EHlslToken::Bool4x2
317   Ветка EHlslToken::Bool4x3
318   Ветка EHlslToken::Bool4x4
320   Ветка EHlslToken::Int
321   Ветка EHlslToken::Int1
322   Ветка EHlslToken::Int2
323   Ветка EHlslToken::Int3
324   Ветка EHlslToken::Int4
325   Ветка EHlslToken::Int1x1
326   Ветка EHlslToken::Int1x2
327   Ветка EHlslToken::Int1x3
328   Ветка EHlslToken::Int1x4
329   Ветка EHlslToken::Int2x1
330   Ветка EHlslToken::Int2x2
331   Ветка EHlslToken::Int2x3
332   Ветка EHlslToken::Int2x4
333   Ветка EHlslToken::Int3x1
334   Ветка EHlslToken::Int3x2
335   Ветка EHlslToken::Int3x3
336   Ветка EHlslToken::Int3x4
337   Ветка EHlslToken::Int4x1
338   Ветка EHlslToken::Int4x2
339   Ветка EHlslToken::Int4x3
340   Ветка EHlslToken::Int4x4
342   Ветка EHlslToken::Uint
343   Ветка EHlslToken::Uint1
344   Ветка EHlslToken::Uint2
345   Ветка EHlslToken::Uint3
346   Ветка EHlslToken::Uint4
347   Ветка EHlslToken::Uint1x1
348   Ветка EHlslToken::Uint1x2
349   Ветка EHlslToken::Uint1x3
350   Ветка EHlslToken::Uint1x4
351   Ветка EHlslToken::Uint2x1
352   Ветка EHlslToken::Uint2x2
353   Ветка EHlslToken::Uint2x3
354   Ветка EHlslToken::Uint2x4
355   Ветка EHlslToken::Uint3x1
356   Ветка EHlslToken::Uint3x2
357   Ветка EHlslToken::Uint3x3
358   Ветка EHlslToken::Uint3x4
359   Ветка EHlslToken::Uint4x1
360   Ветка EHlslToken::Uint4x2
361   Ветка EHlslToken::Uint4x3
362   Ветка EHlslToken::Uint4x4
364   Ветка EHlslToken::Uint64_t
365   Ветка EHlslToken::Uint64_t1
366   Ветка EHlslToken::Uint64_t2
367   Ветка EHlslToken::Uint64_t3
368   Ветка EHlslToken::Uint64_t4
369   Ветка EHlslToken::Uint64_t1x1
370   Ветка EHlslToken::Uint64_t1x2
371   Ветка EHlslToken::Uint64_t1x3
372   Ветка EHlslToken::Uint64_t1x4
373   Ветка EHlslToken::Uint64_t2x1
374   Ветка EHlslToken::Uint64_t2x2
375   Ветка EHlslToken::Uint64_t2x3
376   Ветка EHlslToken::Uint64_t2x4
377   Ветка EHlslToken::Uint64_t3x1
378   Ветка EHlslToken::Uint64_t3x2
379   Ветка EHlslToken::Uint64_t3x3
380   Ветка EHlslToken::Uint64_t3x4
381   Ветка EHlslToken::Uint64_t4x1
382   Ветка EHlslToken::Uint64_t4x2
383   Ветка EHlslToken::Uint64_t4x3
384   Ветка EHlslToken::Uint64_t4x4
386   Ветка EHlslToken::Half
387   Ветка EHlslToken::Half1
388   Ветка EHlslToken::Half2
389   Ветка EHlslToken::Half3
390   Ветка EHlslToken::Half4
391   Ветка EHlslToken::Half1x1
392   Ветка EHlslToken::Half1x2
393   Ветка EHlslToken::Half1x3
394   Ветка EHlslToken::Half1x4
395   Ветка EHlslToken::Half2x1
396   Ветка EHlslToken::Half2x2
397   Ветка EHlslToken::Half2x3
398   Ветка EHlslToken::Half2x4
399   Ветка EHlslToken::Half3x1
400   Ветка EHlslToken::Half3x2
401   Ветка EHlslToken::Half3x3
402   Ветка EHlslToken::Half3x4
403   Ветка EHlslToken::Half4x1
404   Ветка EHlslToken::Half4x2
405   Ветка EHlslToken::Half4x3
406   Ветка EHlslToken::Half4x4
408   Ветка EHlslToken::Min16Float
409   Ветка EHlslToken::Min16Float1
410   Ветка EHlslToken::Min16Float2
411   Ветка EHlslToken::Min16Float3
412   Ветка EHlslToken::Min16Float4
413   Ветка EHlslToken::Min16Float1x1
414   Ветка EHlslToken::Min16Float1x2
415   Ветка EHlslToken::Min16Float1x3
416   Ветка EHlslToken::Min16Float1x4
417   Ветка EHlslToken::Min16Float2x1
418   Ветка EHlslToken::Min16Float2x2
419   Ветка EHlslToken::Min16Float2x3
420   Ветка EHlslToken::Min16Float2x4
421   Ветка EHlslToken::Min16Float3x1
422   Ветка EHlslToken::Min16Float3x2
423   Ветка EHlslToken::Min16Float3x3
424   Ветка EHlslToken::Min16Float3x4
425   Ветка EHlslToken::Min16Float4x1
426   Ветка EHlslToken::Min16Float4x2
427   Ветка EHlslToken::Min16Float4x3
428   Ветка EHlslToken::Min16Float4x4
430   Ветка EHlslToken::Float
431   Ветка EHlslToken::Float1
432   Ветка EHlslToken::Float2
433   Ветка EHlslToken::Float3
434   Ветка EHlslToken::Float4
435   Ветка EHlslToken::Float1x1
436   Ветка EHlslToken::Float1x2
437   Ветка EHlslToken::Float1x3
438   Ветка EHlslToken::Float1x4
439   Ветка EHlslToken::Float2x1
440   Ветка EHlslToken::Float2x2
441   Ветка EHlslToken::Float2x3
442   Ветка EHlslToken::Float2x4
443   Ветка EHlslToken::Float3x1
444   Ветка EHlslToken::Float3x2
445   Ветка EHlslToken::Float3x3
446   Ветка EHlslToken::Float3x4
447   Ветка EHlslToken::Float4x1
448   Ветка EHlslToken::Float4x2
449   Ветка EHlslToken::Float4x3
450   Ветка EHlslToken::Float4x4
451     Если (TypeFlags & ETF_BUILTIN_NUMERIC)
453       Записывает в bMatched значение true
455     Выходит из ближайшего цикла или switch — break;
457   Ветка EHlslToken::Texture
458   Ветка EHlslToken::Texture1D
459   Ветка EHlslToken::Texture1DArray
460   Ветка EHlslToken::Texture2D
461   Ветка EHlslToken::Texture2DArray
462   Ветка EHlslToken::Texture2DMS
463   Ветка EHlslToken::Texture2DMSArray
464   Ветка EHlslToken::Texture3D
465   Ветка EHlslToken::TextureCube
466   Ветка EHlslToken::TextureCubeArray
468   Ветка EHlslToken::Buffer
469   Ветка EHlslToken::AppendStructuredBuffer
470   Ветка EHlslToken::ConsumeStructuredBuffer
471   Ветка EHlslToken::RWBuffer
472   Ветка EHlslToken::RWStructuredBuffer
473   Ветка EHlslToken::RWTexture1D
474   Ветка EHlslToken::RWTexture1DArray
475   Ветка EHlslToken::RWTexture2D
476   Ветка EHlslToken::RWTexture2DArray
477   Ветка EHlslToken::RasterizerOrderedTexture2D
478   Ветка EHlslToken::RWTexture3D
479   Ветка EHlslToken::ConstantBuffer
480   Ветка EHlslToken::StructuredBuffer
481     Если (TypeFlags & ETF_SAMPLER_TEXTURE_BUFFER)
483       Записывает в bMatched значение true
484       Записывает в InnerType значение TEXT("float4")
486     Выходит из ближайшего цикла или switch — break;
488   Ветка EHlslToken::RaytracingAccelerationStructure
489     Если (TypeFlags & ETF_SAMPLER_TEXTURE_BUFFER)
491       Записывает в bMatched значение true
493     Выходит из ближайшего цикла или switch — break;
495   Ветка EHlslToken::Sampler
496   Ветка EHlslToken::Sampler1D
497   Ветка EHlslToken::Sampler2D
498   Ветка EHlslToken::Sampler3D
499   Ветка EHlslToken::SamplerCube
500   Ветка EHlslToken::SamplerState
501   Ветка EHlslToken::SamplerComparisonState
502   Ветка EHlslToken::ByteAddressBuffer
503   Ветка EHlslToken::RWByteAddressBuffer
504     Если (TypeFlags & ETF_SAMPLER_TEXTURE_BUFFER)
506       Записывает в bMatched значение true
508     Выходит из ближайшего цикла или switch — break;
511 Если (bMatched)
514   Объявляет — TStringBuilder<64> TypeName;
515   Обновляет TypeName операцией += с (ExtraQualifierFlags & EEQ_SNORM) == EEQ_SNORM ? TEXTVIEW("snorm ") : ((ExtraQualifierFlags & EEQ_UNORM) == EEQ_UNORM ? TEXTVIEW("unorm ") : TEXTVIEW(""))
520   Обновляет TypeName операцией += с Token->String
522   Объявляет — auto* Type = new(Allocator) AST::FTypeSpecifier(Allocator, Token->SourceInfo);
523   Записывает в Type->TypeName значение Allocator->Strdup(TypeName.ToView())
524   Записывает в Type->InnerType значение InnerType
525   Записывает в Type->bPrecise значение (ExtraQualifierFlags & EEQ_PRECISE) == EEQ_PRECISE
526   Записывает в *OutSpecifier значение Type
527   Возвращает EParseResult::Matched
530 Возвращает EParseResult::NotMatched
```

<a id="sym-947816"></a>

## CrossCompiler::ParseGeneralTypeFromToken

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 533 · function

```
EParseResult CrossCompiler::ParseGeneralTypeFromToken(const FHlslToken * Token,int32 TypeFlags,int32 ExtraQualifierFlags,FSymbolScope * SymbolScope,FLinearAllocator * Allocator,AST::FTypeSpecifier ** OutSpecifier)
```

AST · строки 533–565

```
535 Если (Token)
537   Если (ParseGeneralTypeToken(Token, TypeFlags, ExtraQualifierFlags, Allocator, OutSpecifier) == EParseResult::Matched)
539     Возвращает EParseResult::Matched
542   Если (TypeFlags & ETF_USER_TYPES)
544     Вызывает check(SymbolScope)
545     Если (Token->Token == EHlslToken::Identifier)
547       Если (FSymbolScope::FindType(SymbolScope, Token->String))
549         Объявляет — auto* Type = new(Allocator) AST::FTypeSpecifier(Allocator, Token->SourceInfo);
550         Записывает в Type->TypeName значение Allocator->Strdup(Token->String)
551         Записывает в *OutSpecifier значение Type
552         Возвращает EParseResult::Matched
554       Иначе
554         Если (TypeFlags & ETF_ERROR_IF_NOT_USER_TYPE)
556           Возвращает ParseResultError()
561   Возвращает EParseResult::NotMatched
564 Возвращает ParseResultError()
```

<a id="sym-947817"></a>

## CrossCompiler::ParseGeneralType

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 567 · function

```
EParseResult CrossCompiler::ParseGeneralType(FHlslScanner & Scanner,int32 TypeFlags,FSymbolScope * SymbolScope,FLinearAllocator * Allocator,AST::FTypeSpecifier ** OutSpecifier)
```

AST · строки 567–668

```
569 Объявляет — auto* Token = Scanner.PeekToken();
573 Объявляет — auto* Token1 = Scanner.PeekToken(1);
574 Объявляет — auto* Token2 = Scanner.PeekToken(2);
575 Объявляет — TStringBuilder<256> TypeString;
576 Если (Token && Token->Token == EHlslToken::Identifier && Token1 && Token1->Token == EHlslToken::ColonColon && Token2 && Token2->Token == EHlslToken::Identifier && SymbolScope)
578   Объявляет — auto* Namespace = SymbolScope->GetGlobalScope();
579   Тело цикла — do
581     Записывает в Token значение Scanner.PeekToken()
582     Вызывает check(Scanner.MatchToken(EHlslToken::Identifier))
583     Объявляет — auto* OuterNamespace = Token;
584     Вызывает check(Scanner.MatchToken(EHlslToken::ColonColon))
585     Объявляет — auto* InnerOrType = Scanner.PeekToken();
586     Если (!InnerOrType)
588       Вызывает Scanner.SourceError(*FString::Printf(TEXT("Expecting identifier for type '%s'!"), InnerOrType ? *InnerOrType->String : TEXT("null")))
589       Возвращает ParseResultError()
592     Записывает в Namespace значение Namespace->FindNamespace(*OuterNamespace->String)
593     Если (!Namespace)
595       Вызывает Scanner.SourceError(*FString::Printf(TEXT("Unknown namespace '%s'!"), *TypeString))
596       Возвращает ParseResultError()
598     Обновляет TypeString операцией += с OuterNamespace->String
599     Обновляет TypeString операцией += с TEXT("::")
600     Объявляет — auto* Token3 = Scanner.PeekToken(1);
601     Если (Token3 && Token3->Token == EHlslToken::ColonColon)
603       Переходит к следующей итерации — continue;
605     Иначе
607       Если (InnerOrType && FChar::IsAlpha(InnerOrType->String[0]))
609         Вызывает Scanner.Advance()
610         Если (FSymbolScope::FindType(Namespace, InnerOrType->String, false))
612           Объявляет — auto* Type = new(Allocator) AST::FTypeSpecifier(Allocator, Token->SourceInfo);
613           Записывает в Type->TypeName значение Allocator->Strdup(TypeString.ToView())
614           Записывает в *OutSpecifier значение Type
615           Возвращает EParseResult::Matched
617         Иначе
619           Вызывает Scanner.SourceError(*FString::Printf(TEXT("Unknown type '%s'!"), *TypeString))
620           Возвращает ParseResultError()
623       Выходит из ближайшего цикла или switch — break;
579   Условие продолжения — (Token)
630 Объявляет — int32 ExtraQualifiers = 0;
631 Объявляет — bool bPrecise = false;
632 Если (Scanner.MatchToken(EHlslToken::Precise))
634   Записывает в Token значение Scanner.GetCurrentToken()
635   Обновляет ExtraQualifiers операцией |= с EEQ_PRECISE
638 Если ((TypeFlags & ETF_UNORM) == ETF_UNORM && Token && Token->String.Len() == 5)
640   Если (!FCString::Strcmp(*Token->String, TEXT("unorm")))
642     Обновляет ExtraQualifiers операцией |= с EEQ_UNORM
643     Вызывает Scanner.Advance()
644     Записывает в Token значение Scanner.GetCurrentToken()
646   Иначе
646     Если (!FCString::Strcmp(*Token->String, TEXT("snorm")))
648       Обновляет ExtraQualifiers операцией |= с EEQ_SNORM
649       Вызывает Scanner.Advance()
650       Записывает в Token значение Scanner.GetCurrentToken()
654 Объявляет — auto Result = ParseGeneralTypeFromToken(Token, TypeFlags, ExtraQualifiers, SymbolScope, Allocator, OutSpecifier);
655 Если (Result == EParseResult::Matched)
657   Вызывает Scanner.Advance()
658   Возвращает EParseResult::Matched
661 Если (Result == EParseResult::Error && (TypeFlags & ETF_ERROR_IF_NOT_USER_TYPE))
663   Вызывает Scanner.SourceError(*FString::Printf(TEXT("Unknown type '%s'!"), Token ? *Token->String : TEXT("<null>")))
664   Возвращает Result
667 Возвращает EParseResult::NotMatched
```

<a id="sym-947818"></a>

## CrossCompiler::ParseFullType

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 670 · function

```
EParseResult CrossCompiler::ParseFullType(FHlslScanner & Scanner,int32 TypeFlags,int32 TemplateTypeFlags,FSymbolScope * SymbolScope,FLinearAllocator * Allocator,AST::FFullySpecifiedType ** OutFullySpecifiedType)
```

AST · строки 670–716

```
672 Объявляет — AST::FTypeSpecifier* TypeSpecifier = nullptr;
673 Объявляет — EParseResult Result = ParseGeneralType(Scanner, TypeFlags, SymbolScope, Allocator, &TypeSpecifier);
674 Если (Result != EParseResult::Matched)
676   Возвращает Result
680 Объявляет — AST::FFullySpecifiedType* FullType = *OutFullySpecifiedType ? *OutFullySpecifiedType : new(Allocator) AST::FFullySpecifiedType(Allocator, TypeSpecifier->SourceInfo);
681 Записывает в FullType->Specifier значение TypeSpecifier
683 Если (Scanner.MatchToken(EHlslToken::Lower))
685   Объявляет — AST::FTypeSpecifier* ElementTypeSpecifier = nullptr;
686   Объявляет — EParseResult InnerResult = ParseGeneralType(Scanner, TemplateTypeFlags, SymbolScope, Allocator, &ElementTypeSpecifier);
687   Если (InnerResult != EParseResult::Matched)
689     Вызывает Scanner.SourceError(TEXT("Expected type!"))
690     Возвращает ParseResultError()
693   Записывает в FullType->Specifier->InnerType значение ElementTypeSpecifier->TypeName
695   Если (Scanner.MatchToken(EHlslToken::Comma))
697     Объявляет — auto* Integer = Scanner.GetCurrentToken();
698     Если (!Scanner.MatchIntegerLiteral())
700       Вызывает Scanner.SourceError(TEXT("Expected constant!"))
701       Возвращает ParseResultError()
703     Записывает в FullType->Specifier->TextureMSNumSamples значение FCString::Atoi(*Integer->String)
706   Если (!Scanner.MatchToken(EHlslToken::Greater))
708     Вызывает Scanner.SourceError(TEXT("Expected '>'!"))
709     Возвращает ParseResultError()
713 Записывает в *OutFullySpecifiedType значение FullType
715 Возвращает EParseResult::Matched
```

<a id="sym-947819"></a>

## CrossCompiler::MatchUnaryOperator

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 720 · function

```
EParseResult CrossCompiler::MatchUnaryOperator(FHlslScanner & Scanner,FSymbolScope * SymbolScope,FLinearAllocator * Allocator,AST::FExpression ** OuterExpression,AST::FExpression ** InnerExpression)
```

AST · строки 720–858

```
722 Объявляет — bool bFoundAny = false;
723 Объявляет — bool bTryAgain = true;
724 Объявляет — AST::FExpression*& PrevExpression = *InnerExpression;
725 Цикл с условием — while (Scanner.HasMoreTokens() && bTryAgain)
727   Объявляет — auto* Token = Scanner.GetCurrentToken();
728   Объявляет — AST::EOperators Operator = AST::EOperators::Plus;
730   Выбор ветви — switch (Token->Token)
732     Ветка EHlslToken::PlusPlus
733       Записывает в bFoundAny значение true
734       Вызывает Scanner.Advance()
735       Записывает в Operator значение AST::EOperators::PreInc
736       Выходит из ближайшего цикла или switch — break;
738     Ветка EHlslToken::MinusMinus
739       Записывает в bFoundAny значение true
740       Вызывает Scanner.Advance()
741       Записывает в Operator значение AST::EOperators::PreDec
742       Выходит из ближайшего цикла или switch — break;
744     Ветка EHlslToken::Plus
745       Вызывает Scanner.Advance()
746       Записывает в bFoundAny значение true
747       Записывает в Operator значение AST::EOperators::Plus
748       Выходит из ближайшего цикла или switch — break;
750     Ветка EHlslToken::Minus
751       Вызывает Scanner.Advance()
752       Записывает в bFoundAny значение true
753       Записывает в Operator значение AST::EOperators::Minus
754       Выходит из ближайшего цикла или switch — break;
756     Ветка EHlslToken::Not
757       Вызывает Scanner.Advance()
758       Записывает в bFoundAny значение true
759       Записывает в Operator значение AST::EOperators::LogicNot
760       Выходит из ближайшего цикла или switch — break;
762     Ветка EHlslToken::Neg
763       Вызывает Scanner.Advance()
764       Записывает в bFoundAny значение true
765       Записывает в Operator значение AST::EOperators::BitNeg
766       Выходит из ближайшего цикла или switch — break;
768     Ветка EHlslToken::LeftParenthesis
771       Объявляет — const auto* Peek1 = Scanner.PeekToken(1);
772       Объявляет — const auto* Peek2 = Scanner.PeekToken(2);
774       Объявляет — bool bFoundConst = false;
775       Объявляет — int32 PeekN = 0;
776       Объявляет — auto HandleUnaryToken = [&](EHlslToken TokenType) { if (Peek1->Token == TokenType) { ++PeekN; Peek1 = Scanner.PeekToken(1 + PeekN); Peek2 = Scanner.PeekToken(2 + PeekN); return true; } return false; };
790       Если (HandleUnaryToken(EHlslToken::Const))
792         Вызывает HandleUnaryToken(EHlslToken::Precise)
794       Иначе
794         Если (HandleUnaryToken(EHlslToken::Precise))
796           Вызывает HandleUnaryToken(EHlslToken::Const)
799       Объявляет — AST::FTypeSpecifier* TypeSpecifier = nullptr;
801       Если (Peek1 && ParseGeneralTypeFromToken(Peek1, ETF_BUILTIN_NUMERIC | ETF_USER_TYPES, 0, SymbolScope, Allocator, &TypeSpecifier) == EParseResult::Matched && Peek2 && Peek2->Token == EHlslToken::RightParenthesis)
803         Цикл — for (; PeekN > 0; --PeekN) //-V::654,621
805           Вызывает Scanner.Advance()
809         Вызывает Scanner.Advance()
810         Вызывает Scanner.Advance()
811         Вызывает Scanner.Advance()
812         Записывает в bFoundAny значение true
814         Объявляет — auto* Expression = new(Allocator) AST::FUnaryExpression(Allocator, AST::EOperators::TypeCast, nullptr, Token->SourceInfo);
815         Если (PrevExpression)
817           Записывает в PrevExpression->Expressions[0] значение Expression
820         Записывает в Expression->TypeSpecifier значение TypeSpecifier
822         Если (!*OuterExpression)
824           Записывает в *OuterExpression значение Expression
827         Записывает в PrevExpression значение Expression
828         Переходит к следующей итерации — continue;
830       Иначе
833         Возвращает bFoundAny ? EParseResult::Matched : EParseResult::NotMatched
836       Выходит из ближайшего цикла или switch — break;
838     Ветка default
839       Возвращает bFoundAny ? EParseResult::Matched : EParseResult::NotMatched
842   Объявляет — auto* Expression = new(Allocator) AST::FUnaryExpression(Allocator, Operator, nullptr, Token->SourceInfo);
843   Если (PrevExpression)
845     Записывает в PrevExpression->Expressions[0] значение Expression
848   Если (!*OuterExpression)
850     Записывает в *OuterExpression значение Expression
853   Записывает в PrevExpression значение Expression
857 Возвращает ParseResultError()
```

<a id="sym-947820"></a>

## CrossCompiler::MatchUnaryOperator::__anone4a3de940102

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 777 · function

```
CrossCompiler::MatchUnaryOperator::__anone4a3de940102(EHlslToken TokenType)
```

Лямбда AST · строки 777–786

```
776 Захват лямбды — [&]
778 Если (Peek1->Token == TokenType)
780   Операция — ++PeekN
781   Записывает в Peek1 значение Scanner.PeekToken(1 + PeekN)
782   Записывает в Peek2 значение Scanner.PeekToken(2 + PeekN)
783   Возвращает true
785 Возвращает false
```

<a id="sym-947821"></a>

## CrossCompiler::MatchSuffixOperator

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 860 · function

```
EParseResult CrossCompiler::MatchSuffixOperator(FHlslScanner & Scanner,FSymbolScope * SymbolScope,int32 ExpressionFlags,FLinearAllocator * Allocator,AST::FExpression ** InOutExpression,AST::FExpression ** OutTernaryExpression)
```

AST · строки 860–1086

```
862 Объявляет — bool bFoundAny = false;
863 Объявляет — bool bTryAgain = true;
864 Объявляет — AST::FExpression*& PrevExpression = *InOutExpression;
865 Цикл с условием — while (Scanner.HasMoreTokens() && bTryAgain)
867   Объявляет — auto* Token = Scanner.GetCurrentToken();
868   Объявляет — AST::EOperators Operator = AST::EOperators::Plus;
870   Выбор ветви — switch (Token->Token)
872     Ветка EHlslToken::LeftSquareBracket
874       Вызывает Scanner.Advance()
875       Объявляет — AST::FExpression* ArrayIndex = nullptr;
876       Объявляет — auto Result = ComputeExpr(Scanner, 1, /*Info,*/ SymbolScope, ExpressionFlags, Allocator, &ArrayIndex, nullptr);
877       Если (Result != EParseResult::Matched)
879         Вызывает Scanner.SourceError(TEXT("Expected expression!"))
880         Возвращает ParseResultError()
883       Если (!Scanner.MatchToken(EHlslToken::RightSquareBracket))
885         Вызывает Scanner.SourceError(TEXT("Expected ']'!"))
886         Возвращает ParseResultError()
889       Объявляет — auto* ArrayIndexExpression = new(Allocator) AST::FBinaryExpression(Allocator, AST::EOperators::ArrayIndex, PrevExpression, ArrayIndex, Token->SourceInfo);
890       Записывает в PrevExpression значение ArrayIndexExpression
891       Записывает в bFoundAny значение true
893       Выходит из ближайшего цикла или switch — break;
894     Ветка EHlslToken::Dot
896       Вызывает Scanner.Advance()
897       Объявляет — const auto* Identifier = Scanner.GetCurrentToken();
898       Если (!Scanner.MatchToken(EHlslToken::Identifier))
900         Вызывает Scanner.SourceError(TEXT("Expected identifier for member or swizzle!"))
901         Возвращает ParseResultError()
903       Объявляет — auto* FieldExpression = new(Allocator) AST::FUnaryExpression(Allocator, AST::EOperators::FieldSelection, PrevExpression, Token->SourceInfo);
904       Записывает в FieldExpression->Identifier значение AST::FIdentifier::New(Allocator, Identifier->String)
905       Записывает в PrevExpression значение FieldExpression
906       Записывает в bFoundAny значение true
908       Выходит из ближайшего цикла или switch — break;
909     Ветка EHlslToken::LeftParenthesis
911       Вызывает Scanner.Advance()
913       Если (PrevExpression->Identifier && PrevExpression->Identifier->ToString() == TEXT("sizeof"))
915         Объявляет — const FHlslToken* Token1 = Scanner.PeekToken();
917         Объявляет — AST::FTypeSpecifier* TypeSpecifier = nullptr;
918         Объявляет — auto* SizeOfExpression = new(Allocator) AST::FUnaryExpression(Allocator, AST::EOperators::SizeOf, PrevExpression, Token1->SourceInfo);
920         Если (ParseGeneralTypeFromToken(Token1, ETF_BUILTIN_NUMERIC, 0, SymbolScope, Allocator, &TypeSpecifier) == EParseResult::Matched)
922           Объявляет — AST::FTypeSpecifier* ElementTypeSpecifier = nullptr;
923           Объявляет — EParseResult InnerResult = ParseGeneralType(Scanner, ETF_BUILTIN_NUMERIC, SymbolScope, Allocator, &ElementTypeSpecifier);
924           Если (InnerResult != EParseResult::Matched)
926             Вызывает Scanner.SourceError(TEXT("Expected numeric type!"))
927             Возвращает ParseResultError()
930           Записывает в SizeOfExpression->Identifier значение AST::FIdentifier::New(Allocator, ElementTypeSpecifier->TypeName)
932         Иначе
934           Объявляет — AST::FExpression* ConditionExpression = nullptr;
935           Объявляет — auto Result = ParseExpression(Scanner, SymbolScope, 0, Allocator, &ConditionExpression);
936           Если (Result == EParseResult::Error)
938             Вызывает Scanner.SourceError(TEXT("Expected expression or declaration!\n"))
939             Возвращает ParseResultError()
942           Записывает в SizeOfExpression->Identifier значение AST::FIdentifier::New(Allocator, ConditionExpression->Identifier->ToString())
945         Если (!Scanner.MatchToken(EHlslToken::RightParenthesis))
947           Вызывает Scanner.SourceError(TEXT("Expected )"))
948           Возвращает ParseResultError()
951         Записывает в PrevExpression значение SizeOfExpression
952         Записывает в bFoundAny значение true
954       Иначе
957         Объявляет — auto* FunctionCall = new(Allocator) AST::FFunctionExpression(Allocator, Token->SourceInfo, PrevExpression);
958         Объявляет — auto Result = ParseExpressionList(EHlslToken::RightParenthesis, Scanner, SymbolScope, EHlslToken::Invalid, Allocator, FunctionCall);
959         Если (Result != EParseResult::Matched)
961           Вызывает Scanner.SourceError(TEXT("Expected ')'!"))
962           Возвращает ParseResultError()
965         Записывает в PrevExpression значение FunctionCall
967         Записывает в bFoundAny значение true
972       Выходит из ближайшего цикла или switch — break;
973     Ветка EHlslToken::PlusPlus
975       Вызывает Scanner.Advance()
976       Объявляет — auto* IncExpression = new(Allocator) AST::FUnaryExpression(Allocator, AST::EOperators::PostInc, PrevExpression, Token->SourceInfo);
977       Записывает в PrevExpression значение IncExpression
978       Записывает в bFoundAny значение true
980       Выходит из ближайшего цикла или switch — break;
981     Ветка EHlslToken::MinusMinus
983       Вызывает Scanner.Advance()
984       Объявляет — auto* DecExpression = new(Allocator) AST::FUnaryExpression(Allocator, AST::EOperators::PostDec, PrevExpression, Token->SourceInfo);
985       Записывает в PrevExpression значение DecExpression
986       Записывает в bFoundAny значение true
988       Выходит из ближайшего цикла или switch — break;
989     Ветка EHlslToken::Question
991       Вызывает Scanner.Advance()
992       Объявляет — AST::FExpression* Left = nullptr;
993       Если (ComputeExpr(Scanner, 0, /*Info,*/ SymbolScope, (ExpressionFlags | EEF_ALLOW_ASSIGNMENT), Allocator, &Left, nullptr) != EParseResult::Matched)
995         Вызывает Scanner.SourceError(TEXT("Expected expression!"))
996         Возвращает ParseResultError()
998       Если (!Scanner.MatchToken(EHlslToken::Colon))
1000         Вызывает Scanner.SourceError(TEXT("Expected ':'!"))
1001         Возвращает ParseResultError()
1003       Объявляет — AST::FExpression* Right = nullptr;
1004       Если (ComputeExpr(Scanner, 0, /*Info,*/ SymbolScope, (ExpressionFlags | EEF_ALLOW_ASSIGNMENT), Allocator, &Right, nullptr) != EParseResult::Matched)
1006         Вызывает Scanner.SourceError(TEXT("Expected expression!"))
1007         Возвращает ParseResultError()
1010       Объявляет — auto* Ternary = new(Allocator) AST::FExpression(Allocator, AST::EOperators::Conditional, nullptr, Left, Right, Token->SourceInfo);
1011       Записывает в *OutTernaryExpression значение Ternary
1012       Записывает в bFoundAny значение true
1013       Записывает в bTryAgain значение false
1015       Выходит из ближайшего цикла или switch — break;
1016     Ветка EHlslToken::Lower
1018       Если (SymbolScope && SymbolScope->ScopeType == FSymbolScope::EType::Statement)
1020         Объявляет — const FHlslToken* Token1 = Scanner.PeekToken(1);
1022         Объявляет — AST::FTypeSpecifier* TypeSpecifier = nullptr;
1023         Если (ParseGeneralTypeFromToken(Token1, ETF_BUILTIN_NUMERIC | ETF_USER_TYPES, 0, SymbolScope, Allocator, &TypeSpecifier) == EParseResult::Matched )
1025           Вызывает Scanner.Advance()
1027           Объявляет — AST::FExpressionList* ExpressionList = new(Allocator) AST::FExpressionList(Allocator, AST::FExpressionList::EType::Templated, Scanner.PeekToken()->SourceInfo);
1029           Цикл с условием — while (Scanner.HasMoreTokens())
1031             Объявляет — const auto* CurrentToken = Scanner.PeekToken();
1032             Если (CurrentToken->Token == EHlslToken::Greater)
1034               Вызывает Scanner.Advance()
1035               Записывает в bFoundAny значение true
1036               Выходит из ближайшего цикла или switch — break;
1039             Если (CurrentToken->Token == EHlslToken::Comma)
1041               Вызывает Scanner.Advance()
1043             Иначе
1045               Объявляет — AST::FTypeSpecifier* ElementTypeSpecifier = nullptr;
1046               Объявляет — EParseResult InnerResult = ParseGeneralType(Scanner, ETF_BUILTIN_NUMERIC | ETF_USER_TYPES, SymbolScope, Allocator, &ElementTypeSpecifier);
1047               Если (InnerResult != EParseResult::Matched)
1049                 Вызывает Scanner.SourceError(TEXT("Expected numeric or user type!"))
1050                 Возвращает ParseResultError()
1053               Объявляет — AST::FExpression* CurrentExpression = new(Allocator) AST::FExpression(Allocator, AST::EOperators::Identifier, CurrentToken->SourceInfo);
1054               Вызывает ExpressionList->Expressions.Add(CurrentExpression)
1058           Если (!bFoundAny)
1060             Вызывает Scanner.SourceError(TEXT("Expected >"))
1061             Возвращает ParseResultError()
1064           Записывает в PrevExpression значение ExpressionList
1066         Иначе
1068           Записывает в bTryAgain значение false
1071       Иначе
1073         Записывает в bTryAgain значение false
1077       Выходит из ближайшего цикла или switch — break;
1078     Ветка default
1079       Записывает в bTryAgain значение false
1080       Выходит из ближайшего цикла или switch — break;
1084 Записывает в *InOutExpression значение PrevExpression
1085 Возвращает bFoundAny ? EParseResult::Matched : EParseResult::NotMatched
```

<a id="sym-947822"></a>

## CrossCompiler::ComputeAtom

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 1088 · function

```
EParseResult CrossCompiler::ComputeAtom(FHlslScanner & Scanner,FSymbolScope * SymbolScope,int32 ExpressionFlags,FLinearAllocator * Allocator,AST::FExpression ** OutExpression,AST::FExpression ** OutTernaryExpression)
```

AST · строки 1088–1269

```
1090 Объявляет — AST::FExpression* InnerUnaryExpression = nullptr;
1091 Объявляет — auto UnaryResult = MatchUnaryOperator(Scanner, /*Info,*/ SymbolScope, Allocator, OutExpression, &InnerUnaryExpression);
1092 Объявляет — auto* Token = Scanner.GetCurrentToken();
1093 Если (!Token || UnaryResult == EParseResult::Error)
1095   Возвращает ParseResultError()
1098 Объявляет — auto ParseScopedIdentifier = [SymbolScope](FHlslScanner& Scanner, FLinearAllocator* Allocator, FString& Name, const FHlslToken* Token, const FHlslToken* Token1, const FHlslToken* Token2) { while (Token1 && Token1->Token == EHlslToken::ColonColon && Token2 && Token2->Token == EHlslToken::Identifier) { Name += Token1->String; Name += Token2->String; Scanner.Advance(); Scanner.Advance(); Token1 = Scanner.PeekToken(); Token2 = Scanner.PeekToken(1); } AST::FExpression* AtomExpression = new(Allocator) AST::FExpression(Allocator, AST::EOperators::Identifier, Token->SourceInfo); AtomExpression->Identifier = FindOrAddIdentifier(Allocator, SymbolScope, *Name); return AtomExpression; };
1115 Объявляет — AST::FExpression* AtomExpression = nullptr;
1116 Выбор ветви — switch (Token->Token)
1118   Ветка EHlslToken::Literal
1119     Вызывает Scanner.Advance()
1120     Записывает в AtomExpression значение new(Allocator) AST::FExpression(Allocator, AST::EOperators::Literal, Token->SourceInfo)
1121     Записывает в AtomExpression->Identifier значение AST::FIdentifier::New(Allocator, Token->String)
1122     Записывает в AtomExpression->LiteralType значение Token->LiteralType
1123     Выходит из ближайшего цикла или switch — break;
1125   Ветка EHlslToken::ColonColon
1127     Объявляет — const FHlslToken* Token1 = Scanner.PeekToken(1);
1128     Если (Token1 && Token1->Token == EHlslToken::Identifier)
1130       Объявляет — FString Name;
1131       Записывает в AtomExpression значение ParseScopedIdentifier(Scanner, Allocator, Name, Token, Token, Token1)
1133     Иначе
1135       Вызывает Scanner.SourceError(TEXT("Expected identifier after ::"))
1136       Возвращает ParseResultError()
1139     Выходит из ближайшего цикла или switch — break;
1141   Ветка EHlslToken::Identifier
1143     Объявляет — auto* Token1 = Scanner.PeekToken(1);
1144     Объявляет — auto* Token2 = Scanner.PeekToken(2);
1145     Если (Token1 && Token1->Token == EHlslToken::ColonColon && Token2 && Token2->Token == EHlslToken::Identifier)
1147       Объявляет — FString Name = Token->String;
1148       Вызывает Scanner.Advance()
1149       Записывает в AtomExpression значение ParseScopedIdentifier(Scanner, Allocator, Name, Token, Token1, Token2)
1151     Иначе
1153       Вызывает Scanner.Advance()
1154       Записывает в AtomExpression значение new(Allocator) AST::FExpression(Allocator, AST::EOperators::Identifier, Token->SourceInfo)
1155       Записывает в AtomExpression->Identifier значение FindOrAddIdentifier(Allocator, SymbolScope, Token->String)
1158     Выходит из ближайшего цикла или switch — break;
1160   Ветка EHlslToken::LeftParenthesis
1162     Вызывает Scanner.Advance()
1165     Если (ComputeExpr(Scanner, 1, /*Info,*/ SymbolScope, ExpressionFlags, Allocator, &AtomExpression, nullptr) != EParseResult::Matched)
1167       Вызывает Scanner.SourceError(TEXT("Expected expression!"))
1168       Возвращает ParseResultError()
1171     Если (Scanner.MatchToken(EHlslToken::Comma))
1173       Объявляет — AST::FExpression* FirstSequenceEntry = AtomExpression;
1174       Записывает в AtomExpression значение new(Allocator) AST::FExpressionList(Allocator, AST::FExpressionList::EType::Parenthesized, Token->SourceInfo)
1175       Вызывает AtomExpression->Expressions.Add(FirstSequenceEntry)
1177       Тело цикла — do
1179         Объявляет — AST::FExpression* NextExpression = nullptr;
1180         Если (ComputeExpr(Scanner, 1, /*Info,*/ SymbolScope, (ExpressionFlags), Allocator, &NextExpression, nullptr) != EParseResult::Matched)
1182           Вызывает Scanner.SourceError(TEXT("Expected expression!"))
1183           Возвращает ParseResultError()
1185         Вызывает AtomExpression->Expressions.Add(NextExpression)
1177       Условие продолжения — (Scanner.MatchToken(EHlslToken::Comma))
1190     Если (!Scanner.MatchToken(EHlslToken::RightParenthesis))
1192       Вызывает Scanner.SourceError(TEXT("Expected ')'!"))
1193       Возвращает ParseResultError()
1196     Выходит из ближайшего цикла или switch — break;
1198   Ветка default
1200     Объявляет — AST::FTypeSpecifier* TypeSpecifier = nullptr;
1203     Если (ParseGeneralType(Scanner, ETF_SAMPLER_TEXTURE_BUFFER, nullptr, Allocator, &TypeSpecifier) == EParseResult::Matched)
1206       Записывает в AtomExpression значение new(Allocator) AST::FExpression(Allocator, AST::EOperators::Identifier, TypeSpecifier->SourceInfo)
1207       Записывает в AtomExpression->Identifier значение AST::FIdentifier::New(Allocator, TypeSpecifier->TypeName)
1208       Выходит из ближайшего цикла или switch — break;
1211     Иначе
1211       Если (ParseGeneralType(Scanner, ETF_BUILTIN_NUMERIC, nullptr, Allocator, &TypeSpecifier) == EParseResult::Matched)
1213         Если (Scanner.MatchToken(EHlslToken::LeftParenthesis))
1215           Объявляет — auto* TypeExpression = new(Allocator) AST::FExpression(Allocator, AST::EOperators::Identifier, TypeSpecifier->SourceInfo);
1216           Записывает в TypeExpression->Identifier значение AST::FIdentifier::New(Allocator, TypeSpecifier->TypeName)
1217           Объявляет — auto* FunctionCall = new(Allocator) AST::FFunctionExpression(Allocator, Token->SourceInfo, TypeExpression);
1218           Объявляет — auto Result = ParseExpressionList(EHlslToken::RightParenthesis, Scanner, SymbolScope, EHlslToken::Invalid, Allocator, FunctionCall);
1219           Если (Result != EParseResult::Matched)
1221             Вызывает Scanner.SourceError(TEXT("Unexpected type in numeric constructor!"))
1222             Возвращает ParseResultError()
1225           Записывает в AtomExpression значение FunctionCall
1227         Иначе
1229           Вызывает Scanner.SourceError(TEXT("Unexpected type in declaration!"))
1230           Возвращает ParseResultError()
1232         Выходит из ближайшего цикла или switch — break;
1234       Иначе
1236         Если (UnaryResult == EParseResult::Matched)
1238           Вызывает Scanner.SourceError(TEXT("Expected expression!"))
1239           Возвращает ParseResultError()
1242         Возвращает EParseResult::NotMatched
1245     Выходит из ближайшего цикла или switch — break;
1248 Вызывает check(AtomExpression)
1249 Объявляет — auto SuffixResult = MatchSuffixOperator(Scanner, /*Info,*/ SymbolScope, ExpressionFlags, Allocator, &AtomExpression, OutTernaryExpression);
1251 Если (/*!Token || */SuffixResult == EParseResult::Error)
1253   Возвращает ParseResultError()
1257 Если (InnerUnaryExpression)
1259   Вызывает check(!InnerUnaryExpression->Expressions[0])
1260   Записывает в InnerUnaryExpression->Expressions[0] значение AtomExpression
1263 Если (!*OutExpression)
1265   Записывает в *OutExpression значение AtomExpression
1268 Возвращает EParseResult::Matched
```

<a id="sym-947823"></a>

## CrossCompiler::ComputeAtom::__anone4a3de940202

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 1099 · function

```
CrossCompiler::ComputeAtom::__anone4a3de940202(FHlslScanner& Scanner, FLinearAllocator* Allocator, FString& Name, const FHlslToken* Token, const FHlslToken* Token1, const FHlslToken* Token2)
```

Лямбда AST · строки 1099–1113

```
1098 Захват лямбды — [SymbolScope]
1100 Цикл с условием — while (Token1 && Token1->Token == EHlslToken::ColonColon && Token2 && Token2->Token == EHlslToken::Identifier)
1102   Обновляет Name операцией += с Token1->String
1103   Обновляет Name операцией += с Token2->String
1104   Вызывает Scanner.Advance()
1105   Вызывает Scanner.Advance()
1106   Записывает в Token1 значение Scanner.PeekToken()
1107   Записывает в Token2 значение Scanner.PeekToken(1)
1110 Объявляет — AST::FExpression* AtomExpression = new(Allocator) AST::FExpression(Allocator, AST::EOperators::Identifier, Token->SourceInfo);
1111 Записывает в AtomExpression->Identifier значение FindOrAddIdentifier(Allocator, SymbolScope, *Name)
1112 Возвращает AtomExpression
```

<a id="sym-947824"></a>

## CrossCompiler::GetPrecedence

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 1271 · function

```
int32 CrossCompiler::GetPrecedence(const FHlslToken * Token)
```

AST · строки 1271–1340

```
1273 Если (Token)
1275   Выбор ветви — switch (Token->Token)
1277     Ветка EHlslToken::Comma
1278       Возвращает 1
1280     Ветка EHlslToken::Equal
1281     Ветка EHlslToken::PlusEqual
1282     Ветка EHlslToken::MinusEqual
1283     Ветка EHlslToken::TimesEqual
1284     Ветка EHlslToken::DivEqual
1285     Ветка EHlslToken::ModEqual
1286     Ветка EHlslToken::GreaterGreaterEqual
1287     Ветка EHlslToken::LowerLowerEqual
1288     Ветка EHlslToken::AndEqual
1289     Ветка EHlslToken::OrEqual
1290     Ветка EHlslToken::XorEqual
1291       Возвращает 2
1293     Ветка EHlslToken::Question
1294       Возвращает 3
1296     Ветка EHlslToken::OrOr
1297       Возвращает 4
1299     Ветка EHlslToken::AndAnd
1300       Возвращает 5
1302     Ветка EHlslToken::Or
1303       Возвращает 6
1305     Ветка EHlslToken::Xor
1306       Возвращает 7
1308     Ветка EHlslToken::And
1309       Возвращает 8
1311     Ветка EHlslToken::EqualEqual
1312     Ветка EHlslToken::NotEqual
1313       Возвращает 9
1315     Ветка EHlslToken::Lower
1316     Ветка EHlslToken::Greater
1317     Ветка EHlslToken::LowerEqual
1318     Ветка EHlslToken::GreaterEqual
1319       Возвращает 10
1321     Ветка EHlslToken::LowerLower
1322     Ветка EHlslToken::GreaterGreater
1323       Возвращает 11
1325     Ветка EHlslToken::Plus
1326     Ветка EHlslToken::Minus
1327       Возвращает 12
1329     Ветка EHlslToken::Times
1330     Ветка EHlslToken::Div
1331     Ветка EHlslToken::Mod
1332       Возвращает 13
1334     Ветка default
1335       Выходит из ближайшего цикла или switch — break;
1339 Возвращает -1
```

<a id="sym-947825"></a>

## CrossCompiler::IsTernaryOperator

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 1342 · function

```
bool CrossCompiler::IsTernaryOperator(const FHlslToken * Token)
```

AST · строки 1342–1345

```
1344 Возвращает (Token && Token->Token == EHlslToken::Question)
```

<a id="sym-947826"></a>

## CrossCompiler::IsBinaryOperator

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 1347 · function

```
bool CrossCompiler::IsBinaryOperator(const FHlslToken * Token)
```

AST · строки 1347–1350

```
1349 Возвращает GetPrecedence(Token) > 0
```

<a id="sym-947827"></a>

## CrossCompiler::IsAssignmentOperator

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 1352 · function

```
bool CrossCompiler::IsAssignmentOperator(const FHlslToken * Token)
```

AST · строки 1352–1377

```
1354 Если (Token)
1356   Выбор ветви — switch (Token->Token)
1358     Ветка EHlslToken::Equal
1359     Ветка EHlslToken::PlusEqual
1360     Ветка EHlslToken::MinusEqual
1361     Ветка EHlslToken::TimesEqual
1362     Ветка EHlslToken::DivEqual
1363     Ветка EHlslToken::ModEqual
1364     Ветка EHlslToken::GreaterGreaterEqual
1365     Ветка EHlslToken::LowerLowerEqual
1366     Ветка EHlslToken::AndEqual
1367     Ветка EHlslToken::OrEqual
1368     Ветка EHlslToken::XorEqual
1369       Возвращает true
1371     Ветка default
1372       Выходит из ближайшего цикла или switch — break;
1376 Возвращает false
```

<a id="sym-947828"></a>

## CrossCompiler::IsSequenceOperator

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 1379 · function

```
bool CrossCompiler::IsSequenceOperator(const FHlslToken * Token)
```

AST · строки 1379–1386

```
1381 Если (Token)
1383   Возвращает (Token->Token == EHlslToken::Comma)
1385 Возвращает false
```

<a id="sym-947829"></a>

## CrossCompiler::IsRightAssociative

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 1388 · function

```
bool CrossCompiler::IsRightAssociative(const FHlslToken * Token)
```

Возвращает результат IsTernaryOperator с аргументами Token. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1388–1391

```
1390 Возвращает IsTernaryOperator(Token)
```

<a id="sym-947830"></a>

## CrossCompiler::ComputeExpr

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 1395 · function

```
EParseResult CrossCompiler::ComputeExpr(FHlslScanner & Scanner,int32 MinPrec,FSymbolScope * SymbolScope,int32 ExpressionFlags,FLinearAllocator * Allocator,AST::FExpression ** OutExpression,AST::FExpression ** OutTernaryExpression)
```

AST · строки 1395–1486

```
1397 Объявляет — const bool bAllowAssignment = ((ExpressionFlags & EEF_ALLOW_ASSIGNMENT) == EEF_ALLOW_ASSIGNMENT);
1399 Объявляет — auto OriginalToken = Scanner.GetCurrentTokenIndex();
1419 Объявляет — AST::FExpression* TernaryExpression = nullptr;
1420 Объявляет — auto Result = ComputeAtom(Scanner, /*Info,*/ SymbolScope, ExpressionFlags, Allocator, OutExpression, &TernaryExpression);
1421 Если (Result != EParseResult::Matched)
1423   Возвращает Result
1425 Вызывает check(*OutExpression)
1426 Тело цикла — do
1428   Объявляет — const FHlslToken* Token = Scanner.GetCurrentToken();
1429   Объявляет — const int32 Precedence = GetPrecedence(Token);
1430   Если (!Token || !IsBinaryOperator(Token) || Precedence < MinPrec || (!bAllowAssignment && IsAssignmentOperator(Token)) || IsSequenceOperator(Token) || (OutTernaryExpression && *OutTernaryExpression))
1432     Выходит из ближайшего цикла или switch — break;
1435   Вызывает Scanner.Advance()
1436   Объявляет — const int32 NextMinPrec = IsRightAssociative(Token) ? Precedence : Precedence + 1;
1437   Объявляет — AST::FExpression* RHSExpression = nullptr;
1438   Объявляет — AST::FExpression* RHSTernaryExpression = nullptr;
1439   Записывает в Result значение ComputeExpr(Scanner, NextMinPrec, /*Info,*/ SymbolScope, ExpressionFlags, Allocator, &RHSExpression, &RHSTernaryExpression)
1440   Если (Result == EParseResult::Error)
1442     Возвращает ParseResultError()
1444   Иначе
1444     Если (Result == EParseResult::NotMatched)
1446       Выходит из ближайшего цикла или switch — break;
1448   Вызывает check(RHSExpression)
1449   Объявляет — const AST::EOperators BinaryOperator = AST::TokenToASTOperator(Token->Token);
1450   Записывает в *OutExpression значение new(Allocator) AST::FBinaryExpression(Allocator, BinaryOperator, *OutExpression, RHSExpression, Token->SourceInfo)
1451   Если (RHSTernaryExpression)
1453     Вызывает check(!TernaryExpression)
1454     Записывает в TernaryExpression значение RHSTernaryExpression
1455     Выходит из ближайшего цикла или switch — break;
1426 Условие продолжения — (Scanner.HasMoreTokens())
1460 Если (OriginalToken == Scanner.GetCurrentTokenIndex())
1462   Возвращает EParseResult::NotMatched
1465 Если (TernaryExpression)
1467   Если (!OutTernaryExpression)
1469     Если (!TernaryExpression->Expressions[0])
1471       Записывает в TernaryExpression->Expressions[0] значение *OutExpression
1472       Записывает в *OutExpression значение TernaryExpression
1474     Иначе
1476       Вызывает check(0)
1479   Иначе
1481     Записывает в *OutTernaryExpression значение TernaryExpression
1485 Возвращает EParseResult::Matched
```

<a id="sym-947831"></a>

## CrossCompiler::ParseExpression

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 1488 · function

```
EParseResult CrossCompiler::ParseExpression(FHlslScanner & Scanner,FSymbolScope * SymbolScope,int32 ExpressionFlags,FLinearAllocator * Allocator,AST::FExpression ** OutExpression)
```

Возвращает результат ComputeExpr с аргументами Scanner, 0, /*Info,*/ SymbolScope, ExpressionFlags, Allocator, OutExpression, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1488–1492

```
1491 Возвращает ComputeExpr(Scanner, 0, /*Info,*/ SymbolScope, ExpressionFlags, Allocator, OutExpression, nullptr)
```

<a id="sym-947832"></a>

## CrossCompiler::ParseExpressionList2

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 1494 · function

```
EParseResult CrossCompiler::ParseExpressionList2(FHlslScanner & Scanner,FSymbolScope * SymbolScope,FLinearAllocator * Allocator,AST::FExpressionList::EType ExpressionType,AST::FExpression ** OutExpression)
```

AST · строки 1494–1555

```
1496 Вызывает check(OutExpression)
1497 Объявляет — auto* Token = Scanner.GetCurrentToken();
1498 Если (!Token)
1500   Вызывает Scanner.SourceError(TEXT("Invalid expression list\n"))
1501   Возвращает ParseResultError()
1503 Объявляет — AST::FExpressionList* ExpressionList = new(Allocator) AST::FExpressionList(Allocator, ExpressionType, Token->SourceInfo);
1504 Цикл с условием — while (Scanner.HasMoreTokens())
1506   Объявляет — auto* Peek = Scanner.PeekToken();
1507   Если ((ExpressionType == AST::FExpressionList::EType::Braced && Peek->Token == EHlslToken::RightBrace) || (ExpressionType == AST::FExpressionList::EType::Parenthesized && Peek->Token == EHlslToken::RightParenthesis))
1510     Записывает в *OutExpression значение ExpressionList
1511     Возвращает EParseResult::Matched
1514   Объявляет — AST::FExpression* Expression = nullptr;
1515   Если (Scanner.MatchToken(EHlslToken::LeftBrace))
1517     Объявляет — auto Result = ParseExpressionList2(Scanner, SymbolScope, Allocator, AST::FExpressionList::EType::Braced, &Expression);
1518     Если (Result != EParseResult::Matched)
1520       Вызывает Scanner.SourceError(TEXT("Invalid expression list\n"))
1521       Возвращает ParseResultError()
1524     Если (!Scanner.MatchToken(EHlslToken::RightBrace))
1526       Вызывает Scanner.SourceError(TEXT("Invalid expression list; '}' expected\n"))
1527       Возвращает ParseResultError()
1530   Иначе
1532     Объявляет — auto Result = ParseExpression(Scanner, SymbolScope, EEF_ALLOW_ASSIGNMENT, Allocator, &Expression);
1533     Если (Result == EParseResult::Error)
1535       Вызывает Scanner.SourceError(TEXT("Invalid expression list\n"))
1536       Возвращает ParseResultError()
1538     Иначе
1538       Если (Result == EParseResult::NotMatched)
1540         Вызывает Scanner.SourceError(TEXT("Expected expression\n"))
1541         Возвращает ParseResultError()
1545   Вызывает ExpressionList->Expressions.Add(Expression)
1547   Если (!Scanner.MatchToken(EHlslToken::Comma))
1549     Записывает в *OutExpression значение ExpressionList
1550     Возвращает EParseResult::Matched
1554 Возвращает EParseResult::NotMatched
```

<a id="sym-947833"></a>

## CrossCompiler::ParseExpressionList

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 1557 · function

```
EParseResult CrossCompiler::ParseExpressionList(EHlslToken EndListToken,FHlslScanner & Scanner,FSymbolScope * SymbolScope,EHlslToken NewStartListToken,FLinearAllocator * Allocator,AST::FExpression * OutExpression)
```

AST · строки 1557–1615

```
1559 Вызывает check(OutExpression)
1560 Цикл с условием — while (Scanner.HasMoreTokens())
1562   Объявляет — const auto* Token = Scanner.PeekToken();
1563   Если (Token->Token == EndListToken)
1565     Вызывает Scanner.Advance()
1566     Возвращает EParseResult::Matched
1568   Иначе
1568     Если (NewStartListToken != EHlslToken::Invalid && Token->Token == NewStartListToken)
1570       Вызывает Scanner.Advance()
1571       Вызывает checkNoEntry()
1583     Иначе
1585       Объявляет — AST::FExpression* Expression = nullptr;
1586       Объявляет — auto Result = ParseExpression(Scanner, SymbolScope, EEF_ALLOW_ASSIGNMENT, Allocator, &Expression);
1587       Если (Result == EParseResult::Error)
1589         Вызывает Scanner.SourceError(TEXT("Invalid expression list\n"))
1590         Возвращает ParseResultError()
1592       Иначе
1592         Если (Result == EParseResult::NotMatched)
1594           Вызывает Scanner.SourceError(TEXT("Expected expression\n"))
1595           Возвращает ParseResultError()
1598       Вызывает OutExpression->Expressions.Add(Expression)
1601   Если (Scanner.MatchToken(EHlslToken::Comma))
1603     Переходит к следующей итерации — continue;
1605   Иначе
1605     Если (Scanner.MatchToken(EndListToken))
1607       Возвращает EParseResult::Matched
1610   Вызывает Scanner.SourceError(TEXT("Expected ','\n"))
1611   Выходит из ближайшего цикла или switch — break;
1614 Возвращает ParseResultError()
```

<a id="sym-947834"></a>

## CrossCompiler::ParseResultError

Source/Developer/HlslParser/Private/HlslExpressionParser.inl, строка 1617 · function

```
EParseResult CrossCompiler::ParseResultError()
```

AST · строки 1617–1621

```
1620 Возвращает EParseResult::Error
```

<a id="sym-947835"></a>

## CrossCompiler::IsSpaceOrTab

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 15 · function

```
bool CrossCompiler::IsSpaceOrTab(TCHAR Char)
```

AST · строки 15–18

```
17 Возвращает Char == ' ' || Char == '\t'
```

<a id="sym-947836"></a>

## CrossCompiler::IsEOL

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 20 · function

```
bool CrossCompiler::IsEOL(TCHAR Char)
```

AST · строки 20–23

```
22 Возвращает Char == '\r' || Char == '\n'
```

<a id="sym-947837"></a>

## CrossCompiler::IsSpaceOrTabOrEOL

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 25 · function

```
bool CrossCompiler::IsSpaceOrTabOrEOL(TCHAR Char)
```

AST · строки 25–28

```
27 Возвращает IsEOL(Char) || IsSpaceOrTab(Char)
```

<a id="sym-947838"></a>

## CrossCompiler::IsAlpha

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 30 · function

```
bool CrossCompiler::IsAlpha(TCHAR Char)
```

AST · строки 30–33

```
32 Возвращает (Char >= 'a' && Char <= 'z') || (Char >= 'A' && Char <= 'Z')
```

<a id="sym-947839"></a>

## CrossCompiler::IsDigit

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 35 · function

```
bool CrossCompiler::IsDigit(TCHAR Char)
```

AST · строки 35–38

```
37 Возвращает Char >= '0' && Char <= '9'
```

<a id="sym-947840"></a>

## CrossCompiler::IsHexDigit

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 40 · function

```
bool CrossCompiler::IsHexDigit(TCHAR Char)
```

AST · строки 40–43

```
42 Возвращает IsDigit(Char) || (Char >= 'a' && Char <= 'f') || (Char >= 'A' && Char <= 'F')
```

<a id="sym-947841"></a>

## CrossCompiler::IsAlphaOrDigit

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 45 · function

```
bool CrossCompiler::IsAlphaOrDigit(TCHAR Char)
```

AST · строки 45–48

```
47 Возвращает IsAlpha(Char) || IsDigit(Char)
```

<a id="sym-947842"></a>

## CrossCompiler::FKeywordToken::FKeywordToken

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 55 · function

```
CrossCompiler::FKeywordToken::FKeywordToken()
```

AST · строки 55–55

```
55 Инициализирует — : Current(EHlslToken::Invalid), Map(nullptr)
55 Пустое тело функции.
```

<a id="sym-947843"></a>

## CrossCompiler::InsertToken

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 60 · function

```
void CrossCompiler::InsertToken(const TCHAR * String,EHlslToken Token)
```

AST · строки 60–80

```
62 Объявляет — TCharKeywordTokenMap* Map = &Keywords;
63 Цикл с условием — while (*String)
65   Объявляет — FKeywordToken& KT = Map->FindOrAdd(*String);
66   Операция — ++String
67   Если (!*String)
69     Записывает в KT.Current значение Token
70     Завершает вызов без значения
73   Если (!KT.Map)
75     Записывает в KT.Map значение new TCharKeywordTokenMap()
78   Записывает в Map значение (TCharKeywordTokenMap*)KT.Map
```

<a id="sym-947844"></a>

## CrossCompiler::MatchSymbolToken

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 82 · function

```
bool CrossCompiler::MatchSymbolToken(const TCHAR * InString,const TCHAR ** OutString,EHlslToken & OutToken,TStringBuilderBase<TCHAR> * OutTokenString,bool bGreedy)
```

AST · строки 82–153

```
84 Объявляет — const TCHAR* OriginalString = InString;
85 Объявляет — FKeywordToken* Found = Keywords.Find(*InString);
87 Если (OutString)
89   Записывает в *OutString значение OriginalString
92 Если (!Found)
94   Возвращает false
97 Тело цикла — do
99   Операция — ++InString
100   Если (Found->Map)
102     Объявляет — auto* Map = (TCharKeywordTokenMap*)Found->Map;
103     Объявляет — FKeywordToken* NewFound = Map->Find(*InString);
104     Если (!NewFound)
106       Если (Found->Current != EHlslToken::Invalid)
109         Если (!bGreedy || !*InString)
111           Записывает в OutToken значение Found->Current
112           Если (OutTokenString)
114             Вызывает OutTokenString->Reset()
115             Вызывает OutTokenString->Append(OriginalString, InString - OriginalString)
118           Если (OutString)
120             Записывает в *OutString значение InString
122           Возвращает true
126       Возвращает false
128     Записывает в Found значение NewFound
130   Иначе
130     Если (bGreedy && *InString)
132       Выходит из ближайшего цикла или switch — break;
134     Иначе
136       Записывает в OutToken значение Found->Current
137       Если (OutTokenString)
139         Вызывает OutTokenString->Reset()
140         Вызывает OutTokenString->Append(OriginalString, InString - OriginalString)
143       Если (OutString)
145         Записывает в *OutString значение InString
147       Возвращает true
97 Условие продолжения — (*InString)
152 Возвращает false
```

<a id="sym-947845"></a>

## CrossCompiler::Tokens::FStaticInitializer::FStaticInitializer

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 159 · function

```
CrossCompiler::Tokens::FStaticInitializer::FStaticInitializer()
```

AST · строки 159–469

```
162 Вызывает InsertToken(TEXT("+"), EHlslToken::Plus)
163 Вызывает InsertToken(TEXT("+="), EHlslToken::PlusEqual)
164 Вызывает InsertToken(TEXT("-"), EHlslToken::Minus)
165 Вызывает InsertToken(TEXT("-="), EHlslToken::MinusEqual)
166 Вызывает InsertToken(TEXT("*"), EHlslToken::Times)
167 Вызывает InsertToken(TEXT("*="), EHlslToken::TimesEqual)
168 Вызывает InsertToken(TEXT("/"), EHlslToken::Div)
169 Вызывает InsertToken(TEXT("/="), EHlslToken::DivEqual)
170 Вызывает InsertToken(TEXT("%"), EHlslToken::Mod)
171 Вызывает InsertToken(TEXT("%="), EHlslToken::ModEqual)
172 Вызывает InsertToken(TEXT("("), EHlslToken::LeftParenthesis)
173 Вызывает InsertToken(TEXT(")"), EHlslToken::RightParenthesis)
176 Вызывает InsertToken(TEXT("=="), EHlslToken::EqualEqual)
177 Вызывает InsertToken(TEXT("!="), EHlslToken::NotEqual)
178 Вызывает InsertToken(TEXT("<"), EHlslToken::Lower)
179 Вызывает InsertToken(TEXT("<="), EHlslToken::LowerEqual)
180 Вызывает InsertToken(TEXT(">"), EHlslToken::Greater)
181 Вызывает InsertToken(TEXT(">="), EHlslToken::GreaterEqual)
182 Вызывает InsertToken(TEXT("&&"), EHlslToken::AndAnd)
183 Вызывает InsertToken(TEXT("||"), EHlslToken::OrOr)
186 Вызывает InsertToken(TEXT("<<"), EHlslToken::LowerLower)
187 Вызывает InsertToken(TEXT("<<="), EHlslToken::LowerLowerEqual)
188 Вызывает InsertToken(TEXT(">>"), EHlslToken::GreaterGreater)
189 Вызывает InsertToken(TEXT(">>="), EHlslToken::GreaterGreaterEqual)
190 Вызывает InsertToken(TEXT("&"), EHlslToken::And)
191 Вызывает InsertToken(TEXT("&="), EHlslToken::AndEqual)
192 Вызывает InsertToken(TEXT("|"), EHlslToken::Or)
193 Вызывает InsertToken(TEXT("|="), EHlslToken::OrEqual)
194 Вызывает InsertToken(TEXT("^"), EHlslToken::Xor)
195 Вызывает InsertToken(TEXT("^="), EHlslToken::XorEqual)
196 Вызывает InsertToken(TEXT("!"), EHlslToken::Not)
197 Вызывает InsertToken(TEXT("~"), EHlslToken::Neg)
200 Вызывает InsertToken(TEXT("="), EHlslToken::Equal)
201 Вызывает InsertToken(TEXT("{"), EHlslToken::LeftBrace)
202 Вызывает InsertToken(TEXT("}"), EHlslToken::RightBrace)
203 Вызывает InsertToken(TEXT(";"), EHlslToken::Semicolon)
204 Вызывает InsertToken(TEXT("if"), EHlslToken::If)
205 Вызывает InsertToken(TEXT("else"), EHlslToken::Else)
206 Вызывает InsertToken(TEXT("for"), EHlslToken::For)
207 Вызывает InsertToken(TEXT("while"), EHlslToken::While)
208 Вызывает InsertToken(TEXT("do"), EHlslToken::Do)
209 Вызывает InsertToken(TEXT("return"), EHlslToken::Return)
210 Вызывает InsertToken(TEXT("switch"), EHlslToken::Switch)
211 Вызывает InsertToken(TEXT("case"), EHlslToken::Case)
212 Вызывает InsertToken(TEXT("break"), EHlslToken::Break)
213 Вызывает InsertToken(TEXT("default"), EHlslToken::Default)
214 Вызывает InsertToken(TEXT("continue"), EHlslToken::Continue)
215 Вызывает InsertToken(TEXT("goto"), EHlslToken::Goto)
218 Вызывает InsertToken(TEXT("++"), EHlslToken::PlusPlus)
219 Вызывает InsertToken(TEXT("--"), EHlslToken::MinusMinus)
222 Вызывает InsertToken(TEXT("void"), EHlslToken::Void)
223 Вызывает InsertToken(TEXT("const"), EHlslToken::Const)
224 Вызывает InsertToken(TEXT("precise"), EHlslToken::Precise)
226 Вызывает InsertToken(TEXT("bool"), EHlslToken::Bool)
227 Вызывает InsertToken(TEXT("bool1"), EHlslToken::Bool1)
228 Вызывает InsertToken(TEXT("bool2"), EHlslToken::Bool2)
229 Вызывает InsertToken(TEXT("bool3"), EHlslToken::Bool3)
230 Вызывает InsertToken(TEXT("bool4"), EHlslToken::Bool4)
231 Вызывает InsertToken(TEXT("bool1x1"), EHlslToken::Bool1x1)
232 Вызывает InsertToken(TEXT("bool2x1"), EHlslToken::Bool2x1)
233 Вызывает InsertToken(TEXT("bool3x1"), EHlslToken::Bool3x1)
234 Вызывает InsertToken(TEXT("bool4x1"), EHlslToken::Bool4x1)
235 Вызывает InsertToken(TEXT("bool1x2"), EHlslToken::Bool1x2)
236 Вызывает InsertToken(TEXT("bool2x2"), EHlslToken::Bool2x2)
237 Вызывает InsertToken(TEXT("bool3x2"), EHlslToken::Bool3x2)
238 Вызывает InsertToken(TEXT("bool4x2"), EHlslToken::Bool4x2)
239 Вызывает InsertToken(TEXT("bool1x3"), EHlslToken::Bool1x3)
240 Вызывает InsertToken(TEXT("bool2x3"), EHlslToken::Bool2x3)
241 Вызывает InsertToken(TEXT("bool3x3"), EHlslToken::Bool3x3)
242 Вызывает InsertToken(TEXT("bool4x3"), EHlslToken::Bool4x3)
243 Вызывает InsertToken(TEXT("bool1x4"), EHlslToken::Bool1x4)
244 Вызывает InsertToken(TEXT("bool2x4"), EHlslToken::Bool2x4)
245 Вызывает InsertToken(TEXT("bool3x4"), EHlslToken::Bool3x4)
246 Вызывает InsertToken(TEXT("bool4x4"), EHlslToken::Bool4x4)
248 Вызывает InsertToken(TEXT("int"), EHlslToken::Int)
249 Вызывает InsertToken(TEXT("int1"), EHlslToken::Int1)
250 Вызывает InsertToken(TEXT("int2"), EHlslToken::Int2)
251 Вызывает InsertToken(TEXT("int3"), EHlslToken::Int3)
252 Вызывает InsertToken(TEXT("int4"), EHlslToken::Int4)
253 Вызывает InsertToken(TEXT("int1x1"), EHlslToken::Int1x1)
254 Вызывает InsertToken(TEXT("int2x1"), EHlslToken::Int2x1)
255 Вызывает InsertToken(TEXT("int3x1"), EHlslToken::Int3x1)
256 Вызывает InsertToken(TEXT("int4x1"), EHlslToken::Int4x1)
257 Вызывает InsertToken(TEXT("int1x2"), EHlslToken::Int1x2)
258 Вызывает InsertToken(TEXT("int2x2"), EHlslToken::Int2x2)
259 Вызывает InsertToken(TEXT("int3x2"), EHlslToken::Int3x2)
260 Вызывает InsertToken(TEXT("int4x2"), EHlslToken::Int4x2)
261 Вызывает InsertToken(TEXT("int1x3"), EHlslToken::Int1x3)
262 Вызывает InsertToken(TEXT("int2x3"), EHlslToken::Int2x3)
263 Вызывает InsertToken(TEXT("int3x3"), EHlslToken::Int3x3)
264 Вызывает InsertToken(TEXT("int4x3"), EHlslToken::Int4x3)
265 Вызывает InsertToken(TEXT("int1x4"), EHlslToken::Int1x4)
266 Вызывает InsertToken(TEXT("int2x4"), EHlslToken::Int2x4)
267 Вызывает InsertToken(TEXT("int3x4"), EHlslToken::Int3x4)
268 Вызывает InsertToken(TEXT("int4x4"), EHlslToken::Int4x4)
270 Вызывает InsertToken(TEXT("uint"), EHlslToken::Uint)
271 Вызывает InsertToken(TEXT("uint1"), EHlslToken::Uint1)
272 Вызывает InsertToken(TEXT("uint2"), EHlslToken::Uint2)
273 Вызывает InsertToken(TEXT("uint3"), EHlslToken::Uint3)
274 Вызывает InsertToken(TEXT("uint4"), EHlslToken::Uint4)
275 Вызывает InsertToken(TEXT("uint1x1"), EHlslToken::Uint1x1)
276 Вызывает InsertToken(TEXT("uint2x1"), EHlslToken::Uint2x1)
277 Вызывает InsertToken(TEXT("uint3x1"), EHlslToken::Uint3x1)
278 Вызывает InsertToken(TEXT("uint4x1"), EHlslToken::Uint4x1)
279 Вызывает InsertToken(TEXT("uint1x2"), EHlslToken::Uint1x2)
280 Вызывает InsertToken(TEXT("uint2x2"), EHlslToken::Uint2x2)
281 Вызывает InsertToken(TEXT("uint3x2"), EHlslToken::Uint3x2)
282 Вызывает InsertToken(TEXT("uint4x2"), EHlslToken::Uint4x2)
283 Вызывает InsertToken(TEXT("uint1x3"), EHlslToken::Uint1x3)
284 Вызывает InsertToken(TEXT("uint2x3"), EHlslToken::Uint2x3)
285 Вызывает InsertToken(TEXT("uint3x3"), EHlslToken::Uint3x3)
286 Вызывает InsertToken(TEXT("uint4x3"), EHlslToken::Uint4x3)
287 Вызывает InsertToken(TEXT("uint1x4"), EHlslToken::Uint1x4)
288 Вызывает InsertToken(TEXT("uint2x4"), EHlslToken::Uint2x4)
289 Вызывает InsertToken(TEXT("uint3x4"), EHlslToken::Uint3x4)
290 Вызывает InsertToken(TEXT("uint4x4"), EHlslToken::Uint4x4)
292 Вызывает InsertToken(TEXT("uint64_t"), EHlslToken::Uint64_t)
293 Вызывает InsertToken(TEXT("uint64_t1"), EHlslToken::Uint64_t1)
294 Вызывает InsertToken(TEXT("uint64_t2"), EHlslToken::Uint64_t2)
295 Вызывает InsertToken(TEXT("uint64_t3"), EHlslToken::Uint64_t3)
296 Вызывает InsertToken(TEXT("uint64_t4"), EHlslToken::Uint64_t4)
297 Вызывает InsertToken(TEXT("uint64_t1x1"), EHlslToken::Uint64_t1x1)
298 Вызывает InsertToken(TEXT("uint64_t2x1"), EHlslToken::Uint64_t2x1)
299 Вызывает InsertToken(TEXT("uint64_t3x1"), EHlslToken::Uint64_t3x1)
300 Вызывает InsertToken(TEXT("uint64_t4x1"), EHlslToken::Uint64_t4x1)
301 Вызывает InsertToken(TEXT("uint64_t1x2"), EHlslToken::Uint64_t1x2)
302 Вызывает InsertToken(TEXT("uint64_t2x2"), EHlslToken::Uint64_t2x2)
303 Вызывает InsertToken(TEXT("uint64_t3x2"), EHlslToken::Uint64_t3x2)
304 Вызывает InsertToken(TEXT("uint64_t4x2"), EHlslToken::Uint64_t4x2)
305 Вызывает InsertToken(TEXT("uint64_t1x3"), EHlslToken::Uint64_t1x3)
306 Вызывает InsertToken(TEXT("uint64_t2x3"), EHlslToken::Uint64_t2x3)
307 Вызывает InsertToken(TEXT("uint64_t3x3"), EHlslToken::Uint64_t3x3)
308 Вызывает InsertToken(TEXT("uint64_t4x3"), EHlslToken::Uint64_t4x3)
309 Вызывает InsertToken(TEXT("uint64_t1x4"), EHlslToken::Uint64_t1x4)
310 Вызывает InsertToken(TEXT("uint64_t2x4"), EHlslToken::Uint64_t2x4)
311 Вызывает InsertToken(TEXT("uint64_t3x4"), EHlslToken::Uint64_t3x4)
312 Вызывает InsertToken(TEXT("uint64_t4x4"), EHlslToken::Uint64_t4x4)
314 Вызывает InsertToken(TEXT("ulong"), EHlslToken::Uint64_t)
315 Вызывает InsertToken(TEXT("ulong2"), EHlslToken::Uint64_t2)
316 Вызывает InsertToken(TEXT("ulong3"), EHlslToken::Uint64_t3)
317 Вызывает InsertToken(TEXT("ulong4"), EHlslToken::Uint64_t4)
319 Вызывает InsertToken(TEXT("half"), EHlslToken::Half)
320 Вызывает InsertToken(TEXT("half1"), EHlslToken::Half1)
321 Вызывает InsertToken(TEXT("half2"), EHlslToken::Half2)
322 Вызывает InsertToken(TEXT("half3"), EHlslToken::Half3)
323 Вызывает InsertToken(TEXT("half4"), EHlslToken::Half4)
324 Вызывает InsertToken(TEXT("half1x1"), EHlslToken::Half1x1)
325 Вызывает InsertToken(TEXT("half2x1"), EHlslToken::Half2x1)
326 Вызывает InsertToken(TEXT("half3x1"), EHlslToken::Half3x1)
327 Вызывает InsertToken(TEXT("half4x1"), EHlslToken::Half4x1)
328 Вызывает InsertToken(TEXT("half1x2"), EHlslToken::Half1x2)
329 Вызывает InsertToken(TEXT("half2x2"), EHlslToken::Half2x2)
330 Вызывает InsertToken(TEXT("half3x2"), EHlslToken::Half3x2)
331 Вызывает InsertToken(TEXT("half4x2"), EHlslToken::Half4x2)
332 Вызывает InsertToken(TEXT("half1x3"), EHlslToken::Half1x3)
333 Вызывает InsertToken(TEXT("half2x3"), EHlslToken::Half2x3)
334 Вызывает InsertToken(TEXT("half3x3"), EHlslToken::Half3x3)
335 Вызывает InsertToken(TEXT("half4x3"), EHlslToken::Half4x3)
336 Вызывает InsertToken(TEXT("half1x4"), EHlslToken::Half1x4)
337 Вызывает InsertToken(TEXT("half2x4"), EHlslToken::Half2x4)
338 Вызывает InsertToken(TEXT("half3x4"), EHlslToken::Half3x4)
339 Вызывает InsertToken(TEXT("half4x4"), EHlslToken::Half4x4)
341 Вызывает InsertToken(TEXT("min16float"), EHlslToken::Min16Float)
342 Вызывает InsertToken(TEXT("min16float1"), EHlslToken::Min16Float1)
343 Вызывает InsertToken(TEXT("min16float2"), EHlslToken::Min16Float2)
344 Вызывает InsertToken(TEXT("min16float3"), EHlslToken::Min16Float3)
345 Вызывает InsertToken(TEXT("min16float4"), EHlslToken::Min16Float4)
346 Вызывает InsertToken(TEXT("min16float1x1"), EHlslToken::Min16Float1x1)
347 Вызывает InsertToken(TEXT("min16float2x1"), EHlslToken::Min16Float2x1)
348 Вызывает InsertToken(TEXT("min16float3x1"), EHlslToken::Min16Float3x1)
349 Вызывает InsertToken(TEXT("min16float4x1"), EHlslToken::Min16Float4x1)
350 Вызывает InsertToken(TEXT("min16float1x2"), EHlslToken::Min16Float1x2)
351 Вызывает InsertToken(TEXT("min16float2x2"), EHlslToken::Min16Float2x2)
352 Вызывает InsertToken(TEXT("min16float3x2"), EHlslToken::Min16Float3x2)
353 Вызывает InsertToken(TEXT("min16float4x2"), EHlslToken::Min16Float4x2)
354 Вызывает InsertToken(TEXT("min16float1x3"), EHlslToken::Min16Float1x3)
355 Вызывает InsertToken(TEXT("min16float2x3"), EHlslToken::Min16Float2x3)
356 Вызывает InsertToken(TEXT("min16float3x3"), EHlslToken::Min16Float3x3)
357 Вызывает InsertToken(TEXT("min16float4x3"), EHlslToken::Min16Float4x3)
358 Вызывает InsertToken(TEXT("min16float1x4"), EHlslToken::Min16Float1x4)
359 Вызывает InsertToken(TEXT("min16float2x4"), EHlslToken::Min16Float2x4)
360 Вызывает InsertToken(TEXT("min16float3x4"), EHlslToken::Min16Float3x4)
361 Вызывает InsertToken(TEXT("min16float4x4"), EHlslToken::Min16Float4x4)
363 Вызывает InsertToken(TEXT("float"), EHlslToken::Float)
364 Вызывает InsertToken(TEXT("float1"), EHlslToken::Float1)
365 Вызывает InsertToken(TEXT("float2"), EHlslToken::Float2)
366 Вызывает InsertToken(TEXT("float3"), EHlslToken::Float3)
367 Вызывает InsertToken(TEXT("float4"), EHlslToken::Float4)
368 Вызывает InsertToken(TEXT("float1x1"), EHlslToken::Float1x1)
369 Вызывает InsertToken(TEXT("float2x1"), EHlslToken::Float2x1)
370 Вызывает InsertToken(TEXT("float3x1"), EHlslToken::Float3x1)
371 Вызывает InsertToken(TEXT("float4x1"), EHlslToken::Float4x1)
372 Вызывает InsertToken(TEXT("float1x2"), EHlslToken::Float1x2)
373 Вызывает InsertToken(TEXT("float2x2"), EHlslToken::Float2x2)
374 Вызывает InsertToken(TEXT("float3x2"), EHlslToken::Float3x2)
375 Вызывает InsertToken(TEXT("float4x2"), EHlslToken::Float4x2)
376 Вызывает InsertToken(TEXT("float1x3"), EHlslToken::Float1x3)
377 Вызывает InsertToken(TEXT("float2x3"), EHlslToken::Float2x3)
378 Вызывает InsertToken(TEXT("float3x3"), EHlslToken::Float3x3)
379 Вызывает InsertToken(TEXT("float4x3"), EHlslToken::Float4x3)
380 Вызывает InsertToken(TEXT("float1x4"), EHlslToken::Float1x4)
381 Вызывает InsertToken(TEXT("float2x4"), EHlslToken::Float2x4)
382 Вызывает InsertToken(TEXT("float3x4"), EHlslToken::Float3x4)
383 Вызывает InsertToken(TEXT("float4x4"), EHlslToken::Float4x4)
385 Вызывает InsertToken(TEXT("texture"), EHlslToken::Texture)
386 Вызывает InsertToken(TEXT("Texture1D"), EHlslToken::Texture1D)
387 Вызывает InsertToken(TEXT("Texture1DArray"), EHlslToken::Texture1DArray)
388 Вызывает InsertToken(TEXT("Texture1D_Array"), EHlslToken::Texture1DArray)
389 Вызывает InsertToken(TEXT("Texture2D"), EHlslToken::Texture2D)
390 Вызывает InsertToken(TEXT("Texture2DArray"), EHlslToken::Texture2DArray)
391 Вызывает InsertToken(TEXT("Texture2D_Array"), EHlslToken::Texture2DArray)
392 Вызывает InsertToken(TEXT("Texture2DMS"), EHlslToken::Texture2DMS)
393 Вызывает InsertToken(TEXT("MS_Texture2D"), EHlslToken::Texture2DMS)
394 Вызывает InsertToken(TEXT("Texture2DMSArray"), EHlslToken::Texture2DMSArray)
395 Вызывает InsertToken(TEXT("MS_Texture2D_Array"), EHlslToken::Texture2DMS)
396 Вызывает InsertToken(TEXT("Texture3D"), EHlslToken::Texture3D)
397 Вызывает InsertToken(TEXT("TextureCube"), EHlslToken::TextureCube)
398 Вызывает InsertToken(TEXT("TextureCubeArray"), EHlslToken::TextureCubeArray)
399 Вызывает InsertToken(TEXT("TextureCube_Array"), EHlslToken::TextureCubeArray)
401 Вызывает InsertToken(TEXT("sampler"), EHlslToken::Sampler)
402 Вызывает InsertToken(TEXT("sampler1D"), EHlslToken::Sampler1D)
403 Вызывает InsertToken(TEXT("sampler2D"), EHlslToken::Sampler2D)
404 Вызывает InsertToken(TEXT("sampler3D"), EHlslToken::Sampler3D)
405 Вызывает InsertToken(TEXT("samplerCUBE"), EHlslToken::SamplerCube)
406 Вызывает InsertToken(TEXT("SamplerState"), EHlslToken::SamplerState)
407 Вызывает InsertToken(TEXT("SamplerComparisonState"), EHlslToken::SamplerComparisonState)
409 Вызывает InsertToken(TEXT("Buffer"), EHlslToken::Buffer)
410 Вызывает InsertToken(TEXT("DataBuffer"), EHlslToken::Buffer)
411 Вызывает InsertToken(TEXT("AppendStructuredBuffer"), EHlslToken::AppendStructuredBuffer)
412 Вызывает InsertToken(TEXT("AppendRegularBuffer"), EHlslToken::AppendStructuredBuffer)
413 Вызывает InsertToken(TEXT("ByteAddressBuffer"), EHlslToken::ByteAddressBuffer)
414 Вызывает InsertToken(TEXT("ByteBuffer"), EHlslToken::ByteAddressBuffer)
415 Вызывает InsertToken(TEXT("ConsumeStructuredBuffer"), EHlslToken::ConsumeStructuredBuffer)
416 Вызывает InsertToken(TEXT("ConsumeRegularBuffer"), EHlslToken::ConsumeStructuredBuffer)
417 Вызывает InsertToken(TEXT("RWBuffer"), EHlslToken::RWBuffer)
418 Вызывает InsertToken(TEXT("RW_DataBuffer"), EHlslToken::RWBuffer)
419 Вызывает InsertToken(TEXT("RWByteAddressBuffer"), EHlslToken::RWByteAddressBuffer)
420 Вызывает InsertToken(TEXT("RW_ByteBuffer"), EHlslToken::RWByteAddressBuffer)
421 Вызывает InsertToken(TEXT("RWStructuredBuffer"), EHlslToken::RWStructuredBuffer)
422 Вызывает InsertToken(TEXT("RW_RegularBuffer"), EHlslToken::RWStructuredBuffer)
423 Вызывает InsertToken(TEXT("RWTexture1D"), EHlslToken::RWTexture1D)
424 Вызывает InsertToken(TEXT("RW_Texture1D"), EHlslToken::RWTexture1D)
425 Вызывает InsertToken(TEXT("RWTexture1DArray"), EHlslToken::RWTexture1DArray)
426 Вызывает InsertToken(TEXT("RW_Texture1D_Array"), EHlslToken::RWTexture1DArray)
427 Вызывает InsertToken(TEXT("RWTexture2D"), EHlslToken::RWTexture2D)
428 Вызывает InsertToken(TEXT("RW_Texture2D"), EHlslToken::RWTexture2D)
429 Вызывает InsertToken(TEXT("RWTexture2DArray"), EHlslToken::RWTexture2DArray)
430 Вызывает InsertToken(TEXT("RW_Texture2D_Array"), EHlslToken::RWTexture2DArray)
431 Вызывает InsertToken(TEXT("RasterizerOrderedTexture2D"), EHlslToken::RasterizerOrderedTexture2D)
432 Вызывает InsertToken(TEXT("RWTexture3D"), EHlslToken::RWTexture3D)
433 Вызывает InsertToken(TEXT("RW_Texture3D"), EHlslToken::RWTexture3D)
434 Вызывает InsertToken(TEXT("StructuredBuffer"), EHlslToken::StructuredBuffer)
435 Вызывает InsertToken(TEXT("RegularBuffer"), EHlslToken::StructuredBuffer)
436 Вызывает InsertToken(TEXT("ConstantBuffer"), EHlslToken::ConstantBuffer)
437 Вызывает InsertToken(TEXT("RaytracingAccelerationStructure"), EHlslToken::RaytracingAccelerationStructure)
440 Вызывает InsertToken(TEXT("in"), EHlslToken::In)
441 Вызывает InsertToken(TEXT("out"), EHlslToken::Out)
442 Вызывает InsertToken(TEXT("inout"), EHlslToken::InOut)
443 Вызывает InsertToken(TEXT("static"), EHlslToken::Static)
444 Вызывает InsertToken(TEXT("uniform"), EHlslToken::Uniform)
447 Вызывает InsertToken(TEXT("["), EHlslToken::LeftSquareBracket)
448 Вызывает InsertToken(TEXT("]"), EHlslToken::RightSquareBracket)
449 Вызывает InsertToken(TEXT("?"), EHlslToken::Question)
450 Вызывает InsertToken(TEXT("::"), EHlslToken::ColonColon)
451 Вызывает InsertToken(TEXT(":"), EHlslToken::Colon)
452 Вызывает InsertToken(TEXT(","), EHlslToken::Comma)
453 Вызывает InsertToken(TEXT("."), EHlslToken::Dot)
454 Вызывает InsertToken(TEXT("struct"), EHlslToken::Struct)
455 Вызывает InsertToken(TEXT("class"), EHlslToken::Struct)
456 Вызывает InsertToken(TEXT("cbuffer"), EHlslToken::CBuffer)
457 Вызывает InsertToken(TEXT("ConstantBuffer"), EHlslToken::ConstantBuffer)
458 Вызывает InsertToken(TEXT("groupshared"), EHlslToken::GroupShared)
459 Вызывает InsertToken(TEXT("row_major"), EHlslToken::RowMajor)
460 Вызывает InsertToken(TEXT("register"), EHlslToken::Register)
461 Вызывает InsertToken(TEXT("inline"), EHlslToken::Inline)
462 Вызывает InsertToken(TEXT("typedef"), EHlslToken::Typedef)
463 Вызывает InsertToken(TEXT("packoffset"), EHlslToken::PackOffset)
464 Вызывает InsertToken(TEXT("namespace"), EHlslToken::Namespace)
465 Вызывает InsertToken(TEXT("operator"), EHlslToken::Operator)
466 Вызывает InsertToken(TEXT("_Static_assert"), EHlslToken::StaticAssert)
467 Вызывает InsertToken(TEXT("static_assert"), EHlslToken::StaticAssert)
468 Вызывает InsertToken(TEXT("_Pragma"), EHlslToken::C99Pragma)
```

<a id="sym-947846"></a>

## CrossCompiler::FTokenizer::FTokenizer

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 481 · function

```
CrossCompiler::FTokenizer::FTokenizer(const FString & InString,const FString & InFilename=TEXT (""))
```

AST · строки 481–495

```
481 Инициализирует — : Filename(InFilename), Current(nullptr), End(nullptr), CurrentLineStart(nullptr), Line(0)
488 Если (InString.Len() > 0)
490   Записывает в Current значение *InString
491   Записывает в End значение *InString + InString.Len()
492   Записывает в Line значение 1
493   Записывает в CurrentLineStart значение Current
```

<a id="sym-947847"></a>

## CrossCompiler::FTokenizer::HasCharsAvailable

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 497 · function

```
bool CrossCompiler::FTokenizer::HasCharsAvailable() const
```

Результат определяет оператор < для левого операнда Current и правого операнда End.

AST · строки 497–500

```
499 Возвращает Current < End
```

<a id="sym-947848"></a>

## CrossCompiler::FTokenizer::SkipWhitespaceInLine

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 502 · function

```
void CrossCompiler::FTokenizer::SkipWhitespaceInLine()
```

AST · строки 502–514

```
504 Цикл с условием — while (HasCharsAvailable())
506   Объявляет — auto Char = Peek();
507   Если (!IsSpaceOrTab(Char))
509     Выходит из ближайшего цикла или switch — break;
512   Операция — ++Current
```

<a id="sym-947849"></a>

## CrossCompiler::FTokenizer::SkipWhitespaceAndEmptyLines

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 516 · function

```
void CrossCompiler::FTokenizer::SkipWhitespaceAndEmptyLines()
```

AST · строки 516–572

```
518 Цикл с условием — while (HasCharsAvailable())
520   Вызывает SkipWhitespaceInLine()
521   Объявляет — auto Char = Peek();
522   Если (IsEOL(Char))
524     Вызывает SkipToNextLine()
526   Иначе
528     Объявляет — auto NextChar = Peek(1);
529     Если (Char == '/' && NextChar == '/')
532       Обновляет Current операцией += с 2
533       Вызывает this->SkipToNextLine()
534       Переходит к следующей итерации — continue;
536     Иначе
536       Если (Char == '/' && NextChar == '*')
539         Обновляет Current операцией += с 2
540         Объявляет — bool bClosedComment = false;
541         Цикл с условием — while (HasCharsAvailable())
543           Если (Peek() == '*')
545             Если (Peek(1) == '/')
547               Записывает в bClosedComment значение true
548               Обновляет Current операцией += с 2
549               Выходит из ближайшего цикла или switch — break;
553           Иначе
553             Если (Peek() == '\n')
555               Вызывает SkipToNextLine()
558               Переходит к следующей итерации — continue;
561           Операция — ++Current
566       Иначе
568         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-947850"></a>

## CrossCompiler::FTokenizer::Peek

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 574 · function

```
TCHAR CrossCompiler::FTokenizer::Peek() const
```

AST · строки 574–582

```
576 Если (HasCharsAvailable())
578   Возвращает *Current
581 Возвращает 0
```

<a id="sym-947851"></a>

## CrossCompiler::FTokenizer::Peek

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 584 · function

```
TCHAR CrossCompiler::FTokenizer::Peek(int32 Delta) const
```

AST · строки 584–593

```
586 Вызывает check(Delta > 0)
587 Если (Current + Delta < End)
589   Возвращает Current[Delta]
592 Возвращает 0
```

<a id="sym-947852"></a>

## CrossCompiler::FTokenizer::SkipToNextLine

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 595 · function

```
void CrossCompiler::FTokenizer::SkipToNextLine()
```

AST · строки 595–614

```
597 Цикл с условием — while (HasCharsAvailable())
599   Объявляет — auto Char = Peek();
600   Операция — ++Current
601   Если (Char == '\r' && Peek() == '\n')
603     Операция — ++Current
604     Выходит из ближайшего цикла или switch — break;
606   Иначе
606     Если (Char == '\n')
608       Выходит из ближайшего цикла или switch — break;
612 Операция — ++Line
613 Записывает в CurrentLineStart значение Current
```

<a id="sym-947853"></a>

## CrossCompiler::FTokenizer::MatchString

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 616 · function

```
bool CrossCompiler::FTokenizer::MatchString(FStringView String)
```

AST · строки 616–619

```
618 Возвращает MatchString(String.GetData(), String.Len())
```

<a id="sym-947854"></a>

## CrossCompiler::FTokenizer::MatchString

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 621 · function

```
bool CrossCompiler::FTokenizer::MatchString(const TCHAR * Target,int32 TargetLen)
```

AST · строки 621–632

```
623 Если (Current + TargetLen <= End)
625   Если (FCString::Strncmp(Current, Target, TargetLen) == 0)
627     Обновляет Current операцией += с TargetLen
628     Возвращает true
631 Возвращает false
```

<a id="sym-947855"></a>

## CrossCompiler::FTokenizer::PeekDigit

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 634 · function

```
bool CrossCompiler::FTokenizer::PeekDigit() const
```

AST · строки 634–637

```
636 Возвращает IsDigit(Peek())
```

<a id="sym-947856"></a>

## CrossCompiler::FTokenizer::MatchAndSkipDigits

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 639 · function

```
bool CrossCompiler::FTokenizer::MatchAndSkipDigits()
```

AST · строки 639–648

```
641 Объявляет — auto* Original = Current;
642 Цикл с условием — while (PeekDigit())
644   Операция — ++Current
647 Возвращает Original != Current
```

<a id="sym-947857"></a>

## CrossCompiler::FTokenizer::Match

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 650 · function

```
bool CrossCompiler::FTokenizer::Match(TCHAR Char)
```

AST · строки 650–659

```
652 Если (Char == Peek())
654   Операция — ++Current
655   Возвращает true
658 Возвращает false
```

<a id="sym-947858"></a>

## CrossCompiler::FTokenizer::IsSwizzleDigit

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 661 · function

```
bool CrossCompiler::FTokenizer::IsSwizzleDigit(TCHAR Char)
```

AST · строки 661–678

```
663 Выбор ветви — switch (Char)
665   Ветка 'r'
666   Ветка 'g'
667   Ветка 'b'
668   Ветка 'a'
669   Ветка 'x'
670   Ветка 'y'
671   Ветка 'z'
672   Ветка 'w'
673     Возвращает true
675   Ветка default
676     Возвращает false
```

<a id="sym-947859"></a>

## CrossCompiler::FTokenizer::MatchLiteralFloat

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 680 · function

```
bool CrossCompiler::FTokenizer::MatchLiteralFloat(TStringBuilderBase<TCHAR> & OutLiteral,ELiteralType & OutType)
```

AST · строки 680–790

```
682 Объявляет — auto* Original = Current;
683 Объявляет — TCHAR Char = Peek();
684 Объявляет — ELiteralType Type = ELiteralType::Float;
692 Если (!IsDigit(Char) && Char != '.')
694   Возвращает false
697 Объявляет — bool bExpOptional = false;
700 Если (Char == '.' && IsSwizzleDigit(Peek(1)))
702   Переходит к метке — goto NotFloat;
705 Если (Match('.') && MatchAndSkipDigits())
707   Записывает в bExpOptional значение true
709 Иначе
709   Если (MatchAndSkipDigits())
712     Если (Peek() == '.' && IsSwizzleDigit(Peek(1)))
714       Переходит к метке — goto NotFloat;
717     Если (Match('.'))
720       Если (Match('#'))
722         Если (MatchString(MATCH_TARGET(TEXT("INF"))))
724           Переходит к метке — goto Done;
726         Иначе
728           Переходит к метке — goto NotFloat;
732       Записывает в bExpOptional значение true
733       Вызывает MatchAndSkipDigits()
735     Иначе
737       Если (IsValidFloatSuffix(Char))
739         Записывает в Type значение ELiteralType::FloatSuffix
740         Переходит к метке — goto Done;
743       Записывает в bExpOptional значение false
746   Иначе
748     Переходит к метке — goto NotFloat;
753 Объявляет — bool bExponentFound = false;
754 Если (Match('e') || Match('E'))
756   Записывает в Char значение Peek()
757   Если (Char == '+' || Char == '-')
759     Операция — ++Current
762   Если (MatchAndSkipDigits())
764     Записывает в bExponentFound значение true
768 Если (!bExponentFound && !bExpOptional)
770   Переходит к метке — goto NotFloat;
775 Записывает в Char значение Peek()
776 Если (IsValidFloatSuffix(Char))
778   Операция — ++Current
779   Записывает в Type значение ELiteralType::FloatSuffix
782 Операция — Done: OutLiteral.Append(Original, static_cast<int32>(Current - Original));
784 Записывает в OutType значение Type
785 Возвращает true
787 Операция — NotFloat: Current = Original;
789 Возвращает false
```

<a id="sym-947860"></a>

## CrossCompiler::FTokenizer::MatchQuotedString

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 792 · function

```
bool CrossCompiler::FTokenizer::MatchQuotedString(TStringBuilderBase<TCHAR> & OutString)
```

AST · строки 792–829

```
794 Если (!Match('"'))
796   Возвращает false
799 Записывает в OutString значение TEXT("")
800 Цикл с условием — while (Peek() != '"')
802   Объявляет — auto Char = Peek();
803   Обновляет OutString операцией += с Char
804   Если (Char == 0)
806     Возвращает false
808   Если (Char == '\\')
810     Операция — ++Current
811     Записывает в Char значение Peek()
812     Если (Char == 0)
814       Возвращает false
816     Обновляет OutString операцией += с Char
818   Операция — ++Current
821 Если (Match('"'))
823   Возвращает true
827 Вызывает check(0)
828 Возвращает false
```

<a id="sym-947861"></a>

## CrossCompiler::FTokenizer::MatchIdentifier

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 831 · function

```
bool CrossCompiler::FTokenizer::MatchIdentifier(TStringBuilderBase<TCHAR> & OutIdentifier)
```

AST · строки 831–859

```
833 Если (HasCharsAvailable())
835   Объявляет — auto Char = Peek();
836   Если (!IsAlpha(Char) && Char != '_')
838     Возвращает false
841   Операция — ++Current
842   Записывает в OutIdentifier значение TEXT("")
843   Обновляет OutIdentifier операцией += с Char
844   Тело цикла — do
846     Записывает в Char значение Peek()
847     Если (!IsAlphaOrDigit(Char) && Char != '_')
849       Выходит из ближайшего цикла или switch — break;
851     Обновляет OutIdentifier операцией += с Char
852     Операция — ++Current
844   Условие продолжения — (HasCharsAvailable())
855   Возвращает true
858 Возвращает false
```

<a id="sym-947862"></a>

## CrossCompiler::FTokenizer::MatchSymbol

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 861 · function

```
bool CrossCompiler::FTokenizer::MatchSymbol(EHlslToken & OutToken,TStringBuilderBase<TCHAR> & OutTokenString)
```

AST · строки 861–872

```
863 Если (HasCharsAvailable())
865   Если (MatchSymbolToken(Current, &Current, OutToken, &OutTokenString, false))
867     Возвращает true
871 Возвращает false
```

<a id="sym-947863"></a>

## CrossCompiler::FTokenizer::ProcessDirective

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 874 · prototype

```
void CrossCompiler::FTokenizer::ProcessDirective(FTokenizer & Tokenizer,FCompilerMessages & CompilerMessages,class FHlslScanner & Scanner)
```

[Разбор связанной реализации](symbols-0948.md#sym-947886)

<a id="sym-947864"></a>

## CrossCompiler::FTokenizer::ReadToEndOfLine

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 876 · function

```
void CrossCompiler::FTokenizer::ReadToEndOfLine(TStringBuilderBase<TCHAR> & OutString,bool bSkipToNextLine=true)
```

AST · строки 876–906

```
878 Объявляет — const TCHAR* Start = Current;
879 Объявляет — const TCHAR* EndOfLine = Current;
881 Цикл с условием — while (HasCharsAvailable())
883   Объявляет — auto Char = Peek();
884   Если (Char == '\r' && Peek() == '\n')
886     Выходит из ближайшего цикла или switch — break;
888   Иначе
888     Если (Char == '\n')
890       Выходит из ближайшего цикла или switch — break;
892     Иначе
894       Записывает в EndOfLine значение Current
895       Операция — ++Current
899 Если (bSkipToNextLine)
901   Вызывает SkipToNextLine()
904 Объявляет — int32 Count = (int32)(EndOfLine - Start) + 1;
905 Вызывает OutString.Append(Start, Count)
```

<a id="sym-947865"></a>

## CrossCompiler::FTokenizer::RuleDecimalInteger

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 908 · function

```
bool CrossCompiler::FTokenizer::RuleDecimalInteger(TStringBuilderBase<TCHAR> & OutValue)
```

AST · строки 908–932

```
911 Объявляет — auto Char = Peek();
912 Если (Char < '1' || Char > '9')
914   Возвращает false
916 Записывает в OutValue значение TEXT("")
917 Операция — ++Current
918 Обновляет OutValue операцией += с Char
920 Цикл с условием — while (HasCharsAvailable())
922   Записывает в Char значение Peek()
923   Если (!IsDigit(Char))
925     Выходит из ближайшего цикла или switch — break;
927   Операция — ++Current
928   Обновляет OutValue операцией += с Char
931 Возвращает true
```

<a id="sym-947866"></a>

## CrossCompiler::FTokenizer::RuleDecimalIntegerValue

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 934 · function

```
bool CrossCompiler::FTokenizer::RuleDecimalIntegerValue(uint32 & OutValue)
```

AST · строки 934–944

```
936 Объявляет — TStringBuilder<11> String;
937 Если (RuleDecimalInteger(String))
939   Записывает в OutValue значение (uint32)FCString::Atoi(*String)
940   Возвращает true
943 Возвращает false
```

<a id="sym-947867"></a>

## CrossCompiler::FTokenizer::RuleOctalInteger

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 946 · function

```
bool CrossCompiler::FTokenizer::RuleOctalInteger(TStringBuilderBase<TCHAR> & OutValue)
```

AST · строки 946–972

```
949 Объявляет — auto Char = Peek();
950 Если (Char != '0')
952   Возвращает false
955 Записывает в OutValue значение TEXT("0")
956 Операция — ++Current
957 Цикл с условием — while (HasCharsAvailable())
959   Записывает в Char значение Peek()
960   Если (Char >= '0' && Char <= '7')
962     Обновляет OutValue операцией += с Char
964   Иначе
966     Выходит из ближайшего цикла или switch — break;
968   Операция — ++Current
971 Возвращает true
```

<a id="sym-947868"></a>

## CrossCompiler::FTokenizer::RuleHexadecimalInteger

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 974 · function

```
bool CrossCompiler::FTokenizer::RuleHexadecimalInteger(TStringBuilderBase<TCHAR> & OutValue)
```

AST · строки 974–1004

```
977 Объявляет — auto Char = Peek();
978 Объявляет — auto Char1 = Peek(1);
979 Объявляет — auto Char2 = Peek(2);
980 Если (Char == '0' && (Char1 == 'x' || Char1 == 'X') && IsHexDigit(Char2))
982   Обновляет Current операцией += с 2
983   Записывает в OutValue значение TEXT("0")
984   Обновляет OutValue операцией += с Char1
985   Тело цикла — do
987     Записывает в Char значение Peek()
988     Если (IsDigit(Char) || (Char >= 'a' && Char <= 'f') || (Char >= 'A' && Char <= 'F'))
990       Обновляет OutValue операцией += с Char
992     Иначе
994       Выходит из ближайшего цикла или switch — break;
996     Операция — ++Current
985   Условие продолжения — (HasCharsAvailable())
1000   Возвращает true
1003 Возвращает false
```

<a id="sym-947869"></a>

## CrossCompiler::FTokenizer::IsValidIntegerSuffix

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 1006 · function

```
bool CrossCompiler::FTokenizer::IsValidIntegerSuffix(TCHAR Char)
```

AST · строки 1006–1020

```
1008 Выбор ветви — switch (Char)
1010   Ветка (TCHAR)'u'
1011   Ветка (TCHAR)'U'
1012   Ветка (TCHAR)'l'
1013   Ветка (TCHAR)'L'
1014     Возвращает true
1015   Ветка default
1016     Выходит из ближайшего цикла или switch — break;
1019 Возвращает false
```

<a id="sym-947870"></a>

## CrossCompiler::FTokenizer::IsValidFloatSuffix

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 1022 · function

```
bool CrossCompiler::FTokenizer::IsValidFloatSuffix(TCHAR Char)
```

AST · строки 1022–1034

```
1024 Выбор ветви — switch (Char)
1026   Ветка (TCHAR)'F'
1027   Ветка (TCHAR)'f'
1028     Возвращает true
1029   Ветка default
1030     Выходит из ближайшего цикла или switch — break;
1033 Возвращает false
```

<a id="sym-947871"></a>

## CrossCompiler::FTokenizer::MatchLiteral

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 1036 · function

```
bool CrossCompiler::FTokenizer::MatchLiteral(TStringBuilderBase<TCHAR> & OutValue,ELiteralType & OutLiteralType)
```

AST · строки 1036–1046

```
1038 Если (MatchLiteralFloat(OutValue, OutLiteralType))
1040   Возвращает true
1042 Иначе
1044   Возвращает MatchLiteralInteger(OutValue, OutLiteralType)
```

<a id="sym-947872"></a>

## CrossCompiler::FTokenizer::MatchLiteralInteger

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 1048 · function

```
bool CrossCompiler::FTokenizer::MatchLiteralInteger(TStringBuilderBase<TCHAR> & OutValue,ELiteralType & OutLiteralType)
```

AST · строки 1048–1104

```
1050 Если (RuleHexadecimalInteger(OutValue))
1052   Объявляет — auto Char = Peek();
1053   Если (IsValidIntegerSuffix(Char))
1055     Операция — ++Current
1056     Обновляет OutValue операцией += с Char
1057     Записывает в OutLiteralType значение ELiteralType::HexSuffix
1059   Иначе
1061     Записывает в OutLiteralType значение ELiteralType::Hex
1063   Возвращает true
1065 Иначе
1065   Если (RuleOctalInteger(OutValue))
1067     Если (OutValue.Len() == 1 && OutValue.LastChar() == (TCHAR)'0')
1069       Объявляет — auto Char = Peek();
1070       Если (IsValidIntegerSuffix(Char))
1072         Операция — ++Current
1073         Обновляет OutValue операцией += с Char
1074         Записывает в OutLiteralType значение ELiteralType::IntegerSuffix
1076       Иначе
1078         Записывает в OutLiteralType значение ELiteralType::Integer
1081     Иначе
1083       Записывает в OutLiteralType значение ELiteralType::Octal
1085     Возвращает true
1087   Иначе
1087     Если (RuleDecimalInteger(OutValue))
1089       Объявляет — auto Char = Peek();
1090       Если (IsValidIntegerSuffix(Char))
1092         Операция — ++Current
1093         Обновляет OutValue операцией += с Char
1094         Записывает в OutLiteralType значение ELiteralType::IntegerSuffix
1096       Иначе
1098         Записывает в OutLiteralType значение ELiteralType::Integer
1100       Возвращает true
1103 Возвращает false
```

<a id="sym-947873"></a>

## CrossCompiler::FHlslScanner::FHlslScanner

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 1107 · function

```
CrossCompiler::FHlslScanner::FHlslScanner(FCompilerMessages & InCompilerMessages)
```

AST · строки 1107–1111

```
1107 Инициализирует — : CompilerMessages(InCompilerMessages), CurrentToken(0)
1110 Пустое тело функции.
```

<a id="sym-947874"></a>

## CrossCompiler::FHlslScanner::~FHlslScanner

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 1113 · function

```
CrossCompiler::FHlslScanner::~FHlslScanner()
```

AST · строки 1113–1115

```
1114 Пустое тело функции.
```

<a id="sym-947875"></a>

## CrossCompiler::FHlslScanner::EmplaceToken

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 1117 · function

```
void CrossCompiler::FHlslScanner::EmplaceToken(FHlslToken && Token,const FTokenizer & Tokenizer)
```

AST · строки 1117–1123

```
1119 Объявляет — int32 TokenIndex = Tokens.Emplace(MoveTemp(Token));
1120 Записывает в Tokens[TokenIndex].SourceInfo.Filename значение &SourceFilenames.Last()
1121 Записывает в Tokens[TokenIndex].SourceInfo.Line значение Tokenizer.Line
1122 Записывает в Tokens[TokenIndex].SourceInfo.Column значение (int32)(Tokenizer.Current - Tokenizer.CurrentLineStart) + 1
```

<a id="sym-947876"></a>

## CrossCompiler::FHlslScanner::Clear

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 1125 · function

```
void CrossCompiler::FHlslScanner::Clear(const FString & Filename)
```

AST · строки 1125–1130

```
1127 Вызывает Tokens.Empty()
1128 Вызывает SourceFilenames.Empty()
1129 Вызывает SourceFilenames.Add(new FString(Filename))
```

<a id="sym-947877"></a>

## CrossCompiler::FHlslScanner::Lex

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 1132 · function

```
bool CrossCompiler::FHlslScanner::Lex(const FString & String,const FString & Filename)
```

AST · строки 1132–1203

```
1134 Вызывает Clear(Filename)
1137 Вызывает Tokens.Reserve(String.Len() / 8)
1139 Объявляет — FTokenizer Tokenizer(String, Filename);
1140 Цикл с условием — while (Tokenizer.HasCharsAvailable())
1142   Объявляет — auto* Sanity = Tokenizer.Current;
1143   Вызывает Tokenizer.SkipWhitespaceAndEmptyLines()
1144   Если (Tokenizer.Peek() == '#')
1146     Вызывает FTokenizer::ProcessDirective(Tokenizer, CompilerMessages, *this)
1147     Если (Tokenizer.Filename != SourceFilenames.Last())
1149       Вызывает SourceFilenames.Add(new FString(Tokenizer.Filename))
1152   Иначе
1154     Объявляет — TStringBuilder<128> Identifier;
1155     Объявляет — EHlslToken SymbolToken;
1156     Объявляет — ELiteralType LiteralType = ELiteralType::Unknown;
1157     Если (Tokenizer.MatchLiteral(Identifier, LiteralType))
1159       Вызывает EmplaceToken(FHlslToken(Identifier, LiteralType), Tokenizer)
1161     Иначе
1161       Если (Tokenizer.MatchIdentifier(Identifier))
1163         Если (!FCString::Strcmp(*Identifier, TEXT("true")) || !FCString::Strcmp(*Identifier, TEXT("false")))
1165           Вызывает EmplaceToken(FHlslToken(*Identifier, ELiteralType::Bool), Tokenizer)
1167         Иначе
1167           Если (MatchSymbolToken(*Identifier, nullptr, SymbolToken, nullptr, true))
1169             Вызывает EmplaceToken(FHlslToken(SymbolToken, Identifier), Tokenizer)
1171           Иначе
1173             Вызывает EmplaceToken(FHlslToken(Identifier), Tokenizer)
1176       Иначе
1176         Если (Tokenizer.MatchSymbol(SymbolToken, Identifier))
1178           Вызывает EmplaceToken(FHlslToken(SymbolToken, Identifier), Tokenizer)
1180         Иначе
1180           Если (Tokenizer.MatchQuotedString(Identifier))
1182             Вызывает EmplaceToken(FHlslToken(EHlslToken::StringConstant, Identifier), Tokenizer)
1184           Иначе
1184             Если (Tokenizer.HasCharsAvailable())
1187               Если (Tokenizer.Filename.Len() > 0)
1189                 Вызывает CompilerMessages.SourceError(*FString::Printf(TEXT("Unknown token at line %d, file '%s'!"), Tokenizer.Line, *Tokenizer.Filename))
1191               Иначе
1193                 Вызывает CompilerMessages.SourceError(*FString::Printf(TEXT("Unknown token at line %d!"), Tokenizer.Line))
1195               Возвращает false
1199   Вызывает check(Sanity != Tokenizer.Current)
1202 Возвращает true
```

<a id="sym-947878"></a>

## CrossCompiler::FHlslScanner::Dump

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 1205 · function

```
void CrossCompiler::FHlslScanner::Dump()
```

AST · строки 1205–1221

```
1207 Цикл — for (int32 Index = 0; Index < Tokens.Num(); ++Index)
1209   Объявляет — auto& Token = Tokens[Index];
1210   Выбор ветви — switch (Token.Token)
1212     Ветка EHlslToken::Literal
1213       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("** %d: Literal Type %d '%s'\n"), Index, (int32)Token.LiteralType, *Token.String)
1214       Выходит из ближайшего цикла или switch — break;
1216     Ветка default
1217       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("** %d: %d '%s'\n"), Index, Token.Token, *Token.String)
1218       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-947879"></a>

## CrossCompiler::FHlslScanner::MatchToken

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 1223 · function

```
bool CrossCompiler::FHlslScanner::MatchToken(EHlslToken InToken)
```

AST · строки 1223–1236

```
1225 Объявляет — const auto* Token = GetCurrentToken();
1226 Если (Token)
1228   Если (Token->Token == InToken)
1230     Операция — ++CurrentToken
1231     Возвращает true
1235 Возвращает false
```

<a id="sym-947880"></a>

## CrossCompiler::FHlslScanner::MatchIntegerLiteral

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 1238 · function

```
bool CrossCompiler::FHlslScanner::MatchIntegerLiteral()
```

AST · строки 1238–1254

```
1240 Объявляет — const auto* Token = GetCurrentToken();
1241 Если (Token)
1243   Если (Token->Token == EHlslToken::Literal)
1245     Если (IsIntegerType(Token->LiteralType))
1247       Операция — ++CurrentToken
1248       Возвращает true
1253 Возвращает false
```

<a id="sym-947881"></a>

## CrossCompiler::FHlslScanner::PeekToken

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 1256 · function

```
const FHlslToken * CrossCompiler::FHlslScanner::PeekToken(uint32 LookAhead) const
```

AST · строки 1256–1264

```
1258 Если (CurrentToken + LookAhead < (uint32)Tokens.Num())
1260   Возвращает &Tokens[CurrentToken + LookAhead]
1263 Возвращает nullptr
```

<a id="sym-947882"></a>

## CrossCompiler::FHlslScanner::HasMoreTokens

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 1266 · function

```
bool CrossCompiler::FHlslScanner::HasMoreTokens() const
```

AST · строки 1266–1269

```
1268 Возвращает CurrentToken < (uint32)Tokens.Num()
```

<a id="sym-947883"></a>

## CrossCompiler::FHlslScanner::GetCurrentToken

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 1271 · function

```
const FHlslToken * CrossCompiler::FHlslScanner::GetCurrentToken() const
```

AST · строки 1271–1278

```
1273 Если (CurrentToken < (uint32)Tokens.Num())
1275   Возвращает &Tokens[CurrentToken]
1277 Возвращает nullptr
```

<a id="sym-947884"></a>

## CrossCompiler::FHlslScanner::SetCurrentTokenIndex

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 1280 · function

```
void CrossCompiler::FHlslScanner::SetCurrentTokenIndex(uint32 NewToken)
```

AST · строки 1280–1284

```
1282 Вызывает check(NewToken <= (uint32)Tokens.Num())
1283 Записывает в CurrentToken значение NewToken
```

<a id="sym-947885"></a>

## CrossCompiler::FHlslScanner::SourceError

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 1286 · function

```
void CrossCompiler::FHlslScanner::SourceError(const FString & Error)
```

AST · строки 1286–1298

```
1288 Если (CurrentToken < (uint32)Tokens.Num())
1290   Объявляет — const FHlslToken& Token = Tokens[CurrentToken];
1291   Вызывает check(Token.SourceInfo.Filename)
1292   Вызывает CompilerMessages.SourceError(Token.SourceInfo, *Error)
1294 Иначе
1296   Вызывает CompilerMessages.SourceError(*Error)
```

<a id="sym-947886"></a>

## CrossCompiler::FTokenizer::ProcessDirective

Source/Developer/HlslParser/Private/HlslLexer.cpp, строка 1300 · function

```
void CrossCompiler::FTokenizer::ProcessDirective(FTokenizer & Tokenizer,FCompilerMessages & CompilerMessages,FHlslScanner & Scanner)
```

AST · строки 1300–1369

```
1302 Вызывает check(Tokenizer.Peek() == TEXT('#'))
1303 Если (Tokenizer.MatchString(MATCH_TARGET(TEXT("#line"))))
1305   Вызывает Tokenizer.SkipWhitespaceInLine()
1306   Объявляет — uint32 Line = 0;
1307   Если (Tokenizer.RuleDecimalIntegerValue(Line))
1309     Записывает в Tokenizer.Line значение Line - 1
1310     Вызывает Tokenizer.SkipWhitespaceInLine()
1311     Объявляет — TStringBuilder<256> Filename;
1312     Если (Tokenizer.MatchQuotedString(Filename))
1314       Записывает в Tokenizer.Filename значение Filename
1317   Иначе
1319     Объявляет — TStringBuilder<128> LineString;
1320     Обновляет LineString операцией += с TEXTVIEW("#line ")
1321     Вызывает Tokenizer.ReadToEndOfLine(LineString)
1323     Вызывает CompilerMessages.SourceError(*FString::Printf(TEXT("Malformed #line directive: %s!"), *LineString))
1326 Иначе
1326   Если (Tokenizer.MatchString(MATCH_TARGET(TEXT("#pragma"))))
1328     Объявляет — TStringBuilder<128> Pragma;
1329     Обновляет Pragma операцией += с TEXTVIEW("#pragma")
1330     Вызывает Tokenizer.ReadToEndOfLine(Pragma, false)
1332     Вызывает Scanner.EmplaceToken(FHlslToken(EHlslToken::Pragma, Pragma), Tokenizer)
1334   Иначе
1334     Если (Tokenizer.MatchString(MATCH_TARGET(TEXT("#if 0"))))
1336       Если (Tokenizer.Peek() == ' ' || Tokenizer.Peek() == '\n')
1338         Вызывает Tokenizer.SkipToNextLine()
1339         Цикл с условием — while (Tokenizer.HasCharsAvailable() && Tokenizer.Peek() != '#')
1341           Вызывает Tokenizer.SkipToNextLine()
1344         Если (Tokenizer.MatchString(MATCH_TARGET(TEXT("#endif"))))
1348         Иначе
1350           Вызывает CompilerMessages.SourceWarning(*FString::Printf(TEXT("Expected #endif preprocessor directive; HlslParser requires preprocessed input!")))
1353       Иначе
1355         Объявляет — TStringBuilder<128> Directive;
1356         Обновляет Directive операцией += с TEXT("#if 0")
1357         Вызывает Tokenizer.ReadToEndOfLine(Directive)
1358         Вызывает CompilerMessages.SourceWarning(*FString::Printf(TEXT("Unhandled preprocessor directive (%.500s); HlslParser requires preprocessed input!"), *Directive))
1361     Иначе
1363       Объявляет — TStringBuilder<128> Directive;
1364       Вызывает Tokenizer.ReadToEndOfLine(Directive)
1365       Вызывает CompilerMessages.SourceWarning(*FString::Printf(TEXT("Unhandled token (%.500s); HlslParser requires preprocessed input!"), *Directive))
1368 Вызывает Tokenizer.SkipToNextLine()
```

<a id="sym-947887"></a>

## CrossCompiler::IsIntegerType

Source/Developer/HlslParser/Private/HlslLexer.h, строка 326 · function

```
bool CrossCompiler::IsIntegerType(ELiteralType Type)
```

AST · строки 326–341

```
328 Выбор ветви — switch (Type)
330   Ветка ELiteralType::Integer
331   Ветка ELiteralType::IntegerSuffix
332   Ветка ELiteralType::Hex
333   Ветка ELiteralType::HexSuffix
334   Ветка ELiteralType::Octal
335     Возвращает true
336   Ветка default
337     Выходит из ближайшего цикла или switch — break;
340 Возвращает false
```

<a id="sym-947888"></a>

## CrossCompiler::FHlslToken::FHlslToken

Source/Developer/HlslParser/Private/HlslLexer.h, строка 350 · function

```
CrossCompiler::FHlslToken::FHlslToken(FStringView Identifier)
```

AST · строки 350–350

```
350 Инициализирует — : Token(EHlslToken::Identifier), String(Identifier)
350 Вызывает DebugId()
```

<a id="sym-947889"></a>

## CrossCompiler::FHlslToken::FHlslToken

Source/Developer/HlslParser/Private/HlslLexer.h, строка 351 · function

```
CrossCompiler::FHlslToken::FHlslToken(EHlslToken InToken,FStringView Identifier)
```

AST · строки 351–351

```
351 Инициализирует — : Token(InToken), String(Identifier)
351 Вызывает DebugId()
```

<a id="sym-947890"></a>

## CrossCompiler::FHlslToken::FHlslToken

Source/Developer/HlslParser/Private/HlslLexer.h, строка 352 · function

```
CrossCompiler::FHlslToken::FHlslToken(FStringView InLiteral,ELiteralType InLiteralType)
```

AST · строки 352–356

```
352 Инициализирует — : Token(EHlslToken::Literal), LiteralType(InLiteralType), String(InLiteral)
356 Вызывает DebugId()
```

<a id="sym-947891"></a>

## CrossCompiler::FHlslToken::DebugId

Source/Developer/HlslParser/Private/HlslLexer.h, строка 358 · function

```
void CrossCompiler::FHlslToken::DebugId()
```

AST · строки 358–365

```
360 Ветка препроцессора — #if UE_BUILD_DEBUG
361   Объявляет — static int32 DebugID = 0;
363   Операция — ++DebugID
```

<a id="sym-947892"></a>

## CrossCompiler::FHlslScanner::FHlslScanner

Source/Developer/HlslParser/Private/HlslLexer.h, строка 371 · prototype

```
CrossCompiler::FHlslScanner::FHlslScanner(FCompilerMessages & InCompilerMessages)
```

[Разбор связанной реализации](symbols-0948.md#sym-947873)

<a id="sym-947893"></a>

## CrossCompiler::FHlslScanner::~FHlslScanner

Source/Developer/HlslParser/Private/HlslLexer.h, строка 372 · prototype

```
CrossCompiler::FHlslScanner::~FHlslScanner()
```

[Разбор связанной реализации](symbols-0948.md#sym-947874)

<a id="sym-947894"></a>

## CrossCompiler::FHlslScanner::Lex

Source/Developer/HlslParser/Private/HlslLexer.h, строка 375 · prototype

```
bool CrossCompiler::FHlslScanner::Lex(const FString & String,const FString & Filename)
```

[Разбор связанной реализации](symbols-0948.md#sym-947877)

Комментарий исходника

```
Processing
```

<a id="sym-947895"></a>

## CrossCompiler::FHlslScanner::Dump

Source/Developer/HlslParser/Private/HlslLexer.h, строка 376 · prototype

```
void CrossCompiler::FHlslScanner::Dump()
```

[Разбор связанной реализации](symbols-0948.md#sym-947878)

<a id="sym-947896"></a>

## CrossCompiler::FHlslScanner::GetCurrentTokenIndex

Source/Developer/HlslParser/Private/HlslLexer.h, строка 379 · function

```
uint32 CrossCompiler::FHlslScanner::GetCurrentTokenIndex() const
```

AST · строки 379–382

```
381 Возвращает CurrentToken
```

<a id="sym-947897"></a>

## CrossCompiler::FHlslScanner::SetCurrentTokenIndex

Source/Developer/HlslParser/Private/HlslLexer.h, строка 384 · prototype

```
void CrossCompiler::FHlslScanner::SetCurrentTokenIndex(uint32 NewToken)
```

[Разбор связанной реализации](symbols-0948.md#sym-947884)

<a id="sym-947898"></a>

## CrossCompiler::FHlslScanner::HasMoreTokens

Source/Developer/HlslParser/Private/HlslLexer.h, строка 386 · prototype

```
bool CrossCompiler::FHlslScanner::HasMoreTokens() const
```

[Разбор связанной реализации](symbols-0948.md#sym-947882)

<a id="sym-947899"></a>

## CrossCompiler::FHlslScanner::MatchToken

Source/Developer/HlslParser/Private/HlslLexer.h, строка 387 · prototype

```
bool CrossCompiler::FHlslScanner::MatchToken(EHlslToken InToken)
```

[Разбор связанной реализации](symbols-0948.md#sym-947879)

<a id="sym-947900"></a>

## CrossCompiler::FHlslScanner::MatchIntegerLiteral

Source/Developer/HlslParser/Private/HlslLexer.h, строка 388 · prototype

```
bool CrossCompiler::FHlslScanner::MatchIntegerLiteral()
```

[Разбор связанной реализации](symbols-0948.md#sym-947880)

<a id="sym-947901"></a>

## CrossCompiler::FHlslScanner::PeekToken

Source/Developer/HlslParser/Private/HlslLexer.h, строка 389 · prototype

```
const FHlslToken * CrossCompiler::FHlslScanner::PeekToken(uint32 LookAhead=0) const
```

[Разбор связанной реализации](symbols-0948.md#sym-947881)

<a id="sym-947902"></a>

## CrossCompiler::FHlslScanner::GetCurrentToken

Source/Developer/HlslParser/Private/HlslLexer.h, строка 390 · prototype

```
const FHlslToken * CrossCompiler::FHlslScanner::GetCurrentToken() const
```

[Разбор связанной реализации](symbols-0948.md#sym-947883)

<a id="sym-947903"></a>

## CrossCompiler::FHlslScanner::Advance

Source/Developer/HlslParser/Private/HlslLexer.h, строка 391 · function

```
void CrossCompiler::FHlslScanner::Advance()
```

AST · строки 391–391

```
391 Операция — ++CurrentToken
```

<a id="sym-947904"></a>

## CrossCompiler::FHlslScanner::SourceError

Source/Developer/HlslParser/Private/HlslLexer.h, строка 393 · prototype

```
void CrossCompiler::FHlslScanner::SourceError(const FString & Error)
```

[Разбор связанной реализации](symbols-0948.md#sym-947885)

<a id="sym-947905"></a>

## CrossCompiler::FHlslScanner::EmplaceToken

Source/Developer/HlslParser/Private/HlslLexer.h, строка 399 · prototype

```
void CrossCompiler::FHlslScanner::EmplaceToken(FHlslToken && Token,const struct FTokenizer & Tokenizer)
```

[Разбор связанной реализации](symbols-0948.md#sym-947875)

<a id="sym-947906"></a>

## CrossCompiler::FHlslScanner::Clear

Source/Developer/HlslParser/Private/HlslLexer.h, строка 406 · prototype

```
void CrossCompiler::FHlslScanner::Clear(const FString & Filename)
```

[Разбор связанной реализации](symbols-0948.md#sym-947876)

<a id="sym-947907"></a>

## CrossCompiler::ParseExpressionStatement

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 16 · prototype

```
EParseResult CrossCompiler::ParseExpressionStatement(class FHlslParser & Parser,FLinearAllocator * Allocator,AST::FNode ** OutStatement)
```

[Разбор связанной реализации](symbols-0948.md#sym-947952)

<a id="sym-947908"></a>

## CrossCompiler::ParseStructDeclaration

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 17 · prototype

```
EParseResult CrossCompiler::ParseStructDeclaration(FHlslParser & Parser,FSymbolScope * SymbolScope,FLinearAllocator * Allocator,AST::FTypeSpecifier ** OutTypeSpecifier)
```

[Разбор связанной реализации](symbols-0948.md#sym-947926)

<a id="sym-947909"></a>

## CrossCompiler::TryParseAttribute

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 18 · prototype

```
EParseResult CrossCompiler::TryParseAttribute(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FAttribute ** OutAttribute)
```

[Разбор связанной реализации](symbols-0948.md#sym-947949)

<a id="sym-947910"></a>

## CrossCompiler::ParseFunctionDeclaration

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 19 · prototype

```
EParseResult CrossCompiler::ParseFunctionDeclaration(FHlslParser & Parser,FLinearAllocator * Allocator,TLinearArray<AST::FAttribute * > & Attributes,AST::FNode ** OutFunction)
```

[Разбор связанной реализации](symbols-0948.md#sym-947937)

<a id="sym-947911"></a>

## CrossCompiler::TryTranslationUnit

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 20 · prototype

```
EParseResult CrossCompiler::TryTranslationUnit(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FNode ** OutNode)
```

[Разбор связанной реализации](symbols-0948.md#sym-947959)

<a id="sym-947912"></a>

## CrossCompiler::FRulePair::FRulePair

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 29 · function

```
CrossCompiler::FRulePair::FRulePair(EHlslToken InToken,TTryRule InTryRule,bool bInSupportsAttributes=false)
```

AST · строки 29–29

```
29 Инициализирует — : Token(InToken), TryRule(InTryRule), bSupportsAttributes(bInSupportsAttributes)
29 Пустое тело функции.
```

<a id="sym-947913"></a>

## CrossCompiler::FHlslParser::FHlslParser

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 36 · prototype

```
CrossCompiler::FHlslParser::FHlslParser(FLinearAllocator * InAllocator,FCompilerMessages & InCompilerMessages,TConstArrayView<UE::HlslParser::FScopedDeclarations> InScopedDeclarations)
```

[Разбор связанной реализации](symbols-0948.md#sym-947961)

<a id="sym-947914"></a>

## CrossCompiler::TryStatementRules

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 47 · function

```
EParseResult CrossCompiler::TryStatementRules(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FNode ** OutNode)
```

AST · строки 47–100

```
49 Перебор — for (const auto& Rule : RulesStatements)
51   Объявляет — auto CurrentTokenIndex = Parser.Scanner.GetCurrentTokenIndex();
52   Объявляет — TLinearArray<AST::FAttribute*> Attributes(Allocator);
53   Если (Rule.bSupportsAttributes)
55     Цикл с условием — while (Parser.Scanner.HasMoreTokens())
57       Объявляет — const auto* Peek = Parser.Scanner.GetCurrentToken();
58       Если (Peek->Token == EHlslToken::LeftSquareBracket)
60         Объявляет — AST::FAttribute* Attribute = nullptr;
61         Объявляет — auto Result = TryParseAttribute(Parser, Allocator, &Attribute);
62         Если (Result == EParseResult::Matched)
64           Вызывает Attributes.Add(Attribute)
65           Переходит к следующей итерации — continue;
67         Иначе
67           Если (Result == EParseResult::Error)
69             Возвращает ParseResultError()
73       Выходит из ближайшего цикла или switch — break;
77   Если (Parser.Scanner.MatchToken(Rule.Token) || Rule.Token == EHlslToken::Invalid)
79     Объявляет — AST::FNode* Node = nullptr;
80     Объявляет — EParseResult Result = (*Rule.TryRule)(Parser, Allocator, &Node);
81     Если (Result == EParseResult::Error)
83       Возвращает ParseResultError()
85     Иначе
85       Если (Result == EParseResult::Matched)
87         Если (Attributes.Num() > 0)
89           Вызывает Swap(Node->Attributes, Attributes)
91         Записывает в *OutNode значение Node
92         Возвращает EParseResult::Matched
96   Вызывает Parser.Scanner.SetCurrentTokenIndex(CurrentTokenIndex)
99 Возвращает EParseResult::NotMatched
```

<a id="sym-947915"></a>

## CrossCompiler::MatchPragma

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 102 · function

```
bool CrossCompiler::MatchPragma(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FNode ** OutNode)
```

AST · строки 102–113

```
104 Объявляет — const auto* Peek = Parser.Scanner.GetCurrentToken();
105 Если (Parser.Scanner.MatchToken(EHlslToken::Pragma))
107   Объявляет — auto* Pragma = new(Allocator)AST::FPragma(Allocator, *Peek->String, Peek->SourceInfo);
108   Записывает в *OutNode значение Pragma
109   Возвращает true
112 Возвращает false
```

<a id="sym-947916"></a>

## CrossCompiler::ParseDeclarationArrayBracketsAndIndex

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 115 · function

```
EParseResult CrossCompiler::ParseDeclarationArrayBracketsAndIndex(FHlslScanner & Scanner,FSymbolScope * SymbolScope,bool bNeedsDimension,FLinearAllocator * Allocator,AST::FExpression ** OutExpression)
```

AST · строки 115–145

```
117 Если (Scanner.MatchToken(EHlslToken::LeftSquareBracket))
119   Объявляет — auto ExpressionResult = ParseExpression(Scanner, SymbolScope, 0, Allocator, OutExpression);
120   Если (ExpressionResult == EParseResult::Error)
122     Вызывает Scanner.SourceError(TEXT("Expected expression!"))
123     Возвращает ParseResultError()
126   Если (!Scanner.MatchToken(EHlslToken::RightSquareBracket))
128     Вызывает Scanner.SourceError(TEXT("Expected ']'!"))
129     Возвращает ParseResultError()
132   Если (ExpressionResult == EParseResult::NotMatched)
134     Если (bNeedsDimension)
136       Вызывает Scanner.SourceError(TEXT("Expected array dimension!"))
137       Возвращает ParseResultError()
141   Возвращает EParseResult::Matched
144 Возвращает EParseResult::NotMatched
```

<a id="sym-947917"></a>

## CrossCompiler::ParseDeclarationMultiArrayBracketsAndIndex

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 147 · function

```
EParseResult CrossCompiler::ParseDeclarationMultiArrayBracketsAndIndex(FHlslScanner & Scanner,FSymbolScope * SymbolScope,bool bNeedsDimension,FLinearAllocator * Allocator,AST::FDeclaration * Declaration)
```

AST · строки 147–176

```
149 Объявляет — bool bFoundOne = false;
150 Тело цикла — do
152   Объявляет — AST::FExpression* Dimension = nullptr;
153   Объявляет — auto Result = ParseDeclarationArrayBracketsAndIndex(Scanner, SymbolScope, bNeedsDimension, Allocator, &Dimension);
154   Если (Result == EParseResult::Error)
156     Возвращает ParseResultError()
158   Иначе
158     Если (Result == EParseResult::NotMatched)
160       Выходит из ближайшего цикла или switch — break;
163   Вызывает Declaration->ArraySize.Add(Dimension)
165   Записывает в bFoundOne значение true
150 Условие продолжения — (Scanner.HasMoreTokens())
169 Если (bFoundOne)
171   Записывает в Declaration->bIsArray значение true
172   Возвращает EParseResult::Matched
175 Возвращает EParseResult::NotMatched
```

<a id="sym-947918"></a>

## CrossCompiler::ParseInitializer

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 199 · function

```
EParseResult CrossCompiler::ParseInitializer(FHlslScanner & Scanner,FSymbolScope * SymbolScope,bool bAllowLists,FLinearAllocator * Allocator,AST::FExpression ** OutList)
```

AST · строки 199–229

```
201 Если (bAllowLists && Scanner.MatchToken(EHlslToken::LeftBrace))
203   Объявляет — EParseResult Result = ParseExpressionList2(Scanner, SymbolScope, Allocator, AST::FExpressionList::EType::Braced, OutList);
204   Если (Result != EParseResult::Matched)
206     Вызывает Scanner.SourceError(TEXT("Invalid initializer list\n"))
207     Возвращает ParseResultError()
210   Если (!Scanner.MatchToken(EHlslToken::RightBrace))
212     Вызывает Scanner.SourceError(TEXT("Expected '}'\n"))
213     Возвращает ParseResultError()
216   Возвращает EParseResult::Matched
218 Иначе
221   Объявляет — EParseResult Result = ParseExpression(Scanner, SymbolScope, EEF_ALLOW_ASSIGNMENT, Allocator, OutList);
222   Если (Result == EParseResult::Error)
224     Вызывает Scanner.SourceError(TEXT("Invalid initializer expression\n"))
227   Возвращает Result
```

<a id="sym-947919"></a>

## CrossCompiler::ParseColonSpecifier

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 231 · function

```
EParseResult CrossCompiler::ParseColonSpecifier(FHlslScanner & Scanner,FLinearAllocator * Allocator,int32 EDFFlags,AST::FSemanticSpecifier ** OutSpecifier)
```

AST · строки 231–305

```
233 Объявляет — const auto* Token = Scanner.GetCurrentToken();
235 Объявляет — bool bFound = false;
236 Объявляет — AST::FSemanticSpecifier::ESpecType Type = AST::FSemanticSpecifier::ESpecType::Semantic;
237 Объявляет — bool bTryRegister = (EDFFlags & EDF_REGISTER) == EDF_REGISTER;
238 Объявляет — bool bTryPackOffset = (EDFFlags & EDF_PACKOFFSET) == EDF_PACKOFFSET;
239 Если (bTryRegister && Scanner.MatchToken(EHlslToken::Register))
241   Записывает в bFound значение true
242   Записывает в Type значение AST::FSemanticSpecifier::ESpecType::Register
244 Иначе
244   Если (bTryPackOffset && Scanner.MatchToken(EHlslToken::PackOffset))
246     Записывает в bFound значение true
247     Записывает в Type значение AST::FSemanticSpecifier::ESpecType::PackOffset
249   Иначе
249     Если ((EDFFlags & EDF_SEMANTIC) == EDF_SEMANTIC || ((EDFFlags & EDF_BITPACK) == EDF_BITPACK))
251       Объявляет — bool bMatched = false;
252       Если (Scanner.MatchToken(EHlslToken::Identifier))
254         Записывает в bMatched значение true
256       Иначе
256         Если (((EDFFlags & EDF_BITPACK) == EDF_BITPACK) && Scanner.MatchToken(EHlslToken::Literal))
258           Записывает в bMatched значение true
261       Если (!bMatched)
263         Вызывает Scanner.SourceError(TEXT("Expected identifier for semantic!"))
264         Возвращает ParseResultError()
267       Записывает в *OutSpecifier значение new(Allocator) AST::FSemanticSpecifier(Allocator, *Token->String, Token->SourceInfo)
268       Возвращает EParseResult::Matched
271 Если (bFound)
273   Если (!Scanner.MatchToken(EHlslToken::LeftParenthesis))
275     Вызывает Scanner.SourceError(TEXT("'(' expected"))
276     Возвращает ParseResultError()
279   Объявляет — auto* Specifier = new(Allocator) AST::FSemanticSpecifier(Allocator, Type, Token->SourceInfo);
282   Тело цикла — do
284     Объявляет — AST::FExpression* Argument = nullptr;
285     Если (ParseExpression(Scanner, nullptr, 0, Allocator, &Argument) != EParseResult::Matched)
287       Вызывает Scanner.SourceError(TEXT("Expression expected"))
288       Возвращает ParseResultError()
290     Вызывает Specifier->Arguments.Add(Argument)
282   Условие продолжения — (Scanner.MatchToken(EHlslToken::Comma))
294   Если (!Scanner.MatchToken(EHlslToken::RightParenthesis))
296     Вызывает Scanner.SourceError(TEXT("')' expected"))
297     Возвращает ParseResultError()
300   Записывает в *OutSpecifier значение Specifier
301   Возвращает EParseResult::Matched
304 Возвращает EParseResult::NotMatched
```

<a id="sym-947920"></a>

## CrossCompiler::ParseTextureOrBufferSimpleDeclaration

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 307 · function

```
EParseResult CrossCompiler::ParseTextureOrBufferSimpleDeclaration(FHlslScanner & Scanner,FSymbolScope * SymbolScope,bool bMultiple,bool bInitializer,bool bRegister,FLinearAllocator * Allocator,AST::FDeclaratorList ** OutDeclaratorList)
```

AST · строки 307–379

```
309 Объявляет — const uint32 OriginalToken = Scanner.GetCurrentTokenIndex();
310 Объявляет — const FHlslToken* Token = Scanner.GetCurrentToken();
311 Объявляет — AST::FFullySpecifiedType* FullType = (*OutDeclaratorList)->Type;
312 Если (ParseFullType(Scanner, ETF_SAMPLER_TEXTURE_BUFFER, ETF_BUILTIN_NUMERIC | ETF_USER_TYPES | ETF_UNORM, SymbolScope, Allocator, &FullType) == EParseResult::Matched)
314   Тело цикла — do
317     Объявляет — AST::FTypeSpecifier* DummyTypeSpecifier = nullptr;
318     Объявляет — const auto* IdentifierToken = Scanner.GetCurrentToken();
319     Объявляет — AST::FDeclaration* Declaration = nullptr;
320     Если (ParseGeneralType(Scanner, ETF_SAMPLER_TEXTURE_BUFFER, nullptr, Allocator, &DummyTypeSpecifier) == EParseResult::Matched)
322       Записывает в Declaration значение new(Allocator) AST::FDeclaration(Allocator, DummyTypeSpecifier->SourceInfo)
323       Записывает в Declaration->Identifier значение AST::FIdentifier::New(Allocator, DummyTypeSpecifier->TypeName)
325     Иначе
325       Если (Scanner.MatchToken(EHlslToken::Identifier))
327         Записывает в Declaration значение new(Allocator) AST::FDeclaration(Allocator, IdentifierToken->SourceInfo)
328         Записывает в Declaration->Identifier значение AST::FIdentifier::New(Allocator, IdentifierToken->String)
330       Иначе
332         Вызывает Scanner.SourceError(TEXT("Expected Identifier!"))
333         Возвращает ParseResultError()
336     Если (ParseDeclarationMultiArrayBracketsAndIndex(Scanner, SymbolScope, true, Allocator, Declaration) == EParseResult::Error)
338       Возвращает ParseResultError()
342     Если (bRegister)
344       Если (Scanner.MatchToken(EHlslToken::Colon))
346         Если (ParseColonSpecifier(Scanner, Allocator, EDF_REGISTER, &Declaration->Semantic) != EParseResult::Matched)
348           Вызывает Scanner.SourceError(TEXT("Invalid register specifier"))
349           Возвращает ParseResultError()
355     Если (bInitializer)
357       Если (Scanner.MatchToken(EHlslToken::Equal))
360         Объявляет — const bool bAllowInitializerList = true;
361         Если (ParseInitializer(Scanner, SymbolScope, bAllowInitializerList, Allocator, &Declaration->Initializer) != EParseResult::Matched)
363           Вызывает Scanner.SourceError(TEXT("Invalid initializer\n"))
364           Возвращает ParseResultError()
369     Вызывает (*OutDeclaratorList)->Declarations.Add(Declaration)
314   Условие продолжения — (bMultiple && Scanner.MatchToken(EHlslToken::Comma))
373   Возвращает EParseResult::Matched
377 Вызывает Scanner.SetCurrentTokenIndex(OriginalToken)
378 Возвращает EParseResult::NotMatched
```

<a id="sym-947921"></a>

## CrossCompiler::ParseDeclarationStorageQualifiers

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 381 · function

```
EParseResult CrossCompiler::ParseDeclarationStorageQualifiers(FHlslScanner & Scanner,int32 TypeFlags,int32 DeclarationFlags,bool & bOutPrimitiveFound,FLinearAllocator * Allocator,AST::FTypeQualifier * Qualifier)
```

AST · строки 381–615

```
383 Записывает в bOutPrimitiveFound значение false
384 Объявляет — int32 StaticFound = 0;
385 Объявляет — int32 InterpolationLinearFound = 0;
386 Объявляет — int32 InterpolationCentroidFound = 0;
387 Объявляет — int32 InterpolationNoInterpolationFound = 0;
388 Объявляет — int32 InterpolationNoPerspectiveFound = 0;
389 Объявляет — int32 InterpolationSampleFound = 0;
390 Объявляет — int32 SharedFound = 0;
391 Объявляет — int32 ConstFound = 0;
392 Объявляет — int32 RowMajorFound = 0;
393 Объявляет — int32 InFound = 0;
394 Объявляет — int32 OutFound = 0;
395 Объявляет — int32 InOutFound = 0;
396 Объявляет — int32 PrimitiveFound = 0;
397 Объявляет — int32 UniformFound = 0;
399 Если (DeclarationFlags & EDF_PRIMITIVE_DATA_TYPE)
401   Объявляет — const auto* Token = Scanner.GetCurrentToken();
402   Если (Token && Token->Token == EHlslToken::Identifier)
404     Если (Token->String == TEXT("point") || Token->String == TEXT("line") || Token->String == TEXT("triangle") || Token->String == TEXT("Triangle") || // PSSL Token->String == TEXT("AdjacentLine") || // PSSL Token->String == TEXT("lineadj") || Token->String == TEXT("AdjacentTriangle") || // PSSL Token->String == TEXT("triangleadj"))
413       Вызывает Scanner.Advance()
414       Записывает в Qualifier->PrimitiveType значение Allocator->Strdup(Token->String)
415       Операция — ++PrimitiveFound
420 Цикл с условием — while (Scanner.HasMoreTokens())
422   Объявляет — bool bFound = false;
423   Объявляет — auto* Token = Scanner.GetCurrentToken();
424   Если ((DeclarationFlags & EDF_STATIC) && Scanner.MatchToken(EHlslToken::Static))
426     Операция — ++StaticFound
427     Записывает в Qualifier->bIsStatic значение true
428     Если (StaticFound > 1)
430       Вызывает Scanner.SourceError(TEXT("'static' found more than once!\n"))
431       Возвращает ParseResultError()
434   Иначе
434     Если ((DeclarationFlags & EDF_SHARED) && Scanner.MatchToken(EHlslToken::GroupShared))
436       Операция — ++SharedFound
437       Записывает в Qualifier->bShared значение true
438       Если (SharedFound > 1)
440         Вызывает Scanner.SourceError(TEXT("'groupshared' found more than once!\n"))
441         Возвращает ParseResultError()
444     Иначе
444       Если ((DeclarationFlags & EDF_CONST_ROW_MAJOR) && Scanner.MatchToken(EHlslToken::Const))
446         Операция — ++ConstFound
447         Записывает в Qualifier->bConstant значение true
448         Если (ConstFound > 1)
450           Вызывает Scanner.SourceError(TEXT("'const' found more than once!\n"))
451           Возвращает ParseResultError()
454       Иначе
454         Если ((DeclarationFlags & EDF_CONST_ROW_MAJOR) && Scanner.MatchToken(EHlslToken::RowMajor))
456           Операция — ++RowMajorFound
457           Записывает в Qualifier->bRowMajor значение true
458           Если (RowMajorFound > 1)
460             Вызывает Scanner.SourceError(TEXT("'row_major' found more than once!\n"))
461             Возвращает ParseResultError()
464         Иначе
464           Если ((DeclarationFlags & EDF_IN_OUT) && Scanner.MatchToken(EHlslToken::In))
466             Операция — ++InFound
467             Записывает в Qualifier->bIn значение true
468             Если (InFound > 1)
470               Вызывает Scanner.SourceError(TEXT("'in' found more than once!\n"))
471               Возвращает ParseResultError()
473             Иначе
473               Если (InOutFound > 0)
475                 Вызывает Scanner.SourceError(TEXT("'in' can't be used with 'inout'!\n"))
476                 Возвращает ParseResultError()
479           Иначе
479             Если ((DeclarationFlags & EDF_IN_OUT) && Scanner.MatchToken(EHlslToken::Out))
481               Операция — ++OutFound
482               Записывает в Qualifier->bOut значение true
483               Если (OutFound > 1)
485                 Вызывает Scanner.SourceError(TEXT("'out' found more than once!\n"))
486                 Возвращает ParseResultError()
488               Иначе
488                 Если (InOutFound > 0)
490                   Вызывает Scanner.SourceError(TEXT("'out' can't be used with 'inout'!\n"))
491                   Возвращает ParseResultError()
494             Иначе
494               Если ((DeclarationFlags & EDF_IN_OUT) && Scanner.MatchToken(EHlslToken::InOut))
496                 Операция — ++InOutFound
497                 Записывает в Qualifier->bIn значение true
498                 Записывает в Qualifier->bOut значение true
499                 Если (InOutFound > 1)
501                   Вызывает Scanner.SourceError(TEXT("'inout' found more than once!\n"))
502                   Возвращает ParseResultError()
504                 Иначе
504                   Если (InFound > 0 || OutFound > 0)
506                     Вызывает Scanner.SourceError(TEXT("'inout' can't be used with 'in' or 'out'!\n"))
507                     Возвращает ParseResultError()
510               Иначе
510                 Если ((DeclarationFlags & EDF_UNIFORM) && Scanner.MatchToken(EHlslToken::Uniform))
512                   Операция — ++UniformFound
513                   Записывает в Qualifier->bUniform значение true
514                   Если (UniformFound > 1)
516                     Вызывает Scanner.SourceError(TEXT("'uniform' found more than once!\n"))
517                     Возвращает ParseResultError()
520                 Иначе
520                   Если ((DeclarationFlags & EDF_INTERPOLATION) && Token->Token == EHlslToken::Identifier)
522                     Если (Token->String == TEXT("linear"))
524                       Вызывает Scanner.Advance()
525                       Операция — ++InterpolationLinearFound
526                       Записывает в Qualifier->bLinear значение true
527                       Если (InterpolationLinearFound > 1)
529                         Вызывает Scanner.SourceError(TEXT("'linear' found more than once!\n"))
530                         Возвращает ParseResultError()
533                     Иначе
533                       Если (Token->String == TEXT("centroid"))
535                         Вызывает Scanner.Advance()
536                         Операция — ++InterpolationCentroidFound
537                         Записывает в Qualifier->bCentroid значение true
538                         Если (InterpolationCentroidFound > 1)
540                           Вызывает Scanner.SourceError(TEXT("'centroid' found more than once!\n"))
541                           Возвращает ParseResultError()
544                       Иначе
544                         Если (Token->String == TEXT("nointerpolation") || Token->String == TEXT("nointerp"))
546                           Вызывает Scanner.Advance()
547                           Операция — ++InterpolationNoInterpolationFound
548                           Записывает в Qualifier->NoInterpolatorType значение Allocator->Strdup(Token->String)
549                           Если (InterpolationNoInterpolationFound > 1)
551                             Вызывает Scanner.SourceError(TEXT("'nointerpolation' found more than once!\n"))
552                             Возвращает ParseResultError()
555                         Иначе
555                           Если (Token->String == TEXT("noperspective") || Token->String == TEXT("nopersp"))
557                             Вызывает Scanner.Advance()
558                             Операция — ++InterpolationNoPerspectiveFound
559                             Записывает в Qualifier->NoPerspectiveType значение Allocator->Strdup(Token->String)
560                             Если (InterpolationNoPerspectiveFound > 1)
562                               Вызывает Scanner.SourceError(TEXT("'noperspective' found more than once!\n"))
563                               Возвращает ParseResultError()
566                           Иначе
566                             Если (Token->String == TEXT("sample"))
568                               Вызывает Scanner.Advance()
569                               Операция — ++InterpolationSampleFound
570                               Записывает в Qualifier->bSample значение true
571                               Если (InterpolationSampleFound > 1)
573                                 Вызывает Scanner.SourceError(TEXT("'sample' found more than once!\n"))
574                                 Возвращает ParseResultError()
577                             Иначе
579                               Выходит из ближайшего цикла или switch — break;
582                   Иначе
584                     Выходит из ближайшего цикла или switch — break;
588 Объявляет — int32 InterpolationFound = InterpolationLinearFound + InterpolationCentroidFound + InterpolationNoInterpolationFound + InterpolationNoPerspectiveFound + InterpolationSampleFound;
589 Если (InterpolationFound)
591   Если (InterpolationLinearFound && InterpolationNoInterpolationFound)
593     Вызывает Scanner.SourceError(TEXT("Can't have both 'linear' and 'nointerpolation'!\n"))
594     Возвращает ParseResultError()
597   Если (InterpolationCentroidFound && !(InterpolationLinearFound || InterpolationNoPerspectiveFound))
599     Вызывает Scanner.SourceError(TEXT("'centroid' must be used with either 'linear' or 'noperspective'!\n"))
600     Возвращает ParseResultError()
604 Если (UniformFound && (OutFound || InOutFound || PrimitiveFound || SharedFound || InterpolationFound))
606   Вызывает Scanner.SourceError(TEXT("'uniform' can not be used with other storage qualifiers (inout, out, nointerpolation, etc)!\n"))
607   Возвращает ParseResultError()
610 Записывает в bOutPrimitiveFound значение (PrimitiveFound > 0)
612 Возвращает (ConstFound + RowMajorFound + InFound + OutFound + InOutFound + StaticFound + SharedFound + PrimitiveFound + InterpolationFound + UniformFound) ? EParseResult::Matched : EParseResult::NotMatched
```

<a id="sym-947922"></a>

## CrossCompiler::ParseGeneralDeclarationNoSemicolon

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 617 · function

```
EParseResult CrossCompiler::ParseGeneralDeclarationNoSemicolon(FHlslParser & Parser,FSymbolScope * SymbolScope,int32 TypeFlags,int32 DeclarationFlags,FLinearAllocator * Allocator,AST::FDeclaratorList ** OutDeclaratorList)
```

AST · строки 617–851

```
619 Объявляет — auto OriginalToken = Parser.Scanner.GetCurrentTokenIndex();
620 Объявляет — bool bPrimitiveFound = false;
621 Объявляет — auto* FullType = new(Allocator) AST::FFullySpecifiedType(Allocator, Parser.Scanner.GetCurrentToken()->SourceInfo);
622 Объявляет — auto ParseResult = ParseDeclarationStorageQualifiers(Parser.Scanner, TypeFlags, DeclarationFlags, bPrimitiveFound, Allocator, &FullType->Qualifier);
623 Если (ParseResult == EParseResult::Error)
625   Возвращает ParseResultError()
627 Объявляет — bool bCanBeUnmatched = (ParseResult == EParseResult::NotMatched);
629 Объявляет — auto* DeclaratorList = new(Allocator) AST::FDeclaratorList(Allocator, FullType->SourceInfo);
630 Записывает в DeclaratorList->Type значение FullType
632 Если (!bPrimitiveFound && (DeclarationFlags & EDF_PRIMITIVE_DATA_TYPE))
634   Объявляет — const auto* StreamToken = Parser.Scanner.GetCurrentToken();
635   Если (StreamToken)
637     Если (StreamToken->Token == EHlslToken::Identifier)
639       Если (StreamToken->String == TEXT("PointStream") || StreamToken->String == TEXT("PointBuffer") || // PSSL StreamToken->String == TEXT("LineStream") || StreamToken->String == TEXT("LineBuffer") || // PSSL StreamToken->String == TEXT("TriangleStream") || StreamToken->String == TEXT("TriangleBuffer") || // PSSL StreamToken->String == TEXT("InputPatch") || StreamToken->String == TEXT("OutputPatch"))
648         Вызывает Parser.Scanner.Advance()
649         Записывает в bCanBeUnmatched значение false
651         Если (!Parser.Scanner.MatchToken(EHlslToken::Lower))
653           Вызывает Parser.Scanner.SourceError(TEXT("Expected '<'!"))
654           Возвращает ParseResultError()
657         Объявляет — AST::FTypeSpecifier* TypeSpecifier = nullptr;
658         Если (ParseGeneralType(Parser.Scanner, ETF_BUILTIN_NUMERIC | ETF_USER_TYPES, SymbolScope, Allocator, &TypeSpecifier) != EParseResult::Matched)
660           Вызывает Parser.Scanner.SourceError(TEXT("Expected type!"))
661           Возвращает ParseResultError()
664         Если (StreamToken->String == TEXT("InputPatch") || StreamToken->String == TEXT("OutputPatch"))
666           Если (!Parser.Scanner.MatchToken(EHlslToken::Comma))
668             Вызывает Parser.Scanner.SourceError(TEXT("Expected ','!"))
669             Возвращает ParseResultError()
673           Объявляет — auto* Elements = Parser.Scanner.GetCurrentToken();
674           Если (!Parser.Scanner.MatchIntegerLiteral())
676             Вызывает Parser.Scanner.SourceError(TEXT("Expected number!"))
677             Возвращает ParseResultError()
680           Записывает в TypeSpecifier->TextureMSNumSamples значение FCString::Atoi(*Elements->String)
683         Если (!Parser.Scanner.MatchToken(EHlslToken::Greater))
685           Вызывает Parser.Scanner.SourceError(TEXT("Expected '>'!"))
686           Возвращает ParseResultError()
689         Объявляет — auto* IdentifierToken = Parser.Scanner.GetCurrentToken();
690         Если (!Parser.Scanner.MatchToken(EHlslToken::Identifier))
692           Вызывает Parser.Scanner.SourceError(TEXT("Expected identifier!"))
693           Возвращает ParseResultError()
696         Записывает в TypeSpecifier->InnerType значение TypeSpecifier->TypeName
697         Записывает в TypeSpecifier->TypeName значение Allocator->Strdup(StreamToken->String)
698         Записывает в FullType->Specifier значение TypeSpecifier
700         Объявляет — auto* Declaration = new(Allocator)AST::FDeclaration(Allocator, IdentifierToken->SourceInfo);
701         Записывает в Declaration->Identifier значение FindOrAddIdentifier(Allocator, SymbolScope, IdentifierToken->String)
703         Вызывает DeclaratorList->Declarations.Add(Declaration)
704         Записывает в *OutDeclaratorList значение DeclaratorList
707         Если (SymbolScope && SymbolScope->Name != nullptr)
709           Вызывает SymbolScope->Symbols.Add(IdentifierToken->String)
712         Возвращает EParseResult::Matched
718 Если (DeclarationFlags & EDF_TEXTURE_SAMPLER_OR_BUFFER)
720   Объявляет — bool bMultiple = ((DeclarationFlags & EDF_MULTIPLE) == EDF_MULTIPLE);
721   Объявляет — bool bInitializer = ((DeclarationFlags & EDF_INITIALIZER) == EDF_INITIALIZER);
722   Объявляет — bool bRegister = ((DeclarationFlags & EDF_REGISTER) == EDF_REGISTER);
724   Объявляет — auto Result = ParseTextureOrBufferSimpleDeclaration(Parser.Scanner, SymbolScope, bMultiple, bInitializer, bRegister, Allocator, &DeclaratorList);
725   Если (Result == EParseResult::Matched)
727     Записывает в *OutDeclaratorList значение DeclaratorList
728     Возвращает EParseResult::Matched
730   Иначе
730     Если (Result == EParseResult::Error)
732       Возвращает ParseResultError()
736 Объявляет — const bool bAllowInitializerList = (DeclarationFlags & EDF_INITIALIZER_LIST) == EDF_INITIALIZER_LIST;
738 Если (Parser.Scanner.MatchToken(EHlslToken::Struct))
740   Объявляет — auto Result = ParseStructDeclaration(Parser, SymbolScope, Allocator, &FullType->Specifier);
741   Если (Result != EParseResult::Matched)
743     Возвращает ParseResultError()
746   Тело цикла — do
748     Объявляет — auto* IdentifierToken = Parser.Scanner.GetCurrentToken();
749     Если (Parser.Scanner.MatchToken(EHlslToken::Identifier))
753       Объявляет — auto* Declaration = new(Allocator) AST::FDeclaration(Allocator, IdentifierToken->SourceInfo);
754       Записывает в Declaration->Identifier значение FindOrAddIdentifier(Allocator, SymbolScope, IdentifierToken->String)
756       Если (ParseDeclarationMultiArrayBracketsAndIndex(Parser.Scanner, SymbolScope, false, Allocator, Declaration) == EParseResult::Error)
758         Возвращает ParseResultError()
761       Если (DeclarationFlags & EDF_INITIALIZER)
763         Если (Parser.Scanner.MatchToken(EHlslToken::Equal))
765           Если (ParseInitializer(Parser.Scanner, SymbolScope, bAllowInitializerList, Allocator, &Declaration->Initializer) != EParseResult::Matched)
767             Вызывает Parser.Scanner.SourceError(TEXT("Invalid initializer\n"))
768             Возвращает ParseResultError()
773       Вызывает DeclaratorList->Declarations.Add(Declaration)
746   Условие продолжения — ((DeclarationFlags & EDF_MULTIPLE) == EDF_MULTIPLE && Parser.Scanner.MatchToken(EHlslToken::Comma))
777   Записывает в *OutDeclaratorList значение DeclaratorList
779 Иначе
781   Объявляет — auto Result = ParseGeneralType(Parser.Scanner, ETF_BUILTIN_NUMERIC | ETF_USER_TYPES | (TypeFlags & ETF_ERROR_IF_NOT_USER_TYPE), SymbolScope, Allocator, &FullType->Specifier);
782   Если (Result == EParseResult::Matched)
784     Объявляет — bool bMatched = false;
785     Тело цикла — do
787       Объявляет — auto* IdentifierToken = Parser.Scanner.GetCurrentToken();
788       Если (Parser.Scanner.MatchToken(EHlslToken::Texture) || Parser.Scanner.MatchToken(EHlslToken::Sampler) || Parser.Scanner.MatchToken(EHlslToken::Buffer))
792       Иначе
792         Если (!Parser.Scanner.MatchToken(EHlslToken::Identifier))
794           Вызывает Parser.Scanner.SetCurrentTokenIndex(OriginalToken)
795           Возвращает EParseResult::NotMatched
798       Объявляет — auto* Declaration = new(Allocator) AST::FDeclaration(Allocator, IdentifierToken->SourceInfo);
799       Записывает в Declaration->Identifier значение FindOrAddIdentifier(Allocator, SymbolScope, IdentifierToken->String)
802       Если (ParseDeclarationMultiArrayBracketsAndIndex(Parser.Scanner, SymbolScope, false, Allocator, Declaration) == EParseResult::Error)
804         Возвращает ParseResultError()
807       Объявляет — bool bSemanticFound = false;
808       Если ((DeclarationFlags & (EDF_REGISTER | EDF_PACKOFFSET | EDF_SEMANTIC | EDF_BITPACK)) != 0)
810         Если (Parser.Scanner.MatchToken(EHlslToken::Colon))
812           Если (ParseColonSpecifier(Parser.Scanner, Allocator, (DeclarationFlags & (EDF_SEMANTIC | EDF_REGISTER | EDF_PACKOFFSET | EDF_BITPACK)), &Declaration->Semantic) != EParseResult::Matched)
814             Вызывает Parser.Scanner.SourceError(TEXT("Expected semantic, register or packoffset!\n"))
815             Возвращает ParseResultError()
817           Записывает в bSemanticFound значение true
821       Если ((DeclarationFlags & EDF_INITIALIZER) && !bSemanticFound)
823         Если (Parser.Scanner.MatchToken(EHlslToken::Equal))
825           Если (ParseInitializer(Parser.Scanner, SymbolScope, bAllowInitializerList, Allocator, &Declaration->Initializer) != EParseResult::Matched)
827             Вызывает Parser.Scanner.SourceError(TEXT("Invalid initializer\n"))
828             Возвращает ParseResultError()
833       Вызывает DeclaratorList->Declarations.Add(Declaration)
785     Условие продолжения — ((DeclarationFlags & EDF_MULTIPLE) == EDF_MULTIPLE && Parser.Scanner.MatchToken(EHlslToken::Comma))
837     Записывает в *OutDeclaratorList значение DeclaratorList
839   Иначе
839     Если (Result == EParseResult::Error)
841       Возвращает ParseResultError()
843     Иначе
843       Если (bCanBeUnmatched && Result == EParseResult::NotMatched)
845         Вызывает Parser.Scanner.SetCurrentTokenIndex(OriginalToken)
846         Возвращает EParseResult::NotMatched
850 Возвращает EParseResult::Matched
```

<a id="sym-947923"></a>

## CrossCompiler::ParseGeneralDeclaration

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 853 · function

```
EParseResult CrossCompiler::ParseGeneralDeclaration(FHlslParser & Parser,FSymbolScope * SymbolScope,FLinearAllocator * Allocator,AST::FDeclaratorList ** OutDeclaration,int32 TypeFlags,int32 DeclarationFlags)
```

AST · строки 853–871

```
855 Объявляет — auto Result = ParseGeneralDeclarationNoSemicolon(Parser, SymbolScope, TypeFlags, DeclarationFlags, Allocator, OutDeclaration);
856 Если (Result == EParseResult::NotMatched || Result == EParseResult::Error)
858   Возвращает Result
861 Если (DeclarationFlags & EDF_SEMICOLON)
863   Если (!Parser.Scanner.MatchToken(EHlslToken::Semicolon))
865     Вызывает Parser.Scanner.SourceError(TEXT("';' expected!\n"))
866     Возвращает ParseResultError()
870 Возвращает EParseResult::Matched
```

<a id="sym-947924"></a>

## CrossCompiler::ParseCBuffer

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 873 · function

```
EParseResult CrossCompiler::ParseCBuffer(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FNode ** OutDeclaration)
```

AST · строки 873–920

```
875 Объявляет — const auto* Token = Parser.Scanner.GetCurrentToken();
876 Если (!Token)
878   Вызывает Parser.Scanner.SourceError(TEXT("Expected '{'!"))
879   Возвращает ParseResultError()
882 Объявляет — auto* CBuffer = new(Allocator) AST::FCBufferDeclaration(Allocator, Token->SourceInfo);
883 Если (Parser.Scanner.MatchToken(EHlslToken::Identifier))
885   Записывает в CBuffer->Name значение Allocator->Strdup(Token->String)
888 Объявляет — bool bFoundRightBrace = false;
889 Если (Parser.Scanner.MatchToken(EHlslToken::LeftBrace))
891   Цикл с условием — while (Parser.Scanner.HasMoreTokens())
893     Если (Parser.Scanner.MatchToken(EHlslToken::RightBrace))
895       Если (Parser.Scanner.MatchToken(EHlslToken::Semicolon))
900       Записывает в *OutDeclaration значение CBuffer
901       Возвращает EParseResult::Matched
904     Объявляет — AST::FDeclaratorList* Declaration = nullptr;
905     Объявляет — auto Result = ParseGeneralDeclaration(Parser, Parser.CurrentScope, Allocator, &Declaration, 0, EDF_CONST_ROW_MAJOR | EDF_SEMICOLON | EDF_TEXTURE_SAMPLER_OR_BUFFER | EDF_PACKOFFSET);
906     Если (Result == EParseResult::Error)
908       Возвращает ParseResultError()
910     Иначе
910       Если (Result == EParseResult::NotMatched)
912         Выходит из ближайшего цикла или switch — break;
914     Вызывает CBuffer->Declarations.Add(Declaration)
918 Вызывает Parser.Scanner.SourceError(TEXT("Expected '}'!"))
919 Возвращает ParseResultError()
```

<a id="sym-947925"></a>

## CrossCompiler::ParseStructBody

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 922 · function

```
EParseResult CrossCompiler::ParseStructBody(FHlslParser & Parser,FSymbolScope * SymbolScope,FLinearAllocator * Allocator,AST::FStructSpecifier * Struct)
```

AST · строки 922–1001

```
924 Вызывает check(SymbolScope != nullptr)
925 Вызывает check(Allocator != nullptr)
926 Вызывает check(Struct != nullptr)
928 Объявляет — bool bFoundRightBrace = false;
929 Цикл с условием — while (Parser.Scanner.HasMoreTokens())
931   Если (Parser.Scanner.MatchToken(EHlslToken::RightBrace))
933     Записывает в bFoundRightBrace значение true
934     Выходит из ближайшего цикла или switch — break;
938   Объявляет — const uint32 OriginalToken = Parser.Scanner.GetCurrentTokenIndex();
939   Объявляет — AST::FDeclaratorList* Declaration = nullptr;
940   Объявляет — EParseResult Result = ParseGeneralDeclarationNoSemicolon(Parser, SymbolScope, 0, EDF_CONST_ROW_MAJOR | EDF_SEMANTIC | EDF_MULTIPLE | EDF_TEXTURE_SAMPLER_OR_BUFFER | EDF_INTERPOLATION | EDF_BITPACK, Allocator, &Declaration);
941   Объявляет — bool bTryMemberFunction = false;
942   Если (Result == EParseResult::Error)
944     Возвращает ParseResultError()
946   Иначе
946     Если (Result == EParseResult::NotMatched)
948       Записывает в bTryMemberFunction значение true
950     Иначе
952       Вызывает check(Result == EParseResult::Matched)
953       Если (Parser.Scanner.MatchToken(EHlslToken::Semicolon))
956         Вызывает Struct->Members.Add(Declaration)
957         Переходит к следующей итерации — continue;
959       Иначе
962         Если (Parser.Scanner.MatchToken(EHlslToken::LeftParenthesis))
964           Вызывает Parser.Scanner.SetCurrentTokenIndex(OriginalToken)
965           Записывает в bTryMemberFunction значение true
970   Если (bTryMemberFunction)
972     Объявляет — CrossCompiler::AST::FNode* Function = nullptr;
973     Объявляет — TLinearArray<AST::FAttribute*> Attributes(Allocator);
974     Записывает в Result значение ParseFunctionDeclaration(Parser, Allocator, Attributes, &Function)
975     Если (Result == EParseResult::Matched)
977       Вызывает Swap(Function->Attributes, Attributes)
978       Вызывает Struct->Members.Add(Function)
979       Переходит к следующей итерации — continue;
981     Иначе
983       Возвращает ParseResultError()
986   Иначе
989     Вызывает check(Result == EParseResult::NotMatched)
990     Выходит из ближайшего цикла или switch — break;
994 Если (!bFoundRightBrace)
996   Вызывает Parser.Scanner.SourceError(TEXT("Expected '}'!"))
997   Возвращает ParseResultError()
1000 Возвращает EParseResult::Matched
```

<a id="sym-947926"></a>

## CrossCompiler::ParseStructDeclaration

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 1003 · function

```
EParseResult CrossCompiler::ParseStructDeclaration(FHlslParser & Parser,FSymbolScope * SymbolScope,FLinearAllocator * Allocator,AST::FTypeSpecifier ** OutTypeSpecifier)
```

AST · строки 1003–1057

```
1005 Объявляет — const auto* Name = Parser.Scanner.GetCurrentToken();
1006 Если (!Name)
1008   Возвращает ParseResultError()
1011 Объявляет — bool bAnonymous = true;
1012 Если (Parser.Scanner.MatchToken(EHlslToken::Identifier))
1014   Записывает в bAnonymous значение false
1015   Вызывает SymbolScope->Add(Name->String)
1018 Объявляет — const TCHAR* Parent = nullptr;
1019 Если (Parser.Scanner.MatchToken(EHlslToken::Colon))
1021   Объявляет — const auto* ParentToken = Parser.Scanner.GetCurrentToken();
1022   Если (!Parser.Scanner.MatchToken(EHlslToken::Identifier))
1024     Вызывает Parser.Scanner.SourceError(TEXT("Identifier expected!\n"))
1025     Возвращает ParseResultError()
1028   Записывает в Parent значение Allocator->Strdup(ParentToken->String)
1031 Объявляет — const bool bForwardDeclaration = !Parser.Scanner.MatchToken(EHlslToken::LeftBrace);
1032 Если (bForwardDeclaration && bAnonymous)
1034   Вызывает Parser.Scanner.SourceError(TEXT("Anonymous struct must have a body definition"))
1035   Возвращает ParseResultError()
1038 Объявляет — auto* Struct = new(Allocator) AST::FStructSpecifier(Allocator, Name->SourceInfo);
1039 Записывает в Struct->ParentName значение Allocator->Strdup(Parent)
1041 Записывает в Struct->Name значение bAnonymous ? nullptr : Allocator->Strdup(Name->String)
1042 Записывает в Struct->bForwardDeclaration значение bForwardDeclaration
1044 Если (!bForwardDeclaration)
1046   Объявляет — const EParseResult Result = ParseStructBody(Parser, SymbolScope, Allocator, Struct);
1047   Если (Result != EParseResult::Matched)
1049     Возвращает Result
1053 Объявляет — auto* TypeSpecifier = new(Allocator) AST::FTypeSpecifier(Allocator, Struct->SourceInfo);
1054 Записывает в TypeSpecifier->Structure значение Struct
1055 Записывает в *OutTypeSpecifier значение TypeSpecifier
1056 Возвращает EParseResult::Matched
```

<a id="sym-947927"></a>

## CrossCompiler::ParseFunctionParameterDeclaration

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 1059 · function

```
EParseResult CrossCompiler::ParseFunctionParameterDeclaration(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FFunction * Function)
```

AST · строки 1059–1103

```
1061 Объявляет — bool bStrictCheck = false;
1064 Объявляет — AST::FDeclaratorList* PrevDeclaration = nullptr;
1066 Цикл с условием — while (Parser.Scanner.HasMoreTokens())
1068   Объявляет — AST::FDeclaratorList* Declaration = nullptr;
1069   Объявляет — auto Result = ParseGeneralDeclaration(Parser, Parser.CurrentScope, Allocator, &Declaration, ETF_USER_TYPES | ETF_ERROR_IF_NOT_USER_TYPE, EDF_CONST_ROW_MAJOR | EDF_IN_OUT | EDF_TEXTURE_SAMPLER_OR_BUFFER | EDF_INITIALIZER | EDF_SEMANTIC | EDF_PRIMITIVE_DATA_TYPE | EDF_INTERPOLATION | EDF_UNIFORM);
1070   Если (Result == EParseResult::NotMatched)
1072     Объявляет — auto* Token = Parser.Scanner.PeekToken();
1073     Если (Token->Token == EHlslToken::RightParenthesis)
1075       Выходит из ближайшего цикла или switch — break;
1078     Вызывает Parser.Scanner.SourceError(TEXT("Unknown type '") + Token->String + TEXT("'!\n"))
1079     Возвращает ParseResultError()
1082   Если (Result == EParseResult::Error)
1084     Возвращает ParseResultError()
1087   Объявляет — auto* Parameter = AST::FParameterDeclarator::CreateFromDeclaratorList(Declaration, Allocator);
1088   Вызывает Function->Parameters.Add(Parameter)
1089   Если (!Parser.Scanner.MatchToken(EHlslToken::Comma))
1091     Выходит из ближайшего цикла или switch — break;
1093   Иначе
1093     Если (Result == EParseResult::NotMatched)
1095       Вызывает Parser.Scanner.SourceError(TEXT("Internal error on function parameter!\n"))
1096       Возвращает ParseResultError()
1099   Записывает в PrevDeclaration значение Declaration
1102 Возвращает EParseResult::Matched
```

<a id="sym-947928"></a>

## CrossCompiler::IsOverloadableOperatorToken

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 1105 · function

```
bool CrossCompiler::IsOverloadableOperatorToken(EHlslToken Token)
```

AST · строки 1105–1154

```
1107 Выбор ветви — switch (Token)
1110   Ветка EHlslToken::Plus
1111   Ветка EHlslToken::PlusEqual
1112   Ветка EHlslToken::Minus
1113   Ветка EHlslToken::MinusEqual
1114   Ветка EHlslToken::Times
1115   Ветка EHlslToken::TimesEqual
1116   Ветка EHlslToken::Div
1117   Ветка EHlslToken::DivEqual
1118   Ветка EHlslToken::Mod
1119   Ветка EHlslToken::ModEqual
1122   Ветка EHlslToken::EqualEqual
1123   Ветка EHlslToken::NotEqual
1124   Ветка EHlslToken::Lower
1125   Ветка EHlslToken::LowerEqual
1126   Ветка EHlslToken::Greater
1127   Ветка EHlslToken::GreaterEqual
1130   Ветка EHlslToken::LowerLower
1131   Ветка EHlslToken::LowerLowerEqual
1132   Ветка EHlslToken::GreaterGreater
1133   Ветка EHlslToken::GreaterGreaterEqual
1134   Ветка EHlslToken::And
1135   Ветка EHlslToken::AndEqual
1136   Ветка EHlslToken::Or
1137   Ветка EHlslToken::OrEqual
1138   Ветка EHlslToken::Xor
1139   Ветка EHlslToken::XorEqual
1140   Ветка EHlslToken::Not
1141   Ветка EHlslToken::Neg
1144   Ветка EHlslToken::Equal
1147   Ветка EHlslToken::PlusPlus
1148   Ветка EHlslToken::MinusMinus
1149     Возвращает true
1151   Ветка default
1152     Возвращает false
```

<a id="sym-947929"></a>

## CrossCompiler::TryParseOverloadableOperator

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 1156 · function

```
const TCHAR * CrossCompiler::TryParseOverloadableOperator(FHlslParser & Parser,FLinearAllocator * Allocator)
```

AST · строки 1156–1190

```
1158 Объявляет — const FHlslToken* Token = Parser.Scanner.GetCurrentToken();
1159 Если (!Token)
1161   Возвращает nullptr
1164 Если (Parser.Scanner.MatchToken(EHlslToken::LeftParenthesis))
1167   Если (!Parser.Scanner.MatchToken(EHlslToken::RightParenthesis))
1169     Вызывает Parser.Scanner.SourceError(TEXT("Missing closing ')' token for invocation operator '()'"))
1170     Возвращает nullptr
1172   Возвращает TEXT("()")
1174 Иначе
1174   Если (Parser.Scanner.MatchToken(EHlslToken::LeftSquareBracket))
1177     Если (!Parser.Scanner.MatchToken(EHlslToken::RightSquareBracket))
1179       Вызывает Parser.Scanner.SourceError(TEXT("Missing closing ']' token for subscript operator '[]'"))
1180       Возвращает nullptr
1182     Возвращает TEXT("[]")
1184   Иначе
1184     Если (IsOverloadableOperatorToken(Token->Token))
1186       Вызывает Parser.Scanner.Advance()
1187       Возвращает Allocator->Strdup(Token->String)
1189 Возвращает nullptr
```

<a id="sym-947930"></a>

## CrossCompiler::ParseFunctionReturnType

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 1192 · function

```
EParseResult CrossCompiler::ParseFunctionReturnType(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FFullySpecifiedType ** OutFullySpecifiedType)
```

AST · строки 1192–1197

```
1194 Объявляет — const int32 TypeFlags = ETF_BUILTIN_NUMERIC | ETF_SAMPLER_TEXTURE_BUFFER | ETF_USER_TYPES | ETF_ERROR_IF_NOT_USER_TYPE | ETF_VOID;
1195 Объявляет — const int32 TemplateTypeFlags = ETF_BUILTIN_NUMERIC | ETF_SAMPLER_TEXTURE_BUFFER | ETF_USER_TYPES | ETF_UNORM;
1196 Возвращает ParseFullType(Parser.Scanner, TypeFlags, TemplateTypeFlags, Parser.CurrentScope, Allocator, OutFullySpecifiedType)
```

<a id="sym-947931"></a>

## CrossCompiler::ParseFunctionDeclarator

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 1199 · function

```
EParseResult CrossCompiler::ParseFunctionDeclarator(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FFunction ** OutFunction,TOptional<FCreateSymbolScope> * OutScope)
```

AST · строки 1199–1315

```
1201 Объявляет — uint32 OriginalToken = Parser.Scanner.GetCurrentTokenIndex();
1202 Объявляет — AST::FFullySpecifiedType* ReturnType = nullptr;
1203 Объявляет — EParseResult Result = ParseFunctionReturnType(Parser, Allocator, &ReturnType);
1204 Если (Result == EParseResult::NotMatched)
1206   Вызывает Parser.Scanner.SetCurrentTokenIndex(OriginalToken)
1207   Возвращает EParseResult::NotMatched
1209 Иначе
1209   Если (Result == EParseResult::Error)
1211     Возвращает Result
1214 Вызывает check(Result == EParseResult::Matched)
1216 Объявляет — const TCHAR* OperatorIdentifier = nullptr;
1217 Объявляет — const FHlslToken* Identifier = nullptr;
1219 Объявляет — auto MatchIdentifierOrOperator = [OriginalToken, Allocator](FHlslParser& Parser, const FHlslToken*& Identifier, const TCHAR*& OperatorIdentifier) -> EParseResult { if (Parser.Scanner.MatchToken(EHlslToken::Operator)) { OperatorIdentifier = TryParseOverloadableOperator(Parser, Allocator); if (!OperatorIdentifier) { Parser.Scanner.SourceError(TEXT("Expected operator token after 'operator' keyword!\n")); return ParseResultError(); } } else if (!Parser.Scanner.MatchToken(EHlslToken::Identifier)) { // This could be an error... But we should allow testing for a global variable before any rash decisions Parser.Scanner.SetCurrentTokenIndex(OriginalToken); return EParseResult::NotMatched; } return EParseResult::Matched; };
1239 Записывает в Identifier значение Parser.Scanner.GetCurrentToken()
1240 Записывает в Result значение MatchIdentifierOrOperator(Parser, Identifier, OperatorIdentifier)
1241 Если (Result != EParseResult::Matched)
1243   Возвращает Result
1247 Объявляет — const FHlslToken* ScopeIdentifier = nullptr;
1248 Если (OperatorIdentifier == nullptr && Parser.Scanner.MatchToken(EHlslToken::ColonColon))
1250   Записывает в ScopeIdentifier значение Identifier
1251   Записывает в Result значение MatchIdentifierOrOperator(Parser, Identifier, OperatorIdentifier)
1252   Если (Result != EParseResult::Matched)
1254     Возвращает Result
1258 Если (!Parser.Scanner.MatchToken(EHlslToken::LeftParenthesis))
1261   Вызывает Parser.Scanner.SetCurrentTokenIndex(OriginalToken)
1262   Возвращает EParseResult::NotMatched
1267 Объявляет — auto* Function = new(Allocator) AST::FFunction(Allocator, Identifier->SourceInfo);
1268 Если (OperatorIdentifier)
1270   Записывает в Function->Identifier значение AST::FIdentifier::New(Allocator, OperatorIdentifier)
1271   Записывает в Function->bIsOperator значение true
1273 Иначе
1275   Записывает в Function->Identifier значение FindOrAddIdentifier(Allocator, Parser.CurrentScope, Identifier->String)
1277 Если (ScopeIdentifier)
1279   Записывает в Function->ScopeIdentifier значение AST::FIdentifier::New(Allocator, ScopeIdentifier->String)
1281 Записывает в Function->ReturnType значение ReturnType
1283 Если (Parser.Scanner.MatchToken(EHlslToken::Void))
1287 Иначе
1287   Если (Parser.Scanner.MatchToken(EHlslToken::RightParenthesis))
1289     Переходит к метке — goto Done;
1291   Иначе
1293     Если (OutScope)
1295       Вызывает OutScope->Emplace(Allocator, &Parser.CurrentScope, FSymbolScope::EType::Function)
1298     Записывает в Result значение ParseFunctionParameterDeclaration(Parser, Allocator, Function)
1299     Если (Result == EParseResult::Error)
1301       Возвращает ParseResultError()
1305 Если (!Parser.Scanner.MatchToken(EHlslToken::RightParenthesis))
1307   Вызывает Parser.Scanner.SourceError(TEXT("')' expected"))
1308   Возвращает ParseResultError()
1311 Операция — Done: *OutFunction = Function;
1314 Возвращает EParseResult::Matched
```

<a id="sym-947932"></a>

## CrossCompiler::ParseFunctionDeclarator::__anoncf5714a40102

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 1220 · function

```
EParseResult CrossCompiler::ParseFunctionDeclarator::__anoncf5714a40102(FHlslParser& Parser, const FHlslToken*& Identifier, const TCHAR*& OperatorIdentifier)
```

Лямбда AST · строки 1220–1237

```
1219 Захват лямбды — [OriginalToken, Allocator]
1221 Если (Parser.Scanner.MatchToken(EHlslToken::Operator))
1223   Записывает в OperatorIdentifier значение TryParseOverloadableOperator(Parser, Allocator)
1224   Если (!OperatorIdentifier)
1226     Вызывает Parser.Scanner.SourceError(TEXT("Expected operator token after 'operator' keyword!\n"))
1227     Возвращает ParseResultError()
1230 Иначе
1230   Если (!Parser.Scanner.MatchToken(EHlslToken::Identifier))
1233     Вызывает Parser.Scanner.SetCurrentTokenIndex(OriginalToken)
1234     Возвращает EParseResult::NotMatched
1236 Возвращает EParseResult::Matched
```

<a id="sym-947933"></a>

## CrossCompiler::ParseStatement

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 1317 · function

```
EParseResult CrossCompiler::ParseStatement(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FNode ** OutStatement)
```

AST · строки 1317–1331

```
1319 Если (MatchPragma(Parser, Allocator, OutStatement))
1321   Возвращает EParseResult::Matched
1324 Объявляет — const auto* Token = Parser.Scanner.PeekToken();
1325 Если (Token && Token->Token == EHlslToken::RightBrace)
1327   Возвращает EParseResult::NotMatched
1330 Возвращает TryStatementRules(Parser, Allocator, OutStatement)
```

<a id="sym-947934"></a>

## CrossCompiler::ParseNamespaceBlock

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 1333 · function

```
EParseResult CrossCompiler::ParseNamespaceBlock(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FNode ** OutStatement)
```

AST · строки 1333–1363

```
1335 Объявляет — const FHlslToken* Token = Parser.Scanner.PeekToken();
1336 Объявляет — const FHlslToken* Token1 = Parser.Scanner.PeekToken(1);
1337 Объявляет — const FHlslToken* Token2 = Parser.Scanner.PeekToken(2);
1339 Если (Token && Token->Token == EHlslToken::Namespace && Token1 && Token1->Token == EHlslToken::Identifier && Token2 && Token2->Token == EHlslToken::LeftBrace)
1343   Объявляет — FCreateSymbolScope NamespaceSymbolScope(Allocator, &Parser.CurrentScope, FSymbolScope::EType::Namespace);
1344   Записывает в Parser.CurrentScope->Name значение *(Token1->String)
1346   Вызывает check(Parser.Scanner.MatchToken(EHlslToken::Namespace))
1347   Вызывает check(Parser.Scanner.MatchToken(EHlslToken::Identifier))
1348   Вызывает check(Parser.Scanner.MatchToken(EHlslToken::LeftBrace))
1350   Тело цикла — do
1352     Объявляет — auto Result = TryTranslationUnit(Parser, Allocator, OutStatement);
1353     Если (Result != EParseResult::Matched)
1355       Возвращает ParseResultError()
1350   Условие продолжения — (!Parser.Scanner.MatchToken(EHlslToken::RightBrace))
1359   Возвращает EParseResult::Matched
1362 Возвращает EParseResult::NotMatched
```

<a id="sym-947935"></a>

## CrossCompiler::ParseStatementBlock

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 1365 · function

```
EParseResult CrossCompiler::ParseStatementBlock(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FNode ** OutStatement)
```

AST · строки 1365–1403

```
1367 Объявляет — FCreateSymbolScope SymbolScope(Allocator, &Parser.CurrentScope, FSymbolScope::EType::Statement);
1368 Объявляет — auto* Block = new(Allocator) AST::FCompoundStatement(Allocator, Parser.Scanner.GetCurrentToken()->SourceInfo);
1370 Объявляет — AST::FNode* PrevStatement = nullptr;
1371 Цикл с условием — while (Parser.Scanner.HasMoreTokens())
1373   Объявляет — AST::FNode* Statement = nullptr;
1374   Объявляет — auto Result = ParseStatement(Parser, Allocator, &Statement);
1375   Если (Result == EParseResult::NotMatched)
1377     Если (Parser.Scanner.MatchToken(EHlslToken::RightBrace))
1379       Записывает в *OutStatement значение Block
1380       Возвращает EParseResult::Matched
1382     Иначе
1384       Вызывает Parser.Scanner.SourceError(TEXT("Statement expected!"))
1385       Выходит из ближайшего цикла или switch — break;
1388   Иначе
1388     Если (Result == EParseResult::Error)
1390       Выходит из ближайшего цикла или switch — break;
1393   Если (Statement)
1395     Вызывает Block->Statements.Add(Statement)
1398   Записывает в PrevStatement значение Statement
1401 Вызывает Parser.Scanner.SourceError(TEXT("'}' expected!"))
1402 Возвращает ParseResultError()
```

<a id="sym-947936"></a>

## CrossCompiler::ParseFunctionStorageSpecifiers

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 1405 · function

```
bool CrossCompiler::ParseFunctionStorageSpecifiers(FHlslParser & Parser,bool & bOutInline,bool & bOutStatic)
```

AST · строки 1405–1435

```
1407 Записывает в bOutInline значение false
1408 Записывает в bOutStatic значение false
1409 Цикл с условием — while (true)
1411   Если (Parser.Scanner.MatchToken(EHlslToken::Inline))
1413     Если (bOutInline)
1415       Вызывает Parser.Scanner.SourceError(TEXT("Duplicate storage qualifier found: 'inline'"))
1416       Возвращает false
1418     Записывает в bOutInline значение true
1420   Иначе
1420     Если (Parser.Scanner.MatchToken(EHlslToken::Static))
1422       Если (bOutStatic)
1424         Вызывает Parser.Scanner.SourceError(TEXT("Duplicate storage qualifier found: 'static'"))
1425         Возвращает false
1427       Записывает в bOutStatic значение true
1429     Иначе
1431       Выходит из ближайшего цикла или switch — break;
1434 Возвращает true
```

<a id="sym-947937"></a>

## CrossCompiler::ParseFunctionDeclaration

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 1437 · function

```
EParseResult CrossCompiler::ParseFunctionDeclaration(FHlslParser & Parser,FLinearAllocator * Allocator,TLinearArray<AST::FAttribute * > & Attributes,AST::FNode ** OutFunction)
```

AST · строки 1437–1521

```
1439 Объявляет — const auto* CurrentToken = Parser.Scanner.GetCurrentToken();
1442 Объявляет — bool bFoundInline = false, bFoundStatic = false;
1443 Если (!ParseFunctionStorageSpecifiers(Parser, bFoundInline, bFoundStatic))
1445   Возвращает ParseResultError()
1451 Объявляет — TOptional<FCreateSymbolScope> FunctionSymbolScope;
1453 Объявляет — AST::FFunction* Function = nullptr;
1454 Объявляет — EParseResult Result = ParseFunctionDeclarator(Parser, Allocator, &Function, &FunctionSymbolScope);
1455 Если (Result == EParseResult::NotMatched)
1457   Если (bFoundInline)
1459     Вызывает Parser.Scanner.SourceError(TEXT("Function declaration expected ('inline' keyword found)"))
1460     Возвращает EParseResult::Error
1463   Возвращает EParseResult::NotMatched
1465 Иначе
1465   Если ( Result == EParseResult::Error)
1467     Возвращает Result
1469 Записывает в Function->bIsStatic значение bFoundStatic
1471 Если (Parser.Scanner.MatchToken(EHlslToken::Semicolon))
1474   Записывает в Function->bIsDefinition значение true
1475   Записывает в *OutFunction значение Function
1476   Возвращает EParseResult::Matched
1478 Иначе
1481   Если (Parser.Scanner.MatchToken(EHlslToken::Colon))
1483     Объявляет — const auto* Semantic = Parser.Scanner.GetCurrentToken();
1484     Если (!Parser.Scanner.MatchToken(EHlslToken::Identifier))
1486       Вызывает Parser.Scanner.SourceError(TEXT("Identifier for semantic expected"))
1487       Возвращает ParseResultError()
1489     Записывает в Function->ReturnSemantic значение new(Allocator) AST::FSemanticSpecifier(Allocator, *Semantic->String, Semantic->SourceInfo)
1492   Если (!Parser.Scanner.MatchToken(EHlslToken::LeftBrace))
1494     Вызывает Parser.Scanner.SourceError(TEXT("'{' expected"))
1495     Возвращает ParseResultError()
1498   Если (Attributes.Num() > 0)
1500     Записывает в Function->Attributes значение Attributes
1503   Объявляет — auto* FunctionDefinition = new(Allocator) AST::FFunctionDefinition(Allocator, CurrentToken->SourceInfo);
1504   Объявляет — AST::FNode* Body = nullptr;
1505   Записывает в Result значение ParseStatementBlock(Parser, Allocator, &Body)
1506   Если (Result == EParseResult::Matched)
1508     Записывает в FunctionDefinition->Body значение (AST::FCompoundStatement*)Body
1509     Записывает в FunctionDefinition->Prototype значение Function
1510     Записывает в *OutFunction значение FunctionDefinition
1513     Если (Parser.CurrentScope && Parser.CurrentScope->Name != nullptr)
1515       Вызывает Parser.CurrentScope->Symbols.Add(FunctionDefinition->Prototype->Identifier->ToString())
1520 Возвращает Result
```

<a id="sym-947938"></a>

## CrossCompiler::ParseLocalDeclaration

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 1523 · function

```
EParseResult CrossCompiler::ParseLocalDeclaration(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FNode ** OutDeclaration)
```

AST · строки 1523–1545

```
1526 Объявляет — const FHlslToken* Token = Parser.Scanner.PeekToken();
1527 Объявляет — const FHlslToken* Token2 = Parser.Scanner.PeekToken(1);
1528 Если (Token && !Token->String.IsEmpty() && Token2 && Token2->Token == EHlslToken::ColonColon)
1530   Объявляет — const FSymbolScope* Namespace = Parser.CurrentScope->GetGlobalScope();
1531   Записывает в Namespace значение Namespace->FindNamespace(*Token->String)
1532   Если (Namespace)
1534     Возвращает EParseResult::NotMatched
1538 Объявляет — AST::FDeclaratorList* List = nullptr;
1539 Объявляет — auto Result = ParseGeneralDeclaration( Parser, Parser.CurrentScope, Allocator, &List, 0, EDF_CONST_ROW_MAJOR | EDF_TEXTURE_SAMPLER_OR_BUFFER | EDF_INITIALIZER | EDF_INITIALIZER_LIST | EDF_SEMICOLON | EDF_MULTIPLE | EDF_STATIC );
1543 Записывает в *OutDeclaration значение List
1544 Возвращает Result
```

<a id="sym-947939"></a>

## CrossCompiler::ParseStaticAssertStatement

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 1547 · function

```
EParseResult CrossCompiler::ParseStaticAssertStatement(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FNode ** OutDeclaration)
```

AST · строки 1547–1604

```
1549 Объявляет — const FHlslToken* StaticAssertToken = Parser.Scanner.PeekToken();
1550 Если (!Parser.Scanner.MatchToken(EHlslToken::StaticAssert))
1552   Возвращает EParseResult::NotMatched
1555 Вызывает check(StaticAssertToken)
1558 Объявляет — AST::FStaticAssertStatement* Statement = new(Allocator) AST::FStaticAssertStatement(Allocator, StaticAssertToken->SourceInfo, StaticAssertToken->String);
1560 Если (!Parser.Scanner.MatchToken(EHlslToken::LeftParenthesis))
1562   Вызывает Parser.Scanner.SourceError(TEXT("'(' expected!\n"))
1563   Возвращает ParseResultError()
1567 Если (ParseExpression(Parser.Scanner, Parser.CurrentScope, 0, Allocator, &Statement->Condition) != EParseResult::Matched)
1569   Вызывает Parser.Scanner.SourceError(TEXT("Expression expected"))
1570   Возвращает ParseResultError()
1574 Если (!Parser.Scanner.MatchToken(EHlslToken::Comma))
1576   Вызывает Parser.Scanner.SourceError(TEXT("',' expected!\n"))
1577   Возвращает ParseResultError()
1580 Объявляет — const FHlslToken* MessageToken = Parser.Scanner.PeekToken();
1581 Если (!Parser.Scanner.MatchToken(EHlslToken::StringConstant))
1583   Вызывает Parser.Scanner.SourceError(TEXT("')' expected!\n"))
1584   Возвращает ParseResultError()
1587 Записывает в Statement->Message значение MessageToken->String
1589 Если (!Parser.Scanner.MatchToken(EHlslToken::RightParenthesis))
1591   Вызывает Parser.Scanner.SourceError(TEXT("')' expected!\n"))
1592   Возвращает ParseResultError()
1595 Если (!Parser.Scanner.MatchToken(EHlslToken::Semicolon))
1597   Вызывает Parser.Scanner.SourceError(TEXT("';' expected!\n"))
1598   Возвращает ParseResultError()
1601 Записывает в *OutDeclaration значение Statement
1603 Возвращает EParseResult::Matched
```

<a id="sym-947940"></a>

## CrossCompiler::ParseC99PragmaStatementBody

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 1606 · function

```
EParseResult CrossCompiler::ParseC99PragmaStatementBody(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FNode ** OutDeclaration)
```

AST · строки 1606–1632

```
1608 Если (!Parser.Scanner.MatchToken(EHlslToken::LeftParenthesis))
1610   Вызывает Parser.Scanner.SourceError(TEXT("'(' expected!\n"))
1611   Возвращает ParseResultError()
1614 Объявляет — const FHlslToken* PragmaArgumentToken = Parser.Scanner.PeekToken();
1615 Если (!Parser.Scanner.MatchToken(EHlslToken::StringConstant))
1617   Вызывает Parser.Scanner.SourceError(TEXT("string constant expected!\n"))
1618   Возвращает ParseResultError()
1621 Объявляет — AST::FC99PragmaStatement* Statement = new(Allocator) AST::FC99PragmaStatement(Allocator, PragmaArgumentToken->SourceInfo, PragmaArgumentToken->String);
1623 Если (!Parser.Scanner.MatchToken(EHlslToken::RightParenthesis))
1625   Вызывает Parser.Scanner.SourceError(TEXT("')' expected!\n"))
1626   Возвращает ParseResultError()
1629 Записывает в *OutDeclaration значение Statement
1631 Возвращает EParseResult::Matched
```

<a id="sym-947941"></a>

## CrossCompiler::ParseC99PragmaStatement

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 1634 · function

```
EParseResult CrossCompiler::ParseC99PragmaStatement(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FNode ** OutDeclaration)
```

AST · строки 1634–1641

```
1636 Если (!Parser.Scanner.MatchToken(EHlslToken::C99Pragma))
1638   Возвращает EParseResult::NotMatched
1640 Возвращает ParseC99PragmaStatementBody(Parser, Allocator, OutDeclaration)
```

<a id="sym-947942"></a>

## CrossCompiler::ParseGlobalVariableDeclaration

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 1643 · function

```
EParseResult CrossCompiler::ParseGlobalVariableDeclaration(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FNode ** OutDeclaration)
```

AST · строки 1643–1652

```
1645 Объявляет — AST::FDeclaratorList* List = nullptr;
1646 Объявляет — auto Result = ParseGeneralDeclaration( Parser, Parser.CurrentScope, Allocator, &List, ETF_USER_TYPES | ETF_ERROR_IF_NOT_USER_TYPE, EDF_CONST_ROW_MAJOR | EDF_STATIC | EDF_SHARED | EDF_TEXTURE_SAMPLER_OR_BUFFER | EDF_INITIALIZER | EDF_INITIALIZER_LIST | EDF_SEMICOLON | EDF_MULTIPLE | EDF_UNIFORM | EDF_INTERPOLATION | EDF_REGISTER | EDF_PACKOFFSET );
1650 Записывает в *OutDeclaration значение List
1651 Возвращает Result
```

<a id="sym-947943"></a>

## CrossCompiler::ParseReturnStatement

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 1654 · function

```
EParseResult CrossCompiler::ParseReturnStatement(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FNode ** OutStatement)
```

AST · строки 1654–1678

```
1656 Объявляет — auto* Statement = new(Allocator) AST::FJumpStatement(Allocator, AST::EJumpType::Return, Parser.Scanner.GetCurrentToken()->SourceInfo);
1658 Если (Parser.Scanner.MatchToken(EHlslToken::Semicolon))
1660   Записывает в *OutStatement значение Statement
1661   Возвращает EParseResult::Matched
1664 Если (ParseExpression(Parser.Scanner, Parser.CurrentScope, EEF_ALLOW_ASSIGNMENT, Allocator, &Statement->OptionalExpression) != EParseResult::Matched)
1666   Вызывает Parser.Scanner.SourceError(TEXT("Expression expected"))
1667   Возвращает ParseResultError()
1670 Если (!Parser.Scanner.MatchToken(EHlslToken::Semicolon))
1672   Вызывает Parser.Scanner.SourceError(TEXT("';' expected"))
1673   Возвращает ParseResultError()
1676 Записывает в *OutStatement значение Statement
1677 Возвращает EParseResult::Matched
```

<a id="sym-947944"></a>

## CrossCompiler::ParseDoStatement

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 1680 · function

```
EParseResult CrossCompiler::ParseDoStatement(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FNode ** OutStatement)
```

AST · строки 1680–1727

```
1682 Объявляет — FCreateSymbolScope SymbolScope(Allocator, &Parser.CurrentScope, FSymbolScope::EType::Do);
1683 Объявляет — const auto* Token = Parser.Scanner.GetCurrentToken();
1684 Объявляет — AST::FNode* Body = nullptr;
1685 Объявляет — auto Result = ParseStatement(Parser, Allocator, &Body);
1686 Если (Result != EParseResult::Matched)
1688   Возвращает ParseResultError()
1691 Если (!Parser.Scanner.MatchToken(EHlslToken::While))
1693   Вызывает Parser.Scanner.SourceError(TEXT("'while' expected"))
1694   Возвращает ParseResultError()
1697 Если (!Parser.Scanner.MatchToken(EHlslToken::LeftParenthesis))
1699   Вызывает Parser.Scanner.SourceError(TEXT("'(' expected"))
1700   Возвращает ParseResultError()
1703 Объявляет — AST::FExpression* ConditionExpression = nullptr;
1704 Если (ParseExpression(Parser.Scanner, Parser.CurrentScope, EEF_ALLOW_ASSIGNMENT, Allocator, &ConditionExpression) != EParseResult::Matched)
1706   Вызывает Parser.Scanner.SourceError(TEXT("Expression expected"))
1707   Возвращает ParseResultError()
1710 Если (!Parser.Scanner.MatchToken(EHlslToken::RightParenthesis))
1712   Вызывает Parser.Scanner.SourceError(TEXT("')' expected"))
1713   Возвращает ParseResultError()
1716 Если (!Parser.Scanner.MatchToken(EHlslToken::Semicolon))
1718   Вызывает Parser.Scanner.SourceError(TEXT("';' expected"))
1719   Возвращает ParseResultError()
1722 Объявляет — auto* DoWhile = new(Allocator) AST::FIterationStatement(Allocator, Token->SourceInfo, AST::EIterationType::DoWhile);
1723 Записывает в DoWhile->Condition значение ConditionExpression
1724 Записывает в DoWhile->Body значение Body
1725 Записывает в *OutStatement значение DoWhile
1726 Возвращает EParseResult::Matched
```

<a id="sym-947945"></a>

## CrossCompiler::ParseWhileStatement

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 1729 · function

```
EParseResult CrossCompiler::ParseWhileStatement(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FNode ** OutStatement)
```

AST · строки 1729–1764

```
1731 Объявляет — FCreateSymbolScope SymbolScope(Allocator, &Parser.CurrentScope, FSymbolScope::EType::While);
1732 Объявляет — const auto* Token = Parser.Scanner.GetCurrentToken();
1733 Если (!Parser.Scanner.MatchToken(EHlslToken::LeftParenthesis))
1735   Вызывает Parser.Scanner.SourceError(TEXT("'(' expected"))
1736   Возвращает ParseResultError()
1739 Объявляет — AST::FExpression* ConditionExpression = nullptr;
1740 Если (ParseExpression(Parser.Scanner, Parser.CurrentScope, EEF_ALLOW_ASSIGNMENT, Allocator, &ConditionExpression) != EParseResult::Matched)
1742   Вызывает Parser.Scanner.SourceError(TEXT("Expression expected"))
1743   Возвращает ParseResultError()
1746 Если (!Parser.Scanner.MatchToken(EHlslToken::RightParenthesis))
1748   Вызывает Parser.Scanner.SourceError(TEXT("')' expected"))
1749   Возвращает ParseResultError()
1752 Объявляет — AST::FNode* Body = nullptr;
1753 Объявляет — auto Result = ParseStatement(Parser, Allocator, &Body);
1754 Если (Result != EParseResult::Matched)
1756   Возвращает ParseResultError()
1759 Объявляет — auto* While = new(Allocator) AST::FIterationStatement(Allocator, Token->SourceInfo, AST::EIterationType::While);
1760 Записывает в While->Condition значение ConditionExpression
1761 Записывает в While->Body значение Body
1762 Записывает в *OutStatement значение While
1763 Возвращает EParseResult::Matched
```

<a id="sym-947946"></a>

## CrossCompiler::ParseForStatement

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 1766 · function

```
EParseResult CrossCompiler::ParseForStatement(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FNode ** OutStatement)
```

AST · строки 1766–1867

```
1768 Объявляет — FCreateSymbolScope SymbolScope(Allocator, &Parser.CurrentScope, FSymbolScope::EType::For);
1769 Объявляет — const auto* Token = Parser.Scanner.GetCurrentToken();
1770 Если (!Parser.Scanner.MatchToken(EHlslToken::LeftParenthesis))
1772   Вызывает Parser.Scanner.SourceError(TEXT("Expected '('!\n"))
1773   Возвращает ParseResultError()
1776 Объявляет — AST::FNode* InitExpression = nullptr;
1777 Если (Parser.Scanner.MatchToken(EHlslToken::Semicolon))
1781 Иначе
1783   Объявляет — auto OriginalToken = Parser.Scanner.GetCurrentTokenIndex();
1784   Объявляет — auto Result = ParseLocalDeclaration(Parser, Allocator, &InitExpression);
1785   Если (Result == EParseResult::Error)
1787     Вызывает Parser.Scanner.SourceError(TEXT("Expected expression or declaration!\n"))
1788     Возвращает ParseResultError()
1790   Иначе
1790     Если (Result == EParseResult::NotMatched)
1792       Вызывает Parser.Scanner.SetCurrentTokenIndex(OriginalToken)
1793       Объявляет — AST::FExpression* Expr = nullptr;
1794       Записывает в Result значение ParseExpressionList2(Parser.Scanner, Parser.CurrentScope, Allocator, AST::FExpressionList::EType::FreeForm, &Expr)
1795       Если (Result == EParseResult::Error)
1797         Вызывает Parser.Scanner.SourceError(TEXT("Expected expression or declaration!\n"))
1798         Возвращает ParseResultError()
1800       Записывает в InitExpression значение Expr
1802       Объявляет — AST::FExpression* ConditionExpression = nullptr;
1803       Если (!Parser.Scanner.MatchToken(EHlslToken::Semicolon))
1805         Вызывает Parser.Scanner.SourceError(TEXT("Expected ';'!\n"))
1806         Возвращает ParseResultError()
1811 Объявляет — AST::FExpression* ConditionExpression = nullptr;
1812 Если (Parser.Scanner.MatchToken(EHlslToken::Semicolon))
1816 Иначе
1818   Объявляет — auto Result = ParseExpressionList2(Parser.Scanner, Parser.CurrentScope, Allocator, AST::FExpressionList::EType::FreeForm, &ConditionExpression);
1819   Если (Result == EParseResult::Error)
1821     Вызывает Parser.Scanner.SourceError(TEXT("Expected expression or declaration!\n"))
1822     Возвращает ParseResultError()
1825   Если (!Parser.Scanner.MatchToken(EHlslToken::Semicolon))
1827     Вызывает Parser.Scanner.SourceError(TEXT("Expected ';'!\n"))
1828     Возвращает ParseResultError()
1832 Объявляет — AST::FExpression* RestExpression = nullptr;
1833 Если (Parser.Scanner.MatchToken(EHlslToken::RightParenthesis))
1837 Иначе
1839   Объявляет — auto Result = ParseExpressionList2(Parser.Scanner, Parser.CurrentScope, Allocator, AST::FExpressionList::EType::FreeForm, &RestExpression);
1840   Если (Result == EParseResult::Error)
1842     Вызывает Parser.Scanner.SourceError(TEXT("Expected expression or declaration!\n"))
1843     Возвращает ParseResultError()
1846   Если (!Parser.Scanner.MatchToken(EHlslToken::RightParenthesis))
1848     Вызывает Parser.Scanner.SourceError(TEXT("Expected ')'!\n"))
1849     Возвращает ParseResultError()
1853 Объявляет — AST::FNode* Body = nullptr;
1854 Объявляет — auto Result = ParseStatement(Parser, Allocator, &Body);
1855 Если (Result != EParseResult::Matched)
1857   Возвращает ParseResultError()
1860 Объявляет — auto* For = new(Allocator) AST::FIterationStatement(Allocator, Token->SourceInfo, AST::EIterationType::For);
1861 Записывает в For->InitStatement значение InitExpression
1862 Записывает в For->Condition значение ConditionExpression
1863 Записывает в For->RestExpression значение RestExpression
1864 Записывает в For->Body значение Body
1865 Записывает в *OutStatement значение For
1866 Возвращает EParseResult::Matched
```

<a id="sym-947947"></a>

## CrossCompiler::ParseIfStatement

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 1869 · function

```
EParseResult CrossCompiler::ParseIfStatement(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FNode ** OutStatement)
```

AST · строки 1869–1910

```
1871 Объявляет — FCreateSymbolScope SymbolScope(Allocator, &Parser.CurrentScope, FSymbolScope::EType::If);
1873 Объявляет — auto* Statement = new(Allocator) AST::FSelectionStatement(Allocator, Parser.Scanner.GetCurrentToken()->SourceInfo);
1875 Если (!Parser.Scanner.MatchToken(EHlslToken::LeftParenthesis))
1877   Вызывает Parser.Scanner.SourceError(TEXT("'(' expected"))
1878   Возвращает ParseResultError()
1881 Если (ParseExpression(Parser.Scanner, Parser.CurrentScope, EEF_ALLOW_ASSIGNMENT, Allocator, &Statement->Condition) != EParseResult::Matched)
1883   Вызывает Parser.Scanner.SourceError(TEXT("Expression expected"))
1884   Возвращает ParseResultError()
1887 Если (!Parser.Scanner.MatchToken(EHlslToken::RightParenthesis))
1889   Вызывает Parser.Scanner.SourceError(TEXT("')' expected"))
1890   Возвращает ParseResultError()
1893 Если (ParseStatement(Parser, Allocator, &Statement->ThenStatement) != EParseResult::Matched)
1895   Вызывает Parser.Scanner.SourceError(TEXT("Statement expected"))
1896   Возвращает ParseResultError()
1899 Если (Parser.Scanner.MatchToken(EHlslToken::Else))
1901   Если (ParseStatement(Parser, Allocator, &Statement->ElseStatement) != EParseResult::Matched)
1903     Вызывает Parser.Scanner.SourceError(TEXT("Statement expected"))
1904     Возвращает ParseResultError()
1908 Записывает в *OutStatement значение Statement
1909 Возвращает EParseResult::Matched
```

<a id="sym-947948"></a>

## CrossCompiler::ParseAttributeArgList

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 1912 · function

```
EParseResult CrossCompiler::ParseAttributeArgList(FHlslScanner & Scanner,FSymbolScope * SymbolScope,FLinearAllocator * Allocator,AST::FAttribute * OutAttribute)
```

AST · строки 1912–1956

```
1914 Цикл с условием — while (Scanner.HasMoreTokens())
1916   Объявляет — const auto* Token = Scanner.PeekToken();
1917   Если (Scanner.MatchToken(EHlslToken::RightParenthesis))
1919     Возвращает EParseResult::Matched
1922   Объявляет — bool bMultiple = false;
1923   Тело цикла — do
1925     Записывает в bMultiple значение false
1926     Записывает в Token значение Scanner.PeekToken()
1927     Если (Scanner.MatchToken(EHlslToken::StringConstant))
1929       Объявляет — auto* Arg = new(Allocator) AST::FAttributeArgument(Allocator, Token->SourceInfo);
1930       Записывает в Arg->StringArgument значение Allocator->Strdup(Token->String)
1931       Вызывает OutAttribute->Arguments.Add(Arg)
1933     Иначе
1935       Объявляет — AST::FExpression* Expression = nullptr;
1936       Объявляет — EParseResult Result = ParseExpression(Scanner, SymbolScope, 0, Allocator, &Expression);
1937       Если (Result != EParseResult::Matched)
1939         Вызывает Scanner.SourceError(TEXT("Incorrect attribute expression!\n"))
1940         Возвращает ParseResultError()
1942       Объявляет — auto* Arg = new(Allocator) AST::FAttributeArgument(Allocator, Token->SourceInfo);
1943       Записывает в Arg->ExpressionArgument значение Expression
1944       Вызывает OutAttribute->Arguments.Add(Arg)
1947     Если (Scanner.MatchToken(EHlslToken::Comma))
1949       Записывает в bMultiple значение true
1923   Условие продолжения — (bMultiple)
1955 Возвращает ParseResultError()
```

<a id="sym-947949"></a>

## CrossCompiler::TryParseAttribute

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 1958 · function

```
EParseResult CrossCompiler::TryParseAttribute(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FAttribute ** OutAttribute)
```

AST · строки 1958–1993

```
1960 Объявляет — const auto* Token = Parser.Scanner.GetCurrentToken();
1961 Если (Parser.Scanner.MatchToken(EHlslToken::LeftSquareBracket))
1963   Объявляет — auto* Identifier = Parser.Scanner.GetCurrentToken();
1964   Если (!Parser.Scanner.MatchToken(EHlslToken::Identifier))
1966     Вызывает Parser.Scanner.SourceError(TEXT("Incorrect attribute\n"))
1967     Возвращает ParseResultError()
1970   Объявляет — auto* Attribute = new(Allocator) AST::FAttribute(Allocator, Token->SourceInfo, Allocator->Strdup(Identifier->String));
1972   Если (Parser.Scanner.MatchToken(EHlslToken::LeftParenthesis))
1974     Объявляет — auto Result = ParseAttributeArgList(Parser.Scanner, Parser.CurrentScope, Allocator, Attribute);
1975     Если (Result != EParseResult::Matched)
1977       Вызывает Parser.Scanner.SourceError(TEXT("Incorrect attribute! Expected ')'.\n"))
1978       Возвращает ParseResultError()
1982   Если (!Parser.Scanner.MatchToken(EHlslToken::RightSquareBracket))
1984     Вызывает Parser.Scanner.SourceError(TEXT("Incorrect attribute\n"))
1985     Возвращает ParseResultError()
1988   Записывает в *OutAttribute значение Attribute
1989   Возвращает EParseResult::Matched
1992 Возвращает EParseResult::NotMatched
```

<a id="sym-947950"></a>

## CrossCompiler::ParseSwitchBody

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 1995 · function

```
EParseResult CrossCompiler::ParseSwitchBody(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FSwitchBody ** OutBody)
```

AST · строки 1995–2125

```
1997 Объявляет — const auto* Token = Parser.Scanner.GetCurrentToken();
1999 Если (!Parser.Scanner.MatchToken(EHlslToken::LeftBrace))
2001   Вызывает Parser.Scanner.SourceError(TEXT("'{' expected"))
2002   Возвращает ParseResultError()
2005 Объявляет — auto* Body = new(Allocator) AST::FSwitchBody(Allocator, Token->SourceInfo);
2008 Если (Parser.Scanner.MatchToken(EHlslToken::RightBrace))
2010   Записывает в *OutBody значение Body
2011   Возвращает EParseResult::Matched
2014 Записывает в Body->CaseList значение new(Allocator) AST::FCaseStatementList(Allocator, Token->SourceInfo)
2016 Объявляет — bool bDefaultFound = false;
2017 Цикл с условием — while (Parser.Scanner.HasMoreTokens())
2019   Записывает в Token значение Parser.Scanner.GetCurrentToken()
2020   Если (Parser.Scanner.MatchToken(EHlslToken::RightBrace))
2022     Выходит из ближайшего цикла или switch — break;
2025   Объявляет — auto* Labels = new(Allocator) AST::FCaseLabelList(Allocator, Token->SourceInfo);
2026   Объявляет — auto* CaseStatement = new(Allocator) AST::FCaseStatement(Allocator, Token->SourceInfo, Labels);
2029   Объявляет — bool bLabelFound = false;
2030   Тело цикла — do
2032     Записывает в bLabelFound значение false
2033     Объявляет — AST::FCaseLabel* Label = nullptr;
2034     Записывает в Token значение Parser.Scanner.GetCurrentToken()
2035     Если (Parser.Scanner.MatchToken(EHlslToken::Default))
2037       Если (bDefaultFound)
2039         Вызывает Parser.Scanner.SourceError(TEXT("'default' found twice on switch() statement!"))
2040         Возвращает ParseResultError()
2043       Если (!Parser.Scanner.MatchToken(EHlslToken::Colon))
2045         Вызывает Parser.Scanner.SourceError(TEXT("':' expected"))
2046         Возвращает ParseResultError()
2049       Записывает в Label значение new(Allocator) AST::FCaseLabel(Allocator, Token->SourceInfo, nullptr)
2050       Записывает в bDefaultFound значение true
2051       Записывает в bLabelFound значение true
2053     Иначе
2053       Если (Parser.Scanner.MatchToken(EHlslToken::Case))
2055         Объявляет — AST::FExpression* CaseExpression = nullptr;
2056         Если (ParseExpression(Parser.Scanner, Parser.CurrentScope, EEF_ALLOW_ASSIGNMENT, Allocator, &CaseExpression) != EParseResult::Matched)
2058           Вызывает Parser.Scanner.SourceError(TEXT("Expression expected on case label!"))
2059           Возвращает ParseResultError()
2062         Если (!Parser.Scanner.MatchToken(EHlslToken::Colon))
2064           Вызывает Parser.Scanner.SourceError(TEXT("':' expected"))
2065           Возвращает ParseResultError()
2068         Записывает в Label значение new(Allocator) AST::FCaseLabel(Allocator, Token->SourceInfo, CaseExpression)
2069         Записывает в bLabelFound значение true
2072     Если (Label)
2074       Вызывает CaseStatement->Labels->Labels.Add(Label)
2030   Условие продолжения — (bLabelFound)
2080   Записывает в Token значение Parser.Scanner.GetCurrentToken()
2081   Объявляет — bool bMatchedOnce = false;
2082   Цикл с условием — while (Parser.Scanner.HasMoreTokens())
2084     Объявляет — auto* Peek = Parser.Scanner.PeekToken();
2085     Если (!Peek)
2087       Выходит из ближайшего цикла или switch — break;
2089     Иначе
2089       Если (Peek->Token == EHlslToken::RightBrace)
2092         Выходит из ближайшего цикла или switch — break;
2094       Иначе
2094         Если (Peek->Token == EHlslToken::Case || Peek->Token == EHlslToken::Default)
2097           Выходит из ближайшего цикла или switch — break;
2099         Иначе
2101           Объявляет — AST::FNode* Statement = nullptr;
2102           Объявляет — auto Result = ParseStatement(Parser, Allocator, &Statement);
2103           Если (Result == EParseResult::Error)
2105             Возвращает ParseResultError()
2107           Иначе
2107             Если (Result == EParseResult::NotMatched)
2109               Вызывает Parser.Scanner.SourceError(TEXT("Internal Error parsing statment inside case list"))
2110               Возвращает ParseResultError()
2113             Иначе
2113               Если (Statement != nullptr)
2115                 Вызывает CaseStatement->Statements.Add(Statement)
2120   Вызывает Body->CaseList->Cases.Add(CaseStatement)
2123 Записывает в *OutBody значение Body
2124 Возвращает EParseResult::Matched
```

<a id="sym-947951"></a>

## CrossCompiler::ParseSwitchStatement

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 2127 · function

```
EParseResult CrossCompiler::ParseSwitchStatement(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FNode ** OutStatement)
```

AST · строки 2127–2159

```
2129 Объявляет — const auto* Token = Parser.Scanner.GetCurrentToken();
2130 Если (!Parser.Scanner.MatchToken(EHlslToken::LeftParenthesis))
2132   Вызывает Parser.Scanner.SourceError(TEXT("'(' expected"))
2133   Возвращает ParseResultError()
2136 Объявляет — AST::FExpression* Condition = nullptr;
2137 Если (ParseExpression(Parser.Scanner, Parser.CurrentScope, 0, Allocator, &Condition) != EParseResult::Matched)
2139   Вызывает Parser.Scanner.SourceError(TEXT("Expression expected"))
2140   Возвращает ParseResultError()
2143 Если (!Parser.Scanner.MatchToken(EHlslToken::RightParenthesis))
2145   Вызывает Parser.Scanner.SourceError(TEXT("')' expected"))
2146   Возвращает ParseResultError()
2149 Объявляет — AST::FSwitchBody* Body = nullptr;
2150 Если (ParseSwitchBody(Parser, Allocator, &Body) != EParseResult::Matched)
2152   Возвращает ParseResultError()
2155 Объявляет — auto* Switch = new(Allocator) AST::FSwitchStatement(Allocator, Token->SourceInfo, Condition, Body);
2156 Записывает в *OutStatement значение Switch
2158 Возвращает EParseResult::Matched
```

<a id="sym-947952"></a>

## CrossCompiler::ParseExpressionStatement

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 2161 · function

```
EParseResult CrossCompiler::ParseExpressionStatement(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FNode ** OutStatement)
```

AST · строки 2161–2177

```
2163 Объявляет — auto OriginalToken = Parser.Scanner.GetCurrentTokenIndex();
2164 Объявляет — auto* Statement = new(Allocator) AST::FExpressionStatement(Allocator, nullptr, Parser.Scanner.GetCurrentToken()->SourceInfo);
2165 Если (ParseExpression(Parser.Scanner, Parser.CurrentScope, EEF_ALLOW_ASSIGNMENT, Allocator, &Statement->Expression) == EParseResult::Matched)
2168   Если (Parser.Scanner.MatchToken(EHlslToken::Semicolon) || Parser.Scanner.MatchToken(EHlslToken::Comma))
2170     Записывает в *OutStatement значение Statement
2171     Возвращает EParseResult::Matched
2175 Вызывает Parser.Scanner.SetCurrentTokenIndex(OriginalToken)
2176 Возвращает EParseResult::NotMatched
```

<a id="sym-947953"></a>

## CrossCompiler::ParseEmptyStatement

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 2179 · function

```
EParseResult CrossCompiler::ParseEmptyStatement(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FNode ** OutStatement)
```

AST · строки 2179–2185

```
2181 Вызывает check(*OutStatement == nullptr)
2184 Возвращает EParseResult::Matched
```

<a id="sym-947954"></a>

## CrossCompiler::ParseBreakStatement

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 2187 · function

```
EParseResult CrossCompiler::ParseBreakStatement(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FNode ** OutStatement)
```

AST · строки 2187–2200

```
2189 Вызывает check(*OutStatement == nullptr)
2191 Объявляет — auto* Statement = new(Allocator) AST::FJumpStatement(Allocator, AST::EJumpType::Break, Parser.Scanner.PeekToken(-1)->SourceInfo);
2193 Если (Parser.Scanner.MatchToken(EHlslToken::Semicolon))
2195   Записывает в *OutStatement значение Statement
2196   Возвращает EParseResult::Matched
2199 Возвращает ParseResultError()
```

<a id="sym-947955"></a>

## CrossCompiler::ParseContinueStatement

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 2202 · function

```
EParseResult CrossCompiler::ParseContinueStatement(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FNode ** OutStatement)
```

AST · строки 2202–2215

```
2204 Вызывает check(*OutStatement == nullptr)
2206 Объявляет — auto* Statement = new(Allocator) AST::FJumpStatement(Allocator, AST::EJumpType::Continue, Parser.Scanner.PeekToken(-1)->SourceInfo);
2208 Если (Parser.Scanner.MatchToken(EHlslToken::Semicolon))
2210   Записывает в *OutStatement значение Statement
2211   Возвращает EParseResult::Matched
2214 Возвращает ParseResultError()
```

<a id="sym-947956"></a>

## CrossCompiler::ParseTypedef

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 2217 · function

```
EParseResult CrossCompiler::ParseTypedef(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FNode ** OutNode)
```

AST · строки 2217–2263

```
2219 Если (!Parser.Scanner.MatchToken(EHlslToken::Typedef))
2221   Возвращает EParseResult::NotMatched
2224 Объявляет — EParseResult Result = ParseGlobalVariableDeclaration(Parser, Allocator, OutNode);
2225 Если (Result == EParseResult::Matched)
2227   Если (*OutNode)
2229     Объявляет — CrossCompiler::AST::FDeclaratorList* DeclList = (*OutNode)->AsDeclaratorList();
2230     Если (DeclList)
2232       Записывает в DeclList->bTypedef значение true
2233       Перебор — for (auto* DeclNode : DeclList->Declarations)
2235         Объявляет — CrossCompiler::AST::FDeclaration* Decl = DeclNode->AsDeclaration();
2236         Если (Decl)
2238           Если (Decl->Identifier && Decl->Identifier->Len())
2240             Вызывает Parser.CurrentScope->Add(Decl->Identifier->GetData())
2243         Иначе
2245           Вызывает Parser.Scanner.SourceError(TEXT("Internal error on typedef declaration"))
2249     Иначе
2251       Вызывает Parser.Scanner.SourceError(TEXT("Internal error parsing typedef declarator list"))
2252       Возвращает EParseResult::Error
2255   Иначе
2257     Вызывает Parser.Scanner.SourceError(TEXT("Internal error parsing typedef with null node"))
2258     Возвращает EParseResult::Error
2262 Возвращает EParseResult::Matched
```

<a id="sym-947957"></a>

## CrossCompiler::MatchConstantBufferNoTemplate

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 2265 · function

```
bool CrossCompiler::MatchConstantBufferNoTemplate(FHlslParser & Parser)
```

AST · строки 2265–2279

```
2267 Объявляет — const FHlslToken* Peek = Parser.Scanner.PeekToken();
2268 Если (Peek && Peek->Token == EHlslToken::ConstantBuffer)
2270   Объявляет — const FHlslToken* Peek1 = Parser.Scanner.PeekToken(1);
2271   Если (!Peek1 || Peek1->Token != EHlslToken::Lower)
2274     Возвращает Parser.Scanner.MatchToken(EHlslToken::ConstantBuffer)
2278 Возвращает false
```

<a id="sym-947958"></a>

## CrossCompiler::PrintDiagnosticTokenStream

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 2282 · function

```
FString CrossCompiler::PrintDiagnosticTokenStream(const FHlslScanner & Scanner,int32 Count)
```

AST · строки 2282–2295

```
2284 Объявляет — const FHlslToken* Token = nullptr;
2285 Объявляет — FString OutString;
2286 Цикл — for (int32 TokenIndex = 0; TokenIndex < Count && (Token = Scanner.PeekToken(TokenIndex)) != nullptr; ++TokenIndex)
2288   Если (TokenIndex > 0)
2290     Обновляет OutString операцией += с TCHAR(' ')
2292   Обновляет OutString операцией += с Token->String
2294 Возвращает OutString
```

<a id="sym-947959"></a>

## CrossCompiler::TryTranslationUnit

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 2297 · function

```
EParseResult CrossCompiler::TryTranslationUnit(FHlslParser & Parser,FLinearAllocator * Allocator,AST::FNode ** OutNode)
```

AST · строки 2297–2387

```
2299 Если (MatchPragma(Parser, Allocator, OutNode))
2301   Возвращает EParseResult::Matched
2304 Если (Parser.Scanner.MatchToken(EHlslToken::CBuffer) || MatchConstantBufferNoTemplate(Parser))
2306   Объявляет — auto Result = ParseCBuffer(Parser, Allocator, OutNode);
2307   Если (Result == EParseResult::Error || Result == EParseResult::Matched)
2309     Возвращает Result
2314 Объявляет — TLinearArray<AST::FAttribute*> Attributes(Allocator);
2315 Цикл с условием — while (Parser.Scanner.HasMoreTokens())
2317   Объявляет — const auto* Peek = Parser.Scanner.GetCurrentToken();
2318   Если (Peek->Token == EHlslToken::LeftSquareBracket)
2320     Объявляет — AST::FAttribute* Attribute = nullptr;
2321     Объявляет — auto Result = TryParseAttribute(Parser, Allocator, &Attribute);
2322     Если (Result == EParseResult::Matched)
2324       Вызывает Attributes.Add(Attribute)
2325       Переходит к следующей итерации — continue;
2327     Иначе
2327       Если (Result == EParseResult::Error)
2329         Возвращает ParseResultError()
2333   Выходит из ближайшего цикла или switch — break;
2336 Объявляет — const CrossCompiler::FHlslToken* Peek = Parser.Scanner.GetCurrentToken();
2337 Если (!Peek)
2339   Возвращает ParseResultError()
2342 Объявляет — auto Result = ParseTypedef(Parser, Allocator, OutNode);
2343 Если (Result == EParseResult::Error || Result == EParseResult::Matched)
2345   Возвращает Result
2348 Записывает в Result значение ParseFunctionDeclaration(Parser, Allocator, Attributes, OutNode)
2349 Если (Result == EParseResult::Error || Result == EParseResult::Matched)
2351   Возвращает Result
2354 Записывает в Result значение ParseGlobalVariableDeclaration(Parser, Allocator, OutNode)
2355 Если (Result == EParseResult::Error || Result == EParseResult::Matched)
2357   Возвращает Result
2360 Записывает в Result значение ParseStaticAssertStatement(Parser, Allocator, OutNode)
2361 Если (Result == EParseResult::Error || Result == EParseResult::Matched)
2363   Возвращает Result
2366 Записывает в Result значение ParseC99PragmaStatement(Parser, Allocator, OutNode)
2367 Если (Result == EParseResult::Error || Result == EParseResult::Matched)
2369   Возвращает Result
2372 Записывает в Result значение ParseNamespaceBlock(Parser, Allocator, OutNode)
2373 Если (Result == EParseResult::Error || Result == EParseResult::Matched)
2375   Возвращает Result
2379 Если (Parser.Scanner.MatchToken(EHlslToken::Semicolon))
2381   Возвращает EParseResult::Ignore
2384 Объявляет — constexpr int32 kTokenLookAheadForError = 10;
2385 Вызывает Parser.Scanner.SourceError(FString::Printf(TEXT("Unable to match rule! [Token stream: \"%s\"]"), *PrintDiagnosticTokenStream(Parser.Scanner, kTokenLookAheadForError)))
2386 Возвращает ParseResultError()
```

<a id="sym-947960"></a>

## CrossCompiler::ParserRules::FStaticInitializer::FStaticInitializer

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 2393 · function

```
CrossCompiler::ParserRules::FStaticInitializer::FStaticInitializer()
```

AST · строки 2393–2409

```
2395 Вызывает RulesStatements.Add(FRulePair(EHlslToken::C99Pragma, ParseC99PragmaStatementBody))
2396 Вызывает RulesStatements.Add(FRulePair(EHlslToken::LeftBrace, ParseStatementBlock))
2397 Вызывает RulesStatements.Add(FRulePair(EHlslToken::Return, ParseReturnStatement))
2398 Вызывает RulesStatements.Add(FRulePair(EHlslToken::Do, ParseDoStatement))
2399 Вызывает RulesStatements.Add(FRulePair(EHlslToken::While, ParseWhileStatement, true))
2400 Вызывает RulesStatements.Add(FRulePair(EHlslToken::For, ParseForStatement, true))
2401 Вызывает RulesStatements.Add(FRulePair(EHlslToken::If, ParseIfStatement, true))
2402 Вызывает RulesStatements.Add(FRulePair(EHlslToken::Switch, ParseSwitchStatement, true))
2403 Вызывает RulesStatements.Add(FRulePair(EHlslToken::Semicolon, ParseEmptyStatement))
2404 Вызывает RulesStatements.Add(FRulePair(EHlslToken::Break, ParseBreakStatement))
2405 Вызывает RulesStatements.Add(FRulePair(EHlslToken::Continue, ParseContinueStatement))
2406 Вызывает RulesStatements.Add(FRulePair(EHlslToken::Invalid, ParseLocalDeclaration, true))
2408 Вызывает RulesStatements.Add(FRulePair(EHlslToken::Invalid, ParseExpressionStatement))
```

<a id="sym-947961"></a>

## CrossCompiler::FHlslParser::FHlslParser

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 2413 · function

```
CrossCompiler::FHlslParser::FHlslParser(FLinearAllocator * InAllocator,FCompilerMessages & InCompilerMessages,TConstArrayView<UE::HlslParser::FScopedDeclarations> InScopedDeclarations)
```

AST · строки 2413–2441

```
2413 Инициализирует — : Scanner(InCompilerMessages), CompilerMessages(InCompilerMessages), GlobalScope(InAllocator, nullptr, FSymbolScope::EType::Global), Namespaces(InAllocator, nullptr, FSymbolScope::EType::Namespace), Allocator(InAllocator)
2420 Записывает в CurrentScope значение &GlobalScope
2422 Перебор — for (const UE::HlslParser::FScopedDeclarations& ScopedDeclarations : InScopedDeclarations)
2424   Объявляет — TArray<FCreateSymbolScope> ScopeStack;
2426   Объявляет — FSymbolScope* IterScope = CurrentScope;
2427   Перебор — for (FStringView Scope : ScopedDeclarations.Scope)
2429     Вызывает ScopeStack.Emplace(Allocator, &IterScope, FSymbolScope::EType::ScopedDeclaration)
2430     Записывает в IterScope->Name значение Scope.GetData()
2433   Перебор — for (FStringView Symbol : ScopedDeclarations.Symbols)
2435     Вызывает IterScope->Add(Symbol)
2440 Вызывает CurrentScope->Add(TEXT("RayDesc"))
```

<a id="sym-947962"></a>

## CrossCompiler::Parser::Parse

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 2445 · function

```
bool CrossCompiler::Parser::Parse(const FString & Input,const FString & Filename,FCompilerMessages & OutCompilerMessages,TConstArrayView<UE::HlslParser::FScopedDeclarations> InScopedDeclarations,TCallback * Callback,void * CallbackData)
```

AST · строки 2445–2457

```
2447 Объявляет — CrossCompiler::FNodeContainer Container;
2449 Объявляет — const bool bSuccess = Parse(Input, Filename, OutCompilerMessages, InScopedDeclarations, Container);
2451 Если (bSuccess && Callback)
2453   Вызывает Callback(CallbackData, &Container.Allocator, Container.Nodes)
2456 Возвращает bSuccess
```

<a id="sym-947963"></a>

## CrossCompiler::Parser::Parse

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 2459 · function

```
bool CrossCompiler::Parser::Parse(const FString & Input,const FString & Filename,FCompilerMessages & OutCompilerMessages,TConstArrayView<UE::HlslParser::FScopedDeclarations> InScopedDeclarations,TFunction<void (CrossCompiler::FLinearAllocator * Allocator,CrossCompiler::TLinearArray<CrossCompiler::AST::FNode * > & ASTNodes)> Function)
```

AST · строки 2459–2471

```
2461 Объявляет — CrossCompiler::FNodeContainer Container;
2463 Объявляет — const bool bSuccess = Parse(Input, Filename, OutCompilerMessages, InScopedDeclarations, Container);
2465 Если (bSuccess)
2467   Вызывает Function(&Container.Allocator, Container.Nodes)
2470 Возвращает bSuccess
```

<a id="sym-947964"></a>

## CrossCompiler::Parser::Parse

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 2473 · function

```
bool CrossCompiler::Parser::Parse(const FString & Input,const FString & Filename,FCompilerMessages & OutCompilerMessages,TConstArrayView<UE::HlslParser::FScopedDeclarations> InScopedDeclarations,CrossCompiler::FNodeContainer & OutContainer)
```

AST · строки 2473–2513

```
2475 Объявляет — FHlslParser Parser(&OutContainer.Allocator, OutCompilerMessages, InScopedDeclarations);
2476 Если (!Parser.Scanner.Lex(Input, Filename))
2478   Возвращает false
2481 Объявляет — bool bSuccess = true;
2483 Объявляет — AST::FNode* PrevNode = nullptr;
2484 Цикл с условием — while (Parser.Scanner.HasMoreTokens())
2486   Объявляет — auto LastIndex = Parser.Scanner.GetCurrentTokenIndex();
2487   Объявляет — static FString GlobalDeclOrDefinition(TEXT("Global declaration or definition"));
2488   Объявляет — AST::FNode* Node = nullptr;
2489   Объявляет — auto Result = TryTranslationUnit(Parser, &OutContainer.Allocator, &Node);
2490   Если (Result == EParseResult::Error)
2492     Записывает в bSuccess значение false
2493     Выходит из ближайшего цикла или switch — break;
2495   Иначе
2495     Если (Result == EParseResult::Ignore)
2497       Переходит к следующей итерации — continue;
2499     Иначе
2501       Вызывает check(Result == EParseResult::Matched)
2502       Вызывает checkf(Node, TEXT("Null AST Node! PrevNode @ %s(%d)"), ((PrevNode && PrevNode->SourceInfo.Filename) ? *(*PrevNode->SourceInfo.Filename) : TEXT("<none>")), (PrevNode ? PrevNode->SourceInfo.Line : 0))
2505       Вызывает OutContainer.Nodes.Add(Node)
2508   Вызывает check(LastIndex != Parser.Scanner.GetCurrentTokenIndex())
2509   Записывает в PrevNode значение Node
2512 Возвращает bSuccess
```

<a id="sym-947965"></a>

## CrossCompiler::Parser::WriteNodesToString

Source/Developer/HlslParser/Private/HlslParser.cpp, строка 2515 · function

```
void CrossCompiler::Parser::WriteNodesToString(void * OutFStringPointer,CrossCompiler::FLinearAllocator * Allocator,CrossCompiler::TLinearArray<CrossCompiler::AST::FNode * > & ASTNodes)
```

AST · строки 2515–2524

```
2517 Вызывает check(OutFStringPointer)
2518 Объявляет — FString& OutGeneratedCode = *(FString*)OutFStringPointer;
2519 Объявляет — CrossCompiler::AST::FASTWriter Writer(OutGeneratedCode);
2520 Перебор — for (auto* Node : ASTNodes)
2522   Вызывает Node->Write(Writer)
```

<a id="sym-947966"></a>

## CrossCompiler::Parser::Parse

Source/Developer/HlslParser/Private/HlslParser.h, строка 42 · prototype

```
bool CrossCompiler::Parser::Parse(const FString & Input,const FString & Filename,FCompilerMessages & OutCompilerMessages,TConstArrayView<UE::HlslParser::FScopedDeclarations> InScopedDeclarations,TCallback * Callback,void * CallbackData=nullptr)
```

[Разбор связанной реализации](symbols-0948.md#sym-947962)

Комментарий исходника

```
Returns true if successfully parsed
```

<a id="sym-947967"></a>

## CrossCompiler::Parser::Parse

Source/Developer/HlslParser/Private/HlslParser.h, строка 45 · prototype

```
bool CrossCompiler::Parser::Parse(const FString & Input,const FString & Filename,FCompilerMessages & OutCompilerMessages,TConstArrayView<UE::HlslParser::FScopedDeclarations> InScopedDeclarations,TFunction<void (CrossCompiler::FLinearAllocator * Allocator,CrossCompiler::TLinearArray<CrossCompiler::AST::FNode * > & ASTNodes)> Function)
```

[Разбор связанной реализации](symbols-0948.md#sym-947963)

Комментарий исходника

```
Returns true if successfully parsed
```

<a id="sym-947968"></a>

## CrossCompiler::Parser::Parse

Source/Developer/HlslParser/Private/HlslParser.h, строка 48 · prototype

```
bool CrossCompiler::Parser::Parse(const FString & Input,const FString & Filename,FCompilerMessages & OutCompilerMessages,TConstArrayView<UE::HlslParser::FScopedDeclarations> InScopedDeclarations,CrossCompiler::FNodeContainer & OutContainer)
```

[Разбор связанной реализации](symbols-0948.md#sym-947964)

Комментарий исходника

```
Returns true if successfully parsed
```

<a id="sym-947969"></a>

## CrossCompiler::Parser::WriteNodesToString

Source/Developer/HlslParser/Private/HlslParser.h, строка 51 · prototype

```
void CrossCompiler::Parser::WriteNodesToString(void * OutFStringPointer,CrossCompiler::FLinearAllocator * Allocator,CrossCompiler::TLinearArray<CrossCompiler::AST::FNode * > & ASTNodes)
```

[Разбор связанной реализации](symbols-0948.md#sym-947965)

Комментарий исходника

```
Sample callback to write out all nodes into a string; pass a valid pointer FString* as OutFStringPointer
```

<a id="sym-947970"></a>

## CrossCompiler::Memory::FPagePoolInstance::~FPagePoolInstance

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 26 · function

```
CrossCompiler::Memory::FPagePoolInstance::~FPagePoolInstance()
```

AST · строки 26–33

```
28 Вызывает check(UsedPages.Num() == 0)
29 Цикл — for (int32 Index = 0; Index < FreePages.Num(); ++Index)
31   Операция — delete FreePages[Index]
```

<a id="sym-947971"></a>

## CrossCompiler::Memory::FPagePoolInstance::AllocatePage

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 35 · function

```
FPage * CrossCompiler::Memory::FPagePoolInstance::AllocatePage(SIZE_T PageSize)
```

AST · строки 35–48

```
37 Объявляет — FScopeLock ScopeLock(&CriticalSection);
39 Если (FreePages.Num() == 0)
41   Вызывает FreePages.Add(new FPage(PageSize))
44 Объявляет — auto* Page = FreePages.Last();
45 Вызывает FreePages.RemoveAt(FreePages.Num() - 1, EAllowShrinking::No)
46 Вызывает UsedPages.Add(Page)
47 Возвращает Page
```

<a id="sym-947972"></a>

## CrossCompiler::Memory::FPagePoolInstance::FreePage

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 50 · function

```
void CrossCompiler::Memory::FPagePoolInstance::FreePage(FPage * Page)
```

AST · строки 50–58

```
52 Объявляет — FScopeLock ScopeLock(&CriticalSection);
54 Объявляет — int32 Index = UsedPages.Find(Page);
55 Вызывает check(Index >= 0)
56 Вызывает UsedPages.RemoveAt(Index, EAllowShrinking::No)
57 Вызывает FreePages.Add(Page)
```

<a id="sym-947973"></a>

## CrossCompiler::Memory::FPage::AllocatePage

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 68 · function

```
FPage * CrossCompiler::Memory::FPage::AllocatePage(SIZE_T PageSize)
```

AST · строки 68–75

```
70 Ветка препроцессора — #if USE_PAGE_POOLING
71   Возвращает GMemoryPagePool.AllocatePage()
72   Ветка препроцессора — #else
73     Возвращает new FPage(PageSize)
```

<a id="sym-947974"></a>

## CrossCompiler::Memory::FPage::FreePage

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 77 · function

```
void CrossCompiler::Memory::FPage::FreePage(FPage * Page)
```

AST · строки 77–84

```
79 Ветка препроцессора — #if USE_PAGE_POOLING
80   Вызывает GMemoryPagePool.FreePage(Page)
81   Ветка препроцессора — #else
82     Операция — delete Page
```

<a id="sym-947975"></a>

## GetNonDigitSemanticPrefix

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 89 · function

```
TCHAR * GetNonDigitSemanticPrefix(CrossCompiler::FLinearAllocator * Allocator,const TCHAR * Semantic,uint32 & OutStartIndex)
```

AST · строки 89–111

```
91 Объявляет — const TCHAR* StartOfDigit = Semantic;
92 Тело цикла — do
94   Если (*StartOfDigit >= '0' && *StartOfDigit <= '9')
96     Выходит из ближайшего цикла или switch — break;
98   Операция — ++StartOfDigit
92 Условие продолжения — (*StartOfDigit)
102 Если (!*StartOfDigit)
104   Возвращает nullptr
107 Записывает в OutStartIndex значение FCString::Atoi(StartOfDigit)
108 Объявляет — TCHAR* Prefix = Allocator->Strdup(Semantic);
109 Записывает в Prefix[StartOfDigit - Semantic] значение 0
110 Возвращает Prefix
```

<a id="sym-947976"></a>

## MakeIndexedSemantic

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 114 · function

```
TCHAR * MakeIndexedSemantic(CrossCompiler::FLinearAllocator * Allocator,const TCHAR * Semantic,uint32 Index)
```

AST · строки 114–119

```
116 Вызывает check(Semantic)
117 Объявляет — FString Out = FString::Printf(TEXT("%s%d"), Semantic, Index);
118 Возвращает Allocator->Strdup(Out)
```

<a id="sym-947977"></a>

## CheckSimpleVectorType

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 121 · function

```
bool CheckSimpleVectorType(const TCHAR * SimpleType)
```

AST · строки 121–140

```
123 Если (!FCString::Strncmp(SimpleType, TEXT("float"), 5))
125   Обновляет SimpleType операцией += с 5
127 Иначе
127   Если (!FCString::Strncmp(SimpleType, TEXT("int"), 3))
129     Обновляет SimpleType операцией += с 3
131   Иначе
131     Если (!FCString::Strncmp(SimpleType, TEXT("half"), 4))
133       Обновляет SimpleType операцией += с 4
135     Иначе
137       Возвращает false
139 Возвращает FChar::IsDigit(SimpleType[0]) && SimpleType[1] == 0
```

<a id="sym-947978"></a>

## FRemoveAlgorithm::FBodyContext::FBodyContext

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 172 · function

```
FRemoveAlgorithm::FBodyContext::FBodyContext()
```

AST · строки 172–176

```
172 Инициализирует — : CallToOriginalFunction(nullptr), FinalInstruction(nullptr)
175 Пустое тело функции.
```

<a id="sym-947979"></a>

## FRemoveAlgorithm::FRemoveAlgorithm

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 179 · function

```
FRemoveAlgorithm::FRemoveAlgorithm()
```

AST · строки 179–183

```
179 Инициализирует — : bSuccess(false), Allocator(nullptr)
182 Пустое тело функции.
```

<a id="sym-947980"></a>

## FRemoveAlgorithm::MakeIdentifierExpression

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 185 · function

```
CrossCompiler::AST::FExpression * FRemoveAlgorithm::MakeIdentifierExpression(CrossCompiler::FLinearAllocator * Allocator,const CrossCompiler::AST::FIdentifier * Name,const CrossCompiler::FSourceInfo & SourceInfo)
```

AST · строки 185–191

```
187 Объявляет — using namespace CrossCompiler::AST;
188 Объявляет — FExpression* Expression = new(Allocator) FExpression(Allocator, EOperators::Identifier, SourceInfo);
189 Записывает в Expression->Identifier значение Name
190 Возвращает Expression
```

<a id="sym-947981"></a>

## FRemoveAlgorithm::MakeIdentifierExpression

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 193 · function

```
CrossCompiler::AST::FExpression * FRemoveAlgorithm::MakeIdentifierExpression(CrossCompiler::FLinearAllocator * Allocator,const TCHAR * Name,const CrossCompiler::FSourceInfo & SourceInfo)
```

AST · строки 193–196

```
195 Возвращает MakeIdentifierExpression(Allocator, CrossCompiler::AST::FIdentifier::New(Allocator, Name), SourceInfo)
```

<a id="sym-947982"></a>

## FRemoveAlgorithm::FindEntryPointAndPopulateSymbolTable

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 198 · function

```
CrossCompiler::AST::FFunctionDefinition * FRemoveAlgorithm::FindEntryPointAndPopulateSymbolTable(CrossCompiler::TLinearArray<CrossCompiler::AST::FNode * > & ASTNodes,TArray<CrossCompiler::AST::FStructSpecifier * > & OutMiniSymbolTable,FString * OutOptionalWriteNodes)
```

AST · строки 198–229

```
200 Объявляет — using namespace CrossCompiler::AST;
201 Объявляет — FFunctionDefinition* EntryFunction = nullptr;
202 Цикл — for (int32 Index = 0; Index < ASTNodes.Num(); ++Index)
204   Объявляет — auto* Node = ASTNodes[Index];
205   Если (FDeclaratorList* DeclaratorList = Node->AsDeclaratorList())
208     Если (DeclaratorList->Type->Specifier->Structure && DeclaratorList->Type->Specifier->Structure->Name)
210       Вызывает OutMiniSymbolTable.Add(DeclaratorList->Type->Specifier->Structure)
213   Иначе
213     Если (FFunctionDefinition* FunctionDefinition = Node->AsFunctionDefinition())
215       Если (FunctionDefinition->Prototype->Identifier->Equals(EntryPoint))
217         Записывает в EntryFunction значение FunctionDefinition
221   Если (OutOptionalWriteNodes)
223     Объявляет — FASTWriter Writer(*OutOptionalWriteNodes);
224     Вызывает Node->Write(Writer)
228 Возвращает EntryFunction
```

<a id="sym-947983"></a>

## FRemoveAlgorithm::CloneType

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 231 · function

```
CrossCompiler::AST::FFullySpecifiedType * FRemoveAlgorithm::CloneType(CrossCompiler::AST::FFullySpecifiedType * InType,bool bStripInOut=true)
```

AST · строки 231–242

```
233 Объявляет — auto* New = new(Allocator)CrossCompiler::AST::FFullySpecifiedType(Allocator, SourceInfo);
234 Записывает в New->Qualifier значение InType->Qualifier
235 Если (bStripInOut)
237   Записывает в New->Qualifier.bIn значение false
238   Записывает в New->Qualifier.bOut значение false
240 Записывает в New->Specifier значение InType->Specifier
241 Возвращает New
```

<a id="sym-947984"></a>

## FRemoveAlgorithm::CreateNewStructSpecifier

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 244 · function

```
CrossCompiler::AST::FStructSpecifier * FRemoveAlgorithm::CreateNewStructSpecifier(const TCHAR * TypeName,TArray<CrossCompiler::AST::FStructSpecifier * > & NewStructs)
```

AST · строки 244–250

```
246 Объявляет — auto* NewReturnType = new(Allocator) CrossCompiler::AST::FStructSpecifier(Allocator, SourceInfo);
247 Записывает в NewReturnType->Name значение Allocator->Strdup(TypeName)
248 Вызывает NewStructs.Add(NewReturnType)
249 Возвращает NewReturnType
```

<a id="sym-947985"></a>

## FRemoveAlgorithm::CreateNewEntryFunction

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 252 · function

```
CrossCompiler::AST::FFunctionDefinition * FRemoveAlgorithm::CreateNewEntryFunction(CrossCompiler::AST::FCompoundStatement * Body,CrossCompiler::AST::FFullySpecifiedType * ReturnType,TArray<CrossCompiler::AST::FParameterDeclarator * > & Parameters,CrossCompiler::TLinearArray<CrossCompiler::AST::FAttribute * > & FunctionAttributes)
```

AST · строки 252–271

```
257 Объявляет — using namespace CrossCompiler::AST;
259 Объявляет — FFunctionDefinition* NewEntryFunction = new(Allocator) FFunctionDefinition(Allocator, SourceInfo);
260 Записывает в NewEntryFunction->Prototype значение new(Allocator) FFunction(Allocator, SourceInfo)
261 Записывает в NewEntryFunction->Prototype->Identifier значение FIdentifier::New(Allocator, *(EntryPoint + TEXT("__OPTIMIZED")))
262 Записывает в NewEntryFunction->Prototype->ReturnType значение ReturnType
263 Записывает в NewEntryFunction->Prototype->Attributes значение FunctionAttributes
264 Записывает в NewEntryFunction->Body значение Body
265 Перебор — for (auto* Parameter : Parameters)
267   Вызывает NewEntryFunction->Prototype->Parameters.Add(Parameter)
270 Возвращает NewEntryFunction
```

<a id="sym-947986"></a>

## FRemoveAlgorithm::MakeSimpleType

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 273 · function

```
CrossCompiler::AST::FFullySpecifiedType * FRemoveAlgorithm::MakeSimpleType(const TCHAR * Name)
```

AST · строки 273–279

```
275 Объявляет — auto* ReturnType = new(Allocator) CrossCompiler::AST::FFullySpecifiedType(Allocator, SourceInfo);
276 Записывает в ReturnType->Specifier значение new(Allocator) CrossCompiler::AST::FTypeSpecifier(Allocator, SourceInfo)
277 Записывает в ReturnType->Specifier->TypeName значение Allocator->Strdup(Name)
278 Возвращает ReturnType
```

<a id="sym-947987"></a>

## FRemoveAlgorithm::FindStructSpecifier

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 281 · function

```
CrossCompiler::AST::FStructSpecifier * FRemoveAlgorithm::FindStructSpecifier(TArray<CrossCompiler::AST::FStructSpecifier * > & MiniSymbolTable,const TCHAR * StructName)
```

AST · строки 281–292

```
283 Перебор — for (auto* StructSpecifier : MiniSymbolTable)
285   Если (!FCString::Strcmp(StructSpecifier->Name, StructName))
287     Возвращает StructSpecifier
291 Возвращает nullptr
```

<a id="sym-947988"></a>

## FRemoveAlgorithm::IsStringInArray

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 295 · function

```
bool FRemoveAlgorithm::IsStringInArray(const TConstArrayView<FStringView> Array,const TCHAR * Semantic)
```

AST · строки 295–306

```
297 Перебор — for (FStringView String : Array)
299   Если (String.Equals(Semantic, ESearchCase::IgnoreCase))
301     Возвращает true
305 Возвращает false
```

<a id="sym-947989"></a>

## FRemoveAlgorithm::IsSubstringInArray

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 308 · function

```
bool FRemoveAlgorithm::IsSubstringInArray(const TConstArrayView<FStringView> Array,const TCHAR * Semantic)
```

AST · строки 308–319

```
310 Перебор — for (FStringView String : Array)
312   Если (UE::String::FindFirst(String, Semantic, ESearchCase::IgnoreCase) != INDEX_NONE)
314     Возвращает true
318 Возвращает false
```

<a id="sym-947990"></a>

## FRemoveAlgorithm::CopyMember

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 321 · function

```
bool FRemoveAlgorithm::CopyMember(CrossCompiler::AST::FDeclaration * Declaration,const TCHAR * DestPrefix,const TCHAR * SourcePrefix,TArray<CrossCompiler::AST::FNode * > & InstructionList)
```

AST · строки 321–360

```
323 Объявляет — using namespace CrossCompiler::AST;
326 Объявляет — FString LHSName = DestPrefix;
327 Обновляет LHSName операцией += с '.'
328 Обновляет LHSName операцией += с Declaration->Identifier->ToStringView()
329 Объявляет — FString RHSName = SourcePrefix;
330 Обновляет RHSName операцией += с '.'
331 Обновляет RHSName операцией += с Declaration->Identifier->ToStringView()
333 Если (Declaration->bIsArray)
335   Объявляет — uint32 ArrayLength = 0;
336   Если (!GetArrayLength(Declaration, ArrayLength))
338     Возвращает false
341   Цикл — for (uint32 Index = 0; Index < ArrayLength; ++Index)
343     Объявляет — FString LHSElement = FString::Printf(TEXT("%s[%d]"), *LHSName, Index);
344     Объявляет — FString RHSElement = FString::Printf(TEXT("%s[%d]"), *RHSName, Index);
345     Объявляет — auto* LHS = MakeIdentifierExpression(Allocator, *LHSElement, SourceInfo);
346     Объявляет — auto* RHS = MakeIdentifierExpression(Allocator, *RHSElement, SourceInfo);
347     Объявляет — auto* Assignment = new(Allocator) FBinaryExpression(Allocator, EOperators::Assign, LHS, RHS, SourceInfo);
348     Вызывает InstructionList.Add(new(Allocator) FExpressionStatement(Allocator, Assignment, SourceInfo))
351 Иначе
353   Объявляет — auto* LHS = MakeIdentifierExpression(Allocator, *LHSName, SourceInfo);
354   Объявляет — auto* RHS = MakeIdentifierExpression(Allocator, *RHSName, SourceInfo);
355   Объявляет — auto* Assignment = new(Allocator) FBinaryExpression(Allocator, EOperators::Assign, LHS, RHS, SourceInfo);
356   Вызывает InstructionList.Add(new(Allocator) FExpressionStatement(Allocator, Assignment, SourceInfo))
359 Возвращает true
```

<a id="sym-947991"></a>

## FRemoveAlgorithm::CreateLocalVariable

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 362 · function

```
CrossCompiler::AST::FDeclaratorList * FRemoveAlgorithm::CreateLocalVariable(const TCHAR * Type,CrossCompiler::AST::FIdentifier * VariableName,CrossCompiler::AST::FExpression * Initializer=nullptr)
```

AST · строки 362–372

```
364 Объявляет — using namespace CrossCompiler::AST;
365 Объявляет — auto* LocalVarDeclaratorList = new(Allocator) FDeclaratorList(Allocator, SourceInfo);
366 Записывает в LocalVarDeclaratorList->Type значение MakeSimpleType(Type)
367 Объявляет — auto* LocalVarDeclaration = new(Allocator) FDeclaration(Allocator, SourceInfo);
368 Записывает в LocalVarDeclaration->Identifier значение VariableName
369 Записывает в LocalVarDeclaration->Initializer значение Initializer
370 Вызывает LocalVarDeclaratorList->Declarations.Add(LocalVarDeclaration)
371 Возвращает LocalVarDeclaratorList
```

<a id="sym-947992"></a>

## FRemoveAlgorithm::CreateLocalVariable

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 374 · function

```
CrossCompiler::AST::FDeclaratorList * FRemoveAlgorithm::CreateLocalVariable(const TCHAR * Type,FStringView VariableName,CrossCompiler::AST::FExpression * Initializer=nullptr)
```

AST · строки 374–377

```
376 Возвращает CreateLocalVariable(Type, CrossCompiler::AST::FIdentifier::New(Allocator, VariableName), Initializer)
```

<a id="sym-947993"></a>

## FRemoveAlgorithm::AddStatementsToBody

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 379 · function

```
CrossCompiler::AST::FCompoundStatement * FRemoveAlgorithm::AddStatementsToBody(FBodyContext & Return,CrossCompiler::AST::FNode * CallInstruction)
```

AST · строки 379–403

```
381 Объявляет — CrossCompiler::AST::FCompoundStatement* Body = new(Allocator)CrossCompiler::AST::FCompoundStatement(Allocator, SourceInfo);
382 Перебор — for (auto* Instruction : Return.PreInstructions)
384   Вызывает Body->Statements.Add(Instruction)
387 Если (CallInstruction)
389   Вызывает Body->Statements.Add(CallInstruction)
392 Перебор — for (auto* Instruction : Return.PostInstructions)
394   Вызывает Body->Statements.Add(Instruction)
397 Если (Return.FinalInstruction)
399   Вызывает Body->Statements.Add(Return.FinalInstruction)
402 Возвращает Body
```

<a id="sym-947994"></a>

## FRemoveAlgorithm::GetArrayLength

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 406 · function

```
bool FRemoveAlgorithm::GetArrayLength(CrossCompiler::AST::FDeclaration * A,uint32 & OutLength)
```

AST · строки 406–436

```
408 Объявляет — using namespace CrossCompiler::AST;
409 Если (!A->bIsArray)
411   Вызывает Errors.Add(FString::Printf(TEXT("RemoveUnusedOutputs: %s is expected to be an array!"), A->Identifier->GetData()))
412   Возвращает false
414 Иначе
416   Если (A->ArraySize.Num() > 1)
418     Вызывает Errors.Add(FString::Printf(TEXT("RemoveUnusedOutputs: No support for multidimensional arrays on %s!"), A->Identifier->GetData()))
419     Возвращает false
422   Цикл — for (int32 Index = 0; Index < A->ArraySize.Num(); ++Index)
424     Объявляет — int32 DimA = 0;
425     Если (!A->ArraySize[Index]->GetConstantIntValue(DimA))
427       Вызывает Errors.Add(FString::Printf(TEXT("RemoveUnusedOutputs: Array %s is not a compile-time constant expression!"), A->Identifier->GetData()))
428       Возвращает false
431     Записывает в OutLength значение DimA
435 Возвращает true
```

<a id="sym-947995"></a>

## FRemoveUnusedOutputs::FOutputsBodyContext::FOutputsBodyContext

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 457 · function

```
FRemoveUnusedOutputs::FOutputsBodyContext::FOutputsBodyContext()
```

AST · строки 457–463

```
457 Инициализирует — : NewReturnStruct(nullptr), CallExpression(nullptr), ReturnVariableName(TEXT("OptimizedReturn")), ReturnTypeName(TEXT("FOptimizedReturn"))
462 Пустое тело функции.
```

<a id="sym-947996"></a>

## FRemoveUnusedOutputs::FRemoveUnusedOutputs

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 466 · function

```
FRemoveUnusedOutputs::FRemoveUnusedOutputs(const TConstArrayView<FStringView> InUsedOutputs,const TConstArrayView<FStringView> InExceptions)
```

AST · строки 466–470

```
466 Инициализирует — : UsedOutputs(InUsedOutputs), Exceptions(InExceptions)
469 Пустое тело функции.
```

<a id="sym-947997"></a>

## FRemoveUnusedOutputs::SetupReturnType

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 472 · function

```
bool FRemoveUnusedOutputs::SetupReturnType(CrossCompiler::AST::FFunctionDefinition * EntryFunction,TArray<CrossCompiler::AST::FStructSpecifier * > & MiniSymbolTable,FOutputsBodyContext & OutReturn)
```

AST · строки 472–530

```
474 Объявляет — using namespace CrossCompiler::AST;
479 Записывает в OutReturn.NewReturnStruct значение CreateNewStructSpecifier(OutReturn.ReturnTypeName, OutReturn.NewStructs)
482 Вызывает OutReturn.PreInstructions.Add(CreateLocalVariable(OutReturn.NewReturnStruct->Name, OutReturn.ReturnVariableName))
485 Объявляет — auto* ReturnStatement = new(Allocator) FJumpStatement(Allocator, EJumpType::Return, SourceInfo);
486 Записывает в ReturnStatement->OptionalExpression значение MakeIdentifierExpression(Allocator, OutReturn.ReturnVariableName, SourceInfo)
487 Записывает в OutReturn.FinalInstruction значение ReturnStatement
490 Объявляет — auto* ReturnType = EntryFunction->Prototype->ReturnType;
491 Если (ReturnType && ReturnType->Specifier && ReturnType->Specifier->TypeName)
493   Объявляет — const TCHAR* ReturnTypeName = ReturnType->Specifier->TypeName;
494   Если (!EntryFunction->Prototype->ReturnSemantic && !FCString::Strcmp(ReturnTypeName, TEXT("void")))
496     Возвращает true
498   Иначе
501     Объявляет — FStructSpecifier* OriginalStructSpecifier = FindStructSpecifier(MiniSymbolTable, ReturnTypeName);
502     Если (OriginalStructSpecifier)
504       Возвращает ProcessStructReturnType(OriginalStructSpecifier, MiniSymbolTable, OutReturn)
506     Иначе
506       Если (CheckSimpleVectorType(ReturnTypeName))
508         Если (EntryFunction->Prototype->ReturnSemantic)
510           Вызывает ProcessSimpleReturnType(ReturnTypeName, EntryFunction->Prototype->ReturnSemantic ? EntryFunction->Prototype->ReturnSemantic->Semantic : nullptr, OutReturn)
511           Возвращает true
513         Иначе
515           Вызывает Errors.Add(FString::Printf(TEXT("RemoveUnusedOutputs: Function %s with return type %s doesn't have a return semantic"), *EntryPoint, ReturnTypeName))
518       Иначе
520         Вызывает Errors.Add(FString::Printf(TEXT("RemoveUnusedOutputs: Invalid return type %s for function %s"), ReturnTypeName, *EntryPoint))
524 Иначе
526   Вызывает Errors.Add(FString::Printf(TEXT("RemoveUnusedOutputs: Internal error trying to determine return type")))
529 Возвращает false
```

<a id="sym-947998"></a>

## FRemoveUnusedOutputs::RemoveUnusedOutputs

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 532 · function

```
void FRemoveUnusedOutputs::RemoveUnusedOutputs(CrossCompiler::TLinearArray<CrossCompiler::AST::FNode * > & ASTNodes)
```

AST · строки 532–579

```
534 Объявляет — using namespace CrossCompiler::AST;
537 Объявляет — TArray<FStructSpecifier*> MiniSymbolTable;
538 Объявляет — FString Test;
539 Объявляет — FFunctionDefinition* EntryFunction = FindEntryPointAndPopulateSymbolTable(ASTNodes, MiniSymbolTable, &Test);
540 Если (!EntryFunction)
542   Вызывает Errors.Add(FString::Printf(TEXT("RemoveUnusedOutputs: Unable to find entry point %s"), *EntryPoint))
543   Записывает в bSuccess значение false
544   Завершает вызов без значения
548 Записывает в SourceInfo значение EntryFunction->SourceInfo
550 Объявляет — FOutputsBodyContext BodyContext;
553 Записывает в BodyContext.CallToOriginalFunction значение new(Allocator) FFunctionExpression(Allocator, SourceInfo, MakeIdentifierExpression(Allocator, *EntryPoint, SourceInfo))
555 Если (!SetupReturnType(EntryFunction, MiniSymbolTable, BodyContext))
557   Записывает в bSuccess значение false
558   Завершает вызов без значения
561 Если (!ProcessOriginalParameters(EntryFunction, MiniSymbolTable, BodyContext))
563   Записывает в bSuccess значение false
564   Завершает вызов без значения
568 Если (BodyContext.CallToOriginalFunction && !BodyContext.CallExpression)
570   Записывает в BodyContext.CallExpression значение BodyContext.CallToOriginalFunction
572 Объявляет — auto* CallInstruction = new(Allocator) CrossCompiler::AST::FExpressionStatement(Allocator, BodyContext.CallExpression, SourceInfo);
574 Объявляет — FCompoundStatement* Body = AddStatementsToBody(BodyContext, CallInstruction);
575 Объявляет — FFunctionDefinition* NewEntryFunction = CreateNewEntryFunction(Body, MakeSimpleType(BodyContext.NewReturnStruct->Name), BodyContext.NewFunctionParameters, EntryFunction->Prototype->Attributes);
576 Записывает в EntryPoint значение NewEntryFunction->Prototype->Identifier->ToString()
577 Вызывает WriteGeneratedOutCode(NewEntryFunction, BodyContext.NewStructs, GeneratedCode)
578 Записывает в bSuccess значение true
```

<a id="sym-947999"></a>

## FRemoveUnusedOutputs::WriteGeneratedOutCode

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 581 · function

```
void FRemoveUnusedOutputs::WriteGeneratedOutCode(CrossCompiler::AST::FFunctionDefinition * NewEntryFunction,TArray<CrossCompiler::AST::FStructSpecifier * > & NewStructs,FString & OutGeneratedCode)
```

AST · строки 581–615

```
583 Объявляет — CrossCompiler::AST::FASTWriter Writer(OutGeneratedCode);
584 Записывает в GeneratedCode значение TEXT("#line 1 \"RemoveUnusedOutputs.usf\"\n// Generated Entry Point: ")
585 Обновляет GeneratedCode операцией += с NewEntryFunction->Prototype->Identifier->ToStringView()
586 Обновляет GeneratedCode операцией += с TEXT("\n")
587 Если (UsedOutputs.Num() > 0)
589   Обновляет GeneratedCode операцией += с TEXT("// Requested UsedOutputs:")
590   Цикл — for (int32 Index = 0; Index < UsedOutputs.Num(); ++Index)
592     Обновляет GeneratedCode операцией += с (Index == 0) ? TEXT(" ") : TEXT(", ")
593     Обновляет GeneratedCode операцией += с UsedOutputs[Index]
595   Обновляет GeneratedCode операцией += с TEXT("\n")
597 Если (RemovedSemantics.Num() > 0)
599   Обновляет GeneratedCode операцией += с TEXT("// Removed Outputs:")
600   Цикл — for (int32 Index = 0; Index < RemovedSemantics.Num(); ++Index)
602     Обновляет GeneratedCode операцией += с (Index == 0) ? TEXT(" ") : TEXT(", ")
603     Обновляет GeneratedCode операцией += с RemovedSemantics[Index]
605   Обновляет GeneratedCode операцией += с TEXT("\n")
607 Перебор — for (auto* Struct : NewStructs)
609   Объявляет — auto* Declarator = new(Allocator) CrossCompiler::AST::FDeclaratorList(Allocator, SourceInfo);
610   Вызывает Declarator->Declarations.Add(Struct)
611   Вызывает Declarator->Write(Writer)
613 Вызывает NewEntryFunction->Write(Writer)
```

<a id="sym-948000"></a>

## FRemoveUnusedOutputs::ProcessSimpleOutParameter

Source/Developer/HlslParser/Private/HlslUtils.cpp, строка 617 · function

```
void FRemoveUnusedOutputs::ProcessSimpleOutParameter(CrossCompiler::AST::FParameterDeclarator * ParameterDeclarator,FOutputsBodyContext & BodyContext)
```

AST · строки 617–655

```
619 Объявляет — using namespace CrossCompiler::AST;
622 Объявляет — bool bRequiresToBeInReturnStruct = IsSemanticUsed(ParameterDeclarator->Semantic);
624 Если (bRequiresToBeInReturnStruct)
627   Объявляет — auto* MemberDeclaratorList = new(Allocator) FDeclaratorList(Allocator, SourceInfo);
628   Записывает в MemberDeclaratorList->Type значение CloneType(ParameterDeclarator->Type)
629   Объявляет — auto* MemberDeclaration = new(Allocator) FDeclaration(Allocator, SourceInfo);
630   Записывает в MemberDeclaration->Identifier значение ParameterDeclarator->Identifier
631   Записывает в MemberDeclaration->Semantic значение ParameterDeclarator->Semantic
632   Вызывает MemberDeclaratorList->Declarations.Add(MemberDeclaration)
635   Вызывает check(BodyContext.NewReturnStruct)
636   Вызывает BodyContext.NewReturnStruct->Members.Add(MemberDeclaratorList)
639   Объявляет — FString ParameterName = BodyContext.ReturnVariableName;
640   Обновляет ParameterName операцией += с TEXT(".")
641   Обновляет ParameterName операцией += с ParameterDeclarator->Identifier->ToStringView()
642   Объявляет — auto* Parameter = MakeIdentifierExpression(Allocator, *ParameterName, SourceInfo);
643   Вызывает BodyContext.CallToOriginalFunction->Expressions.Add(Parameter)
645 Иначе
648   Объявляет — auto* LocalVar = CreateLocalVariable(ParameterDeclarator->Type->Specifier->TypeName, ParameterDeclarator->Identifier);
649   Вызывает BodyContext.PreInstructions.Add(LocalVar)
652   Объявляет — auto* Parameter = MakeIdentifierExpression(Allocator, ParameterDeclarator->Identifier, SourceInfo);
653   Вызывает BodyContext.CallToOriginalFunction->Expressions.Add(Parameter)
```

