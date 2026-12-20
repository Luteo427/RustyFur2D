# Записи 1330001–1331000

[По модулям](README.md) · [Предыдущий том](symbols-1330.md) · [Следующий том](symbols-1332.md)

<a id="sym-1330001"></a>

## UInterpCurveEdSetup::ResetTabs

Source/Runtime/Engine/Private/InterpCurveEdSetup.cpp, строка 209 · function

```
void UInterpCurveEdSetup::ResetTabs()
```

AST · строки 209–224

```
211 Вызывает Tabs.Empty()
213 Объявляет — FCurveEdTab Tab;
215 Вызывает FMemory::Memzero(&Tab, sizeof(Tab))
217 Записывает в Tab.TabName значение TEXT("Default")
218 Записывает в Tab.ViewStartInput значение 0.0f
219 Записывает в Tab.ViewEndInput значение 1.0f
220 Записывает в Tab.ViewStartOutput значение -1.0
221 Записывает в Tab.ViewEndOutput значение 1.0
223 Вызывает Tabs.Add(Tab)
```

<a id="sym-1330002"></a>

## FInterpolateComponentToAction::FInterpolateComponentToAction

Source/Runtime/Engine/Private/InterpolateComponentToAction.h, строка 54 · function

```
FInterpolateComponentToAction::FInterpolateComponentToAction(float Duration,const FLatentActionInfo & LatentInfo,USceneComponent * Component,bool bInEaseOut,bool bInEaseIn,bool bInForceShortestRotationPath)
```

AST · строки 54–72

```
55 Инициализирует — : TotalTime(Duration) , TimeElapsed(0.f) , bInterpolating(true) , ExecutionFunction(LatentInfo.ExecutionFunction) , OutputLink(LatentInfo.Linkage) , CallbackTarget(LatentInfo.CallbackTarget) , TargetComponent(Component) , bInterpRotation(true) , InitialRotation(FRotator::ZeroRotator) , TargetRotation(FRotator::ZeroRotator) , bInterpLocation(true) , InitialLocation(FVector::ZeroVector) , TargetLocation(FVector::ZeroVector) , bEaseIn(bInEaseIn) , bEaseOut(bInEaseOut) , bForceShortestRotationPath(bInForceShortestRotationPath)
71 Пустое тело функции.
```

<a id="sym-1330003"></a>

## FInterpolateComponentToAction::UpdateOperation

Source/Runtime/Engine/Private/InterpolateComponentToAction.h, строка 74 · function

```
void FInterpolateComponentToAction::UpdateOperation(FLatentResponse & Response)
```

AST · строки 74–150

```
77 Обновляет TimeElapsed операцией += с Response.ElapsedTime()
79 Объявляет — bool bComplete = (TimeElapsed >= TotalTime);
82 Если (TargetComponent.IsValid() && bInterpolating)
85   Объявляет — const float BlendExp = 2.f;
86   Объявляет — float DurationPct = TimeElapsed/TotalTime;
87   Объявляет — float BlendPct;
88   Если (bEaseIn)
90     Если (bEaseOut)
93       Записывает в BlendPct значение FMath::InterpEaseInOut(0.f, 1.f, DurationPct, BlendExp)
95     Иначе
98       Записывает в BlendPct значение FMath::Lerp(0.f, 1.f, FMath::Pow(DurationPct, BlendExp))
101   Иначе
103     Если (bEaseOut)
106       Записывает в BlendPct значение FMath::Lerp(0.f, 1.f, FMath::Pow(DurationPct, 1.f / BlendExp))
108     Иначе
111       Записывает в BlendPct значение FMath::Lerp(0.f, 1.f, DurationPct)
116   Если (bInterpLocation)
118     Объявляет — FVector NewLocation = bComplete ? TargetLocation : FMath::Lerp(InitialLocation, TargetLocation, BlendPct);
119     Вызывает TargetComponent->SetRelativeLocation(NewLocation, false)
122   Если (bInterpRotation && TargetComponent.IsValid())
124     Объявляет — FRotator NewRotation;
126     Если (bComplete)
128       Записывает в NewRotation значение TargetRotation
130     Иначе
130       Если (bForceShortestRotationPath)
133         Объявляет — FQuat AQuat(InitialRotation);
134         Объявляет — FQuat BQuat(TargetRotation);
136         Объявляет — FQuat Result = FQuat::Slerp(AQuat, BQuat, BlendPct);
137         Вызывает Result.Normalize()
138         Записывает в NewRotation значение Result.Rotator()
140       Иначе
143         Записывает в NewRotation значение FMath::Lerp(InitialRotation, TargetRotation, BlendPct)
145     Вызывает TargetComponent->SetRelativeRotation(NewRotation, false)
149 Вызывает Response.FinishAndTriggerIf(bComplete || !bInterpolating, ExecutionFunction, OutputLink, CallbackTarget)
```

<a id="sym-1330004"></a>

## FInterpolateComponentToAction::GetDescription

Source/Runtime/Engine/Private/InterpolateComponentToAction.h, строка 154 · function

```
FString FInterpolateComponentToAction::GetDescription() const
```

AST · строки 154–160

```
156 Объявляет — static const FNumberFormattingOptions DelayTimeFormatOptions = FNumberFormattingOptions() .SetMinimumFractionalDigits(3) .SetMaximumFractionalDigits(3);
159 Возвращает FText::Format(NSLOCTEXT("FInterpolateComponentToAction", "ActionTimeFmt", "Move ({0} seconds left)"), FText::AsNumber(TotalTime-TimeElapsed, &DelayTimeFormatOptions)).ToString()
```

<a id="sym-1330005"></a>

## AKillZVolume::AKillZVolume

Source/Runtime/Engine/Private/KillZVolume.cpp, строка 10 · function

```
AKillZVolume::AKillZVolume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в bNetLoadOnClient значение false
```

<a id="sym-1330006"></a>

## AKillZVolume::ActorEnteredVolume

Source/Runtime/Engine/Private/KillZVolume.cpp, строка 16 · function

```
void AKillZVolume::ActorEnteredVolume(AActor * Other)
```

AST · строки 16–36

```
18 Вызывает Super::ActorEnteredVolume(Other)
20 Если ( Other )
22   Объявляет — const UDamageType* DamageType = GetDefault<UDamageType>();
24   Объявляет — UWorld* World = GetWorld();
25   Если ( World )
27     Объявляет — AWorldSettings* WorldSettings = World->GetWorldSettings( true );
28     Если ( WorldSettings && WorldSettings->KillZDamageType )
30       Записывает в DamageType значение WorldSettings->KillZDamageType->GetDefaultObject<UDamageType>()
34   Вызывает Other->FellOutOfWorld(*DamageType)
```

<a id="sym-1330007"></a>

## UE::BlueprintAsyncAction::Private::DebugRecordAsyncActionCreated

Source/Runtime/Engine/Private/Kismet/BlueprintAsyncActionBase.cpp, строка 27 · function

```
void UE::BlueprintAsyncAction::Private::DebugRecordAsyncActionCreated(TNotNull<const UBlueprintAsyncActionBase * > Action)
```

AST · строки 27–39

```
29 Объявляет — UE::TScopeLock Lock(GlobalActionCountMutex);
30 Операция — GlobalAsyncActionCount++
32 Объявляет — const int32 MaxActionCount = CVarMaxActionCount.GetValueOnAnyThread();
33 Если (MaxActionCount > 0)
35   Вызывает ensureMsgf(GlobalAsyncActionCount <= MaxActionCount, TEXT("Exceeded the maximum number of allowed async actions. Last created action class was %s"), *GetNameSafe(Action->GetClass()))
```

<a id="sym-1330008"></a>

## UE::BlueprintAsyncAction::Private::DebugRecordAsyncActionDestroyed

Source/Runtime/Engine/Private/Kismet/BlueprintAsyncActionBase.cpp, строка 41 · function

```
void UE::BlueprintAsyncAction::Private::DebugRecordAsyncActionDestroyed()
```

AST · строки 41–45

```
43 Объявляет — UE::TScopeLock Lock(GlobalActionCountMutex);
44 Операция — --GlobalAsyncActionCount
```

<a id="sym-1330009"></a>

## UBlueprintAsyncActionBase::UBlueprintAsyncActionBase

Source/Runtime/Engine/Private/Kismet/BlueprintAsyncActionBase.cpp, строка 52 · function

```
UBlueprintAsyncActionBase::UBlueprintAsyncActionBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 52–63

```
53 Инициализирует — : Super(ObjectInitializer)
55 Если (!HasAnyFlags(RF_ClassDefaultObject))
57   Вызывает SetFlags(RF_StrongRefOnFrame)
59   Ветка препроцессора — #if DO_ENSURE
60     Вызывает UE::BlueprintAsyncAction::Private::DebugRecordAsyncActionCreated(this)
```

<a id="sym-1330010"></a>

## UBlueprintAsyncActionBase::BeginDestroy

Source/Runtime/Engine/Private/Kismet/BlueprintAsyncActionBase.cpp, строка 65 · function

```
void UBlueprintAsyncActionBase::BeginDestroy()
```

AST · строки 65–75

```
67 Вызывает Super::BeginDestroy()
69 Ветка препроцессора — #if DO_ENSURE
70   Если (!HasAnyFlags(RF_ClassDefaultObject))
72     Вызывает UE::BlueprintAsyncAction::Private::DebugRecordAsyncActionDestroyed()
```

<a id="sym-1330011"></a>

## UBlueprintAsyncActionBase::Activate

Source/Runtime/Engine/Private/Kismet/BlueprintAsyncActionBase.cpp, строка 77 · function

```
void UBlueprintAsyncActionBase::Activate()
```

AST · строки 77–79

```
78 Пустое тело функции.
```

<a id="sym-1330012"></a>

## UBlueprintAsyncActionBase::RegisterWithGameInstance

Source/Runtime/Engine/Private/Kismet/BlueprintAsyncActionBase.cpp, строка 81 · function

```
void UBlueprintAsyncActionBase::RegisterWithGameInstance(const UObject * WorldContextObject)
```

AST · строки 81–89

```
83 Объявляет — UWorld* FoundWorld = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
85 Если (FoundWorld && FoundWorld->GetGameInstance())
87   Вызывает RegisterWithGameInstance(FoundWorld->GetGameInstance())
```

<a id="sym-1330013"></a>

## UBlueprintAsyncActionBase::RegisterWithGameInstance

Source/Runtime/Engine/Private/Kismet/BlueprintAsyncActionBase.cpp, строка 91 · function

```
void UBlueprintAsyncActionBase::RegisterWithGameInstance(UGameInstance * GameInstance)
```

AST · строки 91–104

```
93 Если (GameInstance)
95   Объявляет — UGameInstance* OldGameInstance = RegisteredWithGameInstance.Get();
96   Если (OldGameInstance)
98     Вызывает OldGameInstance->UnregisterReferencedObject(this)
101   Вызывает GameInstance->RegisterReferencedObject(this)
102   Записывает в RegisteredWithGameInstance значение GameInstance
```

<a id="sym-1330014"></a>

## UBlueprintAsyncActionBase::SetReadyToDestroy

Source/Runtime/Engine/Private/Kismet/BlueprintAsyncActionBase.cpp, строка 106 · function

```
void UBlueprintAsyncActionBase::SetReadyToDestroy()
```

AST · строки 106–116

```
108 Вызывает ClearFlags(RF_StrongRefOnFrame)
110 Объявляет — UGameInstance* OldGameInstance = RegisteredWithGameInstance.Get();
111 Если (OldGameInstance)
113   Вызывает OldGameInstance->UnregisterReferencedObject(this)
114   Вызывает RegisteredWithGameInstance.Reset()
```

<a id="sym-1330015"></a>

## UBlueprintPathsLibrary::UBlueprintPathsLibrary

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 8 · function

```
UBlueprintPathsLibrary::UBlueprintPathsLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-1330016"></a>

## UBlueprintPathsLibrary::ShouldSaveToUserDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 14 · function

```
bool UBlueprintPathsLibrary::ShouldSaveToUserDir()
```

Возвращает результат FPaths::ShouldSaveToUserDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает FPaths::ShouldSaveToUserDir()
```

<a id="sym-1330017"></a>

## UBlueprintPathsLibrary::LaunchDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 19 · function

```
FString UBlueprintPathsLibrary::LaunchDir()
```

Возвращает результат FPaths::LaunchDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FPaths::LaunchDir()
```

<a id="sym-1330018"></a>

## UBlueprintPathsLibrary::EngineDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 24 · function

```
FString UBlueprintPathsLibrary::EngineDir()
```

Возвращает результат FPaths::EngineDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает FPaths::EngineDir()
```

<a id="sym-1330019"></a>

## UBlueprintPathsLibrary::EngineUserDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 29 · function

```
FString UBlueprintPathsLibrary::EngineUserDir()
```

Возвращает результат FPaths::EngineUserDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает FPaths::EngineUserDir()
```

<a id="sym-1330020"></a>

## UBlueprintPathsLibrary::EngineVersionAgnosticUserDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 34 · function

```
FString UBlueprintPathsLibrary::EngineVersionAgnosticUserDir()
```

Возвращает результат FPaths::EngineVersionAgnosticUserDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает FPaths::EngineVersionAgnosticUserDir()
```

<a id="sym-1330021"></a>

## UBlueprintPathsLibrary::EngineContentDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 39 · function

```
FString UBlueprintPathsLibrary::EngineContentDir()
```

Возвращает результат FPaths::EngineContentDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает FPaths::EngineContentDir()
```

<a id="sym-1330022"></a>

## UBlueprintPathsLibrary::EngineConfigDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 44 · function

```
FString UBlueprintPathsLibrary::EngineConfigDir()
```

Возвращает результат FPaths::EngineConfigDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает FPaths::EngineConfigDir()
```

<a id="sym-1330023"></a>

## UBlueprintPathsLibrary::EngineIntermediateDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 49 · function

```
FString UBlueprintPathsLibrary::EngineIntermediateDir()
```

Возвращает результат FPaths::EngineIntermediateDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает FPaths::EngineIntermediateDir()
```

<a id="sym-1330024"></a>

## UBlueprintPathsLibrary::EngineSavedDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 54 · function

```
FString UBlueprintPathsLibrary::EngineSavedDir()
```

Возвращает результат FPaths::EngineSavedDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает FPaths::EngineSavedDir()
```

<a id="sym-1330025"></a>

## UBlueprintPathsLibrary::EnginePluginsDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 59 · function

```
FString UBlueprintPathsLibrary::EnginePluginsDir()
```

Возвращает результат FPaths::EnginePluginsDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает FPaths::EnginePluginsDir()
```

<a id="sym-1330026"></a>

## UBlueprintPathsLibrary::EnterpriseDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 64 · function

```
FString UBlueprintPathsLibrary::EnterpriseDir()
```

Возвращает результат FPaths::EnterpriseDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает FPaths::EnterpriseDir()
```

<a id="sym-1330027"></a>

## UBlueprintPathsLibrary::EnterprisePluginsDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 69 · function

```
FString UBlueprintPathsLibrary::EnterprisePluginsDir()
```

Возвращает результат FPaths::EnterprisePluginsDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает FPaths::EnterprisePluginsDir()
```

<a id="sym-1330028"></a>

## UBlueprintPathsLibrary::EnterpriseFeaturePackDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 74 · function

```
FString UBlueprintPathsLibrary::EnterpriseFeaturePackDir()
```

Возвращает результат FPaths::EnterpriseFeaturePackDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает FPaths::EnterpriseFeaturePackDir()
```

<a id="sym-1330029"></a>

## UBlueprintPathsLibrary::RootDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 79 · function

```
FString UBlueprintPathsLibrary::RootDir()
```

Возвращает результат FPaths::RootDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает FPaths::RootDir()
```

<a id="sym-1330030"></a>

## UBlueprintPathsLibrary::ProjectDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 84 · function

```
FString UBlueprintPathsLibrary::ProjectDir()
```

Возвращает результат FPaths::ProjectDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает FPaths::ProjectDir()
```

<a id="sym-1330031"></a>

## UBlueprintPathsLibrary::ProjectUserDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 89 · function

```
FString UBlueprintPathsLibrary::ProjectUserDir()
```

Возвращает результат FPaths::ProjectUserDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает FPaths::ProjectUserDir()
```

<a id="sym-1330032"></a>

## UBlueprintPathsLibrary::ProjectContentDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 94 · function

```
FString UBlueprintPathsLibrary::ProjectContentDir()
```

Возвращает результат FPaths::ProjectContentDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает FPaths::ProjectContentDir()
```

<a id="sym-1330033"></a>

## UBlueprintPathsLibrary::ProjectConfigDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 99 · function

```
FString UBlueprintPathsLibrary::ProjectConfigDir()
```

Возвращает результат FPaths::ProjectConfigDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает FPaths::ProjectConfigDir()
```

<a id="sym-1330034"></a>

## UBlueprintPathsLibrary::ProjectSavedDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 104 · function

```
FString UBlueprintPathsLibrary::ProjectSavedDir()
```

Возвращает результат FPaths::ProjectSavedDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает FPaths::ProjectSavedDir()
```

<a id="sym-1330035"></a>

## UBlueprintPathsLibrary::ProjectIntermediateDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 109 · function

```
FString UBlueprintPathsLibrary::ProjectIntermediateDir()
```

Возвращает результат FPaths::ProjectIntermediateDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает FPaths::ProjectIntermediateDir()
```

<a id="sym-1330036"></a>

## UBlueprintPathsLibrary::ShaderWorkingDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 114 · function

```
FString UBlueprintPathsLibrary::ShaderWorkingDir()
```

Возвращает результат FPaths::ShaderWorkingDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает FPaths::ShaderWorkingDir()
```

<a id="sym-1330037"></a>

## UBlueprintPathsLibrary::ProjectPluginsDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 119 · function

```
FString UBlueprintPathsLibrary::ProjectPluginsDir()
```

Возвращает результат FPaths::ProjectPluginsDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает FPaths::ProjectPluginsDir()
```

<a id="sym-1330038"></a>

## UBlueprintPathsLibrary::ProjectModsDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 124 · function

```
FString UBlueprintPathsLibrary::ProjectModsDir()
```

Возвращает результат FPaths::ProjectModsDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает FPaths::ProjectModsDir()
```

<a id="sym-1330039"></a>

## UBlueprintPathsLibrary::HasProjectPersistentDownloadDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 129 · function

```
bool UBlueprintPathsLibrary::HasProjectPersistentDownloadDir()
```

Возвращает результат FPaths::HasProjectPersistentDownloadDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает FPaths::HasProjectPersistentDownloadDir()
```

<a id="sym-1330040"></a>

## UBlueprintPathsLibrary::ProjectPersistentDownloadDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 134 · function

```
FString UBlueprintPathsLibrary::ProjectPersistentDownloadDir()
```

Возвращает результат FPaths::ProjectPersistentDownloadDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает FPaths::ProjectPersistentDownloadDir()
```

<a id="sym-1330041"></a>

## UBlueprintPathsLibrary::SourceConfigDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 139 · function

```
FString UBlueprintPathsLibrary::SourceConfigDir()
```

Возвращает результат FPaths::SourceConfigDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает FPaths::SourceConfigDir()
```

<a id="sym-1330042"></a>

## UBlueprintPathsLibrary::GeneratedConfigDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 144 · function

```
FString UBlueprintPathsLibrary::GeneratedConfigDir()
```

Возвращает результат FPaths::GeneratedConfigDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает FPaths::GeneratedConfigDir()
```

<a id="sym-1330043"></a>

## UBlueprintPathsLibrary::SandboxesDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 149 · function

```
FString UBlueprintPathsLibrary::SandboxesDir()
```

Возвращает результат FPaths::SandboxesDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает FPaths::SandboxesDir()
```

<a id="sym-1330044"></a>

## UBlueprintPathsLibrary::ProfilingDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 154 · function

```
FString UBlueprintPathsLibrary::ProfilingDir()
```

Возвращает результат FPaths::ProfilingDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает FPaths::ProfilingDir()
```

<a id="sym-1330045"></a>

## UBlueprintPathsLibrary::ScreenShotDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 159 · function

```
FString UBlueprintPathsLibrary::ScreenShotDir()
```

Возвращает результат FPaths::ScreenShotDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает FPaths::ScreenShotDir()
```

<a id="sym-1330046"></a>

## UBlueprintPathsLibrary::BugItDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 164 · function

```
FString UBlueprintPathsLibrary::BugItDir()
```

Возвращает результат FPaths::BugItDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает FPaths::BugItDir()
```

<a id="sym-1330047"></a>

## UBlueprintPathsLibrary::VideoCaptureDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 169 · function

```
FString UBlueprintPathsLibrary::VideoCaptureDir()
```

Возвращает результат FPaths::VideoCaptureDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает FPaths::VideoCaptureDir()
```

<a id="sym-1330048"></a>

## UBlueprintPathsLibrary::ProjectLogDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 174 · function

```
FString UBlueprintPathsLibrary::ProjectLogDir()
```

Возвращает результат FPaths::ProjectLogDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает FPaths::ProjectLogDir()
```

<a id="sym-1330049"></a>

## UBlueprintPathsLibrary::AutomationDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 179 · function

```
FString UBlueprintPathsLibrary::AutomationDir()
```

Возвращает результат FPaths::AutomationDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает FPaths::AutomationDir()
```

<a id="sym-1330050"></a>

## UBlueprintPathsLibrary::AutomationTransientDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 184 · function

```
FString UBlueprintPathsLibrary::AutomationTransientDir()
```

Возвращает результат FPaths::AutomationTransientDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает FPaths::AutomationTransientDir()
```

<a id="sym-1330051"></a>

## UBlueprintPathsLibrary::AutomationLogDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 189 · function

```
FString UBlueprintPathsLibrary::AutomationLogDir()
```

Возвращает результат FPaths::AutomationLogDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает FPaths::AutomationLogDir()
```

<a id="sym-1330052"></a>

## UBlueprintPathsLibrary::CloudDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 194 · function

```
FString UBlueprintPathsLibrary::CloudDir()
```

Возвращает результат FPaths::CloudDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает FPaths::CloudDir()
```

<a id="sym-1330053"></a>

## UBlueprintPathsLibrary::GameDevelopersDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 199 · function

```
FString UBlueprintPathsLibrary::GameDevelopersDir()
```

Возвращает результат FPaths::GameDevelopersDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает FPaths::GameDevelopersDir()
```

<a id="sym-1330054"></a>

## UBlueprintPathsLibrary::GameUserDeveloperDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 204 · function

```
FString UBlueprintPathsLibrary::GameUserDeveloperDir()
```

Возвращает результат FPaths::GameUserDeveloperDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает FPaths::GameUserDeveloperDir()
```

<a id="sym-1330055"></a>

## UBlueprintPathsLibrary::DiffDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 209 · function

```
FString UBlueprintPathsLibrary::DiffDir()
```

Возвращает результат FPaths::DiffDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает FPaths::DiffDir()
```

<a id="sym-1330056"></a>

## UBlueprintPathsLibrary::GetEngineLocalizationPaths

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 214 · function

```
const TArray<FString> & UBlueprintPathsLibrary::GetEngineLocalizationPaths()
```

Возвращает результат FPaths::GetEngineLocalizationPaths без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 214–217

```
216 Возвращает FPaths::GetEngineLocalizationPaths()
```

<a id="sym-1330057"></a>

## UBlueprintPathsLibrary::GetEditorLocalizationPaths

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 219 · function

```
const TArray<FString> & UBlueprintPathsLibrary::GetEditorLocalizationPaths()
```

Возвращает результат FPaths::GetEditorLocalizationPaths без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 219–222

```
221 Возвращает FPaths::GetEditorLocalizationPaths()
```

<a id="sym-1330058"></a>

## UBlueprintPathsLibrary::GetPropertyNameLocalizationPaths

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 224 · function

```
const TArray<FString> & UBlueprintPathsLibrary::GetPropertyNameLocalizationPaths()
```

Возвращает результат FPaths::GetPropertyNameLocalizationPaths без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 224–227

```
226 Возвращает FPaths::GetPropertyNameLocalizationPaths()
```

<a id="sym-1330059"></a>

## UBlueprintPathsLibrary::GetToolTipLocalizationPaths

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 229 · function

```
const TArray<FString> & UBlueprintPathsLibrary::GetToolTipLocalizationPaths()
```

Возвращает результат FPaths::GetToolTipLocalizationPaths без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 229–232

```
231 Возвращает FPaths::GetToolTipLocalizationPaths()
```

<a id="sym-1330060"></a>

## UBlueprintPathsLibrary::GetGameLocalizationPaths

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 234 · function

```
const TArray<FString> & UBlueprintPathsLibrary::GetGameLocalizationPaths()
```

Возвращает результат FPaths::GetGameLocalizationPaths без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 234–237

```
236 Возвращает FPaths::GetGameLocalizationPaths()
```

<a id="sym-1330061"></a>

## UBlueprintPathsLibrary::GetRestrictedFolderNames

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 239 · function

```
const TArray<FString> & UBlueprintPathsLibrary::GetRestrictedFolderNames()
```

Возвращает результат FPaths::GetRestrictedFolderNames без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 239–242

```
241 Возвращает FPaths::GetRestrictedFolderNames()
```

<a id="sym-1330062"></a>

## UBlueprintPathsLibrary::IsRestrictedPath

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 244 · function

```
bool UBlueprintPathsLibrary::IsRestrictedPath(const FString & InPath)
```

Возвращает результат FPaths::IsRestrictedPath с аргументами InPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает FPaths::IsRestrictedPath(InPath)
```

<a id="sym-1330063"></a>

## UBlueprintPathsLibrary::GameAgnosticSavedDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 249 · function

```
FString UBlueprintPathsLibrary::GameAgnosticSavedDir()
```

Возвращает результат FPaths::GameAgnosticSavedDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает FPaths::GameAgnosticSavedDir()
```

<a id="sym-1330064"></a>

## UBlueprintPathsLibrary::EngineSourceDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 254 · function

```
FString UBlueprintPathsLibrary::EngineSourceDir()
```

Возвращает результат FPaths::EngineSourceDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает FPaths::EngineSourceDir()
```

<a id="sym-1330065"></a>

## UBlueprintPathsLibrary::GameSourceDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 259 · function

```
FString UBlueprintPathsLibrary::GameSourceDir()
```

Возвращает результат FPaths::GameSourceDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает FPaths::GameSourceDir()
```

<a id="sym-1330066"></a>

## UBlueprintPathsLibrary::FeaturePackDir

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 264 · function

```
FString UBlueprintPathsLibrary::FeaturePackDir()
```

Возвращает результат FPaths::FeaturePackDir без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает FPaths::FeaturePackDir()
```

<a id="sym-1330067"></a>

## UBlueprintPathsLibrary::IsProjectFilePathSet

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 269 · function

```
bool UBlueprintPathsLibrary::IsProjectFilePathSet()
```

Возвращает результат FPaths::IsProjectFilePathSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает FPaths::IsProjectFilePathSet()
```

<a id="sym-1330068"></a>

## UBlueprintPathsLibrary::GetProjectFilePath

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 274 · function

```
FString UBlueprintPathsLibrary::GetProjectFilePath()
```

Возвращает результат FPaths::GetProjectFilePath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает FPaths::GetProjectFilePath()
```

<a id="sym-1330069"></a>

## UBlueprintPathsLibrary::SetProjectFilePath

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 279 · function

```
void UBlueprintPathsLibrary::SetProjectFilePath(const FString & NewGameProjectFilePath)
```

Передаёт управление FPaths::SetProjectFilePath с аргументами NewGameProjectFilePath. Сам вызов записан как отдельная инструкция.

AST · строки 279–282

```
281 Вызывает FPaths::SetProjectFilePath(NewGameProjectFilePath)
```

<a id="sym-1330070"></a>

## UBlueprintPathsLibrary::GetExtension

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 284 · function

```
FString UBlueprintPathsLibrary::GetExtension(const FString & InPath,bool bIncludeDot)
```

Возвращает результат FPaths::GetExtension с аргументами InPath, bIncludeDot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает FPaths::GetExtension(InPath, bIncludeDot)
```

<a id="sym-1330071"></a>

## UBlueprintPathsLibrary::GetCleanFilename

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 289 · function

```
FString UBlueprintPathsLibrary::GetCleanFilename(const FString & InPath)
```

Возвращает результат FPaths::GetCleanFilename с аргументами InPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает FPaths::GetCleanFilename(InPath)
```

<a id="sym-1330072"></a>

## UBlueprintPathsLibrary::GetBaseFilename

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 294 · function

```
FString UBlueprintPathsLibrary::GetBaseFilename(const FString & InPath,bool bRemovePath)
```

Возвращает результат FPaths::GetBaseFilename с аргументами InPath, bRemovePath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает FPaths::GetBaseFilename(InPath, bRemovePath)
```

<a id="sym-1330073"></a>

## UBlueprintPathsLibrary::GetPath

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 299 · function

```
FString UBlueprintPathsLibrary::GetPath(const FString & InPath)
```

Возвращает результат FPaths::GetPath с аргументами InPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–302

```
301 Возвращает FPaths::GetPath(InPath)
```

<a id="sym-1330074"></a>

## UBlueprintPathsLibrary::ChangeExtension

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 304 · function

```
FString UBlueprintPathsLibrary::ChangeExtension(const FString & InPath,const FString & InNewExtension)
```

Возвращает результат FPaths::ChangeExtension с аргументами InPath, InNewExtension. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 304–307

```
306 Возвращает FPaths::ChangeExtension(InPath, InNewExtension)
```

<a id="sym-1330075"></a>

## UBlueprintPathsLibrary::SetExtension

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 309 · function

```
FString UBlueprintPathsLibrary::SetExtension(const FString & InPath,const FString & InNewExtension)
```

Возвращает результат FPaths::SetExtension с аргументами InPath, InNewExtension. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 309–312

```
311 Возвращает FPaths::SetExtension(InPath, InNewExtension)
```

<a id="sym-1330076"></a>

## UBlueprintPathsLibrary::FileExists

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 314 · function

```
bool UBlueprintPathsLibrary::FileExists(const FString & InPath)
```

Возвращает результат FPaths::FileExists с аргументами InPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–317

```
316 Возвращает FPaths::FileExists(InPath)
```

<a id="sym-1330077"></a>

## UBlueprintPathsLibrary::DirectoryExists

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 319 · function

```
bool UBlueprintPathsLibrary::DirectoryExists(const FString & InPath)
```

Возвращает результат FPaths::DirectoryExists с аргументами InPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает FPaths::DirectoryExists(InPath)
```

<a id="sym-1330078"></a>

## UBlueprintPathsLibrary::IsDrive

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 324 · function

```
bool UBlueprintPathsLibrary::IsDrive(const FString & InPath)
```

Возвращает результат FPaths::IsDrive с аргументами InPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–327

```
326 Возвращает FPaths::IsDrive(InPath)
```

<a id="sym-1330079"></a>

## UBlueprintPathsLibrary::IsRelative

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 329 · function

```
bool UBlueprintPathsLibrary::IsRelative(const FString & InPath)
```

Возвращает результат FPaths::IsRelative с аргументами InPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 329–332

```
331 Возвращает FPaths::IsRelative(InPath)
```

<a id="sym-1330080"></a>

## UBlueprintPathsLibrary::NormalizeFilename

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 334 · function

```
void UBlueprintPathsLibrary::NormalizeFilename(const FString & InPath,FString & OutPath)
```

AST · строки 334–338

```
336 Записывает в OutPath значение InPath
337 Вызывает FPaths::NormalizeFilename(OutPath)
```

<a id="sym-1330081"></a>

## UBlueprintPathsLibrary::IsSamePath

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 340 · function

```
bool UBlueprintPathsLibrary::IsSamePath(const FString & PathA,const FString & PathB)
```

Возвращает результат FPaths::IsSamePath с аргументами PathA, PathB. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–343

```
342 Возвращает FPaths::IsSamePath(PathA, PathB)
```

<a id="sym-1330082"></a>

## UBlueprintPathsLibrary::NormalizeDirectoryName

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 345 · function

```
void UBlueprintPathsLibrary::NormalizeDirectoryName(const FString & InPath,FString & OutPath)
```

AST · строки 345–349

```
347 Записывает в OutPath значение InPath
348 Вызывает FPaths::NormalizeDirectoryName(OutPath)
```

<a id="sym-1330083"></a>

## UBlueprintPathsLibrary::CollapseRelativeDirectories

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 351 · function

```
bool UBlueprintPathsLibrary::CollapseRelativeDirectories(const FString & InPath,FString & OutPath)
```

AST · строки 351–355

```
353 Записывает в OutPath значение InPath
354 Возвращает FPaths::CollapseRelativeDirectories(OutPath)
```

<a id="sym-1330084"></a>

## UBlueprintPathsLibrary::RemoveDuplicateSlashes

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 357 · function

```
void UBlueprintPathsLibrary::RemoveDuplicateSlashes(const FString & InPath,FString & OutPath)
```

AST · строки 357–361

```
359 Записывает в OutPath значение InPath
360 Вызывает FPaths::RemoveDuplicateSlashes(OutPath)
```

<a id="sym-1330085"></a>

## UBlueprintPathsLibrary::MakeStandardFilename

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 363 · function

```
void UBlueprintPathsLibrary::MakeStandardFilename(const FString & InPath,FString & OutPath)
```

AST · строки 363–367

```
365 Записывает в OutPath значение InPath
366 Вызывает FPaths::MakeStandardFilename(OutPath)
```

<a id="sym-1330086"></a>

## UBlueprintPathsLibrary::MakePlatformFilename

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 369 · function

```
void UBlueprintPathsLibrary::MakePlatformFilename(const FString & InPath,FString & OutPath)
```

AST · строки 369–373

```
371 Записывает в OutPath значение InPath
372 Вызывает FPaths::MakePlatformFilename(OutPath)
```

<a id="sym-1330087"></a>

## UBlueprintPathsLibrary::MakePathRelativeTo

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 375 · function

```
bool UBlueprintPathsLibrary::MakePathRelativeTo(const FString & InPath,const FString & InRelativeTo,FString & OutPath)
```

AST · строки 375–379

```
377 Записывает в OutPath значение InPath
378 Возвращает FPaths::MakePathRelativeTo(OutPath, *InRelativeTo)
```

<a id="sym-1330088"></a>

## UBlueprintPathsLibrary::ConvertRelativePathToFull

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 381 · function

```
FString UBlueprintPathsLibrary::ConvertRelativePathToFull(const FString & InPath,const FString & InBasePath)
```

AST · строки 381–391

```
383 Если (InBasePath.Len() > 0)
385   Возвращает FPaths::ConvertRelativePathToFull(InBasePath, InPath)
387 Иначе
389   Возвращает FPaths::ConvertRelativePathToFull(InPath)
```

<a id="sym-1330089"></a>

## UBlueprintPathsLibrary::ConvertToSandboxPath

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 393 · function

```
FString UBlueprintPathsLibrary::ConvertToSandboxPath(const FString & InPath,const FString & InSandboxName)
```

Возвращает результат FPaths::ConvertToSandboxPath с аргументами InPath, *InSandboxName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–396

```
395 Возвращает FPaths::ConvertToSandboxPath(InPath, *InSandboxName)
```

<a id="sym-1330090"></a>

## UBlueprintPathsLibrary::ConvertFromSandboxPath

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 398 · function

```
FString UBlueprintPathsLibrary::ConvertFromSandboxPath(const FString & InPath,const FString & InSandboxName)
```

Возвращает результат FPaths::ConvertFromSandboxPath с аргументами InPath, *InSandboxName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–401

```
400 Возвращает FPaths::ConvertFromSandboxPath(InPath, *InSandboxName)
```

<a id="sym-1330091"></a>

## UBlueprintPathsLibrary::CreateTempFilename

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 403 · function

```
FString UBlueprintPathsLibrary::CreateTempFilename(const FString & Path,const FString & Prefix,const FString & Extension)
```

Возвращает результат FPaths::CreateTempFilename с аргументами *Path, *Prefix, *Extension. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает FPaths::CreateTempFilename(*Path, *Prefix, *Extension)
```

<a id="sym-1330092"></a>

## UBlueprintPathsLibrary::GetInvalidFileSystemChars

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 408 · function

```
FString UBlueprintPathsLibrary::GetInvalidFileSystemChars()
```

Возвращает результат FPaths::GetInvalidFileSystemChars без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 408–411

```
410 Возвращает FPaths::GetInvalidFileSystemChars()
```

<a id="sym-1330093"></a>

## UBlueprintPathsLibrary::MakeValidFileName

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 413 · function

```
FString UBlueprintPathsLibrary::MakeValidFileName(const FString & InString,const FString & InReplacementChar)
```

AST · строки 413–423

```
415 Если (InReplacementChar.Len() > 0)
417   Возвращает FPaths::MakeValidFileName(InString, InReplacementChar[0])
419 Иначе
421   Возвращает FPaths::MakeValidFileName(InString)
```

<a id="sym-1330094"></a>

## UBlueprintPathsLibrary::ValidatePath

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 425 · function

```
void UBlueprintPathsLibrary::ValidatePath(const FString & InPath,bool & bDidSucceed,FText & OutReason)
```

AST · строки 425–428

```
427 Записывает в bDidSucceed значение FPaths::ValidatePath(InPath, &OutReason)
```

<a id="sym-1330095"></a>

## UBlueprintPathsLibrary::Split

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 430 · function

```
void UBlueprintPathsLibrary::Split(const FString & InPath,FString & PathPart,FString & FilenamePart,FString & ExtensionPart)
```

Передаёт управление FPaths::Split с аргументами InPath, PathPart, FilenamePart, ExtensionPart. Сам вызов записан как отдельная инструкция.

AST · строки 430–433

```
432 Вызывает FPaths::Split(InPath, PathPart, FilenamePart, ExtensionPart)
```

<a id="sym-1330096"></a>

## UBlueprintPathsLibrary::GetRelativePathToRoot

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 435 · function

```
const FString & UBlueprintPathsLibrary::GetRelativePathToRoot()
```

Возвращает результат FPaths::GetRelativePathToRoot без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 435–438

```
437 Возвращает FPaths::GetRelativePathToRoot()
```

<a id="sym-1330097"></a>

## UBlueprintPathsLibrary::Combine

Source/Runtime/Engine/Private/Kismet/BlueprintPathsLibrary.cpp, строка 440 · function

```
FString UBlueprintPathsLibrary::Combine(const TArray<FString> & InPaths)
```

AST · строки 440–460

```
442 Объявляет — FString OutString;
443 Если (InPaths.Num() == 1)
446   Записывает в OutString значение InPaths[0]
448 Иначе
448   Если (InPaths.Num() > 1)
451     Записывает в OutString значение InPaths[0]
453     Цикл — for (int PathIdx = 1; PathIdx < InPaths.Num(); ++PathIdx)
455       Записывает в OutString значение FPaths::Combine(OutString, InPaths[PathIdx])
459 Возвращает OutString
```

<a id="sym-1330098"></a>

## UPlatformGameInstance::PostInitProperties

Source/Runtime/Engine/Private/Kismet/BlueprintPlatformLibrary.cpp, строка 12 · function

```
void UPlatformGameInstance::PostInitProperties()
```

AST · строки 12–30

```
15 Вызывает Super::PostInitProperties()
17 Вызывает FCoreDelegates::ApplicationWillDeactivateDelegate.AddUObject(this, &UPlatformGameInstance::ApplicationWillDeactivateDelegate_Handler)
18 Вызывает FCoreDelegates::ApplicationHasReactivatedDelegate.AddUObject(this, &UPlatformGameInstance::ApplicationHasReactivatedDelegate_Handler)
19 Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.AddUObject(this, &UPlatformGameInstance::ApplicationWillEnterBackgroundDelegate_Handler)
20 Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.AddUObject(this, &UPlatformGameInstance::ApplicationHasEnteredForegroundDelegate_Handler)
21 Вызывает FCoreDelegates::GetApplicationWillTerminateDelegate().AddUObject(this, &UPlatformGameInstance::ApplicationWillTerminateDelegate_Handler)
22 Вызывает FCoreDelegates::ApplicationShouldUnloadResourcesDelegate.AddUObject(this, &UPlatformGameInstance::ApplicationShouldUnloadResourcesDelegate_Handler)
23 Вызывает FCoreDelegates::ApplicationReceivedStartupArgumentsDelegate.AddUObject(this, &UPlatformGameInstance::ApplicationReceivedStartupArgumentsDelegate_Handler)
24 Вызывает FCoreDelegates::ApplicationRegisteredForRemoteNotificationsDelegate.AddUObject(this, &UPlatformGameInstance::ApplicationRegisteredForRemoteNotificationsDelegate_Handler)
25 Вызывает FCoreDelegates::ApplicationRegisteredForUserNotificationsDelegate.AddUObject(this, &UPlatformGameInstance::ApplicationRegisteredForUserNotificationsDelegate_Handler)
26 Вызывает FCoreDelegates::ApplicationFailedToRegisterForRemoteNotificationsDelegate.AddUObject(this, &UPlatformGameInstance::ApplicationFailedToRegisterForRemoteNotificationsDelegate_Handler)
27 Вызывает FCoreDelegates::ApplicationReceivedRemoteNotificationDelegate.AddUObject(this, &UPlatformGameInstance::ApplicationReceivedRemoteNotificationDelegate_Handler)
28 Вызывает FCoreDelegates::ApplicationReceivedLocalNotificationDelegate.AddUObject(this, &UPlatformGameInstance::ApplicationReceivedLocalNotificationDelegate_Handler)
29 Вызывает FCoreDelegates::ApplicationReceivedScreenOrientationChangedNotificationDelegate.AddUObject(this, &UPlatformGameInstance::ApplicationReceivedScreenOrientationChangedNotificationDelegate_Handler)
```

<a id="sym-1330099"></a>

## UPlatformGameInstance::BeginDestroy

Source/Runtime/Engine/Private/Kismet/BlueprintPlatformLibrary.cpp, строка 32 · function

```
void UPlatformGameInstance::BeginDestroy()
```

AST · строки 32–50

```
35 Вызывает FCoreDelegates::ApplicationWillDeactivateDelegate.RemoveAll(this)
36 Вызывает FCoreDelegates::ApplicationHasReactivatedDelegate.RemoveAll(this)
37 Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.RemoveAll(this)
38 Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.RemoveAll(this)
39 Вызывает FCoreDelegates::GetApplicationWillTerminateDelegate().RemoveAll(this)
40 Вызывает FCoreDelegates::ApplicationShouldUnloadResourcesDelegate.RemoveAll(this)
41 Вызывает FCoreDelegates::ApplicationReceivedStartupArgumentsDelegate.RemoveAll(this)
42 Вызывает FCoreDelegates::ApplicationRegisteredForRemoteNotificationsDelegate.RemoveAll(this)
43 Вызывает FCoreDelegates::ApplicationRegisteredForUserNotificationsDelegate.RemoveAll(this)
44 Вызывает FCoreDelegates::ApplicationFailedToRegisterForRemoteNotificationsDelegate.RemoveAll(this)
45 Вызывает FCoreDelegates::ApplicationReceivedRemoteNotificationDelegate.RemoveAll(this)
46 Вызывает FCoreDelegates::ApplicationReceivedLocalNotificationDelegate.RemoveAll(this)
47 Вызывает FCoreDelegates::ApplicationReceivedScreenOrientationChangedNotificationDelegate.RemoveAll(this)
49 Вызывает Super::BeginDestroy()
```

<a id="sym-1330100"></a>

## UPlatformGameInstance::ApplicationReceivedScreenOrientationChangedNotificationDelegate_Handler

Source/Runtime/Engine/Private/Kismet/BlueprintPlatformLibrary.cpp, строка 52 · function

```
void UPlatformGameInstance::ApplicationReceivedScreenOrientationChangedNotificationDelegate_Handler(int32 inScreenOrientation)
```

AST · строки 52–55

```
54 Вызывает ApplicationReceivedScreenOrientationChangedNotificationDelegate.Broadcast((EScreenOrientation::Type)inScreenOrientation)
```

<a id="sym-1330101"></a>

## UPlatformGameInstance::ApplicationReceivedRemoteNotificationDelegate_Handler

Source/Runtime/Engine/Private/Kismet/BlueprintPlatformLibrary.cpp, строка 57 · function

```
void UPlatformGameInstance::ApplicationReceivedRemoteNotificationDelegate_Handler(FString inFString,int32 inAppState)
```

AST · строки 57–60

```
59 Вызывает ApplicationReceivedRemoteNotificationDelegate.Broadcast(inFString, (EApplicationState::Type)inAppState)
```

<a id="sym-1330102"></a>

## UPlatformGameInstance::ApplicationReceivedLocalNotificationDelegate_Handler

Source/Runtime/Engine/Private/Kismet/BlueprintPlatformLibrary.cpp, строка 62 · function

```
void UPlatformGameInstance::ApplicationReceivedLocalNotificationDelegate_Handler(FString inFString,int32 inInt,int32 inAppState)
```

AST · строки 62–65

```
64 Вызывает ApplicationReceivedLocalNotificationDelegate.Broadcast(inFString, inInt, (EApplicationState::Type)inAppState)
```

<a id="sym-1330103"></a>

## UBlueprintPlatformLibrary::UBlueprintPlatformLibrary

Source/Runtime/Engine/Private/Kismet/BlueprintPlatformLibrary.cpp, строка 71 · function

```
UBlueprintPlatformLibrary::UBlueprintPlatformLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 71–88

```
72 Инициализирует — : Super(ObjectInitializer)
74 Если (platformService == nullptr)
76   Объявляет — FString ModuleName;
77   Вызывает GConfig->GetString(TEXT("LocalNotification"), TEXT("DefaultPlatformService"), ModuleName, GEngineIni)
79   Если (ModuleName.Len() > 0)
82     Если (ILocalNotificationModule* Module = FModuleManager::LoadModulePtr<ILocalNotificationModule>(*ModuleName))
84       Записывает в platformService значение Module->GetLocalNotificationService()
```

<a id="sym-1330104"></a>

## UBlueprintPlatformLibrary::ClearAllLocalNotifications

Source/Runtime/Engine/Private/Kismet/BlueprintPlatformLibrary.cpp, строка 90 · function

```
void UBlueprintPlatformLibrary::ClearAllLocalNotifications()
```

AST · строки 90–99

```
92 Если (platformService == nullptr)
94   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "ClearAllLocalNotifications(): No local notification service")
95   Завершает вызов без значения
98 Вызывает platformService->ClearAllLocalNotifications()
```

<a id="sym-1330105"></a>

## UBlueprintPlatformLibrary::ScheduleLocalNotificationAtTime

Source/Runtime/Engine/Private/Kismet/BlueprintPlatformLibrary.cpp, строка 101 · function

```
int32 UBlueprintPlatformLibrary::ScheduleLocalNotificationAtTime(const FDateTime & FireDateTime,bool inLocalTime,const FText & Title,const FText & Body,const FText & Action,const FString & ActivationEvent)
```

AST · строки 101–112

```
103 Если (platformService == nullptr)
105   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "ScheduleLocalNotificationAtTime(): No local notification service")
106   Возвращает -1
109 Вызывает UE_LOGF(LogBlueprintUserMessages, Log, "Scheduling notification %ls at %d/%d/%d %d:%d:%d %ls", *(Title.ToString()), FireDateTime.GetMonth(), FireDateTime.GetDay(), FireDateTime.GetYear(), FireDateTime.GetHour(), FireDateTime.GetMinute(), FireDateTime.GetSecond(), inLocalTime ? TEXT("Local") : TEXT("UTC"))
111 Возвращает platformService->ScheduleLocalNotificationAtTime(FireDateTime, inLocalTime, Title, Body, Action, ActivationEvent)
```

<a id="sym-1330106"></a>

## UBlueprintPlatformLibrary::ScheduleLocalNotificationFromNow

Source/Runtime/Engine/Private/Kismet/BlueprintPlatformLibrary.cpp, строка 114 · function

```
int32 UBlueprintPlatformLibrary::ScheduleLocalNotificationFromNow(int32 inSecondsFromNow,const FText & Title,const FText & Body,const FText & Action,const FString & ActivationEvent)
```

AST · строки 114–120

```
116 Объявляет — FDateTime TargetTime = FDateTime::Now();
117 Обновляет TargetTime операцией += с FTimespan::FromSeconds(inSecondsFromNow)
119 Возвращает ScheduleLocalNotificationAtTime(TargetTime, true, Title, Body, Action, ActivationEvent)
```

<a id="sym-1330107"></a>

## UBlueprintPlatformLibrary::ScheduleLocalNotificationBadgeAtTime

Source/Runtime/Engine/Private/Kismet/BlueprintPlatformLibrary.cpp, строка 122 · function

```
int32 UBlueprintPlatformLibrary::ScheduleLocalNotificationBadgeAtTime(const FDateTime & FireDateTime,bool inLocalTime,const FString & ActivationEvent)
```

AST · строки 122–133

```
124 Если (platformService == nullptr)
126   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "ScheduleLocalNotificationBadgeAtTime(): No local notification service")
127   Возвращает -1
130 Вызывает UE_LOGF(LogBlueprintUserMessages, Log, "Scheduling notification badge %ls at %d/%d/%d %d:%d:%d %ls", *ActivationEvent, FireDateTime.GetMonth(), FireDateTime.GetDay(), FireDateTime.GetYear(), FireDateTime.GetHour(), FireDateTime.GetMinute(), FireDateTime.GetSecond(), inLocalTime ? TEXT("Local") : TEXT("UTC"))
132 Возвращает platformService->ScheduleLocalNotificationBadgeAtTime(FireDateTime, inLocalTime, ActivationEvent)
```

<a id="sym-1330108"></a>

## UBlueprintPlatformLibrary::ScheduleLocalNotificationBadgeFromNow

Source/Runtime/Engine/Private/Kismet/BlueprintPlatformLibrary.cpp, строка 135 · function

```
void UBlueprintPlatformLibrary::ScheduleLocalNotificationBadgeFromNow(int32 inSecondsFromNow,const FString & ActivationEvent)
```

AST · строки 135–141

```
137 Объявляет — FDateTime TargetTime = FDateTime::Now();
138 Обновляет TargetTime операцией += с FTimespan::FromSeconds(inSecondsFromNow)
140 Вызывает ScheduleLocalNotificationBadgeAtTime(TargetTime, true, ActivationEvent)
```

<a id="sym-1330109"></a>

## UBlueprintPlatformLibrary::CancelLocalNotification

Source/Runtime/Engine/Private/Kismet/BlueprintPlatformLibrary.cpp, строка 144 · function

```
void UBlueprintPlatformLibrary::CancelLocalNotification(const FString & ActivationEvent)
```

AST · строки 144–155

```
146 Если (platformService == nullptr)
148   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "CancelLocalNotification(): No local notification service")
149   Завершает вызов без значения
152 Вызывает UE_LOGF(LogBlueprintUserMessages, Log, "Canceling notification %ls", *ActivationEvent)
154 Вызывает platformService->CancelLocalNotification(ActivationEvent)
```

<a id="sym-1330110"></a>

## UBlueprintPlatformLibrary::CancelLocalNotificationById

Source/Runtime/Engine/Private/Kismet/BlueprintPlatformLibrary.cpp, строка 158 · function

```
void UBlueprintPlatformLibrary::CancelLocalNotificationById(int32 NotificationId)
```

AST · строки 158–169

```
160 Если (platformService == nullptr)
162   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "CancelLocalNotification(): No local notification service")
163   Завершает вызов без значения
166 Вызывает UE_LOGF(LogBlueprintUserMessages, Log, "Canceling notification %d", NotificationId)
168 Вызывает platformService->CancelLocalNotification(NotificationId)
```

<a id="sym-1330111"></a>

## UBlueprintPlatformLibrary::GetLaunchNotification

Source/Runtime/Engine/Private/Kismet/BlueprintPlatformLibrary.cpp, строка 171 · function

```
void UBlueprintPlatformLibrary::GetLaunchNotification(bool & NotificationLaunchedApp,FString & ActivationEvent,int32 & FireDate)
```

AST · строки 171–180

```
173 Если (platformService == nullptr)
175   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "GetLaunchNotification(): No local notification service")
176   Завершает вызов без значения
179 Вызывает platformService->GetLaunchNotification(NotificationLaunchedApp, ActivationEvent, FireDate)
```

<a id="sym-1330112"></a>

## UBlueprintPlatformLibrary::GetDeviceOrientation

Source/Runtime/Engine/Private/Kismet/BlueprintPlatformLibrary.cpp, строка 182 · function

```
EScreenOrientation::Type UBlueprintPlatformLibrary::GetDeviceOrientation()
```

AST · строки 182–185

```
184 Возвращает ConvertToScreenOrientation(FPlatformMisc::GetDeviceOrientation())
```

<a id="sym-1330113"></a>

## UBlueprintPlatformLibrary::GetAllowedDeviceOrientation

Source/Runtime/Engine/Private/Kismet/BlueprintPlatformLibrary.cpp, строка 188 · function

```
EScreenOrientation::Type UBlueprintPlatformLibrary::GetAllowedDeviceOrientation()
```

AST · строки 188–191

```
190 Возвращает ConvertToScreenOrientation(FPlatformMisc::GetAllowedDeviceOrientation())
```

<a id="sym-1330114"></a>

## UBlueprintPlatformLibrary::SetAllowedDeviceOrientation

Source/Runtime/Engine/Private/Kismet/BlueprintPlatformLibrary.cpp, строка 193 · function

```
void UBlueprintPlatformLibrary::SetAllowedDeviceOrientation(EScreenOrientation::Type NewAllowedDeviceOrientation)
```

AST · строки 193–196

```
195 Вызывает FPlatformMisc::SetAllowedDeviceOrientation(ConvertToDeviceScreenOrientation(NewAllowedDeviceOrientation))
```

<a id="sym-1330115"></a>

## UBlueprintPlatformLibrary::ConvertToScreenOrientation

Source/Runtime/Engine/Private/Kismet/BlueprintPlatformLibrary.cpp, строка 198 · function

```
EScreenOrientation::Type UBlueprintPlatformLibrary::ConvertToScreenOrientation(EDeviceScreenOrientation DeviceScreenOrientation)
```

AST · строки 198–230

```
200 Выбор ветви — switch (DeviceScreenOrientation)
202   Ветка EDeviceScreenOrientation::Portrait
203     Возвращает EScreenOrientation::Portrait
205   Ветка EDeviceScreenOrientation::PortraitUpsideDown
206     Возвращает EScreenOrientation::PortraitUpsideDown
208   Ветка EDeviceScreenOrientation::LandscapeLeft
209     Возвращает EScreenOrientation::LandscapeLeft
211   Ветка EDeviceScreenOrientation::LandscapeRight
212     Возвращает EScreenOrientation::LandscapeRight
214   Ветка EDeviceScreenOrientation::FaceUp
215     Возвращает EScreenOrientation::FaceUp
217   Ветка EDeviceScreenOrientation::FaceDown
218     Возвращает EScreenOrientation::FaceDown
220   Ветка EDeviceScreenOrientation::PortraitSensor
221     Возвращает EScreenOrientation::PortraitSensor
223   Ветка EDeviceScreenOrientation::LandscapeSensor
224     Возвращает EScreenOrientation::LandscapeSensor
226   Ветка EDeviceScreenOrientation::FullSensor
227     Возвращает EScreenOrientation::FullSensor
229 Возвращает EScreenOrientation::Unknown
```

<a id="sym-1330116"></a>

## UBlueprintPlatformLibrary::ConvertToDeviceScreenOrientation

Source/Runtime/Engine/Private/Kismet/BlueprintPlatformLibrary.cpp, строка 232 · function

```
EDeviceScreenOrientation UBlueprintPlatformLibrary::ConvertToDeviceScreenOrientation(EScreenOrientation::Type ScreenOrientation)
```

AST · строки 232–264

```
234 Выбор ветви — switch (ScreenOrientation)
236   Ветка EScreenOrientation::Portrait
237     Возвращает EDeviceScreenOrientation::Portrait
239   Ветка EScreenOrientation::PortraitUpsideDown
240     Возвращает EDeviceScreenOrientation::PortraitUpsideDown
242   Ветка EScreenOrientation::LandscapeLeft
243     Возвращает EDeviceScreenOrientation::LandscapeLeft
245   Ветка EScreenOrientation::LandscapeRight
246     Возвращает EDeviceScreenOrientation::LandscapeRight
248   Ветка EScreenOrientation::FaceUp
249     Возвращает EDeviceScreenOrientation::FaceUp
251   Ветка EScreenOrientation::FaceDown
252     Возвращает EDeviceScreenOrientation::FaceDown
254   Ветка EScreenOrientation::PortraitSensor
255     Возвращает EDeviceScreenOrientation::PortraitSensor
257   Ветка EScreenOrientation::LandscapeSensor
258     Возвращает EDeviceScreenOrientation::LandscapeSensor
260   Ветка EScreenOrientation::FullSensor
261     Возвращает EDeviceScreenOrientation::FullSensor
263 Возвращает EDeviceScreenOrientation::Unknown
```

<a id="sym-1330117"></a>

## UE::BlueprintPropertyHelpers::ResetToDefault

Source/Runtime/Engine/Private/Kismet/BlueprintPropertyHelpers.cpp, строка 6 · function

```
void UE::BlueprintPropertyHelpers::ResetToDefault(void * Instance,const FProperty * Type)
```

Границы Ctags · строки 6–24

```
10 Объявляет — const int32 PropertySize = Type->GetElementSize() * Type->ArrayDim;
11 Если (Type->HasAnyPropertyFlags(CPF_ZeroConstructor))
14   Вызывает FMemory::Memzero(Instance, static_cast<size_t>(PropertySize))
16 Иначе
19   Объявляет — void* StorageSpace = FMemory_Alloca(PropertySize);
20   Вызывает Type->InitializeValue(StorageSpace)
21   Вызывает Type->CopySingleValueToScriptVM(Instance, StorageSpace)
22   Вызывает Type->DestroyValue(StorageSpace)
```

<a id="sym-1330118"></a>

## UE::BlueprintPropertyHelpers::ResetToDefault

Source/Runtime/Engine/Private/Kismet/BlueprintPropertyHelpers.h, строка 9 · prototype

```
void UE::BlueprintPropertyHelpers::ResetToDefault(void * Instance,const FProperty * Type)
```

[Разбор связанной реализации](symbols-1331.md#sym-1330117)

<a id="sym-1330119"></a>

## UE::Kismet::BlueprintTypeConversions::Internal::ConvertType

Source/Runtime/Engine/Private/Kismet/BlueprintTypeConversions.cpp, строка 51 · function

```
void UE::Kismet::BlueprintTypeConversions::Internal::ConvertType(const void * InFromData,void * InToData)
```

AST · строки 51–61

```
53 Объявляет — const TFrom* From = reinterpret_cast<const TFrom*>(InFromData);
54 Вызывает check(From)
55 Объявляет — TTo* To = reinterpret_cast<TTo*>(InToData);
56 Вызывает check(To)
60 Записывает в *To значение TTo(*From)
```

<a id="sym-1330120"></a>

## UE::Kismet::BlueprintTypeConversions::Internal::FindConversionFunction

Source/Runtime/Engine/Private/Kismet/BlueprintTypeConversions.cpp, строка 63 · function

```
ConversionFunctionT UE::Kismet::BlueprintTypeConversions::Internal::FindConversionFunction(const FProperty * InFromProperty,const FProperty * InToProperty)
```

AST · строки 63–90

```
65 Объявляет — ConversionFunctionT Result = nullptr;
67 Если (InFromProperty->IsA<FFloatProperty>() && InToProperty->IsA<FDoubleProperty>())
69   Записывает в Result значение &ConvertType<float, double>
71 Иначе
71   Если (InFromProperty->IsA<FDoubleProperty>() && InToProperty->IsA<FFloatProperty>())
73     Записывает в Result значение &ConvertType<double, float>
75   Иначе
75     Если (InFromProperty->IsA<FStructProperty>() && InToProperty->IsA<FStructProperty>())
77       Объявляет — const FStructProperty* InFromStructProperty = CastFieldChecked<FStructProperty>(InFromProperty);
78       Объявляет — const FStructProperty* InToStructProperty = CastFieldChecked<FStructProperty>(InToProperty);
79       Объявляет — const UScriptStruct* InFromStruct = InFromStructProperty->Struct;
80       Объявляет — const UScriptStruct* InToStruct = InToStructProperty->Struct;
83       Если (TOptional<ConversionFunctionPairT> ConversionPair = FStructConversionTable::Get().GetConversionFunction(InFromStruct, InToStruct))
85         Записывает в Result значение ConversionPair->Get<0>()
89 Возвращает Result
```

<a id="sym-1330121"></a>

## UE::Kismet::BlueprintTypeConversions::Internal::FStructConversionEntry::FStructConversionEntry

Source/Runtime/Engine/Private/Kismet/BlueprintTypeConversions.cpp, строка 96 · function

```
UE::Kismet::BlueprintTypeConversions::Internal::FStructConversionEntry::FStructConversionEntry(GetUScriptStructFunctionT InGetBaseStruct,GetUScriptStructFunctionT InGetVariantFromBaseStruct,GetUScriptStructFunctionT InGetDoubleVariantStruct,GetUScriptStructFunctionT InGetFloatVariantStruct,const TCHAR * InConvertDoubleToFloatFunctionName,const TCHAR * InConvertFloatToDoubleFunctionName,UE::Kismet::BlueprintTypeConversions::ConversionFunctionT InConvertDoubleToFloatImpl,UE::Kismet::BlueprintTypeConversions::ConversionFunctionT InConvertFloatToDoubleImpl)
```

AST · строки 96–115

```
104 Инициализирует — : GetBaseStruct(InGetBaseStruct) , GetVariantFromBaseStruct(InGetVariantFromBaseStruct) , GetDoubleVariantStruct(InGetDoubleVariantStruct) , GetFloatVariantStruct(InGetFloatVariantStruct) , ConvertDoubleToFloatFunctionName(InConvertDoubleToFloatFunctionName) , ConvertFloatToDoubleFunctionName(InConvertFloatToDoubleFunctionName) , ConvertDoubleToFloatImpl(InConvertDoubleToFloatImpl) , ConvertFloatToDoubleImpl(InConvertFloatToDoubleImpl)
113 Записывает в NextEntry значение FStructConversionEntry::GetListHead()
114 Записывает в FStructConversionEntry::GetListHead() значение this
```

<a id="sym-1330122"></a>

## UE::Kismet::BlueprintTypeConversions::Internal::FStructConversionEntry::GetListHead

Source/Runtime/Engine/Private/Kismet/BlueprintTypeConversions.cpp, строка 127 · function

```
FStructConversionEntry * & UE::Kismet::BlueprintTypeConversions::Internal::FStructConversionEntry::GetListHead()
```

Границы Ctags · строки 127–131

```
129 Объявляет — static FStructConversionEntry* ListHead = nullptr;
130 Возвращает ListHead
```

<a id="sym-1330123"></a>

## UE::Kismet::BlueprintTypeConversions::FStructConversionTable::FStructConversionTable

Source/Runtime/Engine/Private/Kismet/BlueprintTypeConversions.cpp, строка 141 · function

```
UE::Kismet::BlueprintTypeConversions::FStructConversionTable::FStructConversionTable()
```

AST · строки 141–185

```
143 Объявляет — using namespace UE::Kismet::BlueprintTypeConversions;
145 Объявляет — UClass* BlueprintTypeConversionsClass = UBlueprintTypeConversions::StaticClass();
146 Вызывает check(BlueprintTypeConversionsClass)
148 Объявляет — Internal::FStructConversionEntry* Entry = Internal::FStructConversionEntry::GetListHead();
149 Цикл с условием — while (Entry)
151   Объявляет — const UScriptStruct* BaseStruct = Entry->GetBaseStruct();
152   Объявляет — const UScriptStruct* VariantFromBaseStruct = Entry->GetVariantFromBaseStruct();
153   Объявляет — const UScriptStruct* DoubleVariantStruct = Entry->GetDoubleVariantStruct();
154   Объявляет — const UScriptStruct* FloatVariantStruct = Entry->GetFloatVariantStruct();
159   Вызывает check(BaseStruct)
160   Вызывает check(FloatVariantStruct)
162   Если (VariantFromBaseStruct)
164     Вызывает StructVariantLookupTable.Add(BaseStruct, VariantFromBaseStruct)
167   Объявляет — const UScriptStruct* FloatKeyEntry = FloatVariantStruct;
168   Объявляет — const UScriptStruct* DoubleKeyEntry = DoubleVariantStruct ? DoubleVariantStruct : BaseStruct;
170   Объявляет — StructVariantPairT ConversionKeyPair1 = { DoubleKeyEntry, FloatKeyEntry };
171   Объявляет — ConversionFunctionPairT ConversionValuePair1 = { Entry->ConvertDoubleToFloatImpl, BlueprintTypeConversionsClass->FindFunctionByName(Entry->ConvertDoubleToFloatFunctionName) };
175   Объявляет — StructVariantPairT ConversionKeyPair2 = { FloatKeyEntry, DoubleKeyEntry };
176   Объявляет — ConversionFunctionPairT ConversionValuePair2 = { Entry->ConvertFloatToDoubleImpl, BlueprintTypeConversionsClass->FindFunctionByName(Entry->ConvertFloatToDoubleFunctionName) };
180   Вызывает ImplicitCastLookupTable.Add(ConversionKeyPair1, ConversionValuePair1)
181   Вызывает ImplicitCastLookupTable.Add(ConversionKeyPair2, ConversionValuePair2)
183   Записывает в Entry значение Entry->NextEntry
```

<a id="sym-1330124"></a>

## UE::Kismet::BlueprintTypeConversions::FStructConversionTable::Get

Source/Runtime/Engine/Private/Kismet/BlueprintTypeConversions.cpp, строка 187 · function

```
const FStructConversionTable & UE::Kismet::BlueprintTypeConversions::FStructConversionTable::Get()
```

Границы Ctags · строки 187–195

```
189 Если (Instance == nullptr)
191   Записывает в Instance значение new FStructConversionTable()
194 Возвращает *Instance
```

<a id="sym-1330125"></a>

## UE::Kismet::BlueprintTypeConversions::FStructConversionTable::GetConversionFunction

Source/Runtime/Engine/Private/Kismet/BlueprintTypeConversions.cpp, строка 197 · function

```
TOptional<ConversionFunctionPairT> UE::Kismet::BlueprintTypeConversions::FStructConversionTable::GetConversionFunction(const UScriptStruct * InFrom,const UScriptStruct * InTo) const
```

AST · строки 197–209

```
199 Объявляет — TOptional<ConversionFunctionPairT> Result;
201 Объявляет — StructVariantPairT Key = GetVariantsFromStructs(InFrom, InTo);
203 Если (const ConversionFunctionPairT* Entry = ImplicitCastLookupTable.Find(Key))
205   Записывает в Result значение *Entry
208 Возвращает Result
```

<a id="sym-1330126"></a>

## UE::Kismet::BlueprintTypeConversions::FStructConversionTable::GetVariantsFromStructs

Source/Runtime/Engine/Private/Kismet/BlueprintTypeConversions.cpp, строка 211 · function

```
FStructConversionTable::StructVariantPairT UE::Kismet::BlueprintTypeConversions::FStructConversionTable::GetVariantsFromStructs(const UScriptStruct * InStruct1,const UScriptStruct * InStruct2) const
```

AST · строки 211–234

```
213 Объявляет — StructVariantPairT Result;
215 Если (const UScriptStruct* const* Variant = StructVariantLookupTable.Find(InStruct1))
217   Записывает в Result.Get<0>() значение *Variant
219 Иначе
221   Записывает в Result.Get<0>() значение InStruct1
224 Если (const UScriptStruct* const* Variant = StructVariantLookupTable.Find(InStruct2))
226   Записывает в Result.Get<1>() значение *Variant
228 Иначе
230   Записывает в Result.Get<1>() значение InStruct2
233 Возвращает Result
```

<a id="sym-1330127"></a>

## UBlueprintTypeConversions::UBlueprintTypeConversions

Source/Runtime/Engine/Private/Kismet/BlueprintTypeConversions.cpp, строка 238 · function

```
UBlueprintTypeConversions::UBlueprintTypeConversions(const FObjectInitializer & ObjectInitializer)
```

AST · строки 238–241

```
239 Инициализирует — : Super(ObjectInitializer)
240 Пустое тело функции.
```

<a id="sym-1330128"></a>

## DEFINE_FUNCTION

Source/Runtime/Engine/Private/Kismet/BlueprintTypeConversions.cpp, строка 245 · function

```
DEFINE_FUNCTION(UBlueprintTypeConversions::execConvertArrayType)
```

AST · строки 245–275

```
247 Объявляет — using namespace UE::Kismet;
249 Объявляет — FArrayProperty* DestArrayProperty = CastFieldChecked<FArrayProperty>(Stack.MostRecentProperty);
250 Объявляет — void* DestArrayAddr = Stack.MostRecentPropertyAddress;
252 Записывает в Stack.MostRecentProperty значение nullptr
253 Вызывает Stack.StepCompiledIn<FArrayProperty>(nullptr)
254 Объявляет — const void* SourceArrayAddr = Stack.MostRecentPropertyAddress;
255 Объявляет — const FArrayProperty* SourceArrayProperty = CastFieldChecked<FArrayProperty>(Stack.MostRecentProperty);
257 Операция — P_FINISH
259 Объявляет — FScriptArrayHelper SourceArray(SourceArrayProperty, SourceArrayAddr);
260 Объявляет — FScriptArrayHelper DestArray(DestArrayProperty, DestArrayAddr);
262 Объявляет — int SourceArraySize = SourceArray.Num();
263 Вызывает DestArray.Resize(SourceArraySize)
265 Объявляет — BlueprintTypeConversions::ConversionFunctionT ConversionFunction = BlueprintTypeConversions::Internal::FindConversionFunction(SourceArrayProperty->Inner, DestArrayProperty->Inner);
267 Вызывает check(ConversionFunction)
269 Цикл — for (int i = 0; i < SourceArraySize; ++i)
271   Объявляет — const void* SrcData = SourceArray.GetRawPtr(i);
272   Объявляет — void* DestData = DestArray.GetRawPtr(i);
273   Вызывает (*ConversionFunction)(SrcData, DestData)
```

<a id="sym-1330129"></a>

## DEFINE_FUNCTION

Source/Runtime/Engine/Private/Kismet/BlueprintTypeConversions.cpp, строка 277 · function

```
DEFINE_FUNCTION(UBlueprintTypeConversions::execConvertSetType)
```

AST · строки 277–309

```
279 Объявляет — using namespace UE::Kismet;
281 Объявляет — FSetProperty* DestSetProperty = CastFieldChecked<FSetProperty>(Stack.MostRecentProperty);
282 Объявляет — void* DestSetAddr = Stack.MostRecentPropertyAddress;
284 Записывает в Stack.MostRecentProperty значение nullptr
285 Вызывает Stack.StepCompiledIn<FSetProperty>(nullptr)
286 Объявляет — const void* SourceSetAddr = Stack.MostRecentPropertyAddress;
287 Объявляет — const FSetProperty* SourceSetProperty = CastFieldChecked<FSetProperty>(Stack.MostRecentProperty);
289 Операция — P_FINISH
291 Объявляет — FScriptSetHelper SourceSet(SourceSetProperty, SourceSetAddr);
292 Объявляет — FScriptSetHelper DestSet(DestSetProperty, DestSetAddr);
294 Вызывает DestSet.EmptyElements(SourceSet.Num())
296 Объявляет — BlueprintTypeConversions::ConversionFunctionT ConversionFunction = BlueprintTypeConversions::Internal::FindConversionFunction(SourceSetProperty->ElementProp, DestSetProperty->ElementProp);
298 Вызывает check(ConversionFunction)
300 Цикл — for (FScriptSetHelper::FIterator It(SourceSet); It; ++It)
302   Объявляет — const void* SrcData = SourceSet.GetElementPtr(It);
303   Объявляет — const int32 NewIndex = DestSet.AddDefaultValue_Invalid_NeedsRehash();
304   Объявляет — void* DestData = DestSet.GetElementPtr(NewIndex);
305   Вызывает (*ConversionFunction)(SrcData, DestData)
308 Вызывает DestSet.Rehash()
```

<a id="sym-1330130"></a>

## DEFINE_FUNCTION

Source/Runtime/Engine/Private/Kismet/BlueprintTypeConversions.cpp, строка 311 · function

```
DEFINE_FUNCTION(UBlueprintTypeConversions::execConvertMapType)
```

AST · строки 311–365

```
313 Объявляет — using namespace UE::Kismet;
315 Объявляет — FMapProperty* DestMapProperty = CastFieldChecked<FMapProperty>(Stack.MostRecentProperty);
316 Объявляет — void* DestMapAddr = Stack.MostRecentPropertyAddress;
318 Записывает в Stack.MostRecentProperty значение nullptr
319 Вызывает Stack.StepCompiledIn<FMapProperty>(nullptr)
320 Объявляет — const void* SourceMapAddr = Stack.MostRecentPropertyAddress;
321 Объявляет — const FMapProperty* SourceMapProperty = CastFieldChecked<FMapProperty>(Stack.MostRecentProperty);
323 Операция — P_FINISH
325 Объявляет — FScriptMapHelper SourceMap(SourceMapProperty, SourceMapAddr);
326 Объявляет — FScriptMapHelper DestMap(DestMapProperty, DestMapAddr);
328 Вызывает DestMap.EmptyValues(SourceMap.Num())
330 Объявляет — BlueprintTypeConversions::ConversionFunctionT KeyConversionFunction = BlueprintTypeConversions::Internal::FindConversionFunction(SourceMapProperty->KeyProp, DestMapProperty->KeyProp);
332 Объявляет — BlueprintTypeConversions::ConversionFunctionT ValueConversionFunction = BlueprintTypeConversions::Internal::FindConversionFunction(SourceMapProperty->ValueProp, DestMapProperty->ValueProp);
335 Цикл — for (FScriptMapHelper::FIterator It(SourceMap); It; ++It)
337   Объявляет — const int32 NewIndex = DestMap.AddDefaultValue_Invalid_NeedsRehash();
339   Объявляет — const void* SourceKeyRawData = SourceMap.GetKeyPtr(It);
340   Объявляет — void* DestinationKeyRawData = DestMap.GetKeyPtr(NewIndex);
342   Если (KeyConversionFunction)
344     Вызывает (*KeyConversionFunction)(SourceKeyRawData, DestinationKeyRawData)
346   Иначе
348     Вызывает SourceMapProperty->KeyProp->CopySingleValue(DestinationKeyRawData, SourceKeyRawData)
351   Объявляет — const void* SourceValueRawData = SourceMap.GetValuePtr(It);
352   Объявляет — void* DestinationValueRawData = DestMap.GetValuePtr(NewIndex);
354   Если (ValueConversionFunction)
356     Вызывает (*ValueConversionFunction)(SourceValueRawData, DestinationValueRawData)
358   Иначе
360     Вызывает SourceMapProperty->ValueProp->CopySingleValue(DestinationValueRawData, SourceValueRawData)
364 Вызывает DestMap.Rehash()
```

<a id="sym-1330131"></a>

## DEFINE_CONVERSION_FUNCTIONS

Source/Runtime/Engine/Private/Kismet/BlueprintTypeConversions.cpp, строка 369 · function

```
DEFINE_CONVERSION_FUNCTIONS(FVector,FVector3d,FVector3f)
```

Возвращает пустой указатель при каждом вызове этой реализации.

Границы Ctags · строки 369–383

```
382 Возвращает nullptr
```

<a id="sym-1330132"></a>

## DEFINE_FUNCTION

Source/Runtime/Engine/Private/Kismet/BlueprintTypeConversions.cpp, строка 385 · function

```
DEFINE_FUNCTION(UBlueprintTypeConversions::MAKE_CONVERSION_EXEC_FUNCTION_NAME (FBox2d,FBox2f))
```

AST · строки 385–395

```
387 Объявляет — using namespace UE::Kismet::BlueprintTypeConversions::Internal;
389 Объявляет — void* DestAddr = Stack.MostRecentPropertyAddress;
390 Записывает в Stack.MostRecentProperty значение nullptr
391 Вызывает Stack.StepCompiledIn(nullptr, nullptr)
392 Объявляет — const void* SourceAddr = Stack.MostRecentPropertyAddress;
393 Операция — P_FINISH
394 Вызывает ConvertType<FBox2d, FBox2f>(SourceAddr, DestAddr)
```

<a id="sym-1330133"></a>

## DEFINE_FUNCTION

Source/Runtime/Engine/Private/Kismet/BlueprintTypeConversions.cpp, строка 397 · function

```
DEFINE_FUNCTION(UBlueprintTypeConversions::MAKE_CONVERSION_EXEC_FUNCTION_NAME (FBox2f,FBox2d))
```

AST · строки 397–407

```
399 Объявляет — using namespace UE::Kismet::BlueprintTypeConversions::Internal;
401 Объявляет — void* DestAddr = Stack.MostRecentPropertyAddress;
402 Записывает в Stack.MostRecentProperty значение nullptr
403 Вызывает Stack.StepCompiledIn(nullptr, nullptr)
404 Объявляет — const void* SourceAddr = Stack.MostRecentPropertyAddress;
405 Операция — P_FINISH
406 Вызывает ConvertType<FBox2f, FBox2d>(SourceAddr, DestAddr)
```

<a id="sym-1330134"></a>

## DEFINE_FUNCTION

Source/Runtime/Engine/Private/Kismet/BlueprintTypeConversions.cpp, строка 420 · function

```
DEFINE_FUNCTION(UBlueprintTypeConversions::MAKE_CONVERSION_EXEC_FUNCTION_NAME (FVector2d,FVector2f))
```

AST · строки 420–430

```
422 Объявляет — using namespace UE::Kismet::BlueprintTypeConversions::Internal;
424 Объявляет — void* DestAddr = Stack.MostRecentPropertyAddress;
425 Записывает в Stack.MostRecentProperty значение nullptr
426 Вызывает Stack.StepCompiledIn(nullptr, nullptr)
427 Объявляет — const void* SourceAddr = Stack.MostRecentPropertyAddress;
428 Операция — P_FINISH
429 Вызывает ConvertType<FVector2d, FVector2f>(SourceAddr, DestAddr)
```

<a id="sym-1330135"></a>

## DEFINE_FUNCTION

Source/Runtime/Engine/Private/Kismet/BlueprintTypeConversions.cpp, строка 432 · function

```
DEFINE_FUNCTION(UBlueprintTypeConversions::MAKE_CONVERSION_EXEC_FUNCTION_NAME (FVector2f,FVector2d))
```

AST · строки 432–442

```
434 Объявляет — using namespace UE::Kismet::BlueprintTypeConversions::Internal;
436 Объявляет — void* DestAddr = Stack.MostRecentPropertyAddress;
437 Записывает в Stack.MostRecentProperty значение nullptr
438 Вызывает Stack.StepCompiledIn(nullptr, nullptr)
439 Объявляет — const void* SourceAddr = Stack.MostRecentPropertyAddress;
440 Операция — P_FINISH
441 Вызывает ConvertType<FVector2f, FVector2d>(SourceAddr, DestAddr)
```

<a id="sym-1330136"></a>

## FImportanceTexture::FImportanceTexture

Source/Runtime/Engine/Private/Kismet/ImportanceSamplingLibrary.cpp, строка 26 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FImportanceTexture::FImportanceTexture()
```

AST · строки 26–26

```
26 Инициализирует — : Size(ForceInitToZero), NumMips(0), Texture(0), Weighting(EImportanceWeight::Luminance)
26 Пустое тело функции.
```

<a id="sym-1330137"></a>

## FImportanceTexture::FImportanceTexture

Source/Runtime/Engine/Private/Kismet/ImportanceSamplingLibrary.cpp, строка 29 · function

```
FImportanceTexture::FImportanceTexture(UTexture2D * SourceTexture,TEnumAsByte<EImportanceWeight::Type> WeightingFunc)
```

Передаёт управление Initialize с аргументами SourceTexture, WeightingFunc. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Initialize(SourceTexture, WeightingFunc)
```

<a id="sym-1330138"></a>

## FImportanceTexture::FImportanceTexture

Source/Runtime/Engine/Private/Kismet/ImportanceSamplingLibrary.cpp, строка 34 · prototype

```
FImportanceTexture::FImportanceTexture(const FImportanceTexture & Other)
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1330139"></a>

## FImportanceTexture::FImportanceTexture

Source/Runtime/Engine/Private/Kismet/ImportanceSamplingLibrary.cpp, строка 35 · prototype

```
FImportanceTexture::FImportanceTexture(FImportanceTexture && Other)
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1330140"></a>

## FImportanceTexture::operator =

Source/Runtime/Engine/Private/Kismet/ImportanceSamplingLibrary.cpp, строка 36 · prototype

```
FImportanceTexture & FImportanceTexture::operator =(const FImportanceTexture & Other)
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1330141"></a>

## FImportanceTexture::operator =

Source/Runtime/Engine/Private/Kismet/ImportanceSamplingLibrary.cpp, строка 37 · prototype

```
FImportanceTexture & FImportanceTexture::operator =(FImportanceTexture && Other)
```

Явное объявление · строки 37–37

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1330142"></a>

## FImportanceTexture::GetColorTrilinear

Source/Runtime/Engine/Private/Kismet/ImportanceSamplingLibrary.cpp, строка 41 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FLinearColor FImportanceTexture::GetColorTrilinear(FVector2D Position,float Mip) const
```

AST · строки 41–48

```
43 Объявляет — float IntMip = FMath::FloorToFloat(Mip);
44 Объявляет — float MipBlend = Mip - IntMip;
45 Объявляет — FLinearColor Color0 = GetColorBilinear(Position, IntMip);
46 Объявляет — FLinearColor Color1 = GetColorBilinear(Position, IntMip + 1.f);
47 Возвращает FMath::Lerp(Color0, Color1, MipBlend)
```

<a id="sym-1330143"></a>

## FImportanceTexture::GetColorBilinear

Source/Runtime/Engine/Private/Kismet/ImportanceSamplingLibrary.cpp, строка 50 · function

```
FLinearColor FImportanceTexture::GetColorBilinear(FVector2D Position,int32 Mip) const
```

AST · строки 50–78

```
52 Если (LinearTextureData.IsEmpty())
54   Возвращает FLinearColor(EForceInit())
56 Объявляет — int32 iMip = FMath::Clamp(Mip, 0, NumMips - 1);
57 Объявляет — FIntPoint MipSize(((Size.X - 1) >> iMip) + 1, ((Size.Y - 1) >> iMip) + 1);
58 Объявляет — size_t LevelStart = 4 * (Size.X * Size.Y - MipSize.X * MipSize.Y) / 3;
60 Объявляет — FVector2D TexelPos = Position * FVector2D(MipSize - FIntPoint(1,1));
61 Объявляет — FIntPoint IntPos( FMath::Clamp(FMath::FloorToInt(TexelPos.X), 0, MipSize.X - 1), FMath::Clamp(FMath::FloorToInt(TexelPos.Y), 0, MipSize.Y - 1));
64 Объявляет — FVector2D TexelBlend = TexelPos - FVector2D(IntPos);
67 Объявляет — size_t TextureOffset = LevelStart + IntPos.Y * MipSize.X + IntPos.X;
68 Объявляет — FLinearColor Color00(LinearTextureData[TextureOffset]);
69 Если (MipSize.X == 1 || MipSize.Y == 1)
69   Возвращает Color00
72 Объявляет — FLinearColor Color01(LinearTextureData[TextureOffset + MipSize.X]);
73 Объявляет — FLinearColor Color10(LinearTextureData[TextureOffset + 1]);
74 Объявляет — FLinearColor Color11(LinearTextureData[TextureOffset + MipSize.X + 1]);
75 Возвращает FMath::Lerp( FMath::Lerp(Color00, Color10, TexelBlend.X), FMath::Lerp(Color01, Color11, TexelBlend.X), TexelBlend.Y)
```

<a id="sym-1330144"></a>

## ImportanceWeightLinear

Source/Runtime/Engine/Private/Kismet/ImportanceSamplingLibrary.cpp, строка 80 · function

```
float ImportanceWeightLinear(FLinearColor LinearTexel,TEnumAsByte<EImportanceWeight::Type> WeightingFunc)
```

AST · строки 80–90

```
82 Выбор ветви — switch (WeightingFunc)
83   Ветка EImportanceWeight::Luminance
83     Возвращает LinearTexel.GetLuminance()
84   Ветка EImportanceWeight::Red
84     Возвращает LinearTexel.R
85   Ветка EImportanceWeight::Green
85     Возвращает LinearTexel.G
86   Ветка EImportanceWeight::Blue
86     Возвращает LinearTexel.B
87   Ветка EImportanceWeight::Alpha
87     Возвращает LinearTexel.A
89 Возвращает 1.f
```

<a id="sym-1330145"></a>

## FImportanceTexture::ImportanceWeight

Source/Runtime/Engine/Private/Kismet/ImportanceSamplingLibrary.cpp, строка 92 · function

```
float FImportanceTexture::ImportanceWeight(FColor Texel,TEnumAsByte<EImportanceWeight::Type> WeightingFunc) const
```

AST · строки 92–96

```
94 Объявляет — FLinearColor LinearTexel = (Texture.IsValid() && Texture->SRGB) ? FLinearColor(Texel) : Texel.ReinterpretAsLinear();
95 Возвращает ImportanceWeightLinear(LinearTexel, WeightingFunc)
```

<a id="sym-1330146"></a>

## FetchTextureData

Source/Runtime/Engine/Private/Kismet/ImportanceSamplingLibrary.cpp, строка 101 · function

```
void FetchTextureData(TArray<FLinearColor> & LinearTextureData,FIntPoint & Size,int & NumMips,UTexture2D * SourceTexture)
```

AST · строки 101–145

```
105 Объявляет — TArray<ColorType*> MipData;
106 Объявляет — int32 SourceMips = SourceTexture->GetNumMips();
107 Объявляет — int32 FirstMip = FMath::Max(0, SourceMips - MAX_MIP_LEVELS);
108 Записывает в NumMips значение SourceMips - FirstMip
109 Вызывает MipData.AddZeroed(NumMips)
111 Вызывает SourceTexture->GetMipData(FirstMip, reinterpret_cast<void**>(MipData.GetData()))
115 Объявляет — FIntPoint SrcSize = FIntPoint(SourceTexture->GetSizeX(), SourceTexture->GetSizeY());
117 Записывает в Size значение FIntPoint(((SrcSize.X - 1) >> FirstMip) + 1, ((SrcSize.Y - 1) >> FirstMip) + 1)
118 Объявляет — FIntPoint LastMipSize(((Size.X - 1) >> (NumMips - 1)) + 1, ((Size.Y - 1) >> (NumMips - 1)) + 1);
119 Объявляет — size_t MipDataSize = (4 * Size.X * Size.Y - LastMipSize.X * LastMipSize.Y) / 3;
120 Вызывает LinearTextureData.SetNumUninitialized(MipDataSize)
121 Цикл — for (int32 mip = 0; mip < NumMips; ++mip)
122   Объявляет — FIntPoint LevelSize(((Size.X - 1) >> mip) + 1, ((Size.Y - 1) >> mip) + 1);
123   Объявляет — size_t LevelStart = (Size.X * Size.Y - LevelSize.X * LevelSize.Y) * 4 / 3;
124   Цикл — for (int Index = 0, NumPixels = LevelSize.X * LevelSize.Y; Index < NumPixels; Index++)
126     Объявляет — ColorType Texel = MipData[mip][Index];
127     Если (std::is_same_v<ColorType, FColor>)
130       Записывает в LinearTextureData[LevelStart + Index] значение SourceTexture->SRGB ? FLinearColor(Texel) : Texel.ReinterpretAsLinear()
132     Иначе
134       Записывает в LinearTextureData[LevelStart + Index] значение FLinearColor(Texel)
141 Перебор — for (auto MipLevel : MipData)
143   Вызывает FMemory::Free(MipLevel)
```

<a id="sym-1330147"></a>

## FImportanceTexture::Initialize

Source/Runtime/Engine/Private/Kismet/ImportanceSamplingLibrary.cpp, строка 147 · function

```
void FImportanceTexture::Initialize(UTexture2D * SourceTexture,TEnumAsByte<EImportanceWeight::Type> WeightingFunc)
```

AST · строки 147–205

```
149 Ветка препроцессора — #if WITH_EDITOR
152   Если (SourceTexture && SourceTexture->IsCompiling())
154     Вызывает FTextureCompilingManager::Get().FinishCompilation({ SourceTexture })
159 Записывает в Texture значение SourceTexture
160 Записывает в Weighting значение WeightingFunc
162 Если (!SourceTexture)
164   Вызывает FFrame::KismetExecutionMessage(TEXT("Importance Texture is missing a source texture"), ELogVerbosity::Error)
165   Завершает вызов без значения
168 Выбор ветви — switch (SourceTexture->GetPixelFormat())
170   Ветка EPixelFormat::PF_B8G8R8A8
171     Вызывает FetchTextureData<FColor>(LinearTextureData, Size, NumMips, SourceTexture)
172     Выходит из ближайшего цикла или switch — break;
173   Ветка EPixelFormat::PF_FloatRGBA
174     Вызывает FetchTextureData<FFloat16Color>(LinearTextureData, Size, NumMips, SourceTexture)
175     Выходит из ближайшего цикла или switch — break;
176   Ветка EPixelFormat::PF_A32B32G32R32F
177     Вызывает FetchTextureData<FLinearColor>(LinearTextureData, Size, NumMips, SourceTexture)
178     Выходит из ближайшего цикла или switch — break;
179   Ветка default
180     Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Importance Texture does not support texture format %d"), SourceTexture->GetPixelFormat()), ELogVerbosity::Error)
181     Записывает в Texture значение nullptr
182     Завершает вызов без значения
186 Вызывает MarginalCDF.SetNumUninitialized(Size.Y + 1)
187 Вызывает ConditionalCDF.SetNumUninitialized((Size.X + 1) * Size.Y)
188 Записывает в MarginalCDF[0] значение 0.f
190 Цикл — for (int y = 1; y <= Size.Y; ++y)
194   Объявляет — FLinearColor *ColorRow = &LinearTextureData[(y - 1) * Size.X];
195   Объявляет — float *CDFRow = &ConditionalCDF[(y - 1) * (Size.X + 1)];
196   Записывает в CDFRow[0] значение 0.f
197   Цикл — for (int x = 1; x <= Size.X; ++x)
199     Записывает в CDFRow[x] значение CDFRow[x - 1] + ImportanceWeightLinear(ColorRow[x - 1], WeightingFunc)
203   Записывает в MarginalCDF[y] значение MarginalCDF[y - 1] + CDFRow[Size.X]
```

<a id="sym-1330148"></a>

## FImportanceTexture::ImportanceSample

Source/Runtime/Engine/Private/Kismet/ImportanceSamplingLibrary.cpp, строка 207 · function

```
void FImportanceTexture::ImportanceSample(const FVector2D & Rand,int Samples,float Intensity,FVector2D & SamplePosition,FLinearColor & SampleColor,float & SampleIntensity,float & SampleSize) const
```

AST · строки 207–267

```
209 Если (!Texture.IsValid())
211   Завершает вызов без значения
215 Объявляет — float YRand = MarginalCDF[Size.Y] * FMath::Frac(Rand.Y);
216 Объявляет — FIntPoint YTexel(0, Size.Y);
217 Цикл с условием — while (YTexel.Y - YTexel.X > BINARY_SEARCH_LIMIT)
219   Объявляет — int32 Mid = YTexel.X + ((YTexel.Y - YTexel.X) >> 1);
220   Записывает в YTexel значение (MarginalCDF[Mid] < YRand) ? FIntPoint(Mid, YTexel.Y) : FIntPoint(YTexel.X, Mid)
222 Цикл с условием — while (YTexel.X < YTexel.Y && MarginalCDF[YTexel.X + 1] < YRand)
224   Операция — ++YTexel.X
226 Записывает в YTexel.Y значение YTexel.X + 1
229 Объявляет — const float *CDFRow = &ConditionalCDF[(Size.X + 1) * YTexel.X];
230 Объявляет — float XRand = CDFRow[Size.X] * FMath::Frac(Rand.X);
231 Объявляет — FIntPoint XTexel(0, Size.X);
232 Цикл с условием — while (XTexel.Y - XTexel.X > BINARY_SEARCH_LIMIT)
234   Объявляет — int32 Mid = XTexel.X + ((XTexel.Y - XTexel.X) >> 1);
235   Записывает в XTexel значение (CDFRow[Mid] < XRand) ? FIntPoint(Mid, XTexel.Y) : FIntPoint(XTexel.X, Mid)
237 Цикл с условием — while (XTexel.X < XTexel.Y && CDFRow[XTexel.X + 1] < XRand)
239   Операция — ++XTexel.X
241 Записывает в XTexel.Y значение XTexel.X + 1
244 Объявляет — FVector2D IntervalStart(CDFRow[XTexel.X], MarginalCDF[YTexel.X]);
245 Объявляет — FVector2D IntervalEnd(CDFRow[XTexel.Y], MarginalCDF[YTexel.Y]);
246 Объявляет — FVector2D Interval = IntervalEnd - IntervalStart;
247 Объявляет — FVector2D TexelRand = (FVector2D(XRand, YRand) - IntervalStart) / Interval;
248 Записывает в SamplePosition значение (FVector2D(float(XTexel.X), float(YTexel.X)) + TexelRand) / FVector2D(Size)
251 Объявляет — float Jacobian = Size.X * Size.Y / MarginalCDF[Size.Y];
252 Объявляет — float Probability = Interval.X * Jacobian;
255 Объявляет — float Scale = 1.f / (float(Samples) * Probability);
256 Записывает в SampleSize значение 4.f * FMath::Sqrt(0.5f * Scale)
264 Объявляет — float MipLevel = 0.5 * FMath::Log2(Size.X * Size.Y * Scale);
265 Записывает в SampleColor значение GetColorTrilinear(SamplePosition, MipLevel)
266 Записывает в SampleIntensity значение Intensity * Scale * Jacobian
```

<a id="sym-1330149"></a>

## UImportanceSamplingLibrary::UImportanceSamplingLibrary

Source/Runtime/Engine/Private/Kismet/ImportanceSamplingLibrary.cpp, строка 269 · function

```
UImportanceSamplingLibrary::UImportanceSamplingLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 269–272

```
270 Инициализирует — : Super(ObjectInitializer)
271 Пустое тело функции.
```

<a id="sym-1330150"></a>

## UImportanceSamplingLibrary::RandomSobolFloat

Source/Runtime/Engine/Private/Kismet/ImportanceSamplingLibrary.cpp, строка 274 · function

```
float UImportanceSamplingLibrary::RandomSobolFloat(int32 Index,int32 Dimension,float Seed)
```

AST · строки 274–278

```
276 Записывает в Dimension значение FMath::Clamp<int32>(Dimension, 0, FSobol::MaxDimension)
277 Возвращает FSobol::Evaluate(Index, Dimension, int32(Seed * 0x1000000))
```

<a id="sym-1330151"></a>

## UImportanceSamplingLibrary::NextSobolFloat

Source/Runtime/Engine/Private/Kismet/ImportanceSamplingLibrary.cpp, строка 280 · function

```
float UImportanceSamplingLibrary::NextSobolFloat(int32 Index,int32 Dimension,float Value)
```

AST · строки 280–284

```
282 Записывает в Dimension значение FMath::Clamp<int32>(Dimension, 0, FSobol::MaxDimension)
283 Возвращает FSobol::Next(Index, Dimension, Value)
```

<a id="sym-1330152"></a>

## UImportanceSamplingLibrary::RandomSobolCell2D

Source/Runtime/Engine/Private/Kismet/ImportanceSamplingLibrary.cpp, строка 286 · function

```
FVector2D UImportanceSamplingLibrary::RandomSobolCell2D(int32 Index,int32 NumCells,FVector2D Cell,FVector2D Seed)
```

AST · строки 286–290

```
288 Объявляет — int32 CellBits = FMath::Clamp<int32>(FGenericPlatformMath::CeilLogTwo(NumCells), 0, FSobol::MaxCell2DBits);
289 Возвращает FSobol::Evaluate(Index, CellBits, Cell.IntPoint(), (Seed * 0x1000000).IntPoint())
```

<a id="sym-1330153"></a>

## UImportanceSamplingLibrary::NextSobolCell2D

Source/Runtime/Engine/Private/Kismet/ImportanceSamplingLibrary.cpp, строка 292 · function

```
FVector2D UImportanceSamplingLibrary::NextSobolCell2D(int32 Index,int32 NumCells,FVector2D Value)
```

AST · строки 292–296

```
294 Объявляет — int32 CellBits = FMath::Clamp<int32>(FGenericPlatformMath::CeilLogTwo(NumCells), 0, FSobol::MaxCell2DBits);
295 Возвращает FSobol::Next(Index, CellBits, Value)
```

<a id="sym-1330154"></a>

## UImportanceSamplingLibrary::RandomSobolCell3D

Source/Runtime/Engine/Private/Kismet/ImportanceSamplingLibrary.cpp, строка 298 · function

```
FVector UImportanceSamplingLibrary::RandomSobolCell3D(int32 Index,int32 NumCells,FVector Cell,FVector Seed)
```

AST · строки 298–304

```
300 Объявляет — int32 CellBits = FMath::Clamp<int32>(FGenericPlatformMath::CeilLogTwo(NumCells), 0, FSobol::MaxCell3DBits);
301 Объявляет — FIntVector ICell = FIntVector(int32(Cell.X), int32(Cell.Y), int32(Cell.Z));
302 Объявляет — FIntVector ISeed = FIntVector(int32(Seed.X * 0x1000000), int32(Seed.Y * 0x1000000), int32(Seed.Z * 0x1000000));
303 Возвращает FSobol::Evaluate(Index, CellBits, ICell, ISeed)
```

<a id="sym-1330155"></a>

## UImportanceSamplingLibrary::NextSobolCell3D

Source/Runtime/Engine/Private/Kismet/ImportanceSamplingLibrary.cpp, строка 306 · function

```
FVector UImportanceSamplingLibrary::NextSobolCell3D(int32 Index,int32 NumCells,FVector Value)
```

AST · строки 306–310

```
308 Объявляет — int32 CellBits = FMath::Clamp<int32>(FGenericPlatformMath::CeilLogTwo(NumCells), 0, FSobol::MaxCell3DBits);
309 Возвращает FSobol::Next(Index, CellBits, Value)
```

<a id="sym-1330156"></a>

## UImportanceSamplingLibrary::MakeImportanceTexture

Source/Runtime/Engine/Private/Kismet/ImportanceSamplingLibrary.cpp, строка 312 · function

```
FImportanceTexture UImportanceSamplingLibrary::MakeImportanceTexture(UTexture2D * SourceTexture,TEnumAsByte<EImportanceWeight::Type> WeightingFunc)
```

Возвращает результат FImportanceTexture с аргументами SourceTexture, WeightingFunc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–315

```
314 Возвращает FImportanceTexture(SourceTexture, WeightingFunc)
```

<a id="sym-1330157"></a>

## UImportanceSamplingLibrary::BreakImportanceTexture

Source/Runtime/Engine/Private/Kismet/ImportanceSamplingLibrary.cpp, строка 317 · function

```
void UImportanceSamplingLibrary::BreakImportanceTexture(const FImportanceTexture & ImportanceTexture,UTexture2D * & Texture,TEnumAsByte<EImportanceWeight::Type> & WeightingFunc)
```

AST · строки 317–321

```
319 Записывает в Texture значение ImportanceTexture.Texture.Get()
320 Записывает в WeightingFunc значение ImportanceTexture.Weighting
```

<a id="sym-1330158"></a>

## UImportanceSamplingLibrary::ImportanceSample

Source/Runtime/Engine/Private/Kismet/ImportanceSamplingLibrary.cpp, строка 323 · function

```
void UImportanceSamplingLibrary::ImportanceSample(const FImportanceTexture & Texture,const FVector2D & Rand,int Samples,float Intensity,FVector2D & SamplePosition,FLinearColor & SampleColor,float & SampleIntensity,float & SampleSize)
```

Передаёт управление Texture.ImportanceSample с аргументами Rand, Samples, Intensity, SamplePosition, SampleColor, SampleIntensity, SampleSize. Сам вызов записан как отдельная инструкция.

AST · строки 323–327

```
326 Вызывает Texture.ImportanceSample(Rand, Samples, Intensity, SamplePosition, SampleColor, SampleIntensity, SampleSize)
```

<a id="sym-1330159"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogArray,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1330160"></a>

## UE::KismetArray::Private::SortHelper

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 32 · function

```
void UE::KismetArray::Private::SortHelper(TArray<T> & InArray,bool bStableSort,EArraySortOrder SortOrder,InLessThanFunc && LessThanFunc={},InGreaterThanFunc && GreaterThanFunc={})
```

AST · строки 32–61

```
39 Если (!bStableSort)
41   Если (SortOrder == EArraySortOrder::Ascending)
43     Вызывает InArray.Sort(Forward<InLessThanFunc>(LessThanFunc))
45   Иначе
47     Вызывает InArray.Sort(Forward<InGreaterThanFunc>(GreaterThanFunc))
50 Иначе
52   Если (SortOrder == EArraySortOrder::Ascending)
54     Вызывает InArray.StableSort(Forward<InLessThanFunc>(LessThanFunc))
56   Иначе
58     Вызывает InArray.StableSort(Forward<InGreaterThanFunc>(GreaterThanFunc))
```

<a id="sym-1330161"></a>

## UKismetArrayLibrary::UKismetArrayLibrary

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 64 · function

```
UKismetArrayLibrary::UKismetArrayLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 64–115

```
65 Инициализирует — : Super(ObjectInitializer)
67 Вызывает FBlueprintSupport::RegisterBlueprintWarning( FBlueprintWarningDeclaration ( GetOutOfBoundsWarning, LOCTEXT("GetOutOfBoundsWarning", "Array read access out of bounds") ) )
73 Вызывает FBlueprintSupport::RegisterBlueprintWarning( FBlueprintWarningDeclaration ( SetOutOfBoundsWarning, LOCTEXT("SetOutOfBoundsWarning", "Array assignment access out of bounds") ) )
79 Вызывает FBlueprintSupport::RegisterBlueprintWarning( FBlueprintWarningDeclaration ( InsertOutOfBoundsWarning, LOCTEXT("InsertOutOfBoundsWarning", "Array insertion out of bounds") ) )
85 Вызывает FBlueprintSupport::RegisterBlueprintWarning( FBlueprintWarningDeclaration ( RemoveOutOfBoundsWarning, LOCTEXT("RemoveOutOfBoundsWarning", "Array removal out of bounds") ) )
91 Вызывает FBlueprintSupport::RegisterBlueprintWarning( FBlueprintWarningDeclaration ( ResizeArrayNegativeWarning, LOCTEXT("ResizeArrayNegativeWarning", "Array resized to negative size") ) )
97 Вызывает FBlueprintSupport::RegisterBlueprintWarning( FBlueprintWarningDeclaration( SwapElementsInArrayWarning, LOCTEXT("SwapElementsInArrayWarning", "Array swap access out of bounds") ) )
103 Вызывает FBlueprintSupport::RegisterBlueprintWarning( FBlueprintWarningDeclaration( RandomAccessToEmptyArrayWarning, LOCTEXT("RandomAccessToEmptyArrayWarning", "Random access to empty array") ) )
109 Вызывает FBlueprintSupport::RegisterBlueprintWarning( FBlueprintWarningDeclaration( ReachedMaximumContainerSizeWarning, LOCTEXT("ReachedMaximumContainerSizeWarning", "Container has reached maximum size") ) )
```

<a id="sym-1330162"></a>

## UKismetArrayLibrary::FilterArray

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 117 · function

```
void UKismetArrayLibrary::FilterArray(const TArray<AActor * > & TargetArray,TSubclassOf<class AActor> FilterClass,TArray<AActor * > & FilteredArray)
```

AST · строки 117–128

```
119 Вызывает FilteredArray.Empty()
120 Цикл — for (auto It = TargetArray.CreateConstIterator(); It; It++)
122   Объявляет — AActor* TargetElement = (*It);
123   Если (TargetElement && TargetElement->IsA(FilterClass))
125     Вызывает FilteredArray.Add(TargetElement)
```

<a id="sym-1330163"></a>

## UKismetArrayLibrary::SortStringArray

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 130 · function

```
void UKismetArrayLibrary::SortStringArray(TArray<FString> & TargetArray,bool bStableSort,EArraySortOrder SortOrder)
```

Передаёт управление UE::KismetArray::Private::SortHelper с аргументами TargetArray, bStableSort, SortOrder. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает UE::KismetArray::Private::SortHelper(TargetArray, bStableSort, SortOrder)
```

<a id="sym-1330164"></a>

## UKismetArrayLibrary::SortNameArray

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 135 · function

```
void UKismetArrayLibrary::SortNameArray(TArray<FName> & TargetArray,bool bStableSort,bool bLexicalSort,EArraySortOrder SortOrder)
```

AST · строки 135–148

```
137 Объявляет — const auto LessThan = [bLexicalSort](const FName& A, const FName& B) { return bLexicalSort ? FNameLexicalLess{}(A, B) : FNameFastLess{}(A, B); };
142 Объявляет — const auto GreaterThan = [bLexicalSort](const FName& A, const FName& B) { return bLexicalSort ? FNameLexicalLess{}(B, A) : FNameFastLess{}(B, A); };
147 Вызывает UE::KismetArray::Private::SortHelper(TargetArray, bStableSort, SortOrder, LessThan, GreaterThan)
```

<a id="sym-1330165"></a>

## UKismetArrayLibrary::SortNameArray::__anon02ffbf390102

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 138 · function

```
UKismetArrayLibrary::SortNameArray::__anon02ffbf390102(const FName& A, const FName& B)
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — [bLexicalSort]
139 Возвращает bLexicalSort ? FNameLexicalLess{}(A, B) : FNameFastLess{}(A, B)
```

<a id="sym-1330166"></a>

## UKismetArrayLibrary::SortNameArray::__anon02ffbf390202

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 143 · function

```
UKismetArrayLibrary::SortNameArray::__anon02ffbf390202(const FName& A, const FName& B)
```

Лямбда AST · строки 143–145

```
142 Захват лямбды — [bLexicalSort]
144 Возвращает bLexicalSort ? FNameLexicalLess{}(B, A) : FNameFastLess{}(B, A)
```

<a id="sym-1330167"></a>

## UKismetArrayLibrary::SortByteArray

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 150 · function

```
void UKismetArrayLibrary::SortByteArray(TArray<uint8> & TargetArray,bool bStableSort,EArraySortOrder SortOrder)
```

Передаёт управление UE::KismetArray::Private::SortHelper с аргументами TargetArray, bStableSort, SortOrder. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает UE::KismetArray::Private::SortHelper(TargetArray, bStableSort, SortOrder)
```

<a id="sym-1330168"></a>

## UKismetArrayLibrary::SortIntArray

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 155 · function

```
void UKismetArrayLibrary::SortIntArray(TArray<int32> & TargetArray,bool bStableSort,EArraySortOrder SortOrder)
```

Передаёт управление UE::KismetArray::Private::SortHelper с аргументами TargetArray, bStableSort, SortOrder. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает UE::KismetArray::Private::SortHelper(TargetArray, bStableSort, SortOrder)
```

<a id="sym-1330169"></a>

## UKismetArrayLibrary::SortInt64Array

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 160 · function

```
void UKismetArrayLibrary::SortInt64Array(TArray<int64> & TargetArray,bool bStableSort,EArraySortOrder SortOrder)
```

Передаёт управление UE::KismetArray::Private::SortHelper с аргументами TargetArray, bStableSort, SortOrder. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает UE::KismetArray::Private::SortHelper(TargetArray, bStableSort, SortOrder)
```

<a id="sym-1330170"></a>

## UKismetArrayLibrary::SortFloatArray

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 165 · function

```
void UKismetArrayLibrary::SortFloatArray(TArray<double> & TargetArray,bool bStableSort,EArraySortOrder SortOrder)
```

Передаёт управление UE::KismetArray::Private::SortHelper с аргументами TargetArray, bStableSort, SortOrder. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает UE::KismetArray::Private::SortHelper(TargetArray, bStableSort, SortOrder)
```

<a id="sym-1330171"></a>

## UKismetArrayLibrary::GenericArray_Add

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 170 · function

```
int32 UKismetArrayLibrary::GenericArray_Add(void * TargetArray,const FArrayProperty * ArrayProp,const void * NewItem)
```

AST · строки 170–189

```
172 Объявляет — int32 NewIndex = INDEX_NONE;
173 Если ( TargetArray )
175   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, TargetArray);
176   Если (ArrayHelper.Num() < MaxSupportedArraySize)
178     Объявляет — FProperty* InnerProp = ArrayProp->Inner;
180     Записывает в NewIndex значение ArrayHelper.AddValue()
181     Вызывает InnerProp->CopySingleValueToScriptVM(ArrayHelper.GetRawPtr(NewIndex), NewItem)
183   Иначе
185     Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Attempted add to array '%s' beyond the maximum supported capacity!"), *ArrayProp->GetName()), ELogVerbosity::Warning, ReachedMaximumContainerSizeWarning)
188 Возвращает NewIndex
```

<a id="sym-1330172"></a>

## UKismetArrayLibrary::GenericArray_AddUnique

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 191 · function

```
int32 UKismetArrayLibrary::GenericArray_AddUnique(void * TargetArray,const FArrayProperty * ArrayProp,const void * NewItem)
```

AST · строки 191–213

```
193 Объявляет — int32 NewIndex = INDEX_NONE;
194 Если (TargetArray)
196   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, TargetArray);
197   Объявляет — FProperty* InnerProp = ArrayProp->Inner;
199   Если (GenericArray_Find(TargetArray, ArrayProp, NewItem) == INDEX_NONE)
201     Если (ArrayHelper.Num() < MaxSupportedArraySize)
203       Записывает в NewIndex значение ArrayHelper.AddValue()
204       Вызывает InnerProp->CopySingleValueToScriptVM(ArrayHelper.GetRawPtr(NewIndex), NewItem)
206     Иначе
208       Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Attempted add to array '%s' beyond the maximum supported capacity!"), *ArrayProp->GetName()), ELogVerbosity::Warning, ReachedMaximumContainerSizeWarning)
212 Возвращает NewIndex
```

<a id="sym-1330173"></a>

## UKismetArrayLibrary::GenericArray_Identical

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 215 · function

```
bool UKismetArrayLibrary::GenericArray_Identical(void * ArrayA,const FArrayProperty * ArrayAProp,void * ArrayB,const FArrayProperty * ArrayBProp)
```

AST · строки 215–245

```
217 Если (ArrayA && ArrayB)
219   Объявляет — FProperty* InnerAProp = ArrayAProp->Inner;
221   Если (InnerAProp->SameType(ArrayBProp->Inner))
223     Объявляет — FScriptArrayHelper ArrayAHelper(ArrayAProp, ArrayA);
224     Объявляет — FScriptArrayHelper ArrayBHelper(ArrayBProp, ArrayB);
226     Объявляет — const int32 ArrayANum = ArrayAHelper.Num();
227     Если (ArrayANum != ArrayBHelper.Num())
229       Возвращает false
232     Цикл — for (int32 Index = 0; Index < ArrayANum; ++Index)
234       Если (!InnerAProp->Identical(ArrayAHelper.GetRawPtr(Index), ArrayBHelper.GetRawPtr(Index)))
236         Возвращает false
240     Возвращает true
244 Возвращает false
```

<a id="sym-1330174"></a>

## UKismetArrayLibrary::GenericArray_Append

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 247 · function

```
void UKismetArrayLibrary::GenericArray_Append(void * TargetArray,const FArrayProperty * TargetArrayProp,void * SourceArray,const FArrayProperty * SourceArrayProperty)
```

AST · строки 247–279

```
249 Если (TargetArray && SourceArray)
251   Объявляет — FScriptArrayHelper TargetArrayHelper(TargetArrayProp, TargetArray);
252   Объявляет — FScriptArrayHelper SourceArrayHelper(SourceArrayProperty, SourceArray);
254   Если (SourceArrayHelper.Num() > 0)
256     Объявляет — FProperty* InnerProp = TargetArrayProp->Inner;
261     Объявляет — const int32 MaxIdx = MaxSupportedArraySize - 1;
262     Объявляет — const int32 AddNum = FMath::Min(SourceArrayHelper.Num(), MaxIdx - GetLastIndex(TargetArrayHelper));
263     Если (AddNum > 0)
265       Объявляет — int32 StartIdx = TargetArrayHelper.AddValues(AddNum);
266       Цикл — for (int32 x = 0; x < AddNum; ++x, ++StartIdx)
268         Вызывает InnerProp->CopySingleValueToScriptVM(TargetArrayHelper.GetRawPtr(StartIdx), SourceArrayHelper.GetRawPtr(x))
273     Если (AddNum < SourceArrayHelper.Num())
275       Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Attempted append to array '%s' beyond the maximum supported capacity!"), *TargetArrayProp->GetName()), ELogVerbosity::Warning, ReachedMaximumContainerSizeWarning)
```

<a id="sym-1330175"></a>

## UKismetArrayLibrary::GenericArray_Insert

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 281 · function

```
void UKismetArrayLibrary::GenericArray_Insert(void * TargetArray,const FArrayProperty * ArrayProp,const void * NewItem,int32 Index)
```

AST · строки 281–299

```
283 Если ( TargetArray )
285   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, TargetArray);
286   Объявляет — FProperty* InnerProp = ArrayProp->Inner;
288   Если (ArrayHelper.IsValidIndex(Index) || (Index >= 0 && Index <= ArrayHelper.Num()) )
291     Вызывает ArrayHelper.InsertValues(Index, 1)
292     Вызывает InnerProp->CopySingleValueToScriptVM(ArrayHelper.GetRawPtr(Index), NewItem)
294   Иначе
296     Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Attempted to insert an item into array %s out of bounds [%d/%d]!"), *ArrayProp->GetName(), Index, GetLastIndex(ArrayHelper)), ELogVerbosity::Warning, InsertOutOfBoundsWarning)
```

<a id="sym-1330176"></a>

## UKismetArrayLibrary::GenericArray_Remove

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 301 · function

```
void UKismetArrayLibrary::GenericArray_Remove(void * TargetArray,const FArrayProperty * ArrayProp,int32 IndexToRemove)
```

AST · строки 301–315

```
303 Если ( TargetArray )
305   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, TargetArray);
306   Если ( ArrayHelper.IsValidIndex(IndexToRemove) )
308     Вызывает ArrayHelper.RemoveValues(IndexToRemove, 1)
310   Иначе
312     Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Attempted to remove an item from an invalid index from array %s [%d/%d]!"), *ArrayProp->GetName(), IndexToRemove, GetLastIndex(ArrayHelper)), ELogVerbosity::Warning, RemoveOutOfBoundsWarning)
```

<a id="sym-1330177"></a>

## UKismetArrayLibrary::GenericArray_RemoveItem

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 318 · function

```
bool UKismetArrayLibrary::GenericArray_RemoveItem(void * TargetArray,const FArrayProperty * ArrayProp,const void * Item)
```

AST · строки 318–336

```
320 Объявляет — bool bRemoved = false;
322 Если ( TargetArray )
324   Объявляет — int32 IndexToRemove = GenericArray_Find(TargetArray, ArrayProp, Item);
325   Цикл с условием — while(IndexToRemove != INDEX_NONE)
327     Вызывает GenericArray_Remove(TargetArray, ArrayProp, IndexToRemove)
328     Записывает в bRemoved значение true
331     Записывает в IndexToRemove значение GenericArray_Find(TargetArray, ArrayProp, Item)
335 Возвращает bRemoved
```

<a id="sym-1330178"></a>

## UKismetArrayLibrary::GenericArray_Shuffle

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 338 · function

```
void UKismetArrayLibrary::GenericArray_Shuffle(void * TargetArray,const FArrayProperty * ArrayProp)
```

AST · строки 338–353

```
340 Если (TargetArray)
342   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, TargetArray);
343   Объявляет — int32 LastIndex = ArrayHelper.Num() - 1;
344   Цикл — for (int32 i = 0; i <= LastIndex; ++i)
346     Объявляет — int32 Index = FMath::RandRange(i, LastIndex);
347     Если (i != Index)
349       Вызывает ArrayHelper.SwapValues(i, Index)
```

<a id="sym-1330179"></a>

## UKismetArrayLibrary::GenericArray_ShuffleFromStream

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 355 · function

```
void UKismetArrayLibrary::GenericArray_ShuffleFromStream(void * TargetArray,const FArrayProperty * ArrayProp,FRandomStream * RandomStream)
```

AST · строки 355–370

```
357 Если (TargetArray && RandomStream)
359   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, TargetArray);
360   Объявляет — int32 LastIndex = ArrayHelper.Num() - 1;
361   Цикл — for (int32 i = 0; i <= LastIndex; ++i)
363     Объявляет — const int32 Index = RandomStream->RandRange(i, LastIndex);
364     Если (i != Index)
366       Вызывает ArrayHelper.SwapValues(i, Index)
```

<a id="sym-1330180"></a>

## UKismetArrayLibrary::GenericArray_Clear

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 372 · function

```
void UKismetArrayLibrary::GenericArray_Clear(void * TargetArray,const FArrayProperty * ArrayProp)
```

AST · строки 372–380

```
374 Если ( TargetArray )
376   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, TargetArray);
378   Вызывает ArrayHelper.EmptyValues()
```

<a id="sym-1330181"></a>

## UKismetArrayLibrary::GenericArray_Resize

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 382 · function

```
void UKismetArrayLibrary::GenericArray_Resize(void * TargetArray,const FArrayProperty * ArrayProp,int32 Size)
```

AST · строки 382–396

```
384 Если ( TargetArray )
386   Если (Size >= 0)
388     Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, TargetArray);
389     Вызывает ArrayHelper.Resize(Size)
391   Иначе
393     Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Attempted to resize an array using negative size: Array = %s, Size = %d!"), *ArrayProp->GetName(), Size), ELogVerbosity::Warning, ResizeArrayNegativeWarning)
```

<a id="sym-1330182"></a>

## UKismetArrayLibrary::GenericArray_Reverse

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 398 · function

```
void UKismetArrayLibrary::GenericArray_Reverse(void * TargetArray,const FArrayProperty * ArrayProp)
```

AST · строки 398–409

```
400 Если (TargetArray)
402   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, TargetArray);
403   Объявляет — const int32 ArraySize = ArrayHelper.Num();
404   Цикл — for (int32 i = 0, i2 = ArraySize - 1; i < ArraySize / 2 /*rounding down*/; ++i, --i2)
406     Вызывает ArrayHelper.SwapValues(i, i2)
```

<a id="sym-1330183"></a>

## UKismetArrayLibrary::GenericArray_Length

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 411 · function

```
int32 UKismetArrayLibrary::GenericArray_Length(const void * TargetArray,const FArrayProperty * ArrayProp)
```

AST · строки 411–421

```
413 Если ( TargetArray )
415   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, TargetArray);
417   Возвращает ArrayHelper.Num()
420 Возвращает 0
```

<a id="sym-1330184"></a>

## UKismetArrayLibrary::GenericArray_IsEmpty

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 423 · function

```
bool UKismetArrayLibrary::GenericArray_IsEmpty(const void * TargetArray,const FArrayProperty * ArrayProp)
```

AST · строки 423–433

```
425 Если ( TargetArray )
427   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, TargetArray);
429   Возвращает ArrayHelper.Num() == 0
432 Возвращает true
```

<a id="sym-1330185"></a>

## UKismetArrayLibrary::GenericArray_IsNotEmpty

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 435 · function

```
bool UKismetArrayLibrary::GenericArray_IsNotEmpty(const void * TargetArray,const FArrayProperty * ArrayProp)
```

AST · строки 435–445

```
437 Если ( TargetArray )
439   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, TargetArray);
441   Возвращает ArrayHelper.Num() > 0
444 Возвращает false
```

<a id="sym-1330186"></a>

## UKismetArrayLibrary::GenericArray_LastIndex

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 447 · function

```
int32 UKismetArrayLibrary::GenericArray_LastIndex(const void * TargetArray,const FArrayProperty * ArrayProp)
```

AST · строки 447–457

```
449 Если ( TargetArray )
451   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, TargetArray);
453   Возвращает ArrayHelper.Num() - 1
456 Возвращает INDEX_NONE
```

<a id="sym-1330187"></a>

## UKismetArrayLibrary::GenericArray_Get

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 459 · function

```
void UKismetArrayLibrary::GenericArray_Get(void * TargetArray,const FArrayProperty * ArrayProp,int32 Index,void * Item)
```

AST · строки 459–482

```
461 Если ( TargetArray )
463   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, TargetArray);
465   Объявляет — FProperty* InnerProp = ArrayProp->Inner;
466   Если ( ArrayHelper.IsValidIndex(Index) )
468     Вызывает InnerProp->CopyCompleteValueFromScriptVM(Item, ArrayHelper.GetRawPtr(Index))
470   Иначе
472     Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Attempted to access index %d from array '%s' of length %d in '%s'!"), Index, *ArrayProp->GetName(), ArrayHelper.Num(), *ArrayProp->GetOwnerVariant().GetPathName()), ELogVerbosity::Warning, GetOutOfBoundsWarning)
479     Вызывает UE::BlueprintPropertyHelpers::ResetToDefault(Item, InnerProp)
```

<a id="sym-1330188"></a>

## UKismetArrayLibrary::GenericArray_Set

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 485 · function

```
void UKismetArrayLibrary::GenericArray_Set(void * TargetArray,const FArrayProperty * ArrayProp,int32 Index,const void * NewItem,bool bSizeToFit)
```

AST · строки 485–511

```
487 Если ( TargetArray )
489   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, TargetArray);
490   Объявляет — FProperty* InnerProp = ArrayProp->Inner;
493   Если (!ArrayHelper.IsValidIndex(Index) && bSizeToFit && (Index >= 0) && (Index < MaxSupportedArraySize))
495     Вызывает ArrayHelper.ExpandForIndex(Index)
498   Если (ArrayHelper.IsValidIndex(Index))
500     Вызывает InnerProp->CopySingleValueToScriptVM(ArrayHelper.GetRawPtr(Index), NewItem)
502   Иначе
502     Если (Index >= MaxSupportedArraySize)
504       Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Attempted to set an index on array %s beyond its maximum supported capacity!"), *ArrayProp->GetName()), ELogVerbosity::Warning, ReachedMaximumContainerSizeWarning)
506     Иначе
508       Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Attempted to set an invalid index on array %s [%d/%d]!"), *ArrayProp->GetName(), Index, GetLastIndex(ArrayHelper)), ELogVerbosity::Warning, SetOutOfBoundsWarning)
```

<a id="sym-1330189"></a>

## UKismetArrayLibrary::GenericArray_Swap

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 513 · function

```
void UKismetArrayLibrary::GenericArray_Swap(const void * TargetArray,const FArrayProperty * ArrayProp,int32 First,int32 Second)
```

AST · строки 513–545

```
515 Если (TargetArray)
517   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, TargetArray);
519   Если (ArrayHelper.IsValidIndex(First) && ArrayHelper.IsValidIndex(Second))
522     Если (First != Second)
524       Вызывает ArrayHelper.SwapValues(First, Second)
527   Иначе
527     Если (ArrayHelper.Num() == 0)
529       Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Attempted to swap elements in empty array %s!"), *ArrayProp->GetName()), ELogVerbosity::Warning, SwapElementsInArrayWarning)
534     Иначе
536       Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Attempted to swap elements [%d] and [%d] in array %s. Available index range: [0 %d)!"), First, Second, *ArrayProp->GetName(), ArrayHelper.Num() - 1), ELogVerbosity::Warning, SwapElementsInArrayWarning)
```

<a id="sym-1330190"></a>

## UKismetArrayLibrary::GenericArray_Find

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 547 · function

```
int32 UKismetArrayLibrary::GenericArray_Find(const void * TargetArray,const FArrayProperty * ArrayProperty,const void * ItemToFind)
```

AST · строки 547–568

```
549 Объявляет — int32 ResultIndex = INDEX_NONE;
551 Если ( TargetArray )
553   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, TargetArray);
554   Объявляет — FProperty* InnerProp = ArrayProperty->Inner;
557   Цикл — for (int32 Idx = 0; Idx < ArrayHelper.Num() && ResultIndex == INDEX_NONE; Idx++)
559     Если (InnerProp->Identical(ItemToFind,ArrayHelper.GetRawPtr(Idx)))
561       Записывает в ResultIndex значение Idx
567 Возвращает ResultIndex
```

<a id="sym-1330191"></a>

## UKismetArrayLibrary::GenericArray_SetArrayPropertyByName

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 570 · function

```
void UKismetArrayLibrary::GenericArray_SetArrayPropertyByName(UObject * OwnerObject,FName ArrayPropertyName,const void * SrcArrayAddr)
```

AST · строки 570–581

```
572 Если (OwnerObject != NULL)
574   Объявляет — FArrayProperty* ArrayProp = FindFProperty<FArrayProperty>(OwnerObject->GetClass(), ArrayPropertyName);
575   Если (ArrayProp != NULL)
577     Объявляет — void* Dest = ArrayProp->ContainerPtrToValuePtr<void>(OwnerObject);
578     Вызывает ArrayProp->CopyValuesInternal(Dest, SrcArrayAddr, 1)
```

<a id="sym-1330192"></a>

## UKismetArrayLibrary::GenericArray_IsValidIndex

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 583 · function

```
bool UKismetArrayLibrary::GenericArray_IsValidIndex(const void * TargetArray,const FArrayProperty * ArrayProp,int32 IndexToTest)
```

AST · строки 583–595

```
585 Объявляет — bool ReturnBool = false;
587 Если (TargetArray)
589   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, TargetArray);
591   Записывает в ReturnBool значение ArrayHelper.IsValidIndex(IndexToTest)
594 Возвращает ReturnBool
```

<a id="sym-1330193"></a>

## UKismetArrayLibrary::GenericArray_HandleBool

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 597 · function

```
void UKismetArrayLibrary::GenericArray_HandleBool(const FProperty * Property,void * ItemPtr)
```

AST · строки 597–605

```
599 Объявляет — const FBoolProperty* BoolProperty = CastField<const FBoolProperty>(Property);
600 Если (BoolProperty)
602   Вызывает ensure((BoolProperty->GetElementSize() * BoolProperty->ArrayDim) == sizeof(uint8))
603   Вызывает BoolProperty->SetPropertyValue(ItemPtr, 0 != *(reinterpret_cast<uint8*>(ItemPtr)))
```

<a id="sym-1330194"></a>

## UKismetArrayLibrary::GenericArray_Random

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 608 · function

```
void UKismetArrayLibrary::GenericArray_Random(void * TargetArray,const FArrayProperty * ArrayProp,void * OutItem,int32 * OutIndex)
```

AST · строки 608–631

```
610 Записывает в *OutIndex значение INDEX_NONE
611 Если (TargetArray)
613   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, TargetArray);
614   Объявляет — FProperty* InnerProp = ArrayProp->Inner;
616   Если (ArrayHelper.Num() > 0)
618     Объявляет — const int32 Index = FMath::RandRange(0, ArrayHelper.Num() - 1);
620     Вызывает InnerProp->CopySingleValueToScriptVM(OutItem, ArrayHelper.GetRawPtr(Index))
621     Записывает в *OutIndex значение Index
623   Иначе
625     Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Attempted to access random index from empty array!")), ELogVerbosity::Warning, RandomAccessToEmptyArrayWarning)
628     Вызывает UE::BlueprintPropertyHelpers::ResetToDefault(OutItem, InnerProp)
```

<a id="sym-1330195"></a>

## UKismetArrayLibrary::GenericArray_RandomFromStream

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 633 · function

```
void UKismetArrayLibrary::GenericArray_RandomFromStream(void * TargetArray,const FArrayProperty * ArrayProp,FRandomStream * RandomStream,void * OutItem,int32 * OutIndex)
```

AST · строки 633–656

```
635 Записывает в *OutIndex значение INDEX_NONE
636 Если (TargetArray && RandomStream)
638   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProp, TargetArray);
639   Объявляет — FProperty* InnerProp = ArrayProp->Inner;
641   Если (ArrayHelper.Num() > 0)
643     Объявляет — const int32 Index = RandomStream->RandRange(0, ArrayHelper.Num() - 1);
645     Вызывает InnerProp->CopySingleValueToScriptVM(OutItem, ArrayHelper.GetRawPtr(Index))
646     Записывает в *OutIndex значение Index
648   Иначе
650     Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Attempted to access random index from empty array!")), ELogVerbosity::Warning, RandomAccessToEmptyArrayWarning)
653     Вызывает UE::BlueprintPropertyHelpers::ResetToDefault(OutItem, InnerProp)
```

<a id="sym-1330196"></a>

## UKismetArrayLibrary::Array_Add

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 662 · function

```
int32 UKismetArrayLibrary::Array_Add(TArray<int32> & TargetArray,const int32 & NewItem)
```

AST · строки 662–667

```
665 Вызывает check(0)
666 Возвращает 0
```

<a id="sym-1330197"></a>

## UKismetArrayLibrary::Array_Shuffle

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 669 · function

```
void UKismetArrayLibrary::Array_Shuffle(TArray<int32> & TargetArray)
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 669–673

```
672 Вызывает check(0)
```

<a id="sym-1330198"></a>

## UKismetArrayLibrary::Array_Insert

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 675 · function

```
void UKismetArrayLibrary::Array_Insert(TArray<int32> & TargetArray,const int32 & NewItem,int32 Index)
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 675–679

```
678 Вызывает check(0)
```

<a id="sym-1330199"></a>

## UKismetArrayLibrary::Array_Remove

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 681 · function

```
void UKismetArrayLibrary::Array_Remove(TArray<int32> & TargetArray,int32 IndexToRemove)
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 681–685

```
684 Вызывает check(0)
```

<a id="sym-1330200"></a>

## UKismetArrayLibrary::Array_RemoveItem

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 687 · function

```
bool UKismetArrayLibrary::Array_RemoveItem(TArray<int32> & TargetArray,const int32 & IndexToRemove)
```

AST · строки 687–692

```
690 Вызывает check(0)
691 Возвращает true
```

<a id="sym-1330201"></a>

## UKismetArrayLibrary::Array_Clear

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 694 · function

```
void UKismetArrayLibrary::Array_Clear(TArray<int32> & TargetArray)
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 694–698

```
697 Вызывает check(0)
```

<a id="sym-1330202"></a>

## Array_Resize

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 700 · function

```
void Array_Resize(const TArray<int32> & TargetArray,int32 Size)
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 700–704

```
703 Вызывает check(0)
```

<a id="sym-1330203"></a>

## UKismetArrayLibrary::Array_Length

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 706 · function

```
int32 UKismetArrayLibrary::Array_Length(const TArray<int32> & TargetArray)
```

AST · строки 706–711

```
709 Вызывает check(0)
710 Возвращает 0
```

<a id="sym-1330204"></a>

## UKismetArrayLibrary::Array_IsEmpty

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 713 · function

```
bool UKismetArrayLibrary::Array_IsEmpty(const TArray<int32> & TargetArray)
```

AST · строки 713–718

```
716 Вызывает check(0)
717 Возвращает true
```

<a id="sym-1330205"></a>

## UKismetArrayLibrary::Array_IsNotEmpty

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 720 · function

```
bool UKismetArrayLibrary::Array_IsNotEmpty(const TArray<int32> & TargetArray)
```

AST · строки 720–725

```
723 Вызывает check(0)
724 Возвращает false
```

<a id="sym-1330206"></a>

## UKismetArrayLibrary::Array_LastIndex

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 727 · function

```
int32 UKismetArrayLibrary::Array_LastIndex(const TArray<int32> & TargetArray)
```

AST · строки 727–732

```
730 Вызывает check(0)
731 Возвращает 0
```

<a id="sym-1330207"></a>

## UKismetArrayLibrary::Array_Get

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 734 · function

```
void UKismetArrayLibrary::Array_Get(const TArray<int32> & TargetArray,int32 Index,int32 & Item)
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 734–738

```
737 Вызывает check(0)
```

<a id="sym-1330208"></a>

## UKismetArrayLibrary::Array_Set

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 740 · function

```
void UKismetArrayLibrary::Array_Set(TArray<int32> & TargetArray,int32 Index,const int32 & NewItem,bool bSizeToFit)
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 740–744

```
743 Вызывает check(0)
```

<a id="sym-1330209"></a>

## UKismetArrayLibrary::Array_Swap

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 746 · function

```
void UKismetArrayLibrary::Array_Swap(TArray<int32> & TargetArray,int32 First,int32 Second)
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 746–750

```
749 Вызывает check(0)
```

<a id="sym-1330210"></a>

## UKismetArrayLibrary::Array_Find

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 752 · function

```
int32 UKismetArrayLibrary::Array_Find(const TArray<int32> & TargetArray,const int32 & ItemToFind)
```

AST · строки 752–757

```
755 Вызывает check(0)
756 Возвращает 0
```

<a id="sym-1330211"></a>

## UKismetArrayLibrary::SetArrayPropertyByName

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 759 · function

```
void UKismetArrayLibrary::SetArrayPropertyByName(UObject * Object,FName PropertyName,const TArray<int32> & Value)
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 759–763

```
762 Вызывает check(0)
```

<a id="sym-1330212"></a>

## UKismetArrayLibrary::Array_IsValidIndex

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 765 · function

```
bool UKismetArrayLibrary::Array_IsValidIndex(const TArray<int32> & TargetArray,int32 IndexToTest)
```

AST · строки 765–770

```
768 Вызывает check(0)
769 Возвращает true
```

<a id="sym-1330213"></a>

## UKismetArrayLibrary::Array_Random

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 772 · function

```
void UKismetArrayLibrary::Array_Random(const TArray<int32> & TargetArray,int32 & OutItem,int32 & OutIndex)
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 772–776

```
775 Вызывает check(0)
```

<a id="sym-1330214"></a>

## UKismetArrayLibrary::Array_RandomFromStream

Source/Runtime/Engine/Private/KismetArrayLibrary.cpp, строка 778 · function

```
void UKismetArrayLibrary::Array_RandomFromStream(const TArray<int32> & TargetArray,FRandomStream & RandomStream,int32 & OutItem,int32 & OutIndex)
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 778–782

```
781 Вызывает check(0)
```

<a id="sym-1330215"></a>

## UKismetGuidLibrary::UKismetGuidLibrary

Source/Runtime/Engine/Private/KismetGuidLibrary.cpp, строка 18 · function

```
UKismetGuidLibrary::UKismetGuidLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–20

```
19 Инициализирует — : Super(ObjectInitializer)
20 Пустое тело функции.
```

<a id="sym-1330216"></a>

## UKismetGuidLibrary::Conv_GuidToString

Source/Runtime/Engine/Private/KismetGuidLibrary.cpp, строка 23 · function

```
FString UKismetGuidLibrary::Conv_GuidToString(const FGuid & InGuid)
```

Возвращает результат InGuid.ToString с аргументами EGuidFormats::Digits. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает InGuid.ToString(EGuidFormats::Digits)
```

<a id="sym-1330217"></a>

## UKismetGuidLibrary::EqualEqual_GuidGuid

Source/Runtime/Engine/Private/KismetGuidLibrary.cpp, строка 29 · function

```
bool UKismetGuidLibrary::EqualEqual_GuidGuid(const FGuid & A,const FGuid & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 29–32

```
31 Возвращает A == B
```

<a id="sym-1330218"></a>

## UKismetGuidLibrary::NotEqual_GuidGuid

Source/Runtime/Engine/Private/KismetGuidLibrary.cpp, строка 35 · function

```
bool UKismetGuidLibrary::NotEqual_GuidGuid(const FGuid & A,const FGuid & B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 35–38

```
37 Возвращает A != B
```

<a id="sym-1330219"></a>

## UKismetGuidLibrary::IsValid_Guid

Source/Runtime/Engine/Private/KismetGuidLibrary.cpp, строка 41 · function

```
bool UKismetGuidLibrary::IsValid_Guid(const FGuid & InGuid)
```

Возвращает результат InGuid.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает InGuid.IsValid()
```

<a id="sym-1330220"></a>

## UKismetGuidLibrary::Invalidate_Guid

Source/Runtime/Engine/Private/KismetGuidLibrary.cpp, строка 47 · function

```
void UKismetGuidLibrary::Invalidate_Guid(FGuid & InGuid)
```

Передаёт управление InGuid.Invalidate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает InGuid.Invalidate()
```

<a id="sym-1330221"></a>

## UKismetGuidLibrary::NewGuid

Source/Runtime/Engine/Private/KismetGuidLibrary.cpp, строка 53 · function

```
FGuid UKismetGuidLibrary::NewGuid()
```

AST с фрагментами · строки 53–86

```
55 Ветка препроцессора — #if WITH_EDITOR
56   Объявляет — TRefCountPtr<UE::Cook::FCookRand> CookRand = UE::Cook::FCookRand::GetThreadScope();
57   Если (CookRand)
59     Объявляет — FPackagePath PackagePath;
60     Объявляет — FString ObjectPath(TEXT("<Unknown>"));
61     Объявляет — FString FunctionPath(TEXT("<Unknown>"));
62     Объявляет — FFrame* TopFrame = FFrame::GetThreadLocalTopStackFrame();
63     Если (TopFrame)
65       Если (TopFrame->Object)
67         Вызывает FPackagePath::TryFromPackageName(TopFrame->Object->GetPackage()->GetName(), PackagePath)
68         Записывает в ObjectPath значение TopFrame->Object->GetPathName()
70       Если (TopFrame->Node)
72         Записывает в FunctionPath значение TopFrame->Node->GetPathName()
75     Объявляет — FGuid Result = CookRand->RandomGuid();
76     Вызывает UE_ASSET_LOG(LogBlueprintUserMessages, Display, PackagePath, TEXT("NewGuid called by ConstructionScript during cooking. Returning a CookRand deterministic random guid.") TEXT("\n\tObject: %s") TEXT("\n\tFunction: %s") TEXT("\n\tResult: %s"), *ObjectPath, *FunctionPath, *LexToString(Result))
82     Возвращает Result
85 Возвращает FGuid::NewGuid()
```

<a id="sym-1330222"></a>

## UKismetGuidLibrary::Parse_StringToGuid

Source/Runtime/Engine/Private/KismetGuidLibrary.cpp, строка 89 · function

```
void UKismetGuidLibrary::Parse_StringToGuid(const FString & GuidString,FGuid & OutGuid,bool & Success)
```

AST · строки 89–92

```
91 Записывает в Success значение FGuid::Parse(GuidString, OutGuid)
```

<a id="sym-1330223"></a>

## FSlateModifierKeysState::FSlateModifierKeysState

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 10 · function

```
FSlateModifierKeysState::FSlateModifierKeysState(const FModifierKeysState & InModifierKeysState)
```

AST · строки 10–18

```
11 Инициализирует — : ModifierKeysStateMask(EModifierKey::FromBools( InModifierKeysState.IsControlDown(), InModifierKeysState.IsAltDown(), InModifierKeysState.IsShiftDown(), InModifierKeysState.IsCommandDown() ))
17 Пустое тело функции.
```

<a id="sym-1330224"></a>

## UKismetInputLibrary::UKismetInputLibrary

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 26 · function

```
UKismetInputLibrary::UKismetInputLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 26–29

```
27 Инициализирует — : Super(ObjectInitializer)
28 Пустое тело функции.
```

<a id="sym-1330225"></a>

## UKismetInputLibrary::CalibrateTilt

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 31 · function

```
void UKismetInputLibrary::CalibrateTilt()
```

AST · строки 31–34

```
33 Вызывает GEngine->Exec(NULL, TEXT("CALIBRATEMOTION"))
```

<a id="sym-1330226"></a>

## UKismetInputLibrary::EqualEqual_KeyKey

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 37 · function

```
bool UKismetInputLibrary::EqualEqual_KeyKey(FKey A,FKey B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 37–40

```
39 Возвращает A == B
```

<a id="sym-1330227"></a>

## UKismetInputLibrary::EqualEqual_InputChordInputChord

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 42 · function

```
bool UKismetInputLibrary::EqualEqual_InputChordInputChord(FInputChord A,FInputChord B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 42–45

```
44 Возвращает A == B
```

<a id="sym-1330228"></a>

## UKismetInputLibrary::Key_IsModifierKey

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 47 · function

```
bool UKismetInputLibrary::Key_IsModifierKey(const FKey & Key)
```

Возвращает результат Key.IsModifierKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает Key.IsModifierKey()
```

<a id="sym-1330229"></a>

## UKismetInputLibrary::Key_IsGamepadKey

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 52 · function

```
bool UKismetInputLibrary::Key_IsGamepadKey(const FKey & Key)
```

Возвращает результат Key.IsGamepadKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает Key.IsGamepadKey()
```

<a id="sym-1330230"></a>

## UKismetInputLibrary::Key_IsMouseButton

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 57 · function

```
bool UKismetInputLibrary::Key_IsMouseButton(const FKey & Key)
```

Возвращает результат Key.IsMouseButton без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает Key.IsMouseButton()
```

<a id="sym-1330231"></a>

## UKismetInputLibrary::Key_IsKeyboardKey

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 62 · function

```
bool UKismetInputLibrary::Key_IsKeyboardKey(const FKey & Key)
```

AST · строки 62–65

```
64 Возвращает Key.IsBindableInBlueprints() && (Key.IsGamepadKey() == false && Key.IsMouseButton() == false && Key.IsTouch() == false)
```

<a id="sym-1330232"></a>

## UKismetInputLibrary::Key_IsAxis1D

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 67 · function

```
bool UKismetInputLibrary::Key_IsAxis1D(const FKey & Key)
```

Возвращает результат Key.IsAxis1D без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–70

```
69 Возвращает Key.IsAxis1D()
```

<a id="sym-1330233"></a>

## UKismetInputLibrary::Key_IsAxis2D

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 72 · function

```
bool UKismetInputLibrary::Key_IsAxis2D(const FKey & Key)
```

Возвращает результат Key.IsAxis2D без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает Key.IsAxis2D()
```

<a id="sym-1330234"></a>

## UKismetInputLibrary::Key_IsAxis3D

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 77 · function

```
bool UKismetInputLibrary::Key_IsAxis3D(const FKey & Key)
```

Возвращает результат Key.IsAxis3D без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает Key.IsAxis3D()
```

<a id="sym-1330235"></a>

## UKismetInputLibrary::Key_IsButtonAxis

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 82 · function

```
bool UKismetInputLibrary::Key_IsButtonAxis(const FKey & Key)
```

Возвращает результат Key.IsButtonAxis без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает Key.IsButtonAxis()
```

<a id="sym-1330236"></a>

## UKismetInputLibrary::Key_IsAnalog

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 87 · function

```
bool UKismetInputLibrary::Key_IsAnalog(const FKey & Key)
```

Возвращает результат Key.IsAnalog без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает Key.IsAnalog()
```

<a id="sym-1330237"></a>

## UKismetInputLibrary::Key_IsDigital

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 92 · function

```
bool UKismetInputLibrary::Key_IsDigital(const FKey & Key)
```

Возвращает результат Key.IsDigital без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает Key.IsDigital()
```

<a id="sym-1330238"></a>

## UKismetInputLibrary::Key_IsValid

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 97 · function

```
bool UKismetInputLibrary::Key_IsValid(const FKey & Key)
```

Возвращает результат Key.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает Key.IsValid()
```

<a id="sym-1330239"></a>

## UKismetInputLibrary::Key_GetNavigationAction

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 102 · function

```
EUINavigationAction UKismetInputLibrary::Key_GetNavigationAction(const FKey & InKey)
```

AST с фрагментами · строки 102–112

```
104 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
110 Возвращает EUINavigationAction::Invalid
111 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1330240"></a>

## UKismetInputLibrary::Key_GetNavigationActionFromKey

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 114 · function

```
EUINavigationAction UKismetInputLibrary::Key_GetNavigationActionFromKey(const FKeyEvent & InKeyEvent)
```

AST · строки 114–122

```
116 Если (FSlateApplication::IsInitialized())
118   Возвращает FSlateApplication::Get().GetNavigationActionFromKey(InKeyEvent)
121 Возвращает EUINavigationAction::Invalid
```

<a id="sym-1330241"></a>

## UKismetInputLibrary::Key_GetNavigationDirectionFromKey

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 124 · function

```
EUINavigation UKismetInputLibrary::Key_GetNavigationDirectionFromKey(const FKeyEvent & InKeyEvent)
```

AST · строки 124–132

```
126 Если (FSlateApplication::IsInitialized())
128   Возвращает FSlateApplication::Get().GetNavigationDirectionFromKey(InKeyEvent)
131 Возвращает EUINavigation::Invalid
```

<a id="sym-1330242"></a>

## UKismetInputLibrary::Key_GetNavigationDirectionFromAnalog

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 134 · function

```
EUINavigation UKismetInputLibrary::Key_GetNavigationDirectionFromAnalog(const FAnalogInputEvent & InAnalogEvent)
```

AST · строки 134–142

```
136 Если (FSlateApplication::IsInitialized())
138   Возвращает FSlateApplication::Get().GetNavigationDirectionFromAnalog(InAnalogEvent)
141 Возвращает EUINavigation::Invalid
```

<a id="sym-1330243"></a>

## UKismetInputLibrary::Key_GetDisplayName

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 145 · function

```
FText UKismetInputLibrary::Key_GetDisplayName(const FKey & Key,const bool bLongDisplayName)
```

Возвращает результат Key.GetDisplayName с аргументами bLongDisplayName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает Key.GetDisplayName(bLongDisplayName)
```

<a id="sym-1330244"></a>

## UKismetInputLibrary::InputEvent_IsRepeat

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 150 · function

```
bool UKismetInputLibrary::InputEvent_IsRepeat(const FInputEvent & Input)
```

Возвращает результат Input.IsRepeat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает Input.IsRepeat()
```

<a id="sym-1330245"></a>

## UKismetInputLibrary::InputEvent_IsShiftDown

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 155 · function

```
bool UKismetInputLibrary::InputEvent_IsShiftDown(const FInputEvent & Input)
```

Возвращает результат Input.IsShiftDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает Input.IsShiftDown()
```

<a id="sym-1330246"></a>

## UKismetInputLibrary::InputEvent_IsLeftShiftDown

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 160 · function

```
bool UKismetInputLibrary::InputEvent_IsLeftShiftDown(const FInputEvent & Input)
```

Возвращает результат Input.IsLeftShiftDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает Input.IsLeftShiftDown()
```

<a id="sym-1330247"></a>

## UKismetInputLibrary::InputEvent_IsRightShiftDown

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 165 · function

```
bool UKismetInputLibrary::InputEvent_IsRightShiftDown(const FInputEvent & Input)
```

Возвращает результат Input.IsRightShiftDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает Input.IsRightShiftDown()
```

<a id="sym-1330248"></a>

## UKismetInputLibrary::InputEvent_IsControlDown

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 170 · function

```
bool UKismetInputLibrary::InputEvent_IsControlDown(const FInputEvent & Input)
```

Возвращает результат Input.IsControlDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает Input.IsControlDown()
```

<a id="sym-1330249"></a>

## UKismetInputLibrary::InputEvent_IsLeftControlDown

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 175 · function

```
bool UKismetInputLibrary::InputEvent_IsLeftControlDown(const FInputEvent & Input)
```

Возвращает результат Input.IsLeftControlDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает Input.IsLeftControlDown()
```

<a id="sym-1330250"></a>

## UKismetInputLibrary::InputEvent_IsRightControlDown

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 180 · function

```
bool UKismetInputLibrary::InputEvent_IsRightControlDown(const FInputEvent & Input)
```

Возвращает результат Input.IsRightControlDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–183

```
182 Возвращает Input.IsRightControlDown()
```

<a id="sym-1330251"></a>

## UKismetInputLibrary::InputEvent_IsAltDown

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 185 · function

```
bool UKismetInputLibrary::InputEvent_IsAltDown(const FInputEvent & Input)
```

Возвращает результат Input.IsAltDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает Input.IsAltDown()
```

<a id="sym-1330252"></a>

## UKismetInputLibrary::InputEvent_IsLeftAltDown

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 190 · function

```
bool UKismetInputLibrary::InputEvent_IsLeftAltDown(const FInputEvent & Input)
```

Возвращает результат Input.IsLeftAltDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает Input.IsLeftAltDown()
```

<a id="sym-1330253"></a>

## UKismetInputLibrary::InputEvent_IsRightAltDown

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 195 · function

```
bool UKismetInputLibrary::InputEvent_IsRightAltDown(const FInputEvent & Input)
```

Возвращает результат Input.IsRightAltDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает Input.IsRightAltDown()
```

<a id="sym-1330254"></a>

## UKismetInputLibrary::InputEvent_IsCommandDown

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 200 · function

```
bool UKismetInputLibrary::InputEvent_IsCommandDown(const FInputEvent & Input)
```

Возвращает результат Input.IsCommandDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает Input.IsCommandDown()
```

<a id="sym-1330255"></a>

## UKismetInputLibrary::InputEvent_IsLeftCommandDown

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 205 · function

```
bool UKismetInputLibrary::InputEvent_IsLeftCommandDown(const FInputEvent & Input)
```

Возвращает результат Input.IsLeftCommandDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–208

```
207 Возвращает Input.IsLeftCommandDown()
```

<a id="sym-1330256"></a>

## UKismetInputLibrary::InputEvent_IsRightCommandDown

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 210 · function

```
bool UKismetInputLibrary::InputEvent_IsRightCommandDown(const FInputEvent & Input)
```

Возвращает результат Input.IsRightCommandDown без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает Input.IsRightCommandDown()
```

<a id="sym-1330257"></a>

## UKismetInputLibrary::ModifierKeysState_IsShiftDown

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 215 · function

```
bool UKismetInputLibrary::ModifierKeysState_IsShiftDown(const FSlateModifierKeysState & KeysState)
```

AST · строки 215–218

```
217 Возвращает (KeysState.ModifierKeysStateMask & EModifierKey::Shift) != 0
```

<a id="sym-1330258"></a>

## UKismetInputLibrary::ModifierKeysState_IsControlDown

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 220 · function

```
bool UKismetInputLibrary::ModifierKeysState_IsControlDown(const FSlateModifierKeysState & KeysState)
```

AST · строки 220–223

```
222 Возвращает (KeysState.ModifierKeysStateMask & EModifierKey::Control) != 0
```

<a id="sym-1330259"></a>

## UKismetInputLibrary::ModifierKeysState_IsAltDown

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 225 · function

```
bool UKismetInputLibrary::ModifierKeysState_IsAltDown(const FSlateModifierKeysState & KeysState)
```

AST · строки 225–228

```
227 Возвращает (KeysState.ModifierKeysStateMask & EModifierKey::Alt) != 0
```

<a id="sym-1330260"></a>

## UKismetInputLibrary::ModifierKeysState_IsCommandDown

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 230 · function

```
bool UKismetInputLibrary::ModifierKeysState_IsCommandDown(const FSlateModifierKeysState & KeysState)
```

AST · строки 230–233

```
232 Возвращает (KeysState.ModifierKeysStateMask & EModifierKey::Command) != 0
```

<a id="sym-1330261"></a>

## UKismetInputLibrary::GetModifierKeysState

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 235 · function

```
FSlateModifierKeysState UKismetInputLibrary::GetModifierKeysState()
```

AST · строки 235–242

```
237 Если (FSlateApplication::IsInitialized())
239   Возвращает FSlateApplication::Get().GetModifierKeys()
241 Возвращает FSlateModifierKeysState()
```

<a id="sym-1330262"></a>

## UKismetInputLibrary::InputChord_GetDisplayName

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 244 · function

```
FText UKismetInputLibrary::InputChord_GetDisplayName(const FInputChord & Key)
```

Возвращает результат Key.GetInputText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает Key.GetInputText()
```

<a id="sym-1330263"></a>

## UKismetInputLibrary::GetKey

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 249 · function

```
FKey UKismetInputLibrary::GetKey(const FKeyEvent & Input)
```

Возвращает результат Input.GetKey без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает Input.GetKey()
```

<a id="sym-1330264"></a>

## UKismetInputLibrary::GetUserIndex

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 254 · function

```
int32 UKismetInputLibrary::GetUserIndex(const FKeyEvent & Input)
```

Возвращает результат Input.GetUserIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает Input.GetUserIndex()
```

<a id="sym-1330265"></a>

## UKismetInputLibrary::GetAnalogValue

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 259 · function

```
float UKismetInputLibrary::GetAnalogValue(const FAnalogInputEvent & Input)
```

Возвращает результат Input.GetAnalogValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает Input.GetAnalogValue()
```

<a id="sym-1330266"></a>

## UKismetInputLibrary::PointerEvent_GetScreenSpacePosition

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 265 · function

```
FVector2D UKismetInputLibrary::PointerEvent_GetScreenSpacePosition(const FPointerEvent & Input)
```

Возвращает результат Input.GetScreenSpacePosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает Input.GetScreenSpacePosition()
```

<a id="sym-1330267"></a>

## UKismetInputLibrary::PointerEvent_GetLastScreenSpacePosition

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 270 · function

```
FVector2D UKismetInputLibrary::PointerEvent_GetLastScreenSpacePosition(const FPointerEvent & Input)
```

Возвращает результат Input.GetLastScreenSpacePosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает Input.GetLastScreenSpacePosition()
```

<a id="sym-1330268"></a>

## UKismetInputLibrary::PointerEvent_GetCursorDelta

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 275 · function

```
FVector2D UKismetInputLibrary::PointerEvent_GetCursorDelta(const FPointerEvent & Input)
```

Возвращает результат Input.GetCursorDelta без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает Input.GetCursorDelta()
```

<a id="sym-1330269"></a>

## UKismetInputLibrary::PointerEvent_IsMouseButtonDown

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 280 · function

```
bool UKismetInputLibrary::PointerEvent_IsMouseButtonDown(const FPointerEvent & Input,FKey MouseButton)
```

Возвращает результат Input.IsMouseButtonDown с аргументами MouseButton. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает Input.IsMouseButtonDown(MouseButton)
```

<a id="sym-1330270"></a>

## UKismetInputLibrary::PointerEvent_GetEffectingButton

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 285 · function

```
FKey UKismetInputLibrary::PointerEvent_GetEffectingButton(const FPointerEvent & Input)
```

Возвращает результат Input.GetEffectingButton без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–288

```
287 Возвращает Input.GetEffectingButton()
```

<a id="sym-1330271"></a>

## UKismetInputLibrary::PointerEvent_GetWheelDelta

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 290 · function

```
float UKismetInputLibrary::PointerEvent_GetWheelDelta(const FPointerEvent & Input)
```

Возвращает результат Input.GetWheelDelta без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает Input.GetWheelDelta()
```

<a id="sym-1330272"></a>

## UKismetInputLibrary::PointerEvent_GetUserIndex

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 295 · function

```
int32 UKismetInputLibrary::PointerEvent_GetUserIndex(const FPointerEvent & Input)
```

Возвращает результат Input.GetUserIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает Input.GetUserIndex()
```

<a id="sym-1330273"></a>

## UKismetInputLibrary::PointerEvent_GetPointerIndex

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 300 · function

```
int32 UKismetInputLibrary::PointerEvent_GetPointerIndex(const FPointerEvent & Input)
```

Возвращает результат Input.GetPointerIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–303

```
302 Возвращает Input.GetPointerIndex()
```

<a id="sym-1330274"></a>

## UKismetInputLibrary::PointerEvent_GetTouchpadIndex

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 305 · function

```
int32 UKismetInputLibrary::PointerEvent_GetTouchpadIndex(const FPointerEvent & Input)
```

AST с фрагментами · строки 305–310

```
307 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return Input.GetTouchpadIndex();
309 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1330275"></a>

## UKismetInputLibrary::PointerEvent_IsTouchEvent

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 312 · function

```
bool UKismetInputLibrary::PointerEvent_IsTouchEvent(const FPointerEvent & Input)
```

Возвращает результат Input.IsTouchEvent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–315

```
314 Возвращает Input.IsTouchEvent()
```

<a id="sym-1330276"></a>

## UKismetInputLibrary::PointerEvent_GetGestureType

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 317 · function

```
ESlateGesture UKismetInputLibrary::PointerEvent_GetGestureType(const FPointerEvent & Input)
```

AST · строки 317–351

```
319 Операция — static_assert( (int32)EGestureEvent::None == (int32)ESlateGesture::None, "EGestureEvent == ESlateGesture" );
320 Операция — static_assert( (int32)EGestureEvent::Scroll == (int32)ESlateGesture::Scroll, "EGestureEvent == ESlateGesture" );
321 Операция — static_assert( (int32)EGestureEvent::Magnify == (int32)ESlateGesture::Magnify, "EGestureEvent == ESlateGesture" );
322 Операция — static_assert( (int32)EGestureEvent::Swipe == (int32)ESlateGesture::Swipe, "EGestureEvent == ESlateGesture" );
323 Операция — static_assert( (int32)EGestureEvent::Rotate == (int32)ESlateGesture::Rotate, "EGestureEvent == ESlateGesture" );
324 Операция — static_assert( (int32)EGestureEvent::LongPress == (int32)ESlateGesture::LongPress, "EGestureEvent == ESlateGesture" );
325 Операция — static_assert( (int32)EGestureEvent::Pan == (int32)ESlateGesture::Pan, "EGestureEvent == ESlateGesture" );
326 Операция — static_assert( (int32)EGestureEvent::Tap == (int32)ESlateGesture::Tap, "EGestureEvent == ESlateGesture" );
327 Операция — static_assert( (int32)EGestureEvent::Flick == (int32)ESlateGesture::Flick, "EGestureEvent == ESlateGesture" );
329 Выбор ветви — switch ( Input.GetGestureType() )
331   Ветка EGestureEvent::Scroll
332     Возвращает ESlateGesture::Scroll
333   Ветка EGestureEvent::Magnify
334     Возвращает ESlateGesture::Magnify
335   Ветка EGestureEvent::Swipe
336     Возвращает ESlateGesture::Swipe
337   Ветка EGestureEvent::Rotate
338     Возвращает ESlateGesture::Rotate
339   Ветка EGestureEvent::LongPress
340     Возвращает ESlateGesture::LongPress
341   Ветка EGestureEvent::Pan
342     Возвращает ESlateGesture::Pan
343   Ветка EGestureEvent::Tap
344     Возвращает ESlateGesture::Tap
345   Ветка EGestureEvent::Flick
346     Возвращает ESlateGesture::Flick
347   Ветка EGestureEvent::None
348   Ветка default
349     Возвращает ESlateGesture::None
```

<a id="sym-1330277"></a>

## UKismetInputLibrary::PointerEvent_GetGestureDelta

Source/Runtime/Engine/Private/KismetInputLibrary.cpp, строка 353 · function

```
FVector2D UKismetInputLibrary::PointerEvent_GetGestureDelta(const FPointerEvent & Input)
```

Возвращает результат Input.GetGestureDelta без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–356

```
355 Возвращает Input.GetGestureDelta()
```

<a id="sym-1330278"></a>

## UKismetInternationalizationLibrary::SetCurrentCulture

Source/Runtime/Engine/Private/KismetInternationalizationLibrary.cpp, строка 12 · function

```
bool UKismetInternationalizationLibrary::SetCurrentCulture(const FString & Culture,const bool SaveToConfig)
```

AST · строки 12–26

```
14 Если (FInternationalization::Get().SetCurrentCulture(Culture))
16   Если (!GIsEditor && SaveToConfig)
18     Вызывает GConfig->SetString(TEXT("Internationalization"), TEXT("Culture"), *Culture, GGameUserSettingsIni)
19     Вызывает GConfig->EmptySection(TEXT("Internationalization.AssetGroupCultures"), GGameUserSettingsIni)
20     Вызывает GConfig->Flush(false, GGameUserSettingsIni)
22   Возвращает true
25 Возвращает false
```

<a id="sym-1330279"></a>

## UKismetInternationalizationLibrary::GetCurrentCulture

Source/Runtime/Engine/Private/KismetInternationalizationLibrary.cpp, строка 28 · function

```
FString UKismetInternationalizationLibrary::GetCurrentCulture()
```

AST · строки 28–31

```
30 Возвращает FInternationalization::Get().GetCurrentCulture()->GetName()
```

<a id="sym-1330280"></a>

## UKismetInternationalizationLibrary::SetCurrentLanguage

Source/Runtime/Engine/Private/KismetInternationalizationLibrary.cpp, строка 33 · function

```
bool UKismetInternationalizationLibrary::SetCurrentLanguage(const FString & Culture,const bool SaveToConfig)
```

AST · строки 33–46

```
35 Если (FInternationalization::Get().SetCurrentLanguage(Culture))
37   Если (!GIsEditor && SaveToConfig)
39     Вызывает GConfig->SetString(TEXT("Internationalization"), TEXT("Language"), *Culture, GGameUserSettingsIni)
40     Вызывает GConfig->Flush(false, GGameUserSettingsIni)
42   Возвращает true
45 Возвращает false
```

<a id="sym-1330281"></a>

## UKismetInternationalizationLibrary::GetCurrentLanguage

Source/Runtime/Engine/Private/KismetInternationalizationLibrary.cpp, строка 48 · function

```
FString UKismetInternationalizationLibrary::GetCurrentLanguage()
```

AST · строки 48–51

```
50 Возвращает FInternationalization::Get().GetCurrentLanguage()->GetName()
```

<a id="sym-1330282"></a>

## UKismetInternationalizationLibrary::SetCurrentLocale

Source/Runtime/Engine/Private/KismetInternationalizationLibrary.cpp, строка 53 · function

```
bool UKismetInternationalizationLibrary::SetCurrentLocale(const FString & Culture,const bool SaveToConfig)
```

AST · строки 53–66

```
55 Если (FInternationalization::Get().SetCurrentLocale(Culture))
57   Если (!GIsEditor && SaveToConfig)
59     Вызывает GConfig->SetString(TEXT("Internationalization"), TEXT("Locale"), *Culture, GGameUserSettingsIni)
60     Вызывает GConfig->Flush(false, GGameUserSettingsIni)
62   Возвращает true
65 Возвращает false
```

<a id="sym-1330283"></a>

## UKismetInternationalizationLibrary::GetCurrentLocale

Source/Runtime/Engine/Private/KismetInternationalizationLibrary.cpp, строка 68 · function

```
FString UKismetInternationalizationLibrary::GetCurrentLocale()
```

AST · строки 68–71

```
70 Возвращает FInternationalization::Get().GetCurrentLocale()->GetName()
```

<a id="sym-1330284"></a>

## UKismetInternationalizationLibrary::SetCurrentLanguageAndLocale

Source/Runtime/Engine/Private/KismetInternationalizationLibrary.cpp, строка 73 · function

```
bool UKismetInternationalizationLibrary::SetCurrentLanguageAndLocale(const FString & Culture,const bool SaveToConfig)
```

AST · строки 73–87

```
75 Если (FInternationalization::Get().SetCurrentLanguageAndLocale(Culture))
77   Если (!GIsEditor && SaveToConfig)
79     Вызывает GConfig->SetString(TEXT("Internationalization"), TEXT("Language"), *Culture, GGameUserSettingsIni)
80     Вызывает GConfig->SetString(TEXT("Internationalization"), TEXT("Locale"), *Culture, GGameUserSettingsIni)
81     Вызывает GConfig->Flush(false, GGameUserSettingsIni)
83   Возвращает true
86 Возвращает false
```

<a id="sym-1330285"></a>

## UKismetInternationalizationLibrary::SetCurrentAssetGroupCulture

Source/Runtime/Engine/Private/KismetInternationalizationLibrary.cpp, строка 89 · function

```
bool UKismetInternationalizationLibrary::SetCurrentAssetGroupCulture(const FName AssetGroup,const FString & Culture,const bool SaveToConfig)
```

AST · строки 89–103

```
91 Если (FInternationalization::Get().SetCurrentAssetGroupCulture(AssetGroup, Culture))
93   Если (!GIsEditor && SaveToConfig)
95     Вызывает GConfig->RemoveKeyFromSection(TEXT("Internationalization.AssetGroupCultures"), AssetGroup, GGameUserSettingsIni)
96     Вызывает GConfig->AddToSection(TEXT("Internationalization.AssetGroupCultures"), AssetGroup, Culture, GGameUserSettingsIni)
97     Вызывает GConfig->Flush(false, GGameUserSettingsIni)
99   Возвращает true
102 Возвращает false
```

<a id="sym-1330286"></a>

## UKismetInternationalizationLibrary::GetCurrentAssetGroupCulture

Source/Runtime/Engine/Private/KismetInternationalizationLibrary.cpp, строка 105 · function

```
FString UKismetInternationalizationLibrary::GetCurrentAssetGroupCulture(const FName AssetGroup)
```

AST · строки 105–108

```
107 Возвращает FInternationalization::Get().GetCurrentAssetGroupCulture(AssetGroup)->GetName()
```

<a id="sym-1330287"></a>

## UKismetInternationalizationLibrary::ClearCurrentAssetGroupCulture

Source/Runtime/Engine/Private/KismetInternationalizationLibrary.cpp, строка 110 · function

```
void UKismetInternationalizationLibrary::ClearCurrentAssetGroupCulture(const FName AssetGroup,const bool SaveToConfig)
```

AST · строки 110–119

```
112 Вызывает FInternationalization::Get().ClearCurrentAssetGroupCulture(AssetGroup)
114 Если (!GIsEditor && SaveToConfig)
116   Вызывает GConfig->RemoveKeyFromSection(TEXT("Internationalization.AssetGroupCultures"), AssetGroup, GGameUserSettingsIni)
117   Вызывает GConfig->Flush(false, GGameUserSettingsIni)
```

<a id="sym-1330288"></a>

## UKismetInternationalizationLibrary::GetNativeCulture

Source/Runtime/Engine/Private/KismetInternationalizationLibrary.cpp, строка 121 · function

```
FString UKismetInternationalizationLibrary::GetNativeCulture(const ELocalizedTextSourceCategory TextCategory)
```

AST · строки 121–124

```
123 Возвращает FTextLocalizationManager::Get().GetNativeCultureName(TextCategory)
```

<a id="sym-1330289"></a>

## UKismetInternationalizationLibrary::GetLocalizedCultures

Source/Runtime/Engine/Private/KismetInternationalizationLibrary.cpp, строка 126 · function

```
TArray<FString> UKismetInternationalizationLibrary::GetLocalizedCultures(const bool IncludeGame,const bool IncludeEngine,const bool IncludeEditor,const bool IncludeAdditional)
```

AST · строки 126–135

```
128 Объявляет — ELocalizationLoadFlags LoadFlags = ELocalizationLoadFlags::None;
129 Обновляет LoadFlags операцией |= с (IncludeGame ? ELocalizationLoadFlags::Game : ELocalizationLoadFlags::None)
130 Обновляет LoadFlags операцией |= с (IncludeEngine ? ELocalizationLoadFlags::Engine : ELocalizationLoadFlags::None)
131 Обновляет LoadFlags операцией |= с (IncludeEditor ? ELocalizationLoadFlags::Editor : ELocalizationLoadFlags::None)
132 Обновляет LoadFlags операцией |= с (IncludeAdditional ? ELocalizationLoadFlags::Additional : ELocalizationLoadFlags::None)
134 Возвращает GetLocalizedCultures(LoadFlags)
```

<a id="sym-1330290"></a>

## UKismetInternationalizationLibrary::GetLocalizedCultures

Source/Runtime/Engine/Private/KismetInternationalizationLibrary.cpp, строка 137 · function

```
TArray<FString> UKismetInternationalizationLibrary::GetLocalizedCultures(const ELocalizationLoadFlags LoadFlags)
```

AST · строки 137–140

```
139 Возвращает FTextLocalizationManager::Get().GetLocalizedCultureNames(LoadFlags)
```

<a id="sym-1330291"></a>

## UKismetInternationalizationLibrary::GetLocalizedLanguage

Source/Runtime/Engine/Private/KismetInternationalizationLibrary.cpp, строка 142 · function

```
FString UKismetInternationalizationLibrary::GetLocalizedLanguage()
```

AST · строки 142–145

```
144 Возвращает FTextLocalizationManager::Get().GetLocalizedLanguageName()
```

<a id="sym-1330292"></a>

## UKismetInternationalizationLibrary::GetSuitableCulture

Source/Runtime/Engine/Private/KismetInternationalizationLibrary.cpp, строка 147 · function

```
FString UKismetInternationalizationLibrary::GetSuitableCulture(const TArray<FString> & AvailableCultures,const FString & CultureToMatch,const FString & FallbackCulture)
```

AST · строки 147–158

```
149 Объявляет — const TArray<FString> PrioritizedCulturesToMatch = FInternationalization::Get().GetPrioritizedCultureNames(CultureToMatch);
150 Перебор — for (const FString& PrioritizedCulture : PrioritizedCulturesToMatch)
152   Если (AvailableCultures.Contains(PrioritizedCulture))
154     Возвращает PrioritizedCulture
157 Возвращает FallbackCulture
```

<a id="sym-1330293"></a>

## UKismetInternationalizationLibrary::GetCultureDisplayName

Source/Runtime/Engine/Private/KismetInternationalizationLibrary.cpp, строка 160 · function

```
FString UKismetInternationalizationLibrary::GetCultureDisplayName(const FString & Culture,const bool Localized)
```

AST · строки 160–170

```
162 Объявляет — const FCulturePtr CulturePtr = FInternationalization::Get().GetCulture(Culture);
163 Если (CulturePtr.IsValid())
165   Возвращает Localized ? CulturePtr->GetDisplayName() : CulturePtr->GetNativeName()
169 Возвращает Culture
```

<a id="sym-1330294"></a>

## UKismetInternationalizationLibrary::IsCultureRightToLeft

Source/Runtime/Engine/Private/KismetInternationalizationLibrary.cpp, строка 172 · function

```
bool UKismetInternationalizationLibrary::IsCultureRightToLeft(const FString & Culture)
```

AST · строки 172–176

```
174 Объявляет — const FCulturePtr CulturePtr = FInternationalization::Get().GetCulture(Culture);
175 Возвращает CulturePtr && CulturePtr->IsRightToLeft()
```

<a id="sym-1330295"></a>

## UKismetMaterialLibrary::SetScalarParameterValue

Source/Runtime/Engine/Private/KismetMaterialLibrary.cpp, строка 19 · function

```
void UKismetMaterialLibrary::SetScalarParameterValue(UObject * WorldContextObject,UMaterialParameterCollection * Collection,FName ParameterName,float ParameterValue)
```

AST · строки 19–41

```
21 Если (Collection)
23   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
25     Объявляет — UMaterialParameterCollectionInstance* Instance = World->GetParameterCollectionInstance(Collection);
27     Объявляет — const bool bFoundParameter = Instance->SetScalarParameterValue(ParameterName, ParameterValue);
29     Если (!bFoundParameter && !Instance->bLoggedMissingParameterWarning)
31       Объявляет — FFormatNamedArguments Arguments;
32       Вызывает Arguments.Add(TEXT("ParamName"), FText::FromName(ParameterName))
33       Вызывает FMessageLog("PIE").Warning() ->AddToken(FTextToken::Create(LOCTEXT("SetScalarParamOn", "SetScalarParameterValue called on"))) ->AddToken(FUObjectToken::Create(Collection)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("WithInvalidParam", "with invalid ParameterName '{ParamName}'. This is likely due to a Blueprint error."), Arguments)))
37       Записывает в Instance->bLoggedMissingParameterWarning значение true
```

<a id="sym-1330296"></a>

## UKismetMaterialLibrary::SetVectorParameterValue

Source/Runtime/Engine/Private/KismetMaterialLibrary.cpp, строка 43 · function

```
void UKismetMaterialLibrary::SetVectorParameterValue(UObject * WorldContextObject,UMaterialParameterCollection * Collection,FName ParameterName,const FLinearColor & ParameterValue)
```

AST · строки 43–65

```
45 Если (Collection)
47   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
49     Объявляет — UMaterialParameterCollectionInstance* Instance = World->GetParameterCollectionInstance(Collection);
51     Объявляет — const bool bFoundParameter = Instance->SetVectorParameterValue(ParameterName, ParameterValue);
53     Если (!bFoundParameter && !Instance->bLoggedMissingParameterWarning)
55       Объявляет — FFormatNamedArguments Arguments;
56       Вызывает Arguments.Add(TEXT("ParamName"), FText::FromName(ParameterName))
57       Вызывает FMessageLog("PIE").Warning() ->AddToken(FTextToken::Create(LOCTEXT("SetVectorParamOn", "SetVectorParameterValue called on"))) ->AddToken(FUObjectToken::Create(Collection)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("WithInvalidParam", "with invalid ParameterName '{ParamName}'. This is likely due to a Blueprint error."), Arguments)))
61       Записывает в Instance->bLoggedMissingParameterWarning значение true
```

<a id="sym-1330297"></a>

## UKismetMaterialLibrary::GetScalarParameterValue

Source/Runtime/Engine/Private/KismetMaterialLibrary.cpp, строка 67 · function

```
float UKismetMaterialLibrary::GetScalarParameterValue(UObject * WorldContextObject,UMaterialParameterCollection * Collection,FName ParameterName)
```

AST · строки 67–93

```
69 Объявляет — float ParameterValue = 0;
71 Если (Collection)
73   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
75     Объявляет — UMaterialParameterCollectionInstance* Instance = World->GetParameterCollectionInstance(Collection);
77     Объявляет — const bool bFoundParameter = Instance->GetScalarParameterValue(ParameterName, ParameterValue);
79     Если (!bFoundParameter && !Instance->bLoggedMissingParameterWarning)
81       Объявляет — FFormatNamedArguments Arguments;
82       Вызывает Arguments.Add(TEXT("ParamName"), FText::FromName(ParameterName))
83       Вызывает FMessageLog("PIE").Warning() ->AddToken(FTextToken::Create(LOCTEXT("GetScalarParamOn", "GetScalarParameterValue called on"))) ->AddToken(FUObjectToken::Create(Collection)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("WithInvalidParam", "with invalid ParameterName '{ParamName}'. This is likely due to a Blueprint error."), Arguments)))
87       Записывает в Instance->bLoggedMissingParameterWarning значение true
92 Возвращает ParameterValue
```

<a id="sym-1330298"></a>

## UKismetMaterialLibrary::GetVectorParameterValue

Source/Runtime/Engine/Private/KismetMaterialLibrary.cpp, строка 95 · function

```
FLinearColor UKismetMaterialLibrary::GetVectorParameterValue(UObject * WorldContextObject,UMaterialParameterCollection * Collection,FName ParameterName)
```

AST · строки 95–121

```
97 Объявляет — FLinearColor ParameterValue = FLinearColor::Black;
99 Если (Collection)
101   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
103     Объявляет — UMaterialParameterCollectionInstance* Instance = World->GetParameterCollectionInstance(Collection);
105     Объявляет — const bool bFoundParameter = Instance->GetVectorParameterValue(ParameterName, ParameterValue);
107     Если (!bFoundParameter && !Instance->bLoggedMissingParameterWarning)
109       Объявляет — FFormatNamedArguments Arguments;
110       Вызывает Arguments.Add(TEXT("ParamName"), FText::FromName(ParameterName))
111       Вызывает FMessageLog("PIE").Warning() ->AddToken(FTextToken::Create(LOCTEXT("GetVectorParamOn", "GetVectorParameterValue called on"))) ->AddToken(FUObjectToken::Create(Collection)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("WithInvalidParam", "with invalid ParameterName '{ParamName}'. This is likely due to a Blueprint error."), Arguments)))
115       Записывает в Instance->bLoggedMissingParameterWarning значение true
120 Возвращает ParameterValue
```

<a id="sym-1330299"></a>

## UKismetMaterialLibrary::CreateDynamicMaterialInstance

Source/Runtime/Engine/Private/KismetMaterialLibrary.cpp, строка 123 · function

```
class:UMaterialInstanceDynamic * UKismetMaterialLibrary::CreateDynamicMaterialInstance(UObject * WorldContextObject,class UMaterialInterface * Parent,FName OptionalName,EMIDCreationFlags CreationFlags)
```

AST · строки 123–142

```
125 Объявляет — UMaterialInstanceDynamic* NewMID = nullptr;
127 Если (Parent)
132   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::ReturnNull);
133   Объявляет — UObject* MIDOuter = !EnumHasAnyFlags(CreationFlags, EMIDCreationFlags::Transient) && World && !World->IsGameWorld() ? WorldContextObject : nullptr;
134   Записывает в NewMID значение UMaterialInstanceDynamic::Create(Parent, MIDOuter, OptionalName)
135   Если (MIDOuter == nullptr)
137     Вызывает NewMID->SetFlags(RF_Transient)
141 Возвращает NewMID
```

<a id="sym-1330300"></a>

## EaseAlpha

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 26 · function

```
FloatType EaseAlpha(FloatType InAlpha,uint8 EasingFunc,FloatType BlendExp,int32 Steps)
```

AST · строки 26–45

```
28 Выбор ветви — switch (EasingFunc)
30   Ветка EEasingFunc::Step
30     Возвращает FMath::InterpStep<FloatType>(0.f, 1.f, InAlpha, Steps)
31   Ветка EEasingFunc::SinusoidalIn
31     Возвращает FMath::InterpSinIn<FloatType>(0.f, 1.f, InAlpha)
32   Ветка EEasingFunc::SinusoidalOut
32     Возвращает FMath::InterpSinOut<FloatType>(0.f, 1.f, InAlpha)
33   Ветка EEasingFunc::SinusoidalInOut
33     Возвращает FMath::InterpSinInOut<FloatType>(0.f, 1.f, InAlpha)
34   Ветка EEasingFunc::EaseIn
34     Возвращает FMath::InterpEaseIn<FloatType>(0.f, 1.f, InAlpha, BlendExp)
35   Ветка EEasingFunc::EaseOut
35     Возвращает FMath::InterpEaseOut<FloatType>(0.f, 1.f, InAlpha, BlendExp)
36   Ветка EEasingFunc::EaseInOut
36     Возвращает FMath::InterpEaseInOut<FloatType>(0.f, 1.f, InAlpha, BlendExp)
37   Ветка EEasingFunc::ExpoIn
37     Возвращает FMath::InterpExpoIn<FloatType>(0.f, 1.f, InAlpha)
38   Ветка EEasingFunc::ExpoOut
38     Возвращает FMath::InterpExpoOut<FloatType>(0.f, 1.f, InAlpha)
39   Ветка EEasingFunc::ExpoInOut
39     Возвращает FMath::InterpExpoInOut<FloatType>(0.f, 1.f, InAlpha)
40   Ветка EEasingFunc::CircularIn
40     Возвращает FMath::InterpCircularIn<FloatType>(0.f, 1.f, InAlpha)
41   Ветка EEasingFunc::CircularOut
41     Возвращает FMath::InterpCircularOut<FloatType>(0.f, 1.f, InAlpha)
42   Ветка EEasingFunc::CircularInOut
42     Возвращает FMath::InterpCircularInOut<FloatType>(0.f, 1.f, InAlpha)
44 Возвращает InAlpha
```

<a id="sym-1330301"></a>

## UKismetMathLibrary::UKismetMathLibrary

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 53 · function

```
UKismetMathLibrary::UKismetMathLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 53–86

```
54 Инициализирует — : Super(ObjectInitializer)
56 Вызывает FBlueprintSupport::RegisterBlueprintWarning( FBlueprintWarningDeclaration ( DivideByZeroWarning, LOCTEXT("DivideByZeroWarning", "Divide by zero") ) )
62 Вызывает FBlueprintSupport::RegisterBlueprintWarning( FBlueprintWarningDeclaration ( NegativeSqrtWarning, LOCTEXT("NegativeSqrtWarning", "Square root of negative number") ) )
68 Вызывает FBlueprintSupport::RegisterBlueprintWarning( FBlueprintWarningDeclaration ( ZeroLengthProjectionWarning, LOCTEXT("ZeroLengthProjectionWarning", "Projection onto vector of zero length") ) )
74 Вызывает FBlueprintSupport::RegisterBlueprintWarning( FBlueprintWarningDeclaration ( InvalidDateWarning, LOCTEXT("InvalidDateWarning", "Invalid date warning") ) )
80 Вызывает FBlueprintSupport::RegisterBlueprintWarning( FBlueprintWarningDeclaration( InvalidIndexConversionParameterWarning, LOCTEXT("InvalidIndexConversionParameterWarning", "Invalid index conversion parameter warning") ) )
```

<a id="sym-1330302"></a>

## UKismetMathLibrary::ReportError_Divide_ByteByte

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 88 · function

```
void UKismetMathLibrary::ReportError_Divide_ByteByte()
```

AST · строки 88–91

```
90 Вызывает FFrame::KismetExecutionMessage(TEXT("Divide by zero: Divide_ByteByte"), ELogVerbosity::Warning, DivideByZeroWarning)
```

<a id="sym-1330303"></a>

## UKismetMathLibrary::ReportError_Percent_ByteByte

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 93 · function

```
void UKismetMathLibrary::ReportError_Percent_ByteByte()
```

AST · строки 93–96

```
95 Вызывает FFrame::KismetExecutionMessage(TEXT("Modulo by zero: Percent_ByteByte"), ELogVerbosity::Warning, DivideByZeroWarning)
```

<a id="sym-1330304"></a>

## UKismetMathLibrary::ReportError_Divide_IntInt

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 98 · function

```
void UKismetMathLibrary::ReportError_Divide_IntInt()
```

AST · строки 98–101

```
100 Вызывает FFrame::KismetExecutionMessage(TEXT("Divide by zero: Divide_IntInt"), ELogVerbosity::Warning, DivideByZeroWarning)
```

<a id="sym-1330305"></a>

## UKismetMathLibrary::ReportError_Divide_DoubleDouble

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 103 · function

```
void UKismetMathLibrary::ReportError_Divide_DoubleDouble()
```

AST · строки 103–106

```
105 Вызывает FFrame::KismetExecutionMessage(TEXT("Divide by zero: Divide_DoubleDouble"), ELogVerbosity::Warning, DivideByZeroWarning)
```

<a id="sym-1330306"></a>

## UKismetMathLibrary::ReportError_Divide_FloatFloat

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 108 · function

```
void UKismetMathLibrary::ReportError_Divide_FloatFloat()
```

AST · строки 108–111

```
110 Вызывает FFrame::KismetExecutionMessage(TEXT("Divide by zero: Divide_FloatFloat"), ELogVerbosity::Warning, DivideByZeroWarning)
```

<a id="sym-1330307"></a>

## UKismetMathLibrary::ReportError_Divide_Int64Int64

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 113 · function

```
void UKismetMathLibrary::ReportError_Divide_Int64Int64()
```

AST · строки 113–116

```
115 Вызывает FFrame::KismetExecutionMessage(TEXT("Divide by zero: Divide_Int64Int64"), ELogVerbosity::Warning, DivideByZeroWarning)
```

<a id="sym-1330308"></a>

## UKismetMathLibrary::ReportError_Percent_IntInt

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 118 · function

```
void UKismetMathLibrary::ReportError_Percent_IntInt()
```

AST · строки 118–121

```
120 Вызывает FFrame::KismetExecutionMessage(TEXT("Modulo by zero: Percent_IntInt"), ELogVerbosity::Warning, DivideByZeroWarning)
```

<a id="sym-1330309"></a>

## UKismetMathLibrary::ReportError_Percent_Int64Int64

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 123 · function

```
void UKismetMathLibrary::ReportError_Percent_Int64Int64()
```

AST · строки 123–126

```
125 Вызывает FFrame::KismetExecutionMessage(TEXT("Modulo by zero: Percent_Int64Int64"), ELogVerbosity::Warning, DivideByZeroWarning)
```

<a id="sym-1330310"></a>

## UKismetMathLibrary::ReportError_Sqrt

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 128 · function

```
void UKismetMathLibrary::ReportError_Sqrt()
```

AST · строки 128–131

```
130 Вызывает FFrame::KismetExecutionMessage(TEXT("Attempt to take Sqrt() of negative number - returning 0."), ELogVerbosity::Warning, NegativeSqrtWarning)
```

<a id="sym-1330311"></a>

## UKismetMathLibrary::ReportError_Divide_VectorFloat

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 133 · function

```
void UKismetMathLibrary::ReportError_Divide_VectorFloat()
```

AST · строки 133–136

```
135 Вызывает FFrame::KismetExecutionMessage(TEXT("Divide by zero: Divide_VectorFloat"), ELogVerbosity::Warning, DivideByZeroWarning)
```

<a id="sym-1330312"></a>

## UKismetMathLibrary::ReportError_Divide_VectorInt

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 138 · function

```
void UKismetMathLibrary::ReportError_Divide_VectorInt()
```

AST · строки 138–141

```
140 Вызывает FFrame::KismetExecutionMessage(TEXT("Divide by zero: Divide_VectorInt"), ELogVerbosity::Warning, DivideByZeroWarning)
```

<a id="sym-1330313"></a>

## UKismetMathLibrary::ReportError_Divide_VectorVector

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 143 · function

```
void UKismetMathLibrary::ReportError_Divide_VectorVector()
```

AST · строки 143–146

```
145 Вызывает FFrame::KismetExecutionMessage(TEXT("Divide by zero: Divide_VectorVector"), ELogVerbosity::Warning, DivideByZeroWarning)
```

<a id="sym-1330314"></a>

## UKismetMathLibrary::ReportError_Divide_Vector2DVector2D

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 148 · function

```
void UKismetMathLibrary::ReportError_Divide_Vector2DVector2D()
```

AST · строки 148–151

```
150 Вызывает FFrame::KismetExecutionMessage(TEXT("Divide by zero: Divide_Vector2DVector2D"), ELogVerbosity::Warning, DivideByZeroWarning)
```

<a id="sym-1330315"></a>

## UKismetMathLibrary::ReportError_ProjectVectorOnToVector

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 153 · function

```
void UKismetMathLibrary::ReportError_ProjectVectorOnToVector()
```

AST · строки 153–156

```
155 Вызывает FFrame::KismetExecutionMessage(TEXT("Divide by zero: ProjectVectorOnToVector with zero Target vector"), ELogVerbosity::Warning, ZeroLengthProjectionWarning)
```

<a id="sym-1330316"></a>

## UKismetMathLibrary::ReportError_Divide_Vector2DFloat

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 158 · function

```
void UKismetMathLibrary::ReportError_Divide_Vector2DFloat()
```

AST · строки 158–161

```
160 Вызывает FFrame::KismetExecutionMessage(TEXT("Divide by zero: Divide_Vector2DFloat"), ELogVerbosity::Warning, DivideByZeroWarning)
```

<a id="sym-1330317"></a>

## UKismetMathLibrary::ReportError_Divide_IntPointOnInt

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 163 · function

```
void UKismetMathLibrary::ReportError_Divide_IntPointOnInt()
```

AST · строки 163–166

```
165 Вызывает FFrame::KismetExecutionMessage(TEXT("Divide by zero: Divide_IntPointInt"), ELogVerbosity::Warning, DivideByZeroWarning)
```

<a id="sym-1330318"></a>

## UKismetMathLibrary::ReportError_Divide_IntPointOnIntPoint

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 168 · function

```
void UKismetMathLibrary::ReportError_Divide_IntPointOnIntPoint()
```

AST · строки 168–171

```
170 Вызывает FFrame::KismetExecutionMessage(TEXT("Divide by zero: Divide_IntPointIntPoint"), ELogVerbosity::Warning, DivideByZeroWarning)
```

<a id="sym-1330319"></a>

## UKismetMathLibrary::ReportError_DaysInMonth

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 173 · function

```
void UKismetMathLibrary::ReportError_DaysInMonth()
```

AST · строки 173–176

```
175 Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid month (must be between 1 and 12): DaysInMonth"), ELogVerbosity::Warning, InvalidDateWarning)
```

<a id="sym-1330320"></a>

## UKismetMathLibrary::RandomBoolWithWeight

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 184 · function

```
bool UKismetMathLibrary::RandomBoolWithWeight(float Weight)
```

AST · строки 184–197

```
187 Если (Weight <= 0.0f)
189   Возвращает false
191 Иначе
194   Возвращает Weight >= FMath::FRandRange(0.0f, 1.0f)
```

<a id="sym-1330321"></a>

## UKismetMathLibrary::RandomBoolWithWeightFromStream

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 199 · function

```
bool UKismetMathLibrary::RandomBoolWithWeightFromStream(const FRandomStream & RandomStream,float Weight)
```

AST · строки 199–215

```
202 Если (Weight <= 0.0f)
204   Возвращает false
206 Иначе
209   Объявляет — float Number = UKismetMathLibrary::RandomFloatFromStream(RandomStream);
212   Возвращает Weight >= Number
```

<a id="sym-1330322"></a>

## UKismetMathLibrary::Percent_FloatFloat

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 218 · function

```
double UKismetMathLibrary::Percent_FloatFloat(double A,double B)
```

AST · строки 218–222

```
220 Вызывает check(0)
221 Возвращает 0
```

<a id="sym-1330323"></a>

## UKismetMathLibrary::GenericPercent_FloatFloat

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 224 · function

```
double UKismetMathLibrary::GenericPercent_FloatFloat(double A,double B)
```

AST · строки 224–227

```
226 Возвращает (B != 0.0) ? FMath::Fmod(A, B) : 0.0
```

<a id="sym-1330324"></a>

## UKismetMathLibrary::InRange_FloatFloat

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 229 · function

```
bool UKismetMathLibrary::InRange_FloatFloat(double Value,double Min,double Max,bool InclusiveMin,bool InclusiveMax)
```

AST · строки 229–232

```
231 Возвращает ((InclusiveMin ? (Value >= Min) : (Value > Min)) && (InclusiveMax ? (Value <= Max) : (Value < Max)))
```

<a id="sym-1330325"></a>

## UKismetMathLibrary::Hypotenuse

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 234 · function

```
double UKismetMathLibrary::Hypotenuse(double Width,double Height)
```

AST · строки 234–246

```
237 Объявляет — double Min = FMath::Abs(Width);
238 Объявляет — double Max = FMath::Abs(Height);
240 Если (Min > Max)
242   Вызывает Swap(Min, Max)
245 Возвращает (FMath::IsNearlyZero(Max) ? 0.0 : Max * FMath::Sqrt(1.0 + FMath::Square(Min/Max)))
```

<a id="sym-1330326"></a>

## UKismetMathLibrary::Log

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 248 · function

```
double UKismetMathLibrary::Log(double A,double Base)
```

AST · строки 248–260

```
250 Объявляет — double Result = 0.f;
251 Если (Base <= 0.f)
253   Вызывает FFrame::KismetExecutionMessage(TEXT("Divide by zero: Log"), ELogVerbosity::Warning, DivideByZeroWarning)
255 Иначе
257   Записывает в Result значение FMath::Loge(A) / FMath::Loge(Base)
259 Возвращает Result
```

<a id="sym-1330327"></a>

## UKismetMathLibrary::FMod

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 262 · function

```
int32 UKismetMathLibrary::FMod(double Dividend,double Divisor,double & Remainder)
```

AST · строки 262–280

```
264 Объявляет — int32 Result;
265 Если (Divisor != 0.f)
267   Объявляет — const double Quotient = Dividend / Divisor;
268   Записывает в Result значение (Quotient < 0.f ? -1 : 1) * FMath::FloorToInt32(FMath::Abs(Quotient))
269   Записывает в Remainder значение FMath::Fmod(Dividend, Divisor)
271 Иначе
273   Вызывает FFrame::KismetExecutionMessage(TEXT("Attempted modulo 0 - returning 0."), ELogVerbosity::Warning, DivideByZeroWarning)
275   Записывает в Result значение 0
276   Записывает в Remainder значение 0.f
279 Возвращает Result
```

<a id="sym-1330328"></a>

## UKismetMathLibrary::FMod64

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 282 · function

```
int64 UKismetMathLibrary::FMod64(double Dividend,double Divisor,double & Remainder)
```

AST · строки 282–300

```
284 Объявляет — int64 Result;
285 Если (Divisor != 0.f)
287   Объявляет — const double Quotient = Dividend / Divisor;
288   Записывает в Result значение (Quotient < 0.f ? -1 : 1) * FMath::FloorToInt64(FMath::Abs(Quotient))
289   Записывает в Remainder значение FMath::Fmod(Dividend, Divisor)
291 Иначе
293   Вызывает FFrame::KismetExecutionMessage(TEXT("Attempted modulo 0 - returning 0."), ELogVerbosity::Warning, DivideByZeroWarning)
295   Записывает в Result значение 0
296   Записывает в Remainder значение 0.f
299 Возвращает Result
```

<a id="sym-1330329"></a>

## UKismetMathLibrary::NormalizeToRange

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 302 · function

```
double UKismetMathLibrary::NormalizeToRange(double Value,double RangeMin,double RangeMax)
```

AST · строки 302–321

```
304 Если (RangeMin == RangeMax)
306   Если (Value < RangeMin)
308     Возвращает 0.f
310   Иначе
312     Возвращает 1.f
316 Если (RangeMin > RangeMax)
318   Вызывает Swap(RangeMin, RangeMax)
320 Возвращает (Value - RangeMin) / (RangeMax - RangeMin)
```

<a id="sym-1330330"></a>

## UKismetMathLibrary::MapRangeUnclamped

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 323 · function

```
double UKismetMathLibrary::MapRangeUnclamped(double Value,double InRangeA,double InRangeB,double OutRangeA,double OutRangeB)
```

AST · строки 323–326

```
325 Возвращает FMath::GetMappedRangeValueUnclamped(FVector2D(InRangeA, InRangeB), FVector2D(OutRangeA, OutRangeB), Value)
```

<a id="sym-1330331"></a>

## UKismetMathLibrary::MapRangeClamped

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 328 · function

```
double UKismetMathLibrary::MapRangeClamped(double Value,double InRangeA,double InRangeB,double OutRangeA,double OutRangeB)
```

AST · строки 328–331

```
330 Возвращает FMath::GetMappedRangeValueClamped(FVector2D(InRangeA, InRangeB), FVector2D(OutRangeA, OutRangeB), Value)
```

<a id="sym-1330332"></a>

## UKismetMathLibrary::FInterpEaseInOut

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 333 · function

```
double UKismetMathLibrary::FInterpEaseInOut(double A,double B,double Alpha,double Exponent)
```

AST · строки 333–336

```
335 Возвращает FMath::InterpEaseInOut<double>(A, B, Alpha, Exponent)
```

<a id="sym-1330333"></a>

## UKismetMathLibrary::GetRuntimeFloatCurveValue

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 338 · function

```
float UKismetMathLibrary::GetRuntimeFloatCurveValue(const FRuntimeFloatCurve & Curve,const float InTime,const float InDefaultValue)
```

AST · строки 338–346

```
340 Если (const FRichCurve* RichCurve = Curve.GetRichCurveConst())
342   Возвращает RichCurve->Eval(InTime, InDefaultValue)
345 Возвращает InDefaultValue
```

<a id="sym-1330334"></a>

## UKismetMathLibrary::MakePulsatingValue

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 348 · function

```
float UKismetMathLibrary::MakePulsatingValue(float InCurrentTime,float InPulsesPerSecond,float InPhase)
```

AST · строки 348–351

```
350 Возвращает FMath::MakePulsatingValue((double)InCurrentTime, InPulsesPerSecond, InPhase)
```

<a id="sym-1330335"></a>

## UKismetMathLibrary::SafeDivide

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 353 · function

```
double UKismetMathLibrary::SafeDivide(double A,double B)
```

AST · строки 353–356

```
355 Возвращает (B != 0.0f) ? (A / B) : 0.0f
```

<a id="sym-1330336"></a>

## UKismetMathLibrary::MaxOfIntArray

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 358 · function

```
void UKismetMathLibrary::MaxOfIntArray(const TArray<int32> & IntArray,int32 & IndexOfMaxValue,int32 & MaxValue)
```

AST · строки 358–361

```
360 Записывает в MaxValue значение FMath::Max(IntArray, &IndexOfMaxValue)
```

<a id="sym-1330337"></a>

## UKismetMathLibrary::MinOfIntArray

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 363 · function

```
void UKismetMathLibrary::MinOfIntArray(const TArray<int32> & IntArray,int32 & IndexOfMinValue,int32 & MinValue)
```

AST · строки 363–366

```
365 Записывает в MinValue значение FMath::Min<int32>(IntArray, &IndexOfMinValue)
```

<a id="sym-1330338"></a>

## UKismetMathLibrary::MedianOfIntArray

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 368 · function

```
void UKismetMathLibrary::MedianOfIntArray(TArray<int32> IntArray,float & MedianValue)
```

AST · строки 368–387

```
370 Если (IntArray.IsEmpty())
372   Записывает в MedianValue значение 0
373   Завершает вызов без значения
376 Вызывает IntArray.Sort()
378 Если (IntArray.Num() % 2 == 1)
380   Записывает в MedianValue значение IntArray[(IntArray.Num() - 1) / 2]
382 Иначе
384   Записывает в MedianValue значение IntArray[IntArray.Num() / 2] + IntArray[(IntArray.Num() / 2) - 1]
385   Обновляет MedianValue операцией /= с 2
```

<a id="sym-1330339"></a>

## UKismetMathLibrary::AverageOfIntArray

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 389 · function

```
void UKismetMathLibrary::AverageOfIntArray(const TArray<int32> & IntArray,float & AverageValue)
```

AST · строки 389–399

```
391 Записывает в AverageValue значение 0
393 Цикл — for (int32 Index = 0; Index < IntArray.Num(); ++Index)
395   Обновляет AverageValue операцией += с IntArray[Index]
398 Обновляет AverageValue операцией /= с IntArray.Num()
```

<a id="sym-1330340"></a>

## UKismetMathLibrary::MaxOfFloatArray

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 401 · function

```
void UKismetMathLibrary::MaxOfFloatArray(const TArray<float> & FloatArray,int32 & IndexOfMaxValue,float & MaxValue)
```

AST · строки 401–404

```
403 Записывает в MaxValue значение FMath::Max(FloatArray, &IndexOfMaxValue)
```

<a id="sym-1330341"></a>

## UKismetMathLibrary::MinOfFloatArray

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 406 · function

```
void UKismetMathLibrary::MinOfFloatArray(const TArray<float> & FloatArray,int32 & IndexOfMinValue,float & MinValue)
```

AST · строки 406–409

```
408 Записывает в MinValue значение FMath::Min(FloatArray, &IndexOfMinValue)
```

<a id="sym-1330342"></a>

## UKismetMathLibrary::MaxOfByteArray

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 411 · function

```
void UKismetMathLibrary::MaxOfByteArray(const TArray<uint8> & ByteArray,int32 & IndexOfMaxValue,uint8 & MaxValue)
```

AST · строки 411–414

```
413 Записывает в MaxValue значение FMath::Max(ByteArray, &IndexOfMaxValue)
```

<a id="sym-1330343"></a>

## UKismetMathLibrary::MinOfByteArray

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 416 · function

```
void UKismetMathLibrary::MinOfByteArray(const TArray<uint8> & ByteArray,int32 & IndexOfMinValue,uint8 & MinValue)
```

AST · строки 416–419

```
418 Записывает в MinValue значение FMath::Min(ByteArray, &IndexOfMinValue)
```

<a id="sym-1330344"></a>

## UKismetMathLibrary::Ease

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 421 · function

```
double UKismetMathLibrary::Ease(double A,double B,double Alpha,TEnumAsByte<EEasingFunc::Type> EasingFunc,double BlendExp,int32 Steps)
```

AST · строки 421–424

```
423 Возвращает Lerp(A, B, EaseAlpha(Alpha, EasingFunc, BlendExp, Steps))
```

<a id="sym-1330345"></a>

## GenericSpringInterp

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 427 · function

```
void GenericSpringInterp(T & Current,const T Target,T & PrevTarget,bool & bPrevTargetValid,T & Velocity,float Stiffness,float CriticalDamping,float DeltaTime,float TargetVelocityAmount,float Mass,bool bInitializeFromTarget)
```

AST · строки 427–449

```
431 Если (bInitializeFromTarget && !bPrevTargetValid)
433   Записывает в Current значение Target
435 Если (DeltaTime > UE_SMALL_NUMBER)
437   Если (!FMath::IsNearlyZero(Mass))
440     Объявляет — T TargetVel = bPrevTargetValid ? (Target - PrevTarget) * (TargetVelocityAmount / DeltaTime) : T(0.f);
441     Объявляет — const float Omega = FMath::Sqrt(Stiffness / Mass);
442     Объявляет — const float Frequency = Omega / (2.0f * UE_PI);
443     Объявляет — T NewValue = Current;
444     Вызывает FMath::SpringDamper(Current, Velocity, Target, TargetVel, DeltaTime, Frequency, CriticalDamping)
445     Записывает в PrevTarget значение Target
446     Записывает в bPrevTargetValid значение true
```

<a id="sym-1330346"></a>

## UKismetMathLibrary::FloatSpringInterp

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 451 · function

```
float UKismetMathLibrary::FloatSpringInterp(float Current,float Target,FFloatSpringState & SpringState,float Stiffness,float CriticalDamping,float DeltaTime,float Mass,float TargetVelocityAmount,bool bClamp,float MinValue,float MaxValue,bool bInitializeFromTarget)
```

AST · строки 451–479

```
457 Вызывает GenericSpringInterp(Current, Target, SpringState.PrevTarget, SpringState.bPrevTargetValid, SpringState.Velocity, Stiffness, CriticalDamping, DeltaTime, TargetVelocityAmount, Mass, bInitializeFromTarget)
459 Если (bClamp)
461   Если (Current < MinValue)
463     Записывает в Current значение MinValue
464     Если (SpringState.Velocity < 0.0f)
466       Записывает в SpringState.Velocity значение 0.0f
469   Иначе
469     Если (Current > MaxValue)
471       Записывает в Current значение MaxValue
472       Если (SpringState.Velocity > 0.0f)
474         Записывает в SpringState.Velocity значение 0.0f
478 Возвращает Current
```

<a id="sym-1330347"></a>

## UKismetMathLibrary::RotateAngleAxis

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 481 · function

```
FVector UKismetMathLibrary::RotateAngleAxis(FVector InVect,float AngleDeg,FVector Axis)
```

AST · строки 481–484

```
483 Возвращает InVect.RotateAngleAxis(AngleDeg, Axis.GetSafeNormal())
```

<a id="sym-1330348"></a>

## UKismetMathLibrary::VEase

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 486 · function

```
FVector UKismetMathLibrary::VEase(FVector A,FVector B,float Alpha,TEnumAsByte<EEasingFunc::Type> EasingFunc,float BlendExp,int32 Steps)
```

AST · строки 486–489

```
488 Возвращает VLerp(A, B, EaseAlpha(Alpha, EasingFunc, BlendExp, Steps))
```

<a id="sym-1330349"></a>

## UKismetMathLibrary::VectorSpringInterp

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 491 · function

```
FVector UKismetMathLibrary::VectorSpringInterp(FVector Current,FVector Target,FVectorSpringState & SpringState,float Stiffness,float CriticalDamping,float DeltaTime,float Mass,float TargetVelocityAmount,bool bClamp,FVector MinValue,FVector MaxValue,bool bInitializeFromTarget)
```

AST · строки 491–522

```
497 Вызывает GenericSpringInterp(Current, Target, SpringState.PrevTarget, SpringState.bPrevTargetValid, SpringState.Velocity, Stiffness, CriticalDamping, DeltaTime, TargetVelocityAmount, Mass, bInitializeFromTarget)
499 Если (bClamp)
501   Цикл — for (int Index = 0 ; Index != 3 ; ++Index)
503     Если (Current[Index] < MinValue[Index])
505       Записывает в Current[Index] значение MinValue[Index]
506       Если (SpringState.Velocity[Index] < 0.0f)
508         Записывает в SpringState.Velocity[Index] значение 0.0f
511     Иначе
511       Если (Current[Index] > MaxValue[Index])
513         Записывает в Current[Index] значение MaxValue[Index]
514         Если (SpringState.Velocity[Index] > 0.0f)
516           Записывает в SpringState.Velocity[Index] значение 0.0f
521 Возвращает Current
```

<a id="sym-1330350"></a>

## UKismetMathLibrary::QuaternionSpringInterp

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 524 · function

```
FQuat UKismetMathLibrary::QuaternionSpringInterp(FQuat Current,FQuat Target,FQuaternionSpringState & SpringState,float Stiffness,float CriticalDamping,float DeltaTime,float Mass,float TargetVelocityAmount,bool bInitializeFromTarget)
```

AST · строки 524–543

```
528 Если ((Target | Current) < 0.0f)
530   Записывает в Target значение -Target
532 Объявляет — FQuat VelocityQuat(SpringState.AngularVelocity.X, SpringState.AngularVelocity.Y, SpringState.AngularVelocity.Z, 0.0f);
533 Объявляет — FQuat Velocity = 0.5f * Current * VelocityQuat;
535 Вызывает GenericSpringInterp(Current, Target, SpringState.PrevTarget, SpringState.bPrevTargetValid, Velocity, Stiffness, CriticalDamping, DeltaTime, TargetVelocityAmount, Mass, bInitializeFromTarget)
537 Вызывает Current.Normalize()
539 Записывает в VelocityQuat значение Current.Inverse() * 2.0f * Velocity
540 Вызывает SpringState.AngularVelocity.Set(VelocityQuat.X, VelocityQuat.Y, VelocityQuat.Z)
542 Возвращает Current
```

<a id="sym-1330351"></a>

## UKismetMathLibrary::ResetFloatSpringState

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 546 · function

```
void UKismetMathLibrary::ResetFloatSpringState(FFloatSpringState & SpringState)
```

Передаёт управление SpringState.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 546–549

```
548 Вызывает SpringState.Reset()
```

<a id="sym-1330352"></a>

## UKismetMathLibrary::ResetVectorSpringState

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 551 · function

```
void UKismetMathLibrary::ResetVectorSpringState(FVectorSpringState & SpringState)
```

Передаёт управление SpringState.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 551–554

```
553 Вызывает SpringState.Reset()
```

<a id="sym-1330353"></a>

## UKismetMathLibrary::ResetQuaternionSpringState

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 556 · function

```
void UKismetMathLibrary::ResetQuaternionSpringState(FQuaternionSpringState & SpringState)
```

Передаёт управление SpringState.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 556–559

```
558 Вызывает SpringState.Reset()
```

<a id="sym-1330354"></a>

## UKismetMathLibrary::SetFloatSpringStateVelocity

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 561 · function

```
void UKismetMathLibrary::SetFloatSpringStateVelocity(FFloatSpringState & SpringState,float Velocity)
```

Выполняет присваивание SpringState.Velocity из Velocity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 561–564

```
563 Записывает в SpringState.Velocity значение Velocity
```

<a id="sym-1330355"></a>

## UKismetMathLibrary::SetVectorSpringStateVelocity

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 566 · function

```
void UKismetMathLibrary::SetVectorSpringStateVelocity(FVectorSpringState & SpringState,FVector Velocity)
```

Выполняет присваивание SpringState.Velocity из Velocity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 566–569

```
568 Записывает в SpringState.Velocity значение Velocity
```

<a id="sym-1330356"></a>

## UKismetMathLibrary::SetQuaternionSpringStateAngularVelocity

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 571 · function

```
void UKismetMathLibrary::SetQuaternionSpringStateAngularVelocity(FQuaternionSpringState & SpringState,FVector AngularVelocity)
```

Выполняет присваивание SpringState.AngularVelocity из AngularVelocity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 571–574

```
573 Записывает в SpringState.AngularVelocity значение AngularVelocity
```

<a id="sym-1330357"></a>

## UKismetMathLibrary::RandomUnitVector

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 576 · function

```
FVector UKismetMathLibrary::RandomUnitVector()
```

Возвращает результат FMath::VRand без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 576–579

```
578 Возвращает FMath::VRand()
```

<a id="sym-1330358"></a>

## UKismetMathLibrary::RandomUnitVectorInEllipticalConeInRadians

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 581 · function

```
FVector UKismetMathLibrary::RandomUnitVectorInEllipticalConeInRadians(FVector ConeDir,float MaxYawInRadians,float MaxPitchInRadians)
```

Возвращает результат FMath::VRandCone с аргументами ConeDir, MaxYawInRadians, MaxPitchInRadians. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 581–584

```
583 Возвращает FMath::VRandCone(ConeDir, MaxYawInRadians, MaxPitchInRadians)
```

<a id="sym-1330359"></a>

## UKismetMathLibrary::RandomRotator

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 586 · function

```
FRotator UKismetMathLibrary::RandomRotator(bool bRoll)
```

AST · строки 586–601

```
588 Объявляет — FRotator RRot;
589 Записывает в RRot.Yaw значение FMath::FRand() * 360.f
590 Записывает в RRot.Pitch значение FMath::FRand() * 360.f
592 Если (bRoll)
594   Записывает в RRot.Roll значение FMath::FRand() * 360.f
596 Иначе
598   Записывает в RRot.Roll значение 0
600 Возвращает RRot
```

<a id="sym-1330360"></a>

## UKismetMathLibrary::FindClosestPointOnLine

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 603 · function

```
FVector UKismetMathLibrary::FindClosestPointOnLine(FVector Point,FVector LineOrigin,FVector LineDirection)
```

AST · строки 603–608

```
605 Объявляет — const FVector SafeDir = LineDirection.GetSafeNormal();
606 Объявляет — const FVector ClosestPoint = LineOrigin + (SafeDir * ((Point-LineOrigin) | SafeDir));
607 Возвращает ClosestPoint
```

<a id="sym-1330361"></a>

## UKismetMathLibrary::GetVectorArrayAverage

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 610 · function

```
FVector UKismetMathLibrary::GetVectorArrayAverage(const TArray<FVector> & Vectors)
```

AST · строки 610–626

```
612 Объявляет — FVector Sum(0.f);
613 Объявляет — FVector Average(0.f);
615 Если (Vectors.Num() > 0)
617   Цикл — for (int32 VecIdx=0; VecIdx<Vectors.Num(); VecIdx++)
619     Обновляет Sum операцией += с Vectors[VecIdx]
622   Записывает в Average значение Sum / ((float)Vectors.Num())
625 Возвращает Average
```

<a id="sym-1330362"></a>

## UKismetMathLibrary::TransformRotation

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 628 · function

```
FRotator UKismetMathLibrary::TransformRotation(const FTransform & T,FRotator Rotation)
```

AST · строки 628–631

```
630 Возвращает T.TransformRotation(Rotation.Quaternion()).Rotator()
```

<a id="sym-1330363"></a>

## UKismetMathLibrary::InverseTransformRotation

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 633 · function

```
FRotator UKismetMathLibrary::InverseTransformRotation(const FTransform & T,FRotator Rotation)
```

AST · строки 633–636

```
635 Возвращает T.InverseTransformRotation(Rotation.Quaternion()).Rotator()
```

<a id="sym-1330364"></a>

## UKismetMathLibrary::ComposeRotators

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 638 · function

```
FRotator UKismetMathLibrary::ComposeRotators(FRotator A,FRotator B)
```

AST · строки 638–644

```
640 Объявляет — FQuat AQuat = FQuat(A);
641 Объявляет — FQuat BQuat = FQuat(B);
643 Возвращает FRotator(BQuat*AQuat)
```

<a id="sym-1330365"></a>

## UKismetMathLibrary::GetAxes

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 646 · function

```
void UKismetMathLibrary::GetAxes(FRotator A,FVector & X,FVector & Y,FVector & Z)
```

AST · строки 646–650

```
648 Объявляет — FRotationMatrix R(A);
649 Вызывает R.GetScaledAxes(X, Y, Z)
```

<a id="sym-1330366"></a>

## UKismetMathLibrary::RLerp

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 652 · function

```
FRotator UKismetMathLibrary::RLerp(FRotator A,FRotator B,float Alpha,bool bShortestPath)
```

AST · строки 652–667

```
655 Если (bShortestPath)
657   Объявляет — FQuat AQuat(A);
658   Объявляет — FQuat BQuat(B);
660   Объявляет — FQuat Result = FQuat::Slerp(AQuat, BQuat, Alpha);
662   Возвращает Result.Rotator()
665 Объявляет — const FRotator DeltaAngle = B - A;
666 Возвращает A + Alpha*DeltaAngle
```

<a id="sym-1330367"></a>

## UKismetMathLibrary::REase

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 669 · function

```
FRotator UKismetMathLibrary::REase(FRotator A,FRotator B,float Alpha,bool bShortestPath,TEnumAsByte<EEasingFunc::Type> EasingFunc,float BlendExp,int32 Steps)
```

AST · строки 669–672

```
671 Возвращает RLerp(A, B, EaseAlpha(Alpha, EasingFunc, BlendExp, Steps), bShortestPath)
```

<a id="sym-1330368"></a>

## UKismetMathLibrary::NormalizedDeltaRotator

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 674 · function

```
FRotator UKismetMathLibrary::NormalizedDeltaRotator(FRotator A,FRotator B)
```

AST · строки 674–679

```
676 Объявляет — FRotator Delta = A - B;
677 Вызывает Delta.Normalize()
678 Возвращает Delta
```

<a id="sym-1330369"></a>

## UKismetMathLibrary::RotatorFromAxisAndAngle

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 681 · function

```
FRotator UKismetMathLibrary::RotatorFromAxisAndAngle(FVector Axis,float Angle)
```

AST · строки 681–685

```
683 Объявляет — FVector SafeAxis = Axis.GetSafeNormal();
684 Возвращает FQuat(SafeAxis, FMath::DegreesToRadians(Angle)).Rotator()
```

<a id="sym-1330370"></a>

## UKismetMathLibrary::ClampAxis

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 687 · function

```
float UKismetMathLibrary::ClampAxis(float Angle)
```

Возвращает результат FRotator::ClampAxis с аргументами Angle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 687–690

```
689 Возвращает FRotator::ClampAxis(Angle)
```

<a id="sym-1330371"></a>

## UKismetMathLibrary::NormalizeAxis

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 692 · function

```
float UKismetMathLibrary::NormalizeAxis(float Angle)
```

Возвращает результат FRotator::NormalizeAxis с аргументами Angle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 692–695

```
694 Возвращает FRotator::NormalizeAxis(Angle)
```

<a id="sym-1330372"></a>

## UKismetMathLibrary::TLerp

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 697 · function

```
FTransform UKismetMathLibrary::TLerp(const FTransform & A,const FTransform & B,float Alpha,TEnumAsByte<ELerpInterpolationMode::Type> LerpInterpolationMode)
```

AST · строки 697–729

```
699 Объявляет — FTransform Result;
701 Объявляет — FTransform NA = A;
702 Объявляет — FTransform NB = B;
703 Вызывает NA.NormalizeRotation()
704 Вызывает NB.NormalizeRotation()
707 Если (LerpInterpolationMode == ELerpInterpolationMode::QuatInterp)
709   Вызывает Result.Blend(NA, NB, Alpha)
710   Возвращает Result
713 Иначе
713   Если (LerpInterpolationMode == ELerpInterpolationMode::EulerInterp)
715     Вызывает Result.SetTranslation(FMath::Lerp(NA.GetTranslation(), NB.GetTranslation(), Alpha))
716     Вызывает Result.SetScale3D(FMath::Lerp(NA.GetScale3D(), NB.GetScale3D(), Alpha))
717     Вызывает Result.SetRotation(FQuat(RLerp(NA.Rotator(), NB.Rotator(), Alpha, false)))
718     Возвращает Result
721   Иначе
723     Если ((NB.GetRotation() | NA.GetRotation()) < 0.0f)
725       Вызывает NB.SetRotation(NB.GetRotation()*-1.0f)
727     Возвращает (FDualQuat(NA)*(1 - Alpha) + FDualQuat(NB)*Alpha).Normalized().AsFTransform(FMath::Lerp(NA.GetScale3D(), NB.GetScale3D(), Alpha))
```

<a id="sym-1330373"></a>

## UKismetMathLibrary::TEase

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 731 · function

```
FTransform UKismetMathLibrary::TEase(const FTransform & A,const FTransform & B,float Alpha,TEnumAsByte<EEasingFunc::Type> EasingFunc,float BlendExp,int32 Steps)
```

AST · строки 731–734

```
733 Возвращает TLerp(A, B, EaseAlpha(Alpha, EasingFunc, BlendExp, Steps))
```

<a id="sym-1330374"></a>

## UKismetMathLibrary::TInterpTo

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 736 · function

```
FTransform UKismetMathLibrary::TInterpTo(const FTransform & Current,const FTransform & Target,float DeltaTime,float InterpSpeed)
```

AST · строки 736–746

```
738 Если (InterpSpeed <= 0.f)
740   Возвращает Target
743 Объявляет — const float Alpha = FClamp(DeltaTime * InterpSpeed, 0.f, 1.f);
745 Возвращает TLerp(Current, Target, Alpha)
```

<a id="sym-1330375"></a>

## UKismetMathLibrary::NearlyEqual_TransformTransform

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 748 · function

```
bool UKismetMathLibrary::NearlyEqual_TransformTransform(const FTransform & A,const FTransform & B,float LocationTolerance,float RotationTolerance,float Scale3DTolerance)
```

AST · строки 748–754

```
750 Возвращает FTransform::AreRotationsEqual(A, B, RotationTolerance) && FTransform::AreTranslationsEqual(A, B, LocationTolerance) && FTransform::AreScale3DsEqual(A, B, Scale3DTolerance)
```

<a id="sym-1330376"></a>

## UKismetMathLibrary::Transform_Determinant

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 756 · function

```
float UKismetMathLibrary::Transform_Determinant(const FTransform & Transform)
```

AST · строки 756–759

```
758 Возвращает Transform.ToMatrixWithScale().Determinant()
```

<a id="sym-1330377"></a>

## UKismetMathLibrary::Conv_TransformToMatrix

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 761 · function

```
FMatrix UKismetMathLibrary::Conv_TransformToMatrix(const FTransform & Tranform)
```

Возвращает результат Tranform.ToMatrixWithScale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 761–764

```
763 Возвращает Tranform.ToMatrixWithScale()
```

<a id="sym-1330378"></a>

## UKismetMathLibrary::ClassIsChildOf

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 766 · function

```
bool UKismetMathLibrary::ClassIsChildOf(TSubclassOf<class UObject> TestClass,TSubclassOf<class UObject> ParentClass)
```

AST · строки 766–769

```
768 Возвращает ((*ParentClass != NULL) && (*TestClass != NULL)) ? (*TestClass)->IsChildOf(*ParentClass) : false
```

<a id="sym-1330379"></a>

## UKismetMathLibrary::MakePlaneFromPointAndNormal

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 773 · function

```
FPlane UKismetMathLibrary::MakePlaneFromPointAndNormal(FVector Point,FVector Normal)
```

AST · строки 773–776

```
775 Возвращает FPlane(Point, Normal.GetSafeNormal())
```

<a id="sym-1330380"></a>

## UKismetMathLibrary::MakeDateTime

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 780 · function

```
FDateTime UKismetMathLibrary::MakeDateTime(int32 Year,int32 Month,int32 Day,int32 Hour,int32 Minute,int32 Second,int32 Millisecond)
```

AST · строки 780–790

```
782 Если (!FDateTime::Validate(Year, Month, Day, Hour, Minute, Second, Millisecond))
784   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("DateTime in bad format (year %d, month %d, day %d, hour %d, minute %d, second %d, millisecond %d). E.g. year, month and day can't be zero."), Year, Month, Day, Hour, Minute, Second, Millisecond), ELogVerbosity::Warning, InvalidDateWarning)
786   Возвращает FDateTime(1, 1, 1, 0, 0, 0, 0)
789 Возвращает FDateTime(Year, Month, Day, Hour, Minute, Second, Millisecond)
```

<a id="sym-1330381"></a>

## UKismetMathLibrary::BreakDateTime

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 792 · function

```
void UKismetMathLibrary::BreakDateTime(FDateTime InDateTime,int32 & Year,int32 & Month,int32 & Day,int32 & Hour,int32 & Minute,int32 & Second,int32 & Millisecond)
```

AST · строки 792–801

```
794 Записывает в Year значение GetYear(InDateTime)
795 Записывает в Month значение GetMonth(InDateTime)
796 Записывает в Day значение GetDay(InDateTime)
797 Записывает в Hour значение GetHour(InDateTime)
798 Записывает в Minute значение GetMinute(InDateTime)
799 Записывает в Second значение GetSecond(InDateTime)
800 Записывает в Millisecond значение GetMillisecond(InDateTime)
```

<a id="sym-1330382"></a>

## UKismetMathLibrary::MakeTimespan

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 807 · function

```
FTimespan UKismetMathLibrary::MakeTimespan(int32 Days,int32 Hours,int32 Minutes,int32 Seconds,int32 Milliseconds)
```

Возвращает результат FTimespan с аргументами Days, Hours, Minutes, Seconds, Milliseconds * 1000 * 1000. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 807–810

```
809 Возвращает FTimespan(Days, Hours, Minutes, Seconds, Milliseconds * 1000 * 1000)
```

<a id="sym-1330383"></a>

## UKismetMathLibrary::MakeTimespan2

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 813 · function

```
FTimespan UKismetMathLibrary::MakeTimespan2(int32 Days,int32 Hours,int32 Minutes,int32 Seconds,int32 FractionNano)
```

Возвращает результат FTimespan с аргументами Days, Hours, Minutes, Seconds, FractionNano. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 813–816

```
815 Возвращает FTimespan(Days, Hours, Minutes, Seconds, FractionNano)
```

<a id="sym-1330384"></a>

## UKismetMathLibrary::BreakTimespan

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 819 · function

```
void UKismetMathLibrary::BreakTimespan(FTimespan InTimespan,int32 & Days,int32 & Hours,int32 & Minutes,int32 & Seconds,int32 & Milliseconds)
```

AST · строки 819–826

```
821 Записывает в Days значение InTimespan.GetDays()
822 Записывает в Hours значение InTimespan.GetHours()
823 Записывает в Minutes значение InTimespan.GetMinutes()
824 Записывает в Seconds значение InTimespan.GetSeconds()
825 Записывает в Milliseconds значение InTimespan.GetFractionMilli()
```

<a id="sym-1330385"></a>

## UKismetMathLibrary::BreakTimespan2

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 829 · function

```
void UKismetMathLibrary::BreakTimespan2(FTimespan InTimespan,int32 & Days,int32 & Hours,int32 & Minutes,int32 & Seconds,int32 & FractionNano)
```

AST · строки 829–836

```
831 Записывает в Days значение InTimespan.GetDays()
832 Записывает в Hours значение InTimespan.GetHours()
833 Записывает в Minutes значение InTimespan.GetMinutes()
834 Записывает в Seconds значение InTimespan.GetSeconds()
835 Записывает в FractionNano значение InTimespan.GetFractionNano()
```

<a id="sym-1330386"></a>

## UKismetMathLibrary::FromDays

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 839 · function

```
FTimespan UKismetMathLibrary::FromDays(double Days)
```

AST · строки 839–857

```
841 Если (Days < FTimespan::MinValue().GetTotalDays())
843   Объявляет — FFormatNamedArguments Args;
844   Вызывает Args.Add(TEXT("DaysValue"), Days)
845   Вызывает LogRuntimeError(FText::Format(LOCTEXT("ClampDaysToMinTimespan", "Days value {DaysValue} is less than minimum days TimeSpan can represent. Clamping to MinValue."), Args))
846   Возвращает FTimespan::MinValue()
848 Иначе
848   Если (Days > FTimespan::MaxValue().GetTotalDays())
850     Объявляет — FFormatNamedArguments Args;
851     Вызывает Args.Add(TEXT("DaysValue"), Days)
852     Вызывает LogRuntimeError(FText::Format(LOCTEXT("ClampDaysToMaxTimespan", "Days value {DaysValue} is greater than maximum days TimeSpan can represent. Clamping to MaxValue."), Args))
853     Возвращает FTimespan::MaxValue()
856 Возвращает FTimespan::FromDays(Days)
```

<a id="sym-1330387"></a>

## UKismetMathLibrary::FromHours

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 860 · function

```
FTimespan UKismetMathLibrary::FromHours(double Hours)
```

AST · строки 860–878

```
862 Если (Hours < FTimespan::MinValue().GetTotalHours())
864   Объявляет — FFormatNamedArguments Args;
865   Вызывает Args.Add(TEXT("HoursValue"), Hours)
866   Вызывает LogRuntimeError(FText::Format(LOCTEXT("ClampHoursToMinTimespan", "Hours value {HoursValue} is less than minimum hours TimeSpan can represent. Clamping to MinValue."), Args))
867   Возвращает FTimespan::MinValue()
869 Иначе
869   Если (Hours > FTimespan::MaxValue().GetTotalHours())
871     Объявляет — FFormatNamedArguments Args;
872     Вызывает Args.Add(TEXT("HoursValue"), Hours)
873     Вызывает LogRuntimeError(FText::Format(LOCTEXT("ClampHoursToMaxTimespan", "Hours value {HoursValue} is greater than maximum hours TimeSpan can represent. Clamping to MaxValue."), Args))
874     Возвращает FTimespan::MaxValue()
877 Возвращает FTimespan::FromHours(Hours)
```

<a id="sym-1330388"></a>

## UKismetMathLibrary::FromMinutes

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 881 · function

```
FTimespan UKismetMathLibrary::FromMinutes(double Minutes)
```

AST · строки 881–899

```
883 Если (Minutes < FTimespan::MinValue().GetTotalMinutes())
885   Объявляет — FFormatNamedArguments Args;
886   Вызывает Args.Add(TEXT("MinutesValue"), Minutes)
887   Вызывает LogRuntimeError(FText::Format(LOCTEXT("ClampMinutesToMinTimespan", "Minutes value {MinutesValue} is less than minimum minutes TimeSpan can represent. Clamping to MinValue."), Args))
888   Возвращает FTimespan::MinValue()
890 Иначе
890   Если (Minutes > FTimespan::MaxValue().GetTotalMinutes())
892     Объявляет — FFormatNamedArguments Args;
893     Вызывает Args.Add(TEXT("MinutesValue"), Minutes)
894     Вызывает LogRuntimeError(FText::Format(LOCTEXT("ClampMinutesToMaxTimespan", "Minutes value {MinutesValue} is greater than maximum minutes TimeSpan can represent. Clamping to MaxValue."), Args))
895     Возвращает FTimespan::MaxValue()
898 Возвращает FTimespan::FromMinutes(Minutes)
```

<a id="sym-1330389"></a>

## UKismetMathLibrary::FromSeconds

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 902 · function

```
FTimespan UKismetMathLibrary::FromSeconds(double Seconds)
```

AST · строки 902–920

```
904 Если (Seconds < FTimespan::MinValue().GetTotalSeconds())
906   Объявляет — FFormatNamedArguments Args;
907   Вызывает Args.Add(TEXT("SecondsValue"), Seconds)
908   Вызывает LogRuntimeError(FText::Format(LOCTEXT("ClampSecondsToMinTimespan", "Seconds value {SecondsValue} is less than minimum seconds TimeSpan can represent. Clamping to MinValue."), Args))
909   Возвращает FTimespan::MinValue()
911 Иначе
911   Если (Seconds > FTimespan::MaxValue().GetTotalSeconds())
913     Объявляет — FFormatNamedArguments Args;
914     Вызывает Args.Add(TEXT("SecondsValue"), Seconds)
915     Вызывает LogRuntimeError(FText::Format(LOCTEXT("ClampSecondsToMaxTimespan", "Seconds value {SecondsValue} is greater than maximum seconds TimeSpan can represent. Clamping to MaxValue."), Args))
916     Возвращает FTimespan::MaxValue()
919 Возвращает FTimespan::FromSeconds(Seconds)
```

<a id="sym-1330390"></a>

## UKismetMathLibrary::FromMilliseconds

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 923 · function

```
FTimespan UKismetMathLibrary::FromMilliseconds(double Milliseconds)
```

AST · строки 923–941

```
925 Если (Milliseconds < FTimespan::MinValue().GetTotalMilliseconds())
927   Объявляет — FFormatNamedArguments Args;
928   Вызывает Args.Add(TEXT("MillisecondsValue"), Milliseconds)
929   Вызывает LogRuntimeError(FText::Format(LOCTEXT("ClampMillisecondsToMinTimespan", "Milliseconds value {MillisecondsValue} is less than minimum milliseconds TimeSpan can represent. Clamping to MinValue."), Args))
930   Возвращает FTimespan::MinValue()
932 Иначе
932   Если (Milliseconds > FTimespan::MaxValue().GetTotalMilliseconds())
934     Объявляет — FFormatNamedArguments Args;
935     Вызывает Args.Add(TEXT("MillisecondsValue"), Milliseconds)
936     Вызывает LogRuntimeError(FText::Format(LOCTEXT("ClampMillisecondsToMaxTimespan", "Milliseconds value {MillisecondsValue} is greater than maximum milliseconds TimeSpan can represent. Clamping to MaxValue."), Args))
937     Возвращает FTimespan::MaxValue()
940 Возвращает FTimespan::FromMilliseconds(Milliseconds)
```

<a id="sym-1330391"></a>

## UKismetMathLibrary::MakeQualifiedFrameTime

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 946 · function

```
FQualifiedFrameTime UKismetMathLibrary::MakeQualifiedFrameTime(FFrameNumber Frame,FFrameRate FrameRate,float SubFrame)
```

AST · строки 946–950

```
948 Записывает в SubFrame значение FMath::Clamp(SubFrame, 0.f, FFrameTime::MaxSubframe)
949 Возвращает FQualifiedFrameTime(FFrameTime(Frame, SubFrame), FrameRate)
```

<a id="sym-1330392"></a>

## UKismetMathLibrary::BreakQualifiedFrameTime

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 952 · function

```
void UKismetMathLibrary::BreakQualifiedFrameTime(const FQualifiedFrameTime & InFrameTime,FFrameNumber & Frame,FFrameRate & FrameRate,float & SubFrame)
```

AST · строки 952–957

```
954 Записывает в Frame значение InFrameTime.Time.GetFrame()
955 Записывает в SubFrame значение InFrameTime.Time.GetSubFrame()
956 Записывает в FrameRate значение InFrameTime.Rate
```

<a id="sym-1330393"></a>

## UKismetMathLibrary::MakeFrameRate

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 961 · function

```
FFrameRate UKismetMathLibrary::MakeFrameRate(int32 Numerator,int32 Denominator)
```

AST · строки 961–970

```
964 Если (Denominator <= 0)
966   Записывает в Denominator значение 1
969 Возвращает FFrameRate(Numerator, Denominator)
```

<a id="sym-1330394"></a>

## UKismetMathLibrary::BreakFrameRate

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 972 · function

```
void UKismetMathLibrary::BreakFrameRate(const FFrameRate & InFrameRate,int32 & Numerator,int32 & Denominator)
```

AST · строки 972–976

```
974 Записывает в Numerator значение InFrameRate.Numerator
975 Записывает в Denominator значение InFrameRate.Denominator
```

<a id="sym-1330395"></a>

## UKismetMathLibrary::GetForwardVector

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 983 · function

```
FVector UKismetMathLibrary::GetForwardVector(FRotator InRot)
```

Возвращает результат InRot.Vector без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 983–986

```
985 Возвращает InRot.Vector()
```

<a id="sym-1330396"></a>

## UKismetMathLibrary::GetRightVector

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 988 · function

```
FVector UKismetMathLibrary::GetRightVector(FRotator InRot)
```

AST · строки 988–991

```
990 Возвращает FRotationMatrix(InRot).GetScaledAxis(EAxis::Y)
```

<a id="sym-1330397"></a>

## UKismetMathLibrary::GetUpVector

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 993 · function

```
FVector UKismetMathLibrary::GetUpVector(FRotator InRot)
```

AST · строки 993–996

```
995 Возвращает FRotationMatrix(InRot).GetScaledAxis(EAxis::Z)
```

<a id="sym-1330398"></a>

## UKismetMathLibrary::CreateVectorFromYawPitch

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 998 · function

```
FVector UKismetMathLibrary::CreateVectorFromYawPitch(float Yaw,float Pitch,float Length)
```

AST · строки 998–1007

```
1001 Объявляет — float CP, SP, CY, SY;
1002 Вызывает FMath::SinCos(&SP, &CP, FMath::DegreesToRadians(Pitch))
1003 Вызывает FMath::SinCos(&SY, &CY, FMath::DegreesToRadians(Yaw))
1004 Объявляет — FVector V = FVector(CP*CY, CP*SY, SP) * Length;
1006 Возвращает V
```

<a id="sym-1330399"></a>

## UKismetMathLibrary::GetYawPitchFromVector

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1009 · function

```
void UKismetMathLibrary::GetYawPitchFromVector(FVector InVec,float & Yaw,float & Pitch)
```

AST · строки 1009–1017

```
1011 Объявляет — FVector NormalizedVector = InVec.GetSafeNormal();
1013 Записывает в Yaw значение FMath::RadiansToDegrees(FMath::Atan2(NormalizedVector.Y, NormalizedVector.X))
1016 Записывает в Pitch значение FMath::RadiansToDegrees(FMath::Atan2(NormalizedVector.Z, FMath::Sqrt(NormalizedVector.X*NormalizedVector.X + NormalizedVector.Y*NormalizedVector.Y)))
```

<a id="sym-1330400"></a>

## UKismetMathLibrary::GetAzimuthAndElevation

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1019 · function

```
void UKismetMathLibrary::GetAzimuthAndElevation(FVector InDirection,const FTransform & ReferenceFrame,float & Azimuth,float & Elevation)
```

AST · строки 1019–1031

```
1021 Объявляет — FVector2D Result = FMath::GetAzimuthAndElevation ( InDirection.GetSafeNormal(), ReferenceFrame.GetUnitAxis(EAxis::X), ReferenceFrame.GetUnitAxis(EAxis::Y), ReferenceFrame.GetUnitAxis(EAxis::Z) );
1029 Записывает в Azimuth значение FMath::RadiansToDegrees(Result.X)
1030 Записывает в Elevation значение FMath::RadiansToDegrees(Result.Y)
```

<a id="sym-1330401"></a>

## UKismetMathLibrary::BreakRotIntoAxes

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1033 · function

```
void UKismetMathLibrary::BreakRotIntoAxes(const FRotator & InRot,FVector & X,FVector & Y,FVector & Z)
```

AST · строки 1033–1036

```
1035 Вызывает FRotationMatrix(InRot).GetScaledAxes(X, Y, Z)
```

<a id="sym-1330402"></a>

## UKismetMathLibrary::MakeRotationFromAxes

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1038 · function

```
FRotator UKismetMathLibrary::MakeRotationFromAxes(FVector Forward,FVector Right,FVector Up)
```

AST · строки 1038–1047

```
1040 Вызывает Forward.Normalize()
1041 Вызывает Right.Normalize()
1042 Вызывает Up.Normalize()
1044 Объявляет — FMatrix RotMatrix(Forward, Right, Up, FVector::ZeroVector);
1046 Возвращает RotMatrix.Rotator()
```

<a id="sym-1330403"></a>

## UKismetMathLibrary::FindRelativeLookAtRotation

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1049 · function

```
FRotator UKismetMathLibrary::FindRelativeLookAtRotation(const FTransform & StartTransform,const FVector & TargetLocation)
```

AST · строки 1049–1052

```
1051 Возвращает NormalizedDeltaRotator(FindLookAtRotation(StartTransform.GetLocation(), TargetLocation), StartTransform.GetRotation().Rotator())
```

<a id="sym-1330404"></a>

## UKismetMathLibrary::RandomIntegerFromStream

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1054 · function

```
int32 UKismetMathLibrary::RandomIntegerFromStream(const FRandomStream & Stream,int32 Max)
```

Возвращает результат Stream.RandHelper с аргументами Max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1054–1057

```
1056 Возвращает Stream.RandHelper(Max)
```

<a id="sym-1330405"></a>

## UKismetMathLibrary::RandomIntegerInRangeFromStream

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1059 · function

```
int32 UKismetMathLibrary::RandomIntegerInRangeFromStream(const FRandomStream & Stream,int32 Min,int32 Max)
```

Возвращает результат Stream.RandRange с аргументами Min, Max. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1059–1062

```
1061 Возвращает Stream.RandRange(Min, Max)
```

<a id="sym-1330406"></a>

## UKismetMathLibrary::InRange_IntInt

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1064 · function

```
bool UKismetMathLibrary::InRange_IntInt(int32 Value,int32 Min,int32 Max,bool InclusiveMin,bool InclusiveMax)
```

AST · строки 1064–1067

```
1066 Возвращает ((InclusiveMin ? (Value >= Min) : (Value > Min)) && (InclusiveMax ? (Value <= Max) : (Value < Max)))
```

<a id="sym-1330407"></a>

## UKismetMathLibrary::InRange_Int64Int64

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1069 · function

```
bool UKismetMathLibrary::InRange_Int64Int64(int64 Value,int64 Min,int64 Max,bool InclusiveMin,bool InclusiveMax)
```

AST · строки 1069–1072

```
1071 Возвращает ((InclusiveMin ? (Value >= Min) : (Value > Min)) && (InclusiveMax ? (Value <= Max) : (Value < Max)))
```

<a id="sym-1330408"></a>

## UKismetMathLibrary::RandomBoolFromStream

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1074 · function

```
bool UKismetMathLibrary::RandomBoolFromStream(const FRandomStream & Stream)
```

Возвращает результат Stream.RandBool без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1074–1077

```
1076 Возвращает Stream.RandBool()
```

<a id="sym-1330409"></a>

## UKismetMathLibrary::RandomFloatFromStream

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1079 · function

```
float UKismetMathLibrary::RandomFloatFromStream(const FRandomStream & Stream)
```

Возвращает результат Stream.FRand без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1079–1082

```
1081 Возвращает Stream.FRand()
```

<a id="sym-1330410"></a>

## UKismetMathLibrary::RandomFloatInRangeFromStream

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1084 · function

```
float UKismetMathLibrary::RandomFloatInRangeFromStream(const FRandomStream & Stream,float Min,float Max)
```

AST · строки 1084–1087

```
1086 Возвращает Min + (Max - Min) * RandomFloatFromStream(Stream)
```

<a id="sym-1330411"></a>

## UKismetMathLibrary::RandomUnitVectorFromStream

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1089 · function

```
FVector UKismetMathLibrary::RandomUnitVectorFromStream(const FRandomStream & Stream)
```

Возвращает результат Stream.VRand без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1089–1092

```
1091 Возвращает Stream.VRand()
```

<a id="sym-1330412"></a>

## UKismetMathLibrary::RandomPointInBoundingBoxFromStream

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1094 · function

```
FVector UKismetMathLibrary::RandomPointInBoundingBoxFromStream(const FRandomStream & Stream,const FVector Center,const FVector HalfSize)
```

AST · строки 1094–1099

```
1096 Объявляет — const FVector BoxMin = Center - HalfSize;
1097 Объявляет — const FVector BoxMax = Center + HalfSize;
1098 Возвращает Stream.RandPointInBox(FBox(BoxMin, BoxMax))
```

<a id="sym-1330413"></a>

## UKismetMathLibrary::RandomPointInBoundingBoxFromStream_Box

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1101 · function

```
FVector UKismetMathLibrary::RandomPointInBoundingBoxFromStream_Box(const FRandomStream & Stream,const FBox Box)
```

Возвращает результат Stream.RandPointInBox с аргументами Box. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1101–1104

```
1103 Возвращает Stream.RandPointInBox(Box)
```

<a id="sym-1330414"></a>

## UKismetMathLibrary::RandomRotatorFromStream

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1106 · function

```
FRotator UKismetMathLibrary::RandomRotatorFromStream(const FRandomStream & Stream,bool bRoll)
```

AST · строки 1106–1121

```
1108 Объявляет — FRotator RRot;
1109 Записывает в RRot.Yaw значение RandomFloatFromStream(Stream) * 360.f
1110 Записывает в RRot.Pitch значение RandomFloatFromStream(Stream) * 360.f
1112 Если (bRoll)
1114   Записывает в RRot.Roll значение RandomFloatFromStream(Stream) * 360.f
1116 Иначе
1118   Записывает в RRot.Roll значение 0
1120 Возвращает RRot
```

<a id="sym-1330415"></a>

## UKismetMathLibrary::ResetRandomStream

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1123 · function

```
void UKismetMathLibrary::ResetRandomStream(const FRandomStream & Stream)
```

Передаёт управление Stream.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1123–1126

```
1125 Вызывает Stream.Reset()
```

<a id="sym-1330416"></a>

## UKismetMathLibrary::SeedRandomStream

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1128 · function

```
void UKismetMathLibrary::SeedRandomStream(FRandomStream & Stream)
```

Передаёт управление Stream.GenerateNewSeed без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1128–1131

```
1130 Вызывает Stream.GenerateNewSeed()
```

<a id="sym-1330417"></a>

## UKismetMathLibrary::SetRandomStreamSeed

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1133 · function

```
void UKismetMathLibrary::SetRandomStreamSeed(FRandomStream & Stream,int32 NewSeed)
```

Передаёт управление Stream.Initialize с аргументами NewSeed. Сам вызов записан как отдельная инструкция.

AST · строки 1133–1136

```
1135 Вызывает Stream.Initialize(NewSeed)
```

<a id="sym-1330418"></a>

## UKismetMathLibrary::MinAreaRectangle

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1138 · function

```
void UKismetMathLibrary::MinAreaRectangle(class UObject * WorldContextObject,const TArray<FVector> & InPoints,const FVector & SampleSurfaceNormal,FVector & OutRectCenter,FRotator & OutRectRotation,float & OutRectLengthX,float & OutRectLengthY,bool bDebugDraw)
```

AST · строки 1138–1260

```
1141 Объявляет — const int32 InVertsNum = InPoints.Num();
1144 Если (InVertsNum == 0)
1146   Записывает в OutRectCenter значение FVector::ZeroVector
1147   Записывает в OutRectRotation значение FRotator::ZeroRotator
1148   Записывает в OutRectLengthX значение 0.0f
1149   Записывает в OutRectLengthY значение 0.0f
1150   Завершает вызов без значения
1154 Объявляет — FVector PlaneNormal = FVector::ZeroVector;
1155 Цикл — for (int32 Vert0 = InVertsNum - 1, Vert1 = 0; Vert1 < InVertsNum; Vert0 = Vert1++)
1157   Объявляет — const FVector& P0 = InPoints[Vert0];
1158   Объявляет — const FVector& P1 = InPoints[Vert1];
1159   Обновляет PlaneNormal.X операцией += с (P1.Y - P0.Y) * (P0.Z + P1.Z)
1160   Обновляет PlaneNormal.Y операцией += с (P1.Z - P0.Z) * (P0.X + P1.X)
1161   Обновляет PlaneNormal.Z операцией += с (P1.X - P0.X) * (P0.Y + P1.Y)
1163 Вызывает PlaneNormal.Normalize()
1164 Если ((PlaneNormal | SampleSurfaceNormal) < 0.f)
1166   Записывает в PlaneNormal значение -PlaneNormal
1170 Объявляет — const FMatrix SurfaceNormalMatrix = FRotationMatrix::MakeFromZX(PlaneNormal, FVector(1.f, 0.f, 0.f));
1171 Объявляет — TArray<FVector> TransformedVerts;
1172 Вызывает TransformedVerts.SetNumUninitialized(InVertsNum)
1173 Объявляет — const FMatrix InverseSurfaceNormalMatrix = SurfaceNormalMatrix.Inverse();
1174 Цикл — for (int32 Idx = 0; Idx < InVertsNum; ++Idx)
1176   Объявляет — const FVector TransformedVert = InverseSurfaceNormalMatrix.TransformVector(InPoints[Idx]);
1177   Записывает в TransformedVerts[Idx] значение {TransformedVert.X, TransformedVert.Y, 0.0f}
1181 Объявляет — TArray<int32> PolyVertIndices;
1182 Вызывает ConvexHull2D::ComputeConvexHullLegacy(TransformedVerts, PolyVertIndices)
1185 Объявляет — FVector Side0, Side1;
1186 Вызывает [&PolyVertIndices, &TransformedVerts, &OutRectCenter, &Side0, &Side1] { float MinArea = TNumericLimits<float>::Max(); for (int32 Idx0 = PolyVertIndices.Num() - 1, Idx1 = 0, Num = PolyVertIndices.Num(); Idx1 < Num; Idx0 = Idx1++) { const FVector Origin = TransformedVerts[PolyVertIndices[Idx0]]; const FVector U0 = (TransformedVerts[PolyVertIndices[Idx1]] - Origin).GetSafeNormal2D(); const FVector U1{-U0.Y, U0.X, 0.0f}; float MinU0 = 0.0f; float MaxU0 = 0.0f; float MaxU1 = 0.0f; for (int VertIdx = 0; VertIdx < Num; ++VertIdx) { const FVector D = TransformedVerts[PolyVertIndices[VertIdx]] - Origin; const float Dot0 = U0 | D; if (Dot0 < MinU0) { MinU0 = Dot0; } else if (Dot0 > MaxU0) { MaxU0 = Dot0; } const float Dot1 = U1 | D; if (Dot1 > MaxU1) { MaxU1 = Dot1; } } const float Side0Length = MaxU0 - MinU0; const float Side1Length = MaxU1; const float CurrentArea = Side0Length * Side1Length; if (CurrentArea < MinArea) { MinArea = CurrentArea; Side0 = U0 * Side0Length; Side1 = U1 * Side1Length; OutRectCenter = Origin + ((MinU0 + MaxU0) / 2.0f) * U0 + (MaxU1 / 2.0f) * U1; } } }()
1233 Записывает в Side0 значение SurfaceNormalMatrix.TransformVector(Side0)
1234 Записывает в Side1 значение SurfaceNormalMatrix.TransformVector(Side1)
1235 Записывает в OutRectCenter значение SurfaceNormalMatrix.TransformPosition(OutRectCenter)
1236 Записывает в OutRectRotation значение FRotationMatrix::MakeFromZX(PlaneNormal, Side0).Rotator()
1237 Записывает в OutRectLengthX значение Side0.Length()
1238 Записывает в OutRectLengthY значение Side1.Length()
1240 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
1241   Если (bDebugDraw)
1243     Если (const UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
1245       Вызывает DrawDebugSphere(World, OutRectCenter, 10.0f, 12, FColor::Yellow, true)
1246       Вызывает DrawDebugCoordinateSystem(World, OutRectCenter, OutRectRotation, 50.0f, true)
1248       Объявляет — auto DrawLine = [World, &OutRectCenter, &Side0, &Side1](float A, float B, float C, float D) { DrawDebugLine(World, OutRectCenter + A * Side0 + B * Side1, OutRectCenter + C * Side0 + D * Side1, FColor::Blue, true, -1, 0, 1.0f); };
1253       Вызывает DrawLine(-0.5f, -0.5f, 0.5f, -0.5f)
1254       Вызывает DrawLine( 0.5f, -0.5f, 0.5f, 0.5f)
1255       Вызывает DrawLine( 0.5f, 0.5f, -0.5f, 0.5f)
1256       Вызывает DrawLine(-0.5f, 0.5f, -0.5f, -0.5f)
```

<a id="sym-1330419"></a>

## UKismetMathLibrary::MinAreaRectangle::__anonaea65f240102

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1187 · function

```
UKismetMathLibrary::MinAreaRectangle::__anonaea65f240102
```

Лямбда AST · строки 1187–1231

```
1186 Захват лямбды — [&PolyVertIndices, &TransformedVerts, &OutRectCenter, &Side0, &Side1]
1188 Объявляет — float MinArea = TNumericLimits<float>::Max();
1190 Цикл — for (int32 Idx0 = PolyVertIndices.Num() - 1, Idx1 = 0, Num = PolyVertIndices.Num(); Idx1 < Num; Idx0 = Idx1++)
1192   Объявляет — const FVector Origin = TransformedVerts[PolyVertIndices[Idx0]];
1193   Объявляет — const FVector U0 = (TransformedVerts[PolyVertIndices[Idx1]] - Origin).GetSafeNormal2D();
1194   Объявляет — const FVector U1{-U0.Y, U0.X, 0.0f};
1196   Объявляет — float MinU0 = 0.0f;
1197   Объявляет — float MaxU0 = 0.0f;
1198   Объявляет — float MaxU1 = 0.0f;
1200   Цикл — for (int VertIdx = 0; VertIdx < Num; ++VertIdx)
1202     Объявляет — const FVector D = TransformedVerts[PolyVertIndices[VertIdx]] - Origin;
1203     Объявляет — const float Dot0 = U0 | D;
1204     Если (Dot0 < MinU0)
1206       Записывает в MinU0 значение Dot0
1208     Иначе
1208       Если (Dot0 > MaxU0)
1210         Записывает в MaxU0 значение Dot0
1213     Объявляет — const float Dot1 = U1 | D;
1214     Если (Dot1 > MaxU1)
1216       Записывает в MaxU1 значение Dot1
1220   Объявляет — const float Side0Length = MaxU0 - MinU0;
1221   Объявляет — const float Side1Length = MaxU1;
1222   Объявляет — const float CurrentArea = Side0Length * Side1Length;
1223   Если (CurrentArea < MinArea)
1225     Записывает в MinArea значение CurrentArea
1226     Записывает в Side0 значение U0 * Side0Length
1227     Записывает в Side1 значение U1 * Side1Length
1228     Записывает в OutRectCenter значение Origin + ((MinU0 + MaxU0) / 2.0f) * U0 + (MaxU1 / 2.0f) * U1
```

<a id="sym-1330420"></a>

## UKismetMathLibrary::MinAreaRectangle::__anonaea65f240202

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1249 · function

```
UKismetMathLibrary::MinAreaRectangle::__anonaea65f240202(float A, float B, float C, float D)
```

Лямбда AST · строки 1249–1251

```
1248 Захват лямбды — [World, &OutRectCenter, &Side0, &Side1]
1250 Вызывает DrawDebugLine(World, OutRectCenter + A * Side0 + B * Side1, OutRectCenter + C * Side0 + D * Side1, FColor::Blue, true, -1, 0, 1.0f)
```

<a id="sym-1330421"></a>

## UKismetMathLibrary::IsPointInBox

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1262 · function

```
bool UKismetMathLibrary::IsPointInBox(FVector Point,FVector BoxOrigin,FVector BoxExtent)
```

AST · строки 1262–1266

```
1264 Объявляет — const FBox Box(BoxOrigin - BoxExtent, BoxOrigin + BoxExtent);
1265 Возвращает Box.IsInsideOrOn(Point)
```

<a id="sym-1330422"></a>

## UKismetMathLibrary::IsPointInBox_Box

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1268 · function

```
bool UKismetMathLibrary::IsPointInBox_Box(FVector Point,FBox Box)
```

Возвращает результат Box.IsInsideOrOn с аргументами Point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1268–1271

```
1270 Возвращает Box.IsInsideOrOn(Point)
```

<a id="sym-1330423"></a>

## UKismetMathLibrary::MakeBoxWithOrigin

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1273 · function

```
FBox UKismetMathLibrary::MakeBoxWithOrigin(const FVector & Origin,const FVector & Extent)
```

Возвращает результат FBox::BuildAABB с аргументами Origin, Extent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1273–1276

```
1275 Возвращает FBox::BuildAABB(Origin, Extent)
```

<a id="sym-1330424"></a>

## UKismetMathLibrary::MakeOrientedBox

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1278 · function

```
FOrientedBox UKismetMathLibrary::MakeOrientedBox(FVector Origin,FRotator Orientation,FVector Extent)
```

AST · строки 1278–1287

```
1280 Объявляет — FOrientedBox ToRet;
1281 Записывает в ToRet.Center значение Origin
1282 Вызывает GetAxes(Orientation, ToRet.AxisX, ToRet.AxisY, ToRet.AxisZ)
1283 Записывает в ToRet.ExtentX значение Extent.X
1284 Записывает в ToRet.ExtentY значение Extent.Y
1285 Записывает в ToRet.ExtentZ значение Extent.Z
1286 Возвращает ToRet
```

<a id="sym-1330425"></a>

## UKismetMathLibrary::Box_IsInside

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1289 · function

```
bool UKismetMathLibrary::Box_IsInside(const FBox & InnerTest,const FBox & OuterTest)
```

Возвращает результат OuterTest.IsInside с аргументами InnerTest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1289–1292

```
1291 Возвращает OuterTest.IsInside(InnerTest)
```

<a id="sym-1330426"></a>

## UKismetMathLibrary::Box_IsInsideOrOn

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1294 · function

```
bool UKismetMathLibrary::Box_IsInsideOrOn(const FBox & InnerTest,const FBox & OuterTest)
```

Возвращает результат OuterTest.IsInsideOrOn с аргументами InnerTest. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1294–1297

```
1296 Возвращает OuterTest.IsInsideOrOn(InnerTest)
```

<a id="sym-1330427"></a>

## UKismetMathLibrary::Box_IsPointInside

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1299 · function

```
bool UKismetMathLibrary::Box_IsPointInside(const FBox & Box,const FVector & Point)
```

Возвращает результат Box.IsInside с аргументами Point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1299–1302

```
1301 Возвращает Box.IsInside(Point)
```

<a id="sym-1330428"></a>

## UKismetMathLibrary::Box_Intersects

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1304 · function

```
bool UKismetMathLibrary::Box_Intersects(const FBox & A,const FBox & B)
```

Возвращает результат A.Intersect с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1304–1307

```
1306 Возвращает A.Intersect(B)
```

<a id="sym-1330429"></a>

## UKismetMathLibrary::Box_ExpandBy

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1309 · function

```
FBox UKismetMathLibrary::Box_ExpandBy(const FBox & Box,const FVector & Negative,const FVector & Positive)
```

Возвращает результат Box.ExpandBy с аргументами Negative, Positive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1309–1312

```
1311 Возвращает Box.ExpandBy(Negative, Positive)
```

<a id="sym-1330430"></a>

## UKismetMathLibrary::Box_Overlap

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1314 · function

```
FBox UKismetMathLibrary::Box_Overlap(const FBox & A,const FBox & B)
```

Возвращает результат A.Overlap с аргументами B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1314–1317

```
1316 Возвращает A.Overlap(B)
```

<a id="sym-1330431"></a>

## UKismetMathLibrary::Box_GetClosestPointTo

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1319 · function

```
FVector UKismetMathLibrary::Box_GetClosestPointTo(const FBox & Box,const FVector & Point)
```

Возвращает результат Box.GetClosestPointTo с аргументами Point. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1319–1322

```
1321 Возвращает Box.GetClosestPointTo(Point)
```

<a id="sym-1330432"></a>

## UKismetMathLibrary::GetBoxVolume

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1324 · function

```
double UKismetMathLibrary::GetBoxVolume(const FBox & InBox)
```

Возвращает результат InBox.GetVolume без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1324–1327

```
1326 Возвращает InBox.GetVolume()
```

<a id="sym-1330433"></a>

## UKismetMathLibrary::GetBoxSize

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1329 · function

```
FVector UKismetMathLibrary::GetBoxSize(const FBox & InBox)
```

Возвращает результат InBox.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1329–1332

```
1331 Возвращает InBox.GetSize()
```

<a id="sym-1330434"></a>

## UKismetMathLibrary::GetBoxCenter

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1334 · function

```
FVector UKismetMathLibrary::GetBoxCenter(const FBox & InBox)
```

Возвращает результат InBox.GetCenter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1334–1337

```
1336 Возвращает InBox.GetCenter()
```

<a id="sym-1330435"></a>

## UKismetMathLibrary::IsPointInBoxWithTransform

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1339 · function

```
bool UKismetMathLibrary::IsPointInBoxWithTransform(FVector Point,const FTransform & BoxWorldTransform,FVector BoxExtent)
```

AST · строки 1339–1346

```
1342 Объявляет — const FVector PointInComponentSpace = BoxWorldTransform.InverseTransformPosition(Point);
1344 Объявляет — const FBox Box(-BoxExtent, BoxExtent);
1345 Возвращает Box.IsInsideOrOn(PointInComponentSpace)
```

<a id="sym-1330436"></a>

## UKismetMathLibrary::IsPointInBoxWithTransform_Box

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1348 · function

```
bool UKismetMathLibrary::IsPointInBoxWithTransform_Box(FVector Point,const FTransform & BoxWorldTransform,FBox Box)
```

AST · строки 1348–1355

```
1351 Объявляет — const FVector PointInComponentSpace = BoxWorldTransform.InverseTransformPosition(Point);
1353 Записывает в Box значение Box.MoveTo(PointInComponentSpace)
1354 Возвращает Box.IsInsideOrOn(PointInComponentSpace)
```

<a id="sym-1330437"></a>

## UKismetMathLibrary::GetSlopeDegreeAngles

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1357 · function

```
void UKismetMathLibrary::GetSlopeDegreeAngles(const FVector & MyRightYAxis,const FVector & FloorNormal,const FVector & UpVector,float & OutSlopePitchDegreeAngle,float & OutSlopeRollDegreeAngle)
```

AST · строки 1357–1365

```
1359 Объявляет — const FVector FloorZAxis = FloorNormal;
1360 Объявляет — const FVector FloorXAxis = MyRightYAxis ^ FloorZAxis;
1361 Объявляет — const FVector FloorYAxis = FloorZAxis ^ FloorXAxis;
1363 Записывает в OutSlopePitchDegreeAngle значение 90.f - FMath::RadiansToDegrees(FMath::Acos(FloorXAxis | UpVector))
1364 Записывает в OutSlopeRollDegreeAngle значение 90.f - FMath::RadiansToDegrees(FMath::Acos(FloorYAxis | UpVector))
```

<a id="sym-1330438"></a>

## UKismetMathLibrary::LinePlaneIntersection

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1367 · function

```
bool UKismetMathLibrary::LinePlaneIntersection(const FVector & LineStart,const FVector & LineEnd,const FPlane & APlane,float & T,FVector & Intersection)
```

AST · строки 1367–1392

```
1369 Объявляет — FVector RayDir = LineEnd - LineStart;
1372 Если ((RayDir | APlane) == 0.0f)
1374   Записывает в T значение -1.0f
1375   Записывает в Intersection значение FVector::ZeroVector
1376   Возвращает false
1379 Записывает в T значение ((APlane.W - (LineStart | APlane)) / (RayDir | APlane))
1382 Если (T < 0.0f || T > 1.0f)
1384   Записывает в Intersection значение FVector::ZeroVector
1385   Возвращает false
1389 Записывает в Intersection значение LineStart + RayDir * T
1391 Возвращает true
```

<a id="sym-1330439"></a>

## UKismetMathLibrary::LinePlaneIntersection_OriginNormal

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1394 · function

```
bool UKismetMathLibrary::LinePlaneIntersection_OriginNormal(const FVector & LineStart,const FVector & LineEnd,FVector PlaneOrigin,FVector PlaneNormal,float & T,FVector & Intersection)
```

AST · строки 1394–1419

```
1396 Объявляет — FVector RayDir = LineEnd - LineStart;
1399 Если ((RayDir | PlaneNormal) == 0.0f)
1401   Записывает в T значение -1.0f
1402   Записывает в Intersection значение FVector::ZeroVector
1403   Возвращает false
1406 Записывает в T значение (((PlaneOrigin - LineStart) | PlaneNormal) / (RayDir | PlaneNormal))
1409 Если (T < 0.0f || T > 1.0f)
1411   Записывает в Intersection значение FVector::ZeroVector
1412   Возвращает false
1416 Записывает в Intersection значение LineStart + RayDir * T
1418 Возвращает true
```

<a id="sym-1330440"></a>

## UKismetMathLibrary::BreakRandomStream

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1421 · function

```
void UKismetMathLibrary::BreakRandomStream(const FRandomStream & InRandomStream,int32 & InitialSeed)
```

AST · строки 1421–1424

```
1423 Записывает в InitialSeed значение InRandomStream.GetInitialSeed()
```

<a id="sym-1330441"></a>

## UKismetMathLibrary::MakeRandomStream

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1426 · function

```
FRandomStream UKismetMathLibrary::MakeRandomStream(int32 InitialSeed)
```

Возвращает результат FRandomStream с аргументами InitialSeed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1426–1429

```
1428 Возвращает FRandomStream(InitialSeed)
```

<a id="sym-1330442"></a>

## UKismetMathLibrary::MakeRandomStreamFromLocation

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1431 · function

```
FRandomStream UKismetMathLibrary::MakeRandomStreamFromLocation(const FVector & Location,float DistanceInterval,bool bIncludeZ)
```

AST · строки 1431–1458

```
1433 Объявляет — uint32 Seed = GetTypeHash(DistanceInterval);
1434 Если (FMath::IsNearlyZero(DistanceInterval))
1436   Записывает в Seed значение HashCombine(Seed, GetTypeHash(Location.X))
1437   Записывает в Seed значение HashCombine(Seed, GetTypeHash(Location.Y))
1438   Если (bIncludeZ)
1440     Записывает в Seed значение HashCombine(Seed, GetTypeHash(Location.Z))
1443 Иначе
1445   Объявляет — FVector GridLocation = Location / DistanceInterval;
1446   Объявляет — const int32 X = static_cast<int32>(GridLocation.X);
1447   Объявляет — const int32 Y = static_cast<int32>(GridLocation.Y);
1448   Записывает в Seed значение HashCombine(Seed, GetTypeHash(X))
1449   Записывает в Seed значение HashCombine(Seed, GetTypeHash(Y))
1450   Если (bIncludeZ)
1452     Объявляет — const int32 Z = static_cast<int32>(GridLocation.Z);
1453     Записывает в Seed значение HashCombine(Seed, GetTypeHash(Z))
1457 Возвращает FRandomStream(Seed)
```

<a id="sym-1330443"></a>

## UKismetMathLibrary::RandomUnitVectorInConeInRadiansFromStream

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1460 · function

```
FVector UKismetMathLibrary::RandomUnitVectorInConeInRadiansFromStream(const FRandomStream & Stream,const FVector & ConeDir,float ConeHalfAngleInRadians)
```

Возвращает результат Stream.VRandCone с аргументами ConeDir, ConeHalfAngleInRadians. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1460–1463

```
1462 Возвращает Stream.VRandCone(ConeDir, ConeHalfAngleInRadians)
```

<a id="sym-1330444"></a>

## UKismetMathLibrary::RandomUnitVectorInEllipticalConeInRadiansFromStream

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1465 · function

```
FVector UKismetMathLibrary::RandomUnitVectorInEllipticalConeInRadiansFromStream(const FRandomStream & Stream,const FVector & ConeDir,float MaxYawInRadians,float MaxPitchInRadians)
```

Возвращает результат Stream.VRandCone с аргументами ConeDir, MaxYawInRadians, MaxPitchInRadians. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1465–1468

```
1467 Возвращает Stream.VRandCone(ConeDir, MaxYawInRadians, MaxPitchInRadians)
```

<a id="sym-1330445"></a>

## UKismetMathLibrary::PerlinNoise1D

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1470 · function

```
float UKismetMathLibrary::PerlinNoise1D(const float Value)
```

Возвращает результат FMath::PerlinNoise1D с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1470–1473

```
1472 Возвращает FMath::PerlinNoise1D(Value)
```

<a id="sym-1330446"></a>

## UKismetMathLibrary::WeightedMovingAverage_Float

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1475 · function

```
float UKismetMathLibrary::WeightedMovingAverage_Float(float CurrentSample,float PreviousSample,float Weight)
```

Возвращает результат FMath::WeightedMovingAverage с аргументами CurrentSample, PreviousSample, Weight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1475–1478

```
1477 Возвращает FMath::WeightedMovingAverage(CurrentSample, PreviousSample, Weight)
```

<a id="sym-1330447"></a>

## UKismetMathLibrary::WeightedMovingAverage_FVector

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1480 · function

```
FVector UKismetMathLibrary::WeightedMovingAverage_FVector(FVector CurrentSample,FVector PreviousSample,float Weight)
```

AST · строки 1480–1487

```
1482 Объявляет — FVector OutVector;
1483 Записывает в OutVector.X значение FMath::WeightedMovingAverage<FVector::FReal>(CurrentSample.X, PreviousSample.X, Weight)
1484 Записывает в OutVector.Y значение FMath::WeightedMovingAverage<FVector::FReal>(CurrentSample.Y, PreviousSample.Y, Weight)
1485 Записывает в OutVector.Z значение FMath::WeightedMovingAverage<FVector::FReal>(CurrentSample.Z, PreviousSample.Z, Weight)
1486 Возвращает OutVector
```

<a id="sym-1330448"></a>

## UKismetMathLibrary::WeightedMovingAverage_FRotator

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1489 · function

```
FRotator UKismetMathLibrary::WeightedMovingAverage_FRotator(FRotator CurrentSample,FRotator PreviousSample,float Weight)
```

AST · строки 1489–1496

```
1491 Объявляет — FRotator OutRotator;
1492 Записывает в OutRotator.Yaw значение FMath::Clamp(FMath::WeightedMovingAverage<FRotator::FReal>(CurrentSample.Yaw, PreviousSample.Yaw, Weight), -180.f, 180.f)
1493 Записывает в OutRotator.Pitch значение FMath::Clamp(FMath::WeightedMovingAverage<FRotator::FReal>(CurrentSample.Pitch, PreviousSample.Pitch, Weight), -180.f, 180.f)
1494 Записывает в OutRotator.Roll значение FMath::Clamp(FMath::WeightedMovingAverage<FRotator::FReal>(CurrentSample.Roll, PreviousSample.Roll, Weight), -180.f, 180.f)
1495 Возвращает OutRotator
```

<a id="sym-1330449"></a>

## UKismetMathLibrary::DynamicWeightedMovingAverage_Float

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1498 · function

```
float UKismetMathLibrary::DynamicWeightedMovingAverage_Float(float CurrentSample,float PreviousSample,float MaxDistance,float MinWeight,float MaxWeight)
```

Возвращает результат FMath::DynamicWeightedMovingAverage с аргументами CurrentSample, PreviousSample, MaxDistance, MinWeight, MaxWeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1498–1501

```
1500 Возвращает FMath::DynamicWeightedMovingAverage(CurrentSample, PreviousSample, MaxDistance, MinWeight, MaxWeight)
```

<a id="sym-1330450"></a>

## UKismetMathLibrary::DynamicWeightedMovingAverage_FVector

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1503 · function

```
FVector UKismetMathLibrary::DynamicWeightedMovingAverage_FVector(FVector CurrentSample,FVector PreviousSample,float MaxDistance,float MinWeight,float MaxWeight)
```

AST · строки 1503–1510

```
1505 Объявляет — FVector OutVector;
1506 Записывает в OutVector.X значение FMath::DynamicWeightedMovingAverage<FVector::FReal>(CurrentSample.X, PreviousSample.X, MaxDistance, MinWeight, MaxWeight)
1507 Записывает в OutVector.Y значение FMath::DynamicWeightedMovingAverage<FVector::FReal>(CurrentSample.Y, PreviousSample.Y, MaxDistance, MinWeight, MaxWeight)
1508 Записывает в OutVector.Z значение FMath::DynamicWeightedMovingAverage<FVector::FReal>(CurrentSample.Z, PreviousSample.Z, MaxDistance, MinWeight, MaxWeight)
1509 Возвращает OutVector
```

<a id="sym-1330451"></a>

## UKismetMathLibrary::DynamicWeightedMovingAverage_FRotator

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1512 · function

```
FRotator UKismetMathLibrary::DynamicWeightedMovingAverage_FRotator(FRotator CurrentSample,FRotator PreviousSample,float MaxDistance,float MinWeight,float MaxWeight)
```

AST · строки 1512–1519

```
1514 Объявляет — FRotator OutRotator;
1515 Записывает в OutRotator.Yaw значение FMath::Clamp(FMath::DynamicWeightedMovingAverage<FRotator::FReal>(CurrentSample.Yaw, PreviousSample.Yaw, MaxDistance, MinWeight, MaxWeight), -180.f, 180.f)
1516 Записывает в OutRotator.Pitch значение FMath::Clamp(FMath::DynamicWeightedMovingAverage<FRotator::FReal>(CurrentSample.Pitch, PreviousSample.Pitch, MaxDistance, MinWeight, MaxWeight), -180.f, 180.f)
1517 Записывает в OutRotator.Roll значение FMath::Clamp(FMath::DynamicWeightedMovingAverage<FRotator::FReal>(CurrentSample.Roll, PreviousSample.Roll, MaxDistance, MinWeight, MaxWeight), -180.f, 180.f)
1518 Возвращает OutRotator
```

<a id="sym-1330452"></a>

## UKismetMathLibrary::Convert1DTo2D

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1521 · function

```
FIntPoint UKismetMathLibrary::Convert1DTo2D(int32 Index1D,int32 XSize)
```

AST · строки 1521–1539

```
1523 Если (Index1D < 0)
1525   Вызывает FFrame::KismetExecutionMessage(TEXT("Index1D must be non-negative: Convert1DTo2D"), ELogVerbosity::Warning, InvalidIndexConversionParameterWarning)
1526   Возвращает FIntPoint::ZeroValue
1529 Если (XSize <= 0)
1531   Вызывает FFrame::KismetExecutionMessage(TEXT("XSize must be positive: Convert1DTo2D"), ELogVerbosity::Warning, InvalidIndexConversionParameterWarning)
1532   Возвращает FIntPoint::ZeroValue
1535 Объявляет — int32 X = Index1D % XSize;
1536 Объявляет — int32 Y = Index1D / XSize;
1538 Возвращает FIntPoint{ X,Y }
```

<a id="sym-1330453"></a>

## UKismetMathLibrary::Convert1DTo3D

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1541 · function

```
FIntVector UKismetMathLibrary::Convert1DTo3D(int32 Index1D,int32 XSize,int32 YSize)
```

AST · строки 1541–1560

```
1543 Если (Index1D < 0)
1545   Вызывает FFrame::KismetExecutionMessage(TEXT("Index1D must be non-negative: Convert1DTo3D"), ELogVerbosity::Warning, InvalidIndexConversionParameterWarning)
1546   Возвращает FIntVector::ZeroValue
1549 Если (XSize <= 0 || YSize <= 0)
1551   Вызывает FFrame::KismetExecutionMessage(TEXT("XSize and YSize must be positive: Convert1DTo3D"), ELogVerbosity::Warning, InvalidIndexConversionParameterWarning)
1552   Возвращает FIntVector::ZeroValue
1555 Объявляет — int32 X = Index1D % XSize;
1556 Объявляет — int32 Y = (Index1D / XSize) % YSize;
1557 Объявляет — int32 Z = (Index1D / (XSize * YSize));
1559 Возвращает FIntVector{ X, Y, Z }
```

<a id="sym-1330454"></a>

## UKismetMathLibrary::Convert2DTo1D

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1562 · function

```
int32 UKismetMathLibrary::Convert2DTo1D(const FIntPoint & Index2D,int32 XSize)
```

AST · строки 1562–1583

```
1564 Объявляет — const bool bInvalidBounds = Index2D.X < 0 || Index2D.X >= XSize || Index2D.Y < 0 ;
1570 Если (bInvalidBounds)
1572   Вызывает FFrame::KismetExecutionMessage(TEXT("Index2D out of bounds: Convert2DTo1D"), ELogVerbosity::Warning, InvalidIndexConversionParameterWarning)
1573   Возвращает 0
1576 Если (XSize <= 0)
1578   Вызывает FFrame::KismetExecutionMessage(TEXT("XSize must be positive: Convert2DTo1D"), ELogVerbosity::Warning, InvalidIndexConversionParameterWarning)
1579   Возвращает 0
1582 Возвращает Index2D.X + (Index2D.Y * XSize)
```

<a id="sym-1330455"></a>

## UKismetMathLibrary::Convert3DTo1D

Source/Runtime/Engine/Private/KismetMathLibrary.cpp, строка 1585 · function

```
int32 UKismetMathLibrary::Convert3DTo1D(const FIntVector & Index3D,int32 XSize,int32 YSize)
```

AST · строки 1585–1608

```
1587 Объявляет — const bool bInvalidBounds = Index3D.X < 0 || Index3D.X >= XSize || Index3D.Y < 0 || Index3D.Y >= YSize || Index3D.Z < 0 ;
1595 Если (bInvalidBounds)
1597   Вызывает FFrame::KismetExecutionMessage(TEXT("Index3D out of bounds: Convert3DTo1D"), ELogVerbosity::Warning, InvalidIndexConversionParameterWarning)
1598   Возвращает 0
1601 Если (XSize <= 0 || YSize <= 0)
1603   Вызывает FFrame::KismetExecutionMessage(TEXT("XSize and YSize must be positive: Convert3DTo1D"), ELogVerbosity::Warning, InvalidIndexConversionParameterWarning)
1604   Возвращает 0
1607 Возвращает Index3D.X + (Index3D.Y * XSize) + (Index3D.Z * XSize * YSize)
```

<a id="sym-1330456"></a>

## UKismetNodeHelperLibrary::UKismetNodeHelperLibrary

Source/Runtime/Engine/Private/KismetNodeHelperLibrary.cpp, строка 9 · function

```
UKismetNodeHelperLibrary::UKismetNodeHelperLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–12

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-1330457"></a>

## UKismetNodeHelperLibrary::BitIsMarked

Source/Runtime/Engine/Private/KismetNodeHelperLibrary.cpp, строка 14 · function

```
bool UKismetNodeHelperLibrary::BitIsMarked(int32 Data,int32 Index)
```

AST · строки 14–21

```
16 Если (Index < 32)
18   Возвращает ((1 << Index) & Data) > 0
20 Возвращает false
```

<a id="sym-1330458"></a>

## UKismetNodeHelperLibrary::MarkBit

Source/Runtime/Engine/Private/KismetNodeHelperLibrary.cpp, строка 23 · function

```
void UKismetNodeHelperLibrary::MarkBit(int32 & Data,int32 Index)
```

AST · строки 23–29

```
25 Если (Index < 32)
27   Обновляет Data операцией |= с (1 << Index)
```

<a id="sym-1330459"></a>

## UKismetNodeHelperLibrary::ClearBit

Source/Runtime/Engine/Private/KismetNodeHelperLibrary.cpp, строка 31 · function

```
void UKismetNodeHelperLibrary::ClearBit(int32 & Data,int32 Index)
```

AST · строки 31–37

```
33 Если (Index < 32)
35   Обновляет Data операцией &= с ~(1 << Index)
```

<a id="sym-1330460"></a>

## UKismetNodeHelperLibrary::ClearAllBits

Source/Runtime/Engine/Private/KismetNodeHelperLibrary.cpp, строка 39 · function

```
void UKismetNodeHelperLibrary::ClearAllBits(int32 & Data)
```

Выполняет присваивание Data из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–42

```
41 Записывает в Data значение 0
```

<a id="sym-1330461"></a>

## UKismetNodeHelperLibrary::HasUnmarkedBit

Source/Runtime/Engine/Private/KismetNodeHelperLibrary.cpp, строка 44 · function

```
bool UKismetNodeHelperLibrary::HasUnmarkedBit(int32 Data,int32 NumBits)
```

AST · строки 44–57

```
46 Если (NumBits < 32)
48   Цикл — for (int32 Idx = 0; Idx < NumBits; Idx++)
50     Если (!BitIsMarked(Data, Idx))
52       Возвращает true
56 Возвращает false
```

<a id="sym-1330462"></a>

## UKismetNodeHelperLibrary::HasMarkedBit

Source/Runtime/Engine/Private/KismetNodeHelperLibrary.cpp, строка 59 · function

```
bool UKismetNodeHelperLibrary::HasMarkedBit(int32 Data,int32 NumBits)
```

AST · строки 59–72

```
61 Если (NumBits < 32)
63   Цикл — for (int32 Idx = 0; Idx < NumBits; Idx++)
65     Если (BitIsMarked(Data, Idx))
67       Возвращает true
71 Возвращает false
```

<a id="sym-1330463"></a>

## UKismetNodeHelperLibrary::GetUnmarkedBit

Source/Runtime/Engine/Private/KismetNodeHelperLibrary.cpp, строка 74 · function

```
int32 UKismetNodeHelperLibrary::GetUnmarkedBit(int32 Data,int32 StartIdx,int32 NumBits,bool bRandom)
```

AST · строки 74–84

```
76 Если (bRandom)
78   Возвращает GetRandomUnmarkedBit(Data, StartIdx, NumBits)
80 Иначе
82   Возвращает GetFirstUnmarkedBit(Data, StartIdx, NumBits)
```

<a id="sym-1330464"></a>

## UKismetNodeHelperLibrary::GetRandomUnmarkedBit

Source/Runtime/Engine/Private/KismetNodeHelperLibrary.cpp, строка 86 · function

```
int32 UKismetNodeHelperLibrary::GetRandomUnmarkedBit(int32 Data,int32 StartIdx,int32 NumBits)
```

AST · строки 86–117

```
88 Если (NumBits < 32)
90   Если (HasUnmarkedBit(Data, NumBits))
92     Объявляет — int32 Idx;
93     Если (StartIdx >= 0 && StartIdx < NumBits)
95       Записывает в Idx значение StartIdx
97     Иначе
99       Записывает в Idx значение FMath::RandRange(0, NumBits-1)
102     Тело цикла — do
104       Если (((1 << Idx) & Data) == 0)
106         Обновляет Data операцией |= с (1 << Idx)
107         Возвращает Idx
110       Записывает в Idx значение FMath::RandRange(0, NumBits-1)
102     Условие продолжения — (1)
116 Возвращает INDEX_NONE
```

<a id="sym-1330465"></a>

## UKismetNodeHelperLibrary::GetFirstUnmarkedBit

Source/Runtime/Engine/Private/KismetNodeHelperLibrary.cpp, строка 119 · function

```
int32 UKismetNodeHelperLibrary::GetFirstUnmarkedBit(int32 Data,int32 StartIdx,int32 NumBits)
```

AST · строки 119–145

```
121 Если (NumBits < 32)
123   Если (HasUnmarkedBit(Data, NumBits))
125     Объявляет — int32 Idx = 0;
126     Если (StartIdx >= 0 && StartIdx < NumBits)
128       Записывает в Idx значение StartIdx
131     Тело цикла — do
133       Если (((1 << Idx) & Data) == 0)
135         Обновляет Data операцией |= с (1 << Idx)
136         Возвращает Idx
138       Записывает в Idx значение (Idx + 1) % NumBits
131     Условие продолжения — (1)
144 Возвращает INDEX_NONE
```

<a id="sym-1330466"></a>

## UKismetNodeHelperLibrary::GetEnumeratorName

Source/Runtime/Engine/Private/KismetNodeHelperLibrary.cpp, строка 147 · function

```
FName UKismetNodeHelperLibrary::GetEnumeratorName(const UEnum * Enum,uint8 EnumeratorValue)
```

AST · строки 147–150

```
149 Возвращает (nullptr != Enum) ? Enum->GetNameByValue(EnumeratorValue) : NAME_None
```

<a id="sym-1330467"></a>

## UKismetNodeHelperLibrary::GetEnumeratorUserFriendlyName

Source/Runtime/Engine/Private/KismetNodeHelperLibrary.cpp, строка 152 · function

```
FString UKismetNodeHelperLibrary::GetEnumeratorUserFriendlyName(const UEnum * Enum,uint8 EnumeratorValue)
```

AST · строки 152–160

```
154 Если (nullptr != Enum)
156   Возвращает Enum->GetValueOrBitfieldAsDisplayNameText(EnumeratorValue).ToString()
159 Возвращает FName().ToString()
```

<a id="sym-1330468"></a>

## UKismetNodeHelperLibrary::GetValidValue

Source/Runtime/Engine/Private/KismetNodeHelperLibrary.cpp, строка 162 · function

```
uint8 UKismetNodeHelperLibrary::GetValidValue(const UEnum * Enum,uint8 EnumeratorValue)
```

AST · строки 162–173

```
164 Если (ensureAsRuntimeWarning(Enum != nullptr))
166   Если (Enum->IsValidEnumValueOrBitfield(EnumeratorValue))
168     Возвращает EnumeratorValue
170   Возвращает Enum->GetMaxEnumValue()
172 Возвращает INDEX_NONE
```

<a id="sym-1330469"></a>

## UKismetNodeHelperLibrary::GetEnumeratorValueFromIndex

Source/Runtime/Engine/Private/KismetNodeHelperLibrary.cpp, строка 175 · function

```
uint8 UKismetNodeHelperLibrary::GetEnumeratorValueFromIndex(const UEnum * Enum,uint8 EnumeratorIndex)
```

AST · строки 175–182

```
177 Если (NULL != Enum)
179   Возвращает Enum->GetValueByIndex(EnumeratorIndex)
181 Возвращает INDEX_NONE
```

<a id="sym-1330470"></a>

## UKismetRenderingLibrary::UKismetRenderingLibrary

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 50 · function

```
UKismetRenderingLibrary::UKismetRenderingLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 50–53

```
51 Инициализирует — : Super(ObjectInitializer)
52 Пустое тело функции.
```

<a id="sym-1330471"></a>

## UKismetRenderingLibrary::ClearRenderTarget2D

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 55 · function

```
void UKismetRenderingLibrary::ClearRenderTarget2D(UObject * WorldContextObject,UTextureRenderTarget2D * TextureRenderTarget,FLinearColor ClearColor)
```

AST · строки 55–76

```
57 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
59 Если (TextureRenderTarget && TextureRenderTarget->GetResource() && World)
63   Объявляет — FTextureRenderTargetResource* RenderTargetResource = TextureRenderTarget->GameThread_GetRenderTargetResource();
64   Вызывает ENQUEUE_RENDER_COMMAND(ClearRTCommand)( [RenderTargetResource, ClearColor](FRHICommandList& RHICmdList) { FRHIRenderPassInfo RPInfo(RenderTargetResource->GetRenderTargetTexture(), ERenderTargetActions::DontLoad_Store); RHICmdList.Transition(FRHITransitionInfo(RenderTargetResource->GetRenderTargetTexture(), ERHIAccess::Unknown, ERHIAccess::RTV)); RHICmdList.BeginRenderPass(RPInfo, TEXT("ClearRT")); DrawClearQuad(RHICmdList, ClearColor); RHICmdList.EndRenderPass(); RHICmdList.Transition(FRHITransitionInfo(RenderTargetResource->GetRenderTargetTexture(), ERHIAccess::RTV, ERHIAccess::SRVMask)); })
```

<a id="sym-1330472"></a>

## UKismetRenderingLibrary::ClearRenderTarget2D::__anon09c186380102

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 66 · function

```
UKismetRenderingLibrary::ClearRenderTarget2D::__anon09c186380102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 66–74

```
65 Захват лямбды — [RenderTargetResource, ClearColor]
67 Объявляет — FRHIRenderPassInfo RPInfo(RenderTargetResource->GetRenderTargetTexture(), ERenderTargetActions::DontLoad_Store);
68 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetResource->GetRenderTargetTexture(), ERHIAccess::Unknown, ERHIAccess::RTV))
69 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("ClearRT"))
70 Вызывает DrawClearQuad(RHICmdList, ClearColor)
71 Вызывает RHICmdList.EndRenderPass()
73 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTargetResource->GetRenderTargetTexture(), ERHIAccess::RTV, ERHIAccess::SRVMask))
```

<a id="sym-1330473"></a>

## UKismetRenderingLibrary::CreateRenderTarget2D

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 78 · function

```
UTextureRenderTarget2D * UKismetRenderingLibrary::CreateRenderTarget2D(UObject * WorldContextObject,int32 Width,int32 Height,ETextureRenderTargetFormat Format,FLinearColor ClearColor,bool bAutoGenerateMipMaps,bool bSupportUAVs)
```

AST · строки 78–97

```
80 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
82 Если (Width > 0 && Height > 0 && World)
84   Объявляет — UTextureRenderTarget2D* NewRenderTarget2D = NewObject<UTextureRenderTarget2D>(WorldContextObject);
85   Вызывает check(NewRenderTarget2D)
86   Записывает в NewRenderTarget2D->RenderTargetFormat значение Format
87   Записывает в NewRenderTarget2D->ClearColor значение ClearColor
88   Записывает в NewRenderTarget2D->bAutoGenerateMips значение bAutoGenerateMipMaps
89   Записывает в NewRenderTarget2D->bCanCreateUAV значение bSupportUAVs
90   Вызывает NewRenderTarget2D->InitAutoFormat(Width, Height)
91   Вызывает NewRenderTarget2D->UpdateResourceImmediate(true)
93   Возвращает NewRenderTarget2D
96 Возвращает nullptr
```

<a id="sym-1330474"></a>

## UKismetRenderingLibrary::CreateRenderTarget2DArray

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 99 · function

```
UTextureRenderTarget2DArray * UKismetRenderingLibrary::CreateRenderTarget2DArray(UObject * WorldContextObject,int32 Width,int32 Height,int32 Slices,ETextureRenderTargetFormat Format,FLinearColor ClearColor,bool bAutoGenerateMipMaps,bool bSupportUAVs)
```

AST · строки 99–115

```
101 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
103 Если (Width > 0 && Height > 0 && Slices > 0 && World)
105   Объявляет — UTextureRenderTarget2DArray* NewRenderTarget = NewObject<UTextureRenderTarget2DArray>(WorldContextObject);
106   Вызывает check(NewRenderTarget)
107   Записывает в NewRenderTarget->ClearColor значение ClearColor
108   Записывает в NewRenderTarget->bCanCreateUAV значение bSupportUAVs
109   Вызывает NewRenderTarget->Init(Width, Height, Slices, GetPixelFormatFromRenderTargetFormat(Format))
110   Вызывает NewRenderTarget->UpdateResourceImmediate(true)
111   Возвращает NewRenderTarget
114 Возвращает nullptr
```

<a id="sym-1330475"></a>

## UKismetRenderingLibrary::CreateRenderTargetVolume

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 117 · function

```
UTextureRenderTargetVolume * UKismetRenderingLibrary::CreateRenderTargetVolume(UObject * WorldContextObject,int32 Width,int32 Height,int32 Depth,ETextureRenderTargetFormat Format,FLinearColor ClearColor,bool bAutoGenerateMipMaps,bool bSupportUAVs)
```

AST · строки 117–133

```
119 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
121 Если (Width > 0 && Height > 0 && Depth > 0 && World)
123   Объявляет — UTextureRenderTargetVolume* NewRenderTarget = NewObject<UTextureRenderTargetVolume>(WorldContextObject);
124   Вызывает check(NewRenderTarget)
125   Записывает в NewRenderTarget->ClearColor значение ClearColor
126   Записывает в NewRenderTarget->bCanCreateUAV значение bSupportUAVs
127   Вызывает NewRenderTarget->Init(Width, Height, Depth, GetPixelFormatFromRenderTargetFormat(Format))
128   Вызывает NewRenderTarget->UpdateResourceImmediate(true)
129   Возвращает NewRenderTarget
132 Возвращает nullptr
```

<a id="sym-1330476"></a>

## UKismetRenderingLibrary::ReleaseRenderTarget2D

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 136 · function

```
void UKismetRenderingLibrary::ReleaseRenderTarget2D(UTextureRenderTarget2D * TextureRenderTarget)
```

AST · строки 136–144

```
138 Если (!TextureRenderTarget)
140   Завершает вызов без значения
143 Вызывает TextureRenderTarget->ReleaseResource()
```

<a id="sym-1330477"></a>

## UKismetRenderingLibrary::ResizeRenderTarget2D

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 146 · function

```
void UKismetRenderingLibrary::ResizeRenderTarget2D(UTextureRenderTarget2D * TextureRenderTarget,int32 Width,int32 Height)
```

AST · строки 146–162

```
148 Если (!TextureRenderTarget)
150   Завершает вызов без значения
154 Если ((Width > 0) && (Height > 0))
156   Вызывает TextureRenderTarget->ResizeTarget(Width, Height)
158 Иначе
160   Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("ResizeRenderTarget2D_InvalidDimensions", "ResizeRenderTarget2D: Dimensions must be positive."))
```

<a id="sym-1330478"></a>

## UKismetRenderingLibrary::DrawMaterialToRenderTarget

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 164 · function

```
void UKismetRenderingLibrary::DrawMaterialToRenderTarget(UObject * WorldContextObject,UTextureRenderTarget2D * TextureRenderTarget,UMaterialInterface * Material)
```

AST · строки 164–229

```
166 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(DrawMaterialToRenderTarget)
168 Если (!FApp::CanEverRender())
171   Завершает вызов без значения
174 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
176 Если (!World)
178   Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("DrawMaterialToRenderTarget_InvalidWorldContextObject", "DrawMaterialToRenderTarget: WorldContextObject is not valid."))
180 Иначе
180   Если (!Material)
182     Вызывает FMessageLog("Blueprint").Warning(FText::Format(LOCTEXT("DrawMaterialToRenderTarget_InvalidMaterial", "DrawMaterialToRenderTarget[{0}]: Material must be non-null."), FText::FromString(GetPathNameSafe(WorldContextObject))))
184   Иначе
184     Если (!TextureRenderTarget)
186       Вызывает FMessageLog("Blueprint").Warning(FText::Format(LOCTEXT("DrawMaterialToRenderTarget_InvalidTextureRenderTarget", "DrawMaterialToRenderTarget[{0}]: TextureRenderTarget must be non-null."), FText::FromString(GetPathNameSafe(WorldContextObject))))
188     Иначе
188       Если (!TextureRenderTarget->GetResource())
190         Вызывает FMessageLog("Blueprint").Warning(FText::Format(LOCTEXT("DrawMaterialToRenderTarget_ReleasedTextureRenderTarget", "DrawMaterialToRenderTarget[{0}]: render target has been released."), FText::FromString(GetPathNameSafe(WorldContextObject))))
192       Иначе
195         Вызывает Material->EnsureIsComplete()
197         Вызывает World->FlushDeferredParameterCollectionInstanceUpdates()
199         Объявляет — FTextureRenderTargetResource* RenderTargetResource = TextureRenderTarget->GameThread_GetRenderTargetResource();
201         Объявляет — UCanvas* Canvas = World->GetCanvasForDrawMaterialToRenderTarget();
203         Объявляет — FCanvas RenderCanvas( RenderTargetResource, nullptr, World, World->GetFeatureLevel());
209         Вызывает Canvas->Init(TextureRenderTarget->SizeX, TextureRenderTarget->SizeY, nullptr, &RenderCanvas)
212         Вызывает RHI_BREADCRUMB_EVENT_GAMETHREAD_F("DrawMaterialToRenderTarget", "DrawMaterialToRenderTarget: %s", TextureRenderTarget->GetFName())
214         Вызывает ENQUEUE_RENDER_COMMAND(FlushDeferredResourceUpdateCommand)( [RenderTargetResource](FRHICommandListImmediate& RHICmdList) { RenderTargetResource->FlushDeferredResourceUpdate(RHICmdList); })
220         Вызывает Canvas->K2_DrawMaterial(Material, FVector2D(0, 0), FVector2D(TextureRenderTarget->SizeX, TextureRenderTarget->SizeY), FVector2D(0, 0))
222         Вызывает RenderCanvas.Flush_GameThread()
223         Записывает в Canvas->Canvas значение nullptr
226         Вызывает TextureRenderTarget->UpdateResourceImmediate(false)
```

<a id="sym-1330479"></a>

## UKismetRenderingLibrary::DrawMaterialToRenderTarget::__anon09c186380202

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 216 · function

```
UKismetRenderingLibrary::DrawMaterialToRenderTarget::__anon09c186380202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 216–218

```
215 Захват лямбды — [RenderTargetResource]
217 Вызывает RenderTargetResource->FlushDeferredResourceUpdate(RHICmdList)
```

<a id="sym-1330480"></a>

## UKismetRenderingLibrary::ExportRenderTarget

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 231 · function

```
void UKismetRenderingLibrary::ExportRenderTarget(UObject * WorldContextObject,UTextureRenderTarget2D * TextureRenderTarget,const FString & FilePath,const FString & FileName)
```

AST · строки 231–293

```
233 Объявляет — FString TotalFileName = FPaths::Combine(*FilePath, *FileName);
234 Объявляет — FText PathError;
235 Вызывает FPaths::ValidatePath(TotalFileName, &PathError)
238 Если (!TextureRenderTarget)
240   Вызывает FMessageLog("Blueprint").Warning(FText::Format(LOCTEXT("ExportRenderTarget_InvalidTextureRenderTarget", "ExportRenderTarget[{0}]: TextureRenderTarget must be non-null."), FText::FromString(GetPathNameSafe(WorldContextObject))))
242 Иначе
242   Если (!TextureRenderTarget->GetResource())
244     Вызывает FMessageLog("Blueprint").Warning(FText::Format(LOCTEXT("ExportRenderTarget_ReleasedTextureRenderTarget", "ExportRenderTarget[{0}]: render target has been released."), FText::FromString(GetPathNameSafe(WorldContextObject))))
246   Иначе
246     Если (!PathError.IsEmpty())
248       Вызывает FMessageLog("Blueprint").Warning(FText::Format(LOCTEXT("ExportRenderTarget_InvalidFilePath", "ExportRenderTarget[{0}]: Invalid file path provided: '{1}'"), FText::FromString(GetPathNameSafe(WorldContextObject)), PathError))
250     Иначе
250       Если (FileName.IsEmpty())
252         Вызывает FMessageLog("Blueprint").Warning(FText::Format(LOCTEXT("ExportRenderTarget_InvalidFileName", "ExportRenderTarget[{0}]: FileName must be non-empty."), FText::FromString(GetPathNameSafe(WorldContextObject))))
254       Иначе
256         Объявляет — FArchive* Ar = IFileManager::Get().CreateFileWriter(*TotalFileName);
258         Если (Ar)
260           Объявляет — FBufferArchive Buffer;
262           Объявляет — bool bSuccess = false;
263           Если ((TextureRenderTarget->RenderTargetFormat == RTF_RGBA16f) || (TextureRenderTarget->RenderTargetFormat == RTF_RGBA32f))
266             Если (FPaths::GetExtension(TotalFileName) == TEXT("HDR"))
268               Записывает в bSuccess значение FImageUtils::ExportRenderTarget2DAsHDR(TextureRenderTarget, Buffer)
270             Иначе
272               Записывает в bSuccess значение FImageUtils::ExportRenderTarget2DAsEXR(TextureRenderTarget, Buffer)
276           Иначе
278             Записывает в bSuccess значение FImageUtils::ExportRenderTarget2DAsPNG(TextureRenderTarget, Buffer)
281           Если (bSuccess)
283             Вызывает Ar->Serialize(const_cast<uint8*>(Buffer.GetData()), Buffer.Num())
286           Операция — delete Ar
288         Иначе
290           Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("ExportRenderTarget_FileWriterFailedToCreate", "ExportRenderTarget: FileWrite failed to create."))
```

<a id="sym-1330481"></a>

## ReadRenderTargetHelper

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 295 · function

```
EPixelFormat ReadRenderTargetHelper(TArray<FColor> & OutLDRValues,TArray<FLinearColor> & OutHDRValues,UObject * WorldContextObject,UTextureRenderTarget2D * TextureRenderTarget,int32 X,int32 Y,int32 Width,int32 Height,bool bNormalize=true)
```

AST · строки 295–364

```
306 Объявляет — EPixelFormat OutFormat = PF_Unknown;
308 Если (!TextureRenderTarget)
310   Возвращает OutFormat
313 Объявляет — FTextureRenderTarget2DResource* RTResource = (FTextureRenderTarget2DResource*)TextureRenderTarget->GameThread_GetRenderTargetResource();
314 Если (!RTResource)
316   Возвращает OutFormat
319 Записывает в X значение FMath::Clamp(X, 0, TextureRenderTarget->SizeX - 1)
320 Записывает в Y значение FMath::Clamp(Y, 0, TextureRenderTarget->SizeY - 1)
321 Записывает в Width значение FMath::Clamp(Width, 1, TextureRenderTarget->SizeX)
322 Записывает в Height значение FMath::Clamp(Height, 1, TextureRenderTarget->SizeY)
323 Записывает в Width значение Width - FMath::Max(X + Width - TextureRenderTarget->SizeX, 0)
324 Записывает в Height значение Height - FMath::Max(Y + Height - TextureRenderTarget->SizeY, 0)
326 Объявляет — FIntRect SampleRect(X, Y, X + Width, Y + Height);
328 Объявляет — FReadSurfaceDataFlags ReadSurfaceDataFlags = bNormalize ? FReadSurfaceDataFlags() : FReadSurfaceDataFlags(RCM_MinMax);
330 Объявляет — FRenderTarget* RenderTarget = TextureRenderTarget->GameThread_GetRenderTargetResource();
331 Записывает в OutFormat значение TextureRenderTarget->GetFormat()
333 Объявляет — const int32 NumPixelsToRead = Width * Height;
335 Выбор ветви — switch (OutFormat)
337   Ветка PF_B8G8R8A8
338     Если (!RenderTarget->ReadPixels(OutLDRValues, ReadSurfaceDataFlags, SampleRect))
340       Записывает в OutFormat значение PF_Unknown
342     Иначе
344       Вызывает check(OutLDRValues.Num() == NumPixelsToRead)
346     Выходит из ближайшего цикла или switch — break;
347   Ветка PF_FloatRGBA
348   Ветка PF_A32B32G32R32F
349     Если (!RenderTarget->ReadLinearColorPixels(OutHDRValues, ReadSurfaceDataFlags, SampleRect))
351       Записывает в OutFormat значение PF_Unknown
353     Иначе
355       Вызывает check(OutHDRValues.Num() == NumPixelsToRead)
357     Выходит из ближайшего цикла или switch — break;
358   Ветка default
359     Записывает в OutFormat значение PF_Unknown
360     Выходит из ближайшего цикла или switch — break;
363 Возвращает OutFormat
```

<a id="sym-1330482"></a>

## UKismetRenderingLibrary::ReadRenderTargetUV

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 366 · function

```
FColor UKismetRenderingLibrary::ReadRenderTargetUV(UObject * WorldContextObject,UTextureRenderTarget2D * TextureRenderTarget,float U,float V)
```

AST · строки 366–379

```
368 Если (!TextureRenderTarget)
370   Возвращает FColor::Red
373 Записывает в U значение FMath::Clamp(U, 0.0f, 1.0f)
374 Записывает в V значение FMath::Clamp(V, 0.0f, 1.0f)
375 Объявляет — int32 XPos = U * (float)TextureRenderTarget->SizeX;
376 Объявляет — int32 YPos = V * (float)TextureRenderTarget->SizeY;
378 Возвращает ReadRenderTargetPixel(WorldContextObject, TextureRenderTarget, XPos, YPos)
```

<a id="sym-1330483"></a>

## UKismetRenderingLibrary::ReadRenderTargetPixel

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 381 · function

```
FColor UKismetRenderingLibrary::ReadRenderTargetPixel(UObject * WorldContextObject,UTextureRenderTarget2D * TextureRenderTarget,int32 X,int32 Y)
```

AST · строки 381–399

```
383 Объявляет — TArray<FColor> Samples;
384 Объявляет — TArray<FLinearColor> LinearSamples;
386 Выбор ветви — switch (ReadRenderTargetHelper(Samples, LinearSamples, WorldContextObject, TextureRenderTarget, X, Y, 1, 1))
388   Ветка PF_B8G8R8A8
389     Вызывает check(Samples.Num() == 1 && LinearSamples.Num() == 0)
390     Возвращает Samples[0]
391   Ветка PF_FloatRGBA
392   Ветка PF_A32B32G32R32F
393     Вызывает check(Samples.Num() == 0 && LinearSamples.Num() == 1)
394     Возвращает LinearSamples[0].ToFColor(true)
395   Ветка PF_Unknown
396   Ветка default
397     Возвращает FColor::Red
```

<a id="sym-1330484"></a>

## UKismetRenderingLibrary::ReadRenderTarget

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 401 · function

```
bool UKismetRenderingLibrary::ReadRenderTarget(UObject * WorldContextObject,UTextureRenderTarget2D * TextureRenderTarget,TArray<FColor> & OutSamples,bool bNormalize)
```

AST · строки 401–432

```
403 Если (WorldContextObject != nullptr && TextureRenderTarget != nullptr)
405   Объявляет — const int32 NumSamples = TextureRenderTarget->SizeX * TextureRenderTarget->SizeY;
407   Вызывает OutSamples.Reset(NumSamples)
409   Объявляет — TArray<FLinearColor> LinearSamples;
410   Вызывает LinearSamples.Reserve(NumSamples)
412   Выбор ветви — switch (ReadRenderTargetHelper(OutSamples, LinearSamples, WorldContextObject, TextureRenderTarget, 0, 0, TextureRenderTarget->SizeX, TextureRenderTarget->SizeY, bNormalize))
414     Ветка PF_B8G8R8A8
415       Вызывает check(OutSamples.Num() == NumSamples && LinearSamples.Num() == 0)
416       Возвращает true
417     Ветка PF_FloatRGBA
418     Ветка PF_A32B32G32R32F
419       Вызывает check(OutSamples.Num() == 0 && LinearSamples.Num() == NumSamples)
420       Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
422         Вызывает OutSamples.Add(LinearSamples[SampleIndex].ToFColor(true))
424       Возвращает true
425     Ветка PF_Unknown
426     Ветка default
427       Возвращает false
431 Возвращает false
```

<a id="sym-1330485"></a>

## UKismetRenderingLibrary::ReadRenderTargetRawPixel

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 434 · function

```
FLinearColor UKismetRenderingLibrary::ReadRenderTargetRawPixel(UObject * WorldContextObject,UTextureRenderTarget2D * TextureRenderTarget,int32 X,int32 Y,bool bNormalize)
```

AST · строки 434–452

```
436 Объявляет — TArray<FColor> Samples;
437 Объявляет — TArray<FLinearColor> LinearSamples;
439 Выбор ветви — switch (ReadRenderTargetHelper(Samples, LinearSamples, WorldContextObject, TextureRenderTarget, X, Y, 1, 1, bNormalize))
441   Ветка PF_B8G8R8A8
442     Вызывает check(Samples.Num() == 1 && LinearSamples.Num() == 0)
443     Возвращает FLinearColor(float(Samples[0].R), float(Samples[0].G), float(Samples[0].B), float(Samples[0].A))
444   Ветка PF_FloatRGBA
445   Ветка PF_A32B32G32R32F
446     Вызывает check(Samples.Num() == 0 && LinearSamples.Num() == 1)
447     Возвращает LinearSamples[0]
448   Ветка PF_Unknown
449   Ветка default
450     Возвращает FLinearColor::Red
```

<a id="sym-1330486"></a>

## UKismetRenderingLibrary::ReadRenderTargetRawPixelArea

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 454 · function

```
TArray<FLinearColor> UKismetRenderingLibrary::ReadRenderTargetRawPixelArea(UObject * WorldContextObject,UTextureRenderTarget2D * TextureRenderTarget,int32 MinX,int32 MinY,int32 MaxX,int32 MaxY,bool bNormalize)
```

Границы Ctags · строки 454–480

```
456 Объявляет — TArray<FColor> Samples;
457 Объявляет — TArray<FLinearColor> LinearSamples;
459 Выбор ветви — switch (ReadRenderTargetHelper(Samples, LinearSamples, WorldContextObject, TextureRenderTarget, MinX, MinY, MaxX, MaxY, bNormalize))
461   Ветка PF_B8G8R8A8
462     Вызывает check(Samples.Num() > 0 && LinearSamples.Num() == 0)
463     Вызывает LinearSamples.SetNum(Samples.Num())
464     Цикл — for (int Idx = 0; Idx < Samples.Num(); Idx++)
466       Записывает в LinearSamples[Idx] значение FLinearColor(float(Samples[Idx].R), float(Samples[Idx].G), float(Samples[Idx].B), float(Samples[Idx].A))
468     Возвращает LinearSamples
470   Ветка PF_FloatRGBA
471   Ветка PF_A32B32G32R32F
472     Вызывает check(Samples.Num() == 0 && LinearSamples.Num() > 0)
473     Возвращает LinearSamples
475   Ветка PF_Unknown
477   Ветка default
478     Возвращает TArray<FLinearColor>()
```

<a id="sym-1330487"></a>

## UKismetRenderingLibrary::ReadRenderTargetRawUV

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 482 · function

```
FLinearColor UKismetRenderingLibrary::ReadRenderTargetRawUV(UObject * WorldContextObject,UTextureRenderTarget2D * TextureRenderTarget,float U,float V,bool bNormalize)
```

AST · строки 482–495

```
484 Если (!TextureRenderTarget)
486   Возвращает FLinearColor::Red
489 Записывает в U значение FMath::Clamp(U, 0.0f, 1.0f)
490 Записывает в V значение FMath::Clamp(V, 0.0f, 1.0f)
491 Объявляет — int32 XPos = U * (float)TextureRenderTarget->SizeX;
492 Объявляет — int32 YPos = V * (float)TextureRenderTarget->SizeY;
494 Возвращает ReadRenderTargetRawPixel(WorldContextObject, TextureRenderTarget, XPos, YPos, bNormalize)
```

<a id="sym-1330488"></a>

## UKismetRenderingLibrary::ReadRenderTargetRaw

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 497 · function

```
bool UKismetRenderingLibrary::ReadRenderTargetRaw(UObject * WorldContextObject,UTextureRenderTarget2D * TextureRenderTarget,TArray<FLinearColor> & OutLinearSamples,bool bNormalize)
```

AST · строки 497–527

```
499 Если (WorldContextObject != nullptr && TextureRenderTarget != nullptr)
501   Объявляет — const int32 NumSamples = TextureRenderTarget->SizeX * TextureRenderTarget->SizeY;
503   Вызывает OutLinearSamples.Reset(NumSamples)
504   Объявляет — TArray<FColor> Samples;
505   Вызывает Samples.Reserve(NumSamples)
507   Выбор ветви — switch (ReadRenderTargetHelper(Samples, OutLinearSamples, WorldContextObject, TextureRenderTarget, 0, 0, TextureRenderTarget->SizeX, TextureRenderTarget->SizeY, bNormalize))
509     Ветка PF_B8G8R8A8
510       Вызывает check(Samples.Num() == NumSamples && OutLinearSamples.Num() == 0)
511       Цикл — for (int32 SampleIndex = 0; SampleIndex < NumSamples; ++SampleIndex)
513         Вызывает OutLinearSamples.Add(FLinearColor(float(Samples[SampleIndex].R), float(Samples[SampleIndex].G), float(Samples[SampleIndex].B), float(Samples[SampleIndex].A)))
515       Возвращает true
516     Ветка PF_FloatRGBA
517     Ветка PF_A32B32G32R32F
518       Вызывает check(Samples.Num() == 0 && OutLinearSamples.Num() == NumSamples)
519       Возвращает true
520     Ветка PF_Unknown
521     Ветка default
522       Возвращает false
526 Возвращает false
```

<a id="sym-1330489"></a>

## UKismetRenderingLibrary::ReadRenderTargetRawUVArea

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 529 · function

```
TArray<FLinearColor> UKismetRenderingLibrary::ReadRenderTargetRawUVArea(UObject * WorldContextObject,UTextureRenderTarget2D * TextureRenderTarget,FBox2D Area,bool bNormalize)
```

Границы Ctags · строки 529–543

```
532 Если (!TextureRenderTarget)
534   Возвращает TArray<FLinearColor>()
537 Объявляет — int32 MinX = FMath::Clamp(Area.Min.X, 0.f, 1.f) * (float)TextureRenderTarget->SizeX;
538 Объявляет — int32 MinY = FMath::Clamp(Area.Min.Y, 0.f, 1.f) * (float)TextureRenderTarget->SizeY;
539 Объявляет — int32 MaxX = FMath::Clamp(Area.Max.X, 0.f, 1.f) * (float)TextureRenderTarget->SizeX;
540 Объявляет — int32 MaxY = FMath::Clamp(Area.Max.Y, 0.f, 1.f) * (float)TextureRenderTarget->SizeY;
542 Возвращает ReadRenderTargetRawPixelArea(WorldContextObject, TextureRenderTarget, MinX, MinY, MaxX, MaxY, bNormalize)
```

<a id="sym-1330490"></a>

## UE::Kismet::RenderingLibrary::ConvertRenderTargetToTextureEditorOnly

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 547 · function

```
void UE::Kismet::RenderingLibrary::ConvertRenderTargetToTextureEditorOnly(UObject * WorldContextObject,UTextureRenderTarget * InRenderTarget,UTexture * InTexture)
```

AST · строки 547–591

```
549 Ветка препроцессора — #if WITH_EDITOR
550   Если (InRenderTarget == nullptr)
552     Вызывает FMessageLog("Blueprint").Warning(FText::Format(LOCTEXT("ConvertRenderTargetToTexture_InvalidRenderTarget", "ConvertRenderTargetToTextureEditorOnly[{0}]: RenderTarget must be non-null."), FText::FromString(GetPathNameSafe(WorldContextObject))))
553     Завершает вызов без значения
556   Если (InRenderTarget->GetResource() == nullptr)
558     Вызывает FMessageLog("Blueprint").Warning(FText::Format(LOCTEXT("ConvertRenderTargetToTexture_ReleasedTextureRenderTarget", "ConvertRenderTargetToTextureEditorOnly[{0}]: render target has been released."), FText::FromString(GetPathNameSafe(WorldContextObject))))
559     Завершает вызов без значения
562   Если (InTexture == nullptr)
564     Вызывает FMessageLog("Blueprint").Warning(FText::Format(LOCTEXT("ConvertRenderTargetToTexture_InvalidTexture", "ConvertRenderTargetToTextureEditorOnly[{0}]: Texture must be non-null."), FText::FromString(GetPathNameSafe(WorldContextObject))))
565     Завершает вызов без значения
570   Объявляет — FText ErrorMessage;
571   Если (!InRenderTarget->CanConvertToTexture(&ErrorMessage))
573     Вызывает FMessageLog("Blueprint").Warning(ErrorMessage)
574     Завершает вызов без значения
577   Если (!InRenderTarget->UpdateTexture(InTexture, /*InFlags = */CTF_Default, /*InAlphaOverride = */nullptr, /*InOnTextureChangingDelegate = */[](UTexture*){}, &ErrorMessage))
579     Вызывает FMessageLog("Blueprint").Warning(ErrorMessage)
580     Завершает вызов без значения
583   Вызывает InTexture->Modify()
584   Вызывает InTexture->MarkPackageDirty()
585   Вызывает InTexture->PostEditChange()
586   Вызывает InTexture->UpdateResource()
588   Ветка препроцессора — #else // WITH_EDITOR
589     Вызывает FMessageLog("Blueprint").Error(LOCTEXT("ConvertRenderTargetToTexture_CannotCallAtRuntime", "ConvertRenderTarget: Can't convert render target to texture at run time. "))
```

<a id="sym-1330491"></a>

## UE::Kismet::RenderingLibrary::ConvertRenderTargetToTextureEditorOnly::__anon09c186380302

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 577 · function

```
UE::Kismet::RenderingLibrary::ConvertRenderTargetToTextureEditorOnly::__anon09c186380302(UTexture*)
```

Лямбда AST · строки 577–577

```
577 Захват лямбды — []
577 Пустое тело функции.
```

<a id="sym-1330492"></a>

## UE::Kismet::RenderingLibrary::RenderTargetCreateStaticTextureEditorOnly

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 593 · function

```
UTexture * UE::Kismet::RenderingLibrary::RenderTargetCreateStaticTextureEditorOnly(UTextureRenderTarget * InRenderTarget,FString InName,TextureCompressionSettings InCompressionSettings,TextureMipGenSettings InMipSettings)
```

AST · строки 593–656

```
595 Ветка препроцессора — #if WITH_EDITOR
596   Если (InRenderTarget == nullptr)
598     Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("RenderTargetCreateStaticTexture_InvalidRenderTarget", "RenderTargetCreateStaticTextureEditorOnly: RenderTarget must be non-null."))
599     Возвращает nullptr
601   Иначе
601     Если (InRenderTarget->GetResource() == nullptr)
603       Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("RenderTargetCreateStaticTexture_ReleasedRenderTarget", "RenderTargetCreateStaticTextureEditorOnly: RenderTarget has been released."))
604       Возвращает nullptr
606     Иначе
608       Объявляет — FString Name;
609       Объявляет — FString PackageName;
610       Объявляет — IAssetTools& AssetTools = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
613       Если (!InName.StartsWith(TEXT("/")))
615         Объявляет — FString AssetName = InRenderTarget->GetOutermost()->GetName();
616         Объявляет — const FString SanitizedBasePackageName = UPackageTools::SanitizePackageName(AssetName);
617         Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(SanitizedBasePackageName) + TEXT("/");
618         Вызывает AssetTools.CreateUniqueAssetName(PackagePath, InName, PackageName, Name)
620       Иначе
622         Вызывает AssetTools.CreateUniqueAssetName(InName, TEXT(""), PackageName, Name)
625       Объявляет — UObject* NewObj = nullptr;
628       Объявляет — FText ErrorMessage;
629       Записывает в NewObj значение InRenderTarget->ConstructTexture(CreatePackage(*PackageName), Name, InRenderTarget->GetMaskedFlags() | RF_Public | RF_Standalone, static_cast<EConstructTextureFlags>(CTF_Default | CTF_AllowMips | CTF_SkipPostEdit), /*InAlphaOverride = */nullptr, &ErrorMessage)
632       Объявляет — UTexture* NewTex = Cast<UTexture>(NewObj);
633       Если (NewTex == nullptr)
635         Вызывает FMessageLog("Blueprint").Warning(ErrorMessage)
636         Возвращает nullptr
640       Вызывает NewObj->MarkPackageDirty()
643       Записывает в NewTex->CompressionSettings значение InCompressionSettings
644       Записывает в NewTex->MipGenSettings значение InMipSettings
645       Вызывает NewTex->PostEditChange()
648       Вызывает FAssetRegistryModule::AssetCreated(NewObj)
650       Возвращает NewTex
652   Ветка препроцессора — #else // WITH_EDITOR
653     Вызывает FMessageLog("Blueprint").Error(LOCTEXT("RenderTargetCreateStaticTexture_CannotCallAtRuntime", "RenderTargetCreateStaticTextureEditorOnly: Can't create texture at run time. "))
654     Возвращает nullptr
```

<a id="sym-1330493"></a>

## UKismetRenderingLibrary::RenderTargetCreateStaticTexture2DEditorOnly

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 659 · function

```
UTexture2D * UKismetRenderingLibrary::RenderTargetCreateStaticTexture2DEditorOnly(UTextureRenderTarget2D * RenderTarget,FString InName,enum TextureCompressionSettings CompressionSettings,enum TextureMipGenSettings MipSettings)
```

AST · строки 659–662

```
661 Возвращает Cast<UTexture2D>(UE::Kismet::RenderingLibrary::RenderTargetCreateStaticTextureEditorOnly(RenderTarget, InName, CompressionSettings, MipSettings))
```

<a id="sym-1330494"></a>

## UKismetRenderingLibrary::RenderTargetCreateStaticTexture2DArrayEditorOnly

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 664 · function

```
UTexture2DArray * UKismetRenderingLibrary::RenderTargetCreateStaticTexture2DArrayEditorOnly(UTextureRenderTarget2DArray * RenderTarget,FString InName,enum TextureCompressionSettings CompressionSettings,enum TextureMipGenSettings MipSettings)
```

AST · строки 664–667

```
666 Возвращает Cast<UTexture2DArray>(UE::Kismet::RenderingLibrary::RenderTargetCreateStaticTextureEditorOnly(RenderTarget, InName, CompressionSettings, MipSettings))
```

<a id="sym-1330495"></a>

## UKismetRenderingLibrary::RenderTargetCreateStaticTextureCubeEditorOnly

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 669 · function

```
UTextureCube * UKismetRenderingLibrary::RenderTargetCreateStaticTextureCubeEditorOnly(UTextureRenderTargetCube * RenderTarget,FString InName,enum TextureCompressionSettings CompressionSettings,enum TextureMipGenSettings MipSettings)
```

AST · строки 669–672

```
671 Возвращает Cast<UTextureCube>(UE::Kismet::RenderingLibrary::RenderTargetCreateStaticTextureEditorOnly(RenderTarget, InName, CompressionSettings, MipSettings))
```

<a id="sym-1330496"></a>

## UKismetRenderingLibrary::RenderTargetCreateStaticVolumeTextureEditorOnly

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 674 · function

```
UVolumeTexture * UKismetRenderingLibrary::RenderTargetCreateStaticVolumeTextureEditorOnly(UTextureRenderTargetVolume * RenderTarget,FString InName,enum TextureCompressionSettings CompressionSettings,enum TextureMipGenSettings MipSettings)
```

AST · строки 674–677

```
676 Возвращает Cast<UVolumeTexture>(UE::Kismet::RenderingLibrary::RenderTargetCreateStaticTextureEditorOnly(RenderTarget, InName, CompressionSettings, MipSettings))
```

<a id="sym-1330497"></a>

## UKismetRenderingLibrary::ConvertRenderTargetToTexture2DEditorOnly

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 679 · function

```
void UKismetRenderingLibrary::ConvertRenderTargetToTexture2DEditorOnly(UObject * WorldContextObject,UTextureRenderTarget2D * RenderTarget,UTexture2D * Texture)
```

Передаёт управление UE::Kismet::RenderingLibrary::ConvertRenderTargetToTextureEditorOnly с аргументами WorldContextObject, RenderTarget, Texture. Сам вызов записан как отдельная инструкция.

AST · строки 679–682

```
681 Вызывает UE::Kismet::RenderingLibrary::ConvertRenderTargetToTextureEditorOnly(WorldContextObject, RenderTarget, Texture)
```

<a id="sym-1330498"></a>

## UKismetRenderingLibrary::ConvertRenderTargetToTexture2DArrayEditorOnly

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 684 · function

```
void UKismetRenderingLibrary::ConvertRenderTargetToTexture2DArrayEditorOnly(UObject * WorldContextObject,UTextureRenderTarget2DArray * RenderTarget,UTexture2DArray * Texture)
```

Передаёт управление UE::Kismet::RenderingLibrary::ConvertRenderTargetToTextureEditorOnly с аргументами WorldContextObject, RenderTarget, Texture. Сам вызов записан как отдельная инструкция.

AST · строки 684–687

```
686 Вызывает UE::Kismet::RenderingLibrary::ConvertRenderTargetToTextureEditorOnly(WorldContextObject, RenderTarget, Texture)
```

<a id="sym-1330499"></a>

## UKismetRenderingLibrary::ConvertRenderTargetToTextureCubeEditorOnly

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 689 · function

```
void UKismetRenderingLibrary::ConvertRenderTargetToTextureCubeEditorOnly(UObject * WorldContextObject,UTextureRenderTargetCube * RenderTarget,UTextureCube * Texture)
```

Передаёт управление UE::Kismet::RenderingLibrary::ConvertRenderTargetToTextureEditorOnly с аргументами WorldContextObject, RenderTarget, Texture. Сам вызов записан как отдельная инструкция.

AST · строки 689–692

```
691 Вызывает UE::Kismet::RenderingLibrary::ConvertRenderTargetToTextureEditorOnly(WorldContextObject, RenderTarget, Texture)
```

<a id="sym-1330500"></a>

## UKismetRenderingLibrary::ConvertRenderTargetToTextureVolumeEditorOnly

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 694 · function

```
void UKismetRenderingLibrary::ConvertRenderTargetToTextureVolumeEditorOnly(UObject * WorldContextObject,UTextureRenderTargetVolume * RenderTarget,UVolumeTexture * Texture)
```

Передаёт управление UE::Kismet::RenderingLibrary::ConvertRenderTargetToTextureEditorOnly с аргументами WorldContextObject, RenderTarget, Texture. Сам вызов записан как отдельная инструкция.

AST · строки 694–697

```
696 Вызывает UE::Kismet::RenderingLibrary::ConvertRenderTargetToTextureEditorOnly(WorldContextObject, RenderTarget, Texture)
```

<a id="sym-1330501"></a>

## UKismetRenderingLibrary::ExportTexture2D

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 699 · function

```
void UKismetRenderingLibrary::ExportTexture2D(UObject * WorldContextObject,UTexture2D * Texture,const FString & FilePath,const FString & FileName)
```

AST · строки 699–739

```
701 Объявляет — FString TotalFileName = FPaths::Combine(*FilePath, *FileName);
702 Объявляет — FText PathError;
703 Вызывает FPaths::ValidatePath(TotalFileName, &PathError)
705 Если (Texture && !FileName.IsEmpty() && PathError.IsEmpty())
707   Объявляет — FArchive* Ar = IFileManager::Get().CreateFileWriter(*TotalFileName);
709   Если (Ar)
711     Объявляет — FBufferArchive Buffer;
712     Объявляет — bool bSuccess = FImageUtils::ExportTexture2DAsHDR(Texture, Buffer);
714     Если (bSuccess)
716       Вызывает Ar->Serialize(const_cast<uint8*>(Buffer.GetData()), Buffer.Num())
719     Операция — delete Ar
721   Иначе
723     Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("ExportTexture2D_FileWriterFailedToCreate", "ExportTexture2D: FileWrite failed to create."))
727 Иначе
727   Если (!Texture)
729     Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("ExportTexture2D_InvalidTextureRenderTarget", "ExportTexture2D: TextureRenderTarget must be non-null."))
731 Если (!PathError.IsEmpty())
733   Вызывает FMessageLog("Blueprint").Warning(FText::Format(LOCTEXT("ExportTexture2D_InvalidFilePath", "ExportTexture2D: Invalid file path provided: '{0}'"), PathError))
735 Если (FileName.IsEmpty())
737   Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("ExportTexture2D_InvalidFileName", "ExportTexture2D: FileName must be non-empty."))
```

<a id="sym-1330502"></a>

## UKismetRenderingLibrary::ImportFileAsTexture2D

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 741 · function

```
UTexture2D * UKismetRenderingLibrary::ImportFileAsTexture2D(UObject * WorldContextObject,const FString & Filename)
```

Возвращает результат FImageUtils::ImportFileAsTexture2D с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 741–744

```
743 Возвращает FImageUtils::ImportFileAsTexture2D(Filename)
```

<a id="sym-1330503"></a>

## UKismetRenderingLibrary::ImportBufferAsTexture2D

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 746 · function

```
UTexture2D * UKismetRenderingLibrary::ImportBufferAsTexture2D(UObject * WorldContextObject,const TArray<uint8> & Buffer)
```

Возвращает результат FImageUtils::ImportBufferAsTexture2D с аргументами Buffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 746–749

```
748 Возвращает FImageUtils::ImportBufferAsTexture2D(Buffer)
```

<a id="sym-1330504"></a>

## UKismetRenderingLibrary::BeginDrawCanvasToRenderTarget

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 751 · function

```
void UKismetRenderingLibrary::BeginDrawCanvasToRenderTarget(UObject * WorldContextObject,UTextureRenderTarget2D * TextureRenderTarget,UCanvas * & Canvas,FVector2D & Size,FDrawToRenderTargetContext & Context)
```

AST с фрагментами · строки 751–812

```
753 Записывает в Canvas значение nullptr
754 Записывает в Size значение FVector2D(0, 0)
755 Записывает в Context значение FDrawToRenderTargetContext()
757 Если (!FApp::CanEverRender())
760   Завершает вызов без значения
763 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
765 Если (!World)
767   Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("BeginDrawCanvasToRenderTarget_InvalidWorldContextObject", "BeginDrawCanvasToRenderTarget: WorldContextObject is not valid."))
769 Иначе
769   Если (!TextureRenderTarget)
771     Вызывает FMessageLog("Blueprint").Warning(FText::Format(LOCTEXT("BeginDrawCanvasToRenderTarget_InvalidTextureRenderTarget", "BeginDrawCanvasToRenderTarget[{0}]: TextureRenderTarget must be non-null."), FText::FromString(GetPathNameSafe(WorldContextObject))))
773   Иначе
773     Если (!TextureRenderTarget->GetResource())
775       Вызывает FMessageLog("Blueprint").Warning(FText::Format(LOCTEXT("BeginDrawCanvasToRenderTarget_ReleasedTextureRenderTarget", "BeginDrawCanvasToRenderTarget[{0}]: render target has been released."), FText::FromString(GetPathNameSafe(WorldContextObject))))
777     Иначе
779       Вызывает World->FlushDeferredParameterCollectionInstanceUpdates()
781       Записывает в Context.RenderTarget значение TextureRenderTarget
783       Записывает в Canvas значение World->GetCanvasForRenderingToTarget()
785       Записывает в Size значение FVector2D(TextureRenderTarget->SizeX, TextureRenderTarget->SizeY)
787       Объявляет — FTextureRenderTargetResource* RenderTargetResource = TextureRenderTarget->GameThread_GetRenderTargetResource();
788       Объявляет — FCanvas* NewCanvas = new FCanvas( RenderTargetResource, nullptr, World, World->GetFeatureLevel(), // Draw immediately so that interleaved SetVectorParameter (etc) function calls work as expected FCanvas::CDM_ImmediateDrawing);
795       Вызывает Canvas->Init(TextureRenderTarget->SizeX, TextureRenderTarget->SizeY, nullptr, NewCanvas)
797       Вызывает ENQUEUE_RENDER_COMMAND(FlushDeferredResourceUpdateCommand)( [ RenderTargetResource #if WANTS_DRAW_MESH_EVENTS , Name = TextureRenderTarget->GetFName() , Breadcrumb = (Context.Breadcrumb = new TOptional<FRHIBreadcrumbEventManual>) #endif ](FRHICommandListImmediate& RHICmdList) { #if WANTS_DRAW_MESH_EVENTS Breadcrumb->Emplace(RHICmdList, RHI_BREADCRUMB_DESC_FORWARD_VALUES(TEXT("DrawCanvasToTarget"), TEXT("DrawCanvasToTarget: %s"), RHI_GPU_STAT_ARGS_NONE)(Name)); #endif RenderTargetResource->FlushDeferredResourceUpdate(RHICmdList); })
```

<a id="sym-1330505"></a>

## UKismetRenderingLibrary::BeginDrawCanvasToRenderTarget::__anon09c186380402

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 805 · function

```
UKismetRenderingLibrary::BeginDrawCanvasToRenderTarget::__anon09c186380402(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 805–810

```
798 Захват лямбды — [ RenderTargetResource #if WANTS_DRAW_MESH_EVENTS , Name = TextureRenderTarget->GetFName() , Breadcrumb = (Context.Breadcrumb = new TOptional<FRHIBreadcrumbEventManual>) #endif ]
806 Ветка препроцессора — #if WANTS_DRAW_MESH_EVENTS
807   Вызывает Breadcrumb->Emplace(RHICmdList, RHI_BREADCRUMB_DESC_FORWARD_VALUES(TEXT("DrawCanvasToTarget"), TEXT("DrawCanvasToTarget: %s"), RHI_GPU_STAT_ARGS_NONE)(Name))
809 Вызывает RenderTargetResource->FlushDeferredResourceUpdate(RHICmdList)
```

<a id="sym-1330506"></a>

## UKismetRenderingLibrary::EndDrawCanvasToRenderTarget

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 814 · function

```
void UKismetRenderingLibrary::EndDrawCanvasToRenderTarget(UObject * WorldContextObject,const FDrawToRenderTargetContext & Context)
```

AST с фрагментами · строки 814–877

```
816 Если (!FApp::CanEverRender())
819   Завершает вызов без значения
822 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
824 Если (World)
826   Объявляет — UCanvas* WorldCanvas = World->GetCanvasForRenderingToTarget();
828   Если (WorldCanvas->Canvas)
830     Вызывает WorldCanvas->Canvas->Flush_GameThread()
831     Операция — delete WorldCanvas->Canvas
832     Записывает в WorldCanvas->Canvas значение nullptr
835   Если (Context.RenderTarget)
837     Объявляет — FTextureRenderTargetResource* RenderTargetResource = Context.RenderTarget->GameThread_GetRenderTargetResource();
839     Вызывает ENQUEUE_RENDER_COMMAND(CanvasRenderTargetResolveCommand)( [ RenderTargetResource #if WANTS_DRAW_MESH_EVENTS , Breadcrumb = Context.Breadcrumb #endif ](FRHICommandListImmediate& RHICmdList) { // Note: If multisampled, it should have already been resolved by ~FCanvasRenderThreadScope() if (!RenderTargetResource->GetRenderTargetTexture()->GetDesc().IsMultisample()) { TransitionAndCopyTexture(RHICmdList, RenderTargetResource->GetRenderTargetTexture(), RenderTargetResource->TextureRHI, {}); } #if WANTS_DRAW_MESH_EVENTS (*Breadcrumb)->End(RHICmdList); delete Breadcrumb; #endif } )
862     Записывает в const_cast<FDrawToRenderTargetContext&>(Context) значение FDrawToRenderTargetContext()
864   Иначе
866     Ветка препроцессора — #if WANTS_DRAW_MESH_EVENTS
867       Вызывает check(!Context.Breadcrumb)
870     Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("EndDrawCanvasToRenderTarget_InvalidContext", "EndDrawCanvasToRenderTarget: Context must be valid."))
873 Иначе
875   Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("EndDrawCanvasToRenderTarget_InvalidWorldContextObject", "EndDrawCanvasToRenderTarget: WorldContextObject is not valid."))
```

<a id="sym-1330507"></a>

## UKismetRenderingLibrary::EndDrawCanvasToRenderTarget::__anon09c186380502

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 846 · function

```
UKismetRenderingLibrary::EndDrawCanvasToRenderTarget::__anon09c186380502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 846–857

```
840 Захват лямбды — [ RenderTargetResource #if WANTS_DRAW_MESH_EVENTS , Breadcrumb = Context.Breadcrumb #endif ]
848 Если (!RenderTargetResource->GetRenderTargetTexture()->GetDesc().IsMultisample())
850   Вызывает TransitionAndCopyTexture(RHICmdList, RenderTargetResource->GetRenderTargetTexture(), RenderTargetResource->TextureRHI, {})
853 Ветка препроцессора — #if WANTS_DRAW_MESH_EVENTS
854   Вызывает (*Breadcrumb)->End(RHICmdList)
855   Операция — delete Breadcrumb
```

<a id="sym-1330508"></a>

## UKismetRenderingLibrary::MakeSkinWeightInfo

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 879 · function

```
FSkelMeshSkinWeightInfo UKismetRenderingLibrary::MakeSkinWeightInfo(int32 Bone0,uint8 Weight0,int32 Bone1,uint8 Weight1,int32 Bone2,uint8 Weight2,int32 Bone3,uint8 Weight3)
```

AST · строки 879–892

```
881 Объявляет — FSkelMeshSkinWeightInfo Info;
882 Вызывает FMemory::Memzero(&Info, sizeof(FSkelMeshSkinWeightInfo))
883 Записывает в Info.Bones[0] значение Bone0
884 Записывает в Info.Weights[0] значение Weight0
885 Записывает в Info.Bones[1] значение Bone1
886 Записывает в Info.Weights[1] значение Weight1
887 Записывает в Info.Bones[2] значение Bone2
888 Записывает в Info.Weights[2] значение Weight2
889 Записывает в Info.Bones[3] значение Bone3
890 Записывает в Info.Weights[3] значение Weight3
891 Возвращает Info
```

<a id="sym-1330509"></a>

## UKismetRenderingLibrary::BreakSkinWeightInfo

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 895 · function

```
void UKismetRenderingLibrary::BreakSkinWeightInfo(FSkelMeshSkinWeightInfo InWeight,int32 & Bone0,uint8 & Weight0,int32 & Bone1,uint8 & Weight1,int32 & Bone2,uint8 & Weight2,int32 & Bone3,uint8 & Weight3)
```

AST · строки 895–906

```
897 Вызывает FMemory::Memzero(&InWeight, sizeof(FSkelMeshSkinWeightInfo))
898 Записывает в Bone0 значение InWeight.Bones[0]
899 Записывает в Weight0 значение InWeight.Weights[0]
900 Записывает в Bone1 значение InWeight.Bones[1]
901 Записывает в Weight1 значение InWeight.Weights[1]
902 Записывает в Bone2 значение InWeight.Bones[2]
903 Записывает в Weight2 значение InWeight.Weights[2]
904 Записывает в Bone3 значение InWeight.Bones[3]
905 Записывает в Weight3 значение InWeight.Weights[3]
```

<a id="sym-1330510"></a>

## UKismetRenderingLibrary::SetCastInsetShadowForAllAttachments

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 908 · function

```
void UKismetRenderingLibrary::SetCastInsetShadowForAllAttachments(UPrimitiveComponent * PrimitiveComponent,bool bCastInsetShadow,bool bLightAttachmentsAsGroup)
```

AST · строки 908–945

```
910 Если (PrimitiveComponent)
913   Вызывает PrimitiveComponent->SetCastInsetShadow(bCastInsetShadow)
914   Вызывает PrimitiveComponent->SetLightAttachmentsAsGroup(bLightAttachmentsAsGroup)
917   Объявляет — TArray<USceneComponent*, TInlineAllocator<8>> ProcessStack;
918   Вызывает ProcessStack.Append(PrimitiveComponent->GetAttachChildren())
921   Цикл с условием — while (ProcessStack.Num() > 0)
923     Объявляет — USceneComponent* Current = ProcessStack.Pop(EAllowShrinking::No);
924     Объявляет — UPrimitiveComponent* CurrentPrimitive = Cast<UPrimitiveComponent>(Current);
926     Если (CurrentPrimitive && CurrentPrimitive->ShouldComponentAddToScene())
928       Если (bLightAttachmentsAsGroup)
932         Вызывает CurrentPrimitive->SetLightAttachmentsAsGroup(false)
935       Вызывает CurrentPrimitive->SetCastInsetShadow(bCastInsetShadow)
938     Вызывает ProcessStack.Append(Current->GetAttachChildren())
941 Иначе
943   Вызывает FMessageLog("Blueprint").Warning(LOCTEXT("SetCastInsetShadowForAllAttachments_InvalidPrimitiveComponent", "SetCastInsetShadowForAllAttachments: PrimitiveComponent must be non-null."))
```

<a id="sym-1330511"></a>

## UKismetRenderingLibrary::CalculateProjectionMatrix

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 947 · function

```
FMatrix UKismetRenderingLibrary::CalculateProjectionMatrix(const FMinimalViewInfo & MinimalViewInfo)
```

Возвращает результат MinimalViewInfo.CalculateProjectionMatrix без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 947–950

```
949 Возвращает MinimalViewInfo.CalculateProjectionMatrix()
```

<a id="sym-1330512"></a>

## UKismetRenderingLibrary::EnablePathTracing

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 952 · function

```
void UKismetRenderingLibrary::EnablePathTracing(bool bEnablePathTracer)
```

AST · строки 952–962

```
954 Если (GEngine != nullptr && GEngine->GameViewport != nullptr)
956   Объявляет — FEngineShowFlags* EngineShowFlags = GEngine->GameViewport->GetEngineShowFlags();
957   Если (EngineShowFlags != nullptr)
959     Вызывает EngineShowFlags->SetPathTracing(bEnablePathTracer)
```

<a id="sym-1330513"></a>

## UKismetRenderingLibrary::RefreshPathTracingOutput

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 964 · function

```
void UKismetRenderingLibrary::RefreshPathTracingOutput()
```

AST · строки 964–974

```
966 Если (GEngine != nullptr && GEngine->GameViewport != nullptr)
968   Объявляет — UWorld* World = GEngine->GameViewport->GetWorld();
969   Если (World != nullptr && World->Scene != nullptr)
971     Вызывает World->Scene->InvalidatePathTracedOutput()
```

<a id="sym-1330514"></a>

## UKismetRenderingLibrary::NumPrecompilingPSOsRemaining

Source/Runtime/Engine/Private/KismetRenderingLibrary.cpp, строка 976 · function

```
int32 UKismetRenderingLibrary::NumPrecompilingPSOsRemaining()
```

AST · строки 976–979

```
978 Возвращает (int32)FShaderPipelineCache::NumPrecompilesRemaining()
```

<a id="sym-1330515"></a>

## UKismetStringLibrary::UKismetStringLibrary

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 18 · function

```
UKismetStringLibrary::UKismetStringLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–21

```
19 Инициализирует — : Super(ObjectInitializer)
20 Пустое тело функции.
```

<a id="sym-1330516"></a>

## UKismetStringLibrary::Concat_StrStr

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 23 · function

```
FString UKismetStringLibrary::Concat_StrStr(const FString & A,const FString & B)
```

AST · строки 23–32

```
26 Объявляет — FString StringResult;
27 Вызывает StringResult.Empty(A.Len() + B.Len() + 1)
28 Обновляет StringResult операцией += с A
29 Обновляет StringResult операцией += с B
31 Возвращает StringResult
```

<a id="sym-1330517"></a>

## UKismetStringLibrary::EqualEqual_StriStri

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 34 · function

```
bool UKismetStringLibrary::EqualEqual_StriStri(const FString & A,const FString & B)
```

AST · строки 34–37

```
36 Возвращает FCString::Stricmp(*A, *B) == 0
```

<a id="sym-1330518"></a>

## UKismetStringLibrary::EqualEqual_StrStr

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 39 · function

```
bool UKismetStringLibrary::EqualEqual_StrStr(const FString & A,const FString & B)
```

AST · строки 39–42

```
41 Возвращает FCString::Strcmp(*A, *B) == 0
```

<a id="sym-1330519"></a>

## UKismetStringLibrary::NotEqual_StriStri

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 44 · function

```
bool UKismetStringLibrary::NotEqual_StriStri(const FString & A,const FString & B)
```

AST · строки 44–47

```
46 Возвращает FCString::Stricmp(*A, *B) != 0
```

<a id="sym-1330520"></a>

## UKismetStringLibrary::NotEqual_StrStr

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 49 · function

```
bool UKismetStringLibrary::NotEqual_StrStr(const FString & A,const FString & B)
```

AST · строки 49–52

```
51 Возвращает FCString::Strcmp(*A, *B) != 0
```

<a id="sym-1330521"></a>

## UKismetStringLibrary::Len

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 54 · function

```
int32 UKismetStringLibrary::Len(const FString & S)
```

Возвращает результат S.Len без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает S.Len()
```

<a id="sym-1330522"></a>

## UKismetStringLibrary::IsEmpty

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 59 · function

```
bool UKismetStringLibrary::IsEmpty(const FString & InString)
```

Возвращает результат InString.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает InString.IsEmpty()
```

<a id="sym-1330523"></a>

## UKismetStringLibrary::Conv_DoubleToString

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 64 · function

```
FString UKismetStringLibrary::Conv_DoubleToString(double InDouble)
```

Возвращает результат FString::SanitizeFloat с аргументами InDouble. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает FString::SanitizeFloat(InDouble)
```

<a id="sym-1330524"></a>

## UKismetStringLibrary::Conv_IntToString

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 69 · function

```
FString UKismetStringLibrary::Conv_IntToString(int32 InInt)
```

AST · строки 69–72

```
71 Возвращает FString::Printf(TEXT("%d"), InInt)
```

<a id="sym-1330525"></a>

## UKismetStringLibrary::Conv_Int64ToString

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 74 · function

```
FString UKismetStringLibrary::Conv_Int64ToString(int64 InInt)
```

AST · строки 74–77

```
76 Возвращает FString::Printf(TEXT("%lld"), InInt)
```

<a id="sym-1330526"></a>

## UKismetStringLibrary::Conv_ByteToString

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 79 · function

```
FString UKismetStringLibrary::Conv_ByteToString(uint8 InByte)
```

AST · строки 79–82

```
81 Возвращает FString::Printf(TEXT("%d"), InByte)
```

<a id="sym-1330527"></a>

## UKismetStringLibrary::Conv_BoolToString

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 84 · function

```
FString UKismetStringLibrary::Conv_BoolToString(bool InBool)
```

AST · строки 84–87

```
86 Возвращает InBool ? TEXT("true") : TEXT("false")
```

<a id="sym-1330528"></a>

## UKismetStringLibrary::Conv_VectorToString

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 89 · function

```
FString UKismetStringLibrary::Conv_VectorToString(FVector InVec)
```

Возвращает результат InVec.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает InVec.ToString()
```

<a id="sym-1330529"></a>

## UKismetStringLibrary::Conv_Vector3fToString

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 94 · function

```
FString UKismetStringLibrary::Conv_Vector3fToString(FVector3f InVec)
```

Возвращает результат InVec.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает InVec.ToString()
```

<a id="sym-1330530"></a>

## UKismetStringLibrary::Conv_IntVectorToString

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 99 · function

```
FString UKismetStringLibrary::Conv_IntVectorToString(FIntVector InIntVec)
```

Возвращает результат InIntVec.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает InIntVec.ToString()
```

<a id="sym-1330531"></a>

## UKismetStringLibrary::Conv_IntVector2ToString

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 104 · function

```
FString UKismetStringLibrary::Conv_IntVector2ToString(FIntVector2 InIntVec2)
```

Возвращает результат InIntVec2.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает InIntVec2.ToString()
```

<a id="sym-1330532"></a>

## UKismetStringLibrary::Conv_IntPointToString

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 109 · function

```
FString UKismetStringLibrary::Conv_IntPointToString(FIntPoint InIntPoint)
```

Возвращает результат InIntPoint.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает InIntPoint.ToString()
```

<a id="sym-1330533"></a>

## UKismetStringLibrary::Conv_Vector2dToString

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 114 · function

```
FString UKismetStringLibrary::Conv_Vector2dToString(FVector2D InVec)
```

Возвращает результат InVec.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает InVec.ToString()
```

<a id="sym-1330534"></a>

## UKismetStringLibrary::Conv_RotatorToString

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 119 · function

```
FString UKismetStringLibrary::Conv_RotatorToString(FRotator InRot)
```

Возвращает результат InRot.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает InRot.ToString()
```

<a id="sym-1330535"></a>

## UKismetStringLibrary::Conv_TransformToString

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 124 · function

```
FString UKismetStringLibrary::Conv_TransformToString(const FTransform & InTrans)
```

AST · строки 124–127

```
126 Возвращает FString::Printf(TEXT("Translation: %s Rotation: %s Scale: %s"), *InTrans.GetTranslation().ToString(), *InTrans.Rotator().ToString(), *InTrans.GetScale3D().ToString())
```

<a id="sym-1330536"></a>

## UKismetStringLibrary::Conv_ObjectToString

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 129 · function

```
FString UKismetStringLibrary::Conv_ObjectToString(class UObject * InObj)
```

AST · строки 129–132

```
131 Возвращает (InObj != nullptr) ? InObj->GetName() : FString("None")
```

<a id="sym-1330537"></a>

## UKismetStringLibrary::Conv_BoxToString

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 134 · function

```
FString UKismetStringLibrary::Conv_BoxToString(const FBox & Box)
```

Возвращает результат Box.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает Box.ToString()
```

<a id="sym-1330538"></a>

## UKismetStringLibrary::Conv_BoxCenterAndExtentsToString

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 139 · function

```
FString UKismetStringLibrary::Conv_BoxCenterAndExtentsToString(const FBox & Box)
```

AST с фрагментами · строки 139–146

```
141 Объявляет — FVector Center = FVector::ZeroVector;
142 Объявляет — FVector Extents = FVector::ZeroVector;
143 Вызывает Box.GetCenterAndExtents(OUT Center, OUT Extents)
145 Возвращает FString::Printf(TEXT("Center: %s Extents: %s "), *Center.ToString(), *Extents.ToString())
```

<a id="sym-1330539"></a>

## UKismetStringLibrary::Conv_InputDeviceIdToString

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 148 · function

```
FString UKismetStringLibrary::Conv_InputDeviceIdToString(FInputDeviceId InDeviceId)
```

AST · строки 148–151

```
150 Возвращает FString::Printf(TEXT("%d"), InDeviceId.GetId())
```

<a id="sym-1330540"></a>

## UKismetStringLibrary::Conv_PlatformUserIdToString

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 153 · function

```
FString UKismetStringLibrary::Conv_PlatformUserIdToString(FPlatformUserId InPlatformUserId)
```

AST · строки 153–156

```
155 Возвращает FString::Printf(TEXT("%d"), InPlatformUserId.GetInternalId())
```

<a id="sym-1330541"></a>

## UKismetStringLibrary::Conv_ColorToString

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 158 · function

```
FString UKismetStringLibrary::Conv_ColorToString(FLinearColor C)
```

Возвращает результат C.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает C.ToString()
```

<a id="sym-1330542"></a>

## UKismetStringLibrary::Conv_NameToString

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 163 · function

```
FString UKismetStringLibrary::Conv_NameToString(FName InName)
```

Возвращает результат InName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает InName.ToString()
```

<a id="sym-1330543"></a>

## UKismetStringLibrary::Conv_MatrixToString

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 168 · function

```
FString UKismetStringLibrary::Conv_MatrixToString(const FMatrix & InMatrix)
```

Возвращает результат InMatrix.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает InMatrix.ToString()
```

<a id="sym-1330544"></a>

## UKismetStringLibrary::Conv_StringToName

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 173 · function

```
FName UKismetStringLibrary::Conv_StringToName(const FString & InString)
```

Возвращает результат FName с аргументами *InString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает FName(*InString)
```

<a id="sym-1330545"></a>

## UKismetStringLibrary::Conv_StringToInt

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 178 · function

```
int32 UKismetStringLibrary::Conv_StringToInt(const FString & InString)
```

Возвращает результат FCString::Atoi с аргументами *InString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает FCString::Atoi(*InString)
```

<a id="sym-1330546"></a>

## UKismetStringLibrary::Conv_StringToInt64

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 183 · function

```
int64 UKismetStringLibrary::Conv_StringToInt64(const FString & InString)
```

Возвращает результат FCString::Atoi64 с аргументами *InString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает FCString::Atoi64(*InString)
```

<a id="sym-1330547"></a>

## UKismetStringLibrary::Conv_StringToDouble

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 188 · function

```
double UKismetStringLibrary::Conv_StringToDouble(const FString & InString)
```

Возвращает результат FCString::Atod с аргументами *InString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает FCString::Atod(*InString)
```

<a id="sym-1330548"></a>

## UKismetStringLibrary::Conv_StringToVector

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 193 · function

```
void UKismetStringLibrary::Conv_StringToVector(const FString & InString,FVector & OutConvertedVector,bool & OutIsValid)
```

AST · строки 193–196

```
195 Записывает в OutIsValid значение OutConvertedVector.InitFromString(InString)
```

<a id="sym-1330549"></a>

## UKismetStringLibrary::Conv_StringToVector3f

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 198 · function

```
void UKismetStringLibrary::Conv_StringToVector3f(const FString & InString,FVector3f & OutConvertedVector,bool & OutIsValid)
```

AST · строки 198–201

```
200 Записывает в OutIsValid значение OutConvertedVector.InitFromString(InString)
```

<a id="sym-1330550"></a>

## UKismetStringLibrary::Conv_StringToVector2D

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 203 · function

```
void UKismetStringLibrary::Conv_StringToVector2D(const FString & InString,FVector2D & OutConvertedVector2D,bool & OutIsValid)
```

AST · строки 203–206

```
205 Записывает в OutIsValid значение OutConvertedVector2D.InitFromString(InString)
```

<a id="sym-1330551"></a>

## UKismetStringLibrary::Conv_StringToRotator

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 208 · function

```
void UKismetStringLibrary::Conv_StringToRotator(const FString & InString,FRotator & OutConvertedRotator,bool & OutIsValid)
```

AST · строки 208–211

```
210 Записывает в OutIsValid значение OutConvertedRotator.InitFromString(InString)
```

<a id="sym-1330552"></a>

## UKismetStringLibrary::Conv_StringToColor

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 213 · function

```
void UKismetStringLibrary::Conv_StringToColor(const FString & InString,FLinearColor & OutConvertedColor,bool & OutIsValid)
```

AST · строки 213–216

```
215 Записывает в OutIsValid значение OutConvertedColor.InitFromString(InString)
```

<a id="sym-1330553"></a>

## UKismetStringLibrary::BuildString_Double

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 218 · function

```
FString UKismetStringLibrary::BuildString_Double(const FString & AppendTo,const FString & Prefix,double InDouble,const FString & Suffix)
```

AST · строки 218–231

```
221 Объявляет — const FString DoubleStr = FString::SanitizeFloat(InDouble);
223 Объявляет — FString StringResult;
224 Вызывает StringResult.Empty(AppendTo.Len() + Prefix.Len() + DoubleStr.Len() + Suffix.Len() + 1)
225 Обновляет StringResult операцией += с AppendTo
226 Обновляет StringResult операцией += с Prefix
227 Обновляет StringResult операцией += с DoubleStr
228 Обновляет StringResult операцией += с Suffix
230 Возвращает StringResult
```

<a id="sym-1330554"></a>

## UKismetStringLibrary::BuildString_Int

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 233 · function

```
FString UKismetStringLibrary::BuildString_Int(const FString & AppendTo,const FString & Prefix,int32 InInt,const FString & Suffix)
```

AST · строки 233–246

```
236 Объявляет — const FString IntStr = FString::Printf(TEXT("%d"), InInt);
238 Объявляет — FString StringResult;
239 Вызывает StringResult.Empty(AppendTo.Len()+Prefix.Len()+IntStr.Len()+Suffix.Len()+1)
240 Обновляет StringResult операцией += с AppendTo
241 Обновляет StringResult операцией += с Prefix
242 Обновляет StringResult операцией += с IntStr
243 Обновляет StringResult операцией += с Suffix
245 Возвращает StringResult
```

<a id="sym-1330555"></a>

## UKismetStringLibrary::BuildString_Bool

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 248 · function

```
FString UKismetStringLibrary::BuildString_Bool(const FString & AppendTo,const FString & Prefix,bool InBool,const FString & Suffix)
```

AST · строки 248–261

```
251 Объявляет — const FString BoolStr = InBool ? TEXT("true") : TEXT("false");
253 Объявляет — FString StringResult;
254 Вызывает StringResult.Empty(AppendTo.Len()+Prefix.Len()+BoolStr.Len()+Suffix.Len()+1)
255 Обновляет StringResult операцией += с AppendTo
256 Обновляет StringResult операцией += с Prefix
257 Обновляет StringResult операцией += с BoolStr
258 Обновляет StringResult операцией += с Suffix
260 Возвращает StringResult
```

<a id="sym-1330556"></a>

## UKismetStringLibrary::BuildString_Vector

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 263 · function

```
FString UKismetStringLibrary::BuildString_Vector(const FString & AppendTo,const FString & Prefix,FVector InVector,const FString & Suffix)
```

AST · строки 263–276

```
266 Объявляет — const FString VecStr = InVector.ToString();
268 Объявляет — FString StringResult;
269 Вызывает StringResult.Empty(AppendTo.Len()+Prefix.Len()+VecStr.Len()+Suffix.Len()+1)
270 Обновляет StringResult операцией += с AppendTo
271 Обновляет StringResult операцией += с Prefix
272 Обновляет StringResult операцией += с VecStr
273 Обновляет StringResult операцией += с Suffix
275 Возвращает StringResult
```

<a id="sym-1330557"></a>

## UKismetStringLibrary::BuildString_IntVector

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 278 · function

```
FString UKismetStringLibrary::BuildString_IntVector(const FString & AppendTo,const FString & Prefix,FIntVector InIntVector,const FString & Suffix)
```

AST · строки 278–291

```
281 Объявляет — const FString VecStr = InIntVector.ToString();
283 Объявляет — FString StringResult;
284 Вызывает StringResult.Empty(AppendTo.Len() + Prefix.Len() + VecStr.Len() + Suffix.Len() + 1)
285 Обновляет StringResult операцией += с AppendTo
286 Обновляет StringResult операцией += с Prefix
287 Обновляет StringResult операцией += с VecStr
288 Обновляет StringResult операцией += с Suffix
290 Возвращает StringResult
```

<a id="sym-1330558"></a>

## UKismetStringLibrary::BuildString_IntVector2

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 293 · function

```
FString UKismetStringLibrary::BuildString_IntVector2(const FString & AppendTo,const FString & Prefix,FIntVector2 InIntVector2,const FString & Suffix)
```

AST · строки 293–306

```
296 Объявляет — const FString VecStr = InIntVector2.ToString();
298 Объявляет — FString StringResult;
299 Вызывает StringResult.Empty(AppendTo.Len() + Prefix.Len() + VecStr.Len() + Suffix.Len() + 1)
300 Обновляет StringResult операцией += с AppendTo
301 Обновляет StringResult операцией += с Prefix
302 Обновляет StringResult операцией += с VecStr
303 Обновляет StringResult операцией += с Suffix
305 Возвращает StringResult
```

<a id="sym-1330559"></a>

## UKismetStringLibrary::BuildString_Vector2d

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 308 · function

```
FString UKismetStringLibrary::BuildString_Vector2d(const FString & AppendTo,const FString & Prefix,FVector2D InVector2d,const FString & Suffix)
```

AST · строки 308–321

```
311 Объявляет — const FString VecStr = InVector2d.ToString();
313 Объявляет — FString StringResult;
314 Вызывает StringResult.Empty(AppendTo.Len()+Prefix.Len()+VecStr.Len()+Suffix.Len()+1)
315 Обновляет StringResult операцией += с AppendTo
316 Обновляет StringResult операцией += с Prefix
317 Обновляет StringResult операцией += с VecStr
318 Обновляет StringResult операцией += с Suffix
320 Возвращает StringResult
```

<a id="sym-1330560"></a>

## UKismetStringLibrary::BuildString_Rotator

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 323 · function

```
FString UKismetStringLibrary::BuildString_Rotator(const FString & AppendTo,const FString & Prefix,FRotator InRot,const FString & Suffix)
```

AST · строки 323–336

```
326 Объявляет — const FString RotStr = InRot.ToString();
328 Объявляет — FString StringResult;
329 Вызывает StringResult.Empty(AppendTo.Len()+Prefix.Len()+RotStr.Len()+Suffix.Len()+1)
330 Обновляет StringResult операцией += с AppendTo
331 Обновляет StringResult операцией += с Prefix
332 Обновляет StringResult операцией += с RotStr
333 Обновляет StringResult операцией += с Suffix
335 Возвращает StringResult
```

<a id="sym-1330561"></a>

## UKismetStringLibrary::BuildString_Object

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 338 · function

```
FString UKismetStringLibrary::BuildString_Object(const FString & AppendTo,const FString & Prefix,class UObject * InObj,const FString & Suffix)
```

AST · строки 338–351

```
341 Объявляет — const FString ObjStr = (InObj != NULL) ? InObj->GetName() : FString("None");
343 Объявляет — FString StringResult;
344 Вызывает StringResult.Empty(AppendTo.Len()+Prefix.Len()+ObjStr.Len()+Suffix.Len()+1)
345 Обновляет StringResult операцией += с AppendTo
346 Обновляет StringResult операцией += с Prefix
347 Обновляет StringResult операцией += с ObjStr
348 Обновляет StringResult операцией += с Suffix
350 Возвращает StringResult
```

<a id="sym-1330562"></a>

## UKismetStringLibrary::BuildString_Color

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 353 · function

```
FString UKismetStringLibrary::BuildString_Color(const FString & AppendTo,const FString & Prefix,FLinearColor InColor,const FString & Suffix)
```

AST · строки 353–366

```
356 Объявляет — const FString ColorStr = InColor.ToString();
358 Объявляет — FString StringResult;
359 Вызывает StringResult.Empty(AppendTo.Len()+Prefix.Len()+ColorStr.Len()+Suffix.Len()+1)
360 Обновляет StringResult операцией += с AppendTo
361 Обновляет StringResult операцией += с Prefix
362 Обновляет StringResult операцией += с ColorStr
363 Обновляет StringResult операцией += с Suffix
365 Возвращает StringResult
```

<a id="sym-1330563"></a>

## UKismetStringLibrary::BuildString_Name

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 368 · function

```
FString UKismetStringLibrary::BuildString_Name(const FString & AppendTo,const FString & Prefix,FName InName,const FString & Suffix)
```

AST · строки 368–381

```
371 Объявляет — const FString NameStr = InName.ToString();
373 Объявляет — FString StringResult;
374 Вызывает StringResult.Empty(AppendTo.Len()+Prefix.Len()+NameStr.Len()+Suffix.Len()+1)
375 Обновляет StringResult операцией += с AppendTo
376 Обновляет StringResult операцией += с Prefix
377 Обновляет StringResult операцией += с NameStr
378 Обновляет StringResult операцией += с Suffix
380 Возвращает StringResult
```

<a id="sym-1330564"></a>

## UKismetStringLibrary::GetSubstring

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 383 · function

```
FString UKismetStringLibrary::GetSubstring(const FString & SourceString,int32 StartIndex,int32 Length)
```

AST · строки 383–386

```
385 Возвращает (Length >= 0 ? SourceString.Mid(StartIndex, Length) : FString())
```

<a id="sym-1330565"></a>

## UKismetStringLibrary::FindSubstring

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 388 · function

```
int32 UKismetStringLibrary::FindSubstring(const FString & SearchIn,const FString & Substring,bool bUseCase,bool bSearchFromEnd,int32 StartPosition)
```

AST · строки 388–394

```
390 Объявляет — ESearchCase::Type Case = bUseCase ? ESearchCase::CaseSensitive : ESearchCase::IgnoreCase;
391 Объявляет — ESearchDir::Type Dir = bSearchFromEnd ? ESearchDir::FromEnd : ESearchDir::FromStart;
393 Возвращает SearchIn.Find(Substring, Case, Dir, StartPosition)
```

<a id="sym-1330566"></a>

## UKismetStringLibrary::Contains

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 396 · function

```
bool UKismetStringLibrary::Contains(const FString & SearchIn,const FString & Substring,bool bUseCase,bool bSearchFromEnd)
```

AST · строки 396–399

```
398 Возвращает FindSubstring(SearchIn, Substring, bUseCase, bSearchFromEnd) != -1
```

<a id="sym-1330567"></a>

## UKismetStringLibrary::GetCharacterAsNumber

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 401 · function

```
int32 UKismetStringLibrary::GetCharacterAsNumber(const FString & SourceString,int32 Index)
```

AST · строки 401–412

```
403 Если ((Index >= 0) && (Index < SourceString.Len()))
405   Возвращает (int32)(SourceString.GetCharArray()[Index])
407 Иначе
410   Возвращает 0
```

<a id="sym-1330568"></a>

## UKismetStringLibrary::ParseIntoArray

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 414 · function

```
TArray<FString> UKismetStringLibrary::ParseIntoArray(const FString & SourceString,const FString & Delimiter,const bool CullEmptyStrings)
```

AST · строки 414–419

```
416 Объявляет — TArray<FString> SeparatedStrings;
417 Объявляет — const int32 nArraySize = SourceString.ParseIntoArray(SeparatedStrings, *Delimiter, CullEmptyStrings);
418 Возвращает SeparatedStrings
```

<a id="sym-1330569"></a>

## UKismetStringLibrary::JoinStringArray

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 421 · function

```
FString UKismetStringLibrary::JoinStringArray(const TArray<FString> & SourceArray,const FString & Separator)
```

Возвращает результат FString::Join с аргументами SourceArray, *Separator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–424

```
423 Возвращает FString::Join(SourceArray, *Separator)
```

<a id="sym-1330570"></a>

## UKismetStringLibrary::GetCharacterArrayFromString

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 426 · function

```
TArray<FString> UKismetStringLibrary::GetCharacterArrayFromString(const FString & SourceString)
```

AST · строки 426–443

```
428 Объявляет — TArray<FString> SeparatedChars;
430 Если (!SourceString.IsEmpty())
432   Цикл — for (auto CharIt(SourceString.CreateConstIterator()); CharIt; ++CharIt)
434     Объявляет — TCHAR Char = *CharIt;
435     Вызывает SeparatedChars.Add(FString::ConstructFromPtrSize(&Char, 1))
439   Вызывает SeparatedChars.RemoveAt(SeparatedChars.Num() - 1, 1)
442 Возвращает SeparatedChars
```

<a id="sym-1330571"></a>

## UKismetStringLibrary::ToUpper

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 445 · function

```
FString UKismetStringLibrary::ToUpper(const FString & SourceString)
```

Возвращает результат SourceString.ToUpper без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 445–448

```
447 Возвращает SourceString.ToUpper()
```

<a id="sym-1330572"></a>

## UKismetStringLibrary::ToLower

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 450 · function

```
FString UKismetStringLibrary::ToLower(const FString & SourceString)
```

Возвращает результат SourceString.ToLower без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–453

```
452 Возвращает SourceString.ToLower()
```

<a id="sym-1330573"></a>

## UKismetStringLibrary::LeftPad

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 455 · function

```
FString UKismetStringLibrary::LeftPad(const FString & SourceString,int32 ChCount)
```

Возвращает результат SourceString.LeftPad с аргументами ChCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–458

```
457 Возвращает SourceString.LeftPad(ChCount)
```

<a id="sym-1330574"></a>

## UKismetStringLibrary::RightPad

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 460 · function

```
FString UKismetStringLibrary::RightPad(const FString & SourceString,int32 ChCount)
```

Возвращает результат SourceString.RightPad с аргументами ChCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 460–463

```
462 Возвращает SourceString.RightPad(ChCount)
```

<a id="sym-1330575"></a>

## UKismetStringLibrary::IsNumeric

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 465 · function

```
bool UKismetStringLibrary::IsNumeric(const FString & SourceString)
```

Возвращает результат SourceString.IsNumeric без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 465–468

```
467 Возвращает SourceString.IsNumeric()
```

<a id="sym-1330576"></a>

## UKismetStringLibrary::StartsWith

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 470 · function

```
bool UKismetStringLibrary::StartsWith(const FString & SourceString,const FString & InPrefix,ESearchCase::Type SearchCase)
```

Возвращает результат SourceString.StartsWith с аргументами InPrefix,SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–473

```
472 Возвращает SourceString.StartsWith(InPrefix,SearchCase)
```

<a id="sym-1330577"></a>

## UKismetStringLibrary::EndsWith

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 475 · function

```
bool UKismetStringLibrary::EndsWith(const FString & SourceString,const FString & InSuffix,ESearchCase::Type SearchCase)
```

Возвращает результат SourceString.EndsWith с аргументами InSuffix,SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–478

```
477 Возвращает SourceString.EndsWith(InSuffix,SearchCase)
```

<a id="sym-1330578"></a>

## UKismetStringLibrary::MatchesWildcard

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 480 · function

```
bool UKismetStringLibrary::MatchesWildcard(const FString & SourceString,const FString & Wildcard,ESearchCase::Type SearchCase)
```

Возвращает результат SourceString.MatchesWildcard с аргументами Wildcard, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–483

```
482 Возвращает SourceString.MatchesWildcard(Wildcard, SearchCase)
```

<a id="sym-1330579"></a>

## UKismetStringLibrary::Trim

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 485 · function

```
FString UKismetStringLibrary::Trim(const FString & SourceString)
```

AST · строки 485–489

```
487 Объявляет — FString Trimmed = SourceString.TrimStart();
488 Возвращает Trimmed
```

<a id="sym-1330580"></a>

## UKismetStringLibrary::TrimTrailing

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 491 · function

```
FString UKismetStringLibrary::TrimTrailing(const FString & SourceString)
```

AST · строки 491–495

```
493 Объявляет — FString Trimmed = SourceString.TrimEnd();
494 Возвращает Trimmed
```

<a id="sym-1330581"></a>

## UKismetStringLibrary::CullArray

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 497 · function

```
int32 UKismetStringLibrary::CullArray(const FString & SourceString,TArray<FString> & InArray)
```

Возвращает результат SourceString.CullArray с аргументами &InArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–500

```
499 Возвращает SourceString.CullArray(&InArray)
```

<a id="sym-1330582"></a>

## UKismetStringLibrary::Reverse

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 502 · function

```
FString UKismetStringLibrary::Reverse(const FString & SourceString)
```

AST · строки 502–508

```
505 Объявляет — FString Reversed = SourceString;
506 Вызывает Reversed.ReverseString()
507 Возвращает Reversed
```

<a id="sym-1330583"></a>

## UKismetStringLibrary::Replace

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 510 · function

```
FString UKismetStringLibrary::Replace(const FString & SourceString,const FString & From,const FString & To,ESearchCase::Type SearchCase)
```

Возвращает результат SourceString.Replace с аргументами *From, *To, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 510–513

```
512 Возвращает SourceString.Replace(*From, *To, SearchCase)
```

<a id="sym-1330584"></a>

## UKismetStringLibrary::ReplaceInline

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 515 · function

```
int32 UKismetStringLibrary::ReplaceInline(FString & SourceString,const FString & SearchText,const FString & ReplacementText,ESearchCase::Type SearchCase)
```

Возвращает результат SourceString.ReplaceInline с аргументами *SearchText, *ReplacementText, SearchCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 515–518

```
517 Возвращает SourceString.ReplaceInline(*SearchText, *ReplacementText, SearchCase)
```

<a id="sym-1330585"></a>

## UKismetStringLibrary::Split

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 520 · function

```
bool UKismetStringLibrary::Split(const FString & SourceString,const FString & InStr,FString & LeftS,FString & RightS,ESearchCase::Type SearchCase,ESearchDir::Type SearchDir)
```

Возвращает результат SourceString.Split с аргументами InStr, &LeftS, &RightS, SearchCase, SearchDir. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 520–523

```
522 Возвращает SourceString.Split(InStr, &LeftS, &RightS, SearchCase, SearchDir)
```

<a id="sym-1330586"></a>

## UKismetStringLibrary::Left

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 525 · function

```
FString UKismetStringLibrary::Left(const FString & SourceString,int32 Count)
```

Возвращает результат SourceString.Left с аргументами Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 525–528

```
527 Возвращает SourceString.Left(Count)
```

<a id="sym-1330587"></a>

## UKismetStringLibrary::LeftChop

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 530 · function

```
FString UKismetStringLibrary::LeftChop(const FString & SourceString,int32 Count)
```

Возвращает результат SourceString.LeftChop с аргументами Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 530–533

```
532 Возвращает SourceString.LeftChop(Count)
```

<a id="sym-1330588"></a>

## UKismetStringLibrary::Right

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 535 · function

```
FString UKismetStringLibrary::Right(const FString & SourceString,int32 Count)
```

Возвращает результат SourceString.Right с аргументами Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 535–538

```
537 Возвращает SourceString.Right(Count)
```

<a id="sym-1330589"></a>

## UKismetStringLibrary::RightChop

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 540 · function

```
FString UKismetStringLibrary::RightChop(const FString & SourceString,int32 Count)
```

Возвращает результат SourceString.RightChop с аргументами Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 540–543

```
542 Возвращает SourceString.RightChop(Count)
```

<a id="sym-1330590"></a>

## UKismetStringLibrary::Mid

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 545 · function

```
FString UKismetStringLibrary::Mid(const FString & SourceString,int32 Start,int32 Count=MAX_int32)
```

AST · строки 545–548

```
547 Возвращает (Count >= 0 ? SourceString.Mid(Start, Count) : FString())
```

<a id="sym-1330591"></a>

## UE::Private::FTokenizedStringNode::operator ==

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 559 · prototype

```
bool UE::Private::FTokenizedStringNode::operator ==(const FTokenizedStringNode &) const
```

Явное объявление · строки 559–559

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1330592"></a>

## TTreeDiffSpecification::AreValuesEqual

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 568 · function

```
bool TTreeDiffSpecification::AreValuesEqual(const UE::Private::FTokenizedStringNode & TreeNodeA,const UE::Private::FTokenizedStringNode & TreeNodeB) const
```

AST · строки 568–571

```
570 Возвращает TreeNodeA.StringView.TrimStartAndEnd() == TreeNodeB.StringView.TrimStartAndEnd()
```

<a id="sym-1330593"></a>

## TTreeDiffSpecification::AreMatching

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 573 · function

```
bool TTreeDiffSpecification::AreMatching(const UE::Private::FTokenizedStringNode & TreeNodeA,const UE::Private::FTokenizedStringNode & TreeNodeB) const
```

AST · строки 573–576

```
575 Возвращает TreeNodeA.LineIndex == TreeNodeB.LineIndex && TreeNodeA.TokenIndex == TreeNodeB.TokenIndex
```

<a id="sym-1330594"></a>

## TTreeDiffSpecification::GetChildren

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 578 · function

```
void TTreeDiffSpecification::GetChildren(const UE::Private::FTokenizedStringNode & InParent,TArray<UE::Private::FTokenizedStringNode> & OutChildren) const
```

AST · строки 578–621

```
580 Если (InParent.LineIndex == INDEX_NONE)
583   Объявляет — int32 LineIndex = 0;
584   Объявляет — FStringView RemainingView(InParent.StringView);
585   Цикл с условием — while (!RemainingView.IsEmpty())
587     Объявляет — int32 ChildSize;
588     Если (!RemainingView.FindChar('\n', ChildSize))
590       Записывает в ChildSize значение RemainingView.Len()
593     Объявляет — UE::Private::FTokenizedStringNode NextChild(InParent);
594     Записывает в NextChild.StringView значение FStringView(RemainingView.begin(), ChildSize)
595     Записывает в NextChild.LineIndex значение LineIndex++
596     Вызывает OutChildren.Add(NextChild)
598     Записывает в RemainingView значение FStringView(RemainingView.begin() + (ChildSize + 1), FMath::Max(0,RemainingView.Len() - (ChildSize + 1)))
601 Иначе
601   Если (InParent.TokenIndex == INDEX_NONE)
604     Объявляет — int32 TokenIndex = 0;
606     Объявляет — FRegexPattern TokenPattern(TEXT(R"(\w+|[^\w\s]+|[\s]+)"));
608     Объявляет — FRegexMatcher TokenMatcher(TokenPattern, FString(InParent.StringView));
610     Цикл с условием — while (TokenMatcher.FindNext())
612       Объявляет — const TCHAR* Begin = InParent.StringView.begin() + TokenMatcher.GetMatchBeginning();
613       Объявляет — const TCHAR* End = InParent.StringView.begin() + TokenMatcher.GetMatchEnding();
615       Объявляет — UE::Private::FTokenizedStringNode NextChild(InParent);
616       Записывает в NextChild.StringView значение FStringView(Begin, End-Begin)
617       Записывает в NextChild.TokenIndex значение TokenIndex++
618       Вызывает OutChildren.Add(NextChild)
```

<a id="sym-1330595"></a>

## TTreeDiffSpecification::ShouldMatchByValue

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 623 · function

```
bool TTreeDiffSpecification::ShouldMatchByValue(const UE::Private::FTokenizedStringNode & TreeNodeA) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 623–627

```
626 Возвращает true
```

<a id="sym-1330596"></a>

## TTreeDiffSpecification::ShouldInheritEqualFromChildren

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 629 · function

```
bool TTreeDiffSpecification::ShouldInheritEqualFromChildren(const UE::Private::FTokenizedStringNode & TreeNodeA,const UE::Private::FTokenizedStringNode & TreeNodeB) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 629–632

```
631 Возвращает true
```

<a id="sym-1330597"></a>

## UKismetStringLibrary::DiffString

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 635 · function

```
FString UKismetStringLibrary::DiffString(const FString & First,const FString & Second)
```

AST · строки 635–755

```
637 Объявляет — using namespace UE::Private;
639 Операция — class FStringDiffTree : public TAsyncTreeDifferences<FTokenizedStringNode> { public: FStringDiffTree(const FString& StringA, const FString& StringB) : TAsyncTreeDifferences<FTokenizedStringNode>(GetRootAttribute(StringA), GetRootAttribute(StringB)) {} // generates a text based explanation of the diff // and calls PrintLine for each line of the result FString CollectDifferences() const { FString Result; ForEach ( ETreeTraverseOrder::PreOrder, [&Result](const TUniquePtr<FStringDiffTree::DiffNodeType>& DiffNode)->ETreeTraverseControl { // the tree has multiple levels of granularity diffing the entire text, then lines, then tokens, // then individual characters. // Skip to the first diff of a line if (DiffNode->ValueA.LineIndex == INDEX_NONE && DiffNode->ValueB.LineIndex == INDEX_NONE) { return ETreeTraverseControl::Continue; } if (DiffNode->ValueA.TokenIndex == INDEX_NONE && DiffNode->ValueB.TokenIndex == INDEX_NONE) { // so that distances are consistent, replace tabs with spaces FString LeftString = FString(DiffNode->ValueA.StringView).Replace(TEXT("\t"), TEXT("  ")); FString RightString = FString(DiffNode->ValueB.StringView).Replace(TEXT("\t"), TEXT("  ")); switch (DiffNode->DiffResult) { case ETreeDiffResult::Invalid: break; case ETreeDiffResult::Identical: // empty string for no differences break; case ETreeDiffResult::MissingFromTree1: Result += FString::Printf(TEXT("+ [      | %04d ] %s\n"), DiffNode->ValueB.LineIndex + 1, *RightString); break; case ETreeDiffResult::MissingFromTree2: Result += FString::Printf(TEXT("- [ %04d |      ] %s\n"), DiffNode->ValueA.LineIndex + 1, *LeftString); break; case ETreeDiffResult::DifferentValues: { Result += FString::Printf(TEXT("~ [ %04d | %04d ]\n"), DiffNode->ValueA.LineIndex + 1, DiffNode->ValueB.LineIndex + 1); auto GrowString = [](FString& String, TCHAR Char, int32 NewLen) { while (String.Len() < NewLen) String.AppendChar(Char); }; FString LeftPadded = "                  "; FString Annotations = "                  "; FString RightPadded = "                  "; // the children of this node contain token diff info. Use it to generate two parallel diff strings that show what's changed
								for (TUniquePtr<FStringDiffTree::DiffNodeType>& TokenDiffNode : DiffNode->Children)
								{
									// so that distances are consistent, replace tabs with spaces
									LeftPadded += FString(TokenDiffNode->ValueA.StringView).Replace(TEXT("\t"), TEXT("  "));
									RightPadded += FString(TokenDiffNode->ValueB.StringView).Replace(TEXT("\t"), TEXT("  "));
							
									int32 NewLength = FMath::Max(RightPadded.Len(), LeftPadded.Len());
									GrowString(LeftPadded, ' ', NewLength);
									GrowString(RightPadded, ' ', NewLength);

									switch (TokenDiffNode->DiffResult)
									{
									case ETreeDiffResult::Invalid:
										check(false);
									case ETreeDiffResult::MissingFromTree1:
										GrowString(Annotations, 'v', NewLength);
										break;
									case ETreeDiffResult::MissingFromTree2:
										GrowString(Annotations, '^', NewLength);
										break;
									case ETreeDiffResult::DifferentValues:
										GrowString(Annotations, '~', NewLength);
										break;
									case ETreeDiffResult::Identical:
										GrowString(Annotations, ' ', NewLength); break; } } Result += LeftPadded + TEXT("\n"); Result += Annotations + TEXT("\n"); Result += RightPadded + TEXT("\n"); break; } } } return ETreeTraverseControl::SkipChildren; } ); return Result; } private: static TAttribute<TArray<FTokenizedStringNode>> GetRootAttribute(const FString& String) { return TAttribute<TArray<FTokenizedStringNode>>::CreateLambda([String]()->TArray<FTokenizedStringNode> { if(String.IsEmpty()) { return {}; } return {FTokenizedStringNode{String}}; }); } }
752 Объявляет — FStringDiffTree Difference(First, Second);
753 Вызывает Difference.FlushQueue()
754 Возвращает Difference.CollectDifferences()
```

<a id="sym-1330598"></a>

## UKismetStringLibrary::DiffString::FStringDiffTree::FStringDiffTree

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 642 · function

```
UKismetStringLibrary::DiffString::FStringDiffTree::FStringDiffTree(const FString & StringA,const FString & StringB)
```

AST · строки 642–644

```
643 Инициализирует — : TAsyncTreeDifferences<FTokenizedStringNode>(GetRootAttribute(StringA), GetRootAttribute(StringB))
644 Пустое тело функции.
```

<a id="sym-1330599"></a>

## UKismetStringLibrary::DiffString::FStringDiffTree::CollectDifferences

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 648 · function

```
FString UKismetStringLibrary::DiffString::FStringDiffTree::CollectDifferences() const
```

AST · строки 648–736

```
650 Объявляет — FString Result;
651 Вызывает ForEach ( ETreeTraverseOrder::PreOrder, [&Result](const TUniquePtr<FStringDiffTree::DiffNodeType>& DiffNode)->ETreeTraverseControl { // the tree has multiple levels of granularity diffing the entire text, then lines, then tokens, // then individual characters. // Skip to the first diff of a line if (DiffNode->ValueA.LineIndex == INDEX_NONE && DiffNode->ValueB.LineIndex == INDEX_NONE) { return ETreeTraverseControl::Continue; } if (DiffNode->ValueA.TokenIndex == INDEX_NONE && DiffNode->ValueB.TokenIndex == INDEX_NONE) { // so that distances are consistent, replace tabs with spaces FString LeftString = FString(DiffNode->ValueA.StringView).Replace(TEXT("\t"), TEXT("  ")); FString RightString = FString(DiffNode->ValueB.StringView).Replace(TEXT("\t"), TEXT("  ")); switch (DiffNode->DiffResult) { case ETreeDiffResult::Invalid: break; case ETreeDiffResult::Identical: // empty string for no differences break; case ETreeDiffResult::MissingFromTree1: Result += FString::Printf(TEXT("+ [      | %04d ] %s\n"), DiffNode->ValueB.LineIndex + 1, *RightString); break; case ETreeDiffResult::MissingFromTree2: Result += FString::Printf(TEXT("- [ %04d |      ] %s\n"), DiffNode->ValueA.LineIndex + 1, *LeftString); break; case ETreeDiffResult::DifferentValues: { Result += FString::Printf(TEXT("~ [ %04d | %04d ]\n"), DiffNode->ValueA.LineIndex + 1, DiffNode->ValueB.LineIndex + 1); auto GrowString = [](FString& String, TCHAR Char, int32 NewLen) { while (String.Len() < NewLen) String.AppendChar(Char); }; FString LeftPadded = "                  "; FString Annotations = "                  "; FString RightPadded = "                  "; // the children of this node contain token diff info. Use it to generate two parallel diff strings that show what's changed
								for (TUniquePtr<FStringDiffTree::DiffNodeType>& TokenDiffNode : DiffNode->Children)
								{
									// so that distances are consistent, replace tabs with spaces
									LeftPadded += FString(TokenDiffNode->ValueA.StringView).Replace(TEXT("\t"), TEXT("  "));
									RightPadded += FString(TokenDiffNode->ValueB.StringView).Replace(TEXT("\t"), TEXT("  "));
							
									int32 NewLength = FMath::Max(RightPadded.Len(), LeftPadded.Len());
									GrowString(LeftPadded, ' ', NewLength);
									GrowString(RightPadded, ' ', NewLength);

									switch (TokenDiffNode->DiffResult)
									{
									case ETreeDiffResult::Invalid:
										check(false);
									case ETreeDiffResult::MissingFromTree1:
										GrowString(Annotations, 'v', NewLength);
										break;
									case ETreeDiffResult::MissingFromTree2:
										GrowString(Annotations, '^', NewLength);
										break;
									case ETreeDiffResult::DifferentValues:
										GrowString(Annotations, '~', NewLength);
										break;
									case ETreeDiffResult::Identical:
										GrowString(Annotations, ' ', NewLength); break; } } Result += LeftPadded + TEXT("\n"); Result += Annotations + TEXT("\n"); Result += RightPadded + TEXT("\n"); break; } } } return ETreeTraverseControl::SkipChildren; } )
735 Возвращает Result
```

<a id="sym-1330600"></a>

## UKismetStringLibrary::DiffString::FStringDiffTree::CollectDifferences::__anonaaea57f10102

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 654 · function

```
ETreeTraverseControl UKismetStringLibrary::DiffString::FStringDiffTree::CollectDifferences::__anonaaea57f10102(const TUniquePtr<FStringDiffTree::DiffNodeType>& DiffNode)
```

Лямбда AST · строки 654–733

```
653 Захват лямбды — [&Result]
658 Если (DiffNode->ValueA.LineIndex == INDEX_NONE && DiffNode->ValueB.LineIndex == INDEX_NONE)
660   Возвращает ETreeTraverseControl::Continue
663 Если (DiffNode->ValueA.TokenIndex == INDEX_NONE && DiffNode->ValueB.TokenIndex == INDEX_NONE)
666   Объявляет — FString LeftString = FString(DiffNode->ValueA.StringView).Replace(TEXT("\t"), TEXT("  "));
667   Объявляет — FString RightString = FString(DiffNode->ValueB.StringView).Replace(TEXT("\t"), TEXT("  "));
669   Выбор ветви — switch (DiffNode->DiffResult)
671     Ветка ETreeDiffResult::Invalid
672       Выходит из ближайшего цикла или switch — break;
673     Ветка ETreeDiffResult::Identical
675       Выходит из ближайшего цикла или switch — break;
676     Ветка ETreeDiffResult::MissingFromTree1
677       Обновляет Result операцией += с FString::Printf(TEXT("+ [      | %04d ] %s\n"), DiffNode->ValueB.LineIndex + 1, *RightString)
678       Выходит из ближайшего цикла или switch — break;
679     Ветка ETreeDiffResult::MissingFromTree2
680       Обновляет Result операцией += с FString::Printf(TEXT("- [ %04d |      ] %s\n"), DiffNode->ValueA.LineIndex + 1, *LeftString)
681       Выходит из ближайшего цикла или switch — break;
682     Ветка ETreeDiffResult::DifferentValues
684       Обновляет Result операцией += с FString::Printf(TEXT("~ [ %04d | %04d ]\n"), DiffNode->ValueA.LineIndex + 1, DiffNode->ValueB.LineIndex + 1)
686       Объявляет — auto GrowString = [](FString& String, TCHAR Char, int32 NewLen) { while (String.Len() < NewLen) String.AppendChar(Char); };
691       Объявляет — FString LeftPadded = "                  ";
692       Объявляет — FString Annotations = "                  ";
693       Объявляет — FString RightPadded = "                  ";
695       Перебор — for (TUniquePtr<FStringDiffTree::DiffNodeType>& TokenDiffNode : DiffNode->Children)
698         Обновляет LeftPadded операцией += с FString(TokenDiffNode->ValueA.StringView).Replace(TEXT("\t"), TEXT("  "))
699         Обновляет RightPadded операцией += с FString(TokenDiffNode->ValueB.StringView).Replace(TEXT("\t"), TEXT("  "))
701         Объявляет — int32 NewLength = FMath::Max(RightPadded.Len(), LeftPadded.Len());
702         Вызывает GrowString(LeftPadded, ' ', NewLength)
703         Вызывает GrowString(RightPadded, ' ', NewLength)
705         Выбор ветви — switch (TokenDiffNode->DiffResult)
707           Ветка ETreeDiffResult::Invalid
708             Вызывает check(false)
709           Ветка ETreeDiffResult::MissingFromTree1
710             Вызывает GrowString(Annotations, 'v', NewLength)
711             Выходит из ближайшего цикла или switch — break;
712           Ветка ETreeDiffResult::MissingFromTree2
713             Вызывает GrowString(Annotations, '^', NewLength)
714             Выходит из ближайшего цикла или switch — break;
715           Ветка ETreeDiffResult::DifferentValues
716             Вызывает GrowString(Annotations, '~', NewLength)
717             Выходит из ближайшего цикла или switch — break;
718           Ветка ETreeDiffResult::Identical
719             Вызывает GrowString(Annotations, ' ', NewLength)
720             Выходит из ближайшего цикла или switch — break;
724       Обновляет Result операцией += с LeftPadded + TEXT("\n")
725       Обновляет Result операцией += с Annotations + TEXT("\n")
726       Обновляет Result операцией += с RightPadded + TEXT("\n")
728       Выходит из ближайшего цикла или switch — break;
732 Возвращает ETreeTraverseControl::SkipChildren
```

<a id="sym-1330601"></a>

## UKismetStringLibrary::DiffString::FStringDiffTree::CollectDifferences::__anonaaea57f10102::__anonaaea57f10202

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 687 · function

```
UKismetStringLibrary::DiffString::FStringDiffTree::CollectDifferences::__anonaaea57f10102::__anonaaea57f10202(FString& String, TCHAR Char, int32 NewLen)
```

Лямбда AST · строки 687–689

```
686 Захват лямбды — []
688 Цикл с условием — while (String.Len() < NewLen)
688   Вызывает String.AppendChar(Char)
```

<a id="sym-1330602"></a>

## UKismetStringLibrary::DiffString::FStringDiffTree::GetRootAttribute

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 739 · function

```
TAttribute<TArray<FTokenizedStringNode>> UKismetStringLibrary::DiffString::FStringDiffTree::GetRootAttribute(const FString & String)
```

AST · строки 739–749

```
741 Возвращает TAttribute<TArray<FTokenizedStringNode>>::CreateLambda([String]()->TArray<FTokenizedStringNode> { if(String.IsEmpty()) { return {}; } return {FTokenizedStringNode{String}}; })
```

<a id="sym-1330603"></a>

## UKismetStringLibrary::DiffString::FStringDiffTree::GetRootAttribute::__anonaaea57f10302

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 742 · function

```
TArray<FTokenizedStringNode> UKismetStringLibrary::DiffString::FStringDiffTree::GetRootAttribute::__anonaaea57f10302()
```

Лямбда AST · строки 742–748

```
741 Захват лямбды — [String]
743 Если (String.IsEmpty())
745   Возвращает {}
747 Возвращает {FTokenizedStringNode{String}}
```

<a id="sym-1330604"></a>

## UKismetStringLibrary::TimeSecondsToString

Source/Runtime/Engine/Private/KismetStringLibrary.cpp, строка 758 · function

```
FString UKismetStringLibrary::TimeSecondsToString(float InSeconds)
```

AST · строки 758–773

```
761 Объявляет — const TCHAR* NegativeModifier = InSeconds < 0.f? TEXT("-") : TEXT("");
762 Записывает в InSeconds значение FMath::Abs(InSeconds)
765 Объявляет — const int32 NumMinutes = FMath::FloorToInt(InSeconds/60.f);
767 Объявляет — const int32 NumSeconds = FMath::FloorToInt(InSeconds-(NumMinutes*60.f));
769 Объявляет — const int32 NumCentiseconds = FMath::FloorToInt((InSeconds - FMath::FloorToFloat(InSeconds)) * 100.f);
772 Возвращает FString::Printf(TEXT("%s%02d:%02d.%02d"), NegativeModifier, NumMinutes, NumSeconds, NumCentiseconds)
```

<a id="sym-1330605"></a>

## UKismetStringTableLibrary::GetTableId

Source/Runtime/Engine/Private/KismetStringTableLibrary.cpp, строка 12 · function

```
FName UKismetStringTableLibrary::GetTableId(const UStringTable * StringTable)
```

AST · строки 12–15

```
14 Возвращает StringTable ? StringTable->GetStringTableId() : FName()
```

<a id="sym-1330606"></a>

## UKismetStringTableLibrary::IsRegisteredTableId

Source/Runtime/Engine/Private/KismetStringTableLibrary.cpp, строка 18 · function

```
bool UKismetStringTableLibrary::IsRegisteredTableId(const FName TableId)
```

AST · строки 18–22

```
20 Объявляет — FStringTableConstPtr StringTable = FStringTableRegistry::Get().FindStringTable(TableId);
21 Возвращает StringTable.IsValid()
```

<a id="sym-1330607"></a>

## UKismetStringTableLibrary::IsRegisteredTableEntry

Source/Runtime/Engine/Private/KismetStringTableLibrary.cpp, строка 25 · function

```
bool UKismetStringTableLibrary::IsRegisteredTableEntry(const FName TableId,const FString & Key)
```

AST · строки 25–29

```
27 Объявляет — FStringTableConstPtr StringTable = FStringTableRegistry::Get().FindStringTable(TableId);
28 Возвращает StringTable.IsValid() && StringTable->FindEntry(Key).IsValid()
```

<a id="sym-1330608"></a>

## UKismetStringTableLibrary::GetTableNamespace

Source/Runtime/Engine/Private/KismetStringTableLibrary.cpp, строка 32 · function

```
FString UKismetStringTableLibrary::GetTableNamespace(const FName TableId)
```

AST · строки 32–41

```
34 Объявляет — FStringTableConstPtr StringTable = FStringTableRegistry::Get().FindStringTable(TableId);
35 Если (StringTable.IsValid())
37   Возвращает StringTable->GetNamespace()
40 Возвращает FString()
```

<a id="sym-1330609"></a>

## UKismetStringTableLibrary::GetTableEntrySourceString

Source/Runtime/Engine/Private/KismetStringTableLibrary.cpp, строка 44 · function

```
FString UKismetStringTableLibrary::GetTableEntrySourceString(const FName TableId,const FString & Key)
```

AST · строки 44–55

```
46 Объявляет — FString SourceString;
48 Объявляет — FStringTableConstPtr StringTable = FStringTableRegistry::Get().FindStringTable(TableId);
49 Если (StringTable.IsValid())
51   Вызывает StringTable->GetSourceString(Key, SourceString)
54 Возвращает SourceString
```

<a id="sym-1330610"></a>

## UKismetStringTableLibrary::GetTableEntryMetaData

Source/Runtime/Engine/Private/KismetStringTableLibrary.cpp, строка 58 · function

```
FString UKismetStringTableLibrary::GetTableEntryMetaData(const FName TableId,const FString & Key,const FName MetaDataId)
```

AST · строки 58–67

```
60 Объявляет — FStringTableConstPtr StringTable = FStringTableRegistry::Get().FindStringTable(TableId);
61 Если (StringTable.IsValid())
63   Возвращает StringTable->GetMetaData(Key, MetaDataId)
66 Возвращает FString()
```

<a id="sym-1330611"></a>

## UKismetStringTableLibrary::GetRegisteredStringTables

Source/Runtime/Engine/Private/KismetStringTableLibrary.cpp, строка 70 · function

```
TArray<FName> UKismetStringTableLibrary::GetRegisteredStringTables()
```

AST · строки 70–81

```
72 Объявляет — TArray<FName> RegisteredStringTableIds;
74 Вызывает FStringTableRegistry::Get().EnumerateStringTables([&](const FName& InTableId, const FStringTableConstRef& InStringTable) -> bool { RegisteredStringTableIds.Add(InTableId); return true; // continue enumeration })
80 Возвращает RegisteredStringTableIds
```

<a id="sym-1330612"></a>

## UKismetStringTableLibrary::GetRegisteredStringTables::__anon5e84ac190102

Source/Runtime/Engine/Private/KismetStringTableLibrary.cpp, строка 75 · function

```
bool UKismetStringTableLibrary::GetRegisteredStringTables::__anon5e84ac190102(const FName& InTableId, const FStringTableConstRef& InStringTable)
```

Лямбда AST · строки 75–78

```
74 Захват лямбды — [&]
76 Вызывает RegisteredStringTableIds.Add(InTableId)
77 Возвращает true
```

<a id="sym-1330613"></a>

## UKismetStringTableLibrary::GetKeysFromStringTable

Source/Runtime/Engine/Private/KismetStringTableLibrary.cpp, строка 84 · function

```
TArray<FString> UKismetStringTableLibrary::GetKeysFromStringTable(const FName TableId)
```

AST · строки 84–99

```
86 Объявляет — TArray<FString> KeysFromStringTable;
88 Объявляет — FStringTableConstPtr StringTable = FStringTableRegistry::Get().FindStringTable(TableId);
89 Если (StringTable.IsValid())
91   Вызывает StringTable->EnumerateSourceStrings([&](const FString& InKey, const FString& InSourceString) -> bool { KeysFromStringTable.Add(InKey); return true; // continue enumeration })
98 Возвращает KeysFromStringTable
```

<a id="sym-1330614"></a>

## UKismetStringTableLibrary::GetKeysFromStringTable::__anon5e84ac190202

Source/Runtime/Engine/Private/KismetStringTableLibrary.cpp, строка 92 · function

```
bool UKismetStringTableLibrary::GetKeysFromStringTable::__anon5e84ac190202(const FString& InKey, const FString& InSourceString)
```

Лямбда AST · строки 92–95

```
91 Захват лямбды — [&]
93 Вызывает KeysFromStringTable.Add(InKey)
94 Возвращает true
```

<a id="sym-1330615"></a>

## UKismetStringTableLibrary::GetMetaDataIdsFromStringTableEntry

Source/Runtime/Engine/Private/KismetStringTableLibrary.cpp, строка 102 · function

```
TArray<FName> UKismetStringTableLibrary::GetMetaDataIdsFromStringTableEntry(const FName TableId,const FString & Key)
```

AST · строки 102–117

```
104 Объявляет — TArray<FName> MetaDataIdsFromStringTable;
106 Объявляет — FStringTableConstPtr StringTable = FStringTableRegistry::Get().FindStringTable(TableId);
107 Если (StringTable.IsValid())
109   Вызывает StringTable->EnumerateMetaData(Key, [&](FName InMetaDataId, const FString& InMetaData) -> bool { MetaDataIdsFromStringTable.Add(InMetaDataId); return true; // continue enumeration })
116 Возвращает MetaDataIdsFromStringTable
```

<a id="sym-1330616"></a>

## UKismetStringTableLibrary::GetMetaDataIdsFromStringTableEntry::__anon5e84ac190302

Source/Runtime/Engine/Private/KismetStringTableLibrary.cpp, строка 110 · function

```
bool UKismetStringTableLibrary::GetMetaDataIdsFromStringTableEntry::__anon5e84ac190302(FName InMetaDataId, const FString& InMetaData)
```

Лямбда AST · строки 110–113

```
109 Захват лямбды — [&]
111 Вызывает MetaDataIdsFromStringTable.Add(InMetaDataId)
112 Возвращает true
```

<a id="sym-1330617"></a>

## UKismetStringTableLibrary::ExportTableToCSVString

Source/Runtime/Engine/Private/KismetStringTableLibrary.cpp, строка 120 · function

```
bool UKismetStringTableLibrary::ExportTableToCSVString(const FName TableId,FString & OutCSVString)
```

AST · строки 120–129

```
122 Если (FStringTableConstPtr StringTable = FStringTableRegistry::Get().FindStringTable(TableId))
124   Записывает в OutCSVString значение StringTable->ExportStringsToCSVString()
125   Возвращает true
128 Возвращает false
```

<a id="sym-1330618"></a>

## UKismetStringTableLibrary::ExportTableToCSVFile

Source/Runtime/Engine/Private/KismetStringTableLibrary.cpp, строка 132 · function

```
bool UKismetStringTableLibrary::ExportTableToCSVFile(const FName TableId,const FString & Filename)
```

AST · строки 132–140

```
134 Если (FStringTableConstPtr StringTable = FStringTableRegistry::Get().FindStringTable(TableId))
136   Возвращает StringTable->ExportStringsToCSVFile(Filename)
139 Возвращает false
```

<a id="sym-1330619"></a>

## UKismetStringTableLibrary::ImportTableFromCSVString

Source/Runtime/Engine/Private/KismetStringTableLibrary.cpp, строка 143 · function

```
bool UKismetStringTableLibrary::ImportTableFromCSVString(const FName TableId,const FString & CSVString)
```

AST · строки 143–151

```
145 Если (FStringTablePtr StringTable = FStringTableRegistry::Get().FindMutableStringTable(TableId))
147   Возвращает StringTable->ImportStringsFromCSVString(CSVString, *TableId.ToString())
150 Возвращает false
```

<a id="sym-1330620"></a>

## UKismetStringTableLibrary::ImportTableFromCSVFile

Source/Runtime/Engine/Private/KismetStringTableLibrary.cpp, строка 154 · function

```
bool UKismetStringTableLibrary::ImportTableFromCSVFile(const FName TableId,const FString & Filename)
```

AST · строки 154–162

```
156 Если (FStringTablePtr StringTable = FStringTableRegistry::Get().FindMutableStringTable(TableId))
158   Возвращает StringTable->ImportStringsFromCSVFile(Filename)
161 Возвращает false
```

<a id="sym-1330621"></a>

## UE::Blueprint::Private::Generic_SetStructurePropertyByName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 67 · function

```
void UE::Blueprint::Private::Generic_SetStructurePropertyByName(UObject * OwnerObject,FName StructPropertyName,const FStructProperty * SrcStructProperty,const void * SrcStructAddr)
```

AST · строки 67–100

```
69 Если (OwnerObject != nullptr)
71   Объявляет — const FStructProperty* DestStructProperty = FindFProperty<FStructProperty>(OwnerObject->GetClass(), StructPropertyName);
77   Объявляет — const bool bHasValidParameters = (DestStructProperty != nullptr) && (SrcStructProperty != nullptr) && (SrcStructAddr != nullptr) ;
83   Если (bHasValidParameters)
85     Объявляет — const UStruct* SourceStruct = SrcStructProperty->Struct;
86     Объявляет — const UStruct* DestStruct = DestStructProperty->Struct;
88     Если (ensure(SourceStruct && DestStruct))
92       Если (SourceStruct->IsChildOf(DestStruct))
94         Объявляет — void* DestStructAddr = DestStructProperty->ContainerPtrToValuePtr<void>(OwnerObject);
95         Вызывает DestStructProperty->CopyValuesInternal(DestStructAddr, SrcStructAddr, 1)
```

<a id="sym-1330622"></a>

## UE::Blueprint::Private::ConvertSceneDepthPriorityToEngineType

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 103 · function

```
ESceneDepthPriorityGroup UE::Blueprint::Private::ConvertSceneDepthPriorityToEngineType(EDrawDebugSceneDepthPriorityGroup DepthPriority)
```

AST · строки 103–107

```
105 Возвращает (DepthPriority == EDrawDebugSceneDepthPriorityGroup::World) ? ESceneDepthPriorityGroup::SDPG_World : ESceneDepthPriorityGroup::SDPG_Foreground
```

<a id="sym-1330623"></a>

## UKismetSystemLibrary::UKismetSystemLibrary

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 110 · function

```
UKismetSystemLibrary::UKismetSystemLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 110–126

```
111 Инициализирует — : Super(ObjectInitializer)
113 Вызывает FBlueprintSupport::RegisterBlueprintWarning( FBlueprintWarningDeclaration( UE::Blueprint::Private::PropertyGetFailedWarning, LOCTEXT("UE::Blueprint::Private::PropertyGetFailedWarning", "Property Get Failed") ) )
120 Вызывает FBlueprintSupport::RegisterBlueprintWarning( FBlueprintWarningDeclaration( UE::Blueprint::Private::PropertySetFailedWarning, LOCTEXT("UE::Blueprint::Private::PropertySetFailedWarning", "Property Set Failed") ) )
```

<a id="sym-1330624"></a>

## UKismetSystemLibrary::StackTraceImpl

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 128 · function

```
void UKismetSystemLibrary::StackTraceImpl(const FFrame & StackFrame)
```

AST · строки 128–132

```
130 Объявляет — const FString Trace = StackFrame.GetStackTrace();
131 Вызывает UE_LOGF(LogBlueprintUserMessages, Log, "\n%ls", *Trace)
```

<a id="sym-1330625"></a>

## UKismetSystemLibrary::RaiseScriptError

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 134 · function

```
void UKismetSystemLibrary::RaiseScriptError(const FString & ErrorMessage)
```

AST · строки 134–148

```
136 Ветка препроцессора — #if !(UE_BUILD_TEST || UE_BUILD_SHIPPING) || WITH_EDITOR
137   Объявляет — FFrame* TopFrame = FFrame::GetThreadLocalTopStackFrame();
138   Если (TopFrame)
140     Ветка препроцессора — #if WITH_EDITOR
141       Объявляет — const FBlueprintExceptionInfo ExceptionInfo(EBlueprintExceptionType::UserRaisedError, FText::FromString(ErrorMessage));
142       Вызывает FBlueprintCoreDelegates::ThrowScriptException(TopFrame->Object, *TopFrame, ExceptionInfo)
143       Ветка препроцессора — #else
144         Вызывает UE_LOGF(LogBlueprintUserMessages, Error, "%ls:\n%ls", *ErrorMessage, *TopFrame->GetStackTrace())
```

<a id="sym-1330626"></a>

## UKismetSystemLibrary::GetObjectName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 150 · function

```
FString UKismetSystemLibrary::GetObjectName(const UObject * Object)
```

Возвращает результат GetNameSafe с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает GetNameSafe(Object)
```

<a id="sym-1330627"></a>

## UKismetSystemLibrary::GetPathName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 155 · function

```
FString UKismetSystemLibrary::GetPathName(const UObject * Object)
```

Возвращает результат GetPathNameSafe с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает GetPathNameSafe(Object)
```

<a id="sym-1330628"></a>

## UKismetSystemLibrary::GetSoftObjectPath

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 160 · function

```
FSoftObjectPath UKismetSystemLibrary::GetSoftObjectPath(const UObject * Object)
```

Возвращает результат FSoftObjectPath с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает FSoftObjectPath(Object)
```

<a id="sym-1330629"></a>

## UKismetSystemLibrary::GetObjectFromSoftPath

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 166 · function

```
UObject * UKismetSystemLibrary::GetObjectFromSoftPath(const FSoftObjectPath & Path)
```

AST · строки 166–175

```
168 Объявляет — UObject* Object = nullptr;
169 Записывает в Object значение Path.ResolveObject()
170 Если (!Object)
172   Записывает в Object значение Path.TryLoad()
174 Возвращает Object
```

<a id="sym-1330630"></a>

## UKismetSystemLibrary::GetClassFromSoftPath

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 177 · function

```
UClass * UKismetSystemLibrary::GetClassFromSoftPath(const FSoftClassPath & Path)
```

AST · строки 177–186

```
179 Объявляет — UClass* Class = nullptr;
180 Записывает в Class значение Path.ResolveClass()
181 Если (!Class)
183   Записывает в Class значение Path.TryLoadClass<UObject>()
185 Возвращает Class
```

<a id="sym-1330631"></a>

## UKismetSystemLibrary::GetSystemPath

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 189 · function

```
FString UKismetSystemLibrary::GetSystemPath(const UObject * Object)
```

AST · строки 189–202

```
191 Если (Object && Object->IsAsset())
193   Объявляет — FString PackageFileName;
194   Объявляет — FString PackageFile;
195   Если (FPackageName::TryConvertLongPackageNameToFilename(Object->GetPackage()->GetName(), PackageFileName) && FPackageName::FindPackageFileWithoutExtension(PackageFileName, PackageFile))
198     Возвращает FPaths::ConvertRelativePathToFull(MoveTemp(PackageFile))
201 Возвращает FString()
```

<a id="sym-1330632"></a>

## UKismetSystemLibrary::GetDisplayName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 204 · function

```
FString UKismetSystemLibrary::GetDisplayName(const UObject * Object)
```

AST · строки 204–216

```
206 Если (const AActor* Actor = Cast<const AActor>(Object))
208   Возвращает Actor->GetActorNameOrLabel()
210 Иначе
210   Если (const UActorComponent* Component = Cast<const UActorComponent>(Object))
212     Возвращает Component->GetReadableName()
215 Возвращает Object ? Object->GetName() : FString()
```

<a id="sym-1330633"></a>

## UKismetSystemLibrary::GetClassDisplayName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 218 · function

```
FString UKismetSystemLibrary::GetClassDisplayName(const UClass * Class)
```

AST · строки 218–221

```
220 Возвращает Class ? Class->GetName() : FString()
```

<a id="sym-1330634"></a>

## UKismetSystemLibrary::GetSoftClassPath

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 223 · function

```
FSoftClassPath UKismetSystemLibrary::GetSoftClassPath(const UClass * Class)
```

Возвращает результат FSoftClassPath с аргументами Class. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает FSoftClassPath(Class)
```

<a id="sym-1330635"></a>

## UKismetSystemLibrary::GetClassTopLevelAssetPath

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 228 · function

```
FTopLevelAssetPath UKismetSystemLibrary::GetClassTopLevelAssetPath(const UClass * Class)
```

Возвращает результат FTopLevelAssetPath с аргументами Class. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–232

```
231 Возвращает FTopLevelAssetPath(Class)
```

<a id="sym-1330636"></a>

## UKismetSystemLibrary::GetStructTopLevelAssetPath

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 234 · function

```
FTopLevelAssetPath UKismetSystemLibrary::GetStructTopLevelAssetPath(const UScriptStruct * Struct)
```

Возвращает результат FTopLevelAssetPath с аргументами Struct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–238

```
237 Возвращает FTopLevelAssetPath(Struct)
```

<a id="sym-1330637"></a>

## UKismetSystemLibrary::GetEnumTopLevelAssetPath

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 240 · function

```
FTopLevelAssetPath UKismetSystemLibrary::GetEnumTopLevelAssetPath(const UEnum * Enum)
```

Возвращает результат FTopLevelAssetPath с аргументами Enum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–244

```
243 Возвращает FTopLevelAssetPath(Enum)
```

<a id="sym-1330638"></a>

## UKismetSystemLibrary::GetOuterObject

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 246 · function

```
UObject * UKismetSystemLibrary::GetOuterObject(const UObject * Object)
```

AST · строки 246–249

```
248 Возвращает Object ? Object->GetOuter() : nullptr
```

<a id="sym-1330639"></a>

## UKismetSystemLibrary::IsObjectCooked

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 252 · function

```
bool UKismetSystemLibrary::IsObjectCooked(const UObject * Object)
```

AST · строки 252–255

```
254 Возвращает Object && Object->GetPackage()->HasAnyPackageFlags(PKG_Cooked)
```

<a id="sym-1330640"></a>

## UKismetSystemLibrary::ObjectHasEditorOnlyData

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 257 · function

```
bool UKismetSystemLibrary::ObjectHasEditorOnlyData(const UObject * Object)
```

AST · строки 257–260

```
259 Возвращает Object && !Object->GetPackage()->HasAnyPackageFlags(PKG_FilterEditorOnly)
```

<a id="sym-1330641"></a>

## UKismetSystemLibrary::DuplicateObject

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 262 · function

```
UObject * UKismetSystemLibrary::DuplicateObject(const UObject * SourceObject,UObject * Outer,const FName Name)
```

AST · строки 262–265

```
264 Возвращает SourceObject ? ::DuplicateObject(SourceObject, Outer, Name) : nullptr
```

<a id="sym-1330642"></a>

## UKismetSystemLibrary::GetEngineVersion

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 268 · function

```
FString UKismetSystemLibrary::GetEngineVersion()
```

AST · строки 268–271

```
270 Возвращает FEngineVersion::Current().ToString()
```

<a id="sym-1330643"></a>

## UKismetSystemLibrary::GetBuildVersion

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 273 · function

```
FString UKismetSystemLibrary::GetBuildVersion()
```

Возвращает результат FApp::GetBuildVersion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает FApp::GetBuildVersion()
```

<a id="sym-1330644"></a>

## UKismetSystemLibrary::GetBuildConfiguration

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 278 · function

```
FString UKismetSystemLibrary::GetBuildConfiguration()
```

AST · строки 278–281

```
280 Возвращает LexToString(FApp::GetBuildConfiguration())
```

<a id="sym-1330645"></a>

## UKismetSystemLibrary::GetGameName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 283 · function

```
FString UKismetSystemLibrary::GetGameName()
```

AST · строки 283–286

```
285 Возвращает FString(FApp::GetProjectName())
```

<a id="sym-1330646"></a>

## UKismetSystemLibrary::GetProjectDirectory

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 288 · function

```
FString UKismetSystemLibrary::GetProjectDirectory()
```

AST · строки 288–291

```
290 Возвращает FPaths::ConvertRelativePathToFull(FPaths::ProjectDir())
```

<a id="sym-1330647"></a>

## UKismetSystemLibrary::GetProjectContentDirectory

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 293 · function

```
FString UKismetSystemLibrary::GetProjectContentDirectory()
```

AST · строки 293–296

```
295 Возвращает FPaths::ConvertRelativePathToFull(FPaths::ProjectContentDir())
```

<a id="sym-1330648"></a>

## UKismetSystemLibrary::GetProjectSavedDirectory

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 298 · function

```
FString UKismetSystemLibrary::GetProjectSavedDirectory()
```

AST · строки 298–301

```
300 Возвращает FPaths::ConvertRelativePathToFull(FPaths::ProjectSavedDir())
```

<a id="sym-1330649"></a>

## UKismetSystemLibrary::ConvertToRelativePath

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 303 · function

```
FString UKismetSystemLibrary::ConvertToRelativePath(const FString & InPath)
```

AST · строки 303–306

```
305 Возвращает IFileManager::Get().ConvertToRelativePath(*InPath)
```

<a id="sym-1330650"></a>

## UKismetSystemLibrary::ConvertToAbsolutePath

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 308 · function

```
FString UKismetSystemLibrary::ConvertToAbsolutePath(const FString & Filename)
```

Возвращает результат FPaths::ConvertRelativePathToFull с аргументами Filename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает FPaths::ConvertRelativePathToFull(Filename)
```

<a id="sym-1330651"></a>

## UKismetSystemLibrary::NormalizeFilename

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 313 · function

```
FString UKismetSystemLibrary::NormalizeFilename(const FString & InPath)
```

AST · строки 313–318

```
315 Объявляет — FString Normalized(InPath);
316 Вызывает FPaths::NormalizeFilename(Normalized)
317 Возвращает Normalized
```

<a id="sym-1330652"></a>

## UKismetSystemLibrary::GetGameBundleId

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 320 · function

```
FString UKismetSystemLibrary::GetGameBundleId()
```

AST · строки 320–323

```
322 Возвращает FString(FPlatformProcess::GetGameBundleId())
```

<a id="sym-1330653"></a>

## UKismetSystemLibrary::GetPlatformUserName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 325 · function

```
FString UKismetSystemLibrary::GetPlatformUserName()
```

AST · строки 325–328

```
327 Возвращает FString(FPlatformProcess::UserName())
```

<a id="sym-1330654"></a>

## UKismetSystemLibrary::GetPlatformUserDir

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 330 · function

```
FString UKismetSystemLibrary::GetPlatformUserDir()
```

AST · строки 330–333

```
332 Возвращает FString(FPlatformProcess::UserDir())
```

<a id="sym-1330655"></a>

## UKismetSystemLibrary::DoesImplementInterface

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 335 · function

```
bool UKismetSystemLibrary::DoesImplementInterface(const UObject * TestObject,TSubclassOf<UInterface> Interface)
```

AST · строки 335–343

```
337 Если (TestObject)
339   Возвращает UKismetSystemLibrary::DoesClassImplementInterface(TestObject->GetClass(), Interface)
342 Возвращает false
```

<a id="sym-1330656"></a>

## UKismetSystemLibrary::DoesClassImplementInterface

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 345 · function

```
bool UKismetSystemLibrary::DoesClassImplementInterface(const UClass * TestClass,TSubclassOf<UInterface> Interface)
```

AST · строки 345–359

```
347 Если (TestClass && Interface)
349   Если (!Interface->IsChildOf(UInterface::StaticClass()))
351     Вызывает LogRuntimeError(FText::Format(LOCTEXT("DoesClassImplementInterface.InvalidInterface", "Interface parameter {0} is not actually an interface."), FText::AsCultureInvariant(Interface->GetName())))
352     Возвращает false
355   Возвращает TestClass->ImplementsInterface(Interface)
358 Возвращает false
```

<a id="sym-1330657"></a>

## UKismetSystemLibrary::GetGameTimeInSeconds

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 361 · function

```
double UKismetSystemLibrary::GetGameTimeInSeconds(const UObject * WorldContextObject)
```

AST · строки 361–365

```
363 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
364 Возвращает World ? World->GetTimeSeconds() : 0.0
```

<a id="sym-1330658"></a>

## UKismetSystemLibrary::GetFrameCount

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 367 · function

```
int64 UKismetSystemLibrary::GetFrameCount()
```

AST · строки 367–370

```
369 Возвращает (int64) GFrameCounter
```

<a id="sym-1330659"></a>

## UKismetSystemLibrary::GetPlatformTime_Seconds

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 373 · function

```
double UKismetSystemLibrary::GetPlatformTime_Seconds()
```

Возвращает результат FPlatformTime::Seconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–376

```
375 Возвращает FPlatformTime::Seconds()
```

<a id="sym-1330660"></a>

## UKismetSystemLibrary::IsServer

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 379 · function

```
bool UKismetSystemLibrary::IsServer(const UObject * WorldContextObject)
```

AST · строки 379–383

```
381 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
382 Возвращает World ? (World->GetNetMode() != NM_Client) : false
```

<a id="sym-1330661"></a>

## UKismetSystemLibrary::IsDedicatedServer

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 385 · function

```
bool UKismetSystemLibrary::IsDedicatedServer(const UObject * WorldContextObject)
```

AST · строки 385–393

```
387 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
388 Если (World)
390   Возвращает (World->GetNetMode() == NM_DedicatedServer)
392 Возвращает IsRunningDedicatedServer()
```

<a id="sym-1330662"></a>

## UKismetSystemLibrary::IsStandalone

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 395 · function

```
bool UKismetSystemLibrary::IsStandalone(const UObject * WorldContextObject)
```

AST · строки 395–399

```
397 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
398 Возвращает World ? (World->GetNetMode() == NM_Standalone) : false
```

<a id="sym-1330663"></a>

## UKismetSystemLibrary::IsSplitScreen

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 401 · function

```
bool UKismetSystemLibrary::IsSplitScreen(const UObject * WorldContextObject)
```

Возвращает результат HasMultipleLocalPlayers с аргументами WorldContextObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–404

```
403 Возвращает HasMultipleLocalPlayers(WorldContextObject)
```

<a id="sym-1330664"></a>

## UKismetSystemLibrary::HasMultipleLocalPlayers

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 406 · function

```
bool UKismetSystemLibrary::HasMultipleLocalPlayers(const UObject * WorldContextObject)
```

AST · строки 406–410

```
408 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
409 Возвращает World ? GEngine->HasMultipleLocalPlayers(World) : false
```

<a id="sym-1330665"></a>

## UKismetSystemLibrary::IsPackagedForDistribution

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 412 · function

```
bool UKismetSystemLibrary::IsPackagedForDistribution()
```

Возвращает результат FPlatformMisc::IsPackagedForDistribution без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–415

```
414 Возвращает FPlatformMisc::IsPackagedForDistribution()
```

<a id="sym-1330666"></a>

## UKismetSystemLibrary::GetUniqueDeviceId

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 417 · function

```
FString UKismetSystemLibrary::GetUniqueDeviceId()
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–420

```
419 Возвращает FString()
```

<a id="sym-1330667"></a>

## UKismetSystemLibrary::GetDeviceId

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 422 · function

```
FString UKismetSystemLibrary::GetDeviceId()
```

Возвращает результат FPlatformMisc::GetDeviceId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–425

```
424 Возвращает FPlatformMisc::GetDeviceId()
```

<a id="sym-1330668"></a>

## UKismetSystemLibrary::Conv_ObjectToClass

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 427 · function

```
UClass * UKismetSystemLibrary::Conv_ObjectToClass(UObject * Object,TSubclassOf<UObject> Class)
```

AST · строки 427–430

```
429 Возвращает Cast<UClass>(Object)
```

<a id="sym-1330669"></a>

## UKismetSystemLibrary::Conv_InterfaceToObject

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 432 · function

```
UObject * UKismetSystemLibrary::Conv_InterfaceToObject(const FScriptInterface & Interface)
```

Возвращает результат Interface.GetObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–435

```
434 Возвращает Interface.GetObject()
```

<a id="sym-1330670"></a>

## UKismetSystemLibrary::IsValidInterface

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 437 · function

```
bool UKismetSystemLibrary::IsValidInterface(const FScriptInterface & Interface)
```

AST · строки 437–440

```
439 Возвращает IsValid(Interface.GetObject())
```

<a id="sym-1330671"></a>

## UKismetSystemLibrary::LogString

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 442 · function

```
void UKismetSystemLibrary::LogString(const FString & InString,bool bPrintToLog)
```

AST · строки 442–454

```
444 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING // Do not Print in Shipping or Test unless explictly enabled.
445   Если (bPrintToLog)
447     Вызывает UE_LOGF(LogBlueprintUserMessages, Log, "%ls", *InString)
449   Иначе
451     Вызывает UE_LOGF(LogBlueprintUserMessages, Verbose, "%ls", *InString)
```

<a id="sym-1330672"></a>

## UKismetSystemLibrary::PrintString

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 456 · function

```
void UKismetSystemLibrary::PrintString(const UObject * WorldContextObject,const FString & InString,bool bPrintToScreen,bool bPrintToLog,FLinearColor TextColor,float Duration,const FName Key)
```

AST · строки 456–542

```
458 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING // Do not Print in Shipping or Test unless explictly enabled.
460   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::ReturnNull);
461   Объявляет — FString Prefix;
462   Если (World)
464     Если (World->WorldType == EWorldType::PIE)
466       Выбор ветви — switch(World->GetNetMode())
468         Ветка NM_Client
471           Записывает в Prefix значение FString::Printf(TEXT("Client %d: "), UE::GetPlayInEditorID())
472           Выходит из ближайшего цикла или switch — break;
473         Ветка NM_DedicatedServer
474         Ветка NM_ListenServer
475           Записывает в Prefix значение FString::Printf(TEXT("Server: "))
476           Выходит из ближайшего цикла или switch — break;
477         Ветка NM_Standalone
478           Выходит из ближайшего цикла или switch — break;
483   Ветка препроцессора — #if DO_BLUEPRINT_GUARD
484     Если (UE::Blueprint::Private::bBlamePrintString && !FBlueprintContextTracker::Get().GetCurrentScriptStack().IsEmpty())
486       Объявляет — const TArrayView<const FFrame* const> ScriptStack = FBlueprintContextTracker::Get().GetCurrentScriptStack();
487       Записывает в Prefix значение FString::Printf(TEXT("Blueprint Object: %s\nBlueprint Function: %s\n%s"), *ScriptStack.Last()->Node->GetPackage()->GetPathName(), *ScriptStack.Last()->Node->GetName(), *Prefix)
494   Объявляет — const FString FinalDisplayString = Prefix + InString;
495   Объявляет — FString FinalLogString = FinalDisplayString;
497   Объявляет — static const FBoolConfigValueHelper DisplayPrintStringSource(TEXT("Kismet"), TEXT("bLogPrintStringSource"), GEngineIni);
498   Если (DisplayPrintStringSource)
500     Объявляет — const FString SourceObjectPrefix = FString::Printf(TEXT("[%s] "), *GetNameSafe(WorldContextObject));
501     Записывает в FinalLogString значение SourceObjectPrefix + FinalLogString
504   Если (bPrintToLog)
506     Вызывает UE_LOGF(LogBlueprintUserMessages, Log, "%ls", *FinalLogString)
508     Объявляет — APlayerController* PC = (WorldContextObject ? UGameplayStatics::GetPlayerController(WorldContextObject, 0) : NULL);
509     Объявляет — ULocalPlayer* LocalPlayer = (PC ? Cast<ULocalPlayer>(PC->Player) : NULL);
510     Если (LocalPlayer && LocalPlayer->ViewportClient && LocalPlayer->ViewportClient->ViewportConsole)
512       Вызывает LocalPlayer->ViewportClient->ViewportConsole->OutputText(FinalDisplayString)
515   Иначе
517     Вызывает UE_LOGF(LogBlueprintUserMessages, Verbose, "%ls", *FinalLogString)
521   Если (bPrintToScreen)
523     Если (GAreScreenMessagesEnabled)
525       Если (GConfig && Duration < 0)
527         Вызывает GConfig->GetFloat( TEXT("Kismet"), TEXT("PrintStringDuration"), Duration, GEngineIni )
529       Объявляет — uint64 InnerKey = -1;
530       Если (Key != NAME_None)
532         Записывает в InnerKey значение GetTypeHash(Key)
534       Вызывает GEngine->AddOnScreenDebugMessage(InnerKey, Duration, TextColor.ToFColor(true), FinalDisplayString)
536     Иначе
538       Вызывает UE_LOGF(LogBlueprint, VeryVerbose, "Screen messages disabled (!GAreScreenMessagesEnabled).  Cannot print to screen.")
```

<a id="sym-1330673"></a>

## UKismetSystemLibrary::PrintText

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 544 · function

```
void UKismetSystemLibrary::PrintText(const UObject * WorldContextObject,const FText InText,bool bPrintToScreen,bool bPrintToLog,FLinearColor TextColor,float Duration,const FName Key)
```

AST · строки 544–549

```
546 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING // Do not Print in Shipping or Test unless explictly enabled.
547   Вызывает PrintString(WorldContextObject, InText.ToString(), bPrintToScreen, bPrintToLog, TextColor, Duration, Key)
```

<a id="sym-1330674"></a>

## UKismetSystemLibrary::PrintWarning

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 551 · function

```
void UKismetSystemLibrary::PrintWarning(const FString & InString)
```

AST · строки 551–556

```
553 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || USE_LOGGING_IN_SHIPPING // Do not Print in Shipping or Test unless explictly enabled.
554   Вызывает PrintString(NULL, InString, true, true)
```

<a id="sym-1330675"></a>

## UKismetSystemLibrary::SetWindowTitle

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 558 · function

```
void UKismetSystemLibrary::SetWindowTitle(const FText & Title)
```

AST · строки 558–569

```
560 Объявляет — UGameEngine* GameEngine = Cast<UGameEngine>(GEngine);
561 Если (GameEngine != nullptr)
563   Объявляет — TSharedPtr<SWindow> GameViewportWindow = GameEngine->GameViewportWindow.Pin();
564   Если (GameViewportWindow.IsValid())
566     Вызывает GameViewportWindow->SetTitle(Title)
```

<a id="sym-1330676"></a>

## UKismetSystemLibrary::ExecuteConsoleCommand

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 571 · function

```
void UKismetSystemLibrary::ExecuteConsoleCommand(const UObject * WorldContextObject,const FString & Command,APlayerController * Player)
```

AST · строки 571–591

```
573 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::ReturnNull);
577 Если (IConsoleManager::Get().ProcessUserConsoleInput(*Command, *GLog, World) == false)
579   Объявляет — APlayerController* TargetPC = Player || !World ? Player : World->GetFirstPlayerController();
582   Если (TargetPC)
584     Вызывает TargetPC->ConsoleCommand(Command, true)
586   Иначе
588     Вызывает GEngine->Exec(World, *Command)
```

<a id="sym-1330677"></a>

## UKismetSystemLibrary::GetConsoleVariableStringValue

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 593 · function

```
FString UKismetSystemLibrary::GetConsoleVariableStringValue(const FString & VariableName)
```

AST · строки 593–608

```
595 Объявляет — FString Value;
597 Объявляет — IConsoleVariable* Variable = IConsoleManager::Get().FindConsoleVariable(*VariableName);
598 Если (Variable)
600   Записывает в Value значение Variable->GetString()
602 Иначе
604   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "Failed to find console variable '%ls'.", *VariableName)
607 Возвращает Value
```

<a id="sym-1330678"></a>

## UKismetSystemLibrary::GetConsoleVariableFloatValue

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 610 · function

```
float UKismetSystemLibrary::GetConsoleVariableFloatValue(const FString & VariableName)
```

AST · строки 610–625

```
612 Объявляет — float Value = 0.0f;
614 Объявляет — IConsoleVariable* Variable = IConsoleManager::Get().FindConsoleVariable(*VariableName);
615 Если (Variable)
617   Записывает в Value значение Variable->GetFloat()
619 Иначе
621   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "Failed to find console variable '%ls'.", *VariableName)
624 Возвращает Value
```

<a id="sym-1330679"></a>

## UKismetSystemLibrary::GetConsoleVariableIntValue

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 627 · function

```
int32 UKismetSystemLibrary::GetConsoleVariableIntValue(const FString & VariableName)
```

AST · строки 627–642

```
629 Объявляет — int32 Value = 0;
631 Объявляет — IConsoleVariable* Variable = IConsoleManager::Get().FindConsoleVariable(*VariableName);
632 Если (Variable)
634   Записывает в Value значение Variable->GetInt()
636 Иначе
638   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "Failed to find console variable '%ls'.", *VariableName)
641 Возвращает Value
```

<a id="sym-1330680"></a>

## UKismetSystemLibrary::GetConsoleVariableBoolValue

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 644 · function

```
bool UKismetSystemLibrary::GetConsoleVariableBoolValue(const FString & VariableName)
```

AST · строки 644–647

```
646 Возвращает (GetConsoleVariableIntValue(VariableName) != 0)
```

<a id="sym-1330681"></a>

## UKismetSystemLibrary::QuitGame

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 650 · function

```
void UKismetSystemLibrary::QuitGame(const UObject * WorldContextObject,class APlayerController * SpecificPlayer,TEnumAsByte<EQuitPreference::Type> QuitPreference,bool bIgnorePlatformRestrictions)
```

AST · строки 650–671

```
652 Объявляет — APlayerController* TargetPC = SpecificPlayer ? SpecificPlayer : UGameplayStatics::GetPlayerController(WorldContextObject, 0);
653 Если ( TargetPC )
655   Если ( QuitPreference == EQuitPreference::Background)
657     Вызывает TargetPC->ConsoleCommand("quit background")
659   Иначе
661     Если (bIgnorePlatformRestrictions)
663       Вызывает TargetPC->ConsoleCommand("quit force")
665     Иначе
667       Вызывает TargetPC->ConsoleCommand("quit")
```

<a id="sym-1330682"></a>

## UKismetSystemLibrary::QuitEditor

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 674 · function

```
void UKismetSystemLibrary::QuitEditor()
```

AST · строки 674–677

```
676 Вызывает GEngine->Exec(nullptr, TEXT("QUIT_EDITOR"), *GLog)
```

<a id="sym-1330683"></a>

## UKismetSystemLibrary::K2_IsValidTimerHandle

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 680 · function

```
bool UKismetSystemLibrary::K2_IsValidTimerHandle(FTimerHandle TimerHandle)
```

Возвращает результат TimerHandle.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 680–683

```
682 Возвращает TimerHandle.IsValid()
```

<a id="sym-1330684"></a>

## UKismetSystemLibrary::K2_InvalidateTimerHandle

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 685 · function

```
FTimerHandle UKismetSystemLibrary::K2_InvalidateTimerHandle(FTimerHandle & TimerHandle)
```

AST · строки 685–689

```
687 Вызывает TimerHandle.Invalidate()
688 Возвращает TimerHandle
```

<a id="sym-1330685"></a>

## UKismetSystemLibrary::K2_SetTimer

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 691 · function

```
FTimerHandle UKismetSystemLibrary::K2_SetTimer(UObject * Object,FString FunctionName,float Time,bool bLooping,bool bMaxOncePerFrame,float InitialStartDelay,float InitialStartDelayVariance)
```

AST · строки 691–711

```
693 Объявляет — FName const FunctionFName(*FunctionName);
695 Если (Object)
697   Объявляет — UFunction* const Func = Object->FindFunction(FunctionFName);
698   Если ( Func && (Func->ParmsSize > 0) )
703     Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "SetTimer passed a function (%ls) that expects parameters.", *FunctionName)
704     Возвращает FTimerHandle()
708 Объявляет — FTimerDynamicDelegate Delegate;
709 Вызывает Delegate.BindUFunction(Object, FunctionFName)
710 Возвращает K2_SetTimerDelegate(Delegate, Time, bLooping, bMaxOncePerFrame, InitialStartDelay)
```

<a id="sym-1330686"></a>

## UKismetSystemLibrary::K2_SetTimerForNextTick

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 713 · function

```
FTimerHandle UKismetSystemLibrary::K2_SetTimerForNextTick(UObject * Object,FString FunctionName)
```

AST · строки 713–733

```
715 Объявляет — FName const FunctionFName(*FunctionName);
717 Если (Object)
719   Объявляет — UFunction* const Func = Object->FindFunction(FunctionFName);
720   Если (Func && (Func->ParmsSize > 0))
725     Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "SetTimerForNextTick passed a function (%ls) that expects parameters.", *FunctionName)
726     Возвращает FTimerHandle()
730 Объявляет — FTimerDynamicDelegate Delegate;
731 Вызывает Delegate.BindUFunction(Object, FunctionFName)
732 Возвращает K2_SetTimerForNextTickDelegate(Delegate)
```

<a id="sym-1330687"></a>

## UKismetSystemLibrary::K2_SetTimerDelegate

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 735 · function

```
FTimerHandle UKismetSystemLibrary::K2_SetTimerDelegate(FTimerDynamicDelegate Delegate,float Time,bool bLooping,bool bMaxOncePerFrame,float InitialStartDelay,float InitialStartDelayVariance)
```

AST · строки 735–764

```
737 Объявляет — FTimerHandle Handle;
738 Если (Delegate.IsBound())
740   Объявляет — const UWorld* const World = GEngine->GetWorldFromContextObject(Delegate.GetUObject(), EGetWorldErrorMode::LogAndReturnNull);
741   Если (World)
743     Обновляет InitialStartDelay операцией += с FMath::RandRange(-InitialStartDelayVariance, InitialStartDelayVariance)
744     Если (Time <= 0.f || (Time + InitialStartDelay) < 0.f)
746       Объявляет — FString ObjectName = GetNameSafe(Delegate.GetUObject());
747       Объявляет — FString FunctionName = Delegate.GetFunctionName().ToString();
748       Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("%s %s SetTimer passed a negative or zero time. The associated timer may fail to be created/fire! If using InitialStartDelayVariance, be sure it is smaller than (Time + InitialStartDelay)."), *ObjectName, *FunctionName), ELogVerbosity::Warning)
751     Объявляет — FTimerManager& TimerManager = World->GetTimerManager();
752     Записывает в Handle значение TimerManager.K2_FindDynamicTimerHandle(Delegate)
753     Вызывает TimerManager.SetTimer(Handle, Delegate, Time, FTimerManagerTimerParameters { .bLoop = bLooping, .bMaxOncePerFrame = bMaxOncePerFrame, .FirstDelay = Time + InitialStartDelay })
756 Иначе
758   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "SetTimer passed a bad function (%ls) or object (%ls)", *Delegate.GetFunctionName().ToString(), *GetNameSafe(Delegate.GetUObject()))
763 Возвращает Handle
```

<a id="sym-1330688"></a>

## UKismetSystemLibrary::K2_SetTimerForNextTickDelegate

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 766 · function

```
FTimerHandle UKismetSystemLibrary::K2_SetTimerForNextTickDelegate(FTimerDynamicDelegate Delegate)
```

AST · строки 766–786

```
768 Объявляет — FTimerHandle Handle;
769 Если (Delegate.IsBound())
771   Объявляет — const UWorld* const World = GEngine->GetWorldFromContextObject(Delegate.GetUObject(), EGetWorldErrorMode::LogAndReturnNull);
772   Если (World)
774     Объявляет — FTimerManager& TimerManager = World->GetTimerManager();
775     Записывает в Handle значение TimerManager.SetTimerForNextTick(Delegate)
778 Иначе
780   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "SetTimerForNextTick passed a bad function (%ls) or object (%ls)", *Delegate.GetFunctionName().ToString(), *GetNameSafe(Delegate.GetUObject()))
785 Возвращает Handle
```

<a id="sym-1330689"></a>

## UKismetSystemLibrary::K2_ClearTimer

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 788 · function

```
void UKismetSystemLibrary::K2_ClearTimer(UObject * Object,FString FunctionName)
```

AST · строки 788–794

```
790 Объявляет — FTimerDynamicDelegate Delegate;
791 Вызывает Delegate.BindUFunction(Object, *FunctionName)
793 Вызывает K2_ClearTimerDelegate(Delegate)
```

<a id="sym-1330690"></a>

## UKismetSystemLibrary::K2_ClearTimerDelegate

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 796 · function

```
void UKismetSystemLibrary::K2_ClearTimerDelegate(FTimerDynamicDelegate Delegate)
```

AST · строки 796–814

```
798 Если (Delegate.IsBound())
800   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(Delegate.GetUObject(), EGetWorldErrorMode::LogAndReturnNull);
801   Если (World)
803     Объявляет — FTimerManager& TimerManager = World->GetTimerManager();
804     Объявляет — FTimerHandle Handle = TimerManager.K2_FindDynamicTimerHandle(Delegate);
805     Вызывает TimerManager.ClearTimer(Handle)
808 Иначе
810   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "ClearTimer passed a bad function (%ls) or object (%ls)", *Delegate.GetFunctionName().ToString(), *GetNameSafe(Delegate.GetUObject()))
```

<a id="sym-1330691"></a>

## UKismetSystemLibrary::K2_ClearTimerHandle

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 816 · function

```
void UKismetSystemLibrary::K2_ClearTimerHandle(const UObject * WorldContextObject,FTimerHandle Handle)
```

AST · строки 816–826

```
818 Если (Handle.IsValid())
820   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
821   Если (World)
823     Вызывает World->GetTimerManager().ClearTimer(Handle)
```

<a id="sym-1330692"></a>

## UKismetSystemLibrary::K2_ClearAndInvalidateTimerHandle

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 828 · function

```
void UKismetSystemLibrary::K2_ClearAndInvalidateTimerHandle(const UObject * WorldContextObject,FTimerHandle & Handle)
```

AST · строки 828–838

```
830 Если (Handle.IsValid())
832   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
833   Если (World)
835     Вызывает World->GetTimerManager().ClearTimer(Handle)
```

<a id="sym-1330693"></a>

## UKismetSystemLibrary::K2_PauseTimer

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 840 · function

```
void UKismetSystemLibrary::K2_PauseTimer(UObject * Object,FString FunctionName)
```

AST · строки 840–846

```
842 Объявляет — FTimerDynamicDelegate Delegate;
843 Вызывает Delegate.BindUFunction(Object, *FunctionName)
845 Вызывает K2_PauseTimerDelegate(Delegate)
```

<a id="sym-1330694"></a>

## UKismetSystemLibrary::K2_PauseTimerDelegate

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 848 · function

```
void UKismetSystemLibrary::K2_PauseTimerDelegate(FTimerDynamicDelegate Delegate)
```

AST · строки 848–866

```
850 Если (Delegate.IsBound())
852   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(Delegate.GetUObject(), EGetWorldErrorMode::LogAndReturnNull);
853   Если (World)
855     Объявляет — FTimerManager& TimerManager = World->GetTimerManager();
856     Объявляет — FTimerHandle Handle = TimerManager.K2_FindDynamicTimerHandle(Delegate);
857     Вызывает TimerManager.PauseTimer(Handle)
860 Иначе
862   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "PauseTimer passed a bad function (%ls) or object (%ls)", *Delegate.GetFunctionName().ToString(), *GetNameSafe(Delegate.GetUObject()))
```

<a id="sym-1330695"></a>

## UKismetSystemLibrary::K2_PauseTimerHandle

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 868 · function

```
void UKismetSystemLibrary::K2_PauseTimerHandle(const UObject * WorldContextObject,FTimerHandle Handle)
```

AST · строки 868–878

```
870 Если (Handle.IsValid())
872   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
873   Если (World)
875     Вызывает World->GetTimerManager().PauseTimer(Handle)
```

<a id="sym-1330696"></a>

## UKismetSystemLibrary::K2_UnPauseTimer

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 880 · function

```
void UKismetSystemLibrary::K2_UnPauseTimer(UObject * Object,FString FunctionName)
```

AST · строки 880–886

```
882 Объявляет — FTimerDynamicDelegate Delegate;
883 Вызывает Delegate.BindUFunction(Object, *FunctionName)
885 Вызывает K2_UnPauseTimerDelegate(Delegate)
```

<a id="sym-1330697"></a>

## UKismetSystemLibrary::K2_UnPauseTimerDelegate

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 888 · function

```
void UKismetSystemLibrary::K2_UnPauseTimerDelegate(FTimerDynamicDelegate Delegate)
```

AST · строки 888–906

```
890 Если (Delegate.IsBound())
892   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(Delegate.GetUObject(), EGetWorldErrorMode::LogAndReturnNull);
893   Если (World)
895     Объявляет — FTimerManager& TimerManager = World->GetTimerManager();
896     Объявляет — FTimerHandle Handle = TimerManager.K2_FindDynamicTimerHandle(Delegate);
897     Вызывает TimerManager.UnPauseTimer(Handle)
900 Иначе
902   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "UnPauseTimer passed a bad function (%ls) or object (%ls)", *Delegate.GetFunctionName().ToString(), *GetNameSafe(Delegate.GetUObject()))
```

<a id="sym-1330698"></a>

## UKismetSystemLibrary::K2_UnPauseTimerHandle

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 908 · function

```
void UKismetSystemLibrary::K2_UnPauseTimerHandle(const UObject * WorldContextObject,FTimerHandle Handle)
```

AST · строки 908–918

```
910 Если (Handle.IsValid())
912   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
913   Если (World)
915     Вызывает World->GetTimerManager().UnPauseTimer(Handle)
```

<a id="sym-1330699"></a>

## UKismetSystemLibrary::K2_IsTimerActive

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 920 · function

```
bool UKismetSystemLibrary::K2_IsTimerActive(UObject * Object,FString FunctionName)
```

AST · строки 920–926

```
922 Объявляет — FTimerDynamicDelegate Delegate;
923 Вызывает Delegate.BindUFunction(Object, *FunctionName)
925 Возвращает K2_IsTimerActiveDelegate(Delegate)
```

<a id="sym-1330700"></a>

## UKismetSystemLibrary::K2_IsTimerActiveDelegate

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 928 · function

```
bool UKismetSystemLibrary::K2_IsTimerActiveDelegate(FTimerDynamicDelegate Delegate)
```

AST · строки 928–949

```
930 Объявляет — bool bIsActive = false;
931 Если (Delegate.IsBound())
933   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(Delegate.GetUObject(), EGetWorldErrorMode::LogAndReturnNull);
934   Если (World)
936     Объявляет — FTimerManager& TimerManager = World->GetTimerManager();
937     Объявляет — FTimerHandle Handle = TimerManager.K2_FindDynamicTimerHandle(Delegate);
938     Записывает в bIsActive значение TimerManager.IsTimerActive(Handle)
941 Иначе
943   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "IsTimerActive passed a bad function (%ls) or object (%ls)", *Delegate.GetFunctionName().ToString(), *GetNameSafe(Delegate.GetUObject()))
948 Возвращает bIsActive
```

<a id="sym-1330701"></a>

## UKismetSystemLibrary::K2_IsTimerActiveHandle

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 951 · function

```
bool UKismetSystemLibrary::K2_IsTimerActiveHandle(const UObject * WorldContextObject,FTimerHandle Handle)
```

AST · строки 951–964

```
953 Объявляет — bool bIsActive = false;
954 Если (Handle.IsValid())
956   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
957   Если (World)
959     Записывает в bIsActive значение World->GetTimerManager().IsTimerActive(Handle)
963 Возвращает bIsActive
```

<a id="sym-1330702"></a>

## UKismetSystemLibrary::K2_IsTimerPaused

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 966 · function

```
bool UKismetSystemLibrary::K2_IsTimerPaused(UObject * Object,FString FunctionName)
```

AST · строки 966–972

```
968 Объявляет — FTimerDynamicDelegate Delegate;
969 Вызывает Delegate.BindUFunction(Object, *FunctionName)
971 Возвращает K2_IsTimerPausedDelegate(Delegate)
```

<a id="sym-1330703"></a>

## UKismetSystemLibrary::K2_IsTimerPausedDelegate

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 974 · function

```
bool UKismetSystemLibrary::K2_IsTimerPausedDelegate(FTimerDynamicDelegate Delegate)
```

AST · строки 974–994

```
976 Объявляет — bool bIsPaused = false;
977 Если (Delegate.IsBound())
979   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(Delegate.GetUObject(), EGetWorldErrorMode::LogAndReturnNull);
980   Если (World)
982     Объявляет — FTimerManager& TimerManager = World->GetTimerManager();
983     Объявляет — FTimerHandle Handle = TimerManager.K2_FindDynamicTimerHandle(Delegate);
984     Записывает в bIsPaused значение TimerManager.IsTimerPaused(Handle)
987 Иначе
989   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "IsTimerPaused passed a bad function (%ls) or object (%ls)", *Delegate.GetFunctionName().ToString(), *GetNameSafe(Delegate.GetUObject()))
993 Возвращает bIsPaused
```

<a id="sym-1330704"></a>

## UKismetSystemLibrary::K2_IsTimerPausedHandle

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 996 · function

```
bool UKismetSystemLibrary::K2_IsTimerPausedHandle(const UObject * WorldContextObject,FTimerHandle Handle)
```

AST · строки 996–1009

```
998 Объявляет — bool bIsPaused = false;
999 Если (Handle.IsValid())
1001   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1002   Если (World)
1004     Записывает в bIsPaused значение World->GetTimerManager().IsTimerPaused(Handle)
1008 Возвращает bIsPaused
```

<a id="sym-1330705"></a>

## UKismetSystemLibrary::K2_TimerExists

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1011 · function

```
bool UKismetSystemLibrary::K2_TimerExists(UObject * Object,FString FunctionName)
```

AST · строки 1011–1017

```
1013 Объявляет — FTimerDynamicDelegate Delegate;
1014 Вызывает Delegate.BindUFunction(Object, *FunctionName)
1016 Возвращает K2_TimerExistsDelegate(Delegate)
```

<a id="sym-1330706"></a>

## UKismetSystemLibrary::K2_TimerExistsDelegate

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1019 · function

```
bool UKismetSystemLibrary::K2_TimerExistsDelegate(FTimerDynamicDelegate Delegate)
```

AST · строки 1019–1039

```
1021 Объявляет — bool bTimerExists = false;
1022 Если (Delegate.IsBound())
1024   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(Delegate.GetUObject(), EGetWorldErrorMode::LogAndReturnNull);
1025   Если (World)
1027     Объявляет — FTimerManager& TimerManager = World->GetTimerManager();
1028     Объявляет — FTimerHandle Handle = TimerManager.K2_FindDynamicTimerHandle(Delegate);
1029     Записывает в bTimerExists значение TimerManager.TimerExists(Handle)
1032 Иначе
1034   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "TimerExists passed a bad function (%ls) or object (%ls)", *Delegate.GetFunctionName().ToString(), *GetNameSafe(Delegate.GetUObject()))
1038 Возвращает bTimerExists
```

<a id="sym-1330707"></a>

## UKismetSystemLibrary::K2_TimerExistsHandle

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1041 · function

```
bool UKismetSystemLibrary::K2_TimerExistsHandle(const UObject * WorldContextObject,FTimerHandle Handle)
```

AST · строки 1041–1054

```
1043 Объявляет — bool bTimerExists = false;
1044 Если (Handle.IsValid())
1046   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1047   Если (World)
1049     Записывает в bTimerExists значение World->GetTimerManager().TimerExists(Handle)
1053 Возвращает bTimerExists
```

<a id="sym-1330708"></a>

## UKismetSystemLibrary::K2_GetTimerElapsedTime

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1056 · function

```
float UKismetSystemLibrary::K2_GetTimerElapsedTime(UObject * Object,FString FunctionName)
```

AST · строки 1056–1062

```
1058 Объявляет — FTimerDynamicDelegate Delegate;
1059 Вызывает Delegate.BindUFunction(Object, *FunctionName)
1061 Возвращает K2_GetTimerElapsedTimeDelegate(Delegate)
```

<a id="sym-1330709"></a>

## UKismetSystemLibrary::K2_GetTimerElapsedTimeDelegate

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1064 · function

```
float UKismetSystemLibrary::K2_GetTimerElapsedTimeDelegate(FTimerDynamicDelegate Delegate)
```

AST · строки 1064–1084

```
1066 Объявляет — float ElapsedTime = 0.f;
1067 Если (Delegate.IsBound())
1069   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(Delegate.GetUObject(), EGetWorldErrorMode::LogAndReturnNull);
1070   Если (World)
1072     Объявляет — FTimerManager& TimerManager = World->GetTimerManager();
1073     Объявляет — FTimerHandle Handle = TimerManager.K2_FindDynamicTimerHandle(Delegate);
1074     Записывает в ElapsedTime значение TimerManager.GetTimerElapsed(Handle)
1077 Иначе
1079   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "GetTimerElapsedTime passed a bad function (%ls) or object (%ls)", *Delegate.GetFunctionName().ToString(), *GetNameSafe(Delegate.GetUObject()))
1083 Возвращает ElapsedTime
```

<a id="sym-1330710"></a>

## UKismetSystemLibrary::K2_GetTimerElapsedTimeHandle

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1086 · function

```
float UKismetSystemLibrary::K2_GetTimerElapsedTimeHandle(const UObject * WorldContextObject,FTimerHandle Handle)
```

AST · строки 1086–1099

```
1088 Объявляет — float ElapsedTime = 0.f;
1089 Если (Handle.IsValid())
1091   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1092   Если (World)
1094     Записывает в ElapsedTime значение World->GetTimerManager().GetTimerElapsed(Handle)
1098 Возвращает ElapsedTime
```

<a id="sym-1330711"></a>

## UKismetSystemLibrary::K2_GetTimerRemainingTime

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1101 · function

```
float UKismetSystemLibrary::K2_GetTimerRemainingTime(UObject * Object,FString FunctionName)
```

AST · строки 1101–1107

```
1103 Объявляет — FTimerDynamicDelegate Delegate;
1104 Вызывает Delegate.BindUFunction(Object, *FunctionName)
1106 Возвращает K2_GetTimerRemainingTimeDelegate(Delegate)
```

<a id="sym-1330712"></a>

## UKismetSystemLibrary::K2_GetTimerRemainingTimeDelegate

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1109 · function

```
float UKismetSystemLibrary::K2_GetTimerRemainingTimeDelegate(FTimerDynamicDelegate Delegate)
```

AST · строки 1109–1129

```
1111 Объявляет — float RemainingTime = 0.f;
1112 Если (Delegate.IsBound())
1114   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(Delegate.GetUObject(), EGetWorldErrorMode::LogAndReturnNull);
1115   Если (World)
1117     Объявляет — FTimerManager& TimerManager = World->GetTimerManager();
1118     Объявляет — FTimerHandle Handle = TimerManager.K2_FindDynamicTimerHandle(Delegate);
1119     Записывает в RemainingTime значение TimerManager.GetTimerRemaining(Handle)
1122 Иначе
1124   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "GetTimerRemainingTime passed a bad function (%ls) or object (%ls)", *Delegate.GetFunctionName().ToString(), *GetNameSafe(Delegate.GetUObject()))
1128 Возвращает RemainingTime
```

<a id="sym-1330713"></a>

## UKismetSystemLibrary::K2_GetTimerRemainingTimeHandle

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1131 · function

```
float UKismetSystemLibrary::K2_GetTimerRemainingTimeHandle(const UObject * WorldContextObject,FTimerHandle Handle)
```

AST · строки 1131–1144

```
1133 Объявляет — float RemainingTime = 0.f;
1134 Если (Handle.IsValid())
1136   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1137   Если (World)
1139     Записывает в RemainingTime значение World->GetTimerManager().GetTimerRemaining(Handle)
1143 Возвращает RemainingTime
```

<a id="sym-1330714"></a>

## UKismetSystemLibrary::SetIntPropertyByName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1146 · function

```
void UKismetSystemLibrary::SetIntPropertyByName(UObject * Object,FName PropertyName,int32 Value)
```

AST · строки 1146–1156

```
1148 Если (Object != NULL)
1150   Объявляет — FIntProperty* IntProp = FindFProperty<FIntProperty>(Object->GetClass(), PropertyName);
1151   Если (IntProp != NULL)
1153     Вызывает IntProp->SetPropertyValue_InContainer(Object, Value)
```

<a id="sym-1330715"></a>

## UKismetSystemLibrary::SetInt64PropertyByName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1158 · function

```
void UKismetSystemLibrary::SetInt64PropertyByName(UObject * Object,FName PropertyName,int64 Value)
```

AST · строки 1158–1168

```
1160 Если (Object != NULL)
1162   Объявляет — FInt64Property* IntProp = FindFProperty<FInt64Property>(Object->GetClass(), PropertyName);
1163   Если (IntProp != NULL)
1165     Вызывает IntProp->SetPropertyValue_InContainer(Object, Value)
```

<a id="sym-1330716"></a>

## UKismetSystemLibrary::SetBytePropertyByName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1170 · function

```
void UKismetSystemLibrary::SetBytePropertyByName(UObject * Object,FName PropertyName,uint8 Value)
```

AST · строки 1170–1185

```
1172 Если (Object != NULL)
1174   Если (FByteProperty* ByteProp = FindFProperty<FByteProperty>(Object->GetClass(), PropertyName))
1176     Вызывает ByteProp->SetPropertyValue_InContainer(Object, Value)
1178   Иначе
1178     Если (FEnumProperty* EnumProp = FindFProperty<FEnumProperty>(Object->GetClass(), PropertyName))
1180       Объявляет — void* PropAddr = EnumProp->ContainerPtrToValuePtr<void>(Object);
1181       Объявляет — FNumericProperty* UnderlyingProp = EnumProp->GetUnderlyingProperty();
1182       Вызывает UnderlyingProp->SetIntPropertyValue(PropAddr, (int64)Value)
```

<a id="sym-1330717"></a>

## UKismetSystemLibrary::SetDoublePropertyByName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1187 · function

```
void UKismetSystemLibrary::SetDoublePropertyByName(UObject * Object,FName PropertyName,double Value)
```

AST · строки 1187–1203

```
1189 Если (Object != nullptr)
1191   Если (FDoubleProperty* DoubleProp = FindFProperty<FDoubleProperty>(Object->GetClass(), PropertyName))
1193     Вызывает DoubleProp->SetPropertyValue_InContainer(Object, Value)
1197   Иначе
1197     Если (FFloatProperty* FloatProp = FindFProperty<FFloatProperty>(Object->GetClass(), PropertyName))
1199       Объявляет — float floatValue = static_cast<float>(Value);
1200       Вызывает FloatProp->SetPropertyValue_InContainer(Object, floatValue)
```

<a id="sym-1330718"></a>

## UKismetSystemLibrary::SetBoolPropertyByName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1205 · function

```
void UKismetSystemLibrary::SetBoolPropertyByName(UObject * Object,FName PropertyName,bool Value)
```

AST · строки 1205–1215

```
1207 Если (Object != NULL)
1209   Объявляет — FBoolProperty* BoolProp = FindFProperty<FBoolProperty>(Object->GetClass(), PropertyName);
1210   Если (BoolProp != NULL)
1212     Вызывает BoolProp->SetPropertyValue_InContainer(Object, Value )
```

<a id="sym-1330719"></a>

## UKismetSystemLibrary::SetObjectPropertyByName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1217 · function

```
void UKismetSystemLibrary::SetObjectPropertyByName(UObject * Object,FName PropertyName,UObject * Value)
```

AST · строки 1217–1229

```
1219 Если (Object)
1221   Если (FObjectPropertyBase* ObjectProp = FindFProperty<FObjectPropertyBase>(Object->GetClass(), PropertyName))
1223     Если (!Value || Value->IsA(ObjectProp->PropertyClass))
1225       Вызывает ObjectProp->SetObjectPropertyValue_InContainer(Object, Value)
```

<a id="sym-1330720"></a>

## UKismetSystemLibrary::SetClassPropertyByName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1231 · function

```
void UKismetSystemLibrary::SetClassPropertyByName(UObject * Object,FName PropertyName,TSubclassOf<UObject> Value)
```

AST · строки 1231–1243

```
1233 Если (Object)
1235   Если (FClassProperty* ClassProp = FindFProperty<FClassProperty>(Object->GetClass(), PropertyName))
1237     Если (!*Value || Value->IsChildOf(ClassProp->MetaClass))
1239       Вызывает ClassProp->SetObjectPropertyValue_InContainer(Object, *Value)
```

<a id="sym-1330721"></a>

## UKismetSystemLibrary::SetInterfacePropertyByName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1245 · function

```
void UKismetSystemLibrary::SetInterfacePropertyByName(UObject * Object,FName PropertyName,const FScriptInterface & Value)
```

AST · строки 1245–1255

```
1247 Если (Object)
1249   Объявляет — FInterfaceProperty* InterfaceProp = FindFProperty<FInterfaceProperty>(Object->GetClass(), PropertyName);
1250   Если (InterfaceProp != NULL && Value.GetObject()->GetClass()->ImplementsInterface(InterfaceProp->InterfaceClass))
1252     Вызывает InterfaceProp->SetPropertyValue_InContainer(Object, Value)
```

<a id="sym-1330722"></a>

## UKismetSystemLibrary::SetStringPropertyByName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1257 · function

```
void UKismetSystemLibrary::SetStringPropertyByName(UObject * Object,FName PropertyName,const FString & Value)
```

AST · строки 1257–1267

```
1259 Если (Object != NULL)
1261   Объявляет — FStrProperty* StringProp = FindFProperty<FStrProperty>(Object->GetClass(), PropertyName);
1262   Если (StringProp != NULL)
1264     Вызывает StringProp->SetPropertyValue_InContainer(Object, Value)
```

<a id="sym-1330723"></a>

## UKismetSystemLibrary::SetNamePropertyByName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1269 · function

```
void UKismetSystemLibrary::SetNamePropertyByName(UObject * Object,FName PropertyName,const FName & Value)
```

AST · строки 1269–1279

```
1271 Если (Object != NULL)
1273   Объявляет — FNameProperty* NameProp = FindFProperty<FNameProperty>(Object->GetClass(), PropertyName);
1274   Если (NameProp != NULL)
1276     Вызывает NameProp->SetPropertyValue_InContainer(Object, Value)
```

<a id="sym-1330724"></a>

## UKismetSystemLibrary::SetSoftObjectPropertyByName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1281 · function

```
void UKismetSystemLibrary::SetSoftObjectPropertyByName(UObject * Object,FName PropertyName,const TSoftObjectPtr<UObject> & Value)
```

AST · строки 1281–1289

```
1283 Если (Object != NULL)
1285   Объявляет — FSoftObjectProperty* ObjectProp = FindFProperty<FSoftObjectProperty>(Object->GetClass(), PropertyName);
1286   Объявляет — const FSoftObjectPtr* SoftObjectPtr = (const FSoftObjectPtr*)(&Value);
1287   Вызывает ObjectProp->SetPropertyValue_InContainer(Object, *SoftObjectPtr)
```

<a id="sym-1330725"></a>

## UKismetSystemLibrary::SetFieldPathPropertyByName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1291 · function

```
void UKismetSystemLibrary::SetFieldPathPropertyByName(UObject * Object,FName PropertyName,const TFieldPath<FField> & Value)
```

AST · строки 1291–1299

```
1293 Если (Object != NULL)
1295   Объявляет — FFieldPathProperty* FieldProp = FindFProperty<FFieldPathProperty>(Object->GetClass(), PropertyName);
1296   Объявляет — const FFieldPath* FieldPathPtr = (const FFieldPath*)(&Value);
1297   Вызывает FieldProp->SetPropertyValue_InContainer(Object, *FieldPathPtr)
```

<a id="sym-1330726"></a>

## DEFINE_FUNCTION

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1301 · function

```
DEFINE_FUNCTION(UKismetSystemLibrary::execSetCollisionProfileNameProperty)
```

AST · строки 1301–1314

```
1303 Вызывает P_GET_OBJECT(UObject, OwnerObject)
1304 Вызывает P_GET_PROPERTY(FNameProperty, StructPropertyName)
1306 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
1307 Объявляет — FStructProperty* SrcStructProperty = CastField<FStructProperty>(Stack.MostRecentProperty);
1308 Объявляет — void* SrcStructAddr = Stack.MostRecentPropertyAddress;
1310 Операция — P_FINISH
1311 Операция — P_NATIVE_BEGIN
1312 Вызывает UE::Blueprint::Private::Generic_SetStructurePropertyByName(OwnerObject, StructPropertyName, SrcStructProperty, SrcStructAddr)
1313 Операция — P_NATIVE_END
```

<a id="sym-1330727"></a>

## DEFINE_FUNCTION

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1316 · function

```
DEFINE_FUNCTION(UKismetSystemLibrary::execSetStructurePropertyByName)
```

AST · строки 1316–1329

```
1318 Вызывает P_GET_OBJECT(UObject, OwnerObject)
1319 Вызывает P_GET_PROPERTY(FNameProperty, StructPropertyName)
1321 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
1322 Объявляет — FStructProperty* SrcStructProperty = CastField<FStructProperty>(Stack.MostRecentProperty);
1323 Объявляет — void* SrcStructAddr = Stack.MostRecentPropertyAddress;
1325 Операция — P_FINISH
1326 Операция — P_NATIVE_BEGIN
1327 Вызывает UE::Blueprint::Private::Generic_SetStructurePropertyByName(OwnerObject, StructPropertyName, SrcStructProperty, SrcStructAddr)
1328 Операция — P_NATIVE_END
```

<a id="sym-1330728"></a>

## UKismetSystemLibrary::SetSoftClassPropertyByName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1331 · function

```
void UKismetSystemLibrary::SetSoftClassPropertyByName(UObject * Object,FName PropertyName,const TSoftClassPtr<UObject> & Value)
```

AST · строки 1331–1339

```
1333 Если (Object != NULL)
1335   Объявляет — FSoftClassProperty* ObjectProp = FindFProperty<FSoftClassProperty>(Object->GetClass(), PropertyName);
1336   Объявляет — const FSoftObjectPtr* SoftObjectPtr = (const FSoftObjectPtr*)(&Value);
1337   Вызывает ObjectProp->SetPropertyValue_InContainer(Object, *SoftObjectPtr)
```

<a id="sym-1330729"></a>

## UKismetSystemLibrary::MakeSoftObjectPath

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1341 · function

```
FSoftObjectPath UKismetSystemLibrary::MakeSoftObjectPath(const FString & PathString)
```

AST · строки 1341–1352

```
1343 Объявляет — FSoftObjectPath SoftObjectPath(PathString);
1344 Если (!PathString.IsEmpty() && !SoftObjectPath.IsValid())
1346   Объявляет — FFormatNamedArguments Args;
1347   Вызывает Args.Add(TEXT("PathString"), FText::AsCultureInvariant(PathString))
1348   Вызывает LogRuntimeError(FText::Format(NSLOCTEXT("KismetSystemLibrary", "SoftObjectPath_PathStringInvalid", "Object path {PathString} not valid for MakeSoftObjectPath."), Args))
1351 Возвращает SoftObjectPath
```

<a id="sym-1330730"></a>

## UKismetSystemLibrary::BreakSoftObjectPath

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1354 · function

```
void UKismetSystemLibrary::BreakSoftObjectPath(FSoftObjectPath InSoftObjectPath,FString & PathString)
```

AST · строки 1354–1357

```
1356 Записывает в PathString значение InSoftObjectPath.ToString()
```

<a id="sym-1330731"></a>

## UKismetSystemLibrary::Conv_SoftObjPathToSoftObjRef

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1359 · function

```
TSoftObjectPtr<UObject> UKismetSystemLibrary::Conv_SoftObjPathToSoftObjRef(const FSoftObjectPath & SoftObjectPath)
```

AST · строки 1359–1362

```
1361 Возвращает TSoftObjectPtr<UObject>(SoftObjectPath)
```

<a id="sym-1330732"></a>

## UKismetSystemLibrary::Conv_SoftObjRefToSoftObjPath

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1364 · function

```
FSoftObjectPath UKismetSystemLibrary::Conv_SoftObjRefToSoftObjPath(TSoftObjectPtr<UObject> SoftObjectReference)
```

Возвращает результат SoftObjectReference.ToSoftObjectPath без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1364–1367

```
1366 Возвращает SoftObjectReference.ToSoftObjectPath()
```

<a id="sym-1330733"></a>

## UKismetSystemLibrary::MakeTopLevelAssetPath

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1369 · function

```
FTopLevelAssetPath UKismetSystemLibrary::MakeTopLevelAssetPath(const FString & FullPathOrPackageName,const FString & AssetName)
```

AST · строки 1369–1406

```
1371 Если (!FullPathOrPackageName.StartsWith(TEXT("/")))
1373   Объявляет — FFormatNamedArguments Args;
1374   Вызывает Args.Add(TEXT("PathString"), FText::AsCultureInvariant(FullPathOrPackageName))
1375   Вызывает LogRuntimeError(FText::Format(NSLOCTEXT("KismetSystemLibrary", "TopLevelAssetPath_UnrootedPath", "Short path \"{PathString}\" not valid for MakeTopLevelAssetPath. Path must be rooted with /, for example /Game."), Args))
1378   Возвращает FTopLevelAssetPath()
1381 Если (AssetName.IsEmpty())
1383   Объявляет — FTopLevelAssetPath Result = FTopLevelAssetPath(FullPathOrPackageName);
1384   Если (!Result.IsValid() && !FullPathOrPackageName.IsEmpty())
1386     Объявляет — FFormatNamedArguments Args;
1387     Вызывает Args.Add(TEXT("PathString"), FText::AsCultureInvariant(FullPathOrPackageName))
1388     Вызывает LogRuntimeError(FText::Format(NSLOCTEXT("KismetSystemLibrary", "TopLevelAssetPath_PathStringInvalid", "String \"{PathString}\" is invalid for MakeTopLevelAssetPath."), Args))
1391   Возвращает Result
1393 Иначе
1395   Объявляет — FTopLevelAssetPath Result = FTopLevelAssetPath(*FullPathOrPackageName, *AssetName);
1396   Если (!Result.IsValid())
1398     Объявляет — FFormatNamedArguments Args;
1399     Вызывает Args.Add(TEXT("PackageName"), FText::AsCultureInvariant(FullPathOrPackageName))
1400     Вызывает Args.Add(TEXT("AssetName"), FText::AsCultureInvariant(AssetName))
1401     Вызывает LogRuntimeError(FText::Format(NSLOCTEXT("KismetSystemLibrary", "TopLevelAssetPath_PackageAndAssetStringsInvalid", "Strings (\"{PackageName}\", \"{AssetName}\") are invalid for MakeTopLevelAssetPath."), Args))
1404   Возвращает Result
```

<a id="sym-1330734"></a>

## UKismetSystemLibrary::BreakTopLevelAssetPath

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1408 · function

```
void UKismetSystemLibrary::BreakTopLevelAssetPath(const FTopLevelAssetPath & InTopLevelAssetPath,FString & PathString)
```

Передаёт управление InTopLevelAssetPath.ToString с аргументами PathString. Сам вызов записан как отдельная инструкция.

AST · строки 1408–1411

```
1410 Вызывает InTopLevelAssetPath.ToString(PathString)
```

<a id="sym-1330735"></a>

## UKismetSystemLibrary::MakeSoftClassPath

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1413 · function

```
FSoftClassPath UKismetSystemLibrary::MakeSoftClassPath(const FString & PathString)
```

AST · строки 1413–1424

```
1415 Объявляет — FSoftClassPath SoftClassPath(PathString);
1416 Если (!PathString.IsEmpty() && !SoftClassPath.IsValid())
1418   Объявляет — FFormatNamedArguments Args;
1419   Вызывает Args.Add(TEXT("PathString"), FText::AsCultureInvariant(PathString))
1420   Вызывает LogRuntimeError(FText::Format(NSLOCTEXT("KismetSystemLibrary", "SoftClassPath_PathStringInvalid", "Object path {PathString} not valid for MakeSoftClassPath."), Args))
1423 Возвращает SoftClassPath
```

<a id="sym-1330736"></a>

## UKismetSystemLibrary::BreakSoftClassPath

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1426 · function

```
void UKismetSystemLibrary::BreakSoftClassPath(FSoftClassPath InSoftClassPath,FString & PathString)
```

AST · строки 1426–1429

```
1428 Записывает в PathString значение InSoftClassPath.ToString()
```

<a id="sym-1330737"></a>

## UKismetSystemLibrary::Conv_SoftClassPathToSoftClassRef

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1431 · function

```
TSoftClassPtr<UObject> UKismetSystemLibrary::Conv_SoftClassPathToSoftClassRef(const FSoftClassPath & SoftClassPath)
```

AST · строки 1431–1434

```
1433 Возвращает TSoftClassPtr<UObject>(SoftClassPath)
```

<a id="sym-1330738"></a>

## UKismetSystemLibrary::Conv_SoftObjRefToSoftClassPath

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1436 · function

```
FSoftClassPath UKismetSystemLibrary::Conv_SoftObjRefToSoftClassPath(TSoftClassPtr<UObject> SoftClassReference)
```

AST · строки 1436–1440

```
1439 Возвращает FSoftClassPath(SoftClassReference.ToString())
```

<a id="sym-1330739"></a>

## UKismetSystemLibrary::IsValidSoftObjectReference

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1442 · function

```
bool UKismetSystemLibrary::IsValidSoftObjectReference(const TSoftObjectPtr<UObject> & SoftObjectReference)
```

AST · строки 1442–1445

```
1444 Возвращает !SoftObjectReference.IsNull()
```

<a id="sym-1330740"></a>

## UKismetSystemLibrary::Conv_SoftObjectReferenceToString

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1447 · function

```
FString UKismetSystemLibrary::Conv_SoftObjectReferenceToString(const TSoftObjectPtr<UObject> & SoftObjectReference)
```

Возвращает результат SoftObjectReference.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1447–1450

```
1449 Возвращает SoftObjectReference.ToString()
```

<a id="sym-1330741"></a>

## UKismetSystemLibrary::EqualEqual_SoftObjectReference

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1452 · function

```
bool UKismetSystemLibrary::EqualEqual_SoftObjectReference(const TSoftObjectPtr<UObject> & A,const TSoftObjectPtr<UObject> & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 1452–1455

```
1454 Возвращает A == B
```

<a id="sym-1330742"></a>

## UKismetSystemLibrary::NotEqual_SoftObjectReference

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1457 · function

```
bool UKismetSystemLibrary::NotEqual_SoftObjectReference(const TSoftObjectPtr<UObject> & A,const TSoftObjectPtr<UObject> & B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 1457–1460

```
1459 Возвращает A != B
```

<a id="sym-1330743"></a>

## UKismetSystemLibrary::LoadAsset_Blocking

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1462 · function

```
UObject * UKismetSystemLibrary::LoadAsset_Blocking(TSoftObjectPtr<UObject> Asset)
```

Возвращает результат Asset.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1462–1465

```
1464 Возвращает Asset.LoadSynchronous()
```

<a id="sym-1330744"></a>

## UKismetSystemLibrary::IsValidSoftClassReference

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1467 · function

```
bool UKismetSystemLibrary::IsValidSoftClassReference(const TSoftClassPtr<UObject> & SoftClassReference)
```

AST · строки 1467–1470

```
1469 Возвращает !SoftClassReference.IsNull()
```

<a id="sym-1330745"></a>

## UKismetSystemLibrary::GetSoftClassTopLevelAssetPath

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1472 · function

```
FTopLevelAssetPath UKismetSystemLibrary::GetSoftClassTopLevelAssetPath(TSoftClassPtr<UObject> SoftClassReference)
```

AST · строки 1472–1479

```
1474 Объявляет — const FSoftObjectPath& ObjectPath = SoftClassReference.ToSoftObjectPath();
1477 Вызывает ensure(ObjectPath.GetSubPathString().IsEmpty())
1478 Возвращает ObjectPath.GetAssetPath()
```

<a id="sym-1330746"></a>

## UKismetSystemLibrary::Conv_SoftClassReferenceToString

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1481 · function

```
FString UKismetSystemLibrary::Conv_SoftClassReferenceToString(const TSoftClassPtr<UObject> & SoftClassReference)
```

Возвращает результат SoftClassReference.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1481–1484

```
1483 Возвращает SoftClassReference.ToString()
```

<a id="sym-1330747"></a>

## UKismetSystemLibrary::EqualEqual_SoftClassReference

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1486 · function

```
bool UKismetSystemLibrary::EqualEqual_SoftClassReference(const TSoftClassPtr<UObject> & A,const TSoftClassPtr<UObject> & B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 1486–1489

```
1488 Возвращает A == B
```

<a id="sym-1330748"></a>

## UKismetSystemLibrary::NotEqual_SoftClassReference

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1491 · function

```
bool UKismetSystemLibrary::NotEqual_SoftClassReference(const TSoftClassPtr<UObject> & A,const TSoftClassPtr<UObject> & B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 1491–1494

```
1493 Возвращает A != B
```

<a id="sym-1330749"></a>

## UKismetSystemLibrary::LoadClassAsset_Blocking

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1496 · function

```
UClass * UKismetSystemLibrary::LoadClassAsset_Blocking(TSoftClassPtr<UObject> AssetClass)
```

Возвращает результат AssetClass.LoadSynchronous без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1496–1499

```
1498 Возвращает AssetClass.LoadSynchronous()
```

<a id="sym-1330750"></a>

## UKismetSystemLibrary::IsObjectOfSoftClass

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1501 · function

```
bool UKismetSystemLibrary::IsObjectOfSoftClass(const UObject * Object,TSoftClassPtr<UObject> SoftClass)
```

AST · строки 1501–1522

```
1503 Если (!Object)
1505   Возвращает false
1508 Объявляет — TSubclassOf<UObject> ObjectClass = SoftClass.Get();
1509 Если (!ObjectClass)
1511   Возвращает false
1514 Объявляет — TSubclassOf<UInterface> InterfaceClass = ObjectClass.Get();
1515 Если (InterfaceClass)
1517   Вызывает check(Object->GetClass())
1518   Возвращает Object->GetClass()->ImplementsInterface(InterfaceClass)
1521 Возвращает Object->IsA(ObjectClass)
```

<a id="sym-1330751"></a>

## UKismetSystemLibrary::Conv_SoftObjectReferenceToObject

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1524 · function

```
UObject * UKismetSystemLibrary::Conv_SoftObjectReferenceToObject(const TSoftObjectPtr<UObject> & SoftObject)
```

Возвращает результат SoftObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1524–1527

```
1526 Возвращает SoftObject.Get()
```

<a id="sym-1330752"></a>

## UKismetSystemLibrary::Conv_SoftClassReferenceToClass

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1529 · function

```
TSubclassOf<UObject> UKismetSystemLibrary::Conv_SoftClassReferenceToClass(const TSoftClassPtr<UObject> & SoftClass)
```

Возвращает результат SoftClass.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1529–1532

```
1531 Возвращает SoftClass.Get()
```

<a id="sym-1330753"></a>

## UKismetSystemLibrary::Conv_ObjectToSoftObjectReference

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1534 · function

```
TSoftObjectPtr<UObject> UKismetSystemLibrary::Conv_ObjectToSoftObjectReference(UObject * Object)
```

AST · строки 1534–1537

```
1536 Возвращает TSoftObjectPtr<UObject>(Object)
```

<a id="sym-1330754"></a>

## UKismetSystemLibrary::Conv_ClassToSoftClassReference

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1539 · function

```
TSoftClassPtr<UObject> UKismetSystemLibrary::Conv_ClassToSoftClassReference(const TSubclassOf<UObject> & Class)
```

AST · строки 1539–1542

```
1541 Возвращает TSoftClassPtr<UObject>(*Class)
```

<a id="sym-1330755"></a>

## UKismetSystemLibrary::Conv_ComponentReferenceToSoftComponentReference

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1544 · function

```
FSoftComponentReference UKismetSystemLibrary::Conv_ComponentReferenceToSoftComponentReference(const FComponentReference & ComponentReference)
```

AST · строки 1544–1554

```
1546 Объявляет — FSoftComponentReference SoftComponentReference;
1547 Записывает в SoftComponentReference.ComponentProperty значение ComponentReference.ComponentProperty
1548 Записывает в SoftComponentReference.PathToComponent значение ComponentReference.PathToComponent
1549 Если (ComponentReference.OtherActor.IsValid())
1551   Записывает в SoftComponentReference.OtherActor значение ComponentReference.OtherActor.Get()
1553 Возвращает SoftComponentReference
```

<a id="sym-1330756"></a>

## UKismetSystemLibrary::SetTextPropertyByName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1556 · function

```
void UKismetSystemLibrary::SetTextPropertyByName(UObject * Object,FName PropertyName,const FText & Value)
```

AST · строки 1556–1566

```
1558 Если (Object != nullptr)
1560   Объявляет — FTextProperty* TextProp = FindFProperty<FTextProperty>(Object->GetClass(), PropertyName);
1561   Если (TextProp != nullptr)
1563     Вызывает TextProp->SetPropertyValue_InContainer(Object, Value)
```

<a id="sym-1330757"></a>

## UKismetSystemLibrary::SetVectorPropertyByName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1568 · function

```
void UKismetSystemLibrary::SetVectorPropertyByName(UObject * Object,FName PropertyName,const FVector & Value)
```

AST · строки 1568–1579

```
1570 Если (Object != nullptr)
1572   Объявляет — UScriptStruct* VectorStruct = TBaseStructure<FVector>::Get();
1573   Объявляет — FStructProperty* VectorProp = FindFProperty<FStructProperty>(Object->GetClass(), PropertyName);
1574   Если (VectorProp != nullptr && VectorProp->Struct == VectorStruct)
1576     Записывает в *VectorProp->ContainerPtrToValuePtr<FVector>(Object) значение Value
```

<a id="sym-1330758"></a>

## UKismetSystemLibrary::SetVector3fPropertyByName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1581 · function

```
void UKismetSystemLibrary::SetVector3fPropertyByName(UObject * Object,FName PropertyName,const FVector3f & Value)
```

AST · строки 1581–1592

```
1583 Если (Object != nullptr)
1585   Объявляет — UScriptStruct* Vector3fStruct = TVariantStructure<FVector3f>::Get();
1586   Объявляет — FStructProperty* Vector3fProp = FindFProperty<FStructProperty>(Object->GetClass(), PropertyName);
1587   Если (Vector3fProp != nullptr && Vector3fProp->Struct == Vector3fStruct)
1589     Записывает в *Vector3fProp->ContainerPtrToValuePtr<FVector3f>(Object) значение Value
```

<a id="sym-1330759"></a>

## UKismetSystemLibrary::SetRotatorPropertyByName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1594 · function

```
void UKismetSystemLibrary::SetRotatorPropertyByName(UObject * Object,FName PropertyName,const FRotator & Value)
```

AST · строки 1594–1605

```
1596 Если (Object != nullptr)
1598   Объявляет — UScriptStruct* RotatorStruct = TBaseStructure<FRotator>::Get();
1599   Объявляет — FStructProperty* RotatorProp = FindFProperty<FStructProperty>(Object->GetClass(), PropertyName);
1600   Если (RotatorProp != nullptr && RotatorProp->Struct == RotatorStruct)
1602     Записывает в *RotatorProp->ContainerPtrToValuePtr<FRotator>(Object) значение Value
```

<a id="sym-1330760"></a>

## UKismetSystemLibrary::SetLinearColorPropertyByName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1607 · function

```
void UKismetSystemLibrary::SetLinearColorPropertyByName(UObject * Object,FName PropertyName,const FLinearColor & Value)
```

AST · строки 1607–1618

```
1609 Если (Object != nullptr)
1611   Объявляет — UScriptStruct* LinearColorStruct = TBaseStructure<FLinearColor>::Get();
1612   Объявляет — FStructProperty* LinearColorProp = FindFProperty<FStructProperty>(Object->GetClass(), PropertyName);
1613   Если (LinearColorProp != nullptr && LinearColorProp->Struct == LinearColorStruct)
1615     Записывает в *LinearColorProp->ContainerPtrToValuePtr<FLinearColor>(Object) значение Value
```

<a id="sym-1330761"></a>

## UKismetSystemLibrary::SetColorPropertyByName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1620 · function

```
void UKismetSystemLibrary::SetColorPropertyByName(UObject * Object,FName PropertyName,const FColor & Value)
```

AST · строки 1620–1631

```
1622 Если (Object != nullptr)
1624   Объявляет — UScriptStruct* ColorStruct = TBaseStructure<FColor>::Get();
1625   Объявляет — FStructProperty* ColorProp = FindFProperty<FStructProperty>(Object->GetClass(), PropertyName);
1626   Если (ColorProp != nullptr && ColorProp->Struct == ColorStruct)
1628     Записывает в *ColorProp->ContainerPtrToValuePtr<FColor>(Object) значение Value
```

<a id="sym-1330762"></a>

## UKismetSystemLibrary::SetTransformPropertyByName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1633 · function

```
void UKismetSystemLibrary::SetTransformPropertyByName(UObject * Object,FName PropertyName,const FTransform & Value)
```

AST · строки 1633–1644

```
1635 Если (Object != nullptr)
1637   Объявляет — UScriptStruct* TransformStruct = TBaseStructure<FTransform>::Get();
1638   Объявляет — FStructProperty* TransformProp = FindFProperty<FStructProperty>(Object->GetClass(), PropertyName);
1639   Если (TransformProp != nullptr && TransformProp->Struct == TransformStruct)
1641     Записывает в *TransformProp->ContainerPtrToValuePtr<FTransform>(Object) значение Value
```

<a id="sym-1330763"></a>

## UKismetSystemLibrary::SetCollisionProfileNameProperty

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1646 · function

```
void UKismetSystemLibrary::SetCollisionProfileNameProperty(UObject * Object,FName PropertyName,const FCollisionProfileName & Value)
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 1646–1650

```
1649 Вызывает check(0)
```

<a id="sym-1330764"></a>

## UKismetSystemLibrary::GetActorListFromComponentList

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1652 · function

```
void UKismetSystemLibrary::GetActorListFromComponentList(const TArray<UPrimitiveComponent * > & ComponentList,UClass * ActorClassFilter,TArray<class AActor * > & OutActorList)
```

AST · строки 1652–1670

```
1654 Вызывает OutActorList.Empty()
1655 Цикл — for (int32 CompIdx=0; CompIdx<ComponentList.Num(); ++CompIdx)
1657   Объявляет — UPrimitiveComponent* const C = ComponentList[CompIdx];
1658   Если (C)
1660     Объявляет — AActor* const Owner = C->GetOwner();
1661     Если (Owner)
1663       Если ( !ActorClassFilter || Owner->IsA(ActorClassFilter) )
1665         Вызывает OutActorList.AddUnique(Owner)
```

<a id="sym-1330765"></a>

## UKismetSystemLibrary::SphereOverlapActors

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1672 · function

```
bool UKismetSystemLibrary::SphereOverlapActors(const UObject * WorldContextObject,const FVector SpherePos,float SphereRadius,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,UClass * ActorClassFilter,const TArray<AActor * > & ActorsToIgnore,TArray<AActor * > & OutActors)
```

AST · строки 1672–1684

```
1674 Вызывает OutActors.Empty()
1676 Объявляет — TArray<UPrimitiveComponent*> OverlapComponents;
1677 Объявляет — bool bOverlapped = SphereOverlapComponents(WorldContextObject, SpherePos, SphereRadius, ObjectTypes, NULL, ActorsToIgnore, OverlapComponents);
1678 Если (bOverlapped)
1680   Вызывает GetActorListFromComponentList(OverlapComponents, ActorClassFilter, OutActors)
1683 Возвращает (OutActors.Num() > 0)
```

<a id="sym-1330766"></a>

## UKismetSystemLibrary::SphereOverlapComponents

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1686 · function

```
bool UKismetSystemLibrary::SphereOverlapComponents(const UObject * WorldContextObject,const FVector SpherePos,float SphereRadius,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,UClass * ComponentClassFilter,const TArray<AActor * > & ActorsToIgnore,TArray<UPrimitiveComponent * > & OutComponents)
```

AST · строки 1686–1721

```
1688 Вызывает OutComponents.Empty()
1690 Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(SphereOverlapComponents), false);
1691 Вызывает Params.AddIgnoredActors(ActorsToIgnore)
1692 Объявляет — TArray<FOverlapResult> Overlaps;
1694 Объявляет — FCollisionObjectQueryParams ObjectParams;
1695 Цикл — for (auto Iter = ObjectTypes.CreateConstIterator(); Iter; ++Iter)
1697   Объявляет — const ECollisionChannel & Channel = UCollisionProfile::Get()->ConvertToCollisionChannel(false, *Iter);
1698   Вызывает ObjectParams.AddObjectTypesToQuery(Channel)
1702 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1703 Если (World != nullptr)
1705   Вызывает World->OverlapMultiByObjectType(Overlaps, SpherePos, FQuat::Identity, ObjectParams, FCollisionShape::MakeSphere(SphereRadius), Params)
1708 Цикл — for (int32 OverlapIdx=0; OverlapIdx<Overlaps.Num(); ++OverlapIdx)
1710   Объявляет — FOverlapResult const& O = Overlaps[OverlapIdx];
1711   Если (O.Component.IsValid())
1713     Если ( !ComponentClassFilter || O.Component.Get()->IsA(ComponentClassFilter) )
1715       Вызывает OutComponents.Add(O.Component.Get())
1720 Возвращает (OutComponents.Num() > 0)
```

<a id="sym-1330767"></a>

## UKismetSystemLibrary::BoxOverlapActors

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1725 · function

```
bool UKismetSystemLibrary::BoxOverlapActors(const UObject * WorldContextObject,const FVector BoxPos,FVector BoxExtent,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,UClass * ActorClassFilter,const TArray<AActor * > & ActorsToIgnore,TArray<AActor * > & OutActors)
```

Возвращает результат BoxOverlapActorsWithOrientation с аргументами WorldContextObject, BoxPos, BoxExtent, FRotator::ZeroRotator, ObjectTypes, ActorClassFilter, ActorsToIgnore, OutActors. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1725–1728

```
1727 Возвращает BoxOverlapActorsWithOrientation(WorldContextObject, BoxPos, BoxExtent, FRotator::ZeroRotator, ObjectTypes, ActorClassFilter, ActorsToIgnore, OutActors)
```

<a id="sym-1330768"></a>

## UKismetSystemLibrary::BoxOverlapActorsWithOrientation

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1730 · function

```
bool UKismetSystemLibrary::BoxOverlapActorsWithOrientation(const UObject * WorldContextObject,const FVector BoxPos,FVector BoxExtent,FRotator Orientation,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,UClass * ActorClassFilter,const TArray<AActor * > & ActorsToIgnore,TArray<AActor * > & OutActors)
```

AST · строки 1730–1742

```
1732 Вызывает OutActors.Empty()
1734 Объявляет — TArray<UPrimitiveComponent*> OverlapComponents;
1735 Объявляет — bool bOverlapped = BoxOverlapComponentsWithOrientation(WorldContextObject, BoxPos, BoxExtent, Orientation, ObjectTypes, NULL, ActorsToIgnore, OverlapComponents);
1736 Если (bOverlapped)
1738   Вызывает GetActorListFromComponentList(OverlapComponents, ActorClassFilter, OutActors)
1741 Возвращает (OutActors.Num() > 0)
```

<a id="sym-1330769"></a>

## UKismetSystemLibrary::BoxOverlapComponents

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1744 · function

```
bool UKismetSystemLibrary::BoxOverlapComponents(const UObject * WorldContextObject,const FVector BoxPos,FVector BoxExtent,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,UClass * ComponentClassFilter,const TArray<AActor * > & ActorsToIgnore,TArray<UPrimitiveComponent * > & OutComponents)
```

Возвращает результат BoxOverlapComponentsWithOrientation с аргументами WorldContextObject, BoxPos, BoxExtent, FRotator::ZeroRotator, ObjectTypes, ComponentClassFilter, ActorsToIgnore, OutComponents. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1744–1747

```
1746 Возвращает BoxOverlapComponentsWithOrientation(WorldContextObject, BoxPos, BoxExtent, FRotator::ZeroRotator, ObjectTypes, ComponentClassFilter, ActorsToIgnore, OutComponents)
```

<a id="sym-1330770"></a>

## UKismetSystemLibrary::BoxOverlapComponentsWithOrientation

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1749 · function

```
bool UKismetSystemLibrary::BoxOverlapComponentsWithOrientation(const UObject * WorldContextObject,const FVector BoxPos,FVector BoxExtent,FRotator Orientation,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,UClass * ComponentClassFilter,const TArray<AActor * > & ActorsToIgnore,TArray<UPrimitiveComponent * > & OutComponents)
```

AST · строки 1749–1784

```
1751 Вызывает OutComponents.Empty()
1753 Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(BoxOverlapComponents), false);
1754 Вызывает Params.AddIgnoredActors(ActorsToIgnore)
1756 Объявляет — TArray<FOverlapResult> Overlaps;
1758 Объявляет — FCollisionObjectQueryParams ObjectParams;
1759 Цикл — for (auto Iter = ObjectTypes.CreateConstIterator(); Iter; ++Iter)
1761   Объявляет — const ECollisionChannel& Channel = UCollisionProfile::Get()->ConvertToCollisionChannel(false, *Iter);
1762   Вызывает ObjectParams.AddObjectTypesToQuery(Channel)
1765 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1766 Если (World != nullptr)
1768   Вызывает World->OverlapMultiByObjectType(Overlaps, BoxPos, Orientation.Quaternion(), ObjectParams, FCollisionShape::MakeBox(BoxExtent), Params)
1771 Цикл — for (int32 OverlapIdx = 0; OverlapIdx < Overlaps.Num(); ++OverlapIdx)
1773   Объявляет — FOverlapResult const& O = Overlaps[OverlapIdx];
1774   Если (O.Component.IsValid())
1776     Если (!ComponentClassFilter || O.Component.Get()->IsA(ComponentClassFilter))
1778       Вызывает OutComponents.Add(O.Component.Get())
1783 Возвращает (OutComponents.Num() > 0)
```

<a id="sym-1330771"></a>

## UKismetSystemLibrary::CapsuleOverlapActors

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1787 · function

```
bool UKismetSystemLibrary::CapsuleOverlapActors(const UObject * WorldContextObject,const FVector CapsulePos,float Radius,float HalfHeight,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,UClass * ActorClassFilter,const TArray<AActor * > & ActorsToIgnore,TArray<AActor * > & OutActors)
```

Возвращает результат CapsuleOverlapActorsWithOrientation с аргументами WorldContextObject, CapsulePos, Radius, HalfHeight, FRotator::ZeroRotator, ObjectTypes, ActorClassFilter, ActorsToIgnore, OutActors. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1787–1790

```
1789 Возвращает CapsuleOverlapActorsWithOrientation(WorldContextObject, CapsulePos, Radius, HalfHeight, FRotator::ZeroRotator, ObjectTypes, ActorClassFilter, ActorsToIgnore, OutActors)
```

<a id="sym-1330772"></a>

## UKismetSystemLibrary::CapsuleOverlapActorsWithOrientation

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1792 · function

```
bool UKismetSystemLibrary::CapsuleOverlapActorsWithOrientation(const UObject * WorldContextObject,const FVector CapsulePos,float Radius,float HalfHeight,FRotator Orientation,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,UClass * ActorClassFilter,const TArray<AActor * > & ActorsToIgnore,TArray<AActor * > & OutActors)
```

AST · строки 1792–1804

```
1794 Вызывает OutActors.Empty()
1796 Объявляет — TArray<UPrimitiveComponent*> OverlapComponents;
1797 Объявляет — bool bOverlapped = CapsuleOverlapComponentsWithOrientation(WorldContextObject, CapsulePos, Radius, HalfHeight, Orientation, ObjectTypes, NULL, ActorsToIgnore, OverlapComponents);
1798 Если (bOverlapped)
1800   Вызывает GetActorListFromComponentList(OverlapComponents, ActorClassFilter, OutActors)
1803 Возвращает (OutActors.Num() > 0)
```

<a id="sym-1330773"></a>

## UKismetSystemLibrary::CapsuleOverlapComponents

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1806 · function

```
bool UKismetSystemLibrary::CapsuleOverlapComponents(const UObject * WorldContextObject,const FVector CapsulePos,float Radius,float HalfHeight,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,UClass * ComponentClassFilter,const TArray<AActor * > & ActorsToIgnore,TArray<UPrimitiveComponent * > & OutComponents)
```

Возвращает результат CapsuleOverlapComponentsWithOrientation с аргументами WorldContextObject, CapsulePos, Radius, HalfHeight, FRotator::ZeroRotator, ObjectTypes, ComponentClassFilter, ActorsToIgnore, OutComponents. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1806–1809

```
1808 Возвращает CapsuleOverlapComponentsWithOrientation(WorldContextObject, CapsulePos, Radius, HalfHeight, FRotator::ZeroRotator, ObjectTypes, ComponentClassFilter, ActorsToIgnore, OutComponents)
```

<a id="sym-1330774"></a>

## UKismetSystemLibrary::CapsuleOverlapComponentsWithOrientation

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1811 · function

```
bool UKismetSystemLibrary::CapsuleOverlapComponentsWithOrientation(const UObject * WorldContextObject,const FVector CapsulePos,float Radius,float HalfHeight,FRotator Orientation,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,UClass * ComponentClassFilter,const TArray<AActor * > & ActorsToIgnore,TArray<UPrimitiveComponent * > & OutComponents)
```

AST · строки 1811–1846

```
1813 Вызывает OutComponents.Empty()
1815 Объявляет — FCollisionQueryParams Params(SCENE_QUERY_STAT(CapsuleOverlapComponents), false);
1816 Вызывает Params.AddIgnoredActors(ActorsToIgnore)
1818 Объявляет — TArray<FOverlapResult> Overlaps;
1820 Объявляет — FCollisionObjectQueryParams ObjectParams;
1821 Цикл — for (auto Iter = ObjectTypes.CreateConstIterator(); Iter; ++Iter)
1823   Объявляет — const ECollisionChannel & Channel = UCollisionProfile::Get()->ConvertToCollisionChannel(false, *Iter);
1824   Вызывает ObjectParams.AddObjectTypesToQuery(Channel)
1827 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1828 Если (World != nullptr)
1830   Вызывает World->OverlapMultiByObjectType(Overlaps, CapsulePos, Orientation.Quaternion(), ObjectParams, FCollisionShape::MakeCapsule(Radius, HalfHeight), Params)
1833 Цикл — for (int32 OverlapIdx=0; OverlapIdx<Overlaps.Num(); ++OverlapIdx)
1835   Объявляет — FOverlapResult const& O = Overlaps[OverlapIdx];
1836   Если (O.Component.IsValid())
1838     Если ( !ComponentClassFilter || O.Component.Get()->IsA(ComponentClassFilter) )
1840       Вызывает OutComponents.Add(O.Component.Get())
1845 Возвращает (OutComponents.Num() > 0)
```

<a id="sym-1330775"></a>

## UKismetSystemLibrary::ComponentOverlapActors

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1849 · function

```
bool UKismetSystemLibrary::ComponentOverlapActors(UPrimitiveComponent * Component,const FTransform & ComponentTransform,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,UClass * ActorClassFilter,const TArray<AActor * > & ActorsToIgnore,TArray<AActor * > & OutActors)
```

AST · строки 1849–1861

```
1851 Вызывает OutActors.Empty()
1853 Объявляет — TArray<UPrimitiveComponent*> OverlapComponents;
1854 Объявляет — bool bOverlapped = ComponentOverlapComponents(Component, ComponentTransform, ObjectTypes, NULL, ActorsToIgnore, OverlapComponents);
1855 Если (bOverlapped)
1857   Вызывает GetActorListFromComponentList(OverlapComponents, ActorClassFilter, OutActors)
1860 Возвращает (OutActors.Num() > 0)
```

<a id="sym-1330776"></a>

## UKismetSystemLibrary::ComponentOverlapComponents

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1863 · function

```
bool UKismetSystemLibrary::ComponentOverlapComponents(UPrimitiveComponent * Component,const FTransform & ComponentTransform,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,UClass * ComponentClassFilter,const TArray<AActor * > & ActorsToIgnore,TArray<UPrimitiveComponent * > & OutComponents)
```

AST · строки 1863–1898

```
1865 Вызывает OutComponents.Empty()
1867 Если (Component != nullptr)
1869   Объявляет — FComponentQueryParams Params(SCENE_QUERY_STAT(ComponentOverlapComponents));
1870   Вызывает Params.AddIgnoredActors(ActorsToIgnore)
1872   Объявляет — TArray<FOverlapResult> Overlaps;
1874   Объявляет — FCollisionObjectQueryParams ObjectParams;
1875   Цикл — for (auto Iter = ObjectTypes.CreateConstIterator(); Iter; ++Iter)
1877     Объявляет — const ECollisionChannel & Channel = UCollisionProfile::Get()->ConvertToCollisionChannel(false, *Iter);
1878     Вызывает ObjectParams.AddObjectTypesToQuery(Channel)
1881   Вызывает check( Component->GetWorld())
1882   Вызывает Component->GetWorld()->ComponentOverlapMulti(Overlaps, Component, ComponentTransform.GetTranslation(), ComponentTransform.GetRotation(), Params, ObjectParams)
1884   Цикл — for (int32 OverlapIdx=0; OverlapIdx<Overlaps.Num(); ++OverlapIdx)
1886     Объявляет — FOverlapResult const& O = Overlaps[OverlapIdx];
1887     Если (O.Component.IsValid())
1889       Если ( !ComponentClassFilter || O.Component.Get()->IsA(ComponentClassFilter) )
1891         Вызывает OutComponents.Add(O.Component.Get())
1897 Возвращает (OutComponents.Num() > 0)
```

<a id="sym-1330777"></a>

## UKismetSystemLibrary::LineTraceSingle

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1901 · function

```
bool UKismetSystemLibrary::LineTraceSingle(const UObject * WorldContextObject,const FVector Start,const FVector End,ETraceTypeQuery TraceChannel,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,FHitResult & OutHit,bool bIgnoreSelf,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 1901–1916

```
1903 Объявляет — ECollisionChannel CollisionChannel = UEngineTypes::ConvertToCollisionChannel(TraceChannel);
1905 Объявляет — static const FName LineTraceSingleName("LineTraceSingle");
1906 Объявляет — FCollisionQueryParams Params = ConfigureCollisionParams(LineTraceSingleName, bTraceComplex, ActorsToIgnore, bIgnoreSelf, WorldContextObject);
1908 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1909 Объявляет — bool const bHit = World ? World->LineTraceSingleByChannel(OutHit, Start, End, CollisionChannel, Params) : false;
1911 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
1912   Вызывает DrawDebugLineTraceSingle(World, Start, End, DrawDebugType, bHit, OutHit, TraceColor, TraceHitColor, DrawTime)
1915 Возвращает bHit
```

<a id="sym-1330778"></a>

## UKismetSystemLibrary::LineTraceMulti

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1918 · function

```
bool UKismetSystemLibrary::LineTraceMulti(const UObject * WorldContextObject,const FVector Start,const FVector End,ETraceTypeQuery TraceChannel,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,TArray<FHitResult> & OutHits,bool bIgnoreSelf,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 1918–1933

```
1920 Объявляет — ECollisionChannel CollisionChannel = UEngineTypes::ConvertToCollisionChannel(TraceChannel);
1922 Объявляет — static const FName LineTraceMultiName("LineTraceMulti");
1923 Объявляет — FCollisionQueryParams Params = ConfigureCollisionParams(LineTraceMultiName, bTraceComplex, ActorsToIgnore, bIgnoreSelf, WorldContextObject);
1925 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1926 Объявляет — bool const bHit = World ? World->LineTraceMultiByChannel(OutHits, Start, End, CollisionChannel, Params) : false;
1928 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
1929   Вызывает DrawDebugLineTraceMulti(World, Start, End, DrawDebugType, bHit, OutHits, TraceColor, TraceHitColor, DrawTime)
1932 Возвращает bHit
```

<a id="sym-1330779"></a>

## UKismetSystemLibrary::BoxTraceSingle

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1935 · function

```
bool UKismetSystemLibrary::BoxTraceSingle(const UObject * WorldContextObject,const FVector Start,const FVector End,const FVector HalfSize,const FRotator Orientation,ETraceTypeQuery TraceChannel,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,FHitResult & OutHit,bool bIgnoreSelf,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 1935–1948

```
1937 Объявляет — static const FName BoxTraceSingleName("BoxTraceSingle");
1938 Объявляет — FCollisionQueryParams Params = ConfigureCollisionParams(BoxTraceSingleName, bTraceComplex, ActorsToIgnore, bIgnoreSelf, WorldContextObject);
1940 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1941 Объявляет — bool const bHit = World ? World->SweepSingleByChannel(OutHit, Start, End, Orientation.Quaternion(), UEngineTypes::ConvertToCollisionChannel(TraceChannel), FCollisionShape::MakeBox(HalfSize), Params) : false;
1943 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
1944   Вызывает DrawDebugBoxTraceSingle(World, Start, End, HalfSize, Orientation, DrawDebugType, bHit, OutHit, TraceColor, TraceHitColor, DrawTime)
1947 Возвращает bHit
```

<a id="sym-1330780"></a>

## UKismetSystemLibrary::BoxTraceMulti

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1950 · function

```
bool UKismetSystemLibrary::BoxTraceMulti(const UObject * WorldContextObject,const FVector Start,const FVector End,const FVector HalfSize,const FRotator Orientation,ETraceTypeQuery TraceChannel,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,TArray<FHitResult> & OutHits,bool bIgnoreSelf,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 1950–1963

```
1952 Объявляет — static const FName BoxTraceMultiName("BoxTraceMulti");
1953 Объявляет — FCollisionQueryParams Params = ConfigureCollisionParams(BoxTraceMultiName, bTraceComplex, ActorsToIgnore, bIgnoreSelf, WorldContextObject);
1955 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1956 Объявляет — bool const bHit = World ? World->SweepMultiByChannel(OutHits, Start, End, Orientation.Quaternion(), UEngineTypes::ConvertToCollisionChannel(TraceChannel), FCollisionShape::MakeBox(HalfSize), Params) : false;
1958 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
1959   Вызывает DrawDebugBoxTraceMulti(World, Start, End, HalfSize, Orientation, DrawDebugType, bHit, OutHits, TraceColor, TraceHitColor, DrawTime)
1962 Возвращает bHit
```

<a id="sym-1330781"></a>

## UKismetSystemLibrary::SphereTraceSingle

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1965 · function

```
bool UKismetSystemLibrary::SphereTraceSingle(const UObject * WorldContextObject,const FVector Start,const FVector End,float Radius,ETraceTypeQuery TraceChannel,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,FHitResult & OutHit,bool bIgnoreSelf,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 1965–1980

```
1967 Объявляет — ECollisionChannel CollisionChannel = UEngineTypes::ConvertToCollisionChannel(TraceChannel);
1969 Объявляет — static const FName SphereTraceSingleName("SphereTraceSingle");
1970 Объявляет — FCollisionQueryParams Params = ConfigureCollisionParams(SphereTraceSingleName, bTraceComplex, ActorsToIgnore, bIgnoreSelf, WorldContextObject);
1972 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1973 Объявляет — bool const bHit = World ? World->SweepSingleByChannel(OutHit, Start, End, FQuat::Identity, CollisionChannel, FCollisionShape::MakeSphere(Radius), Params) : false;
1975 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
1976   Вызывает DrawDebugSphereTraceSingle(World, Start, End, Radius, DrawDebugType, bHit, OutHit, TraceColor, TraceHitColor, DrawTime)
1979 Возвращает bHit
```

<a id="sym-1330782"></a>

## UKismetSystemLibrary::SphereTraceMulti

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1982 · function

```
bool UKismetSystemLibrary::SphereTraceMulti(const UObject * WorldContextObject,const FVector Start,const FVector End,float Radius,ETraceTypeQuery TraceChannel,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,TArray<FHitResult> & OutHits,bool bIgnoreSelf,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 1982–1997

```
1984 Объявляет — ECollisionChannel CollisionChannel = UEngineTypes::ConvertToCollisionChannel(TraceChannel);
1986 Объявляет — static const FName SphereTraceMultiName("SphereTraceMulti");
1987 Объявляет — FCollisionQueryParams Params = ConfigureCollisionParams(SphereTraceMultiName, bTraceComplex, ActorsToIgnore, bIgnoreSelf, WorldContextObject);
1989 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
1990 Объявляет — bool const bHit = World ? World->SweepMultiByChannel(OutHits, Start, End, FQuat::Identity, CollisionChannel, FCollisionShape::MakeSphere(Radius), Params) : false;
1992 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
1993   Вызывает DrawDebugSphereTraceMulti(World, Start, End, Radius, DrawDebugType, bHit, OutHits, TraceColor, TraceHitColor, DrawTime)
1996 Возвращает bHit
```

<a id="sym-1330783"></a>

## UKismetSystemLibrary::CapsuleTraceSingle

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 1999 · function

```
bool UKismetSystemLibrary::CapsuleTraceSingle(const UObject * WorldContextObject,const FVector Start,const FVector End,float Radius,float HalfHeight,ETraceTypeQuery TraceChannel,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,FHitResult & OutHit,bool bIgnoreSelf,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 1999–2014

```
2001 Объявляет — ECollisionChannel CollisionChannel = UEngineTypes::ConvertToCollisionChannel(TraceChannel);
2003 Объявляет — static const FName CapsuleTraceSingleName("CapsuleTraceSingle");
2004 Объявляет — FCollisionQueryParams Params = ConfigureCollisionParams(CapsuleTraceSingleName, bTraceComplex, ActorsToIgnore, bIgnoreSelf, WorldContextObject);
2006 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2007 Объявляет — bool const bHit = World ? World->SweepSingleByChannel(OutHit, Start, End, FQuat::Identity, CollisionChannel, FCollisionShape::MakeCapsule(Radius, HalfHeight), Params) : false;
2009 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2010   Вызывает DrawDebugCapsuleTraceSingle(World, Start, End, Radius, HalfHeight, DrawDebugType, bHit, OutHit, TraceColor, TraceHitColor, DrawTime)
2013 Возвращает bHit
```

<a id="sym-1330784"></a>

## UKismetSystemLibrary::CapsuleTraceMulti

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2017 · function

```
bool UKismetSystemLibrary::CapsuleTraceMulti(const UObject * WorldContextObject,const FVector Start,const FVector End,float Radius,float HalfHeight,ETraceTypeQuery TraceChannel,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,TArray<FHitResult> & OutHits,bool bIgnoreSelf,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 2017–2032

```
2019 Объявляет — ECollisionChannel CollisionChannel = UEngineTypes::ConvertToCollisionChannel(TraceChannel);
2021 Объявляет — static const FName CapsuleTraceMultiName("CapsuleTraceMulti");
2022 Объявляет — FCollisionQueryParams Params = ConfigureCollisionParams(CapsuleTraceMultiName, bTraceComplex, ActorsToIgnore, bIgnoreSelf, WorldContextObject);
2024 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2025 Объявляет — bool const bHit = World ? World->SweepMultiByChannel(OutHits, Start, End, FQuat::Identity, CollisionChannel, FCollisionShape::MakeCapsule(Radius, HalfHeight), Params) : false;
2027 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2028   Вызывает DrawDebugCapsuleTraceMulti(World, Start, End, Radius, HalfHeight, DrawDebugType, bHit, OutHits, TraceColor, TraceHitColor, DrawTime)
2031 Возвращает bHit
```

<a id="sym-1330785"></a>

## UKismetSystemLibrary::LineTraceSingleForObjects

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2035 · function

```
bool UKismetSystemLibrary::LineTraceSingleForObjects(const UObject * WorldContextObject,const FVector Start,const FVector End,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,FHitResult & OutHit,bool bIgnoreSelf,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 2035–2055

```
2037 Объявляет — static const FName LineTraceSingleName("LineTraceSingleForObjects");
2038 Объявляет — FCollisionQueryParams Params = ConfigureCollisionParams(LineTraceSingleName, bTraceComplex, ActorsToIgnore, bIgnoreSelf, WorldContextObject);
2040 Объявляет — FCollisionObjectQueryParams ObjectParams = ConfigureCollisionObjectParams(ObjectTypes);
2041 Если (ObjectParams.IsValid() == false)
2043   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "Invalid object types")
2044   Возвращает false
2047 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2048 Объявляет — bool const bHit = World ? World->LineTraceSingleByObjectType(OutHit, Start, End, ObjectParams, Params) : false;
2050 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2051   Вызывает DrawDebugLineTraceSingle(World, Start, End, DrawDebugType, bHit, OutHit, TraceColor, TraceHitColor, DrawTime)
2054 Возвращает bHit
```

<a id="sym-1330786"></a>

## UKismetSystemLibrary::LineTraceMultiForObjects

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2057 · function

```
bool UKismetSystemLibrary::LineTraceMultiForObjects(const UObject * WorldContextObject,const FVector Start,const FVector End,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,TArray<FHitResult> & OutHits,bool bIgnoreSelf,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 2057–2077

```
2059 Объявляет — static const FName LineTraceMultiName("LineTraceMultiForObjects");
2060 Объявляет — FCollisionQueryParams Params = ConfigureCollisionParams(LineTraceMultiName, bTraceComplex, ActorsToIgnore, bIgnoreSelf, WorldContextObject);
2062 Объявляет — FCollisionObjectQueryParams ObjectParams = ConfigureCollisionObjectParams(ObjectTypes);
2063 Если (ObjectParams.IsValid() == false)
2065   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "Invalid object types")
2066   Возвращает false
2069 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2070 Объявляет — bool const bHit = World ? World->LineTraceMultiByObjectType(OutHits, Start, End, ObjectParams, Params) : false;
2072 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2073   Вызывает DrawDebugLineTraceMulti(World, Start, End, DrawDebugType, bHit, OutHits, TraceColor, TraceHitColor, DrawTime)
2076 Возвращает bHit
```

<a id="sym-1330787"></a>

## UKismetSystemLibrary::SphereTraceSingleForObjects

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2079 · function

```
bool UKismetSystemLibrary::SphereTraceSingleForObjects(const UObject * WorldContextObject,const FVector Start,const FVector End,float Radius,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,FHitResult & OutHit,bool bIgnoreSelf,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 2079–2099

```
2081 Объявляет — static const FName SphereTraceSingleName("SphereTraceSingleForObjects");
2082 Объявляет — FCollisionQueryParams Params = ConfigureCollisionParams(SphereTraceSingleName, bTraceComplex, ActorsToIgnore, bIgnoreSelf, WorldContextObject);
2084 Объявляет — FCollisionObjectQueryParams ObjectParams = ConfigureCollisionObjectParams(ObjectTypes);
2085 Если (ObjectParams.IsValid() == false)
2087   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "Invalid object types")
2088   Возвращает false
2091 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2092 Объявляет — bool const bHit = World ? World->SweepSingleByObjectType(OutHit, Start, End, FQuat::Identity, ObjectParams, FCollisionShape::MakeSphere(Radius), Params) : false;
2094 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2095   Вызывает DrawDebugSphereTraceSingle(World, Start, End, Radius, DrawDebugType, bHit, OutHit, TraceColor, TraceHitColor, DrawTime)
2098 Возвращает bHit
```

<a id="sym-1330788"></a>

## UKismetSystemLibrary::SphereTraceMultiForObjects

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2101 · function

```
bool UKismetSystemLibrary::SphereTraceMultiForObjects(const UObject * WorldContextObject,const FVector Start,const FVector End,float Radius,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,TArray<FHitResult> & OutHits,bool bIgnoreSelf,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 2101–2121

```
2103 Объявляет — static const FName SphereTraceMultiName("SphereTraceMultiForObjects");
2104 Объявляет — FCollisionQueryParams Params = ConfigureCollisionParams(SphereTraceMultiName, bTraceComplex, ActorsToIgnore, bIgnoreSelf, WorldContextObject);
2106 Объявляет — FCollisionObjectQueryParams ObjectParams = ConfigureCollisionObjectParams(ObjectTypes);
2107 Если (ObjectParams.IsValid() == false)
2109   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "Invalid object types")
2110   Возвращает false
2113 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2114 Объявляет — bool const bHit = World ? World->SweepMultiByObjectType(OutHits, Start, End, FQuat::Identity, ObjectParams, FCollisionShape::MakeSphere(Radius), Params) : false;
2116 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2117   Вызывает DrawDebugSphereTraceMulti(World, Start, End, Radius, DrawDebugType, bHit, OutHits, TraceColor, TraceHitColor, DrawTime)
2120 Возвращает bHit
```

<a id="sym-1330789"></a>

## UKismetSystemLibrary::BoxTraceSingleForObjects

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2123 · function

```
bool UKismetSystemLibrary::BoxTraceSingleForObjects(const UObject * WorldContextObject,const FVector Start,const FVector End,const FVector HalfSize,const FRotator Orientation,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,FHitResult & OutHit,bool bIgnoreSelf,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 2123–2146

```
2125 Объявляет — static const FName BoxTraceSingleName("BoxTraceSingleForObjects");
2126 Объявляет — FCollisionQueryParams Params = ConfigureCollisionParams(BoxTraceSingleName, bTraceComplex, ActorsToIgnore, bIgnoreSelf, WorldContextObject);
2128 Объявляет — TArray<TEnumAsByte<ECollisionChannel>> CollisionObjectTraces;
2129 Вызывает CollisionObjectTraces.AddUninitialized(ObjectTypes.Num())
2131 Объявляет — FCollisionObjectQueryParams ObjectParams = ConfigureCollisionObjectParams(ObjectTypes);
2132 Если (ObjectParams.IsValid() == false)
2134   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "Invalid object types")
2135   Возвращает false
2138 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2139 Объявляет — bool const bHit = World ? World->SweepSingleByObjectType(OutHit, Start, End, Orientation.Quaternion(), ObjectParams, FCollisionShape::MakeBox(HalfSize), Params) : false;
2141 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2142   Вызывает DrawDebugBoxTraceSingle(World, Start, End, HalfSize, Orientation, DrawDebugType, bHit, OutHit, TraceColor, TraceHitColor, DrawTime)
2145 Возвращает bHit
```

<a id="sym-1330790"></a>

## UKismetSystemLibrary::BoxTraceMultiForObjects

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2148 · function

```
bool UKismetSystemLibrary::BoxTraceMultiForObjects(const UObject * WorldContextObject,const FVector Start,const FVector End,const FVector HalfSize,const FRotator Orientation,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,TArray<FHitResult> & OutHits,bool bIgnoreSelf,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 2148–2168

```
2150 Объявляет — static const FName BoxTraceMultiName("BoxTraceMultiForObjects");
2151 Объявляет — FCollisionQueryParams Params = ConfigureCollisionParams(BoxTraceMultiName, bTraceComplex, ActorsToIgnore, bIgnoreSelf, WorldContextObject);
2153 Объявляет — FCollisionObjectQueryParams ObjectParams = ConfigureCollisionObjectParams(ObjectTypes);
2154 Если (ObjectParams.IsValid() == false)
2156   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "Invalid object types")
2157   Возвращает false
2160 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2161 Объявляет — bool const bHit = World ? World->SweepMultiByObjectType(OutHits, Start, End, Orientation.Quaternion(), ObjectParams, FCollisionShape::MakeBox(HalfSize), Params) : false;
2163 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2164   Вызывает DrawDebugBoxTraceMulti(World, Start, End, HalfSize, Orientation, DrawDebugType, bHit, OutHits, TraceColor, TraceHitColor, DrawTime)
2167 Возвращает bHit
```

<a id="sym-1330791"></a>

## UKismetSystemLibrary::CapsuleTraceSingleForObjects

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2170 · function

```
bool UKismetSystemLibrary::CapsuleTraceSingleForObjects(const UObject * WorldContextObject,const FVector Start,const FVector End,float Radius,float HalfHeight,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,FHitResult & OutHit,bool bIgnoreSelf,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 2170–2190

```
2172 Объявляет — static const FName CapsuleTraceSingleName("CapsuleTraceSingleForObjects");
2173 Объявляет — FCollisionQueryParams Params = ConfigureCollisionParams(CapsuleTraceSingleName, bTraceComplex, ActorsToIgnore, bIgnoreSelf, WorldContextObject);
2175 Объявляет — FCollisionObjectQueryParams ObjectParams = ConfigureCollisionObjectParams(ObjectTypes);
2176 Если (ObjectParams.IsValid() == false)
2178   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "Invalid object types")
2179   Возвращает false
2182 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2183 Объявляет — bool const bHit = World ? World->SweepSingleByObjectType(OutHit, Start, End, FQuat::Identity, ObjectParams, FCollisionShape::MakeCapsule(Radius, HalfHeight), Params) : false;
2185 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2186   Вызывает DrawDebugCapsuleTraceSingle(World, Start, End, Radius, HalfHeight, DrawDebugType, bHit, OutHit, TraceColor, TraceHitColor, DrawTime)
2189 Возвращает bHit
```

<a id="sym-1330792"></a>

## UKismetSystemLibrary::CapsuleTraceMultiForObjects

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2192 · function

```
bool UKismetSystemLibrary::CapsuleTraceMultiForObjects(const UObject * WorldContextObject,const FVector Start,const FVector End,float Radius,float HalfHeight,const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,TArray<FHitResult> & OutHits,bool bIgnoreSelf,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 2192–2212

```
2194 Объявляет — static const FName CapsuleTraceMultiName("CapsuleTraceMultiForObjects");
2195 Объявляет — FCollisionQueryParams Params = ConfigureCollisionParams(CapsuleTraceMultiName, bTraceComplex, ActorsToIgnore, bIgnoreSelf, WorldContextObject);
2197 Объявляет — FCollisionObjectQueryParams ObjectParams = ConfigureCollisionObjectParams(ObjectTypes);
2198 Если (ObjectParams.IsValid() == false)
2200   Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "Invalid object types")
2201   Возвращает false
2204 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2205 Объявляет — bool const bHit = World ? World->SweepMultiByObjectType(OutHits, Start, End, FQuat::Identity, ObjectParams, FCollisionShape::MakeCapsule(Radius, HalfHeight), Params) : false;
2207 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2208   Вызывает DrawDebugCapsuleTraceMulti(World, Start, End, Radius, HalfHeight, DrawDebugType, bHit, OutHits, TraceColor, TraceHitColor, DrawTime)
2211 Возвращает bHit
```

<a id="sym-1330793"></a>

## UKismetSystemLibrary::LineTraceSingleByProfile

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2215 · function

```
bool UKismetSystemLibrary::LineTraceSingleByProfile(const UObject * WorldContextObject,const FVector Start,const FVector End,FName ProfileName,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,FHitResult & OutHit,bool bIgnoreSelf,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 2215–2228

```
2217 Объявляет — static const FName LineTraceSingleName("LineTraceSingleByProfile");
2218 Объявляет — FCollisionQueryParams Params = ConfigureCollisionParams(LineTraceSingleName, bTraceComplex, ActorsToIgnore, bIgnoreSelf, WorldContextObject);
2220 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2221 Объявляет — bool const bHit = World ? World->LineTraceSingleByProfile(OutHit, Start, End, ProfileName, Params) : false;
2223 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2224   Вызывает DrawDebugLineTraceSingle(World, Start, End, DrawDebugType, bHit, OutHit, TraceColor, TraceHitColor, DrawTime)
2227 Возвращает bHit
```

<a id="sym-1330794"></a>

## UKismetSystemLibrary::LineTraceMultiByProfile

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2230 · function

```
bool UKismetSystemLibrary::LineTraceMultiByProfile(const UObject * WorldContextObject,const FVector Start,const FVector End,FName ProfileName,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,TArray<FHitResult> & OutHits,bool bIgnoreSelf,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 2230–2243

```
2232 Объявляет — static const FName LineTraceMultiName("LineTraceMultiByProfile");
2233 Объявляет — FCollisionQueryParams Params = ConfigureCollisionParams(LineTraceMultiName, bTraceComplex, ActorsToIgnore, bIgnoreSelf, WorldContextObject);
2235 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2236 Объявляет — bool const bHit = World ? World->LineTraceMultiByProfile(OutHits, Start, End, ProfileName, Params) : false;
2238 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2239   Вызывает DrawDebugLineTraceMulti(World, Start, End, DrawDebugType, bHit, OutHits, TraceColor, TraceHitColor, DrawTime)
2242 Возвращает bHit
```

<a id="sym-1330795"></a>

## UKismetSystemLibrary::BoxTraceSingleByProfile

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2245 · function

```
bool UKismetSystemLibrary::BoxTraceSingleByProfile(const UObject * WorldContextObject,const FVector Start,const FVector End,const FVector HalfSize,const FRotator Orientation,FName ProfileName,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,FHitResult & OutHit,bool bIgnoreSelf,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 2245–2259

```
2247 Объявляет — static const FName BoxTraceSingleName("BoxTraceSingleByProfile");
2248 Объявляет — FCollisionQueryParams Params = ConfigureCollisionParams(BoxTraceSingleName, bTraceComplex, ActorsToIgnore, bIgnoreSelf, WorldContextObject);
2250 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2252 Объявляет — bool const bHit = World ? World->SweepSingleByProfile(OutHit, Start, End, Orientation.Quaternion(), ProfileName, FCollisionShape::MakeBox(HalfSize), Params) : false;
2254 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2255   Вызывает DrawDebugBoxTraceSingle(World, Start, End, HalfSize, Orientation, DrawDebugType, bHit, OutHit, TraceColor, TraceHitColor, DrawTime)
2258 Возвращает bHit
```

<a id="sym-1330796"></a>

## UKismetSystemLibrary::BoxTraceMultiByProfile

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2261 · function

```
bool UKismetSystemLibrary::BoxTraceMultiByProfile(const UObject * WorldContextObject,const FVector Start,const FVector End,const FVector HalfSize,const FRotator Orientation,FName ProfileName,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,TArray<FHitResult> & OutHits,bool bIgnoreSelf,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 2261–2274

```
2263 Объявляет — static const FName BoxTraceMultiName("BoxTraceMultiByProfile");
2264 Объявляет — FCollisionQueryParams Params = ConfigureCollisionParams(BoxTraceMultiName, bTraceComplex, ActorsToIgnore, bIgnoreSelf, WorldContextObject);
2266 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2267 Объявляет — bool const bHit = World ? World->SweepMultiByProfile(OutHits, Start, End, Orientation.Quaternion(), ProfileName, FCollisionShape::MakeBox(HalfSize), Params) : false;
2269 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2270   Вызывает DrawDebugBoxTraceMulti(World, Start, End, HalfSize, Orientation, DrawDebugType, bHit, OutHits, TraceColor, TraceHitColor, DrawTime)
2273 Возвращает bHit
```

<a id="sym-1330797"></a>

## UKismetSystemLibrary::SphereTraceSingleByProfile

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2276 · function

```
bool UKismetSystemLibrary::SphereTraceSingleByProfile(const UObject * WorldContextObject,const FVector Start,const FVector End,float Radius,FName ProfileName,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,FHitResult & OutHit,bool bIgnoreSelf,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 2276–2289

```
2278 Объявляет — static const FName SphereTraceSingleName("SphereTraceSingleByProfile");
2279 Объявляет — FCollisionQueryParams Params = ConfigureCollisionParams(SphereTraceSingleName, bTraceComplex, ActorsToIgnore, bIgnoreSelf, WorldContextObject);
2281 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2282 Объявляет — bool const bHit = World ? World->SweepSingleByProfile(OutHit, Start, End, FQuat::Identity, ProfileName, FCollisionShape::MakeSphere(Radius), Params) : false;
2284 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2285   Вызывает DrawDebugSphereTraceSingle(World, Start, End, Radius, DrawDebugType, bHit, OutHit, TraceColor, TraceHitColor, DrawTime)
2288 Возвращает bHit
```

<a id="sym-1330798"></a>

## UKismetSystemLibrary::SphereTraceMultiByProfile

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2291 · function

```
bool UKismetSystemLibrary::SphereTraceMultiByProfile(const UObject * WorldContextObject,const FVector Start,const FVector End,float Radius,FName ProfileName,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,TArray<FHitResult> & OutHits,bool bIgnoreSelf,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 2291–2304

```
2293 Объявляет — static const FName SphereTraceMultiName("SphereTraceMultiByProfile");
2294 Объявляет — FCollisionQueryParams Params = ConfigureCollisionParams(SphereTraceMultiName, bTraceComplex, ActorsToIgnore, bIgnoreSelf, WorldContextObject);
2296 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2297 Объявляет — bool const bHit = World ? World->SweepMultiByProfile(OutHits, Start, End, FQuat::Identity, ProfileName, FCollisionShape::MakeSphere(Radius), Params) : false;
2299 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2300   Вызывает DrawDebugSphereTraceMulti(World, Start, End, Radius, DrawDebugType, bHit, OutHits, TraceColor, TraceHitColor, DrawTime)
2303 Возвращает bHit
```

<a id="sym-1330799"></a>

## UKismetSystemLibrary::CapsuleTraceSingleByProfile

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2306 · function

```
bool UKismetSystemLibrary::CapsuleTraceSingleByProfile(const UObject * WorldContextObject,const FVector Start,const FVector End,float Radius,float HalfHeight,FName ProfileName,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,FHitResult & OutHit,bool bIgnoreSelf,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 2306–2319

```
2308 Объявляет — static const FName CapsuleTraceSingleName("CapsuleTraceSingleByProfile");
2309 Объявляет — FCollisionQueryParams Params = ConfigureCollisionParams(CapsuleTraceSingleName, bTraceComplex, ActorsToIgnore, bIgnoreSelf, WorldContextObject);
2311 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2312 Объявляет — bool const bHit = World ? World->SweepSingleByProfile(OutHit, Start, End, FQuat::Identity, ProfileName, FCollisionShape::MakeCapsule(Radius, HalfHeight), Params) : false;
2314 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2315   Вызывает DrawDebugCapsuleTraceSingle(World, Start, End, Radius, HalfHeight, DrawDebugType, bHit, OutHit, TraceColor, TraceHitColor, DrawTime)
2318 Возвращает bHit
```

<a id="sym-1330800"></a>

## UKismetSystemLibrary::CapsuleTraceMultiByProfile

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2322 · function

```
bool UKismetSystemLibrary::CapsuleTraceMultiByProfile(const UObject * WorldContextObject,const FVector Start,const FVector End,float Radius,float HalfHeight,FName ProfileName,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,EDrawDebugTrace::Type DrawDebugType,TArray<FHitResult> & OutHits,bool bIgnoreSelf,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 2322–2335

```
2324 Объявляет — static const FName CapsuleTraceMultiName("CapsuleTraceMultiByProfile");
2325 Объявляет — FCollisionQueryParams Params = ConfigureCollisionParams(CapsuleTraceMultiName, bTraceComplex, ActorsToIgnore, bIgnoreSelf, WorldContextObject);
2327 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2328 Объявляет — bool const bHit = World ? World->SweepMultiByProfile(OutHits, Start, End, FQuat::Identity, ProfileName, FCollisionShape::MakeCapsule(Radius, HalfHeight), Params) : false;
2330 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2331   Вызывает DrawDebugCapsuleTraceMulti(World, Start, End, Radius, HalfHeight, DrawDebugType, bHit, OutHits, TraceColor, TraceHitColor, DrawTime)
2334 Возвращает bHit
```

<a id="sym-1330801"></a>

## UKismetSystemLibrary::GetCollisionProfileNames

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2338 · function

```
TArray<FName> UKismetSystemLibrary::GetCollisionProfileNames()
```

AST · строки 2338–2354

```
2340 Объявляет — TArray<TSharedPtr<FName>> SharedNames;
2341 Вызывает UCollisionProfile::GetProfileNames(SharedNames)
2343 Объявляет — TArray<FName> Names;
2344 Вызывает Names.Reserve(SharedNames.Num())
2345 Перебор — for (const TSharedPtr<FName>& SharedName : SharedNames)
2347   Если (const FName* Name = SharedName.Get())
2349     Вызывает Names.Add(*Name)
2353 Возвращает Names
```

<a id="sym-1330802"></a>

## UKismetSystemLibrary::DrawDebugLine

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2358 · function

```
void UKismetSystemLibrary::DrawDebugLine(const UObject * WorldContextObject,FVector const LineStart,FVector const LineEnd,FLinearColor Color,float LifeTime,float Thickness,EDrawDebugSceneDepthPriorityGroup DepthPriority)
```

AST · строки 2358–2366

```
2360 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2361   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
2363     Вызывает ::DrawDebugLine(World, LineStart, LineEnd, Color.ToFColor(true), false, LifeTime, UE::Blueprint::Private::ConvertSceneDepthPriorityToEngineType(DepthPriority), Thickness)
```

<a id="sym-1330803"></a>

## UKismetSystemLibrary::DrawDebugCircle

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2369 · function

```
void UKismetSystemLibrary::DrawDebugCircle(const UObject * WorldContextObject,FVector Center,float Radius,int32 NumSegments,FLinearColor LineColor,float LifeTime,float Thickness,FVector YAxis,FVector ZAxis,bool bDrawAxis,EDrawDebugSceneDepthPriorityGroup DepthPriority)
```

AST · строки 2369–2377

```
2371 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2372   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
2374     Вызывает ::DrawDebugCircle(World, Center, Radius, NumSegments, LineColor.ToFColor(true), false, LifeTime, UE::Blueprint::Private::ConvertSceneDepthPriorityToEngineType(DepthPriority), Thickness, YAxis, ZAxis, bDrawAxis)
```

<a id="sym-1330804"></a>

## UKismetSystemLibrary::DrawDebugPoint

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2380 · function

```
void UKismetSystemLibrary::DrawDebugPoint(const UObject * WorldContextObject,FVector const Position,float Size,FLinearColor PointColor,float LifeTime,EDrawDebugSceneDepthPriorityGroup DepthPriority)
```

AST · строки 2380–2388

```
2382 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2383   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
2385     Вызывает ::DrawDebugPoint(World, Position, Size, PointColor.ToFColor(true), false, LifeTime, UE::Blueprint::Private::ConvertSceneDepthPriorityToEngineType(DepthPriority))
```

<a id="sym-1330805"></a>

## UKismetSystemLibrary::DrawDebugArrow

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2391 · function

```
void UKismetSystemLibrary::DrawDebugArrow(const UObject * WorldContextObject,FVector const LineStart,FVector const LineEnd,float ArrowSize,FLinearColor Color,float LifeTime,float Thickness,EDrawDebugSceneDepthPriorityGroup DepthPriority)
```

AST · строки 2391–2400

```
2393 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2394   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2395   Если (World != nullptr)
2397     Вызывает ::DrawDebugDirectionalArrow(World, LineStart, LineEnd, ArrowSize, Color.ToFColor(true), false, LifeTime, UE::Blueprint::Private::ConvertSceneDepthPriorityToEngineType(DepthPriority), Thickness)
```

<a id="sym-1330806"></a>

## UKismetSystemLibrary::DrawDebugBox

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2403 · function

```
void UKismetSystemLibrary::DrawDebugBox(const UObject * WorldContextObject,FVector const Center,FVector Extent,FLinearColor Color,const FRotator Rotation,float LifeTime,float Thickness,EDrawDebugSceneDepthPriorityGroup DepthPriority)
```

AST · строки 2403–2418

```
2405 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2406   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
2408     Если (Rotation == FRotator::ZeroRotator)
2410       Вызывает ::DrawDebugBox(World, Center, Extent, Color.ToFColor(true), false, LifeTime, UE::Blueprint::Private::ConvertSceneDepthPriorityToEngineType(DepthPriority), Thickness)
2412     Иначе
2414       Вызывает ::DrawDebugBox(World, Center, Extent, Rotation.Quaternion(), Color.ToFColor(true), false, LifeTime, UE::Blueprint::Private::ConvertSceneDepthPriorityToEngineType(DepthPriority), Thickness)
```

<a id="sym-1330807"></a>

## UKismetSystemLibrary::DrawDebugCoordinateSystem

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2421 · function

```
void UKismetSystemLibrary::DrawDebugCoordinateSystem(const UObject * WorldContextObject,FVector const AxisLoc,FRotator const AxisRot,float Scale,float LifeTime,float Thickness,EDrawDebugSceneDepthPriorityGroup DepthPriority)
```

AST · строки 2421–2429

```
2423 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2424   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
2426     Вызывает ::DrawDebugCoordinateSystem(World, AxisLoc, AxisRot, Scale, false, LifeTime, UE::Blueprint::Private::ConvertSceneDepthPriorityToEngineType(DepthPriority), Thickness)
```

<a id="sym-1330808"></a>

## UKismetSystemLibrary::DrawDebugSphere

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2432 · function

```
void UKismetSystemLibrary::DrawDebugSphere(const UObject * WorldContextObject,FVector const Center,float Radius,int32 Segments,FLinearColor Color,float LifeTime,float Thickness,EDrawDebugSceneDepthPriorityGroup DepthPriority)
```

AST · строки 2432–2440

```
2434 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2435   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
2437     Вызывает ::DrawDebugSphere(World, Center, Radius, Segments, Color.ToFColor(true), false, LifeTime, UE::Blueprint::Private::ConvertSceneDepthPriorityToEngineType(DepthPriority), Thickness)
```

<a id="sym-1330809"></a>

## UKismetSystemLibrary::DrawDebugCylinder

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2443 · function

```
void UKismetSystemLibrary::DrawDebugCylinder(const UObject * WorldContextObject,FVector const Start,FVector const End,float Radius,int32 Segments,FLinearColor Color,float LifeTime,float Thickness,EDrawDebugSceneDepthPriorityGroup DepthPriority)
```

AST · строки 2443–2451

```
2445 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2446   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
2448     Вызывает ::DrawDebugCylinder(World, Start, End, Radius, Segments, Color.ToFColor(true), false, LifeTime, UE::Blueprint::Private::ConvertSceneDepthPriorityToEngineType(DepthPriority), Thickness)
```

<a id="sym-1330810"></a>

## UKismetSystemLibrary::DrawDebugCone

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2454 · function

```
void UKismetSystemLibrary::DrawDebugCone(const UObject * WorldContextObject,FVector const Origin,FVector const Direction,float Length,float AngleWidth,float AngleHeight,int32 NumSides,FLinearColor Color,float Duration,float Thickness)
```

AST · строки 2454–2462

```
2456 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2457   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
2459     Вызывает ::DrawDebugCone(World, Origin, Direction, Length, AngleWidth, AngleHeight, NumSides, Color.ToFColor(true), false, Duration, SDPG_World, Thickness)
```

<a id="sym-1330811"></a>

## UKismetSystemLibrary::DrawDebugConeInDegrees

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2464 · function

```
void UKismetSystemLibrary::DrawDebugConeInDegrees(const UObject * WorldContextObject,FVector const Origin,FVector const Direction,float Length,float AngleWidth,float AngleHeight,int32 NumSides,FLinearColor Color,float LifeTime,float Thickness,EDrawDebugSceneDepthPriorityGroup DepthPriority)
```

AST · строки 2464–2472

```
2466 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2467   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
2469     Вызывает ::DrawDebugCone(World, Origin, Direction, Length, FMath::DegreesToRadians(AngleWidth), FMath::DegreesToRadians(AngleHeight), NumSides, Color.ToFColor(true), false, LifeTime, UE::Blueprint::Private::ConvertSceneDepthPriorityToEngineType(DepthPriority), Thickness)
```

<a id="sym-1330812"></a>

## UKismetSystemLibrary::DrawDebugCapsule

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2475 · function

```
void UKismetSystemLibrary::DrawDebugCapsule(const UObject * WorldContextObject,FVector const Center,float HalfHeight,float Radius,const FRotator Rotation,FLinearColor Color,float LifeTime,float Thickness,EDrawDebugSceneDepthPriorityGroup DepthPriority)
```

AST · строки 2475–2483

```
2477 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2478   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
2480     Вызывает ::DrawDebugCapsule(World, Center, HalfHeight, Radius, Rotation.Quaternion(), Color.ToFColor(true), false, LifeTime, UE::Blueprint::Private::ConvertSceneDepthPriorityToEngineType(DepthPriority), Thickness)
```

<a id="sym-1330813"></a>

## UKismetSystemLibrary::DrawDebugString

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2486 · function

```
void UKismetSystemLibrary::DrawDebugString(const UObject * WorldContextObject,FVector const TextLocation,const FString & Text,class AActor * TestBaseActor,FLinearColor TextColor,float Duration)
```

AST · строки 2486–2494

```
2488 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2489   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
2491     Вызывает ::DrawDebugString(World, TextLocation, Text, TestBaseActor, TextColor.ToFColor(true), Duration)
```

<a id="sym-1330814"></a>

## UKismetSystemLibrary::FlushDebugStrings

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2497 · function

```
void UKismetSystemLibrary::FlushDebugStrings(const UObject * WorldContextObject)
```

AST · строки 2497–2505

```
2499 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2500   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
2502     Вызывает ::FlushDebugStrings( World )
```

<a id="sym-1330815"></a>

## UKismetSystemLibrary::DrawDebugPlane

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2508 · function

```
void UKismetSystemLibrary::DrawDebugPlane(const UObject * WorldContextObject,FPlane const & P,FVector const Loc,float Size,FLinearColor Color,float LifeTime,EDrawDebugSceneDepthPriorityGroup DepthPriority)
```

AST · строки 2508–2516

```
2510 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2511   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
2513     Вызывает ::DrawDebugSolidPlane(World, P, Loc, Size, Color.ToFColor(true), false, LifeTime, UE::Blueprint::Private::ConvertSceneDepthPriorityToEngineType(DepthPriority))
```

<a id="sym-1330816"></a>

## UKismetSystemLibrary::FlushPersistentDebugLines

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2519 · function

```
void UKismetSystemLibrary::FlushPersistentDebugLines(const UObject * WorldContextObject)
```

AST · строки 2519–2527

```
2521 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2522   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
2524     Вызывает ::FlushPersistentDebugLines( World )
```

<a id="sym-1330817"></a>

## UKismetSystemLibrary::DrawDebugFrustum

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2530 · function

```
void UKismetSystemLibrary::DrawDebugFrustum(const UObject * WorldContextObject,const FTransform & FrustumTransform,FLinearColor FrustumColor,float Duration,float Thickness)
```

AST · строки 2530–2540

```
2532 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2533   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
2534   Если (World != nullptr && FrustumTransform.IsRotationNormalized())
2536     Объявляет — FMatrix FrustumToWorld = FrustumTransform.ToMatrixWithScale();
2537     Вызывает ::DrawDebugFrustum(World, FrustumToWorld, FrustumColor.ToFColor(true), false, Duration, SDPG_World, Thickness)
```

<a id="sym-1330818"></a>

## UKismetSystemLibrary::DrawDebugCamera

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2543 · function

```
void UKismetSystemLibrary::DrawDebugCamera(const ACameraActor * CameraActor,FLinearColor CameraColor,float Duration)
```

AST · строки 2543–2553

```
2545 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2546   Если (CameraActor)
2548     Объявляет — FVector CamLoc = CameraActor->GetActorLocation();
2549     Объявляет — FRotator CamRot = CameraActor->GetActorRotation();
2550     Вызывает ::DrawDebugCamera(CameraActor->GetWorld(), CameraActor->GetActorLocation(), CameraActor->GetActorRotation(), CameraActor->GetCameraComponent()->FieldOfView, 1.0f, CameraColor.ToFColor(true), false, Duration, SDPG_World)
```

<a id="sym-1330819"></a>

## UKismetSystemLibrary::DrawDebugFloatHistoryTransform

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2555 · function

```
void UKismetSystemLibrary::DrawDebugFloatHistoryTransform(const UObject * WorldContextObject,const FDebugFloatHistory & FloatHistory,const FTransform & DrawTransform,FVector2D DrawSize,FLinearColor DrawColor,float LifeTime)
```

AST · строки 2555–2563

```
2557 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2558   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
2560     Вызывает ::DrawDebugFloatHistory(*World, FloatHistory, DrawTransform, DrawSize, DrawColor.ToFColor(true), false, LifeTime)
```

<a id="sym-1330820"></a>

## UKismetSystemLibrary::DrawDebugFloatHistoryLocation

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2565 · function

```
void UKismetSystemLibrary::DrawDebugFloatHistoryLocation(const UObject * WorldContextObject,const FDebugFloatHistory & FloatHistory,FVector DrawLocation,FVector2D DrawSize,FLinearColor DrawColor,float LifeTime)
```

AST · строки 2565–2573

```
2567 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
2568   Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
2570     Вызывает ::DrawDebugFloatHistory(*World, FloatHistory, DrawLocation, DrawSize, DrawColor.ToFColor(true), false, LifeTime)
```

<a id="sym-1330821"></a>

## UKismetSystemLibrary::AddFloatHistorySample

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2575 · function

```
FDebugFloatHistory UKismetSystemLibrary::AddFloatHistorySample(float Value,const FDebugFloatHistory & FloatHistory)
```

AST · строки 2575–2580

```
2577 Объявляет — FDebugFloatHistory* const MutableFloatHistory = const_cast<FDebugFloatHistory*>(&FloatHistory);
2578 Вызывает MutableFloatHistory->AddSample(Value)
2579 Возвращает FloatHistory
```

<a id="sym-1330822"></a>

## UKismetSystemLibrary::CreateCopyForUndoBuffer

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2583 · function

```
void UKismetSystemLibrary::CreateCopyForUndoBuffer(UObject * ObjectToModify)
```

AST · строки 2583–2589

```
2585 Если (ObjectToModify != NULL)
2587   Вызывает ObjectToModify->Modify()
```

<a id="sym-1330823"></a>

## UKismetSystemLibrary::GetComponentBounds

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2591 · function

```
void UKismetSystemLibrary::GetComponentBounds(const USceneComponent * Component,FVector & Origin,FVector & BoxExtent,float & SphereRadius)
```

AST · строки 2591–2606

```
2593 Если (Component != NULL)
2595   Записывает в Origin значение Component->Bounds.Origin
2596   Записывает в BoxExtent значение Component->Bounds.BoxExtent
2597   Записывает в SphereRadius значение Component->Bounds.SphereRadius
2599 Иначе
2601   Записывает в Origin значение FVector::ZeroVector
2602   Записывает в BoxExtent значение FVector::ZeroVector
2603   Записывает в SphereRadius значение 0.0f
2604   Вызывает UE_LOGF(LogBlueprintUserMessages, Verbose, "GetComponentBounds passed a bad component")
```

<a id="sym-1330824"></a>

## UKismetSystemLibrary::GetActorBounds

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2608 · function

```
void UKismetSystemLibrary::GetActorBounds(const AActor * Actor,FVector & Origin,FVector & BoxExtent)
```

AST · строки 2608–2623

```
2610 Если (Actor != NULL)
2612   Объявляет — const FBox Bounds = Actor->GetComponentsBoundingBox(true);
2615   Вызывает Bounds.GetCenterAndExtents(Origin, BoxExtent)
2617 Иначе
2619   Записывает в Origin значение FVector::ZeroVector
2620   Записывает в BoxExtent значение FVector::ZeroVector
2621   Вызывает UE_LOGF(LogBlueprintUserMessages, Verbose, "GetActorBounds passed a bad actor")
```

<a id="sym-1330825"></a>

## UKismetSystemLibrary::Delay

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2626 · function

```
void UKismetSystemLibrary::Delay(const UObject * WorldContextObject,float Duration,FLatentActionInfo LatentInfo)
```

AST · строки 2626–2636

```
2628 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
2630   Объявляет — FLatentActionManager& LatentActionManager = World->GetLatentActionManager();
2631   Если (LatentActionManager.FindExistingAction<FDelayAction>(LatentInfo.CallbackTarget, LatentInfo.UUID) == NULL)
2633     Вызывает LatentActionManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, new FDelayAction(Duration, LatentInfo))
```

<a id="sym-1330826"></a>

## UKismetSystemLibrary::DelayUntilNextTick

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2638 · function

```
void UKismetSystemLibrary::DelayUntilNextTick(const UObject * WorldContextObject,FLatentActionInfo LatentInfo)
```

AST · строки 2638–2648

```
2640 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
2642   Объявляет — FLatentActionManager& LatentActionManager = World->GetLatentActionManager();
2643   Если (LatentActionManager.FindExistingAction<FDelayUntilNextTickAction>(LatentInfo.CallbackTarget, LatentInfo.UUID) == NULL)
2645     Вызывает LatentActionManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, new FDelayUntilNextTickAction(LatentInfo))
```

<a id="sym-1330827"></a>

## UKismetSystemLibrary::DelayUntilNextFrame

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2650 · function

```
void UKismetSystemLibrary::DelayUntilNextFrame(const UObject * WorldContextObject,FLatentActionInfo LatentInfo)
```

AST · строки 2650–2660

```
2652 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
2654   Объявляет — FLatentActionManager& LatentActionManager = World->GetLatentActionManager();
2655   Если (LatentActionManager.FindExistingAction<FDelayUntilNextFrameAction>(LatentInfo.CallbackTarget, LatentInfo.UUID) == NULL)
2657     Вызывает LatentActionManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, new FDelayUntilNextFrameAction(LatentInfo))
```

<a id="sym-1330828"></a>

## UKismetSystemLibrary::RetriggerableDelay

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2664 · function

```
void UKismetSystemLibrary::RetriggerableDelay(const UObject * WorldContextObject,float Duration,FLatentActionInfo LatentInfo)
```

AST · строки 2664–2680

```
2666 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
2668   Объявляет — FLatentActionManager& LatentActionManager = World->GetLatentActionManager();
2669   Объявляет — FDelayAction* Action = LatentActionManager.FindExistingAction<FDelayAction>(LatentInfo.CallbackTarget, LatentInfo.UUID);
2670   Если (Action == NULL)
2672     Вызывает LatentActionManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, new FDelayAction(Duration, LatentInfo))
2674   Иначе
2677     Записывает в Action->TimeRemaining значение Duration
```

<a id="sym-1330829"></a>

## UKismetSystemLibrary::MoveComponentTo

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2682 · function

```
void UKismetSystemLibrary::MoveComponentTo(USceneComponent * Component,FVector TargetRelativeLocation,FRotator TargetRelativeRotation,bool bEaseOut,bool bEaseIn,float OverTime,bool bForceShortestRotationPath,TEnumAsByte<EMoveComponentAction::Type> MoveAction,FLatentActionInfo LatentInfo)
```

AST · строки 2682–2743

```
2684 Если (UWorld* World = GEngine->GetWorldFromContextObject(Component, EGetWorldErrorMode::LogAndReturnNull))
2686   Объявляет — FLatentActionManager& LatentActionManager = World->GetLatentActionManager();
2687   Объявляет — FInterpolateComponentToAction* Action = LatentActionManager.FindExistingAction<FInterpolateComponentToAction>(LatentInfo.CallbackTarget, LatentInfo.UUID);
2689   Объявляет — const FVector ComponentLocation = (Component != NULL) ? Component->GetRelativeLocation() : FVector::ZeroVector;
2690   Объявляет — const FRotator ComponentRotation = (Component != NULL) ? Component->GetRelativeRotation() : FRotator::ZeroRotator;
2693   Если (Action == NULL)
2695     Если (MoveAction == EMoveComponentAction::Move)
2698       Записывает в Action значение new FInterpolateComponentToAction(OverTime, LatentInfo, Component, bEaseOut, bEaseIn, bForceShortestRotationPath)
2700       Записывает в Action->TargetLocation значение TargetRelativeLocation
2701       Записывает в Action->TargetRotation значение TargetRelativeRotation
2703       Записывает в Action->InitialLocation значение ComponentLocation
2704       Записывает в Action->InitialRotation значение ComponentRotation
2706       Вызывает LatentActionManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, Action)
2709   Иначе
2711     Если (MoveAction == EMoveComponentAction::Move)
2714       Записывает в Action->TotalTime значение OverTime
2715       Записывает в Action->TimeElapsed значение 0.f
2717       Записывает в Action->TargetLocation значение TargetRelativeLocation
2718       Записывает в Action->TargetRotation значение TargetRelativeRotation
2720       Записывает в Action->InitialLocation значение ComponentLocation
2721       Записывает в Action->InitialRotation значение ComponentRotation
2723     Иначе
2723       Если (MoveAction == EMoveComponentAction::Stop)
2726         Записывает в Action->bInterpolating значение false
2728       Иначе
2728         Если (MoveAction == EMoveComponentAction::Return)
2731           Записывает в Action->TotalTime значение Action->TimeElapsed
2732           Записывает в Action->TimeElapsed значение 0.f
2735           Записывает в Action->TargetLocation значение Action->InitialLocation
2736           Записывает в Action->TargetRotation значение Action->InitialRotation
2738           Записывает в Action->InitialLocation значение ComponentLocation
2739           Записывает в Action->InitialRotation значение ComponentRotation
```

<a id="sym-1330830"></a>

## UKismetSystemLibrary::GetRenderingDetailMode

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2745 · function

```
int32 UKismetSystemLibrary::GetRenderingDetailMode()
```

AST · строки 2745–2753

```
2747 Объявляет — static const IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.DetailMode"));
2750 Объявляет — int32 Ret = FMath::Clamp(CVar->GetInt(), 0, DM_MAX - 1);
2752 Возвращает Ret
```

<a id="sym-1330831"></a>

## UKismetSystemLibrary::GetRenderingMaterialQualityLevel

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2755 · function

```
int32 UKismetSystemLibrary::GetRenderingMaterialQualityLevel()
```

AST · строки 2755–2763

```
2757 Объявляет — static const IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.MaterialQualityLevel"));
2760 Объявляет — int32 Ret = FMath::Clamp(CVar->GetInt(), 0, (int32)EMaterialQualityLevel::Num - 1);
2762 Возвращает Ret
```

<a id="sym-1330832"></a>

## UKismetSystemLibrary::GetSupportedFullscreenResolutions

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2765 · function

```
bool UKismetSystemLibrary::GetSupportedFullscreenResolutions(TArray<FIntPoint> & Resolutions)
```

AST · строки 2765–2805

```
2767 Объявляет — uint32 MinYResolution = UKismetSystemLibrary::GetMinYResolutionForUI();
2769 Объявляет — FScreenResolutionArray SupportedResolutions;
2770 Если ( RHIGetAvailableResolutions(SupportedResolutions, true) )
2772   Объявляет — uint32 LargestY = 0;
2773   Перебор — for ( const FScreenResolutionRHI& SupportedResolution : SupportedResolutions )
2775     Записывает в LargestY значение FMath::Max(LargestY, SupportedResolution.Height)
2776     Если (SupportedResolution.Height >= MinYResolution)
2778       Объявляет — FIntPoint Resolution;
2779       Записывает в Resolution.X значение SupportedResolution.Width
2780       Записывает в Resolution.Y значение SupportedResolution.Height
2782       Вызывает Resolutions.Add(Resolution)
2785   Если (!Resolutions.Num())
2788     Перебор — for ( const FScreenResolutionRHI& SupportedResolution : SupportedResolutions )
2790       Если (SupportedResolution.Height == LargestY)
2792         Объявляет — FIntPoint Resolution;
2793         Записывает в Resolution.X значение SupportedResolution.Width
2794         Записывает в Resolution.Y значение SupportedResolution.Height
2796         Вызывает Resolutions.Add(Resolution)
2801   Возвращает true
2804 Возвращает false
```

<a id="sym-1330833"></a>

## UKismetSystemLibrary::GetConvenientWindowedResolutions

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2807 · function

```
bool UKismetSystemLibrary::GetConvenientWindowedResolutions(TArray<FIntPoint> & Resolutions)
```

AST · строки 2807–2823

```
2809 Объявляет — FDisplayMetrics DisplayMetrics;
2810 Если (FSlateApplication::IsInitialized())
2812   Вызывает FSlateApplication::Get().GetInitialDisplayMetrics(DisplayMetrics)
2814 Иначе
2816   Вызывает FDisplayMetrics::RebuildDisplayMetrics(DisplayMetrics)
2819 Объявляет — extern void GenerateConvenientWindowedResolutions(const struct FDisplayMetrics& InDisplayMetrics, TArray<FIntPoint>& OutResolutions);
2820 Вызывает GenerateConvenientWindowedResolutions(DisplayMetrics, Resolutions)
2822 Возвращает true
```

<a id="sym-1330834"></a>

## UKismetSystemLibrary::GetMinYResolutionForUI

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2839 · function

```
int32 UKismetSystemLibrary::GetMinYResolutionForUI()
```

AST · строки 2839–2844

```
2841 Объявляет — int32 Value = FMath::Clamp(CVarMinYResolutionForUI.GetValueOnGameThread(), 200, 8 * 1024);
2843 Возвращает Value
```

<a id="sym-1330835"></a>

## UKismetSystemLibrary::GetMinYResolutionFor3DView

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2846 · function

```
int32 UKismetSystemLibrary::GetMinYResolutionFor3DView()
```

AST · строки 2846–2851

```
2848 Объявляет — int32 Value = FMath::Clamp(CVarMinYResolutionFor3DView.GetValueOnGameThread(), 200, 8 * 1024);
2850 Возвращает Value
```

<a id="sym-1330836"></a>

## UKismetSystemLibrary::LaunchURL

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2853 · function

```
void UKismetSystemLibrary::LaunchURL(const FString & URL)
```

AST · строки 2853–2861

```
2855 Если (!URL.IsEmpty())
2857   Объявляет — UE::Core::FURLRequestFilter Filter(TEXT("SystemLibrary.LaunchURLFilter"), GEngineIni);
2859   Вызывает FPlatformProcess::LaunchURLFiltered(*URL, nullptr, nullptr, Filter)
```

<a id="sym-1330837"></a>

## UKismetSystemLibrary::LaunchExternalUrl

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2863 · function

```
void UKismetSystemLibrary::LaunchExternalUrl(const TArray<FString> & DomainStrings,const FString & URL)
```

AST · строки 2863–2873

```
2865 Если (!URL.IsEmpty())
2867   Объявляет — UE::Core::FURLRequestFilter::FRequestMap AllowedDomains;
2868   Вызывает AllowedDomains.Add(TEXT("http"), DomainStrings)
2869   Объявляет — UE::Core::FURLRequestFilter Filter(AllowedDomains);
2871   Вызывает FPlatformProcess::LaunchURLFiltered(*URL, nullptr, nullptr, Filter)
```

<a id="sym-1330838"></a>

## UKismetSystemLibrary::CanLaunchURL

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2875 · function

```
bool UKismetSystemLibrary::CanLaunchURL(const FString & URL)
```

AST · строки 2875–2883

```
2877 Если (!URL.IsEmpty())
2879   Возвращает FPlatformProcess::CanLaunchURL(*URL)
2882 Возвращает false
```

<a id="sym-1330839"></a>

## UKismetSystemLibrary::CollectGarbage

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2885 · function

```
void UKismetSystemLibrary::CollectGarbage()
```

Передаёт управление GEngine->ForceGarbageCollection с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 2885–2888

```
2887 Вызывает GEngine->ForceGarbageCollection(true)
```

<a id="sym-1330840"></a>

## UKismetSystemLibrary::ShowAdBanner

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2890 · function

```
void UKismetSystemLibrary::ShowAdBanner(int32 AdIdIndex,bool bShowOnBottomOfScreen)
```

AST · строки 2890–2896

```
2892 Если (IAdvertisingProvider* Provider = FAdvertising::Get().GetDefaultProvider())
2894   Вызывает Provider->ShowAdBanner(bShowOnBottomOfScreen, AdIdIndex)
```

<a id="sym-1330841"></a>

## UKismetSystemLibrary::GetAdIDCount

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2898 · function

```
int32 UKismetSystemLibrary::GetAdIDCount()
```

AST · строки 2898–2907

```
2900 Объявляет — uint32 AdIDCount = 0;
2901 Если (IAdvertisingProvider* Provider = FAdvertising::Get().GetDefaultProvider())
2903   Записывает в AdIDCount значение Provider->GetAdIDCount()
2906 Возвращает AdIDCount
```

<a id="sym-1330842"></a>

## UKismetSystemLibrary::HideAdBanner

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2909 · function

```
void UKismetSystemLibrary::HideAdBanner()
```

AST · строки 2909–2915

```
2911 Если (IAdvertisingProvider* Provider = FAdvertising::Get().GetDefaultProvider())
2913   Вызывает Provider->HideAdBanner()
```

<a id="sym-1330843"></a>

## UKismetSystemLibrary::ForceCloseAdBanner

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2917 · function

```
void UKismetSystemLibrary::ForceCloseAdBanner()
```

AST · строки 2917–2923

```
2919 Если (IAdvertisingProvider* Provider = FAdvertising::Get().GetDefaultProvider())
2921   Вызывает Provider->CloseAdBanner()
```

<a id="sym-1330844"></a>

## UKismetSystemLibrary::LoadInterstitialAd

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2925 · function

```
void UKismetSystemLibrary::LoadInterstitialAd(int32 AdIdIndex)
```

AST · строки 2925–2931

```
2927 Если (IAdvertisingProvider* Provider = FAdvertising::Get().GetDefaultProvider())
2929   Вызывает Provider->LoadInterstitialAd(AdIdIndex)
```

<a id="sym-1330845"></a>

## UKismetSystemLibrary::IsInterstitialAdAvailable

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2933 · function

```
bool UKismetSystemLibrary::IsInterstitialAdAvailable()
```

AST · строки 2933–2940

```
2935 Если (IAdvertisingProvider* Provider = FAdvertising::Get().GetDefaultProvider())
2937   Возвращает Provider->IsInterstitialAdAvailable()
2939 Возвращает false
```

<a id="sym-1330846"></a>

## UKismetSystemLibrary::IsInterstitialAdRequested

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2942 · function

```
bool UKismetSystemLibrary::IsInterstitialAdRequested()
```

AST · строки 2942–2949

```
2944 Если (IAdvertisingProvider* Provider = FAdvertising::Get().GetDefaultProvider())
2946   Возвращает Provider->IsInterstitialAdRequested()
2948 Возвращает false
```

<a id="sym-1330847"></a>

## UKismetSystemLibrary::ShowInterstitialAd

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2951 · function

```
void UKismetSystemLibrary::ShowInterstitialAd()
```

AST · строки 2951–2957

```
2953 Если (IAdvertisingProvider* Provider = FAdvertising::Get().GetDefaultProvider())
2955   Вызывает Provider->ShowInterstitialAd()
```

<a id="sym-1330848"></a>

## UKismetSystemLibrary::ShowPlatformSpecificLeaderboardScreen

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2959 · function

```
void UKismetSystemLibrary::ShowPlatformSpecificLeaderboardScreen(const FString & CategoryName)
```

AST · строки 2959–2963

```
2962 Вызывает UOnlineEngineInterface::Get()->ShowLeaderboardUI(nullptr, CategoryName)
```

<a id="sym-1330849"></a>

## UKismetSystemLibrary::ShowPlatformSpecificAchievementsScreen

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2965 · function

```
void UKismetSystemLibrary::ShowPlatformSpecificAchievementsScreen(const APlayerController * SpecificPlayer)
```

AST · строки 2965–2981

```
2967 Объявляет — UWorld* World = SpecificPlayer ? SpecificPlayer->GetWorld() : nullptr;
2970 Объявляет — int LocalUserNum = 0;
2971 Если (SpecificPlayer)
2973   Объявляет — ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(SpecificPlayer->Player);
2974   Если (LocalPlayer)
2976     Записывает в LocalUserNum значение LocalPlayer->GetControllerId()
2980 Вызывает UOnlineEngineInterface::Get()->ShowAchievementsUI(World, LocalUserNum)
```

<a id="sym-1330850"></a>

## UKismetSystemLibrary::IsLoggedIn

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 2983 · function

```
bool UKismetSystemLibrary::IsLoggedIn(const APlayerController * SpecificPlayer)
```

AST · строки 2983–2998

```
2985 Объявляет — UWorld* World = SpecificPlayer ? SpecificPlayer->GetWorld() : nullptr;
2987 Объявляет — int LocalUserNum = 0;
2988 Если (SpecificPlayer != nullptr)
2990   Объявляет — ULocalPlayer* LocalPlayer = Cast<ULocalPlayer>(SpecificPlayer->Player);
2991   Если (LocalPlayer)
2993     Записывает в LocalUserNum значение LocalPlayer->GetControllerId()
2997 Возвращает UOnlineEngineInterface::Get()->IsLoggedIn(World, LocalUserNum)
```

<a id="sym-1330851"></a>

## UKismetSystemLibrary::SetStructurePropertyByName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3000 · function

```
void UKismetSystemLibrary::SetStructurePropertyByName(UObject * Object,FName PropertyName,const FGenericStruct & Value)
```

Передаёт управление check с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 3000–3004

```
3003 Вызывает check(0)
```

<a id="sym-1330852"></a>

## UKismetSystemLibrary::IsScreensaverEnabled

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3006 · function

```
bool UKismetSystemLibrary::IsScreensaverEnabled()
```

Возвращает результат FPlatformApplicationMisc::IsScreensaverEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3006–3009

```
3008 Возвращает FPlatformApplicationMisc::IsScreensaverEnabled()
```

<a id="sym-1330853"></a>

## UKismetSystemLibrary::ControlScreensaver

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3011 · function

```
void UKismetSystemLibrary::ControlScreensaver(bool bAllowScreenSaver)
```

Передаёт управление FPlatformApplicationMisc::ControlScreensaver с аргументами bAllowScreenSaver ? FPlatformApplicationMisc::EScreenSaverAction::Enable : FPlatformApplicationMisc::EScreenSaverAction::Disable. Сам вызов записан как отдельная инструкция.

AST · строки 3011–3014

```
3013 Вызывает FPlatformApplicationMisc::ControlScreensaver(bAllowScreenSaver ? FPlatformApplicationMisc::EScreenSaverAction::Enable : FPlatformApplicationMisc::EScreenSaverAction::Disable)
```

<a id="sym-1330854"></a>

## UKismetSystemLibrary::SetVolumeButtonsHandledBySystem

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3016 · function

```
void UKismetSystemLibrary::SetVolumeButtonsHandledBySystem(bool bEnabled)
```

Передаёт управление FPlatformMisc::SetVolumeButtonsHandledBySystem с аргументами bEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 3016–3019

```
3018 Вызывает FPlatformMisc::SetVolumeButtonsHandledBySystem(bEnabled)
```

<a id="sym-1330855"></a>

## UKismetSystemLibrary::GetVolumeButtonsHandledBySystem

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3021 · function

```
bool UKismetSystemLibrary::GetVolumeButtonsHandledBySystem()
```

Возвращает результат FPlatformMisc::GetVolumeButtonsHandledBySystem без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3021–3024

```
3023 Возвращает FPlatformMisc::GetVolumeButtonsHandledBySystem()
```

<a id="sym-1330856"></a>

## UKismetSystemLibrary::SetGamepadsBlockDeviceFeedback

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3026 · function

```
void UKismetSystemLibrary::SetGamepadsBlockDeviceFeedback(bool bBlock)
```

Передаёт управление FPlatformApplicationMisc::SetGamepadsBlockDeviceFeedback с аргументами bBlock. Сам вызов записан как отдельная инструкция.

AST · строки 3026–3030

```
3028 Вызывает FPlatformApplicationMisc::SetGamepadsBlockDeviceFeedback(bBlock)
```

<a id="sym-1330857"></a>

## UKismetSystemLibrary::ResetGamepadAssignments

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3032 · function

```
void UKismetSystemLibrary::ResetGamepadAssignments()
```

Передаёт управление FPlatformApplicationMisc::ResetGamepadAssignments без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3032–3035

```
3034 Вызывает FPlatformApplicationMisc::ResetGamepadAssignments()
```

<a id="sym-1330858"></a>

## UKismetSystemLibrary::ResetGamepadAssignmentToController

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3037 · function

```
void UKismetSystemLibrary::ResetGamepadAssignmentToController(int32 ControllerId)
```

Передаёт управление FPlatformApplicationMisc::ResetGamepadAssignmentToController с аргументами ControllerId. Сам вызов записан как отдельная инструкция.

AST · строки 3037–3040

```
3039 Вызывает FPlatformApplicationMisc::ResetGamepadAssignmentToController(ControllerId)
```

<a id="sym-1330859"></a>

## UKismetSystemLibrary::IsControllerAssignedToGamepad

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3042 · function

```
bool UKismetSystemLibrary::IsControllerAssignedToGamepad(int32 ControllerId)
```

Возвращает результат FPlatformApplicationMisc::IsControllerAssignedToGamepad с аргументами ControllerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3042–3045

```
3044 Возвращает FPlatformApplicationMisc::IsControllerAssignedToGamepad(ControllerId)
```

<a id="sym-1330860"></a>

## UKismetSystemLibrary::GetGamepadControllerName

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3047 · function

```
FString UKismetSystemLibrary::GetGamepadControllerName(int32 ControllerId)
```

Возвращает результат FPlatformApplicationMisc::GetGamepadControllerName с аргументами ControllerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3047–3050

```
3049 Возвращает FPlatformApplicationMisc::GetGamepadControllerName(ControllerId)
```

<a id="sym-1330861"></a>

## UKismetSystemLibrary::GetGamepadButtonGlyph

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3052 · function

```
UTexture2D * UKismetSystemLibrary::GetGamepadButtonGlyph(const FString & ButtonKey,int32 ControllerIndex)
```

AST · строки 3052–3055

```
3054 Возвращает FPlatformApplicationMisc::GetGamepadButtonGlyph(FName(*ButtonKey), ControllerIndex)
```

<a id="sym-1330862"></a>

## UKismetSystemLibrary::SetSuppressViewportTransitionMessage

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3057 · function

```
void UKismetSystemLibrary::SetSuppressViewportTransitionMessage(const UObject * WorldContextObject,bool bState)
```

AST · строки 3057–3064

```
3059 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
3060 Если (World && World->GetFirstLocalPlayerFromController() != nullptr && World->GetFirstLocalPlayerFromController()->ViewportClient != nullptr )
3062   Вызывает World->GetFirstLocalPlayerFromController()->ViewportClient->SetSuppressTransitionMessage(bState)
```

<a id="sym-1330863"></a>

## UKismetSystemLibrary::GetPreferredLanguages

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3066 · function

```
TArray<FString> UKismetSystemLibrary::GetPreferredLanguages()
```

Возвращает результат FPlatformMisc::GetPreferredLanguages без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3066–3069

```
3068 Возвращает FPlatformMisc::GetPreferredLanguages()
```

<a id="sym-1330864"></a>

## UKismetSystemLibrary::GetDefaultLanguage

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3071 · function

```
FString UKismetSystemLibrary::GetDefaultLanguage()
```

Возвращает результат FPlatformMisc::GetDefaultLanguage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3071–3074

```
3073 Возвращает FPlatformMisc::GetDefaultLanguage()
```

<a id="sym-1330865"></a>

## UKismetSystemLibrary::GetDefaultLocale

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3076 · function

```
FString UKismetSystemLibrary::GetDefaultLocale()
```

Возвращает результат FPlatformMisc::GetDefaultLocale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3076–3079

```
3078 Возвращает FPlatformMisc::GetDefaultLocale()
```

<a id="sym-1330866"></a>

## UKismetSystemLibrary::GetLocalCurrencyCode

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3081 · function

```
FString UKismetSystemLibrary::GetLocalCurrencyCode()
```

Возвращает результат FPlatformMisc::GetLocalCurrencyCode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3081–3084

```
3083 Возвращает FPlatformMisc::GetLocalCurrencyCode()
```

<a id="sym-1330867"></a>

## UKismetSystemLibrary::GetLocalCurrencySymbol

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3086 · function

```
FString UKismetSystemLibrary::GetLocalCurrencySymbol()
```

Возвращает результат FPlatformMisc::GetLocalCurrencySymbol без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3086–3089

```
3088 Возвращает FPlatformMisc::GetLocalCurrencySymbol()
```

<a id="sym-1330868"></a>

## FLoadAssetActionBase::OnLoaded

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3103 · prototype

```
void FLoadAssetActionBase::OnLoaded()
```

Явное объявление · строки 3103–3103

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1330869"></a>

## FLoadAssetActionBase::FLoadAssetActionBase

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3105 · function

```
FLoadAssetActionBase::FLoadAssetActionBase(const FSoftObjectPath & InSoftObjectPath,const FLatentActionInfo & InLatentInfo)
```

AST · строки 3105–3112

```
3106 Инициализирует — : SoftObjectPath(InSoftObjectPath) , ExecutionFunction(InLatentInfo.ExecutionFunction) , OutputLink(InLatentInfo.Linkage) , CallbackTarget(InLatentInfo.CallbackTarget)
3111 Записывает в Handle значение StreamableManager.RequestAsyncLoad(SoftObjectPath)
```

<a id="sym-1330870"></a>

## FLoadAssetActionBase::~FLoadAssetActionBase

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3114 · function

```
FLoadAssetActionBase::~FLoadAssetActionBase()
```

AST · строки 3114–3120

```
3116 Если (Handle.IsValid())
3118   Вызывает Handle->ReleaseHandle()
```

<a id="sym-1330871"></a>

## FLoadAssetActionBase::UpdateOperation

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3122 · function

```
void FLoadAssetActionBase::UpdateOperation(FLatentResponse & Response)
```

AST · строки 3122–3130

```
3124 Объявляет — const bool bLoaded = !Handle.IsValid() || Handle->HasLoadCompleted() || Handle->WasCanceled();
3125 Если (bLoaded)
3127   Вызывает OnLoaded()
3129 Вызывает Response.FinishAndTriggerIf(bLoaded, ExecutionFunction, OutputLink, CallbackTarget)
```

<a id="sym-1330872"></a>

## FLoadAssetActionBase::GetDescription

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3133 · function

```
FString FLoadAssetActionBase::GetDescription() const
```

AST · строки 3133–3136

```
3135 Возвращает FString::Printf(TEXT("Load Asset Action Base: %s"), *SoftObjectPath.ToString())
```

<a id="sym-1330873"></a>

## UKismetSystemLibrary::LoadAsset

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3140 · function

```
void UKismetSystemLibrary::LoadAsset(const UObject * WorldContextObject,TSoftObjectPtr<UObject> Asset,UKismetSystemLibrary::FOnAssetLoaded OnLoaded,FLatentActionInfo LatentInfo)
```

AST · строки 3140–3167

```
3142 Операция — struct FLoadAssetAction : public FLoadAssetActionBase { public: UKismetSystemLibrary::FOnAssetLoaded OnLoadedCallback; FLoadAssetAction(const FSoftObjectPath& InSoftObjectPath, UKismetSystemLibrary::FOnAssetLoaded InOnLoadedCallback, const FLatentActionInfo& InLatentInfo) : FLoadAssetActionBase(InSoftObjectPath, InLatentInfo) , OnLoadedCallback(InOnLoadedCallback) {} virtual void OnLoaded() override { UObject* LoadedObject = SoftObjectPath.ResolveObject(); OnLoadedCallback.ExecuteIfBound(LoadedObject); } }
3159 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
3161   Объявляет — FLatentActionManager& LatentManager = World->GetLatentActionManager();
3164   Объявляет — FLoadAssetAction* NewAction = new FLoadAssetAction(Asset.ToSoftObjectPath(), OnLoaded, LatentInfo);
3165   Вызывает LatentManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, NewAction)
```

<a id="sym-1330874"></a>

## UKismetSystemLibrary::LoadAsset::FLoadAssetAction::FLoadAssetAction

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3147 · function

```
UKismetSystemLibrary::LoadAsset::FLoadAssetAction::FLoadAssetAction(const FSoftObjectPath & InSoftObjectPath,UKismetSystemLibrary::FOnAssetLoaded InOnLoadedCallback,const FLatentActionInfo & InLatentInfo)
```

AST · строки 3147–3150

```
3148 Инициализирует — : FLoadAssetActionBase(InSoftObjectPath, InLatentInfo) , OnLoadedCallback(InOnLoadedCallback)
3150 Пустое тело функции.
```

<a id="sym-1330875"></a>

## UKismetSystemLibrary::LoadAsset::FLoadAssetAction::OnLoaded

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3152 · function

```
void UKismetSystemLibrary::LoadAsset::FLoadAssetAction::OnLoaded()
```

AST · строки 3152–3156

```
3154 Объявляет — UObject* LoadedObject = SoftObjectPath.ResolveObject();
3155 Вызывает OnLoadedCallback.ExecuteIfBound(LoadedObject)
```

<a id="sym-1330876"></a>

## UKismetSystemLibrary::LoadAssetClass

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3169 · function

```
void UKismetSystemLibrary::LoadAssetClass(const UObject * WorldContextObject,TSoftClassPtr<UObject> AssetClass,UKismetSystemLibrary::FOnAssetClassLoaded OnLoaded,FLatentActionInfo LatentInfo)
```

AST · строки 3169–3196

```
3171 Операция — struct FLoadAssetClassAction : public FLoadAssetActionBase { public: UKismetSystemLibrary::FOnAssetClassLoaded OnLoadedCallback; FLoadAssetClassAction(const FSoftObjectPath& InSoftObjectPath, UKismetSystemLibrary::FOnAssetClassLoaded InOnLoadedCallback, const FLatentActionInfo& InLatentInfo) : FLoadAssetActionBase(InSoftObjectPath, InLatentInfo) , OnLoadedCallback(InOnLoadedCallback) {} virtual void OnLoaded() override { UClass* LoadedObject = Cast<UClass>(SoftObjectPath.ResolveObject()); OnLoadedCallback.ExecuteIfBound(LoadedObject); } }
3188 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
3190   Объявляет — FLatentActionManager& LatentManager = World->GetLatentActionManager();
3193   Объявляет — FLoadAssetClassAction* NewAction = new FLoadAssetClassAction(AssetClass.ToSoftObjectPath(), OnLoaded, LatentInfo);
3194   Вызывает LatentManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, NewAction)
```

<a id="sym-1330877"></a>

## UKismetSystemLibrary::LoadAssetClass::FLoadAssetClassAction::FLoadAssetClassAction

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3176 · function

```
UKismetSystemLibrary::LoadAssetClass::FLoadAssetClassAction::FLoadAssetClassAction(const FSoftObjectPath & InSoftObjectPath,UKismetSystemLibrary::FOnAssetClassLoaded InOnLoadedCallback,const FLatentActionInfo & InLatentInfo)
```

AST · строки 3176–3179

```
3177 Инициализирует — : FLoadAssetActionBase(InSoftObjectPath, InLatentInfo) , OnLoadedCallback(InOnLoadedCallback)
3179 Пустое тело функции.
```

<a id="sym-1330878"></a>

## UKismetSystemLibrary::LoadAssetClass::FLoadAssetClassAction::OnLoaded

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3181 · function

```
void UKismetSystemLibrary::LoadAssetClass::FLoadAssetClassAction::OnLoaded()
```

AST · строки 3181–3185

```
3183 Объявляет — UClass* LoadedObject = Cast<UClass>(SoftObjectPath.ResolveObject());
3184 Вызывает OnLoadedCallback.ExecuteIfBound(LoadedObject)
```

<a id="sym-1330879"></a>

## UKismetSystemLibrary::LoadAssets

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3198 · function

```
void UKismetSystemLibrary::LoadAssets(const UObject * WorldContextObject,TArray<TSoftObjectPtr<UObject>> Assets,FOnAssetsLoaded OnLoaded,FLatentActionInfo LatentInfo)
```

AST · строки 3198–3288

```
3200 Операция — struct FLoadAssetsAction : public FPendingLatentAction { public: TArray<FSoftObjectPath> SoftObjectPaths; FStreamableManager StreamableManager; TSharedPtr<FStreamableHandle> Handle; FName ExecutionFunction; int32 OutputLink; FWeakObjectPtr CallbackTarget; UKismetSystemLibrary::FOnAssetsLoaded OnLoadedCallback; FLoadAssetsAction(const TArray<FSoftObjectPath>& InSoftObjectPaths, UKismetSystemLibrary::FOnAssetsLoaded InOnLoadedCallback, const FLatentActionInfo& InLatentInfo) : SoftObjectPaths(InSoftObjectPaths) , ExecutionFunction(InLatentInfo.ExecutionFunction) , OutputLink(InLatentInfo.Linkage) , CallbackTarget(InLatentInfo.CallbackTarget) , OnLoadedCallback(InOnLoadedCallback) { Handle = StreamableManager.RequestAsyncLoad(SoftObjectPaths); } virtual ~FLoadAssetsAction() { if (Handle.IsValid()) { Handle->ReleaseHandle(); } } virtual void UpdateOperation(FLatentResponse& Response) override { const bool bLoaded = !Handle.IsValid() || Handle->HasLoadCompleted() || Handle->WasCanceled(); if (bLoaded) { OnLoaded(); } Response.FinishAndTriggerIf(bLoaded, ExecutionFunction, OutputLink, CallbackTarget); } #if WITH_EDITOR virtual FString GetDescription() const override { FString AggregatedSoftObjectPaths; for (auto Path = SoftObjectPaths.CreateConstIterator(); Path; ++Path) { AggregatedSoftObjectPaths.Append(Path->ToString()); if (*Path != SoftObjectPaths.Last()) { AggregatedSoftObjectPaths.Append("\n"); } } return FString::Printf(TEXT("Load Assets Action: %s"), *AggregatedSoftObjectPaths); } #endif void OnLoaded() { TArray<UObject*> LoadedObjects; for (FSoftObjectPath& Path : SoftObjectPaths) { LoadedObjects.Add(Path.ResolveObject()); } OnLoadedCallback.ExecuteIfBound(LoadedObjects); } }
3273 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
3275   Объявляет — FLatentActionManager& LatentManager = World->GetLatentActionManager();
3277   Объявляет — TArray<FSoftObjectPath> SoftObjectPathsToLoad;
3279   Перебор — for (TSoftObjectPtr<UObject> SoftObjectPtr : Assets)
3281     Вызывает SoftObjectPathsToLoad.Add(SoftObjectPtr.ToSoftObjectPath())
3285   Объявляет — FLoadAssetsAction* NewAction = new FLoadAssetsAction(SoftObjectPathsToLoad, OnLoaded, LatentInfo);
3286   Вызывает LatentManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, NewAction)
```

<a id="sym-1330880"></a>

## UKismetSystemLibrary::LoadAssets::FLoadAssetsAction::FLoadAssetsAction

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3212 · function

```
UKismetSystemLibrary::LoadAssets::FLoadAssetsAction::FLoadAssetsAction(const TArray<FSoftObjectPath> & InSoftObjectPaths,UKismetSystemLibrary::FOnAssetsLoaded InOnLoadedCallback,const FLatentActionInfo & InLatentInfo)
```

AST · строки 3212–3221

```
3213 Инициализирует — : SoftObjectPaths(InSoftObjectPaths) , ExecutionFunction(InLatentInfo.ExecutionFunction) , OutputLink(InLatentInfo.Linkage) , CallbackTarget(InLatentInfo.CallbackTarget) , OnLoadedCallback(InOnLoadedCallback)
3220 Записывает в Handle значение StreamableManager.RequestAsyncLoad(SoftObjectPaths)
```

<a id="sym-1330881"></a>

## UKismetSystemLibrary::LoadAssets::FLoadAssetsAction::~FLoadAssetsAction

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3223 · function

```
UKismetSystemLibrary::LoadAssets::FLoadAssetsAction::~FLoadAssetsAction()
```

AST · строки 3223–3229

```
3225 Если (Handle.IsValid())
3227   Вызывает Handle->ReleaseHandle()
```

<a id="sym-1330882"></a>

## UKismetSystemLibrary::LoadAssets::FLoadAssetsAction::UpdateOperation

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3231 · function

```
void UKismetSystemLibrary::LoadAssets::FLoadAssetsAction::UpdateOperation(FLatentResponse & Response)
```

AST · строки 3231–3239

```
3233 Объявляет — const bool bLoaded = !Handle.IsValid() || Handle->HasLoadCompleted() || Handle->WasCanceled();
3234 Если (bLoaded)
3236   Вызывает OnLoaded()
3238 Вызывает Response.FinishAndTriggerIf(bLoaded, ExecutionFunction, OutputLink, CallbackTarget)
```

<a id="sym-1330883"></a>

## UKismetSystemLibrary::LoadAssets::FLoadAssetsAction::GetDescription

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3242 · function

```
FString UKismetSystemLibrary::LoadAssets::FLoadAssetsAction::GetDescription() const
```

AST · строки 3242–3257

```
3244 Объявляет — FString AggregatedSoftObjectPaths;
3246 Цикл — for (auto Path = SoftObjectPaths.CreateConstIterator(); Path; ++Path)
3248   Вызывает AggregatedSoftObjectPaths.Append(Path->ToString())
3250   Если (*Path != SoftObjectPaths.Last())
3252     Вызывает AggregatedSoftObjectPaths.Append("\n")
3256 Возвращает FString::Printf(TEXT("Load Assets Action: %s"), *AggregatedSoftObjectPaths)
```

<a id="sym-1330884"></a>

## UKismetSystemLibrary::LoadAssets::FLoadAssetsAction::OnLoaded

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3260 · function

```
void UKismetSystemLibrary::LoadAssets::FLoadAssetsAction::OnLoaded()
```

AST · строки 3260–3270

```
3262 Объявляет — TArray<UObject*> LoadedObjects;
3264 Перебор — for (FSoftObjectPath& Path : SoftObjectPaths)
3266   Вызывает LoadedObjects.Add(Path.ResolveObject())
3269 Вызывает OnLoadedCallback.ExecuteIfBound(LoadedObjects)
```

<a id="sym-1330885"></a>

## UKismetSystemLibrary::RegisterForRemoteNotifications

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3290 · function

```
void UKismetSystemLibrary::RegisterForRemoteNotifications()
```

Передаёт управление FPlatformMisc::RegisterForRemoteNotifications без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3290–3293

```
3292 Вызывает FPlatformMisc::RegisterForRemoteNotifications()
```

<a id="sym-1330886"></a>

## UKismetSystemLibrary::UnregisterForRemoteNotifications

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3295 · function

```
void UKismetSystemLibrary::UnregisterForRemoteNotifications()
```

Передаёт управление FPlatformMisc::UnregisterForRemoteNotifications без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 3295–3298

```
3297 Вызывает FPlatformMisc::UnregisterForRemoteNotifications()
```

<a id="sym-1330887"></a>

## UKismetSystemLibrary::SetUserActivity

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3300 · function

```
void UKismetSystemLibrary::SetUserActivity(const FUserActivity & UserActivity)
```

Передаёт управление FUserActivityTracking::SetActivity с аргументами UserActivity. Сам вызов записан как отдельная инструкция.

AST · строки 3300–3303

```
3302 Вызывает FUserActivityTracking::SetActivity(UserActivity)
```

<a id="sym-1330888"></a>

## UKismetSystemLibrary::GetCommandLine

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3305 · function

```
FString UKismetSystemLibrary::GetCommandLine()
```

AST · строки 3305–3308

```
3307 Возвращает FString(FCommandLine::Get())
```

<a id="sym-1330889"></a>

## UKismetSystemLibrary::ParseCommandLine

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3310 · function

```
void UKismetSystemLibrary::ParseCommandLine(const FString & InCmdLine,TArray<FString> & OutTokens,TArray<FString> & OutSwitches,TMap<FString,FString> & OutParams)
```

Передаёт управление UCommandlet::ParseCommandLine с аргументами *InCmdLine, OutTokens, OutSwitches, OutParams. Сам вызов записан как отдельная инструкция.

AST · строки 3310–3313

```
3312 Вызывает UCommandlet::ParseCommandLine(*InCmdLine, OutTokens, OutSwitches, OutParams)
```

<a id="sym-1330890"></a>

## UKismetSystemLibrary::ParseParam

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3315 · function

```
bool UKismetSystemLibrary::ParseParam(const FString & InString,const FString & InParam)
```

Возвращает результат FParse::Param с аргументами *InString, *InParam. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3315–3318

```
3317 Возвращает FParse::Param(*InString, *InParam)
```

<a id="sym-1330891"></a>

## UKismetSystemLibrary::ParseParamValue

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3321 · function

```
bool UKismetSystemLibrary::ParseParamValue(const FString & InString,const FString & InParam,FString & OutValue)
```

Возвращает результат FParse::Value с аргументами *InString, *InParam, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3321–3324

```
3323 Возвращает FParse::Value(*InString, *InParam, OutValue)
```

<a id="sym-1330892"></a>

## UKismetSystemLibrary::IsUnattended

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3326 · function

```
bool UKismetSystemLibrary::IsUnattended()
```

Возвращает результат FApp::IsUnattended без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3326–3329

```
3328 Возвращает FApp::IsUnattended()
```

<a id="sym-1330893"></a>

## UKismetSystemLibrary::GetEditorProperty

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3333 · function

```
bool UKismetSystemLibrary::GetEditorProperty(UObject * Object,const FName PropertyName,int32 & PropertyValue)
```

AST · строки 3333–3338

```
3336 Вызывает check(0)
3337 Возвращает false
```

<a id="sym-1330894"></a>

## UKismetSystemLibrary::Generic_GetEditorProperty

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3340 · function

```
bool UKismetSystemLibrary::Generic_GetEditorProperty(const UObject * Object,const FName PropertyName,void * ValuePtr,const FProperty * ValueProp)
```

AST · строки 3340–3395

```
3342 Объявляет — const FProperty* ObjectProp = PropertyAccessUtil::FindPropertyByName(PropertyName, Object->GetClass());
3343 Объявляет — TOptional<EPropertyAccessResultFlags> SparseDataAccessResult;
3344 Если ((!ObjectProp || ObjectProp->HasAnyPropertyFlags(CPF_Deprecated)) && Object->HasAllFlags(RF_ClassDefaultObject))
3348   Объявляет — const UStruct* SparseDataStruct = Object->GetClass()->GetSparseClassDataStruct();
3349   Если (SparseDataStruct)
3351     Объявляет — const FProperty* SparseProp = PropertyAccessUtil::FindPropertyByName(PropertyName, SparseDataStruct);
3352     Если (SparseProp)
3354       Объявляет — void* SparseDest = Object->GetClass()->GetOrCreateSparseClassData();
3356       Записывает в SparseDataAccessResult значение PropertyAccessUtil::GetPropertyValue_InContainer( SparseProp, SparseDest, ValueProp, ValuePtr, INDEX_NONE)
3366 Если (!ObjectProp && !SparseDataAccessResult.IsSet())
3368   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Property '%s' on '%s' (%s) was missing"), *PropertyName.ToString(), *Object->GetPathName(), *Object->GetClass()->GetName()), ELogVerbosity::Warning, UE::Blueprint::Private::PropertyGetFailedWarning)
3369   Возвращает false
3372 Объявляет — const EPropertyAccessResultFlags AccessResult = SparseDataAccessResult.IsSet() ? SparseDataAccessResult.GetValue() : PropertyAccessUtil::GetPropertyValue_Object(ObjectProp, Object, ValueProp, ValuePtr, INDEX_NONE);
3376 Если (EnumHasAnyFlags(AccessResult, EPropertyAccessResultFlags::PermissionDenied))
3378   Если (EnumHasAnyFlags(AccessResult, EPropertyAccessResultFlags::AccessProtected))
3380     Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Property '%s' on '%s' (%s) is protected and cannot be read"), *ObjectProp->GetName(), *Object->GetPathName(), *Object->GetClass()->GetName()), ELogVerbosity::Warning, UE::Blueprint::Private::PropertyGetFailedWarning)
3381     Возвращает false
3384   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Property '%s' on '%s' (%s) cannot be read"), *ObjectProp->GetName(), *Object->GetPathName(), *Object->GetClass()->GetName()), ELogVerbosity::Warning, UE::Blueprint::Private::PropertyGetFailedWarning)
3385   Возвращает false
3388 Если (EnumHasAnyFlags(AccessResult, EPropertyAccessResultFlags::ConversionFailed))
3390   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Property '%s' (%s) on '%s' (%s) tried to get to a property value of the incorrect type (%s)"), *ObjectProp->GetName(), *ObjectProp->GetClass()->GetName(), *Object->GetPathName(), *Object->GetClass()->GetName(), *ValueProp->GetClass()->GetName()), ELogVerbosity::Warning, UE::Blueprint::Private::PropertyGetFailedWarning)
3391   Возвращает false
3394 Возвращает true
```

<a id="sym-1330895"></a>

## DEFINE_FUNCTION

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3397 · function

```
DEFINE_FUNCTION(UKismetSystemLibrary::execGetEditorProperty)
```

AST · строки 3397–3436

```
3399 Вызывает P_GET_OBJECT(UObject, Object)
3400 Вызывает P_GET_PROPERTY(FNameProperty, PropertyName)
3402 Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
3403 Объявляет — const FProperty* ValueProp = Stack.MostRecentProperty;
3404 Объявляет — void* ValuePtr = Stack.MostRecentPropertyAddress;
3406 Операция — P_FINISH
3408 Если (!ValueProp || !ValuePtr)
3410   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("GetEditorProperty_MissingOutputProperty", "Failed to resolve the output parameter for GetEditorProperty.") );
3414   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
3417 Если (!Object)
3419   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("GetEditorProperty_AccessNone", "Accessed None attempting to call GetEditorProperty.") );
3423   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
3426 Объявляет — bool bResult = false;
3428 Если (Object)
3430   Операция — P_NATIVE_BEGIN
3431   Записывает в bResult значение Generic_GetEditorProperty(Object, PropertyName, ValuePtr, ValueProp)
3432   Операция — P_NATIVE_END
3435 Записывает в *(bool*)RESULT_PARAM значение bResult
```

<a id="sym-1330896"></a>

## UKismetSystemLibrary::SetEditorProperty

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3438 · function

```
bool UKismetSystemLibrary::SetEditorProperty(UObject * Object,const FName PropertyName,const int32 & PropertyValue,const EPropertyAccessChangeNotifyMode ChangeNotifyMode)
```

AST · строки 3438–3443

```
3441 Вызывает check(0)
3442 Возвращает false
```

<a id="sym-1330897"></a>

## UKismetSystemLibrary::Generic_SetEditorProperty

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3445 · function

```
bool UKismetSystemLibrary::Generic_SetEditorProperty(UObject * Object,const FName PropertyName,const void * ValuePtr,const FProperty * ValueProp,const EPropertyAccessChangeNotifyMode ChangeNotifyMode)
```

AST · строки 3445–3546

```
3447 Объявляет — TOptional<EPropertyAccessResultFlags> SparseDataAccessResult;
3448 Объявляет — const FProperty* ObjectProp = PropertyAccessUtil::FindPropertyByName(PropertyName, Object->GetClass());
3449 Если ((!ObjectProp || ObjectProp->HasAnyPropertyFlags(CPF_Deprecated)) && Object->HasAllFlags(RF_ClassDefaultObject))
3453   Объявляет — const UStruct* SparseDataStruct = Object->GetClass()->GetSparseClassDataStruct();
3454   Если (SparseDataStruct)
3456     Объявляет — const FProperty* SparseProp = PropertyAccessUtil::FindPropertyByName(PropertyName, SparseDataStruct);
3457     Если (SparseProp)
3459       Объявляет — void* SparseDest = Object->GetClass()->GetOrCreateSparseClassData();
3464       Объявляет — TArray<void*> ArchetypeInstances;
3465       Объявляет — const bool bObjectIsTemplate = PropertyAccessUtil::IsObjectTemplate(Object);
3466       Если (bObjectIsTemplate)
3468         Вызывает PropertyAccessUtil::GetArchetypeInstancesInheritingPropertyValue_AsContainerData(SparseProp, Object, ArchetypeInstances)
3471       Записывает в SparseDataAccessResult значение PropertyAccessUtil::SetPropertyValue_InContainer( SparseProp, SparseDest, ArchetypeInstances, ValueProp, ValuePtr, INDEX_NONE, PropertyAccessUtil::EditorReadOnlyFlags, bObjectIsTemplate, [SparseProp, Object, ChangeNotifyMode]() { return PropertyAccessUtil::BuildBasicChangeNotify(SparseProp, Object, ChangeNotifyMode, EPropertyChangeType::ValueSet); })
3484       Если (*SparseDataAccessResult == EPropertyAccessResultFlags::Success)
3486         Если (UBlueprintGeneratedClass* AsBPGC = Cast<UBlueprintGeneratedClass>(Object->GetClass()))
3488           Записывает в AsBPGC->bIsSparseClassDataSerializable значение true
3490         Иначе
3492           Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Property '%s' on '%s' (%s) is in sparse class data but not owned by a BlueprintGeneratedClass and may not be saved"), *ObjectProp->GetName(), *Object->GetPathName(), *Object->GetClass()->GetName()), ELogVerbosity::Warning, UE::Blueprint::Private::PropertySetFailedWarning)
3499 Если (!ObjectProp && !SparseDataAccessResult.IsSet())
3501   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Property '%s' on '%s' (%s) was missing"), *PropertyName.ToString(), *Object->GetPathName(), *Object->GetClass()->GetName()), ELogVerbosity::Warning, UE::Blueprint::Private::PropertySetFailedWarning)
3502   Возвращает false
3505 Объявляет — const EPropertyAccessResultFlags AccessResult = SparseDataAccessResult.IsSet() ? SparseDataAccessResult.GetValue() : PropertyAccessUtil::SetPropertyValue_Object(ObjectProp, Object, ValueProp, ValuePtr, INDEX_NONE, PropertyAccessUtil::EditorReadOnlyFlags, ChangeNotifyMode);
3509 Если (EnumHasAnyFlags(AccessResult, EPropertyAccessResultFlags::PermissionDenied))
3511   Если (EnumHasAnyFlags(AccessResult, EPropertyAccessResultFlags::AccessProtected))
3513     Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Property '%s' on '%s' (%s) is protected and cannot be set"), *ObjectProp->GetName(), *Object->GetPathName(), *Object->GetClass()->GetName()), ELogVerbosity::Warning, UE::Blueprint::Private::PropertySetFailedWarning)
3514     Возвращает false
3517   Если (EnumHasAnyFlags(AccessResult, EPropertyAccessResultFlags::CannotEditTemplate))
3519     Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Property '%s' on '%s' (%s) cannot be edited on templates"), *ObjectProp->GetName(), *Object->GetPathName(), *Object->GetClass()->GetName()), ELogVerbosity::Warning, UE::Blueprint::Private::PropertySetFailedWarning)
3520     Возвращает false
3523   Если (EnumHasAnyFlags(AccessResult, EPropertyAccessResultFlags::CannotEditInstance))
3525     Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Property '%s' on '%s' (%s) cannot be edited on instances"), *ObjectProp->GetName(), *Object->GetPathName(), *Object->GetClass()->GetName()), ELogVerbosity::Warning, UE::Blueprint::Private::PropertySetFailedWarning)
3526     Возвращает false
3529   Если (EnumHasAnyFlags(AccessResult, EPropertyAccessResultFlags::ReadOnly))
3531     Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Property '%s' on '%s' (%s) is read-only and cannot be set"), *ObjectProp->GetName(), *Object->GetPathName(), *Object->GetClass()->GetName()), ELogVerbosity::Warning, UE::Blueprint::Private::PropertySetFailedWarning)
3532     Возвращает false
3535   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Property '%s' on '%s' (%s) cannot be set"), *ObjectProp->GetName(), *Object->GetPathName(), *Object->GetClass()->GetName()), ELogVerbosity::Warning, UE::Blueprint::Private::PropertySetFailedWarning)
3536   Возвращает false
3539 Если (EnumHasAnyFlags(AccessResult, EPropertyAccessResultFlags::ConversionFailed))
3541   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Property '%s' (%s) on '%s' (%s) tried to set from a property value of the incorrect type (%s)"), *ObjectProp->GetName(), *ObjectProp->GetClass()->GetName(), *Object->GetPathName(), *Object->GetClass()->GetName(), *ValueProp->GetClass()->GetName()), ELogVerbosity::Warning, UE::Blueprint::Private::PropertySetFailedWarning)
3542   Возвращает false
3545 Возвращает true
```

<a id="sym-1330898"></a>

## UKismetSystemLibrary::Generic_SetEditorProperty::__anon725ad7bf0102

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3481 · function

```
UKismetSystemLibrary::Generic_SetEditorProperty::__anon725ad7bf0102()
```

Лямбда AST · строки 3481–3483

```
3480 Захват лямбды — [SparseProp, Object, ChangeNotifyMode]
3482 Возвращает PropertyAccessUtil::BuildBasicChangeNotify(SparseProp, Object, ChangeNotifyMode, EPropertyChangeType::ValueSet)
```

<a id="sym-1330899"></a>

## DEFINE_FUNCTION

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3548 · function

```
DEFINE_FUNCTION(UKismetSystemLibrary::execSetEditorProperty)
```

AST · строки 3548–3589

```
3550 Вызывает P_GET_OBJECT(UObject, Object)
3551 Вызывает P_GET_PROPERTY(FNameProperty, PropertyName)
3553 Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
3554 Объявляет — const FProperty* ValueProp = Stack.MostRecentProperty;
3555 Объявляет — const void* ValuePtr = Stack.MostRecentPropertyAddress;
3557 Вызывает P_GET_ENUM(EPropertyAccessChangeNotifyMode, ChangeNotifyMode)
3559 Операция — P_FINISH
3561 Если (!ValueProp || !ValuePtr)
3563   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("SetEditorProperty_MissingOutputProperty", "Failed to resolve the output parameter for SetEditorProperty.") );
3567   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
3570 Если (!Object)
3572   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, LOCTEXT("SetEditorProperty_AccessNone", "Accessed None attempting to call SetEditorProperty.") );
3576   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
3579 Объявляет — bool bResult = false;
3581 Если (Object)
3583   Операция — P_NATIVE_BEGIN
3584   Записывает в bResult значение Generic_SetEditorProperty(Object, PropertyName, ValuePtr, ValueProp, ChangeNotifyMode)
3585   Операция — P_NATIVE_END
3588 Записывает в *(bool*)RESULT_PARAM значение bResult
```

<a id="sym-1330900"></a>

## UE::Blueprint::Private::FindArchetypeValue

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3593 · function

```
void UE::Blueprint::Private::FindArchetypeValue(UObject * Object,const FName PropertyName,const FProperty * & OutArchetypeProperty,const void * & OutArchetypeValuePtr,bool & OutIsSparseData)
```

AST · строки 3593–3627

```
3595 Записывает в OutArchetypeProperty значение nullptr
3596 Записывает в OutArchetypeValuePtr значение nullptr
3597 Записывает в OutIsSparseData значение false
3599 Объявляет — const FProperty* ObjectProp = PropertyAccessUtil::FindPropertyByName(PropertyName, Object->GetClass());
3600 Если ((!ObjectProp || ObjectProp->HasAnyPropertyFlags(CPF_Deprecated)) && Object->HasAllFlags(RF_ClassDefaultObject))
3604   Если (const UScriptStruct* SparseDataStruct = Object->GetClass()->GetSparseClassDataStruct())
3606     Если (const FProperty* SparseProp = PropertyAccessUtil::FindPropertyByName(PropertyName, SparseDataStruct))
3608       Если (UScriptStruct* SparseDataArchetypeStruct = Object->GetClass()->GetSparseClassDataArchetypeStruct())
3610         Записывает в OutIsSparseData значение true
3611         Записывает в OutArchetypeProperty значение SparseProp
3612         Записывает в OutArchetypeValuePtr значение SparseProp->ContainerPtrToValuePtrForDefaults<const void>(SparseDataArchetypeStruct, Object->GetClass()->GetArchetypeForSparseClassData())
3614       Завершает вызов без значения
3619 Если (ObjectProp)
3621   Если (const UObject* ObjectArchetype = Object->GetArchetype())
3623     Записывает в OutArchetypeProperty значение ObjectProp
3624     Записывает в OutArchetypeValuePtr значение ObjectProp->ContainerPtrToValuePtrForDefaults<const void>(ObjectArchetype->GetClass(), ObjectArchetype)
```

<a id="sym-1330901"></a>

## UKismetSystemLibrary::ResetEditorProperty

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3630 · function

```
bool UKismetSystemLibrary::ResetEditorProperty(UObject * Object,const FName PropertyName,const EPropertyAccessChangeNotifyMode ChangeNotifyMode)
```

AST · строки 3630–3649

```
3632 Если (!Object)
3634   Вызывает LogRuntimeError(NSLOCTEXT("KismetSystemLibrary", "ResetEditorProperty_AccessNone", "Accessed None attempting to call ResetEditorProperty."))
3635   Возвращает false
3638 Объявляет — const FProperty* ArchetypeProperty = nullptr;
3639 Объявляет — const void* ArchetypeValuePtr = nullptr;
3640 Объявляет — bool bIsSparseData = false;
3641 Вызывает UE::Blueprint::Private::FindArchetypeValue(Object, PropertyName, ArchetypeProperty, ArchetypeValuePtr, bIsSparseData)
3642 Если (!ArchetypeValuePtr)
3644   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Property '%s' on '%s' (%s) had no archetype value to reset to"), *PropertyName.ToString(), *Object->GetPathName(), *Object->GetClass()->GetName()), ELogVerbosity::Warning, UE::Blueprint::Private::PropertySetFailedWarning)
3645   Возвращает false
3648 Возвращает Generic_SetEditorProperty(Object, PropertyName, ArchetypeValuePtr, ArchetypeProperty, ChangeNotifyMode)
```

<a id="sym-1330902"></a>

## UKismetSystemLibrary::IsEditorPropertyOverridden

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3651 · function

```
EEditorPropertyValueState UKismetSystemLibrary::IsEditorPropertyOverridden(UObject * Object,const FName PropertyName)
```

AST · строки 3651–3710

```
3653 Если (!Object)
3655   Вызывает LogRuntimeError(NSLOCTEXT("KismetSystemLibrary", "IsEditorPropertyOverridden_AccessNone", "Accessed None attempting to call IsEditorPropertyOverridden."))
3656   Возвращает EEditorPropertyValueState::NotFound
3659 Объявляет — const FProperty* ArchetypeProperty = nullptr;
3660 Объявляет — const void* ArchetypeValuePtr = nullptr;
3661 Объявляет — bool bIsSparseData = false;
3662 Вызывает UE::Blueprint::Private::FindArchetypeValue(Object, PropertyName, ArchetypeProperty, ArchetypeValuePtr, bIsSparseData)
3663 Если (!ArchetypeValuePtr)
3665   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Property '%s' on '%s' (%s) had no archetype value to query against"), *PropertyName.ToString(), *Object->GetPathName(), *Object->GetClass()->GetName()), ELogVerbosity::Warning, UE::Blueprint::Private::PropertyGetFailedWarning)
3666   Возвращает EEditorPropertyValueState::NotFound
3669 Если (EPropertyAccessResultFlags AccessResult = PropertyAccessUtil::CanGetPropertyValue(ArchetypeProperty); EnumHasAnyFlags(AccessResult, EPropertyAccessResultFlags::PermissionDenied))
3672   Если (EnumHasAnyFlags(AccessResult, EPropertyAccessResultFlags::AccessProtected))
3674     Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Property '%s' on '%s' (%s) is protected and cannot be read"), *PropertyName.ToString(), *Object->GetPathName(), *Object->GetClass()->GetName()), ELogVerbosity::Warning, UE::Blueprint::Private::PropertyGetFailedWarning)
3675     Возвращает EEditorPropertyValueState::AccessDenied
3678   Вызывает FFrame::KismetExecutionMessage(*FString::Printf(TEXT("Property '%s' on '%s' (%s) cannot be read"), *PropertyName.ToString(), *Object->GetPathName(), *Object->GetClass()->GetName()), ELogVerbosity::Warning, UE::Blueprint::Private::PropertyGetFailedWarning)
3679   Возвращает EEditorPropertyValueState::AccessDenied
3682 Объявляет — auto GetPropertyValueForDiff = [Object, ArchetypeProperty](const void* PropertyValuePtr) -> FString { uint32 PortFlags = PPF_ForDiff; if (!Object->IsTemplate()) { PortFlags |= PPF_ForDiffInstanceOnly; } if (ArchetypeProperty->ContainsInstancedObjectProperty()) { PortFlags |= PPF_DeepComparison; } FString DefaultValue; ArchetypeProperty->ExportTextItem_Direct(DefaultValue, PropertyValuePtr, PropertyValuePtr, nullptr, PortFlags); return DefaultValue; };
3699 Объявляет — const void* ObjectValuePtr = bIsSparseData ? ArchetypeProperty->ContainerPtrToValuePtr<const void>(Object->GetClass()->GetOrCreateSparseClassData()) : ArchetypeProperty->ContainerPtrToValuePtr<const void>(Object);
3703 Объявляет — const FString ObjectValue = GetPropertyValueForDiff(ObjectValuePtr);
3704 Объявляет — const FString ArchetypeValue = GetPropertyValueForDiff(ArchetypeValuePtr);
3705 Объявляет — const bool bIsIdentical = ObjectValue.Equals(ArchetypeValue, ESearchCase::CaseSensitive);
3707 Возвращает bIsIdentical ? EEditorPropertyValueState::Default : EEditorPropertyValueState::Overridden
```

<a id="sym-1330903"></a>

## UKismetSystemLibrary::IsEditorPropertyOverridden::__anon725ad7bf0202

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3683 · function

```
FString UKismetSystemLibrary::IsEditorPropertyOverridden::__anon725ad7bf0202(const void* PropertyValuePtr)
```

Лямбда AST · строки 3683–3697

```
3682 Захват лямбды — [Object, ArchetypeProperty]
3684 Объявляет — uint32 PortFlags = PPF_ForDiff;
3685 Если (!Object->IsTemplate())
3687   Обновляет PortFlags операцией |= с PPF_ForDiffInstanceOnly
3689 Если (ArchetypeProperty->ContainsInstancedObjectProperty())
3691   Обновляет PortFlags операцией |= с PPF_DeepComparison
3694 Объявляет — FString DefaultValue;
3695 Вызывает ArchetypeProperty->ExportTextItem_Direct(DefaultValue, PropertyValuePtr, PropertyValuePtr, nullptr, PortFlags)
3696 Возвращает DefaultValue
```

<a id="sym-1330904"></a>

## UKismetSystemLibrary::BeginTransaction

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3714 · function

```
int32 UKismetSystemLibrary::BeginTransaction(const FString & Context,FText Description,UObject * PrimaryObject)
```

AST · строки 3714–3721

```
3716 Ветка препроцессора — #if WITH_EDITOR
3717   Возвращает GEngine->BeginTransaction(*Context, Description, PrimaryObject)
3718   Ветка препроцессора — #else
3719     Возвращает INDEX_NONE
```

<a id="sym-1330905"></a>

## UKismetSystemLibrary::EndTransaction

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3723 · function

```
int32 UKismetSystemLibrary::EndTransaction()
```

AST · строки 3723–3730

```
3725 Ветка препроцессора — #if WITH_EDITOR
3726   Возвращает GEngine->EndTransaction()
3727   Ветка препроцессора — #else
3728     Возвращает INDEX_NONE
```

<a id="sym-1330906"></a>

## UKismetSystemLibrary::CancelTransaction

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3732 · function

```
void UKismetSystemLibrary::CancelTransaction(const int32 Index)
```

AST · строки 3732–3740

```
3734 Ветка препроцессора — #if WITH_EDITOR
3735   Если (Index >= 0)
3737     Вызывает GEngine->CancelTransaction(Index)
```

<a id="sym-1330907"></a>

## UKismetSystemLibrary::TransactObject

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3742 · function

```
void UKismetSystemLibrary::TransactObject(UObject * Object)
```

AST · строки 3742–3750

```
3744 Ветка препроцессора — #if WITH_EDITOR
3745   Если (Object)
3747     Вызывает Object->Modify()
```

<a id="sym-1330908"></a>

## UKismetSystemLibrary::SnapshotObject

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3752 · function

```
void UKismetSystemLibrary::SnapshotObject(UObject * Object)
```

AST · строки 3752–3760

```
3754 Ветка препроцессора — #if WITH_EDITOR
3755   Если (Object)
3757     Вызывает SnapshotTransactionBuffer(Object)
```

<a id="sym-1330909"></a>

## UKismetSystemLibrary::GetObjectFromPrimaryAssetId

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3762 · function

```
UObject * UKismetSystemLibrary::GetObjectFromPrimaryAssetId(FPrimaryAssetId PrimaryAssetId)
```

AST · строки 3762–3772

```
3764 Вызывает check(UAssetManager::IsInitialized())
3765 Объявляет — UAssetManager& Manager = UAssetManager::Get();
3766 Объявляет — FPrimaryAssetTypeInfo Info;
3767 Если (Manager.GetPrimaryAssetTypeInfo(PrimaryAssetId.PrimaryAssetType, Info) && !Info.bHasBlueprintClasses)
3769   Возвращает Manager.GetPrimaryAssetObject(PrimaryAssetId)
3771 Возвращает nullptr
```

<a id="sym-1330910"></a>

## UKismetSystemLibrary::GetClassFromPrimaryAssetId

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3774 · function

```
TSubclassOf<UObject> UKismetSystemLibrary::GetClassFromPrimaryAssetId(FPrimaryAssetId PrimaryAssetId)
```

AST · строки 3774–3784

```
3776 Вызывает check(UAssetManager::IsInitialized())
3777 Объявляет — UAssetManager& Manager = UAssetManager::Get();
3778 Объявляет — FPrimaryAssetTypeInfo Info;
3779 Если (Manager.GetPrimaryAssetTypeInfo(PrimaryAssetId.PrimaryAssetType, Info) && Info.bHasBlueprintClasses)
3781   Возвращает Manager.GetPrimaryAssetObjectClass<UObject>(PrimaryAssetId)
3783 Возвращает nullptr
```

<a id="sym-1330911"></a>

## UKismetSystemLibrary::GetSoftObjectReferenceFromPrimaryAssetId

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3786 · function

```
TSoftObjectPtr<UObject> UKismetSystemLibrary::GetSoftObjectReferenceFromPrimaryAssetId(FPrimaryAssetId PrimaryAssetId)
```

AST · строки 3786–3796

```
3788 Вызывает check(UAssetManager::IsInitialized())
3789 Объявляет — UAssetManager& Manager = UAssetManager::Get();
3790 Объявляет — FPrimaryAssetTypeInfo Info;
3791 Если (Manager.GetPrimaryAssetTypeInfo(PrimaryAssetId.PrimaryAssetType, Info) && !Info.bHasBlueprintClasses)
3793   Возвращает TSoftObjectPtr<UObject>(Manager.GetPrimaryAssetPath(PrimaryAssetId))
3795 Возвращает nullptr
```

<a id="sym-1330912"></a>

## UKismetSystemLibrary::GetSoftClassReferenceFromPrimaryAssetId

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3798 · function

```
TSoftClassPtr<UObject> UKismetSystemLibrary::GetSoftClassReferenceFromPrimaryAssetId(FPrimaryAssetId PrimaryAssetId)
```

AST · строки 3798–3808

```
3800 Вызывает check(UAssetManager::IsInitialized())
3801 Объявляет — UAssetManager& Manager = UAssetManager::Get();
3802 Объявляет — FPrimaryAssetTypeInfo Info;
3803 Если (Manager.GetPrimaryAssetTypeInfo(PrimaryAssetId.PrimaryAssetType, Info) && Info.bHasBlueprintClasses)
3805   Возвращает TSoftClassPtr<UObject>(Manager.GetPrimaryAssetPath(PrimaryAssetId))
3807 Возвращает nullptr
```

<a id="sym-1330913"></a>

## UKismetSystemLibrary::GetPrimaryAssetIdFromObject

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3810 · function

```
FPrimaryAssetId UKismetSystemLibrary::GetPrimaryAssetIdFromObject(UObject * Object)
```

AST · строки 3810–3818

```
3812 Если (Object)
3814   Вызывает check(UAssetManager::IsInitialized())
3815   Возвращает UAssetManager::Get().GetPrimaryAssetIdForObject(Object)
3817 Возвращает FPrimaryAssetId()
```

<a id="sym-1330914"></a>

## UKismetSystemLibrary::GetPrimaryAssetIdFromClass

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3820 · function

```
FPrimaryAssetId UKismetSystemLibrary::GetPrimaryAssetIdFromClass(TSubclassOf<UObject> Class)
```

AST · строки 3820–3828

```
3822 Если (Class)
3824   Вызывает check(UAssetManager::IsInitialized())
3825   Возвращает UAssetManager::Get().GetPrimaryAssetIdForObject(*Class)
3827 Возвращает FPrimaryAssetId()
```

<a id="sym-1330915"></a>

## UKismetSystemLibrary::GetPrimaryAssetIdFromSoftObjectReference

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3830 · function

```
FPrimaryAssetId UKismetSystemLibrary::GetPrimaryAssetIdFromSoftObjectReference(TSoftObjectPtr<UObject> SoftObjectReference)
```

AST · строки 3830–3834

```
3832 Вызывает check(UAssetManager::IsInitialized())
3833 Возвращает UAssetManager::Get().GetPrimaryAssetIdForPath(SoftObjectReference.ToSoftObjectPath())
```

<a id="sym-1330916"></a>

## UKismetSystemLibrary::GetPrimaryAssetIdFromSoftClassReference

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3836 · function

```
FPrimaryAssetId UKismetSystemLibrary::GetPrimaryAssetIdFromSoftClassReference(TSoftClassPtr<UObject> SoftClassReference)
```

AST · строки 3836–3840

```
3838 Вызывает check(UAssetManager::IsInitialized())
3839 Возвращает UAssetManager::Get().GetPrimaryAssetIdForPath(SoftClassReference.ToSoftObjectPath())
```

<a id="sym-1330917"></a>

## UKismetSystemLibrary::GetPrimaryAssetIdList

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3842 · function

```
void UKismetSystemLibrary::GetPrimaryAssetIdList(FPrimaryAssetType PrimaryAssetType,TArray<FPrimaryAssetId> & OutPrimaryAssetIdList)
```

AST · строки 3842–3846

```
3844 Вызывает check(UAssetManager::IsInitialized())
3845 Вызывает UAssetManager::Get().GetPrimaryAssetIdList(PrimaryAssetType, OutPrimaryAssetIdList)
```

<a id="sym-1330918"></a>

## UKismetSystemLibrary::IsValidPrimaryAssetId

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3848 · function

```
bool UKismetSystemLibrary::IsValidPrimaryAssetId(FPrimaryAssetId PrimaryAssetId)
```

Возвращает результат PrimaryAssetId.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3848–3851

```
3850 Возвращает PrimaryAssetId.IsValid()
```

<a id="sym-1330919"></a>

## UKismetSystemLibrary::Conv_PrimaryAssetIdToString

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3853 · function

```
FString UKismetSystemLibrary::Conv_PrimaryAssetIdToString(FPrimaryAssetId PrimaryAssetId)
```

Возвращает результат PrimaryAssetId.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3853–3856

```
3855 Возвращает PrimaryAssetId.ToString()
```

<a id="sym-1330920"></a>

## UKismetSystemLibrary::EqualEqual_PrimaryAssetId

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3858 · function

```
bool UKismetSystemLibrary::EqualEqual_PrimaryAssetId(FPrimaryAssetId A,FPrimaryAssetId B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 3858–3861

```
3860 Возвращает A == B
```

<a id="sym-1330921"></a>

## UKismetSystemLibrary::NotEqual_PrimaryAssetId

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3863 · function

```
bool UKismetSystemLibrary::NotEqual_PrimaryAssetId(FPrimaryAssetId A,FPrimaryAssetId B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 3863–3866

```
3865 Возвращает A != B
```

<a id="sym-1330922"></a>

## UKismetSystemLibrary::IsValidPrimaryAssetType

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3868 · function

```
bool UKismetSystemLibrary::IsValidPrimaryAssetType(FPrimaryAssetType PrimaryAssetType)
```

Возвращает результат PrimaryAssetType.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3868–3871

```
3870 Возвращает PrimaryAssetType.IsValid()
```

<a id="sym-1330923"></a>

## UKismetSystemLibrary::Conv_PrimaryAssetTypeToString

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3873 · function

```
FString UKismetSystemLibrary::Conv_PrimaryAssetTypeToString(FPrimaryAssetType PrimaryAssetType)
```

Возвращает результат PrimaryAssetType.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3873–3876

```
3875 Возвращает PrimaryAssetType.ToString()
```

<a id="sym-1330924"></a>

## UKismetSystemLibrary::EqualEqual_PrimaryAssetType

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3878 · function

```
bool UKismetSystemLibrary::EqualEqual_PrimaryAssetType(FPrimaryAssetType A,FPrimaryAssetType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 3878–3881

```
3880 Возвращает A == B
```

<a id="sym-1330925"></a>

## UKismetSystemLibrary::NotEqual_PrimaryAssetType

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3883 · function

```
bool UKismetSystemLibrary::NotEqual_PrimaryAssetType(FPrimaryAssetType A,FPrimaryAssetType B)
```

Результат определяет оператор != для левого операнда A и правого операнда B.

AST · строки 3883–3886

```
3885 Возвращает A != B
```

<a id="sym-1330926"></a>

## UKismetSystemLibrary::UnloadPrimaryAsset

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3888 · function

```
void UKismetSystemLibrary::UnloadPrimaryAsset(FPrimaryAssetId PrimaryAssetId)
```

AST · строки 3888–3892

```
3890 Вызывает check(UAssetManager::IsInitialized())
3891 Вызывает UAssetManager::Get().UnloadPrimaryAsset(PrimaryAssetId)
```

<a id="sym-1330927"></a>

## UKismetSystemLibrary::UnloadPrimaryAssetList

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3894 · function

```
void UKismetSystemLibrary::UnloadPrimaryAssetList(const TArray<FPrimaryAssetId> & PrimaryAssetIdList)
```

AST · строки 3894–3898

```
3896 Вызывает check(UAssetManager::IsInitialized())
3897 Вызывает UAssetManager::Get().UnloadPrimaryAssets(PrimaryAssetIdList)
```

<a id="sym-1330928"></a>

## UKismetSystemLibrary::GetCurrentBundleState

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3900 · function

```
bool UKismetSystemLibrary::GetCurrentBundleState(FPrimaryAssetId PrimaryAssetId,bool bForceCurrentState,TArray<FName> & OutBundles)
```

AST · строки 3900–3904

```
3902 Вызывает check(UAssetManager::IsInitialized())
3903 Возвращает UAssetManager::Get().GetPrimaryAssetHandle(PrimaryAssetId, bForceCurrentState, &OutBundles).IsValid()
```

<a id="sym-1330929"></a>

## UKismetSystemLibrary::GetPrimaryAssetsWithBundleState

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3906 · function

```
void UKismetSystemLibrary::GetPrimaryAssetsWithBundleState(const TArray<FName> & RequiredBundles,const TArray<FName> & ExcludedBundles,const TArray<FPrimaryAssetType> & ValidTypes,bool bForceCurrentState,TArray<FPrimaryAssetId> & OutPrimaryAssetIdList)
```

AST · строки 3906–3910

```
3908 Вызывает check(UAssetManager::IsInitialized())
3909 Вызывает UAssetManager::Get().GetPrimaryAssetsWithBundleState(OutPrimaryAssetIdList, ValidTypes, RequiredBundles, ExcludedBundles, bForceCurrentState)
```

<a id="sym-1330930"></a>

## UKismetSystemLibrary::MakeARFilter

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3912 · function

```
FARFilter UKismetSystemLibrary::MakeARFilter(const TArray<FName> & PackageNames,const TArray<FName> & PackagePaths,const TArray<FSoftObjectPath> & SoftObjectPaths,const TArray<FTopLevelAssetPath> & ClassPaths,const TSet<FTopLevelAssetPath> & RecursiveClassPathsExclusionSet,const TArray<FName> & ClassNames,const TSet<FName> & RecursiveClassesExclusionSet,const bool bRecursivePaths,const bool bRecursiveClasses,const bool bIncludeOnlyOnDiskAssets)
```

AST · строки 3912–3963

```
3925 Объявляет — FARFilter NewFilter;
3926 Записывает в NewFilter.PackageNames значение PackageNames
3927 Записывает в NewFilter.PackagePaths значение PackagePaths
3928 Записывает в NewFilter.SoftObjectPaths значение SoftObjectPaths
3929 Записывает в NewFilter.bRecursivePaths значение bRecursivePaths
3930 Записывает в NewFilter.bRecursiveClasses значение bRecursiveClasses
3931 Записывает в NewFilter.bIncludeOnlyOnDiskAssets значение bIncludeOnlyOnDiskAssets
3933 Записывает в NewFilter.ClassPaths значение ClassPaths
3934 Записывает в NewFilter.RecursiveClassPathsExclusionSet значение RecursiveClassPathsExclusionSet
3937 Перебор — for (const FName& ClassName : ClassNames)
3939   Объявляет — FTopLevelAssetPath ClassPathName;
3940   Если (!ClassName.IsNone())
3942     Объявляет — FString ShortClassName = ClassName.ToString();
3943     Записывает в ClassPathName значение UClass::TryConvertShortTypeNameToPathName<UStruct>(*ShortClassName, ELogVerbosity::Warning, TEXT("MakeARFilter should use ClassPaths, ClassNames is deprecated."))
3944     Вызывает UE_CLOGF(ClassPathName.IsNull(), LogClass, Error, "Failed to convert short class name %ls to class path name.", *ShortClassName)
3947   Вызывает NewFilter.ClassPaths.Add(ClassPathName)
3949 Перебор — for (const FName& RecursiveClassToExclude : RecursiveClassesExclusionSet)
3951   Объявляет — FTopLevelAssetPath ClassPathName;
3952   Если (!RecursiveClassToExclude.IsNone())
3954     Объявляет — FString ShortClassName = RecursiveClassToExclude.ToString();
3955     Записывает в ClassPathName значение UClass::TryConvertShortTypeNameToPathName<UStruct>(*ShortClassName, ELogVerbosity::Warning, TEXT("MakeARFilter should use RecursiveClassPathsExclusionSet, RecursiveClassesExclusionSet is deprecated."))
3956     Вызывает UE_CLOGF(ClassPathName.IsNull(), LogClass, Error, "Failed to convert short class name %ls to class path name.", *ShortClassName)
3959   Вызывает NewFilter.RecursiveClassPathsExclusionSet.Add(ClassPathName)
3962 Возвращает NewFilter
```

<a id="sym-1330931"></a>

## UKismetSystemLibrary::BreakARFilter

Source/Runtime/Engine/Private/KismetSystemLibrary.cpp, строка 3965 · function

```
void UKismetSystemLibrary::BreakARFilter(FARFilter InARFilter,TArray<FName> & PackageNames,TArray<FName> & PackagePaths,TArray<FSoftObjectPath> & SoftObjectPaths,TArray<FTopLevelAssetPath> & ClassPaths,TSet<FTopLevelAssetPath> & RecursiveClassPathsExclusionSet,TArray<FName> & ClassNames,TSet<FName> & RecursiveClassesExclusionSet,bool & bRecursivePaths,bool & bRecursiveClasses,bool & bIncludeOnlyOnDiskAssets)
```

AST · строки 3965–3997

```
3979 Записывает в PackageNames значение InARFilter.PackageNames
3980 Записывает в PackagePaths значение InARFilter.PackagePaths
3981 Записывает в SoftObjectPaths значение InARFilter.SoftObjectPaths
3982 Записывает в ClassPaths значение InARFilter.ClassPaths
3983 Записывает в RecursiveClassPathsExclusionSet значение InARFilter.RecursiveClassPathsExclusionSet
3984 Записывает в bRecursivePaths значение InARFilter.bRecursivePaths
3985 Записывает в bRecursiveClasses значение InARFilter.bRecursiveClasses
3986 Записывает в bIncludeOnlyOnDiskAssets значение InARFilter.bIncludeOnlyOnDiskAssets
3989 Перебор — for (const FTopLevelAssetPath& ClassPath : ClassPaths)
3991   Вызывает ClassNames.Add(ClassPath.GetAssetName())
3993 Перебор — for (const FTopLevelAssetPath& RecursiveClassPathToExclude : RecursiveClassPathsExclusionSet)
3995   Вызывает RecursiveClassesExclusionSet.Add(RecursiveClassPathToExclude.GetAssetName())
```

<a id="sym-1330932"></a>

## UKismetTextLibrary::UKismetTextLibrary

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 18 · function

```
UKismetTextLibrary::UKismetTextLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–20

```
19 Инициализирует — : Super(ObjectInitializer)
20 Пустое тело функции.
```

<a id="sym-1330933"></a>

## UKismetTextLibrary::Conv_VectorToText

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 22 · function

```
FText UKismetTextLibrary::Conv_VectorToText(FVector InVec)
```

AST · строки 22–30

```
24 Объявляет — FFormatNamedArguments Args;
25 Вызывает Args.Add(TEXT("X"), InVec.X)
26 Вызывает Args.Add(TEXT("Y"), InVec.Y)
27 Вызывает Args.Add(TEXT("Z"), InVec.Z)
29 Возвращает FText::Format(NSLOCTEXT("Core", "Vector3", "X={X} Y={Y} Z={Z}"), Args)
```

<a id="sym-1330934"></a>

## UKismetTextLibrary::Conv_Vector2dToText

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 32 · function

```
FText UKismetTextLibrary::Conv_Vector2dToText(FVector2D InVec)
```

AST · строки 32–39

```
34 Объявляет — FFormatNamedArguments Args;
35 Вызывает Args.Add(TEXT("X"), InVec.X)
36 Вызывает Args.Add(TEXT("Y"), InVec.Y)
38 Возвращает FText::Format(NSLOCTEXT("Core", "Vector2", "X={X} Y={Y}"), Args)
```

<a id="sym-1330935"></a>

## UKismetTextLibrary::Conv_RotatorToText

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 41 · function

```
FText UKismetTextLibrary::Conv_RotatorToText(FRotator InRot)
```

AST · строки 41–49

```
43 Объявляет — FFormatNamedArguments Args;
44 Вызывает Args.Add(TEXT("P"), InRot.Pitch)
45 Вызывает Args.Add(TEXT("Y"), InRot.Yaw)
46 Вызывает Args.Add(TEXT("R"), InRot.Roll)
48 Возвращает FText::Format(NSLOCTEXT("Core", "Rotator", "P={P} Y={Y} R={R}"), Args)
```

<a id="sym-1330936"></a>

## UKismetTextLibrary::Conv_TransformToText

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 51 · function

```
FText UKismetTextLibrary::Conv_TransformToText(const FTransform & InTrans)
```

AST · строки 51–63

```
53 Объявляет — const FVector T(InTrans.GetTranslation());
54 Объявляет — const FRotator R(InTrans.Rotator());
55 Объявляет — const FVector S(InTrans.GetScale3D());
57 Объявляет — FFormatNamedArguments Args;
58 Вызывает Args.Add(TEXT("T"), Conv_VectorToText(T))
59 Вызывает Args.Add(TEXT("R"), Conv_RotatorToText(R))
60 Вызывает Args.Add(TEXT("S"), Conv_VectorToText(S))
62 Возвращает FText::Format(NSLOCTEXT("Core", "Transform", "Translation: {T} Rotation: {R} Scale: {S}"), Args)
```

<a id="sym-1330937"></a>

## UKismetTextLibrary::Conv_ObjectToText

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 65 · function

```
FText UKismetTextLibrary::Conv_ObjectToText(class UObject * InObj)
```

AST · строки 65–73

```
67 Если (InObj)
69   Возвращает FText::AsCultureInvariant(InObj->GetName())
72 Возвращает FCoreTexts::Get().None
```

<a id="sym-1330938"></a>

## UKismetTextLibrary::Conv_ColorToText

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 75 · function

```
FText UKismetTextLibrary::Conv_ColorToText(FLinearColor InColor)
```

AST · строки 75–84

```
77 Объявляет — FFormatNamedArguments Args;
78 Вызывает Args.Add(TEXT("R"), InColor.R)
79 Вызывает Args.Add(TEXT("G"), InColor.G)
80 Вызывает Args.Add(TEXT("B"), InColor.B)
81 Вызывает Args.Add(TEXT("A"), InColor.A)
83 Возвращает FText::Format(NSLOCTEXT("Core", "LinearColor", "R={R} G={G} B={B} A={A}"), Args)
```

<a id="sym-1330939"></a>

## UKismetTextLibrary::Conv_TextToString

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 86 · function

```
FString UKismetTextLibrary::Conv_TextToString(const FText & InText)
```

Возвращает результат InText.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает InText.ToString()
```

<a id="sym-1330940"></a>

## UKismetTextLibrary::Conv_StringToText

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 91 · function

```
FText UKismetTextLibrary::Conv_StringToText(const FString & InString)
```

Возвращает результат FText::AsCultureInvariant с аргументами InString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает FText::AsCultureInvariant(InString)
```

<a id="sym-1330941"></a>

## UKismetTextLibrary::Conv_NameToText

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 96 · function

```
FText UKismetTextLibrary::Conv_NameToText(FName InName)
```

AST · строки 96–99

```
98 Возвращает FText::AsCultureInvariant(InName.ToString())
```

<a id="sym-1330942"></a>

## UKismetTextLibrary::MakeInvariantText

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 101 · function

```
FText UKismetTextLibrary::MakeInvariantText(const FString & InString)
```

Возвращает результат FText::AsCultureInvariant с аргументами InString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает FText::AsCultureInvariant(InString)
```

<a id="sym-1330943"></a>

## UKismetTextLibrary::TextIsEmpty

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 106 · function

```
bool UKismetTextLibrary::TextIsEmpty(const FText & InText)
```

Возвращает результат InText.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает InText.IsEmpty()
```

<a id="sym-1330944"></a>

## UKismetTextLibrary::TextIsTransient

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 111 · function

```
bool UKismetTextLibrary::TextIsTransient(const FText & InText)
```

Возвращает результат InText.IsTransient без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает InText.IsTransient()
```

<a id="sym-1330945"></a>

## UKismetTextLibrary::TextIsCultureInvariant

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 116 · function

```
bool UKismetTextLibrary::TextIsCultureInvariant(const FText & InText)
```

Возвращает результат InText.IsCultureInvariant без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает InText.IsCultureInvariant()
```

<a id="sym-1330946"></a>

## UKismetTextLibrary::TextToLower

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 121 · function

```
FText UKismetTextLibrary::TextToLower(const FText & InText)
```

Возвращает результат InText.ToLower без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает InText.ToLower()
```

<a id="sym-1330947"></a>

## UKismetTextLibrary::TextToUpper

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 126 · function

```
FText UKismetTextLibrary::TextToUpper(const FText & InText)
```

Возвращает результат InText.ToUpper без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает InText.ToUpper()
```

<a id="sym-1330948"></a>

## UKismetTextLibrary::TextTrimPreceding

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 131 · function

```
FText UKismetTextLibrary::TextTrimPreceding(const FText & InText)
```

Возвращает результат FText::TrimPreceding с аргументами InText. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает FText::TrimPreceding(InText)
```

<a id="sym-1330949"></a>

## UKismetTextLibrary::TextTrimTrailing

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 136 · function

```
FText UKismetTextLibrary::TextTrimTrailing(const FText & InText)
```

Возвращает результат FText::TrimTrailing с аргументами InText. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает FText::TrimTrailing(InText)
```

<a id="sym-1330950"></a>

## UKismetTextLibrary::TextTrimPrecedingAndTrailing

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 141 · function

```
FText UKismetTextLibrary::TextTrimPrecedingAndTrailing(const FText & InText)
```

Возвращает результат FText::TrimPrecedingAndTrailing с аргументами InText. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает FText::TrimPrecedingAndTrailing(InText)
```

<a id="sym-1330951"></a>

## UKismetTextLibrary::GetEmptyText

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 146 · function

```
FText UKismetTextLibrary::GetEmptyText()
```

Возвращает результат FText::GetEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает FText::GetEmpty()
```

<a id="sym-1330952"></a>

## UKismetTextLibrary::FindTextInLocalizationTable

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 151 · function

```
bool UKismetTextLibrary::FindTextInLocalizationTable(const FString & Namespace,const FString & Key,FText & OutText,const FString & SourceString)
```

AST · строки 151–154

```
153 Возвращает FText::FindTextInLiveTable_Advanced(Namespace, Key, OutText, SourceString.IsEmpty() ? nullptr : &SourceString)
```

<a id="sym-1330953"></a>

## UKismetTextLibrary::EqualEqual_IgnoreCase_TextText

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 156 · function

```
bool UKismetTextLibrary::EqualEqual_IgnoreCase_TextText(const FText & A,const FText & B)
```

Возвращает результат A.EqualToCaseIgnored с аргументами  B . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает A.EqualToCaseIgnored( B )
```

<a id="sym-1330954"></a>

## UKismetTextLibrary::EqualEqual_TextText

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 161 · function

```
bool UKismetTextLibrary::EqualEqual_TextText(const FText & A,const FText & B)
```

Возвращает результат A.EqualTo с аргументами  B . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает A.EqualTo( B )
```

<a id="sym-1330955"></a>

## UKismetTextLibrary::NotEqual_IgnoreCase_TextText

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 166 · function

```
bool UKismetTextLibrary::NotEqual_IgnoreCase_TextText(const FText & A,const FText & B)
```

AST · строки 166–169

```
168 Возвращает !A.EqualToCaseIgnored( B )
```

<a id="sym-1330956"></a>

## UKismetTextLibrary::NotEqual_TextText

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 171 · function

```
bool UKismetTextLibrary::NotEqual_TextText(const FText & A,const FText & B)
```

AST · строки 171–174

```
173 Возвращает !A.EqualTo( B )
```

<a id="sym-1330957"></a>

## UKismetTextLibrary::Conv_BoolToText

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 176 · function

```
FText UKismetTextLibrary::Conv_BoolToText(bool InBool)
```

AST · строки 176–179

```
178 Возвращает InBool ? LOCTEXT("True", "true") : LOCTEXT("False", "false")
```

<a id="sym-1330958"></a>

## UKismetTextLibrary::Conv_ByteToText

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 181 · function

```
FText UKismetTextLibrary::Conv_ByteToText(uint8 Value)
```

AST · строки 181–184

```
183 Возвращает FText::AsNumber(Value, &FNumberFormattingOptions::DefaultNoGrouping())
```

<a id="sym-1330959"></a>

## UKismetTextLibrary::Conv_IntToText

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 186 · function

```
FText UKismetTextLibrary::Conv_IntToText(int32 Value,bool bAlwaysSign,bool bUseGrouping,int32 MinimumIntegralDigits,int32 MaximumIntegralDigits)
```

AST · строки 186–197

```
190 Объявляет — FNumberFormattingOptions NumberFormatOptions;
191 Записывает в NumberFormatOptions.AlwaysSign значение bAlwaysSign
192 Записывает в NumberFormatOptions.UseGrouping значение bUseGrouping
193 Записывает в NumberFormatOptions.MinimumIntegralDigits значение MinimumIntegralDigits
194 Записывает в NumberFormatOptions.MaximumIntegralDigits значение MaximumIntegralDigits
196 Возвращает FText::AsNumber(Value, &NumberFormatOptions)
```

<a id="sym-1330960"></a>

## UKismetTextLibrary::Conv_Int64ToText

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 199 · function

```
FText UKismetTextLibrary::Conv_Int64ToText(int64 Value,bool bAlwaysSign,bool bUseGrouping,int32 MinimumIntegralDigits,int32 MaximumIntegralDigits)
```

AST · строки 199–210

```
203 Объявляет — FNumberFormattingOptions NumberFormatOptions;
204 Записывает в NumberFormatOptions.AlwaysSign значение bAlwaysSign
205 Записывает в NumberFormatOptions.UseGrouping значение bUseGrouping
206 Записывает в NumberFormatOptions.MinimumIntegralDigits значение MinimumIntegralDigits
207 Записывает в NumberFormatOptions.MaximumIntegralDigits значение MaximumIntegralDigits
209 Возвращает FText::AsNumber(Value, &NumberFormatOptions)
```

<a id="sym-1330961"></a>

## UKismetTextLibrary::Conv_DoubleToText

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 212 · function

```
FText UKismetTextLibrary::Conv_DoubleToText(double Value,TEnumAsByte<ERoundingMode> RoundingMode,bool bAlwaysSign,bool bUseGrouping,int32 MinimumIntegralDigits,int32 MaximumIntegralDigits,int32 MinimumFractionalDigits,int32 MaximumFractionalDigits)
```

AST · строки 212–224

```
214 Объявляет — FNumberFormattingOptions NumberFormatOptions;
215 Записывает в NumberFormatOptions.AlwaysSign значение bAlwaysSign
216 Записывает в NumberFormatOptions.UseGrouping значение bUseGrouping
217 Записывает в NumberFormatOptions.RoundingMode значение RoundingMode
218 Записывает в NumberFormatOptions.MinimumIntegralDigits значение MinimumIntegralDigits
219 Записывает в NumberFormatOptions.MaximumIntegralDigits значение MaximumIntegralDigits
220 Записывает в NumberFormatOptions.MinimumFractionalDigits значение MinimumFractionalDigits
221 Записывает в NumberFormatOptions.MaximumFractionalDigits значение MaximumFractionalDigits
223 Возвращает FText::AsNumber(Value, &NumberFormatOptions)
```

<a id="sym-1330962"></a>

## UKismetTextLibrary::AsCurrencyBase

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 226 · function

```
FText UKismetTextLibrary::AsCurrencyBase(int32 BaseValue,const FString & CurrencyCode)
```

Возвращает результат FText::AsCurrencyBase с аргументами BaseValue, CurrencyCode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает FText::AsCurrencyBase(BaseValue, CurrencyCode)
```

<a id="sym-1330963"></a>

## UKismetTextLibrary::AsCurrency_Integer

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 233 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FText UKismetTextLibrary::AsCurrency_Integer(int32 Value,TEnumAsByte<ERoundingMode> RoundingMode,bool bAlwaysSign,bool bUseGrouping,int32 MinimumIntegralDigits,int32 MaximumIntegralDigits,int32 MinimumFractionalDigits,int32 MaximumFractionalDigits,const FString & CurrencyCode)
```

AST · строки 233–244

```
235 Объявляет — FNumberFormattingOptions NumberFormatOptions;
236 Записывает в NumberFormatOptions.AlwaysSign значение bAlwaysSign
237 Записывает в NumberFormatOptions.UseGrouping значение bUseGrouping
238 Записывает в NumberFormatOptions.RoundingMode значение RoundingMode
239 Записывает в NumberFormatOptions.MinimumIntegralDigits значение MinimumIntegralDigits
240 Записывает в NumberFormatOptions.MaximumIntegralDigits значение MaximumIntegralDigits
241 Записывает в NumberFormatOptions.MinimumFractionalDigits значение MinimumFractionalDigits
242 Записывает в NumberFormatOptions.MaximumFractionalDigits значение MaximumFractionalDigits
243 Возвращает FText::AsCurrency(Value, CurrencyCode, &NumberFormatOptions)
```

<a id="sym-1330964"></a>

## UKismetTextLibrary::AsCurrency_Float

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 245 · function

```
FText UKismetTextLibrary::AsCurrency_Float(float Value,TEnumAsByte<ERoundingMode> RoundingMode,bool bAlwaysSign,bool bUseGrouping,int32 MinimumIntegralDigits,int32 MaximumIntegralDigits,int32 MinimumFractionalDigits,int32 MaximumFractionalDigits,const FString & CurrencyCode)
```

AST · строки 245–256

```
247 Объявляет — FNumberFormattingOptions NumberFormatOptions;
248 Записывает в NumberFormatOptions.AlwaysSign значение bAlwaysSign
249 Записывает в NumberFormatOptions.UseGrouping значение bUseGrouping
250 Записывает в NumberFormatOptions.RoundingMode значение RoundingMode
251 Записывает в NumberFormatOptions.MinimumIntegralDigits значение MinimumIntegralDigits
252 Записывает в NumberFormatOptions.MaximumIntegralDigits значение MaximumIntegralDigits
253 Записывает в NumberFormatOptions.MinimumFractionalDigits значение MinimumFractionalDigits
254 Записывает в NumberFormatOptions.MaximumFractionalDigits значение MaximumFractionalDigits
255 Возвращает FText::AsCurrency(Value, CurrencyCode, &NumberFormatOptions)
```

<a id="sym-1330965"></a>

## UKismetTextLibrary::AsPercent_Float

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 259 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FText UKismetTextLibrary::AsPercent_Float(float Value,TEnumAsByte<ERoundingMode> RoundingMode,bool bAlwaysSign,bool bUseGrouping,int32 MinimumIntegralDigits,int32 MaximumIntegralDigits,int32 MinimumFractionalDigits,int32 MaximumFractionalDigits)
```

AST · строки 259–271

```
261 Объявляет — FNumberFormattingOptions NumberFormatOptions;
262 Записывает в NumberFormatOptions.AlwaysSign значение bAlwaysSign
263 Записывает в NumberFormatOptions.UseGrouping значение bUseGrouping
264 Записывает в NumberFormatOptions.RoundingMode значение RoundingMode
265 Записывает в NumberFormatOptions.MinimumIntegralDigits значение MinimumIntegralDigits
266 Записывает в NumberFormatOptions.MaximumIntegralDigits значение MaximumIntegralDigits
267 Записывает в NumberFormatOptions.MinimumFractionalDigits значение MinimumFractionalDigits
268 Записывает в NumberFormatOptions.MaximumFractionalDigits значение MaximumFractionalDigits
270 Возвращает FText::AsPercent(Value, &NumberFormatOptions)
```

<a id="sym-1330966"></a>

## UKismetTextLibrary::AsDate_DateTime

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 273 · function

```
FText UKismetTextLibrary::AsDate_DateTime(const FDateTime & InDateTime,TEnumAsByte<EDateTimeStyle::Type> InDateStyle)
```

AST · строки 273–276

```
275 Возвращает FText::AsDate(InDateTime, InDateStyle, FText::GetInvariantTimeZone())
```

<a id="sym-1330967"></a>

## UKismetTextLibrary::AsTimeZoneDate_DateTime

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 278 · function

```
FText UKismetTextLibrary::AsTimeZoneDate_DateTime(const FDateTime & InDateTime,const FString & InTimeZone,TEnumAsByte<EDateTimeStyle::Type> InDateStyle)
```

Возвращает результат FText::AsDate с аргументами InDateTime, InDateStyle, InTimeZone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает FText::AsDate(InDateTime, InDateStyle, InTimeZone)
```

<a id="sym-1330968"></a>

## UKismetTextLibrary::AsDateTime_DateTime

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 283 · function

```
FText UKismetTextLibrary::AsDateTime_DateTime(const FDateTime & InDateTime,TEnumAsByte<EDateTimeStyle::Type> InDateStyle,TEnumAsByte<EDateTimeStyle::Type> InTimeStyle)
```

AST · строки 283–286

```
285 Возвращает FText::AsDateTime(InDateTime, InDateStyle, InTimeStyle, FText::GetInvariantTimeZone())
```

<a id="sym-1330969"></a>

## UKismetTextLibrary::AsTimeZoneDateTime_DateTime

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 288 · function

```
FText UKismetTextLibrary::AsTimeZoneDateTime_DateTime(const FDateTime & InDateTime,const FString & InTimeZone,TEnumAsByte<EDateTimeStyle::Type> InDateStyle,TEnumAsByte<EDateTimeStyle::Type> InTimeStyle)
```

Возвращает результат FText::AsDateTime с аргументами InDateTime, InDateStyle, InTimeStyle, InTimeZone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–291

```
290 Возвращает FText::AsDateTime(InDateTime, InDateStyle, InTimeStyle, InTimeZone)
```

<a id="sym-1330970"></a>

## UKismetTextLibrary::AsTime_DateTime

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 293 · function

```
FText UKismetTextLibrary::AsTime_DateTime(const FDateTime & InDateTime,TEnumAsByte<EDateTimeStyle::Type> InTimeStyle)
```

AST · строки 293–296

```
295 Возвращает FText::AsTime(InDateTime, InTimeStyle, FText::GetInvariantTimeZone())
```

<a id="sym-1330971"></a>

## UKismetTextLibrary::AsTimeZoneTime_DateTime

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 298 · function

```
FText UKismetTextLibrary::AsTimeZoneTime_DateTime(const FDateTime & InDateTime,const FString & InTimeZone,TEnumAsByte<EDateTimeStyle::Type> InTimeStyle)
```

Возвращает результат FText::AsTime с аргументами InDateTime, InTimeStyle, InTimeZone. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает FText::AsTime(InDateTime, InTimeStyle, InTimeZone)
```

<a id="sym-1330972"></a>

## UKismetTextLibrary::AsTimespan_Timespan

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 303 · function

```
FText UKismetTextLibrary::AsTimespan_Timespan(const FTimespan & InTimespan)
```

Возвращает результат FText::AsTimespan с аргументами InTimespan. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает FText::AsTimespan(InTimespan)
```

<a id="sym-1330973"></a>

## UKismetTextLibrary::AsMemory

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 308 · function

```
FText UKismetTextLibrary::AsMemory(int64 NumBytes,TEnumAsByte<EMemoryUnitStandard> UnitStandard,bool bUseGrouping,int32 MinimumIntegralDigits,int32 MaximumIntegralDigits,int32 MinimumFractionalDigits,int32 MaximumFractionalDigits)
```

AST · строки 308–319

```
310 Объявляет — FNumberFormattingOptions NumberFormatOptions;
311 Записывает в NumberFormatOptions.UseGrouping значение bUseGrouping
312 Записывает в NumberFormatOptions.MinimumIntegralDigits значение MinimumIntegralDigits
313 Записывает в NumberFormatOptions.MaximumIntegralDigits значение MaximumIntegralDigits
314 Записывает в NumberFormatOptions.MinimumFractionalDigits значение MinimumFractionalDigits
315 Записывает в NumberFormatOptions.MaximumFractionalDigits значение MaximumFractionalDigits
317 Объявляет — uint64 UnsignedNumBytes = static_cast<uint64>(FMath::Max(0, NumBytes));
318 Возвращает FText::AsMemory(UnsignedNumBytes, &NumberFormatOptions, nullptr, UnitStandard)
```

<a id="sym-1330974"></a>

## UKismetTextLibrary::AsMemoryUnit

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 321 · function

```
FText UKismetTextLibrary::AsMemoryUnit(int64 NumBytes,EMemoryUnit Unit,bool bUseGrouping,int32 MinimumIntegralDigits,int32 MaximumIntegralDigits,int32 MinimumFractionalDigits,int32 MaximumFractionalDigits)
```

AST · строки 321–332

```
323 Объявляет — FNumberFormattingOptions NumberFormatOptions;
324 Записывает в NumberFormatOptions.UseGrouping значение bUseGrouping
325 Записывает в NumberFormatOptions.MinimumIntegralDigits значение MinimumIntegralDigits
326 Записывает в NumberFormatOptions.MaximumIntegralDigits значение MaximumIntegralDigits
327 Записывает в NumberFormatOptions.MinimumFractionalDigits значение MinimumFractionalDigits
328 Записывает в NumberFormatOptions.MaximumFractionalDigits значение MaximumFractionalDigits
330 Объявляет — uint64 UnsignedNumBytes = static_cast<uint64>(FMath::Max(0, NumBytes));
331 Возвращает FText::AsMemory(UnsignedNumBytes, Unit, &NumberFormatOptions, nullptr)
```

<a id="sym-1330975"></a>

## UKismetTextLibrary::Format

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 334 · function

```
FText UKismetTextLibrary::Format(FText InPattern,TArray<FFormatArgumentData> InArgs)
```

AST · строки 334–337

```
336 Возвращает FTextFormatter::Format(MoveTemp(InPattern), MoveTemp(InArgs), false, false)
```

<a id="sym-1330976"></a>

## UKismetTextLibrary::TextIsFromStringTable

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 339 · function

```
bool UKismetTextLibrary::TextIsFromStringTable(const FText & Text)
```

Возвращает результат Text.IsFromStringTable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 339–342

```
341 Возвращает Text.IsFromStringTable()
```

<a id="sym-1330977"></a>

## UKismetTextLibrary::TextFromStringTable

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 344 · function

```
FText UKismetTextLibrary::TextFromStringTable(const FName TableId,const FString & Key)
```

Возвращает результат FText::FromStringTable с аргументами TableId, Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 344–347

```
346 Возвращает FText::FromStringTable(TableId, Key)
```

<a id="sym-1330978"></a>

## UKismetTextLibrary::StringTableIdAndKeyFromText

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 349 · function

```
bool UKismetTextLibrary::StringTableIdAndKeyFromText(FText Text,FName & OutTableId,FString & OutKey)
```

Возвращает результат FTextInspector::GetTableIdAndKey с аргументами Text, OutTableId, OutKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–352

```
351 Возвращает FTextInspector::GetTableIdAndKey(Text, OutTableId, OutKey)
```

<a id="sym-1330979"></a>

## UKismetTextLibrary::GetTextId

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 354 · function

```
bool UKismetTextLibrary::GetTextId(FText Text,FString & OutNamespace,FString & OutKey)
```

AST · строки 354–364

```
356 Объявляет — const FTextId TextId = FTextInspector::GetTextId(Text);
357 Если (!TextId.IsEmpty())
359   Вызывает TextId.GetNamespace().ToString(OutNamespace)
360   Вызывает TextId.GetKey().ToString(OutKey)
361   Возвращает true
363 Возвращает false
```

<a id="sym-1330980"></a>

## UKismetTextLibrary::GetTextSourceString

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 366 · function

```
FString UKismetTextLibrary::GetTextSourceString(FText Text)
```

Возвращает результат Text.BuildSourceString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает Text.BuildSourceString()
```

<a id="sym-1330981"></a>

## UKismetTextLibrary::IsPolyglotDataValid

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 371 · function

```
void UKismetTextLibrary::IsPolyglotDataValid(const FPolyglotTextData & PolyglotData,bool & IsValid,FText & ErrorMessage)
```

AST · строки 371–374

```
373 Записывает в IsValid значение PolyglotData.IsValid(&ErrorMessage)
```

<a id="sym-1330982"></a>

## UKismetTextLibrary::PolyglotDataToText

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 376 · function

```
FText UKismetTextLibrary::PolyglotDataToText(const FPolyglotTextData & PolyglotData)
```

Возвращает результат PolyglotData.GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает PolyglotData.GetText()
```

<a id="sym-1330983"></a>

## UKismetTextLibrary::EditTextSourceString

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 381 · function

```
bool UKismetTextLibrary::EditTextSourceString(UObject * TextOwner,FText & Text,const FString & SourceString,const bool bEmitChangeNotify)
```

AST · строки 381–386

```
384 Вызывает check(0)
385 Возвращает false
```

<a id="sym-1330984"></a>

## DEFINE_FUNCTION

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 388 · function

```
DEFINE_FUNCTION(UKismetTextLibrary::execEditTextSourceString)
```

AST · строки 388–424

```
390 Вызывает P_GET_OBJECT(UObject, TextOwner)
392 Вызывает P_GET_PROPERTY_REF(FTextProperty, Text)
393 Объявляет — const FTextProperty* TextProperty = CastField<FTextProperty>(Stack.MostRecentProperty);
395 Вызывает P_GET_PROPERTY_REF(FStrProperty, SourceString)
397 Вызывает P_GET_PROPERTY(FBoolProperty, bEmitChangeNotify)
399 Операция — P_FINISH
401 Операция — P_NATIVE_BEGIN
403 Записывает в *(bool*)RESULT_PARAM значение false
405 Если (!TextOwner)
407   Вызывает LogRuntimeWarning(LOCTEXT("EditTextSourceString.Warning.NullTextOwner", "The given TextOwner was null!"))
408   Завершает вызов без значения
411 Если (!TextProperty)
413   Вызывает LogRuntimeWarning(LOCTEXT("EditTextSourceString.Warning.NullTextProperty", "The given Text value was not a TextProperty!"))
414   Завершает вызов без значения
417 Если (Generic_EditTextPropertySourceString(TextOwner, TextProperty, SourceString, bEmitChangeNotify))
419   Записывает в *(bool*)RESULT_PARAM значение true
420   Записывает в Text значение TextProperty->GetPropertyValue_InContainer(TextOwner)
423 Операция — P_NATIVE_END
```

<a id="sym-1330985"></a>

## UKismetTextLibrary::EditTextPropertySourceString

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 426 · function

```
bool UKismetTextLibrary::EditTextPropertySourceString(UObject * TextOwner,const FName PropertyName,const FString & SourceString,const bool bEmitChangeNotify)
```

AST · строки 426–442

```
428 Если (!TextOwner)
430   Вызывает LogRuntimeWarning(LOCTEXT("EditTextPropertySourceString.Warning.NullTextOwner", "The given TextOwner was null!"))
431   Возвращает false
434 Объявляет — const FTextProperty* TextProperty = CastField<FTextProperty>(TextOwner->GetClass()->FindPropertyByName(PropertyName));
435 Если (!TextProperty)
437   Вызывает LogRuntimeWarning(FText::Format(LOCTEXT("EditTextPropertySourceString.Warning.NullTextProperty", "The given PropertyName ({0}) did not resolve to a TextProperty!"), FText::FromName(PropertyName)))
438   Возвращает false
441 Возвращает Generic_EditTextPropertySourceString(TextOwner, TextProperty, SourceString, bEmitChangeNotify)
```

<a id="sym-1330986"></a>

## UKismetTextLibrary::Generic_EditTextPropertySourceString

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 444 · function

```
bool UKismetTextLibrary::Generic_EditTextPropertySourceString(UObject * TextOwner,const FTextProperty * TextProperty,const FString & SourceString,const bool bEmitChangeNotify)
```

AST · строки 444–523

```
446 Вызывает checkf(TextOwner, TEXT("TextOwner is null!"))
447 Вызывает checkf(TextProperty, TEXT("TextProperty is null!"))
449 Если (!TextOwner->GetClass()->HasProperty(TextProperty))
451   Вызывает LogRuntimeWarning(FText::Format(LOCTEXT("EditTextPropertySourceString.Warning.InvalidTextProperty", "The resolved TextProperty ({0}) doesn't belong to the given TextOwner ({1})!"), FText::AsCultureInvariant(TextProperty->GetPathName()), FText::AsCultureInvariant(TextOwner->GetPathName())))
452   Возвращает false
455 Объявляет — auto TextOwnerIsInEditorWorld = [TextOwner]() { const UWorld* WorldContext = TextOwner->GetWorld(); return WorldContext && WorldContext->WorldType == EWorldType::Editor; };
461 Объявляет — auto TextOwnerIsInAsset = [TextOwner]() { for (const UObject* Obj = TextOwner; Obj; Obj = Obj->GetOuter()) { if (Obj->IsAsset()) { return true; } } return false; };
473 Объявляет — const bool bIsEditingEditorObject = GIsEditor && (TextOwnerIsInEditorWorld() || TextOwnerIsInAsset());
474 Объявляет — const bool bIsEditingTemplateObject = PropertyAccessUtil::IsObjectTemplate(TextOwner);
476 Если (PropertyAccessUtil::CanSetPropertyValue(TextProperty, bIsEditingEditorObject ? PropertyAccessUtil::EditorReadOnlyFlags : PropertyAccessUtil::RuntimeReadOnlyFlags, bIsEditingTemplateObject) != EPropertyAccessResultFlags::Success)
478   Вызывает LogRuntimeWarning(FText::Format(LOCTEXT("EditTextPropertySourceString.Warning.InvalidAccessPermissions", "The resolved TextProperty ({0}) cannot be edited as it is read-only on the given TextOwner ({1})!"), FText::AsCultureInvariant(TextProperty->GetPathName()), FText::AsCultureInvariant(TextOwner->GetPathName())))
479   Возвращает false
482 Объявляет — TArray<UObject*> InheritedInstances;
483 Объявляет — TUniquePtr<FPropertyAccessChangeNotify> ChangeNotify;
484 Если (GIsEditor)
486   Если (TextOwner->HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
488     Вызывает PropertyAccessUtil::GetArchetypeInstancesInheritingPropertyValue(TextProperty, TextOwner, InheritedInstances)
491   Если (bEmitChangeNotify)
493     Записывает в ChangeNotify значение PropertyAccessUtil::BuildBasicChangeNotify(TextProperty, TextOwner, EPropertyAccessChangeNotifyMode::Always, EPropertyChangeType::ValueSet)
494     Вызывает PropertyAccessUtil::EmitPreChangeNotify(ChangeNotify.Get(), false)
498 Объявляет — auto DeterministicTextKeyGenerator = [TextOwner, TextProperty, bIsEditingEditorObject]() { return TextNamespaceUtil::GenerateDeterministicTextKey(TextOwner, TextProperty, bIsEditingEditorObject); };
503 Объявляет — const bool bEditedValue = TextNamespaceUtil::EditTextProperty(TextOwner, TextProperty, TextNamespaceUtil::ETextEditAction::SourceString, SourceString, DeterministicTextKeyGenerator, bIsEditingEditorObject);
505 Если (GIsEditor)
507   Если (bEditedValue && bIsEditingTemplateObject)
510     Перебор — for (UObject* InheritedInstance : InheritedInstances)
512       Вызывает PropertyAccessUtil::CopySinglePropertyValue(TextProperty, TextProperty->GetPropertyValuePtr_InContainer(TextOwner), TextProperty, TextProperty->GetPropertyValuePtr_InContainer(InheritedInstance))
516   Если (bEmitChangeNotify)
518     Вызывает PropertyAccessUtil::EmitPostChangeNotify(ChangeNotify.Get(), false)
522 Возвращает bEditedValue
```

<a id="sym-1330987"></a>

## UKismetTextLibrary::Generic_EditTextPropertySourceString::__anon9b7fcc7f0102

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 456 · function

```
UKismetTextLibrary::Generic_EditTextPropertySourceString::__anon9b7fcc7f0102()
```

Лямбда AST · строки 456–459

```
455 Захват лямбды — [TextOwner]
457 Объявляет — const UWorld* WorldContext = TextOwner->GetWorld();
458 Возвращает WorldContext && WorldContext->WorldType == EWorldType::Editor
```

<a id="sym-1330988"></a>

## UKismetTextLibrary::Generic_EditTextPropertySourceString::__anon9b7fcc7f0202

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 462 · function

```
UKismetTextLibrary::Generic_EditTextPropertySourceString::__anon9b7fcc7f0202()
```

Лямбда AST · строки 462–471

```
461 Захват лямбды — [TextOwner]
463 Цикл — for (const UObject* Obj = TextOwner; Obj; Obj = Obj->GetOuter())
465   Если (Obj->IsAsset())
467     Возвращает true
470 Возвращает false
```

<a id="sym-1330989"></a>

## UKismetTextLibrary::Generic_EditTextPropertySourceString::__anon9b7fcc7f0302

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 499 · function

```
UKismetTextLibrary::Generic_EditTextPropertySourceString::__anon9b7fcc7f0302()
```

Лямбда AST · строки 499–501

```
498 Захват лямбды — [TextOwner, TextProperty, bIsEditingEditorObject]
500 Возвращает TextNamespaceUtil::GenerateDeterministicTextKey(TextOwner, TextProperty, bIsEditingEditorObject)
```

<a id="sym-1330990"></a>

## UKismetTextLibrary::Conv_NumericPropertyToText

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 525 · function

```
FText UKismetTextLibrary::Conv_NumericPropertyToText(const int32 & Value)
```

AST · строки 525–530

```
528 Вызывает check(0)
529 Возвращает FText::GetEmpty()
```

<a id="sym-1330991"></a>

## DEFINE_FUNCTION

Source/Runtime/Engine/Private/KismetTextLibrary.cpp, строка 532 · function

```
DEFINE_FUNCTION(UKismetTextLibrary::execConv_NumericPropertyToText)
```

AST · строки 532–581

```
534 Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
535 Объявляет — const FProperty* SourceProperty = Stack.MostRecentProperty;
536 Объявляет — void* SourceValuePtr = Stack.MostRecentPropertyAddress;
538 Операция — P_FINISH
540 Операция — P_NATIVE_BEGIN
542 Записывает в *(FText*)RESULT_PARAM значение FText::GetEmpty()
544 Если (SourceProperty == nullptr || SourceValuePtr == nullptr)
546   Вызывает LogRuntimeWarning(LOCTEXT("GenericToText.Warning.NullProperty", "The property is invalid!"))
547   Завершает вызов без значения
551 Если (const FNumericProperty* NumericProperty = CastField<FNumericProperty>(SourceProperty))
553   Если (NumericProperty->IsFloatingPoint())
555     Объявляет — double Value = NumericProperty->GetFloatingPointPropertyValue(SourceValuePtr);
556     Записывает в *(FText*)RESULT_PARAM значение FText::AsNumber(Value)
558   Иначе
558     Если (UEnum* Enum = NumericProperty->GetIntPropertyEnum())
560       Объявляет — int64 Value = NumericProperty->GetSignedIntPropertyValue(SourceValuePtr);
561       Записывает в *(FText*)RESULT_PARAM значение Enum->GetDisplayNameTextByValue(Value)
563     Иначе
563       Если (NumericProperty->IsInteger())
566         Объявляет — int64 Value = NumericProperty->GetSignedIntPropertyValue(SourceValuePtr);
567         Записывает в *(FText*)RESULT_PARAM значение FText::AsNumber(Value)
570 Иначе
570   Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(SourceProperty))
572     Объявляет — const int64 Value = EnumProperty->GetUnderlyingProperty()->GetSignedIntPropertyValue(SourceValuePtr);
573     Записывает в *(FText*)RESULT_PARAM значение EnumProperty->GetEnum()->GetDisplayNameTextByValue(Value)
575   Иначе
577     Вызывает LogRuntimeWarning(LOCTEXT("GenericToText.Warning.NotSupported", "The property not supported"))
580 Операция — P_NATIVE_END
```

<a id="sym-1330992"></a>

## ConfigureCollisionParams

Source/Runtime/Engine/Private/KismetTraceUtils.cpp, строка 14 · function

```
FCollisionQueryParams ConfigureCollisionParams(FName TraceTag,bool bTraceComplex,const TArray<AActor * > & ActorsToIgnore,bool bIgnoreSelf,const UObject * WorldContextObject)
```

AST · строки 14–45

```
16 Объявляет — FCollisionQueryParams Params(TraceTag, SCENE_QUERY_STAT_ONLY(KismetTraceUtils), bTraceComplex);
17 Записывает в Params.bReturnPhysicalMaterial значение true
18 Записывает в Params.bReturnFaceIndex значение !UPhysicsSettings::Get()->bSuppressFaceRemapTable
19 Вызывает Params.AddIgnoredActors(ActorsToIgnore)
20 Если (bIgnoreSelf)
22   Объявляет — const AActor* IgnoreActor = Cast<AActor>(WorldContextObject);
23   Если (IgnoreActor)
25     Вызывает Params.AddIgnoredActor(IgnoreActor)
27   Иначе
30     Объявляет — const UObject* CurrentObject = WorldContextObject;
31     Цикл с условием — while (CurrentObject)
33       Записывает в CurrentObject значение CurrentObject->GetOuter()
34       Записывает в IgnoreActor значение Cast<AActor>(CurrentObject)
35       Если (IgnoreActor)
37         Вызывает Params.AddIgnoredActor(IgnoreActor)
38         Выходит из ближайшего цикла или switch — break;
44 Возвращает Params
```

<a id="sym-1330993"></a>

## ConfigureCollisionObjectParams

Source/Runtime/Engine/Private/KismetTraceUtils.cpp, строка 47 · function

```
FCollisionObjectQueryParams ConfigureCollisionObjectParams(const TArray<TEnumAsByte<EObjectTypeQuery>> & ObjectTypes)
```

AST · строки 47–72

```
49 Объявляет — TArray<TEnumAsByte<ECollisionChannel>> CollisionObjectTraces;
50 Вызывает CollisionObjectTraces.AddUninitialized(ObjectTypes.Num())
52 Цикл — for (auto Iter = ObjectTypes.CreateConstIterator(); Iter; ++Iter)
54   Записывает в CollisionObjectTraces[Iter.GetIndex()] значение UEngineTypes::ConvertToCollisionChannel(*Iter)
57 Объявляет — FCollisionObjectQueryParams ObjectParams;
58 Цикл — for (auto Iter = CollisionObjectTraces.CreateConstIterator(); Iter; ++Iter)
60   Объявляет — const ECollisionChannel & Channel = (*Iter);
61   Если (FCollisionObjectQueryParams::IsValidObjectQuery(Channel))
63     Вызывает ObjectParams.AddObjectTypesToQuery(Channel)
65   Иначе
67     Вызывает UE_LOGF(LogBlueprintUserMessages, Warning, "%d isn't valid object type", (int32)Channel)
71 Возвращает ObjectParams
```

<a id="sym-1330994"></a>

## DrawDebugSweptSphere

Source/Runtime/Engine/Private/KismetTraceUtils.cpp, строка 76 · function

```
void DrawDebugSweptSphere(const UWorld * InWorld,FVector const & Start,FVector const & End,float Radius,FColor const & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority)
```

AST · строки 76–86

```
78 Объявляет — FVector const TraceVec = End - Start;
79 Объявляет — float const Dist = TraceVec.Size();
81 Объявляет — FVector const Center = Start + TraceVec * 0.5f;
82 Объявляет — float const HalfHeight = (Dist * 0.5f) + Radius;
84 Объявляет — FQuat const CapsuleRot = FRotationMatrix::MakeFromZ(TraceVec).ToQuat();
85 Вызывает ::DrawDebugCapsule(InWorld, Center, HalfHeight, Radius, CapsuleRot, Color, bPersistentLines, LifeTime, DepthPriority)
```

<a id="sym-1330995"></a>

## DrawDebugSweptBox

Source/Runtime/Engine/Private/KismetTraceUtils.cpp, строка 88 · function

```
void DrawDebugSweptBox(const UWorld * InWorld,FVector const & Start,FVector const & End,FRotator const & Orientation,FVector const & HalfSize,FColor const & Color,bool bPersistentLines,float LifeTime,uint8 DepthPriority)
```

AST · строки 88–114

```
90 Объявляет — FVector const TraceVec = End - Start;
91 Объявляет — float const Dist = TraceVec.Size();
93 Объявляет — FVector const Center = Start + TraceVec * 0.5f;
95 Объявляет — FQuat const CapsuleRot = Orientation.Quaternion();
96 Вызывает ::DrawDebugBox(InWorld, Start, HalfSize, CapsuleRot, Color, bPersistentLines, LifeTime, DepthPriority)
99 Объявляет — FVector Vertices[8];
100 Записывает в Vertices[0] значение Start + CapsuleRot.RotateVector(FVector(-HalfSize.X, -HalfSize.Y, -HalfSize.Z))
101 Записывает в Vertices[1] значение Start + CapsuleRot.RotateVector(FVector(-HalfSize.X, HalfSize.Y, -HalfSize.Z))
102 Записывает в Vertices[2] значение Start + CapsuleRot.RotateVector(FVector(-HalfSize.X, -HalfSize.Y, HalfSize.Z))
103 Записывает в Vertices[3] значение Start + CapsuleRot.RotateVector(FVector(-HalfSize.X, HalfSize.Y, HalfSize.Z))
104 Записывает в Vertices[4] значение Start + CapsuleRot.RotateVector(FVector(HalfSize.X, -HalfSize.Y, -HalfSize.Z))
105 Записывает в Vertices[5] значение Start + CapsuleRot.RotateVector(FVector(HalfSize.X, HalfSize.Y, -HalfSize.Z))
106 Записывает в Vertices[6] значение Start + CapsuleRot.RotateVector(FVector(HalfSize.X, -HalfSize.Y, HalfSize.Z))
107 Записывает в Vertices[7] значение Start + CapsuleRot.RotateVector(FVector(HalfSize.X, HalfSize.Y, HalfSize.Z))
108 Цикл — for (int32 VertexIdx = 0; VertexIdx < 8; ++VertexIdx)
110   Вызывает ::DrawDebugLine(InWorld, Vertices[VertexIdx], Vertices[VertexIdx] + TraceVec, Color, bPersistentLines, LifeTime, DepthPriority)
113 Вызывает ::DrawDebugBox(InWorld, End, HalfSize, CapsuleRot, Color, bPersistentLines, LifeTime, DepthPriority)
```

<a id="sym-1330996"></a>

## DrawDebugLineTraceSingle

Source/Runtime/Engine/Private/KismetTraceUtils.cpp, строка 117 · function

```
void DrawDebugLineTraceSingle(const UWorld * World,const FVector & Start,const FVector & End,EDrawDebugTrace::Type DrawDebugType,bool bHit,const FHitResult & OutHit,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 117–138

```
119 Если (DrawDebugType != EDrawDebugTrace::None)
121   Объявляет — bool bPersistent = DrawDebugType == EDrawDebugTrace::Persistent;
122   Объявляет — float LifeTime = (DrawDebugType == EDrawDebugTrace::ForDuration) ? DrawTime : 0.f;
125   Если (bHit && OutHit.bBlockingHit)
128     Вызывает ::DrawDebugLine(World, Start, OutHit.ImpactPoint, TraceColor.ToFColor(true), bPersistent, LifeTime)
129     Вызывает ::DrawDebugLine(World, OutHit.ImpactPoint, End, TraceHitColor.ToFColor(true), bPersistent, LifeTime)
130     Вызывает ::DrawDebugPoint(World, OutHit.ImpactPoint, KISMET_TRACE_DEBUG_IMPACTPOINT_SIZE, TraceColor.ToFColor(true), bPersistent, LifeTime)
132   Иначе
135     Вызывает ::DrawDebugLine(World, Start, End, TraceColor.ToFColor(true), bPersistent, LifeTime)
```

<a id="sym-1330997"></a>

## DrawDebugLineTraceMulti

Source/Runtime/Engine/Private/KismetTraceUtils.cpp, строка 141 · function

```
void DrawDebugLineTraceMulti(const UWorld * World,const FVector & Start,const FVector & End,EDrawDebugTrace::Type DrawDebugType,bool bHit,const TArray<FHitResult> & OutHits,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 141–169

```
143 Если (DrawDebugType != EDrawDebugTrace::None)
145   Объявляет — bool bPersistent = DrawDebugType == EDrawDebugTrace::Persistent;
146   Объявляет — float LifeTime = (DrawDebugType == EDrawDebugTrace::ForDuration) ? DrawTime : 0.f;
149   Если (bHit && OutHits.Last().bBlockingHit)
152     Объявляет — FVector const BlockingHitPoint = OutHits.Last().ImpactPoint;
153     Вызывает ::DrawDebugLine(World, Start, BlockingHitPoint, TraceColor.ToFColor(true), bPersistent, LifeTime)
154     Вызывает ::DrawDebugLine(World, BlockingHitPoint, End, TraceHitColor.ToFColor(true), bPersistent, LifeTime)
156   Иначе
159     Вызывает ::DrawDebugLine(World, Start, End, TraceColor.ToFColor(true), bPersistent, LifeTime)
163   Цикл — for (int32 HitIdx = 0; HitIdx < OutHits.Num(); ++HitIdx)
165     Объявляет — FHitResult const& Hit = OutHits[HitIdx];
166     Вызывает ::DrawDebugPoint(World, Hit.ImpactPoint, KISMET_TRACE_DEBUG_IMPACTPOINT_SIZE, (Hit.bBlockingHit ? TraceColor.ToFColor(true) : TraceHitColor.ToFColor(true)), bPersistent, LifeTime)
```

<a id="sym-1330998"></a>

## DrawDebugBoxTraceSingle

Source/Runtime/Engine/Private/KismetTraceUtils.cpp, строка 171 · function

```
void DrawDebugBoxTraceSingle(const UWorld * World,const FVector & Start,const FVector & End,const FVector HalfSize,const FRotator Orientation,EDrawDebugTrace::Type DrawDebugType,bool bHit,const FHitResult & OutHit,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 171–191

```
173 Если (DrawDebugType != EDrawDebugTrace::None && (World != nullptr))
175   Объявляет — bool bPersistent = DrawDebugType == EDrawDebugTrace::Persistent;
176   Объявляет — float LifeTime = (DrawDebugType == EDrawDebugTrace::ForDuration) ? DrawTime : 0.f;
178   Если (bHit && OutHit.bBlockingHit)
181     Вызывает ::DrawDebugSweptBox(World, Start, OutHit.Location, Orientation, HalfSize, TraceColor.ToFColor(true), bPersistent, LifeTime)
182     Вызывает ::DrawDebugSweptBox(World, OutHit.Location, End, Orientation, HalfSize, TraceHitColor.ToFColor(true), bPersistent, LifeTime)
183     Вызывает ::DrawDebugPoint(World, OutHit.ImpactPoint, KISMET_TRACE_DEBUG_IMPACTPOINT_SIZE, TraceColor.ToFColor(true), bPersistent, LifeTime)
185   Иначе
188     Вызывает ::DrawDebugSweptBox(World, Start, End, Orientation, HalfSize, TraceColor.ToFColor(true), bPersistent, LifeTime)
```

<a id="sym-1330999"></a>

## DrawDebugBoxTraceMulti

Source/Runtime/Engine/Private/KismetTraceUtils.cpp, строка 193 · function

```
void DrawDebugBoxTraceMulti(const UWorld * World,const FVector & Start,const FVector & End,const FVector HalfSize,const FRotator Orientation,EDrawDebugTrace::Type DrawDebugType,bool bHit,const TArray<FHitResult> & OutHits,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 193–220

```
195 Если (DrawDebugType != EDrawDebugTrace::None && (World != nullptr))
197   Объявляет — bool bPersistent = DrawDebugType == EDrawDebugTrace::Persistent;
198   Объявляет — float LifeTime = (DrawDebugType == EDrawDebugTrace::ForDuration) ? DrawTime : 0.f;
200   Если (bHit && OutHits.Last().bBlockingHit)
203     Объявляет — FVector const BlockingHitPoint = OutHits.Last().Location;
204     Вызывает ::DrawDebugSweptBox(World, Start, BlockingHitPoint, Orientation, HalfSize, TraceColor.ToFColor(true), bPersistent, LifeTime)
205     Вызывает ::DrawDebugSweptBox(World, BlockingHitPoint, End, Orientation, HalfSize, TraceHitColor.ToFColor(true), bPersistent, LifeTime)
207   Иначе
210     Вызывает ::DrawDebugSweptBox(World, Start, End, Orientation, HalfSize, TraceColor.ToFColor(true), bPersistent, LifeTime)
214   Цикл — for (int32 HitIdx = 0; HitIdx < OutHits.Num(); ++HitIdx)
216     Объявляет — FHitResult const& Hit = OutHits[HitIdx];
217     Вызывает ::DrawDebugPoint(World, Hit.ImpactPoint, KISMET_TRACE_DEBUG_IMPACTPOINT_SIZE, (Hit.bBlockingHit ? TraceColor.ToFColor(true) : TraceHitColor.ToFColor(true)), bPersistent, LifeTime)
```

<a id="sym-1331000"></a>

## DrawDebugSphereTraceSingle

Source/Runtime/Engine/Private/KismetTraceUtils.cpp, строка 222 · function

```
void DrawDebugSphereTraceSingle(const UWorld * World,const FVector & Start,const FVector & End,float Radius,EDrawDebugTrace::Type DrawDebugType,bool bHit,const FHitResult & OutHit,FLinearColor TraceColor,FLinearColor TraceHitColor,float DrawTime)
```

AST · строки 222–242

```
224 Если (DrawDebugType != EDrawDebugTrace::None)
226   Объявляет — bool bPersistent = DrawDebugType == EDrawDebugTrace::Persistent;
227   Объявляет — float LifeTime = (DrawDebugType == EDrawDebugTrace::ForDuration) ? DrawTime : 0.f;
229   Если (bHit && OutHit.bBlockingHit)
232     Вызывает ::DrawDebugSweptSphere(World, Start, OutHit.Location, Radius, TraceColor.ToFColor(true), bPersistent, LifeTime)
233     Вызывает ::DrawDebugSweptSphere(World, OutHit.Location, End, Radius, TraceHitColor.ToFColor(true), bPersistent, LifeTime)
234     Вызывает ::DrawDebugPoint(World, OutHit.ImpactPoint, KISMET_TRACE_DEBUG_IMPACTPOINT_SIZE, TraceColor.ToFColor(true), bPersistent, LifeTime)
236   Иначе
239     Вызывает ::DrawDebugSweptSphere(World, Start, End, Radius, TraceColor.ToFColor(true), bPersistent, LifeTime)
```

