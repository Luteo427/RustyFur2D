# Записи 226001–227000

[По модулям](README.md) · [Предыдущий том](symbols-0226.md) · [Следующий том](symbols-0228.md)

<a id="sym-226001"></a>

## UAnimGraphNode_StageCoachWheelController::UAnimGraphNode_StageCoachWheelController

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Private/AnimGraphNode_StageCoachWheelController.cpp, строка 12 · function

```
UAnimGraphNode_StageCoachWheelController::UAnimGraphNode_StageCoachWheelController(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-226002"></a>

## UAnimGraphNode_StageCoachWheelController::GetControllerDescription

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Private/AnimGraphNode_StageCoachWheelController.cpp, строка 17 · function

```
FText UAnimGraphNode_StageCoachWheelController::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_StagecoachEffectWheelController", "Stagecoach Effect Wheel Controller for ChaosWheeledVehicle". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает LOCTEXT("AnimGraphNode_StagecoachEffectWheelController", "Stagecoach Effect Wheel Controller for ChaosWheeledVehicle")
```

<a id="sym-226003"></a>

## UAnimGraphNode_StageCoachWheelController::GetTooltipText

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Private/AnimGraphNode_StageCoachWheelController.cpp, строка 22 · function

```
FText UAnimGraphNode_StageCoachWheelController::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_StagecoachEffectWheelController_Tooltip", "This alters the wheel transform based on set up in Wheeled Vehicle. This only works when the owner is ChaosWheeledVehicle.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("AnimGraphNode_StagecoachEffectWheelController_Tooltip", "This alters the wheel transform based on set up in Wheeled Vehicle. This only works when the owner is ChaosWheeledVehicle.")
```

<a id="sym-226004"></a>

## UAnimGraphNode_StageCoachWheelController::GetNodeTitle

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Private/AnimGraphNode_StageCoachWheelController.cpp, строка 27 · function

```
FText UAnimGraphNode_StageCoachWheelController::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 27–42

```
29 Объявляет — FText NodeTitle;
30 Если (TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle)
32   Записывает в NodeTitle значение GetControllerDescription()
34 Иначе
39   Записывает в NodeTitle значение FText(LOCTEXT("AnimGraphNode_StagecoachWheelController_Title", "Stagecoach Effect Wheel Controller"))
41 Возвращает NodeTitle
```

<a id="sym-226005"></a>

## UAnimGraphNode_StageCoachWheelController::ValidateAnimNodePostCompile

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Private/AnimGraphNode_StageCoachWheelController.cpp, строка 44 · function

```
void UAnimGraphNode_StageCoachWheelController::ValidateAnimNodePostCompile(class FCompilerResultsLog & MessageLog,class UAnimBlueprintGeneratedClass * CompiledClass,int32 CompiledNodeIndex)
```

AST · строки 44–51

```
47 Если ( CompiledClass->IsChildOf(UVehicleAnimationInstance::StaticClass()) == false )
49   Вызывает MessageLog.Error(TEXT("@@ is only allowed in VehicleAnimInstance. If this is for vehicle, please change parent to be VehicleAnimInstance (Reparent Class)."), this)
```

<a id="sym-226006"></a>

## UAnimGraphNode_StageCoachWheelController::IsCompatibleWithGraph

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Private/AnimGraphNode_StageCoachWheelController.cpp, строка 53 · function

```
bool UAnimGraphNode_StageCoachWheelController::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

AST · строки 53–57

```
55 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(TargetGraph);
56 Возвращает (Blueprint != nullptr) && Blueprint->ParentClass->IsChildOf<UVehicleAnimationInstance>() && Super::IsCompatibleWithGraph(TargetGraph)
```

<a id="sym-226007"></a>

## UAnimGraphNode_WheelController::UAnimGraphNode_WheelController

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Private/AnimGraphNode_WheelController.cpp, строка 12 · function

```
UAnimGraphNode_WheelController::UAnimGraphNode_WheelController(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–15

```
13 Инициализирует — : Super(ObjectInitializer)
14 Пустое тело функции.
```

<a id="sym-226008"></a>

## UAnimGraphNode_WheelController::GetControllerDescription

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Private/AnimGraphNode_WheelController.cpp, строка 17 · function

```
FText UAnimGraphNode_WheelController::GetControllerDescription() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_WheelController", "Wheel Controller for WheeledVehicle". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает LOCTEXT("AnimGraphNode_WheelController", "Wheel Controller for WheeledVehicle")
```

<a id="sym-226009"></a>

## UAnimGraphNode_WheelController::GetTooltipText

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Private/AnimGraphNode_WheelController.cpp, строка 22 · function

```
FText UAnimGraphNode_WheelController::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "AnimGraphNode_WheelController_Tooltip", "This alters the wheel transform based on set up in Wheeled Vehicle. This only works when the owner is WheeledVehicle.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает LOCTEXT("AnimGraphNode_WheelController_Tooltip", "This alters the wheel transform based on set up in Wheeled Vehicle. This only works when the owner is WheeledVehicle.")
```

<a id="sym-226010"></a>

## UAnimGraphNode_WheelController::GetNodeTitle

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Private/AnimGraphNode_WheelController.cpp, строка 27 · function

```
FText UAnimGraphNode_WheelController::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 27–42

```
29 Объявляет — FText NodeTitle;
30 Если (TitleType == ENodeTitleType::ListView || TitleType == ENodeTitleType::MenuTitle)
32   Записывает в NodeTitle значение GetControllerDescription()
34 Иначе
39   Записывает в NodeTitle значение FText(LOCTEXT("AnimGraphNode_WheelController_Title", "Wheel Controller"))
41 Возвращает NodeTitle
```

<a id="sym-226011"></a>

## UAnimGraphNode_WheelController::ValidateAnimNodePostCompile

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Private/AnimGraphNode_WheelController.cpp, строка 44 · function

```
void UAnimGraphNode_WheelController::ValidateAnimNodePostCompile(class FCompilerResultsLog & MessageLog,class UAnimBlueprintGeneratedClass * CompiledClass,int32 CompiledNodeIndex)
```

AST · строки 44–51

```
47 Если ( CompiledClass->IsChildOf(UVehicleAnimationInstance::StaticClass()) == false )
49   Вызывает MessageLog.Error(TEXT("@@ is only allowwed in VehicleAnimInstance. If this is for vehicle, please change parent to be VehicleAnimInstance (Reparent Class)."), this)
```

<a id="sym-226012"></a>

## UAnimGraphNode_WheelController::IsCompatibleWithGraph

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Private/AnimGraphNode_WheelController.cpp, строка 53 · function

```
bool UAnimGraphNode_WheelController::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

AST · строки 53–57

```
55 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(TargetGraph);
56 Возвращает (Blueprint != nullptr) && Blueprint->ParentClass->IsChildOf<UVehicleAnimationInstance>() && Super::IsCompatibleWithGraph(TargetGraph)
```

<a id="sym-226013"></a>

## FAssetTypeActions_ChaosVehicles::GetSupportedClass

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Private/AssetTypeActions_ChaosVehicles.cpp, строка 11 · function

```
UClass * FAssetTypeActions_ChaosVehicles::GetSupportedClass() const
```

Возвращает результат UChaosVehicles::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает UChaosVehicles::StaticClass()
```

<a id="sym-226014"></a>

## FAssetTypeActions_ChaosVehicles::GetThumbnailInfo

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Private/AssetTypeActions_ChaosVehicles.cpp, строка 16 · function

```
UThumbnailInfo * FAssetTypeActions_ChaosVehicles::GetThumbnailInfo(UObject * Asset) const
```

AST · строки 16–20

```
18 Объявляет — UChaosVehicles* ChaosVehicles = CastChecked<UChaosVehicles>(Asset);
19 Возвращает NewObject<USceneThumbnailInfo>(ChaosVehicles, NAME_None, RF_Transactional)
```

<a id="sym-226015"></a>

## FAssetTypeActions_ChaosVehicles::GetActions

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Private/AssetTypeActions_ChaosVehicles.cpp, строка 22 · function

```
void FAssetTypeActions_ChaosVehicles::GetActions(const TArray<UObject * > & InObjects,FToolMenuSection & Section)
```

Передаёт управление FAssetTypeActions_Base::GetActions с аргументами InObjects, Section. Сам вызов записан как отдельная инструкция.

AST · строки 22–25

```
24 Вызывает FAssetTypeActions_Base::GetActions(InObjects, Section)
```

<a id="sym-226016"></a>

## FAssetTypeActions_ChaosVehicles::OpenAssetEditor

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Private/AssetTypeActions_ChaosVehicles.cpp, строка 27 · function

```
void FAssetTypeActions_ChaosVehicles::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<IToolkitHost> EditWithinLevelEditor)
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-226017"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Private/ChaosVehiclesEditorCommands.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(UFEC_Log,NoLogging,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-226018"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Private/ChaosVehiclesEditorPlugin.cpp, строка 20 · function

```
IMPLEMENT_MODULE(IChaosVehiclesEditorPlugin,ChaosVehiclesEditor)
```

Границы Ctags · строки 20–40

```
27 Вызывает FChaosVehiclesEditorStyle::Get()
29 Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
30 Объявляет — IAssetTools& AssetTools = AssetToolsModule.Get();
31 Записывает в AssetTypeActions_ChaosVehicles значение new FAssetTypeActions_ChaosVehicles()
32 Вызывает AssetTools.RegisterAssetTypeActions(MakeShareable(AssetTypeActions_ChaosVehicles))
34 Если (GIsEditor && !IsRunningCommandlet())
39 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
```

<a id="sym-226019"></a>

## IChaosVehiclesEditorPlugin::ShutdownModule

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Private/ChaosVehiclesEditorPlugin.cpp, строка 43 · function

```
void IChaosVehiclesEditorPlugin::ShutdownModule()
```

AST · строки 43–58

```
48 Если (UObjectInitialized())
50   Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
51   Объявляет — IAssetTools& AssetTools = AssetToolsModule.Get();
52   Вызывает AssetTools.UnregisterAssetTypeActions(AssetTypeActions_ChaosVehicles->AsShared())
56 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
57 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("ChaosDebugSubstepControl")
```

<a id="sym-226020"></a>

## FChaosVehiclesEditorStyle::FChaosVehiclesEditorStyle

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Private/ChaosVehiclesEditorStyle.h, строка 11 · function

```
FChaosVehiclesEditorStyle::FChaosVehiclesEditorStyle()
```

AST · строки 11–24

```
11 Инициализирует — : FSlateStyleSet("ChaosVehiclesEditorStyle")
13 Объявляет — const FVector2D Icon16x16(16.f, 16.f);
14 Объявляет — const FVector2D Icon64x64(64.f, 64.f);
16 Ветка препроцессора — #if !IS_MONOLITHIC
17   Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Experimental/ChaosVehiclesPlugin/Resources"))
20 Вызывает Set("ClassIcon.ChaosVehicles", new IMAGE_BRUSH("ChaosVehicles_16x", Icon16x16))
21 Вызывает Set("ClassThumbnail.ChaosVehicles", new IMAGE_BRUSH("ChaosVehicles_64x", Icon64x64))
23 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-226021"></a>

## FChaosVehiclesEditorStyle::~FChaosVehiclesEditorStyle

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Private/ChaosVehiclesEditorStyle.h, строка 26 · function

```
FChaosVehiclesEditorStyle::~FChaosVehiclesEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-226022"></a>

## FChaosVehiclesEditorStyle::Get

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Private/ChaosVehiclesEditorStyle.h, строка 33 · function

```
FChaosVehiclesEditorStyle & FChaosVehiclesEditorStyle::Get()
```

Границы Ctags · строки 33–40

```
35 Если (!Singleton.IsSet())
37   Вызывает Singleton.Emplace()
39 Возвращает Singleton.GetValue()
```

<a id="sym-226023"></a>

## FChaosVehiclesEditorStyle::Destroy

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Private/ChaosVehiclesEditorStyle.h, строка 42 · function

```
void FChaosVehiclesEditorStyle::Destroy()
```

Передаёт управление Singleton.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 42–45

```
44 Вызывает Singleton.Reset()
```

<a id="sym-226024"></a>

## UAnimGraphNode_StageCoachWheelController::GetNodeTitle

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Public/AnimGraphNode_StageCoachWheelController.h, строка 23 · prototype

```
FText UAnimGraphNode_StageCoachWheelController::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226004)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-226025"></a>

## UAnimGraphNode_StageCoachWheelController::GetTooltipText

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Public/AnimGraphNode_StageCoachWheelController.h, строка 24 · prototype

```
FText UAnimGraphNode_StageCoachWheelController::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226003)

<a id="sym-226026"></a>

## UAnimGraphNode_StageCoachWheelController::ValidateAnimNodePostCompile

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Public/AnimGraphNode_StageCoachWheelController.h, строка 26 · prototype

```
void UAnimGraphNode_StageCoachWheelController::ValidateAnimNodePostCompile(class FCompilerResultsLog & MessageLog,class UAnimBlueprintGeneratedClass * CompiledClass,int32 CompiledNodeIndex)
```

[Разбор связанной реализации](symbols-0227.md#sym-226005)

Комментарий исходника

```
validate if this is within VehicleAnimInstance
```

<a id="sym-226027"></a>

## UAnimGraphNode_StageCoachWheelController::IsCompatibleWithGraph

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Public/AnimGraphNode_StageCoachWheelController.h, строка 27 · prototype

```
bool UAnimGraphNode_StageCoachWheelController::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226006)

<a id="sym-226028"></a>

## UAnimGraphNode_StageCoachWheelController::GetControllerDescription

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Public/AnimGraphNode_StageCoachWheelController.h, строка 32 · prototype

```
FText UAnimGraphNode_StageCoachWheelController::GetControllerDescription() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226002)

Комментарий исходника

```
UAnimGraphNode_SkeletalControlBase interface
```

<a id="sym-226029"></a>

## UAnimGraphNode_StageCoachWheelController::GetNode

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Public/AnimGraphNode_StageCoachWheelController.h, строка 33 · function

```
const FAnimNode_SkeletalControlBase * UAnimGraphNode_StageCoachWheelController::GetNode() const
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 33–33

```
33 Возвращает &Node
```

<a id="sym-226030"></a>

## UAnimGraphNode_WheelController::GetNodeTitle

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Public/AnimGraphNode_WheelController.h, строка 23 · prototype

```
FText UAnimGraphNode_WheelController::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226010)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-226031"></a>

## UAnimGraphNode_WheelController::GetTooltipText

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Public/AnimGraphNode_WheelController.h, строка 24 · prototype

```
FText UAnimGraphNode_WheelController::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226009)

<a id="sym-226032"></a>

## UAnimGraphNode_WheelController::ValidateAnimNodePostCompile

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Public/AnimGraphNode_WheelController.h, строка 26 · prototype

```
void UAnimGraphNode_WheelController::ValidateAnimNodePostCompile(class FCompilerResultsLog & MessageLog,class UAnimBlueprintGeneratedClass * CompiledClass,int32 CompiledNodeIndex)
```

[Разбор связанной реализации](symbols-0227.md#sym-226011)

Комментарий исходника

```
validate if this is within VehicleAnimInstance
```

<a id="sym-226033"></a>

## UAnimGraphNode_WheelController::IsCompatibleWithGraph

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Public/AnimGraphNode_WheelController.h, строка 27 · prototype

```
bool UAnimGraphNode_WheelController::IsCompatibleWithGraph(const UEdGraph * TargetGraph) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226012)

<a id="sym-226034"></a>

## UAnimGraphNode_WheelController::GetControllerDescription

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Public/AnimGraphNode_WheelController.h, строка 32 · prototype

```
FText UAnimGraphNode_WheelController::GetControllerDescription() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226008)

Комментарий исходника

```
UAnimGraphNode_SkeletalControlBase interface
```

<a id="sym-226035"></a>

## UAnimGraphNode_WheelController::GetNode

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Public/AnimGraphNode_WheelController.h, строка 33 · function

```
const FAnimNode_SkeletalControlBase * UAnimGraphNode_WheelController::GetNode() const
```

Применяет унарный оператор & к Node и возвращает результат.

AST · строки 33–33

```
33 Возвращает &Node
```

<a id="sym-226036"></a>

## FAssetTypeActions_ChaosVehicles::GetName

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Public/AssetTypeActions_ChaosVehicles.h, строка 13 · function

```
FText FAssetTypeActions_ChaosVehicles::GetName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_ChaosVehicles", "Chaos Vehicles". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–13

```
13 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_ChaosVehicles", "Chaos Vehicles")
```

<a id="sym-226037"></a>

## FAssetTypeActions_ChaosVehicles::GetActions

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Public/AssetTypeActions_ChaosVehicles.h, строка 14 · prototype

```
void FAssetTypeActions_ChaosVehicles::GetActions(const TArray<UObject * > & InObjects,struct FToolMenuSection & Section)
```

[Разбор связанной реализации](symbols-0227.md#sym-226015)

<a id="sym-226038"></a>

## FAssetTypeActions_ChaosVehicles::GetTypeColor

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Public/AssetTypeActions_ChaosVehicles.h, строка 15 · function

```
FColor FAssetTypeActions_ChaosVehicles::GetTypeColor() const
```

Возвращает результат FColor с аргументами 255, 192, 128. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает FColor(255, 192, 128)
```

<a id="sym-226039"></a>

## FAssetTypeActions_ChaosVehicles::GetSupportedClass

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Public/AssetTypeActions_ChaosVehicles.h, строка 16 · prototype

```
UClass * FAssetTypeActions_ChaosVehicles::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226013)

<a id="sym-226040"></a>

## FAssetTypeActions_ChaosVehicles::OpenAssetEditor

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Public/AssetTypeActions_ChaosVehicles.h, строка 17 · prototype

```
void FAssetTypeActions_ChaosVehicles::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

[Разбор связанной реализации](symbols-0227.md#sym-226016)

<a id="sym-226041"></a>

## FAssetTypeActions_ChaosVehicles::GetCategories

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Public/AssetTypeActions_ChaosVehicles.h, строка 18 · function

```
uint32 FAssetTypeActions_ChaosVehicles::GetCategories()
```

AST · строки 18–18

```
18 Возвращает EAssetTypeCategories::Physics
```

<a id="sym-226042"></a>

## FAssetTypeActions_ChaosVehicles::GetThumbnailInfo

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Public/AssetTypeActions_ChaosVehicles.h, строка 19 · prototype

```
UThumbnailInfo * FAssetTypeActions_ChaosVehicles::GetThumbnailInfo(UObject * Asset) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226014)

<a id="sym-226043"></a>

## IChaosVehiclesEditorPlugin::StartupModule

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Public/ChaosVehiclesEditorPlugin.h, строка 19 · prototype

```
void IChaosVehiclesEditorPlugin::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-226044"></a>

## IChaosVehiclesEditorPlugin::ShutdownModule

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Public/ChaosVehiclesEditorPlugin.h, строка 20 · prototype

```
void IChaosVehiclesEditorPlugin::ShutdownModule()
```

[Разбор связанной реализации](symbols-0227.md#sym-226019)

<a id="sym-226045"></a>

## IChaosVehiclesEditorPlugin::Get

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Public/ChaosVehiclesEditorPlugin.h, строка 29 · function

```
IChaosVehiclesEditorPlugin & IChaosVehiclesEditorPlugin::Get()
```

Границы Ctags · строки 29–32

```
31 Возвращает FModuleManager::LoadModuleChecked< IChaosVehiclesEditorPlugin >( "ChaosVehiclesEditor" )
```

<a id="sym-226046"></a>

## IChaosVehiclesEditorPlugin::IsAvailable

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Public/ChaosVehiclesEditorPlugin.h, строка 39 · function

```
bool IChaosVehiclesEditorPlugin::IsAvailable()
```

AST · строки 39–42

```
41 Возвращает FModuleManager::Get().IsModuleLoaded( "ChaosVehiclesEditor" )
```

<a id="sym-226047"></a>

## IChaosVehiclesEditorPlugin::PhysSceneInit

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Public/ChaosVehiclesEditorPlugin.h, строка 46 · prototype

```
void IChaosVehiclesEditorPlugin::PhysSceneInit(FPhysScene * PhysScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-226048"></a>

## IChaosVehiclesEditorPlugin::PhysSceneTerm

Plugins/Experimental/ChaosVehiclesPlugin/Source/ChaosVehiclesEditor/Public/ChaosVehiclesEditorPlugin.h, строка 47 · prototype

```
void IChaosVehiclesEditorPlugin::PhysSceneTerm(FPhysScene * PhysScene)
```

Реализация для этой записи пока не установлена.

<a id="sym-226049"></a>

## FCharacterAIModule::StartupModule

Plugins/Experimental/CharacterAI/Source/CharacterAI/Private/CharacterAIModule.cpp, строка 13 · function

```
void FCharacterAIModule::StartupModule()
```

Передаёт управление check с аргументами GConfig. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает check(GConfig)
```

<a id="sym-226050"></a>

## FCharacterAIModule::ShutdownModule

Plugins/Experimental/CharacterAI/Source/CharacterAI/Private/CharacterAIModule.cpp, строка 18 · function

```
void FCharacterAIModule::ShutdownModule()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-226051"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/CharacterAI/Source/CharacterAI/Private/CharacterAIModule.cpp, строка 25 · prototype

```
IMPLEMENT_MODULE(FCharacterAIModule,CharacterAI)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-226052"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/CharacterAI/Source/CharacterAI/Private/CharacterAIModule.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY(LogCharacterAI)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-226053"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/CharacterAI/Source/CharacterAI/Private/CharacterAIPrivate.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCharacterAI,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-226054"></a>

## UBaseCharacterFXEditor::Initialize

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditor.cpp, строка 8 · function

```
void UBaseCharacterFXEditor::Initialize(const TArray<TObjectPtr<UObject>> & InObjects,const TSubclassOf<AActor> & InPreviewClass)
```

AST · строки 8–16

```
10 Записывает в OriginalObjectsToEdit значение InObjects
15 Вызывает UAssetEditor::Initialize()
```

<a id="sym-226055"></a>

## UBaseCharacterFXEditor::GetInstanceInterface

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditor.cpp, строка 18 · function

```
IAssetEditorInstance * UBaseCharacterFXEditor::GetInstanceInterface()
```

AST · строки 18–21

```
20 Возвращает ToolkitInstance
```

<a id="sym-226056"></a>

## UBaseCharacterFXEditor::GetObjectsToEdit

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditor.cpp, строка 23 · function

```
void UBaseCharacterFXEditor::GetObjectsToEdit(TArray<UObject * > & OutObjects)
```

AST · строки 23–27

```
25 Вызывает OutObjects.Append(OriginalObjectsToEdit)
26 Вызывает check(OutObjects.Num() > 0)
```

<a id="sym-226057"></a>

## UBaseCharacterFXEditorMode::Enter

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorMode.cpp, строка 19 · function

```
void UBaseCharacterFXEditorMode::Enter()
```

AST · строки 19–26

```
21 Вызывает Super::Enter()
23 Вызывает AddToolTargetFactories()
24 Вызывает RegisterTools()
25 Вызывает ActivateDefaultTool()
```

<a id="sym-226058"></a>

## UBaseCharacterFXEditorMode::Exit

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorMode.cpp, строка 28 · function

```
void UBaseCharacterFXEditorMode::Exit()
```

AST · строки 28–38

```
32 Вызывает GetToolManager()->DeactivateTool(EToolSide::Mouse, EToolShutdownType::Cancel)
34 Вызывает OriginalObjectsToEdit.Reset()
35 Вызывает ToolTargets.Reset()
37 Вызывает Super::Exit()
```

<a id="sym-226059"></a>

## UBaseCharacterFXEditorMode::AcceptActiveToolActionOrTool

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorMode.cpp, строка 41 · function

```
void UBaseCharacterFXEditorMode::AcceptActiveToolActionOrTool()
```

AST · строки 41–59

```
43 Если (GetToolManager()->HasAnyActiveTool())
45   Объявляет — UInteractiveTool* Tool = GetToolManager()->GetActiveTool(EToolSide::Mouse);
46   Объявляет — IInteractiveToolNestedAcceptCancelAPI* CancelAPI = Cast<IInteractiveToolNestedAcceptCancelAPI>(Tool);
47   Если (CancelAPI && CancelAPI->SupportsNestedAcceptCommand() && CancelAPI->CanCurrentlyNestedAccept())
49     Объявляет — bool bAccepted = CancelAPI->ExecuteNestedAcceptCommand();
50     Если (bAccepted)
52       Завершает вызов без значения
57 Объявляет — const EToolShutdownType ShutdownType = GetInteractiveToolsContext()->CanAcceptActiveTool() ? EToolShutdownType::Accept : EToolShutdownType::Completed;
58 Вызывает GetInteractiveToolsContext()->EndTool(ShutdownType)
```

<a id="sym-226060"></a>

## UBaseCharacterFXEditorMode::CancelActiveToolActionOrTool

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorMode.cpp, строка 62 · function

```
void UBaseCharacterFXEditorMode::CancelActiveToolActionOrTool()
```

AST · строки 62–80

```
64 Если (GetToolManager()->HasAnyActiveTool())
66   Объявляет — UInteractiveTool* Tool = GetToolManager()->GetActiveTool(EToolSide::Mouse);
67   Объявляет — IInteractiveToolNestedAcceptCancelAPI* CancelAPI = Cast<IInteractiveToolNestedAcceptCancelAPI>(Tool);
68   Если (CancelAPI && CancelAPI->SupportsNestedCancelCommand() && CancelAPI->CanCurrentlyNestedCancel())
70     Объявляет — bool bCancelled = CancelAPI->ExecuteNestedCancelCommand();
71     Если (bCancelled)
73       Завершает вызов без значения
78 Объявляет — const EToolShutdownType ShutdownType = GetInteractiveToolsContext()->CanCancelActiveTool() ? EToolShutdownType::Cancel : EToolShutdownType::Completed;
79 Вызывает GetInteractiveToolsContext()->EndTool(ShutdownType)
```

<a id="sym-226061"></a>

## UBaseCharacterFXEditorMode::InitializeTargets

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorMode.cpp, строка 82 · function

```
void UBaseCharacterFXEditorMode::InitializeTargets(const TArray<TObjectPtr<UObject>> & AssetsIn)
```

AST · строки 82–87

```
84 Записывает в OriginalObjectsToEdit значение AssetsIn
86 Вызывает CreateToolTargets(AssetsIn)
```

<a id="sym-226062"></a>

## FBaseCharacterFXEditorModeToolkit::FBaseCharacterFXEditorModeToolkit

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeToolkit.cpp, строка 24 · function

```
FBaseCharacterFXEditorModeToolkit::FBaseCharacterFXEditorModeToolkit()
```

AST · строки 24–48

```
31 Операция — SAssignNew(ToolkitWidget, SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(ToolWarningArea, STextBlock) .AutoWrapText(true) .Font(FCoreStyle::GetDefaultFontStyle("Bold", 9)) .ColorAndOpacity(FSlateColor(FLinearColor(0.9f, 0.15f, 0.15f))) //TODO: This probably needs to not be hardcoded .Text(FText::GetEmpty()) .Visibility(EVisibility::Collapsed) ] + SVerticalBox::Slot() [ SAssignNew(ToolDetailsContainer, SBorder) .BorderImage(FAppStyle::GetBrush("NoBorder")) ]
```

<a id="sym-226063"></a>

## FBaseCharacterFXEditorModeToolkit::~FBaseCharacterFXEditorModeToolkit

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeToolkit.cpp, строка 50 · function

```
FBaseCharacterFXEditorModeToolkit::~FBaseCharacterFXEditorModeToolkit()
```

AST · строки 50–62

```
52 Объявляет — UEdMode* Mode = GetScriptableEditorMode().Get();
53 Если (ensure(Mode))
55   Объявляет — UEditorInteractiveToolsContext* Context = Mode->GetInteractiveToolsContext();
56   Если (ensure(Context))
58     Вызывает Context->OnToolNotificationMessage.RemoveAll(this)
59     Вызывает Context->OnToolWarningMessage.RemoveAll(this)
```

<a id="sym-226064"></a>

## FBaseCharacterFXEditorModeToolkit::Init

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeToolkit.cpp, строка 64 · function

```
void FBaseCharacterFXEditorModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

AST · строки 64–164

```
66 Вызывает FModeToolkit::Init(InitToolkitHost, InOwningMode)
69 Вызывает ClearNotification()
70 Вызывает ClearWarning()
71 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext()->OnToolNotificationMessage.AddSP(this, &FBaseCharacterFXEditorModeToolkit::PostNotification)
72 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext()->OnToolWarningMessage.AddSP(this, &FBaseCharacterFXEditorModeToolkit::PostWarning)
75 Вызывает ToolDetailsContainer->SetContent(DetailsView.ToSharedRef())
79 Операция — SAssignNew(ViewportOverlayWidget, SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Bottom) .Padding(FMargin(0.0f, 0.0f, 0.f, 15.f)) [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("EditorViewport.OverlayBrush")) .Padding(8.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(SImage) .Image_Lambda([this] () { return ActiveToolIcon; }) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(FMargin(0.f, 0.f, 8.f, 0.f)) [ SNew(STextBlock) .Text(this, &FBaseCharacterFXEditorModeToolkit::GetActiveToolDisplayName) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.0, 0.f, 2.f, 0.f)) [ SNew(SPrimaryButton) .Text(LOCTEXT("OverlayAccept", "Accept")) .ToolTipText(LOCTEXT("OverlayAcceptTooltip", "Accept/Commit the results of the active Tool [Enter]")) .OnClicked_Lambda([this]() { GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext()->CanAcceptActiveTool(); }) .Visibility_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext()->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed; }) ] +SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0, 0.f, 0.f, 0.f)) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "Button") .TextStyle( FAppStyle::Get(), "DialogButtonText" ) .Text(LOCTEXT("OverlayCancel", "Cancel")) .ToolTipText(LOCTEXT("OverlayCancelTooltip", "Cancel the active Tool [Esc]")) .HAlign(HAlign_Center) .OnClicked_Lambda([this]() { GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Cancel); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCancelActiveTool(); }) .Visibility_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext()->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed; }) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2.0, 0.f, 0.f, 0.f)) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "PrimaryButton") .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(LOCTEXT("OverlayComplete", "Complete")) .ToolTipText(LOCTEXT("OverlayCompleteTooltip", "Exit the active Tool [Enter]")) .HAlign(HAlign_Center) .OnClicked_Lambda([this]() { GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Completed); return FReply::Handled(); }) .IsEnabled_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCompleteActiveTool(); }) .Visibility_Lambda([this]() { return GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCompleteActiveTool() ? EVisibility::Visible : EVisibility::Collapsed; }) ] ] ]
```

<a id="sym-226065"></a>

## FBaseCharacterFXEditorModeToolkit::Init::__anondba658bf0102

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeToolkit.cpp, строка 98 · function

```
FBaseCharacterFXEditorModeToolkit::Init::__anondba658bf0102()
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — [this]
98 Возвращает ActiveToolIcon
```

<a id="sym-226066"></a>

## FBaseCharacterFXEditorModeToolkit::Init::__anondba658bf0202

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeToolkit.cpp, строка 117 · function

```
FBaseCharacterFXEditorModeToolkit::Init::__anondba658bf0202()
```

Лямбда AST · строки 117–120

```
117 Захват лямбды — [this]
118 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Accept)
119 Возвращает FReply::Handled()
```

<a id="sym-226067"></a>

## FBaseCharacterFXEditorModeToolkit::Init::__anondba658bf0302

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeToolkit.cpp, строка 121 · function

```
FBaseCharacterFXEditorModeToolkit::Init::__anondba658bf0302()
```

Лямбда AST · строки 121–121

```
121 Захват лямбды — [this]
121 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->CanAcceptActiveTool()
```

<a id="sym-226068"></a>

## FBaseCharacterFXEditorModeToolkit::Init::__anondba658bf0402

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeToolkit.cpp, строка 122 · function

```
FBaseCharacterFXEditorModeToolkit::Init::__anondba658bf0402()
```

Лямбда AST · строки 122–122

```
122 Захват лямбды — [this]
122 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-226069"></a>

## FBaseCharacterFXEditorModeToolkit::Init::__anondba658bf0502

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeToolkit.cpp, строка 135 · function

```
FBaseCharacterFXEditorModeToolkit::Init::__anondba658bf0502()
```

Лямбда AST · строки 135–138

```
135 Захват лямбды — [this]
136 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Cancel)
137 Возвращает FReply::Handled()
```

<a id="sym-226070"></a>

## FBaseCharacterFXEditorModeToolkit::Init::__anondba658bf0602

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeToolkit.cpp, строка 139 · function

```
FBaseCharacterFXEditorModeToolkit::Init::__anondba658bf0602()
```

Лямбда AST · строки 139–139

```
139 Захват лямбды — [this]
139 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCancelActiveTool()
```

<a id="sym-226071"></a>

## FBaseCharacterFXEditorModeToolkit::Init::__anondba658bf0702

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeToolkit.cpp, строка 140 · function

```
FBaseCharacterFXEditorModeToolkit::Init::__anondba658bf0702()
```

Лямбда AST · строки 140–140

```
140 Захват лямбды — [this]
140 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->ActiveToolHasAccept() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-226072"></a>

## FBaseCharacterFXEditorModeToolkit::Init::__anondba658bf0802

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeToolkit.cpp, строка 153 · function

```
FBaseCharacterFXEditorModeToolkit::Init::__anondba658bf0802()
```

Лямбда AST · строки 153–156

```
153 Захват лямбды — [this]
154 Вызывает GetScriptableEditorMode()->GetInteractiveToolsContext()->EndTool(EToolShutdownType::Completed)
155 Возвращает FReply::Handled()
```

<a id="sym-226073"></a>

## FBaseCharacterFXEditorModeToolkit::Init::__anondba658bf0902

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeToolkit.cpp, строка 157 · function

```
FBaseCharacterFXEditorModeToolkit::Init::__anondba658bf0902()
```

Лямбда AST · строки 157–159

```
157 Захват лямбды — [this]
158 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCompleteActiveTool()
```

<a id="sym-226074"></a>

## FBaseCharacterFXEditorModeToolkit::Init::__anondba658bf0a02

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeToolkit.cpp, строка 160 · function

```
FBaseCharacterFXEditorModeToolkit::Init::__anondba658bf0a02()
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — [this]
160 Возвращает GetScriptableEditorMode()->GetInteractiveToolsContext()->CanCompleteActiveTool() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-226075"></a>

## FBaseCharacterFXEditorModeToolkit::UpdateActiveToolProperties

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeToolkit.cpp, строка 166 · function

```
void FBaseCharacterFXEditorModeToolkit::UpdateActiveToolProperties()
```

AST · строки 166–173

```
168 Объявляет — UInteractiveTool* CurTool = GetScriptableEditorMode()->GetToolManager()->GetActiveTool(EToolSide::Left);
169 Если (CurTool != nullptr)
171   Вызывает DetailsView->SetObjects(CurTool->GetToolProperties(true))
```

<a id="sym-226076"></a>

## FBaseCharacterFXEditorModeToolkit::InvalidateCachedDetailPanelState

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeToolkit.cpp, строка 175 · function

```
void FBaseCharacterFXEditorModeToolkit::InvalidateCachedDetailPanelState(UObject * ChangedObject)
```

Передаёт управление DetailsView->InvalidateCachedState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает DetailsView->InvalidateCachedState()
```

<a id="sym-226077"></a>

## FBaseCharacterFXEditorModeToolkit::OnToolStarted

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeToolkit.cpp, строка 180 · function

```
void FBaseCharacterFXEditorModeToolkit::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 180–196

```
182 Вызывает FModeToolkit::OnToolStarted(Manager, Tool)
184 Объявляет — UInteractiveTool* CurTool = GetScriptableEditorMode()->GetToolManager()->GetActiveTool(EToolSide::Left);
185 Вызывает CurTool->OnPropertySetsModified.AddSP(this, &FBaseCharacterFXEditorModeToolkit::UpdateActiveToolProperties)
186 Вызывает CurTool->OnPropertyModifiedDirectlyByTool.AddSP(this, &FBaseCharacterFXEditorModeToolkit::InvalidateCachedDetailPanelState)
188 Записывает в ActiveToolName значение Tool->GetToolInfo().ToolDisplayName
190 Объявляет — FString ActiveToolIdentifier = GetScriptableEditorMode()->GetToolManager()->GetActiveToolName(EToolSide::Mouse);
191 Вызывает ActiveToolIdentifier.InsertAt(0, ".")
193 Записывает в ActiveToolIcon значение GetActiveToolIcon(ActiveToolIdentifier)
195 Вызывает GetToolkitHost()->AddViewportOverlayWidget(ViewportOverlayWidget.ToSharedRef())
```

<a id="sym-226078"></a>

## FBaseCharacterFXEditorModeToolkit::OnToolEnded

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeToolkit.cpp, строка 198 · function

```
void FBaseCharacterFXEditorModeToolkit::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

AST · строки 198–217

```
200 Вызывает FModeToolkit::OnToolEnded(Manager, Tool)
202 Записывает в ActiveToolName значение FText::GetEmpty()
203 Вызывает ClearNotification()
204 Вызывает ClearWarning()
206 Если (IsHosted())
208   Вызывает GetToolkitHost()->RemoveViewportOverlayWidget(ViewportOverlayWidget.ToSharedRef())
211 Объявляет — UInteractiveTool* CurTool = GetScriptableEditorMode()->GetToolManager()->GetActiveTool(EToolSide::Left);
212 Если (CurTool)
214   Вызывает CurTool->OnPropertySetsModified.RemoveAll(this)
215   Вызывает CurTool->OnPropertyModifiedDirectlyByTool.RemoveAll(this)
```

<a id="sym-226079"></a>

## FBaseCharacterFXEditorModeToolkit::GetToolPaletteNames

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeToolkit.cpp, строка 223 · function

```
void FBaseCharacterFXEditorModeToolkit::GetToolPaletteNames(TArray<FName> & PaletteNames) const
```

Выполняет присваивание PaletteNames из PaletteNames_Standard. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 223–226

```
225 Записывает в PaletteNames значение PaletteNames_Standard
```

<a id="sym-226080"></a>

## FBaseCharacterFXEditorModeToolkit::GetToolPaletteDisplayName

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeToolkit.cpp, строка 228 · function

```
FText FBaseCharacterFXEditorModeToolkit::GetToolPaletteDisplayName(FName Palette) const
```

Возвращает результат FText::FromName с аргументами Palette. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает FText::FromName(Palette)
```

<a id="sym-226081"></a>

## FBaseCharacterFXEditorModeToolkit::PostNotification

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeToolkit.cpp, строка 234 · function

```
void FBaseCharacterFXEditorModeToolkit::PostNotification(const FText & Message)
```

AST · строки 234–243

```
236 Вызывает ClearNotification()
238 Если (ModeUILayer.IsValid())
240   Объявляет — TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
241   Записывает в ActiveToolMessageHandle значение GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->PushStatusBarMessage(ModeUILayerPtr->GetStatusBarName(), Message)
```

<a id="sym-226082"></a>

## FBaseCharacterFXEditorModeToolkit::ClearNotification

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeToolkit.cpp, строка 245 · function

```
void FBaseCharacterFXEditorModeToolkit::ClearNotification()
```

AST · строки 245–253

```
247 Если (ModeUILayer.IsValid())
249   Объявляет — TSharedPtr<FAssetEditorModeUILayer> ModeUILayerPtr = ModeUILayer.Pin();
250   Вызывает GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->PopStatusBarMessage(ModeUILayerPtr->GetStatusBarName(), ActiveToolMessageHandle)
252 Вызывает ActiveToolMessageHandle.Reset()
```

<a id="sym-226083"></a>

## FBaseCharacterFXEditorModeToolkit::PostWarning

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeToolkit.cpp, строка 255 · function

```
void FBaseCharacterFXEditorModeToolkit::PostWarning(const FText & Message)
```

AST · строки 255–266

```
257 Если (Message.IsEmpty())
259   Вызывает ClearWarning()
261 Иначе
263   Вызывает ToolWarningArea->SetText(Message)
264   Вызывает ToolWarningArea->SetVisibility(EVisibility::Visible)
```

<a id="sym-226084"></a>

## FBaseCharacterFXEditorModeToolkit::ClearWarning

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeToolkit.cpp, строка 268 · function

```
void FBaseCharacterFXEditorModeToolkit::ClearWarning()
```

AST · строки 268–272

```
270 Вызывает ToolWarningArea->SetText(FText())
271 Вызывает ToolWarningArea->SetVisibility(EVisibility::Collapsed)
```

<a id="sym-226085"></a>

## FBaseCharacterFXEditorModeUILayer::FBaseCharacterFXEditorModeUILayer

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeUILayer.cpp, строка 12 · function

```
FBaseCharacterFXEditorModeUILayer::FBaseCharacterFXEditorModeUILayer(const IToolkitHost * InToolkitHost)
```

AST · строки 12–14

```
12 Инициализирует — : FAssetEditorModeUILayer(InToolkitHost)
14 Пустое тело функции.
```

<a id="sym-226086"></a>

## FBaseCharacterFXEditorModeUILayer::OnToolkitHostingStarted

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeUILayer.cpp, строка 16 · function

```
void FBaseCharacterFXEditorModeUILayer::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

AST · строки 16–27

```
18 Если (!Toolkit->IsAssetEditor())
20   Вызывает FAssetEditorModeUILayer::OnToolkitHostingStarted(Toolkit)
21   Записывает в HostedToolkit значение Toolkit
22   Вызывает Toolkit->SetModeUILayer(SharedThis(this))
23   Вызывает Toolkit->RegisterTabSpawners(ToolkitHost->GetTabManager().ToSharedRef())
24   Вызывает RegisterModeTabSpawners()
25   Вызывает OnToolkitHostReadyForUI.ExecuteIfBound()
```

<a id="sym-226087"></a>

## FBaseCharacterFXEditorModeUILayer::OnToolkitHostingFinished

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeUILayer.cpp, строка 29 · function

```
void FBaseCharacterFXEditorModeUILayer::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

AST · строки 29–35

```
31 Если (HostedToolkit.IsValid() && HostedToolkit.Pin() == Toolkit)
33   Вызывает FAssetEditorModeUILayer::OnToolkitHostingFinished(Toolkit)
```

<a id="sym-226088"></a>

## FBaseCharacterFXEditorModeUILayer::GetModeMenuCategory

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeUILayer.cpp, строка 37 · function

```
TSharedPtr<FWorkspaceItem> FBaseCharacterFXEditorModeUILayer::GetModeMenuCategory() const
```

AST · строки 37–41

```
39 Вызывает check(CharacterFXEditorMenuCategory)
40 Возвращает CharacterFXEditorMenuCategory
```

<a id="sym-226089"></a>

## FBaseCharacterFXEditorModeUILayer::SetModeMenuCategory

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeUILayer.cpp, строка 43 · function

```
void FBaseCharacterFXEditorModeUILayer::SetModeMenuCategory(TSharedPtr<FWorkspaceItem> MenuCategoryIn)
```

Выполняет присваивание CharacterFXEditorMenuCategory из MenuCategoryIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в CharacterFXEditorMenuCategory значение MenuCategoryIn
```

<a id="sym-226090"></a>

## UBaseCharacterFXEditorUISubsystem::Initialize

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeUILayer.cpp, строка 51 · function

```
void UBaseCharacterFXEditorUISubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 51–59

```
53 Объявляет — FName ConcreteModuleName = GetModuleName();
54 Если (ConcreteModuleName != FName(""))
56   Объявляет — FBaseCharacterFXEditorModule& ConcreteCharacterFXEditorModule = FModuleManager::GetModuleChecked<FBaseCharacterFXEditorModule>(ConcreteModuleName);
57   Вызывает ConcreteCharacterFXEditorModule.OnRegisterLayoutExtensions().AddUObject(this, &UBaseCharacterFXEditorUISubsystem::RegisterLayoutExtensions)
```

<a id="sym-226091"></a>

## UBaseCharacterFXEditorUISubsystem::Deinitialize

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeUILayer.cpp, строка 61 · function

```
void UBaseCharacterFXEditorUISubsystem::Deinitialize()
```

AST · строки 61–69

```
63 Объявляет — FName ConcreteModuleName = GetModuleName();
64 Если (ConcreteModuleName != FName(""))
66   Объявляет — FBaseCharacterFXEditorModule& ConcreteCharacterFXEditorModule = FModuleManager::GetModuleChecked<FBaseCharacterFXEditorModule>(ConcreteModuleName);
67   Вызывает ConcreteCharacterFXEditorModule.OnRegisterLayoutExtensions().RemoveAll(this)
```

<a id="sym-226092"></a>

## UBaseCharacterFXEditorUISubsystem::RegisterLayoutExtensions

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModeUILayer.cpp, строка 71 · function

```
void UBaseCharacterFXEditorUISubsystem::RegisterLayoutExtensions(FLayoutExtender & Extender)
```

AST · строки 71–75

```
73 Объявляет — FTabManager::FTab NewTab(FTabId(UAssetEditorUISubsystem::TopLeftTabID), ETabState::ClosedTab);
74 Вызывает Extender.ExtendStack(UBaseCharacterFXEditorUISubsystem::EditorSidePanelAreaName, ELayoutExtensionPosition::After, NewTab)
```

<a id="sym-226093"></a>

## FBaseCharacterFXEditorModule::StartupModule

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModule.cpp, строка 8 · function

```
void FBaseCharacterFXEditorModule::StartupModule()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-226094"></a>

## FBaseCharacterFXEditorModule::ShutdownModule

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorModule.cpp, строка 12 · function

```
void FBaseCharacterFXEditorModule::ShutdownModule()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-226095"></a>

## FBaseCharacterFXEditorToolkit::FBaseCharacterFXEditorToolkit

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorToolkit.cpp, строка 20 · function

```
FBaseCharacterFXEditorToolkit::FBaseCharacterFXEditorToolkit(UAssetEditor * InOwningAssetEditor,const FName & ModuleName)
```

AST · строки 20–75

```
21 Инициализирует — : FBaseAssetToolkit(InOwningAssetEditor)
31 Записывает в StandaloneDefaultLayout значение FTabManager::NewLayout(FName("CharacterFXEditorLayout1")) ->AddArea ( FTabManager::NewPrimaryArea()->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter()->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->SetExtensionId(UBaseCharacterFXEditorUISubsystem::EditorSidePanelAreaName) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.4f) ->AddTab(ViewportTabID, ETabState::OpenedTab) ->SetExtensionId("ViewportArea") ->SetHideTabWell(true) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab(DetailsTabID, ETabState::OpenedTab) ->SetHideTabWell(true) ) ) )
66 Записывает в LayoutExtender значение MakeShared<FLayoutExtender>()
67 Объявляет — FBaseCharacterFXEditorModule* Module = &FModuleManager::LoadModuleChecked<FBaseCharacterFXEditorModule>(ModuleName);
68 Вызывает Module->OnRegisterLayoutExtensions().Broadcast(*LayoutExtender)
69 Вызывает StandaloneDefaultLayout->ProcessExtensions(*LayoutExtender)
73 Объявляет — FPreviewScene::ConstructionValues SceneArgs;
74 Записывает в ObjectScene значение MakeShared<FAdvancedPreviewScene>(SceneArgs)
```

<a id="sym-226096"></a>

## FBaseCharacterFXEditorToolkit::OnToolkitHostingStarted

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorToolkit.cpp, строка 77 · function

```
void FBaseCharacterFXEditorToolkit::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

Передаёт управление ModeUILayer->OnToolkitHostingStarted с аргументами Toolkit. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает ModeUILayer->OnToolkitHostingStarted(Toolkit)
```

<a id="sym-226097"></a>

## FBaseCharacterFXEditorToolkit::OnToolkitHostingFinished

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorToolkit.cpp, строка 82 · function

```
void FBaseCharacterFXEditorToolkit::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

Передаёт управление ModeUILayer->OnToolkitHostingFinished с аргументами Toolkit. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает ModeUILayer->OnToolkitHostingFinished(Toolkit)
```

<a id="sym-226098"></a>

## FBaseCharacterFXEditorToolkit::OnRequestClose

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorToolkit.cpp, строка 87 · function

```
bool FBaseCharacterFXEditorToolkit::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

AST · строки 87–109

```
94 Объявляет — UBaseCharacterFXEditorMode* EdMode = Cast<UBaseCharacterFXEditorMode>(EditorModeManager->GetActiveScriptableMode(GetEditorModeId()));
95 Если (!EdMode)
99   Возвращает true
106 Вызывает GetEditorModeManager().DeactivateAllModes()
108 Возвращает FAssetEditorToolkit::OnRequestClose(InCloseReason)
```

<a id="sym-226099"></a>

## FBaseCharacterFXEditorToolkit::GetViewportDelegate

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorToolkit.cpp, строка 111 · function

```
AssetEditorViewportFactoryFunction FBaseCharacterFXEditorToolkit::GetViewportDelegate()
```

AST · строки 111–119

```
113 Объявляет — AssetEditorViewportFactoryFunction TempViewportDelegate = [this](FAssetEditorViewportConstructionArgs InArgs) { return SNew(SBaseCharacterFXEditorViewport, InArgs) .EditorViewportClient(ViewportClient); };
118 Возвращает TempViewportDelegate
```

<a id="sym-226100"></a>

## FBaseCharacterFXEditorToolkit::GetViewportDelegate::__anon419171ba0102

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorToolkit.cpp, строка 114 · function

```
FBaseCharacterFXEditorToolkit::GetViewportDelegate::__anon419171ba0102(FAssetEditorViewportConstructionArgs InArgs)
```

Лямбда AST · строки 114–117

```
113 Захват лямбды — [this]
115 Возвращает SNew(SBaseCharacterFXEditorViewport, InArgs) .EditorViewportClient(ViewportClient)
```

<a id="sym-226101"></a>

## FBaseCharacterFXEditorToolkit::AddViewportOverlayWidget

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorToolkit.cpp, строка 121 · function

```
void FBaseCharacterFXEditorToolkit::AddViewportOverlayWidget(TSharedRef<SWidget> InViewportOverlayWidget,int32 ZOrder)
```

AST · строки 121–125

```
123 Объявляет — TSharedPtr<SBaseCharacterFXEditorViewport> ViewportWidget = StaticCastSharedPtr<SBaseCharacterFXEditorViewport>(ViewportTabContent->GetFirstViewport());
124 Вызывает ViewportWidget->AddOverlayWidget(InViewportOverlayWidget, ZOrder)
```

<a id="sym-226102"></a>

## FBaseCharacterFXEditorToolkit::RemoveViewportOverlayWidget

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorToolkit.cpp, строка 127 · function

```
void FBaseCharacterFXEditorToolkit::RemoveViewportOverlayWidget(TSharedRef<SWidget> InViewportOverlayWidget)
```

AST · строки 127–131

```
129 Объявляет — TSharedPtr<SBaseCharacterFXEditorViewport> ViewportWidget = StaticCastSharedPtr<SBaseCharacterFXEditorViewport>(ViewportTabContent->GetFirstViewport());
130 Вызывает ViewportWidget->RemoveOverlayWidget(InViewportOverlayWidget)
```

<a id="sym-226103"></a>

## FBaseCharacterFXEditorToolkit::CreateEditorModeManager

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorToolkit.cpp, строка 133 · function

```
void FBaseCharacterFXEditorToolkit::CreateEditorModeManager()
```

AST · строки 133–142

```
135 Записывает в EditorModeManager значение MakeShared<FAssetEditorModeManager>()
141 Вызывает StaticCastSharedPtr<FAssetEditorModeManager>(EditorModeManager)->SetPreviewScene(ObjectScene.Get())
```

<a id="sym-226104"></a>

## FBaseCharacterFXEditorToolkit::CreateEditorModeUILayer

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorToolkit.cpp, строка 144 · function

```
void FBaseCharacterFXEditorToolkit::CreateEditorModeUILayer()
```

AST · строки 144–149

```
146 Объявляет — TSharedPtr<class IToolkitHost> PinnedToolkitHost = ToolkitHost.Pin();
147 Вызывает check(PinnedToolkitHost.IsValid())
148 Записывает в ModeUILayer значение MakeShareable(new FBaseCharacterFXEditorModeUILayer(PinnedToolkitHost.Get()))
```

<a id="sym-226105"></a>

## FBaseCharacterFXEditorToolkit::CreateEditorViewportClient

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorToolkit.cpp, строка 153 · function

```
TSharedPtr<FEditorViewportClient> FBaseCharacterFXEditorToolkit::CreateEditorViewportClient() const
```

AST · строки 153–162

```
160 Вызывает check(EditorModeManager.IsValid())
161 Возвращает MakeShared<FEditorViewportClient>(EditorModeManager.Get(), ObjectScene.Get())
```

<a id="sym-226106"></a>

## FBaseCharacterFXEditorToolkit::RegisterTabSpawners

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorToolkit.cpp, строка 164 · function

```
void FBaseCharacterFXEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

AST · строки 164–168

```
166 Вызывает FBaseAssetToolkit::RegisterTabSpawners(InTabManager)
167 Записывает в EditorMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_CharacterFXEditor", "CharacterFX Editor"))
```

<a id="sym-226107"></a>

## FBaseCharacterFXEditorToolkit::PostInitAssetEditor

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorToolkit.cpp, строка 170 · function

```
void FBaseCharacterFXEditorToolkit::PostInitAssetEditor()
```

AST · строки 170–205

```
174 Вызывает CreateEditorModeUILayer()
175 Вызывает ModeUILayer->SetModeMenuCategory(EditorMenuCategory)
181 Вызывает check(EditorModeManager.IsValid())
182 Вызывает EditorModeManager->ActivateMode(GetEditorModeId())
183 Объявляет — UBaseCharacterFXEditorMode* EdMode = Cast<UBaseCharacterFXEditorMode>(EditorModeManager->GetActiveScriptableMode(GetEditorModeId()));
184 Вызывает check(EdMode)
186 Вызывает InitializeEdMode(EdMode)
192 Если (!TabManager->FindExistingLiveTab(ViewportTabID) && bForceViewportTab)
194   Вызывает TabManager->TryInvokeTab(ViewportTabID)
197 Вызывает ViewportClient->FocusViewportOnBox(EdMode->SceneBoundingBox())
199 Если (ViewportClient->Viewport)
203   Вызывает ViewportClient->ReceivedFocus(ViewportClient->Viewport)
```

<a id="sym-226108"></a>

## FBaseCharacterFXEditorToolkit::InitializeEdMode

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/BaseCharacterFXEditorToolkit.cpp, строка 207 · function

```
void FBaseCharacterFXEditorToolkit::InitializeEdMode(UBaseCharacterFXEditorMode * EdMode)
```

AST · строки 207–213

```
209 Объявляет — TArray<TObjectPtr<UObject>> ObjectsToEdit;
210 Вызывает OwningAssetEditor->GetObjectsToEdit(MutableView(ObjectsToEdit))
212 Вызывает EdMode->InitializeTargets(ObjectsToEdit)
```

<a id="sym-226109"></a>

## SBaseCharacterFXEditorViewport::AddOverlayWidget

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/SBaseCharacterFXEditorViewport.cpp, строка 8 · function

```
void SBaseCharacterFXEditorViewport::AddOverlayWidget(TSharedRef<SWidget> OverlaidWidget,int32 ZOrder)
```

AST · строки 8–14

```
10 Операция — ViewportOverlay->AddSlot(ZOrder) [ OverlaidWidget ]
```

<a id="sym-226110"></a>

## SBaseCharacterFXEditorViewport::RemoveOverlayWidget

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Private/SBaseCharacterFXEditorViewport.cpp, строка 16 · function

```
void SBaseCharacterFXEditorViewport::RemoveOverlayWidget(TSharedRef<SWidget> OverlaidWidget)
```

Передаёт управление ViewportOverlay->RemoveSlot с аргументами OverlaidWidget. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает ViewportOverlay->RemoveSlot(OverlaidWidget)
```

<a id="sym-226111"></a>

## UBaseCharacterFXEditor::GetObjectsToEdit

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditor.h, строка 32 · prototype

```
UE_API void UBaseCharacterFXEditor::GetObjectsToEdit(TArray<UObject * > & OutObjects)
```

[Разбор связанной реализации](symbols-0227.md#sym-226056)

Комментарий исходника

```
Retrieve stored objects to edit
```

<a id="sym-226112"></a>

## UBaseCharacterFXEditor::CreateToolkit

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditor.h, строка 35 · prototype

```
TSharedPtr<FBaseAssetToolkit> UBaseCharacterFXEditor::CreateToolkit()
```

Явное объявление · строки 35–35

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-226113"></a>

## UBaseCharacterFXEditor::Initialize

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditor.h, строка 38 · prototype

```
UE_API void UBaseCharacterFXEditor::Initialize(const TArray<TObjectPtr<UObject>> & InObjects,const TSubclassOf<AActor> & InPreviewClass={})
```

[Разбор связанной реализации](symbols-0227.md#sym-226054)

Комментарий исходника

```
Store objects to edit and call UAssetEditor::Initialize
```

<a id="sym-226114"></a>

## UBaseCharacterFXEditor::GetInstanceInterface

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditor.h, строка 41 · prototype

```
UE_API IAssetEditorInstance * UBaseCharacterFXEditor::GetInstanceInterface()
```

[Разбор связанной реализации](symbols-0227.md#sym-226055)

Комментарий исходника

```
Returns the asset editor instance interface, so that its window can be focused, for example.
```

<a id="sym-226115"></a>

## TBaseCharacterFXEditorCommands::RegisterCommands

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorCommands.h, строка 19 · function

```
void TBaseCharacterFXEditorCommands::RegisterCommands()
```

AST · строки 19–28

```
21 Вызывает TInteractiveToolCommands<CommandContextType>::RegisterCommands()
23 Операция — #define LOCTEXT_NAMESPACE "TBaseCharacterFXEditorCommands"
25 Вызывает UI_COMMAND(AcceptOrCompleteActiveTool, "Accept", "Accept the active tool", EUserInterfaceActionType::Button, FInputChord(EKeys::Enter))
26 Вызывает UI_COMMAND(CancelOrCompleteActiveTool, "Cancel", "Cancel the active tool", EUserInterfaceActionType::Button, FInputChord(EKeys::Escape))
27 Операция — #undef LOCTEXT_NAMESPACE
```

<a id="sym-226116"></a>

## TBaseCharacterFXEditorCommands::TBaseCharacterFXEditorCommands

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorCommands.h, строка 36 · function

```
TBaseCharacterFXEditorCommands::TBaseCharacterFXEditorCommands(const FName InContextName,const FText & InContextDesc,const FName InContextParent,const FName InStyleSetName)
```

AST · строки 36–38

```
36 Инициализирует — : TInteractiveToolCommands<CommandContextType>(InContextName, InContextDesc, InContextParent, InStyleSetName)
38 Пустое тело функции.
```

<a id="sym-226117"></a>

## UBaseCharacterFXEditorMode::Enter

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorMode.h, строка 28 · prototype

```
UE_API void UBaseCharacterFXEditorMode::Enter()
```

[Разбор связанной реализации](symbols-0227.md#sym-226057)

Комментарий исходника

```
UEdMode overrides
```

<a id="sym-226118"></a>

## UBaseCharacterFXEditorMode::Exit

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorMode.h, строка 29 · prototype

```
UE_API void UBaseCharacterFXEditorMode::Exit()
```

[Разбор связанной реализации](symbols-0227.md#sym-226058)

<a id="sym-226119"></a>

## UBaseCharacterFXEditorMode::InitializeTargets

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorMode.h, строка 33 · prototype

```
UE_API void UBaseCharacterFXEditorMode::InitializeTargets(const TArray<TObjectPtr<UObject>> & AssetsIn)
```

[Разбор связанной реализации](symbols-0227.md#sym-226061)

Комментарий исходника

```
Called by the corresponding EditorToolkit. Creates ToolTargets from OriginalObjectsToEdit.
Override to add custom per-target setup.
```

<a id="sym-226120"></a>

## UBaseCharacterFXEditorMode::SceneBoundingBox

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorMode.h, строка 35 · function

```
FBox UBaseCharacterFXEditorMode::SceneBoundingBox() const
```

Возвращает результат FBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает FBox()
```

<a id="sym-226121"></a>

## UBaseCharacterFXEditorMode::AddToolTargetFactories

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorMode.h, строка 43 · prototype

```
void UBaseCharacterFXEditorMode::AddToolTargetFactories()
```

Явное объявление · строки 43–43

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-226122"></a>

## UBaseCharacterFXEditorMode::RegisterTools

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorMode.h, строка 44 · prototype

```
void UBaseCharacterFXEditorMode::RegisterTools()
```

Явное объявление · строки 44–44

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-226123"></a>

## UBaseCharacterFXEditorMode::CreateToolTargets

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorMode.h, строка 48 · prototype

```
void UBaseCharacterFXEditorMode::CreateToolTargets(const TArray<TObjectPtr<UObject>> & AssetsIn)
```

Явное объявление · строки 48–48

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-226124"></a>

## UBaseCharacterFXEditorMode::AcceptActiveToolActionOrTool

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorMode.h, строка 51 · prototype

```
UE_API void UBaseCharacterFXEditorMode::AcceptActiveToolActionOrTool()
```

[Разбор связанной реализации](symbols-0227.md#sym-226059)

Комментарий исходника

```
Handles nested tools and notifies InteractiveToolsContext
```

<a id="sym-226125"></a>

## UBaseCharacterFXEditorMode::CancelActiveToolActionOrTool

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorMode.h, строка 52 · prototype

```
UE_API void UBaseCharacterFXEditorMode::CancelActiveToolActionOrTool()
```

[Разбор связанной реализации](symbols-0227.md#sym-226060)

<a id="sym-226126"></a>

## FBaseCharacterFXEditorModeToolkit::FBaseCharacterFXEditorModeToolkit

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeToolkit.h, строка 25 · prototype

```
UE_API FBaseCharacterFXEditorModeToolkit::FBaseCharacterFXEditorModeToolkit()
```

[Разбор связанной реализации](symbols-0227.md#sym-226062)

<a id="sym-226127"></a>

## FBaseCharacterFXEditorModeToolkit::~FBaseCharacterFXEditorModeToolkit

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeToolkit.h, строка 26 · prototype

```
UE_API FBaseCharacterFXEditorModeToolkit::~FBaseCharacterFXEditorModeToolkit()
```

[Разбор связанной реализации](symbols-0227.md#sym-226063)

<a id="sym-226128"></a>

## FBaseCharacterFXEditorModeToolkit::Init

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeToolkit.h, строка 29 · prototype

```
UE_API void FBaseCharacterFXEditorModeToolkit::Init(const TSharedPtr<IToolkitHost> & InitToolkitHost,TWeakObjectPtr<UEdMode> InOwningMode)
```

[Разбор связанной реализации](symbols-0227.md#sym-226064)

Комментарий исходника

```
FModeToolkit
```

<a id="sym-226129"></a>

## FBaseCharacterFXEditorModeToolkit::GetActiveToolDisplayName

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeToolkit.h, строка 32 · function

```
FText FBaseCharacterFXEditorModeToolkit::GetActiveToolDisplayName() const
```

AST · строки 32–32

```
32 Возвращает ActiveToolName
```

<a id="sym-226130"></a>

## FBaseCharacterFXEditorModeToolkit::GetToolPaletteNames

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeToolkit.h, строка 35 · prototype

```
UE_API void FBaseCharacterFXEditorModeToolkit::GetToolPaletteNames(TArray<FName> & InPaletteName) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226079)

Комментарий исходника

```
Returns the Mode specific tabs in the mode toolbar *
```

<a id="sym-226131"></a>

## FBaseCharacterFXEditorModeToolkit::GetToolPaletteDisplayName

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeToolkit.h, строка 38 · prototype

```
UE_API FText FBaseCharacterFXEditorModeToolkit::GetToolPaletteDisplayName(FName PaletteName) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226080)

Комментарий исходника

```
Returns human readable name for the specific palette tool category *
```

<a id="sym-226132"></a>

## FBaseCharacterFXEditorModeToolkit::HasIntegratedToolPalettes

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeToolkit.h, строка 41 · function

```
bool FBaseCharacterFXEditorModeToolkit::HasIntegratedToolPalettes() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-226133"></a>

## FBaseCharacterFXEditorModeToolkit::HasExclusiveToolPalettes

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeToolkit.h, строка 42 · function

```
bool FBaseCharacterFXEditorModeToolkit::HasExclusiveToolPalettes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-226134"></a>

## FBaseCharacterFXEditorModeToolkit::GetInlineContent

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeToolkit.h, строка 45 · function

```
TSharedPtr<class SWidget> FBaseCharacterFXEditorModeToolkit::GetInlineContent() const
```

AST · строки 45–45

```
45 Возвращает ToolkitWidget
```

<a id="sym-226135"></a>

## FBaseCharacterFXEditorModeToolkit::PostNotification

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeToolkit.h, строка 48 · prototype

```
UE_API void FBaseCharacterFXEditorModeToolkit::PostNotification(const FText & Message)
```

[Разбор связанной реализации](symbols-0227.md#sym-226081)

Комментарий исходника

```
Set/clear notification message area
```

<a id="sym-226136"></a>

## FBaseCharacterFXEditorModeToolkit::ClearNotification

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeToolkit.h, строка 49 · prototype

```
UE_API void FBaseCharacterFXEditorModeToolkit::ClearNotification()
```

[Разбор связанной реализации](symbols-0227.md#sym-226082)

<a id="sym-226137"></a>

## FBaseCharacterFXEditorModeToolkit::PostWarning

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeToolkit.h, строка 52 · prototype

```
UE_API void FBaseCharacterFXEditorModeToolkit::PostWarning(const FText & Message)
```

[Разбор связанной реализации](symbols-0227.md#sym-226083)

Комментарий исходника

```
Set/clear warning message area
```

<a id="sym-226138"></a>

## FBaseCharacterFXEditorModeToolkit::ClearWarning

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeToolkit.h, строка 53 · prototype

```
UE_API void FBaseCharacterFXEditorModeToolkit::ClearWarning()
```

[Разбор связанной реализации](symbols-0227.md#sym-226084)

<a id="sym-226139"></a>

## FBaseCharacterFXEditorModeToolkit::GetActiveToolIcon

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeToolkit.h, строка 58 · prototype

```
const FSlateBrush * FBaseCharacterFXEditorModeToolkit::GetActiveToolIcon(const FString & Identifier) const
```

Явное объявление · строки 58–58

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-226140"></a>

## FBaseCharacterFXEditorModeToolkit::OnToolStarted

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeToolkit.h, строка 67 · prototype

```
UE_API void FBaseCharacterFXEditorModeToolkit::OnToolStarted(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0227.md#sym-226077)

Комментарий исходника

```
FModeToolkit
```

<a id="sym-226141"></a>

## FBaseCharacterFXEditorModeToolkit::OnToolEnded

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeToolkit.h, строка 68 · prototype

```
UE_API void FBaseCharacterFXEditorModeToolkit::OnToolEnded(UInteractiveToolManager * Manager,UInteractiveTool * Tool)
```

[Разбор связанной реализации](symbols-0227.md#sym-226078)

<a id="sym-226142"></a>

## FBaseCharacterFXEditorModeToolkit::UpdateActiveToolProperties

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeToolkit.h, строка 84 · prototype

```
UE_API void FBaseCharacterFXEditorModeToolkit::UpdateActiveToolProperties()
```

[Разбор связанной реализации](symbols-0227.md#sym-226075)

<a id="sym-226143"></a>

## FBaseCharacterFXEditorModeToolkit::InvalidateCachedDetailPanelState

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeToolkit.h, строка 85 · prototype

```
UE_API void FBaseCharacterFXEditorModeToolkit::InvalidateCachedDetailPanelState(UObject * ChangedObject)
```

[Разбор связанной реализации](symbols-0227.md#sym-226076)

<a id="sym-226144"></a>

## FBaseCharacterFXEditorModeUILayer::FBaseCharacterFXEditorModeUILayer

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeUILayer.h, строка 15 · prototype

```
UE_API FBaseCharacterFXEditorModeUILayer::FBaseCharacterFXEditorModeUILayer(const IToolkitHost * InToolkitHost)
```

[Разбор связанной реализации](symbols-0227.md#sym-226085)

<a id="sym-226145"></a>

## FBaseCharacterFXEditorModeUILayer::OnToolkitHostingStarted

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeUILayer.h, строка 16 · prototype

```
UE_API void FBaseCharacterFXEditorModeUILayer::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-0227.md#sym-226086)

<a id="sym-226146"></a>

## FBaseCharacterFXEditorModeUILayer::OnToolkitHostingFinished

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeUILayer.h, строка 17 · prototype

```
UE_API void FBaseCharacterFXEditorModeUILayer::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-0227.md#sym-226087)

<a id="sym-226147"></a>

## FBaseCharacterFXEditorModeUILayer::SetModeMenuCategory

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeUILayer.h, строка 19 · prototype

```
UE_API void FBaseCharacterFXEditorModeUILayer::SetModeMenuCategory(TSharedPtr<FWorkspaceItem> MenuCategoryIn)
```

[Разбор связанной реализации](symbols-0227.md#sym-226089)

<a id="sym-226148"></a>

## FBaseCharacterFXEditorModeUILayer::GetModeMenuCategory

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeUILayer.h, строка 20 · prototype

```
UE_API TSharedPtr<FWorkspaceItem> FBaseCharacterFXEditorModeUILayer::GetModeMenuCategory() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226088)

<a id="sym-226149"></a>

## UBaseCharacterFXEditorUISubsystem::Initialize

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeUILayer.h, строка 39 · prototype

```
UE_API void UBaseCharacterFXEditorUISubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0227.md#sym-226090)

Комментарий исходника

```
Adds RegisterLayoutExtensions as a callback to the module corresponding to GetModuleName()
```

<a id="sym-226150"></a>

## UBaseCharacterFXEditorUISubsystem::Deinitialize

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeUILayer.h, строка 42 · prototype

```
UE_API void UBaseCharacterFXEditorUISubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0227.md#sym-226091)

Комментарий исходника

```
Removes RegisterLayoutExtensions callback from the module corresponding to GetModuleName()
```

<a id="sym-226151"></a>

## UBaseCharacterFXEditorUISubsystem::RegisterLayoutExtensions

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeUILayer.h, строка 45 · prototype

```
UE_API void UBaseCharacterFXEditorUISubsystem::RegisterLayoutExtensions(FLayoutExtender & Extender)
```

[Разбор связанной реализации](symbols-0227.md#sym-226092)

Комментарий исходника

```
Docks the editor Mode tab in the Editor side panel area of the layout
```

<a id="sym-226152"></a>

## UBaseCharacterFXEditorUISubsystem::GetModuleName

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModeUILayer.h, строка 53 · function

```
FName UBaseCharacterFXEditorUISubsystem::GetModuleName() const
```

Возвращает результат FName с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает FName("")
```

<a id="sym-226153"></a>

## FBaseCharacterFXEditorModule::StartupModule

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModule.h, строка 17 · prototype

```
UE_API void FBaseCharacterFXEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0227.md#sym-226093)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-226154"></a>

## FBaseCharacterFXEditorModule::ShutdownModule

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModule.h, строка 18 · prototype

```
UE_API void FBaseCharacterFXEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0227.md#sym-226094)

<a id="sym-226155"></a>

## FBaseCharacterFXEditorModule::DECLARE_EVENT_OneParam

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModule.h, строка 21 · prototype

```
FBaseCharacterFXEditorModule::DECLARE_EVENT_OneParam(FExampleCharacterFXEditorModule,FOnRegisterLayoutExtensions,FLayoutExtender &)
```

Явное объявление · строки 21–21

```
Объявляет событие. Аргументы объявления — (FExampleCharacterFXEditorModule,FOnRegisterLayoutExtensions,FLayoutExtender &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-226156"></a>

## FBaseCharacterFXEditorModule::OnRegisterLayoutExtensions

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorModule.h, строка 22 · function

```
FOnRegisterLayoutExtensions & FBaseCharacterFXEditorModule::OnRegisterLayoutExtensions()
```

Границы Ctags · строки 22–22

```
22 Возвращает RegisterLayoutExtensions
```

<a id="sym-226157"></a>

## FBaseCharacterFXEditorToolkit::FBaseCharacterFXEditorToolkit

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorToolkit.h, строка 26 · prototype

```
UE_API FBaseCharacterFXEditorToolkit::FBaseCharacterFXEditorToolkit(UAssetEditor * InOwningAssetEditor,const FName & ModuleName)
```

[Разбор связанной реализации](symbols-0227.md#sym-226095)

<a id="sym-226158"></a>

## FBaseCharacterFXEditorToolkit::OnToolkitHostingStarted

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorToolkit.h, строка 28 · prototype

```
UE_API void FBaseCharacterFXEditorToolkit::OnToolkitHostingStarted(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-0227.md#sym-226096)

<a id="sym-226159"></a>

## FBaseCharacterFXEditorToolkit::OnToolkitHostingFinished

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorToolkit.h, строка 29 · prototype

```
UE_API void FBaseCharacterFXEditorToolkit::OnToolkitHostingFinished(const TSharedRef<IToolkit> & Toolkit)
```

[Разбор связанной реализации](symbols-0227.md#sym-226097)

<a id="sym-226160"></a>

## FBaseCharacterFXEditorToolkit::OnRequestClose

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorToolkit.h, строка 30 · prototype

```
UE_API bool FBaseCharacterFXEditorToolkit::OnRequestClose(EAssetEditorCloseReason InCloseReason)
```

[Разбор связанной реализации](symbols-0227.md#sym-226098)

<a id="sym-226161"></a>

## FBaseCharacterFXEditorToolkit::RegisterTabSpawners

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorToolkit.h, строка 31 · prototype

```
UE_API void FBaseCharacterFXEditorToolkit::RegisterTabSpawners(const TSharedRef<FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0227.md#sym-226106)

<a id="sym-226162"></a>

## FBaseCharacterFXEditorToolkit::GetViewportDelegate

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorToolkit.h, строка 33 · prototype

```
UE_API AssetEditorViewportFactoryFunction FBaseCharacterFXEditorToolkit::GetViewportDelegate()
```

[Разбор связанной реализации](symbols-0227.md#sym-226099)

<a id="sym-226163"></a>

## FBaseCharacterFXEditorToolkit::AddViewportOverlayWidget

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorToolkit.h, строка 34 · prototype

```
UE_API void FBaseCharacterFXEditorToolkit::AddViewportOverlayWidget(TSharedRef<SWidget> InViewportOverlayWidget,int32 ZOrder=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0227.md#sym-226101)

<a id="sym-226164"></a>

## FBaseCharacterFXEditorToolkit::RemoveViewportOverlayWidget

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorToolkit.h, строка 35 · prototype

```
UE_API void FBaseCharacterFXEditorToolkit::RemoveViewportOverlayWidget(TSharedRef<SWidget> InViewportOverlayWidget)
```

[Разбор связанной реализации](symbols-0227.md#sym-226102)

<a id="sym-226165"></a>

## FBaseCharacterFXEditorToolkit::GetEditorModeId

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorToolkit.h, строка 40 · prototype

```
FEditorModeID FBaseCharacterFXEditorToolkit::GetEditorModeId() const
```

Явное объявление · строки 40–40

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-226166"></a>

## FBaseCharacterFXEditorToolkit::CreateEditorModeUILayer

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorToolkit.h, строка 45 · prototype

```
UE_API void FBaseCharacterFXEditorToolkit::CreateEditorModeUILayer()
```

[Разбор связанной реализации](symbols-0227.md#sym-226104)

Комментарий исходника

```
Override this to create the concrete CharacterFXEditorModeUILayer
```

<a id="sym-226167"></a>

## FBaseCharacterFXEditorToolkit::InitializeEdMode

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorToolkit.h, строка 48 · prototype

```
UE_API void FBaseCharacterFXEditorToolkit::InitializeEdMode(UBaseCharacterFXEditorMode * EdMode)
```

[Разбор связанной реализации](symbols-0227.md#sym-226108)

Комментарий исходника

```
Override this to provide the EdMode with any custom data it needs
```

<a id="sym-226168"></a>

## FBaseCharacterFXEditorToolkit::PostInitAssetEditor

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorToolkit.h, строка 50 · prototype

```
UE_API void FBaseCharacterFXEditorToolkit::PostInitAssetEditor()
```

[Разбор связанной реализации](symbols-0227.md#sym-226107)

<a id="sym-226169"></a>

## FBaseCharacterFXEditorToolkit::CreateEditorModeManager

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorToolkit.h, строка 53 · prototype

```
UE_API void FBaseCharacterFXEditorToolkit::CreateEditorModeManager()
```

[Разбор связанной реализации](symbols-0227.md#sym-226103)

Комментарий исходника

```
Called from FBaseAssetToolkit::CreateWidgets.
```

<a id="sym-226170"></a>

## FBaseCharacterFXEditorToolkit::CreateEditorViewportClient

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/BaseCharacterFXEditorToolkit.h, строка 57 · prototype

```
UE_API TSharedPtr<FEditorViewportClient> FBaseCharacterFXEditorToolkit::CreateEditorViewportClient() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226105)

Комментарий исходника

```
Called from FBaseAssetToolkit::CreateWidgets to populate ViewportClient, but otherwise only used
in our own viewport delegate
```

<a id="sym-226171"></a>

## SBaseCharacterFXEditorViewport::AddOverlayWidget

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/SBaseCharacterFXEditorViewport.h, строка 16 · prototype

```
UE_API void SBaseCharacterFXEditorViewport::AddOverlayWidget(TSharedRef<SWidget> OverlaidWidget,int32 ZOrder=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0227.md#sym-226109)

Комментарий исходника

```
These allow the toolkit to add an accept/cancel overlay when needed. PopulateViewportOverlays
is not helpful here because that gets called just once.
```

<a id="sym-226172"></a>

## SBaseCharacterFXEditorViewport::RemoveOverlayWidget

Plugins/Experimental/CharacterFXEditor/BaseCharacterFXEditor/Source/BaseCharacterFXEditor/Public/SBaseCharacterFXEditorViewport.h, строка 17 · prototype

```
UE_API void SBaseCharacterFXEditorViewport::RemoveOverlayWidget(TSharedRef<SWidget> OverlaidWidget)
```

[Разбор связанной реализации](symbols-0227.md#sym-226110)

<a id="sym-226173"></a>

## UExampleCharacterFXEditor::CreateToolkit

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditor.cpp, строка 6 · function

```
TSharedPtr<FBaseAssetToolkit> UExampleCharacterFXEditor::CreateToolkit()
```

AST · строки 6–10

```
8 Объявляет — TSharedPtr<FExampleCharacterFXEditorToolkit> Toolkit = MakeShared<FExampleCharacterFXEditorToolkit>(this);
9 Возвращает Toolkit
```

<a id="sym-226174"></a>

## FExampleCharacterFXEditorCommands::FExampleCharacterFXEditorCommands

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorCommands.cpp, строка 10 · function

```
FExampleCharacterFXEditorCommands::FExampleCharacterFXEditorCommands()
```

AST · строки 10–16

```
11 Инициализирует — : TBaseCharacterFXEditorCommands<FExampleCharacterFXEditorCommands>("ExampleCharacterFXEditor", LOCTEXT("ContextDescription", "Example CharacterFX Editor"), NAME_None, // Parent FExampleCharacterFXEditorStyle::StyleName)
15 Пустое тело функции.
```

<a id="sym-226175"></a>

## FExampleCharacterFXEditorCommands::RegisterCommands

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorCommands.cpp, строка 18 · function

```
void FExampleCharacterFXEditorCommands::RegisterCommands()
```

AST · строки 18–25

```
20 Вызывает TBaseCharacterFXEditorCommands::RegisterCommands()
22 Вызывает UI_COMMAND(OpenCharacterFXEditor, "CharacterFX Editor", "Open the CharacterFX Editor window", EUserInterfaceActionType::Button, FInputChord())
24 Вызывает UI_COMMAND(BeginAttributeEditorTool, "AttrEd", "Edit/configure mesh attributes", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-226176"></a>

## UExampleCharacterFXEditorMode::UExampleCharacterFXEditorMode

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorMode.cpp, строка 28 · function

```
UExampleCharacterFXEditorMode::UExampleCharacterFXEditorMode()
```

AST · строки 28–35

```
30 Записывает в Info значение FEditorModeInfo( EM_ExampleCharacterFXEditorModeId, LOCTEXT("ExampleCharacterFXEditorModeName", "ExampleCharacterFXEditor"), FSlateIcon(), false)
```

<a id="sym-226177"></a>

## UExampleCharacterFXEditorMode::Exit

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorMode.cpp, строка 38 · function

```
void UExampleCharacterFXEditorMode::Exit()
```

AST · строки 38–42

```
40 Вызывает UBaseCharacterFXEditorMode::Exit()
41 Вызывает DynamicMeshComponents.Reset()
```

<a id="sym-226178"></a>

## UExampleCharacterFXEditorMode::GetToolTargetRequirements

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorMode.cpp, строка 44 · function

```
const FToolTargetTypeRequirements & UExampleCharacterFXEditorMode::GetToolTargetRequirements()
```

Границы Ctags · строки 44–54

```
46 Объявляет — static const FToolTargetTypeRequirements ToolTargetRequirements = FToolTargetTypeRequirements({ UMaterialProvider::StaticClass(), UDynamicMeshCommitter::StaticClass(), UDynamicMeshProvider::StaticClass() });
53 Возвращает ToolTargetRequirements
```

<a id="sym-226179"></a>

## UExampleCharacterFXEditorMode::AddToolTargetFactories

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorMode.cpp, строка 57 · function

```
void UExampleCharacterFXEditorMode::AddToolTargetFactories()
```

AST · строки 57–62

```
59 Вызывает GetInteractiveToolsContext()->TargetManager->AddTargetFactory(NewObject<UStaticMeshComponentToolTargetFactory>(GetToolManager()))
60 Вызывает GetInteractiveToolsContext()->TargetManager->AddTargetFactory(NewObject<UDynamicMeshComponentToolTargetFactory>(GetToolManager()))
61 Вызывает GetInteractiveToolsContext()->TargetManager->AddTargetFactory(NewObject<USkeletalMeshComponentToolTargetFactory>(GetToolManager()))
```

<a id="sym-226180"></a>

## UExampleCharacterFXEditorMode::RegisterTools

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorMode.cpp, строка 64 · function

```
void UExampleCharacterFXEditorMode::RegisterTools()
```

AST · строки 64–69

```
66 Объявляет — const FExampleCharacterFXEditorCommands& CommandInfos = FExampleCharacterFXEditorCommands::Get();
68 Вызывает RegisterTool(CommandInfos.BeginAttributeEditorTool, FExampleCharacterFXEditorCommands::BeginAttributeEditorToolIdentifier, NewObject<UAttributeEditorToolBuilder>())
```

<a id="sym-226181"></a>

## UExampleCharacterFXEditorMode::CreateToolkit

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorMode.cpp, строка 71 · function

```
void UExampleCharacterFXEditorMode::CreateToolkit()
```

AST · строки 71–74

```
73 Записывает в Toolkit значение MakeShared<FExampleCharacterFXEditorModeToolkit>()
```

<a id="sym-226182"></a>

## UExampleCharacterFXEditorMode::BindCommands

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorMode.cpp, строка 76 · function

```
void UExampleCharacterFXEditorMode::BindCommands()
```

AST · строки 76–101

```
78 Объявляет — const FExampleCharacterFXEditorCommands& CommandInfos = FExampleCharacterFXEditorCommands::Get();
79 Объявляет — const TSharedRef<FUICommandList>& CommandList = Toolkit->GetToolkitCommands();
82 Вызывает CommandList->MapAction( CommandInfos.AcceptOrCompleteActiveTool, FExecuteAction::CreateLambda([this]() { AcceptActiveToolActionOrTool(); }), FCanExecuteAction::CreateLambda([this]() { return GetInteractiveToolsContext()->CanAcceptActiveTool() || GetInteractiveToolsContext()->CanCompleteActiveTool(); }), FGetActionCheckState(), FIsActionButtonVisible(), EUIActionRepeatMode::RepeatDisabled)
92 Вызывает CommandList->MapAction( CommandInfos.CancelOrCompleteActiveTool, FExecuteAction::CreateLambda([this]() { CancelActiveToolActionOrTool(); }), FCanExecuteAction::CreateLambda([this]() { return GetInteractiveToolsContext()->CanCompleteActiveTool() || GetInteractiveToolsContext()->CanCancelActiveTool(); }), FGetActionCheckState(), FIsActionButtonVisible(), EUIActionRepeatMode::RepeatDisabled)
```

<a id="sym-226183"></a>

## UExampleCharacterFXEditorMode::BindCommands::__anoneb5cefac0102

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorMode.cpp, строка 84 · function

```
UExampleCharacterFXEditorMode::BindCommands::__anoneb5cefac0102()
```

Лямбда AST · строки 84–84

```
84 Захват лямбды — [this]
84 Вызывает AcceptActiveToolActionOrTool()
```

<a id="sym-226184"></a>

## UExampleCharacterFXEditorMode::BindCommands::__anoneb5cefac0202

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorMode.cpp, строка 85 · function

```
UExampleCharacterFXEditorMode::BindCommands::__anoneb5cefac0202()
```

Лямбда AST · строки 85–87

```
85 Захват лямбды — [this]
86 Возвращает GetInteractiveToolsContext()->CanAcceptActiveTool() || GetInteractiveToolsContext()->CanCompleteActiveTool()
```

<a id="sym-226185"></a>

## UExampleCharacterFXEditorMode::BindCommands::__anoneb5cefac0302

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorMode.cpp, строка 94 · function

```
UExampleCharacterFXEditorMode::BindCommands::__anoneb5cefac0302()
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — [this]
94 Вызывает CancelActiveToolActionOrTool()
```

<a id="sym-226186"></a>

## UExampleCharacterFXEditorMode::BindCommands::__anoneb5cefac0402

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorMode.cpp, строка 95 · function

```
UExampleCharacterFXEditorMode::BindCommands::__anoneb5cefac0402()
```

Лямбда AST · строки 95–97

```
95 Захват лямбды — [this]
96 Возвращает GetInteractiveToolsContext()->CanCompleteActiveTool() || GetInteractiveToolsContext()->CanCancelActiveTool()
```

<a id="sym-226187"></a>

## UExampleCharacterFXEditorMode::CreateToolTargets

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorMode.cpp, строка 103 · function

```
void UExampleCharacterFXEditorMode::CreateToolTargets(const TArray<TObjectPtr<UObject>> & AssetsIn)
```

AST · строки 103–107

```
105 Объявляет — UExampleCharacterFXEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<UExampleCharacterFXEditorSubsystem>();
106 Вызывает Subsystem->BuildTargets(AssetsIn, GetToolTargetRequirements(), ToolTargets)
```

<a id="sym-226188"></a>

## UExampleCharacterFXEditorMode::InitializeTargets

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorMode.cpp, строка 109 · function

```
void UExampleCharacterFXEditorMode::InitializeTargets(const TArray<TObjectPtr<UObject>> & AssetsIn)
```

AST · строки 109–138

```
111 Вызывает UBaseCharacterFXEditorMode::InitializeTargets(AssetsIn)
113 Объявляет — USelection* SelectedComponents = GetModeManager()->GetSelectedComponents();
114 Вызывает SelectedComponents->Modify()
115 Вызывает SelectedComponents->BeginBatchSelectOperation()
116 Вызывает SelectedComponents->DeselectAll()
120 Перебор — for (UToolTarget* Target : ToolTargets)
122   Объявляет — UE::Geometry::FDynamicMesh3 DynamicMesh = UE::ToolTarget::GetDynamicMeshCopy(Target);
124   Объявляет — TObjectPtr<UDynamicMeshComponent> DynamicMeshComponent = NewObject<UDynamicMeshComponent>();
126   Вызывает DynamicMeshComponent->SetMesh(MoveTemp(DynamicMesh))
127   Объявляет — FComponentMaterialSet TargetMaterialSet = UE::ToolTarget::GetMaterialSet(Target);
128   Вызывает DynamicMeshComponent->ConfigureMaterialSet(TargetMaterialSet.Materials)
129   Вызывает check(DynamicMeshComponent->ValidateMaterialSlots(false, false))
131   Вызывает DynamicMeshComponent->RegisterComponentWithWorld(GetWorld())
133   Вызывает DynamicMeshComponents.Emplace(DynamicMeshComponent)
134   Вызывает SelectedComponents->Select(DynamicMeshComponent)
137 Вызывает SelectedComponents->EndBatchSelectOperation()
```

<a id="sym-226189"></a>

## UExampleCharacterFXEditorMode::SceneBoundingBox

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorMode.cpp, строка 141 · function

```
FBox UExampleCharacterFXEditorMode::SceneBoundingBox() const
```

AST · строки 141–170

```
143 Объявляет — FBoxSphereBounds TotalBounds;
144 Объявляет — bool bAnyValid = false;
146 Перебор — for (const TObjectPtr<UDynamicMeshComponent>& MeshComponent : DynamicMeshComponents)
148   Если (MeshComponent)
150     Если (!bAnyValid)
152       Записывает в TotalBounds значение MeshComponent->Bounds
153       Записывает в bAnyValid значение true
155     Иначе
157       Записывает в TotalBounds значение TotalBounds + MeshComponent->Bounds
162 Если (bAnyValid)
164   Возвращает TotalBounds.GetBox()
166 Иначе
168   Возвращает FBox(ForceInitToZero)
```

<a id="sym-226190"></a>

## FExampleCharacterFXEditorModeToolkit::GetToolkitFName

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorModeToolkit.cpp, строка 10 · function

```
FName FExampleCharacterFXEditorModeToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "ExampleCharacterFXEditorModeToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает FName("ExampleCharacterFXEditorModeToolkit")
```

<a id="sym-226191"></a>

## FExampleCharacterFXEditorModeToolkit::GetBaseToolkitName

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorModeToolkit.cpp, строка 15 · function

```
FText FExampleCharacterFXEditorModeToolkit::GetBaseToolkitName() const
```

Возвращает результат NSLOCTEXT с аргументами "ExampleCharacterFXEditorModeToolkit", "DisplayName", "ExampleCharacterFXEditorModeToolkit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает NSLOCTEXT("ExampleCharacterFXEditorModeToolkit", "DisplayName", "ExampleCharacterFXEditorModeToolkit")
```

<a id="sym-226192"></a>

## FExampleCharacterFXEditorModeToolkit::GetActiveToolIcon

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorModeToolkit.cpp, строка 20 · function

```
const FSlateBrush * FExampleCharacterFXEditorModeToolkit::GetActiveToolIcon(const FString & ActiveToolIdentifier) const
```

AST · строки 20–24

```
22 Объявляет — FName ActiveToolIconName = ISlateStyle::Join(FExampleCharacterFXEditorCommands::Get().GetContextName(), TCHAR_TO_ANSI(*ActiveToolIdentifier));
23 Возвращает FExampleCharacterFXEditorStyle::Get().GetOptionalBrush(ActiveToolIconName)
```

<a id="sym-226193"></a>

## FExampleCharacterFXEditorModeToolkit::BuildToolPalette

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorModeToolkit.cpp, строка 26 · function

```
void FExampleCharacterFXEditorModeToolkit::BuildToolPalette(FName PaletteIndex,class FToolBarBuilder & ToolbarBuilder)
```

AST · строки 26–34

```
28 Объявляет — const FExampleCharacterFXEditorCommands& Commands = FExampleCharacterFXEditorCommands::Get();
30 Если (PaletteIndex == ToolsTabName)
32   Вызывает ToolbarBuilder.AddToolBarButton(Commands.BeginAttributeEditorTool)
```

<a id="sym-226194"></a>

## FExampleCharacterFXEditorModule::StartupModule

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorModule.cpp, строка 15 · function

```
void FExampleCharacterFXEditorModule::StartupModule()
```

AST · строки 15–25

```
17 Вызывает FExampleCharacterFXEditorStyle::Get()
18 Вызывает FExampleCharacterFXEditorCommands::Register()
21 Вызывает UToolMenus::RegisterStartupCallback( FSimpleMulticastDelegate::FDelegate::CreateRaw(this, &FExampleCharacterFXEditorModule::RegisterMenus))
```

<a id="sym-226195"></a>

## FExampleCharacterFXEditorModule::ShutdownModule

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorModule.cpp, строка 27 · function

```
void FExampleCharacterFXEditorModule::ShutdownModule()
```

AST · строки 27–38

```
30 Вызывает UToolMenus::UnRegisterStartupCallback(this)
31 Вызывает UToolMenus::UnregisterOwner(this)
33 Вызывает FExampleCharacterFXEditorCommands::Unregister()
35 Вызывает FEditorModeRegistry::Get().UnregisterMode(UExampleCharacterFXEditorMode::EM_ExampleCharacterFXEditorModeId)
```

<a id="sym-226196"></a>

## FExampleCharacterFXEditorModule::RegisterMenus

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorModule.cpp, строка 44 · function

```
void FExampleCharacterFXEditorModule::RegisterMenus()
```

AST · строки 44–102

```
47 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
50 Объявляет — auto AddToContextMenuSection = [this](FToolMenuSection& Section) { Section.AddDynamicEntry("OpenCharacterFXEditor", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& Section) { // We'll need to get the target objects out of the context
				if (UContentBrowserAssetContextMenuContext* Context = Section.FindContext<UContentBrowserAssetContextMenuContext>())
				{
					UExampleCharacterFXEditorSubsystem* ExampleCharacterFXEditorSubsystem = GEditor->GetEditorSubsystem<UExampleCharacterFXEditorSubsystem>();
					check(ExampleCharacterFXEditorSubsystem);

					// We are deliberately not using Context->GetSelectedObjects() here to avoid triggering a load from right clicking
					// an asset in the content browser.
					if (ExampleCharacterFXEditorSubsystem->AreAssetsValidTargets(Context->SelectedAssets))
					{
						TSharedPtr<class FUICommandList> CommandListToBind = MakeShared<FUICommandList>();

						CommandListToBind->MapAction(
							FExampleCharacterFXEditorCommands::Get().OpenCharacterFXEditor,
							FExecuteAction::CreateWeakLambda(ExampleCharacterFXEditorSubsystem, [Context, ExampleCharacterFXEditorSubsystem]()
							{
								// When we actually do want to open the editor, trigger the load to get the objects
								TArray<TObjectPtr<UObject>> AssetsToEdit;
								AssetsToEdit.Append(Context->LoadSelectedObjects<UObject>());

								// If we fail the ensure here, then there must be something that we're failing to check properly // in AreAssetsValidTargets that we would need to track down and check in the asset data. if (ensure(ExampleCharacterFXEditorSubsystem->AreObjectsValidTargets(AssetsToEdit))) { ExampleCharacterFXEditorSubsystem->StartExampleCharacterFXEditor(AssetsToEdit); } })); Section.AddMenuEntryWithCommandList(FExampleCharacterFXEditorCommands::Get().OpenCharacterFXEditor, CommandListToBind, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ExampleCharacterFXEditor.OpenCharacterFXEditor")); } } })); };
93 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu.StaticMesh");
94 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
95 Вызывает AddToContextMenuSection(Section)
98 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("ContentBrowser.AssetContextMenu.SkeletalMesh");
99 Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("GetAssetActions");
100 Вызывает AddToContextMenuSection(Section)
```

<a id="sym-226197"></a>

## FExampleCharacterFXEditorModule::RegisterMenus::__anon969b054d0102

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorModule.cpp, строка 51 · function

```
FExampleCharacterFXEditorModule::RegisterMenus::__anon969b054d0102(FToolMenuSection& Section)
```

Лямбда AST · строки 51–91

```
50 Захват лямбды — [this]
52 Вызывает Section.AddDynamicEntry("OpenCharacterFXEditor", FNewToolMenuSectionDelegate::CreateLambda( [](FToolMenuSection& Section) { // We'll need to get the target objects out of the context
				if (UContentBrowserAssetContextMenuContext* Context = Section.FindContext<UContentBrowserAssetContextMenuContext>())
				{
					UExampleCharacterFXEditorSubsystem* ExampleCharacterFXEditorSubsystem = GEditor->GetEditorSubsystem<UExampleCharacterFXEditorSubsystem>();
					check(ExampleCharacterFXEditorSubsystem);

					// We are deliberately not using Context->GetSelectedObjects() here to avoid triggering a load from right clicking
					// an asset in the content browser.
					if (ExampleCharacterFXEditorSubsystem->AreAssetsValidTargets(Context->SelectedAssets))
					{
						TSharedPtr<class FUICommandList> CommandListToBind = MakeShared<FUICommandList>();

						CommandListToBind->MapAction(
							FExampleCharacterFXEditorCommands::Get().OpenCharacterFXEditor,
							FExecuteAction::CreateWeakLambda(ExampleCharacterFXEditorSubsystem, [Context, ExampleCharacterFXEditorSubsystem]()
							{
								// When we actually do want to open the editor, trigger the load to get the objects
								TArray<TObjectPtr<UObject>> AssetsToEdit;
								AssetsToEdit.Append(Context->LoadSelectedObjects<UObject>());

								// If we fail the ensure here, then there must be something that we're failing to check properly // in AreAssetsValidTargets that we would need to track down and check in the asset data. if (ensure(ExampleCharacterFXEditorSubsystem->AreObjectsValidTargets(AssetsToEdit))) { ExampleCharacterFXEditorSubsystem->StartExampleCharacterFXEditor(AssetsToEdit); } })); Section.AddMenuEntryWithCommandList(FExampleCharacterFXEditorCommands::Get().OpenCharacterFXEditor, CommandListToBind, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ExampleCharacterFXEditor.OpenCharacterFXEditor")); } } }))
```

<a id="sym-226198"></a>

## FExampleCharacterFXEditorModule::RegisterMenus::__anon969b054d0102::__anon969b054d0202

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorModule.cpp, строка 54 · function

```
FExampleCharacterFXEditorModule::RegisterMenus::__anon969b054d0102::__anon969b054d0202(FToolMenuSection& Section)
```

Лямбда AST · строки 54–90

```
53 Захват лямбды — []
56 Если (UContentBrowserAssetContextMenuContext* Context = Section.FindContext<UContentBrowserAssetContextMenuContext>())
58   Объявляет — UExampleCharacterFXEditorSubsystem* ExampleCharacterFXEditorSubsystem = GEditor->GetEditorSubsystem<UExampleCharacterFXEditorSubsystem>();
59   Вызывает check(ExampleCharacterFXEditorSubsystem)
63   Если (ExampleCharacterFXEditorSubsystem->AreAssetsValidTargets(Context->SelectedAssets))
65     Объявляет — TSharedPtr<class FUICommandList> CommandListToBind = MakeShared<FUICommandList>();
67     Вызывает CommandListToBind->MapAction( FExampleCharacterFXEditorCommands::Get().OpenCharacterFXEditor, FExecuteAction::CreateWeakLambda(ExampleCharacterFXEditorSubsystem, [Context, ExampleCharacterFXEditorSubsystem]() { // When we actually do want to open the editor, trigger the load to get the objects TArray<TObjectPtr<UObject>> AssetsToEdit; AssetsToEdit.Append(Context->LoadSelectedObjects<UObject>()); // If we fail the ensure here, then there must be something that we're failing to check properly // in AreAssetsValidTargets that we would need to track down and check in the asset data. if (ensure(ExampleCharacterFXEditorSubsystem->AreObjectsValidTargets(AssetsToEdit))) { ExampleCharacterFXEditorSubsystem->StartExampleCharacterFXEditor(AssetsToEdit); } }))
83     Вызывает Section.AddMenuEntryWithCommandList(FExampleCharacterFXEditorCommands::Get().OpenCharacterFXEditor, CommandListToBind, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "ExampleCharacterFXEditor.OpenCharacterFXEditor"))
```

<a id="sym-226199"></a>

## FExampleCharacterFXEditorModule::RegisterMenus::__anon969b054d0102::__anon969b054d0202::__anon969b054d0302

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorModule.cpp, строка 70 · function

```
FExampleCharacterFXEditorModule::RegisterMenus::__anon969b054d0102::__anon969b054d0202::__anon969b054d0302()
```

Лямбда AST · строки 70–81

```
69 Захват лямбды — [Context, ExampleCharacterFXEditorSubsystem]
72 Объявляет — TArray<TObjectPtr<UObject>> AssetsToEdit;
73 Вызывает AssetsToEdit.Append(Context->LoadSelectedObjects<UObject>())
77 Если (ensure(ExampleCharacterFXEditorSubsystem->AreObjectsValidTargets(AssetsToEdit)))
79   Вызывает ExampleCharacterFXEditorSubsystem->StartExampleCharacterFXEditor(AssetsToEdit)
```

<a id="sym-226200"></a>

## FExampleCharacterFXEditorStyle::InContent

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorStyle.cpp, строка 14 · function

```
FString FExampleCharacterFXEditorStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 14–19

```
16 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("ExampleCharacterFXEditor"))->GetContentDir();
17 Объявляет — FString Path = (ContentDir / RelativePath) + Extension;
18 Возвращает Path
```

<a id="sym-226201"></a>

## FExampleCharacterFXEditorStyle::FExampleCharacterFXEditorStyle

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorStyle.cpp, строка 21 · function

```
FExampleCharacterFXEditorStyle::FExampleCharacterFXEditorStyle()
```

AST · строки 21–46

```
22 Инициализирует — : FSlateStyleSet(StyleName)
27 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
28 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
29 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
30 Объявляет — const FVector2D Icon28x28(28.0f, 28.0f);
31 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
32 Объявляет — const FVector2D Icon120(120.0f, 120.0f);
35 Объявляет — const FVector2D ViewportToolbarIconSize = Icon16x16;
36 Объявляет — const FVector2D ToolbarIconSize = Icon20x20;
38 Объявляет — FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("ExampleCharacterFXEditor"))->GetContentDir();
39 Вызывает SetContentRoot(ContentDir)
40 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
42 Объявляет — FString PropertyNameString = "ExampleCharacterFXEditor." + FExampleCharacterFXEditorCommands::BeginAttributeEditorToolIdentifier;
43 Вызывает Set(*PropertyNameString, new FSlateImageBrush(FExampleCharacterFXEditorStyle::InContent("Icons/AttributeEditor_40x", ".png"), ToolbarIconSize))
45 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-226202"></a>

## FExampleCharacterFXEditorStyle::~FExampleCharacterFXEditorStyle

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorStyle.cpp, строка 48 · function

```
FExampleCharacterFXEditorStyle::~FExampleCharacterFXEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-226203"></a>

## FExampleCharacterFXEditorStyle::Get

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorStyle.cpp, строка 53 · function

```
FExampleCharacterFXEditorStyle & FExampleCharacterFXEditorStyle::Get()
```

Границы Ctags · строки 53–57

```
55 Объявляет — static FExampleCharacterFXEditorStyle Inst;
56 Возвращает Inst
```

<a id="sym-226204"></a>

## UExampleCharacterFXEditorSubsystem::CreateToolTargetFactories

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorSubsystem.cpp, строка 13 · function

```
void UExampleCharacterFXEditorSubsystem::CreateToolTargetFactories(TArray<TObjectPtr<UToolTargetFactory>> & Factories) const
```

AST · строки 13–18

```
15 Вызывает Factories.Add(NewObject<UStaticMeshToolTargetFactory>(ToolTargetManager))
16 Вызывает Factories.Add(NewObject<USkeletalMeshToolTargetFactory>(ToolTargetManager))
17 Вызывает Factories.Add(NewObject<UDynamicMeshComponentToolTargetFactory>(ToolTargetManager))
```

<a id="sym-226205"></a>

## UExampleCharacterFXEditorSubsystem::Initialize

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorSubsystem.cpp, строка 20 · function

```
void UExampleCharacterFXEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 20–34

```
24 Записывает в ToolTargetManager значение NewObject<UToolTargetManager>(this)
25 Вызывает ToolTargetManager->Initialize()
27 Объявляет — TArray<TObjectPtr<UToolTargetFactory>> ToolTargetFactories;
28 Вызывает CreateToolTargetFactories(ToolTargetFactories)
30 Перебор — for (const TObjectPtr<UToolTargetFactory>& Factory : ToolTargetFactories)
32   Вызывает ToolTargetManager->AddTargetFactory(Factory)
```

<a id="sym-226206"></a>

## UExampleCharacterFXEditorSubsystem::Deinitialize

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorSubsystem.cpp, строка 36 · function

```
void UExampleCharacterFXEditorSubsystem::Deinitialize()
```

AST · строки 36–40

```
38 Вызывает ToolTargetManager->Shutdown()
39 Записывает в ToolTargetManager значение nullptr
```

<a id="sym-226207"></a>

## UExampleCharacterFXEditorSubsystem::BuildTargets

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorSubsystem.cpp, строка 42 · function

```
void UExampleCharacterFXEditorSubsystem::BuildTargets(const TArray<TObjectPtr<UObject>> & ObjectsIn,const FToolTargetTypeRequirements & TargetRequirements,TArray<TObjectPtr<UToolTarget>> & TargetsOut)
```

AST · строки 42–56

```
46 Вызывает TargetsOut.Reset()
48 Перебор — for (UObject* Object : ObjectsIn)
50   Объявляет — UToolTarget* Target = ToolTargetManager->BuildTarget(Object, TargetRequirements);
51   Если (Target)
53     Вызывает TargetsOut.Add(Target)
```

<a id="sym-226208"></a>

## UExampleCharacterFXEditorSubsystem::AreObjectsValidTargets

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorSubsystem.cpp, строка 58 · function

```
bool UExampleCharacterFXEditorSubsystem::AreObjectsValidTargets(const TArray<UObject * > & InObjects) const
```

AST · строки 58–74

```
60 Если (InObjects.IsEmpty())
62   Возвращает false
65 Перебор — for (UObject* Object : InObjects)
67   Если (!ToolTargetManager->CanBuildTarget(Object, UExampleCharacterFXEditorMode::GetToolTargetRequirements()))
69     Возвращает false
73 Возвращает true
```

<a id="sym-226209"></a>

## UExampleCharacterFXEditorSubsystem::AreAssetsValidTargets

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorSubsystem.cpp, строка 76 · function

```
bool UExampleCharacterFXEditorSubsystem::AreAssetsValidTargets(const TArray<FAssetData> & InAssets) const
```

AST · строки 76–108

```
78 Если (InAssets.IsEmpty())
80   Возвращает false
86 Объявляет — auto IsValidStaticMeshAsset = [](const FAssetData& AssetData) { // The static mesh tool target checks GetNumSourceModels, which we can't do directly, hence our check of the LODs tag int32 NumLODs = 0; return AssetData.IsInstanceOf<UStaticMesh>() && AssetData.GetTagValue<int32>("LODs", NumLODs) && NumLODs > 0; };
92 Объявляет — auto IsValidSkeletalMeshAsset = [](const FAssetData& AssetData) { // The skeletal mesh tool targets don't seem to try to check the number of LODs, but the skeletal mesh tool target
		// uses an exact cast for the class, hence the '==' comparison here. return AssetData.GetClass() == USkeletalMesh::StaticClass(); };
99 Перебор — for (const FAssetData& AssetData : InAssets)
101   Если (!IsValidStaticMeshAsset(AssetData) && !IsValidSkeletalMeshAsset(AssetData))
103     Возвращает false
107 Возвращает true
```

<a id="sym-226210"></a>

## UExampleCharacterFXEditorSubsystem::AreAssetsValidTargets::__anonad6c83960102

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorSubsystem.cpp, строка 87 · function

```
UExampleCharacterFXEditorSubsystem::AreAssetsValidTargets::__anonad6c83960102(const FAssetData& AssetData)
```

Лямбда AST · строки 87–91

```
86 Захват лямбды — []
89 Объявляет — int32 NumLODs = 0;
90 Возвращает AssetData.IsInstanceOf<UStaticMesh>() && AssetData.GetTagValue<int32>("LODs", NumLODs) && NumLODs > 0
```

<a id="sym-226211"></a>

## UExampleCharacterFXEditorSubsystem::AreAssetsValidTargets::__anonad6c83960202

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorSubsystem.cpp, строка 93 · function

```
UExampleCharacterFXEditorSubsystem::AreAssetsValidTargets::__anonad6c83960202(const FAssetData& AssetData)
```

Лямбда AST · строки 93–97

```
92 Захват лямбды — []
96 Возвращает AssetData.GetClass() == USkeletalMesh::StaticClass()
```

<a id="sym-226212"></a>

## UExampleCharacterFXEditorSubsystem::StartExampleCharacterFXEditor

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorSubsystem.cpp, строка 110 · function

```
void UExampleCharacterFXEditorSubsystem::StartExampleCharacterFXEditor(TArray<TObjectPtr<UObject>> ObjectsToEdit)
```

AST · строки 110–146

```
119 Перебор — for (TObjectPtr<UObject>& Object : ObjectsToEdit)
121   Если (OpenedEditorInstances.Contains(Object))
123     Вызывает OpenedEditorInstances[Object]->GetInstanceInterface()->FocusWindow(Object)
124     Завершает вызов без значения
129 Объявляет — UExampleCharacterFXEditor* CharacterFXEditor = NewObject<UExampleCharacterFXEditor>();
133 Если (!ensure(AreObjectsValidTargets(ObjectsToEdit)))
135   Завершает вызов без значения
140 Вызывает CharacterFXEditor->Initialize(ObjectsToEdit)
142 Перебор — for (TObjectPtr<UObject>& Object : ObjectsToEdit)
144   Вызывает OpenedEditorInstances.Add(Object, CharacterFXEditor)
```

<a id="sym-226213"></a>

## UExampleCharacterFXEditorSubsystem::NotifyThatExampleCharacterFXEditorClosed

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorSubsystem.cpp, строка 148 · function

```
void UExampleCharacterFXEditorSubsystem::NotifyThatExampleCharacterFXEditorClosed(TArray<TObjectPtr<UObject>> ObjectsItWasEditing)
```

AST · строки 148–154

```
150 Перебор — for (TObjectPtr<UObject>& Object : ObjectsItWasEditing)
152   Вызывает OpenedEditorInstances.Remove(Object)
```

<a id="sym-226214"></a>

## FExampleCharacterFXEditorToolkit::FExampleCharacterFXEditorToolkit

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorToolkit.cpp, строка 15 · function

```
FExampleCharacterFXEditorToolkit::FExampleCharacterFXEditorToolkit(UAssetEditor * InOwningAssetEditor)
```

AST · строки 15–19

```
16 Инициализирует — : FBaseCharacterFXEditorToolkit(InOwningAssetEditor, FName("ExampleCharacterFXEditor"))
18 Вызывает check(Cast<UExampleCharacterFXEditor>(InOwningAssetEditor))
```

<a id="sym-226215"></a>

## FExampleCharacterFXEditorToolkit::~FExampleCharacterFXEditorToolkit

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorToolkit.cpp, строка 21 · function

```
FExampleCharacterFXEditorToolkit::~FExampleCharacterFXEditorToolkit()
```

AST · строки 21–38

```
26 Вызывает EditorModeManager->DestroyMode(GetEditorModeId())
31 Объявляет — UExampleCharacterFXEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<UExampleCharacterFXEditorSubsystem>();
32 Если (Subsystem)
34   Объявляет — TArray<TObjectPtr<UObject>> ObjectsWeWereEditing;
35   Вызывает OwningAssetEditor->GetObjectsToEdit(MutableView(ObjectsWeWereEditing))
36   Вызывает Subsystem->NotifyThatExampleCharacterFXEditorClosed(ObjectsWeWereEditing)
```

<a id="sym-226216"></a>

## FExampleCharacterFXEditorToolkit::GetEditorModeId

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorToolkit.cpp, строка 40 · function

```
FEditorModeID FExampleCharacterFXEditorToolkit::GetEditorModeId() const
```

AST · строки 40–43

```
42 Возвращает UExampleCharacterFXEditorMode::EM_ExampleCharacterFXEditorModeId
```

<a id="sym-226217"></a>

## FExampleCharacterFXEditorToolkit::GetToolkitName

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorToolkit.cpp, строка 45 · function

```
FText FExampleCharacterFXEditorToolkit::GetToolkitName() const
```

AST · строки 45–54

```
47 Объявляет — const TArray<UObject*>* Objects = GetObjectsCurrentlyBeingEdited();
48 Если (Objects->Num() == 1)
50   Возвращает FText::Format(LOCTEXT("ExampleCharacterFXEditorTabNameWithObject", "ExampleCharacterFXEditor: {0}"), GetLabelForObject((*Objects)[0]))
53 Возвращает LOCTEXT("ExampleCharacterFXEditor", "ExampleCharacterFXEditor: Multiple")
```

<a id="sym-226218"></a>

## FExampleCharacterFXEditorToolkit::GetToolkitFName

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorToolkit.cpp, строка 56 · function

```
FName FExampleCharacterFXEditorToolkit::GetToolkitFName() const
```

Возвращает результат FName с аргументами "ExampleCharacterFXEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает FName("ExampleCharacterFXEditor")
```

<a id="sym-226219"></a>

## FExampleCharacterFXEditorToolkit::GetBaseToolkitName

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Private/ExampleCharacterFXEditorToolkit.cpp, строка 61 · function

```
FText FExampleCharacterFXEditorToolkit::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "ExampleCharacterFXEditorToolkitName", "Example CharacterFX Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает LOCTEXT("ExampleCharacterFXEditorToolkitName", "Example CharacterFX Editor")
```

<a id="sym-226220"></a>

## UExampleCharacterFXEditor::CreateToolkit

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditor.h, строка 14 · prototype

```
TSharedPtr<FBaseAssetToolkit> UExampleCharacterFXEditor::CreateToolkit()
```

[Разбор связанной реализации](symbols-0227.md#sym-226173)

<a id="sym-226221"></a>

## FExampleCharacterFXEditorCommands::FExampleCharacterFXEditorCommands

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorCommands.h, строка 11 · prototype

```
FExampleCharacterFXEditorCommands::FExampleCharacterFXEditorCommands()
```

[Разбор связанной реализации](symbols-0227.md#sym-226174)

<a id="sym-226222"></a>

## FExampleCharacterFXEditorCommands::RegisterCommands

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorCommands.h, строка 14 · prototype

```
void FExampleCharacterFXEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0227.md#sym-226175)

Комментарий исходника

```
TInteractiveToolCommands<> interface
```

<a id="sym-226223"></a>

## FExampleCharacterFXEditorCommands::GetToolDefaultObjectList

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorCommands.h, строка 15 · function

```
void FExampleCharacterFXEditorCommands::GetToolDefaultObjectList(TArray<UInteractiveTool * > & ToolCDOs)
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-226224"></a>

## UExampleCharacterFXEditorMode::UExampleCharacterFXEditorMode

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorMode.h, строка 17 · prototype

```
UExampleCharacterFXEditorMode::UExampleCharacterFXEditorMode()
```

[Разбор связанной реализации](symbols-0227.md#sym-226176)

<a id="sym-226225"></a>

## UExampleCharacterFXEditorMode::GetToolTargetRequirements

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorMode.h, строка 22 · prototype

```
const FToolTargetTypeRequirements & UExampleCharacterFXEditorMode::GetToolTargetRequirements()
```

[Разбор связанной реализации](symbols-0227.md#sym-226178)

Комментарий исходника

```
Gets the tool target requirements for the mode.
```

<a id="sym-226226"></a>

## UExampleCharacterFXEditorMode::SceneBoundingBox

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorMode.h, строка 24 · prototype

```
FBox UExampleCharacterFXEditorMode::SceneBoundingBox() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226189)

<a id="sym-226227"></a>

## UExampleCharacterFXEditorMode::CreateToolkit

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorMode.h, строка 29 · prototype

```
void UExampleCharacterFXEditorMode::CreateToolkit()
```

[Разбор связанной реализации](symbols-0227.md#sym-226181)

Комментарий исходника

```
UEdMode overrides
```

<a id="sym-226228"></a>

## UExampleCharacterFXEditorMode::BindCommands

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorMode.h, строка 30 · prototype

```
void UExampleCharacterFXEditorMode::BindCommands()
```

[Разбор связанной реализации](symbols-0227.md#sym-226182)

<a id="sym-226229"></a>

## UExampleCharacterFXEditorMode::Exit

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorMode.h, строка 31 · prototype

```
void UExampleCharacterFXEditorMode::Exit()
```

[Разбор связанной реализации](symbols-0227.md#sym-226177)

<a id="sym-226230"></a>

## UExampleCharacterFXEditorMode::AddToolTargetFactories

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorMode.h, строка 34 · prototype

```
void UExampleCharacterFXEditorMode::AddToolTargetFactories()
```

[Разбор связанной реализации](symbols-0227.md#sym-226179)

Комментарий исходника

```
UBaseCharacterFXEditorMode overrides
```

<a id="sym-226231"></a>

## UExampleCharacterFXEditorMode::RegisterTools

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorMode.h, строка 35 · prototype

```
void UExampleCharacterFXEditorMode::RegisterTools()
```

[Разбор связанной реализации](symbols-0227.md#sym-226180)

<a id="sym-226232"></a>

## UExampleCharacterFXEditorMode::CreateToolTargets

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorMode.h, строка 36 · prototype

```
void UExampleCharacterFXEditorMode::CreateToolTargets(const TArray<TObjectPtr<UObject>> & AssetsIn)
```

[Разбор связанной реализации](symbols-0227.md#sym-226187)

<a id="sym-226233"></a>

## UExampleCharacterFXEditorMode::InitializeTargets

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorMode.h, строка 38 · prototype

```
void UExampleCharacterFXEditorMode::InitializeTargets(const TArray<TObjectPtr<UObject>> & AssetsIn)
```

[Разбор связанной реализации](symbols-0227.md#sym-226188)

<a id="sym-226234"></a>

## FExampleCharacterFXEditorModeToolkit::BuildToolPalette

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorModeToolkit.h, строка 18 · prototype

```
void FExampleCharacterFXEditorModeToolkit::BuildToolPalette(FName PaletteName,class FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0227.md#sym-226193)

Комментарий исходника

```
For a specific tool palette category, construct and fill ToolbarBuilder with the category's tools *
```

<a id="sym-226235"></a>

## FExampleCharacterFXEditorModeToolkit::GetActiveToolIcon

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorModeToolkit.h, строка 21 · prototype

```
const FSlateBrush * FExampleCharacterFXEditorModeToolkit::GetActiveToolIcon(const FString & Identifier) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226192)

Комментарий исходника

```
FBaseCharacterFXEditorModeToolkit
```

<a id="sym-226236"></a>

## FExampleCharacterFXEditorModeToolkit::GetToolkitFName

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorModeToolkit.h, строка 24 · prototype

```
FName FExampleCharacterFXEditorModeToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226190)

Комментарий исходника

```
IToolkit
```

<a id="sym-226237"></a>

## FExampleCharacterFXEditorModeToolkit::GetBaseToolkitName

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorModeToolkit.h, строка 25 · prototype

```
FText FExampleCharacterFXEditorModeToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226191)

<a id="sym-226238"></a>

## FExampleCharacterFXEditorModule::StartupModule

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorModule.h, строка 20 · prototype

```
void FExampleCharacterFXEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0227.md#sym-226194)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-226239"></a>

## FExampleCharacterFXEditorModule::ShutdownModule

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorModule.h, строка 21 · prototype

```
void FExampleCharacterFXEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0227.md#sym-226195)

<a id="sym-226240"></a>

## FExampleCharacterFXEditorModule::RegisterMenus

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorModule.h, строка 26 · prototype

```
void FExampleCharacterFXEditorModule::RegisterMenus()
```

[Разбор связанной реализации](symbols-0227.md#sym-226196)

Комментарий исходника

```
NOTE: Only necessary because we want to allow opening specific asset types from the content browser
```

<a id="sym-226241"></a>

## FExampleCharacterFXEditorStyle::Get

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorStyle.h, строка 18 · prototype

```
FExampleCharacterFXEditorStyle & FExampleCharacterFXEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0227.md#sym-226203)

Комментарий исходника

```
Access the singleton instance for this style set
```

<a id="sym-226242"></a>

## FExampleCharacterFXEditorStyle::InContent

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorStyle.h, строка 21 · prototype

```
FString FExampleCharacterFXEditorStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0227.md#sym-226200)

<a id="sym-226243"></a>

## FExampleCharacterFXEditorStyle::FExampleCharacterFXEditorStyle

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorStyle.h, строка 23 · prototype

```
FExampleCharacterFXEditorStyle::FExampleCharacterFXEditorStyle()
```

[Разбор связанной реализации](symbols-0227.md#sym-226201)

<a id="sym-226244"></a>

## FExampleCharacterFXEditorStyle::~FExampleCharacterFXEditorStyle

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorStyle.h, строка 24 · prototype

```
FExampleCharacterFXEditorStyle::~FExampleCharacterFXEditorStyle()
```

[Разбор связанной реализации](symbols-0227.md#sym-226202)

<a id="sym-226245"></a>

## UExampleCharacterFXEditorSubsystem::Initialize

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorSubsystem.h, строка 33 · prototype

```
void UExampleCharacterFXEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0227.md#sym-226205)

<a id="sym-226246"></a>

## UExampleCharacterFXEditorSubsystem::Deinitialize

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorSubsystem.h, строка 34 · prototype

```
void UExampleCharacterFXEditorSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0227.md#sym-226206)

<a id="sym-226247"></a>

## UExampleCharacterFXEditorSubsystem::BuildTargets

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorSubsystem.h, строка 37 · prototype

```
void UExampleCharacterFXEditorSubsystem::BuildTargets(const TArray<TObjectPtr<UObject>> & ObjectsIn,const FToolTargetTypeRequirements & TargetRequirements,TArray<TObjectPtr<UToolTarget>> & TargetsOut)
```

[Разбор связанной реализации](symbols-0227.md#sym-226207)

Комментарий исходника

```
Tries to build the core targets that provide meshes for tools to work on.
```

<a id="sym-226248"></a>

## UExampleCharacterFXEditorSubsystem::AreObjectsValidTargets

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorSubsystem.h, строка 42 · prototype

```
bool UExampleCharacterFXEditorSubsystem::AreObjectsValidTargets(const TArray<UObject * > & InObjects) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226208)

Комментарий исходника

```
Checks that all of the objects are valid targets for an editor session.
```

<a id="sym-226249"></a>

## UExampleCharacterFXEditorSubsystem::AreAssetsValidTargets

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorSubsystem.h, строка 50 · prototype

```
bool UExampleCharacterFXEditorSubsystem::AreAssetsValidTargets(const TArray<FAssetData> & InAssets) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226209)

Комментарий исходника

```
Checks that all of the assets are valid targets for an editor session. This
is preferable over AreObjectsValidTargets when we have FAssetData because it
allows us to avoid forcing a load of the underlying UObjects (for instance to
avoid triggering a load when right clicking an asset in the content browser).
```

<a id="sym-226250"></a>

## UExampleCharacterFXEditorSubsystem::StartExampleCharacterFXEditor

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorSubsystem.h, строка 57 · prototype

```
void UExampleCharacterFXEditorSubsystem::StartExampleCharacterFXEditor(TArray<TObjectPtr<UObject>> ObjectsToEdit)
```

[Разбор связанной реализации](symbols-0227.md#sym-226212)

Комментарий исходника

```
Either brings to the front an existing editor instance that is editing one of
these objects, if one exists, or starts up a new instance editing all of these
objects.
```

<a id="sym-226251"></a>

## UExampleCharacterFXEditorSubsystem::NotifyThatExampleCharacterFXEditorClosed

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorSubsystem.h, строка 63 · prototype

```
void UExampleCharacterFXEditorSubsystem::NotifyThatExampleCharacterFXEditorClosed(TArray<TObjectPtr<UObject>> ObjectsItWasEditing)
```

[Разбор связанной реализации](symbols-0227.md#sym-226213)

Комментарий исходника

```
Needs to be called when an editor instance is closed so that the subsystem knows
to create a new one for these objects if they are opened again.
```

<a id="sym-226252"></a>

## UExampleCharacterFXEditorSubsystem::CreateToolTargetFactories

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorSubsystem.h, строка 78 · prototype

```
void UExampleCharacterFXEditorSubsystem::CreateToolTargetFactories(TArray<TObjectPtr<UToolTargetFactory>> & Factories) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226204)

Комментарий исходника

```
Create tool target factories based on what type of tool targets are supported
```

<a id="sym-226253"></a>

## FExampleCharacterFXEditorToolkit::FExampleCharacterFXEditorToolkit

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorToolkit.h, строка 11 · prototype

```
FExampleCharacterFXEditorToolkit::FExampleCharacterFXEditorToolkit(UAssetEditor * InOwningAssetEditor)
```

[Разбор связанной реализации](symbols-0227.md#sym-226214)

<a id="sym-226254"></a>

## FExampleCharacterFXEditorToolkit::~FExampleCharacterFXEditorToolkit

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorToolkit.h, строка 12 · prototype

```
FExampleCharacterFXEditorToolkit::~FExampleCharacterFXEditorToolkit()
```

[Разбор связанной реализации](symbols-0227.md#sym-226215)

<a id="sym-226255"></a>

## FExampleCharacterFXEditorToolkit::GetToolkitName

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorToolkit.h, строка 14 · prototype

```
FText FExampleCharacterFXEditorToolkit::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226217)

<a id="sym-226256"></a>

## FExampleCharacterFXEditorToolkit::GetToolkitFName

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorToolkit.h, строка 15 · prototype

```
FName FExampleCharacterFXEditorToolkit::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226218)

<a id="sym-226257"></a>

## FExampleCharacterFXEditorToolkit::GetBaseToolkitName

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorToolkit.h, строка 16 · prototype

```
FText FExampleCharacterFXEditorToolkit::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226219)

<a id="sym-226258"></a>

## FExampleCharacterFXEditorToolkit::GetEditorModeId

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorToolkit.h, строка 21 · prototype

```
FEditorModeID FExampleCharacterFXEditorToolkit::GetEditorModeId() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226216)

Комментарий исходника

```
FBaseCharacterFXEditorToolkit overrides
```

<a id="sym-226259"></a>

## UExampleCharacterFXEditorUISubsystem::GetModuleName

Plugins/Experimental/CharacterFXEditor/ExampleCharacterFXEditor/Source/ExampleCharacterFXEditor/Public/ExampleCharacterFXEditorUISubsystem.h, строка 15 · function

```
FName UExampleCharacterFXEditorUISubsystem::GetModuleName() const
```

Возвращает результат FName с аргументами "ExampleCharacterFXEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает FName("ExampleCharacterFXEditor")
```

<a id="sym-226260"></a>

## ACineCameraAttachMount::ACineCameraAttachMount

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraAttachMount.cpp, строка 24 · function

```
ACineCameraAttachMount::ACineCameraAttachMount(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–47

```
25 Инициализирует — : Super(ObjectInitializer)
27 Записывает в PrimaryActorTick.bCanEverTick значение true
29 Ветка препроцессора — #if WITH_EDITORONLY_DATA
30   Записывает в bShowPreviewMeshes значение true
31   Записывает в PreviewMeshScale значение 1.f
34 Объявляет — USceneComponent* SceneRoot = CreateDefaultSubobject<USceneComponent>("Root");
35 Вызывает SetRootComponent(SceneRoot)
37 Записывает в SpringArmComponent значение CreateDefaultSubobject<USpringArmComponent>(TEXT("SpringArm"))
38 Вызывает SpringArmComponent->AttachToComponent(SceneRoot, FAttachmentTransformRules::KeepRelativeTransform)
39 Записывает в SpringArmComponent->bDoCollisionTest значение false
40 Записывает в SpringArmComponent->bEnableCameraLag значение true
41 Записывает в SpringArmComponent->bEnableCameraRotationLag значение true
42 Записывает в SpringArmComponent->TargetArmLength значение 0
44 Ветка препроцессора — #if WITH_EDITOR
45   Вызывает CreatePreviewMesh()
```

<a id="sym-226261"></a>

## ACineCameraAttachMount::Tick

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraAttachMount.cpp, строка 49 · function

```
void ACineCameraAttachMount::Tick(float DeltaTime)
```

AST · строки 49–60

```
51 Вызывает Super::Tick(DeltaTime)
52 Ветка препроцессора — #if WITH_EDITOR
53   Если (bConstraintUpdated)
55     Вызывает GUnrealEd->UpdatePivotLocationForSelection()
56     Записывает в bConstraintUpdated значение false
58   Вызывает UpdatePreviewMeshes()
```

<a id="sym-226262"></a>

## ACineCameraAttachMount::ShouldTickIfViewportsOnly

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraAttachMount.cpp, строка 62 · function

```
bool ACineCameraAttachMount::ShouldTickIfViewportsOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–65

```
64 Возвращает true
```

<a id="sym-226263"></a>

## ACineCameraAttachMount::GetDefaultAttachComponent

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraAttachMount.cpp, строка 67 · function

```
USceneComponent * ACineCameraAttachMount::GetDefaultAttachComponent() const
```

AST · строки 67–70

```
69 Возвращает SpringArmComponent
```

<a id="sym-226264"></a>

## ACineCameraAttachMount::PostEditChangeProperty

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraAttachMount.cpp, строка 73 · function

```
void ACineCameraAttachMount::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 73–98

```
75 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
76 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
77 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ACineCameraAttachMount, TargetActor) || PropertyName == GET_MEMBER_NAME_CHECKED(ACineCameraAttachMount, TargetSocket))
80   Вызывает CreateConstraint()
82 Иначе
82   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ACineCameraAttachMount, bEnableLocationLag))
84     Записывает в SpringArmComponent->bEnableCameraLag значение bEnableLocationLag
86   Иначе
86     Если (PropertyName == GET_MEMBER_NAME_CHECKED(ACineCameraAttachMount, bEnableRotationLag))
88       Записывает в SpringArmComponent->bEnableCameraRotationLag значение bEnableRotationLag
90     Иначе
90       Если (PropertyName == GET_MEMBER_NAME_CHECKED(ACineCameraAttachMount, LocationLagSpeed))
92         Записывает в SpringArmComponent->CameraLagSpeed значение LocationLagSpeed
94       Иначе
94         Если (PropertyName == GET_MEMBER_NAME_CHECKED(ACineCameraAttachMount, RotationLagSpeed))
96           Записывает в SpringArmComponent->CameraRotationLagSpeed значение RotationLagSpeed
```

<a id="sym-226265"></a>

## ACineCameraAttachMount::PostEditChangeChainProperty

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraAttachMount.cpp, строка 100 · function

```
void ACineCameraAttachMount::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 100–108

```
102 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
103 Объявляет — const FName StructName = PropertyChangedEvent.PropertyChain.GetActiveMemberNode()->GetValue()->GetFName();
104 Если (StructName == GET_MEMBER_NAME_CHECKED(ACineCameraAttachMount, TransformFilter))
106   Вызывает UpdateAxisFilter()
```

<a id="sym-226266"></a>

## ACineCameraAttachMount::UpdateAxisFilter

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraAttachMount.cpp, строка 111 · function

```
void ACineCameraAttachMount::UpdateAxisFilter()
```

AST · строки 111–117

```
113 Если (UTickableParentConstraint* Constraint = GetConstraint())
115   Записывает в Constraint->TransformFilter значение TransformFilter
```

<a id="sym-226267"></a>

## ACineCameraAttachMount::CreateConstraint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraAttachMount.cpp, строка 119 · function

```
void ACineCameraAttachMount::CreateConstraint()
```

AST · строки 119–145

```
121 Объявляет — UWorld* World = GetWorld();
122 Объявляет — TArray< TWeakObjectPtr<UTickableConstraint> > Constraints;
123 Вызывает UE::TransformConstraintUtil::GetParentConstraints(World, this, Constraints)
125 Перебор — for (const TWeakObjectPtr<UTickableConstraint>& Constraint : Constraints)
127   Объявляет — FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
128   Вызывает Controller.RemoveConstraint(Constraint.Get())
131 Если (!TargetActor.IsValid())
133   Завершает вызов без значения
136 Объявляет — UTickableTransformConstraint* Constraint = UE::TransformConstraintUtil::CreateAndAddFromObjects(World, TargetActor.Get(), TargetSocket, this, NAME_None, ETransformConstraintType::Parent);
137 Если (Constraint)
139   Записывает в Constraint->bDynamicOffset значение true
140   Записывает в Cast<UTickableParentConstraint>(Constraint)->OffsetTransform значение FTransform::Identity
141   Объявляет — FConstraintsManagerController& Controller = FConstraintsManagerController::Get(World);
142   Вызывает Controller.StaticConstraintCreated(Constraint)
144 Записывает в bConstraintUpdated значение true
```

<a id="sym-226268"></a>

## ACineCameraAttachMount::GetConstraint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraAttachMount.cpp, строка 147 · function

```
UTickableParentConstraint * ACineCameraAttachMount::GetConstraint()
```

AST · строки 147–157

```
149 Объявляет — UWorld* World = GetWorld();
150 Объявляет — TArray< TWeakObjectPtr<UTickableConstraint> > Constraints;
151 Вызывает UE::TransformConstraintUtil::GetParentConstraints(World, this, Constraints)
152 Если (Constraints.Num() == 0)
154   Возвращает nullptr
156 Возвращает Cast<UTickableParentConstraint>(Constraints[0].Get())
```

<a id="sym-226269"></a>

## ACineCameraAttachMount::ResetLocationOffset

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraAttachMount.cpp, строка 159 · function

```
void ACineCameraAttachMount::ResetLocationOffset()
```

AST · строки 159–166

```
161 Если (UTickableParentConstraint* Constraint = GetConstraint())
163   Вызывает Constraint->OffsetTransform.SetLocation(FVector::ZeroVector)
164   Записывает в bConstraintUpdated значение true
```

<a id="sym-226270"></a>

## ACineCameraAttachMount::ResetRotationOffset

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraAttachMount.cpp, строка 168 · function

```
void ACineCameraAttachMount::ResetRotationOffset()
```

AST · строки 168–175

```
170 Если (UTickableParentConstraint* Constraint = GetConstraint())
172   Вызывает Constraint->OffsetTransform.SetRotation(FQuat::Identity)
173   Записывает в bConstraintUpdated значение true
```

<a id="sym-226271"></a>

## ACineCameraAttachMount::ZeroRoll

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraAttachMount.cpp, строка 177 · function

```
void ACineCameraAttachMount::ZeroRoll()
```

AST · строки 177–195

```
179 Если (UTickableParentConstraint* Constraint = GetConstraint())
181   Объявляет — FTransform ParentTransform = Constraint->GetParentGlobalTransform();
182   Объявляет — FTransform ChildTransform = Constraint->GetChildGlobalTransform();
183   Объявляет — FRotator WorldRot = ChildTransform.Rotator();
184   Записывает в WorldRot.Roll значение 0
185   Вызывает ChildTransform.SetRotation(FQuat(WorldRot))
186   Записывает в Constraint->OffsetTransform значение ChildTransform.GetRelativeTransform(ParentTransform)
187   Записывает в bConstraintUpdated значение true
189 Иначе
191   Объявляет — FRotator WorldRot = RootComponent->GetComponentRotation();
192   Записывает в WorldRot.Roll значение 0
193   Вызывает RootComponent->SetWorldRotation(WorldRot)
```

<a id="sym-226272"></a>

## ACineCameraAttachMount::ZeroTilt

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraAttachMount.cpp, строка 197 · function

```
void ACineCameraAttachMount::ZeroTilt()
```

AST · строки 197–215

```
199 Если (UTickableParentConstraint* Constraint = GetConstraint())
201   Объявляет — FTransform ParentTransform = Constraint->GetParentGlobalTransform();
202   Объявляет — FTransform ChildTransform = Constraint->GetChildGlobalTransform();
203   Объявляет — FRotator WorldRot = ChildTransform.Rotator();
204   Записывает в WorldRot.Pitch значение 0
205   Вызывает ChildTransform.SetRotation(FQuat(WorldRot))
206   Записывает в Constraint->OffsetTransform значение ChildTransform.GetRelativeTransform(ParentTransform)
207   Записывает в bConstraintUpdated значение true
209 Иначе
211   Объявляет — FRotator WorldRot = RootComponent->GetComponentRotation();
212   Записывает в WorldRot.Pitch значение 0
213   Вызывает RootComponent->SetWorldRotation(WorldRot)
```

<a id="sym-226273"></a>

## ACineCameraAttachMount::SetEnableLocationLag

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraAttachMount.cpp, строка 217 · function

```
void ACineCameraAttachMount::SetEnableLocationLag(bool bEnabled)
```

AST · строки 217–220

```
219 Записывает в SpringArmComponent->bEnableCameraLag значение bEnableLocationLag = bEnabled
```

<a id="sym-226274"></a>

## ACineCameraAttachMount::SetEnableRotationLag

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraAttachMount.cpp, строка 222 · function

```
void ACineCameraAttachMount::SetEnableRotationLag(bool bEnabled)
```

AST · строки 222–225

```
224 Записывает в SpringArmComponent->bEnableCameraRotationLag значение bEnableRotationLag = bEnabled
```

<a id="sym-226275"></a>

## ACineCameraAttachMount::SetLocationLagSpeed

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraAttachMount.cpp, строка 227 · function

```
void ACineCameraAttachMount::SetLocationLagSpeed(float Speed)
```

AST · строки 227–230

```
229 Записывает в SpringArmComponent->CameraLagSpeed значение LocationLagSpeed = Speed
```

<a id="sym-226276"></a>

## ACineCameraAttachMount::SetRotationLagSpeed

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraAttachMount.cpp, строка 232 · function

```
void ACineCameraAttachMount::SetRotationLagSpeed(float Speed)
```

AST · строки 232–235

```
234 Записывает в SpringArmComponent->CameraRotationLagSpeed значение RotationLagSpeed = Speed
```

<a id="sym-226277"></a>

## ACineCameraAttachMount::SetTransformFilter

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraAttachMount.cpp, строка 237 · function

```
void ACineCameraAttachMount::SetTransformFilter(const FTransformFilter & InFilter)
```

AST · строки 237–241

```
239 Записывает в TransformFilter значение InFilter
240 Вызывает UpdateAxisFilter()
```

<a id="sym-226278"></a>

## ACineCameraAttachMount::CreatePreviewMesh

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraAttachMount.cpp, строка 245 · function

```
void ACineCameraAttachMount::CreatePreviewMesh()
```

AST · строки 245–263

```
247 Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> PreviewMesh(TEXT("/CineCameraRigs/AttachMount/SM_CineCameraAttachMount_PreviewMesh.SM_CineCameraAttachMount_PreviewMesh"));
248 Записывает в PreviewMesh_Root значение CreateOptionalDefaultSubobject<UStaticMeshComponent>(TEXT("PreviewMesh_Root"))
249 Если (PreviewMesh_Root)
251   Вызывает PreviewMesh_Root->SetStaticMesh(PreviewMesh.Object)
252   Вызывает PreviewMesh_Root->SetIsVisualizationComponent(true)
253   Вызывает PreviewMesh_Root->SetVisibility(bShowPreviewMeshes)
254   Вызывает PreviewMesh_Root->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
255   Записывает в PreviewMesh_Root->bHiddenInGame значение true
256   Записывает в PreviewMesh_Root->CastShadow значение false
257   Вызывает PreviewMesh_Root->SetWorldScale3D(FVector(PreviewMeshScale, PreviewMeshScale, PreviewMeshScale))
258   Вызывает PreviewMesh_Root->SetupAttachment(RootComponent)
261 Объявляет — static ConstructorHelpers::FObjectFinder<UStaticMesh> MountMeshData(TEXT("/Engine/EditorMeshes/Camera/SM_RailRig_Mount.SM_RailRig_Mount"));
262 Записывает в MountMesh значение MountMeshData.Object
```

<a id="sym-226279"></a>

## ACineCameraAttachMount::UpdatePreviewMeshes

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraAttachMount.cpp, строка 265 · function

```
void ACineCameraAttachMount::UpdatePreviewMeshes()
```

AST · строки 265–316

```
267 Если (PreviewMesh_Root)
269   Вызывает PreviewMesh_Root->SetVisibility(bShowPreviewMeshes)
270   Вызывает PreviewMesh_Root->SetWorldScale3D(FVector(PreviewMeshScale, PreviewMeshScale, PreviewMeshScale))
273 Объявляет — TArray< AActor* > AttachedActors;
274 Вызывает GetAttachedActors(AttachedActors)
276 Если (PreviewMeshes_Mount.Num() != AttachedActors.Num())
278   Перебор — for (UStaticMeshComponent* PreviewMesh : PreviewMeshes_Mount)
280     Вызывает PreviewMesh->UnregisterComponent()
281     Вызывает PreviewMesh->Modify()
282     Вызывает PreviewMesh->DestroyComponent()
284   Вызывает PreviewMeshes_Mount.Empty()
286   Цикл — for (int Index = 0; Index < AttachedActors.Num(); ++Index)
288     Объявляет — UStaticMeshComponent* const PreviewMesh = NewObject<UStaticMeshComponent>(this);
289     Если (PreviewMesh)
291       Вызывает PreviewMesh->SetStaticMesh(MountMesh)
292       Вызывает PreviewMesh->SetIsVisualizationComponent(true)
293       Вызывает PreviewMesh->SetVisibility(bShowPreviewMeshes)
294       Вызывает PreviewMesh->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
295       Записывает в PreviewMesh->bHiddenInGame значение true
296       Записывает в PreviewMesh->CastShadow значение false
297       Вызывает PreviewMesh->SetWorldScale3D(FVector(PreviewMeshScale, PreviewMeshScale, PreviewMeshScale))
298       Вызывает PreviewMesh->SetupAttachment(RootComponent)
299       Вызывает PreviewMesh->RegisterComponent()
301       Вызывает PreviewMeshes_Mount.Add(PreviewMesh)
306 Вызывает check(PreviewMeshes_Mount.Num() == AttachedActors.Num())
308 Цикл — for (int Index = 0; Index < PreviewMeshes_Mount.Num(); ++Index)
310   Объявляет — const FTransform TargetXform = AttachedActors[Index]->GetActorTransform();
311   Вызывает PreviewMeshes_Mount[Index]->SetWorldLocation(TargetXform.GetLocation())
312   Вызывает PreviewMeshes_Mount[Index]->SetVisibility(bShowPreviewMeshes)
313   Вызывает PreviewMeshes_Mount[Index]->SetWorldScale3D(FVector(PreviewMeshScale, PreviewMeshScale, PreviewMeshScale))
```

<a id="sym-226280"></a>

## ACineCameraRigRail::ACineCameraRigRail

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 34 · function

```
ACineCameraRigRail::ACineCameraRigRail(const FObjectInitializer & ObjectInitializer)
```

AST · строки 34–74

```
35 Инициализирует — : Super(ObjectInitializer .SetDefaultSubobjectClass<UCineSplineComponent>(TEXT("RailSplineComponent")) )
39 Записывает в CineSplineComponent значение Cast<UCineSplineComponent>(GetRailSplineComponent())
40 Если (CineSplineComponent != nullptr)
42   Вызывает CineSplineComponent->OnSplineEdited.AddUObject(this, &ACineCameraRigRail::OnSplineEdited)
43   Записывает в CineSplineComponent->Duration значение 10.0f
46 Объявляет — UMaterialInterface* DefaultMaterial = GetDefault<UCineCameraRigRailSettings>()->DefaultSplineMeshMaterial.LoadSynchronous();
47 Если (DefaultMaterial)
49   Записывает в SplineMeshMaterial значение DefaultMaterial
52 Объявляет — UTexture2D* DefaultTexture = GetDefault<UCineCameraRigRailSettings>()->DefaultSplineMeshTexture.LoadSynchronous();
53 Если (DefaultTexture)
55   Записывает в SplineMeshTexture значение DefaultTexture
58 Записывает в bLockOrientationToRail значение true
59 Вызывает SetActorHiddenInGame(true)
61 Ветка препроцессора — #if WITH_EDITORONLY_DATA
62   Если (PreviewMesh_Mount)
64     Записывает в PreviewMesh_Mount->bHiddenInGame значение false
68 Ветка препроцессора — #if WITH_EDITOR
69   Если (!IsInAsyncLoadingThread())
71     Вызывает ConditionalRegisterTimerManager()
```

<a id="sym-226281"></a>

## ACineCameraRigRail::ConditionalRegisterTimerManager

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 77 · function

```
void ACineCameraRigRail::ConditionalRegisterTimerManager()
```

AST · строки 77–83

```
79 Если (!SequencerCheckHandle.IsValid() && !IsTemplate() && GEditor)
81   Вызывает GEditor->GetTimerManager()->SetTimer(SequencerCheckHandle, this, &ACineCameraRigRail::OnSequencerCheck, 1.0, true)
```

<a id="sym-226282"></a>

## ACineCameraRigRail::UpdateRailComponents

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 86 · function

```
void ACineCameraRigRail::UpdateRailComponents()
```

AST · строки 86–209

```
88 Если (CineSplineComponent == nullptr)
90   Завершает вызов без значения
93 Если (!GetWorld())
95   Завершает вызов без значения
99 Объявляет — FVector SplinePosition;
100 Объявляет — FQuat SplineQuat;
101 Объявляет — float InputKey = 0.0f;
103 Если (bUseAbsolutePosition)
105   Записывает в InputKey значение CineSplineComponent->GetInputKeyAtPosition(AbsolutePositionOnRail)
106   Записывает в SplinePosition значение CineSplineComponent->GetLocationAtSplineInputKey(InputKey, ESplineCoordinateSpace::World)
107   Записывает в SplineQuat значение CineSplineComponent->GetQuaternionAtSplineInputKey(InputKey, ESplineCoordinateSpace::World)
109 Иначе
111   Объявляет — float const SplineLen = CineSplineComponent->GetSplineLength();
112   Записывает в SplinePosition значение CineSplineComponent->GetLocationAtDistanceAlongSpline(CurrentPositionOnRail * SplineLen, ESplineCoordinateSpace::World)
113   Записывает в SplineQuat значение CineSplineComponent->GetQuaternionAtDistanceAlongSpline(CurrentPositionOnRail * SplineLen, ESplineCoordinateSpace::World)
114   Записывает в InputKey значение CineSplineComponent->GetInputKeyValueAtDistanceAlongSpline(CurrentPositionOnRail * SplineLen)
117 Если (bUsePointRotation)
119   Записывает в SplineQuat значение CineSplineComponent->GetComponentTransform().GetRotation() * CineSplineComponent->GetPointRotationAtSplineInputKey(InputKey)
122 Если (USceneComponent* AttachComponent = GetDefaultAttachComponent())
124   Объявляет — FVector Position = GetActorLocation();
125   Объявляет — FRotator Rotation = GetActorRotation();
127   Если (bAttachLocationX)
129     Записывает в Position.X значение SplinePosition.X
131   Если (bAttachLocationY)
133     Записывает в Position.Y значение SplinePosition.Y
135   Если (bAttachLocationZ)
137     Записывает в Position.Z значение SplinePosition.Z
139   Если (bAttachRotationX && bLockOrientationToRail)
141     Записывает в Rotation.Roll значение SplineQuat.Rotator().Roll
143   Если (bAttachRotationY && bLockOrientationToRail)
145     Записывает в Rotation.Pitch значение SplineQuat.Rotator().Pitch
147   Если (bAttachRotationZ && bLockOrientationToRail)
149     Записывает в Rotation.Yaw значение SplineQuat.Rotator().Yaw
151   Вызывает AttachComponent->SetWorldTransform(FTransform(Rotation, Position))
154 Объявляет — TArray< AActor* > AttachedActors;
155 Вызывает GetAttachedActors(AttachedActors)
157 Объявляет — float FocalLengthValue = CineSplineComponent->GetFloatPropertyAtSplineInputKey(InputKey, FName("FocalLength"));
158 Объявляет — float ApertureValue = CineSplineComponent->GetFloatPropertyAtSplineInputKey(InputKey, FName("Aperture"));
159 Объявляет — float FocusDistanceValue = CineSplineComponent->GetFloatPropertyAtSplineInputKey(InputKey, FName("FocusDistance"));
160 Перебор — for (AActor* AttachedActor : AttachedActors)
162   Если (UCineCameraComponent* CameraComponent = Cast<UCineCameraComponent>(AttachedActor->GetComponentByClass(UCineCameraComponent::StaticClass())))
164     Если (bInheritFocusDistance)
166       Записывает в CameraComponent->FocusSettings.ManualFocusDistance значение FocusDistanceValue
168     Если (bInheritFocalLength)
170       Вызывает CameraComponent->SetCurrentFocalLength(FocalLengthValue)
172     Если (bInheritAperture)
174       Вызывает CameraComponent->SetCurrentAperture(ApertureValue)
178 Ветка препроцессора — #if WITH_EDITOR
179   Если (GIsEditor)
181     Объявляет — const UWorld* const MyWorld = GetWorld();
182     Если (MyWorld && !MyWorld->IsGameWorld())
184       Вызывает UpdatePreviewMeshes()
190     Объявляет — int32 NumSegments = PreviewRailMeshSegments.Num();
191     Если (NumSegments != SplineMeshMIDs.Num())
193       Вызывает UpdateSplineMeshMID()
195     Цикл — for (int Index = 0; Index < NumSegments; ++Index)
197       Объявляет — USplineMeshComponent* SplineMeshComp = PreviewRailMeshSegments[Index];
198       Если (SplineMeshComp)
200         Записывает в SplineMeshComp->bHiddenInGame значение false
201         Если (SplineMeshMIDs.Num() > Index && IsValid(SplineMeshMIDs[Index]))
203           Вызывает SplineMeshComp->SetMaterial(0, SplineMeshMIDs[Index])
```

<a id="sym-226283"></a>

## ACineCameraRigRail::UpdateSplineMeshMID

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 211 · function

```
void ACineCameraRigRail::UpdateSplineMeshMID()
```

AST · строки 211–250

```
213 Если (GetWorld())
215   Если (IsValid(SplineMeshMaterial))
217     Объявляет — int32 const NumSplinePoints = RailSplineComponent->GetNumberOfSplinePoints();
218     Объявляет — int32 const NumNeededMIDs = FMath::Max(0, NumSplinePoints - 1);
219     Если (SplineMeshMIDs.Num() > NumNeededMIDs)
221       Объявляет — int32 const NumToRemove = SplineMeshMIDs.Num() - NumNeededMIDs;
222       Цикл — for (int32 Index = 0; Index < NumToRemove; ++Index)
224         Вызывает SplineMeshMIDs.Pop()
227     Иначе
229       Объявляет — int32 const NumToAdd = NumNeededMIDs - SplineMeshMIDs.Num();
230       Цикл — for (int Index = 0; Index < NumToAdd; ++Index)
232         Объявляет — UMaterialInstanceDynamic* SplineMeshMID = UMaterialInstanceDynamic::Create(SplineMeshMaterial, nullptr, MakeUniqueObjectName(GetTransientPackage(), UMaterialInstanceDynamic::StaticClass(), TEXT("SplineMeshMID")));
233         Вызывает SplineMeshMID->SetFlags(RF_Transient | RF_NonPIEDuplicateTransient | RF_TextExportTransient)
234         Вызывает SplineMeshMIDs.Add(SplineMeshMID)
238     Цикл — for(int32 Index = 0; Index < NumNeededMIDs; ++Index)
240       Объявляет — UMaterialInstanceDynamic* SplineMeshMID = SplineMeshMIDs[Index];
241       Если (!IsValid(SplineMeshMID) || (SplineMeshMID->Parent != SplineMeshMaterial))
243         Записывает в SplineMeshMID значение UMaterialInstanceDynamic::Create(SplineMeshMaterial, nullptr, MakeUniqueObjectName(GetTransientPackage(), UMaterialInstanceDynamic::StaticClass(), TEXT("SplineMeshMID")))
244         Вызывает SplineMeshMID->SetFlags(RF_Transient | RF_NonPIEDuplicateTransient | RF_TextExportTransient)
245         Записывает в SplineMeshMIDs[Index] значение SplineMeshMID
```

<a id="sym-226284"></a>

## ACineCameraRigRail::PostEditChangeProperty

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 253 · function

```
void ACineCameraRigRail::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 253–285

```
255 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
256 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
258 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, SplineMeshMaterial) || PropertyName == GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, SplineMeshTexture))
261   Вызывает UpdateSplineMeshMID()
262   Вызывает SetMIDParameters()
264 Иначе
264   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, AbsolutePositionOnRail) || PropertyName == GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, CurrentPositionOnRail))
267     Вызывает UpdateSpeedProgress()
269   Иначе
269     Если (PropertyName == GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, DriveMode))
271       Вызывает UpdateSpeedProgress()
272       Вызывает UpdateSpeedHeatmap()
273       Вызывает UpdateSplineMeshMID()
274       Вызывает SetMIDParameters()
276     Иначе
276       Если (PropertyName == GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, bDisplaySpeedHeatmap) || PropertyName == GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, SpeedSampleCountPerSegment) || PropertyName == GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, bUseAbsolutePosition))
280         Вызывает UpdateSpeedHeatmap()
281         Вызывает UpdateSplineMeshMID()
282         Вызывает SetMIDParameters()
```

<a id="sym-226285"></a>

## ACineCameraRigRail::SetSplineMeshMaterial

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 288 · function

```
void ACineCameraRigRail::SetSplineMeshMaterial(UMaterialInterface * InMaterial)
```

AST · строки 288–293

```
290 Записывает в SplineMeshMaterial значение InMaterial
291 Вызывает UpdateSplineMeshMID()
292 Вызывает SetMIDParameters()
```

<a id="sym-226286"></a>

## ACineCameraRigRail::SetSplineMeshTexture

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 294 · function

```
void ACineCameraRigRail::SetSplineMeshTexture(UTexture2D * InTexture)
```

AST · строки 294–299

```
296 Записывает в SplineMeshTexture значение InTexture
297 Вызывает UpdateSplineMeshMID()
298 Вызывает SetMIDParameters()
```

<a id="sym-226287"></a>

## ACineCameraRigRail::SetAbsolutePositionOnRail

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 301 · function

```
void ACineCameraRigRail::SetAbsolutePositionOnRail(float Value)
```

AST · строки 301–305

```
303 Записывает в AbsolutePositionOnRail значение Value
304 Вызывает UpdateSpeedProgress()
```

<a id="sym-226288"></a>

## ACineCameraRigRail::GetVelocityAtPosition

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 307 · function

```
FVector ACineCameraRigRail::GetVelocityAtPosition(const float InPosition,const float delta) const
```

AST · строки 307–338

```
309 Если (CineSplineComponent->Duration == 0.0f)
311   Возвращает FVector::ZeroVector
314 Объявляет — float TimeMultiplier = 1.0f / CineSplineComponent->Duration;
316 Если (bUseAbsolutePosition)
318   Объявляет — int32 const NumPoints = CineSplineComponent->GetNumberOfSplinePoints();
319   Объявляет — float const MinPosition = CineSplineComponent->GetFloatPropertyAtSplinePoint(0, FName(TEXT("AbsolutePosition")));
320   Объявляет — float const MaxPosition = CineSplineComponent->GetFloatPropertyAtSplinePoint(NumPoints - 1, FName(TEXT("AbsolutePosition")));
321   Объявляет — float const t0 = InPosition + delta >= MaxPosition ? InPosition - delta : InPosition;
322   Объявляет — float const t1 = InPosition + delta >= MaxPosition ? InPosition : InPosition + delta;
323   Объявляет — float const InKey0 = CineSplineComponent->GetInputKeyAtPosition(t0);
324   Объявляет — float const InKey1 = CineSplineComponent->GetInputKeyAtPosition(t1);
325   Объявляет — FVector const P0 = CineSplineComponent->GetLocationAtSplineInputKey(InKey0, ESplineCoordinateSpace::World);
326   Объявляет — FVector const P1 = CineSplineComponent->GetLocationAtSplineInputKey(InKey1, ESplineCoordinateSpace::World);
327   Возвращает (P1 - P0) / (t1 - t0) * TimeMultiplier * (MaxPosition - MinPosition)
329 Иначе
331   Объявляет — float const SplineLen = CineSplineComponent->GetSplineLength();
332   Объявляет — float const t0 = InPosition + delta >= 1.0f ? InPosition - delta : InPosition;
333   Объявляет — float const t1 = InPosition + delta >= 1.0f ? InPosition : InPosition + delta;
334   Объявляет — FVector const P0 = CineSplineComponent->GetLocationAtDistanceAlongSpline(t0 * SplineLen, ESplineCoordinateSpace::World);
335   Объявляет — FVector const P1 = CineSplineComponent->GetLocationAtDistanceAlongSpline(t1 * SplineLen, ESplineCoordinateSpace::World);
336   Возвращает (P1 - P0) / (t1 - t0) * TimeMultiplier
```

<a id="sym-226289"></a>

## ACineCameraRigRail::OnSplineEdited

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 340 · function

```
void ACineCameraRigRail::OnSplineEdited()
```

AST · строки 340–345

```
342 Вызывает UpdateSpeedHeatmap()
343 Вызывает UpdateSplineMeshMID()
344 Вызывает SetMIDParameters()
```

<a id="sym-226290"></a>

## ACineCameraRigRail::SetMIDParameters

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 347 · function

```
void ACineCameraRigRail::SetMIDParameters()
```

AST · строки 347–360

```
349 Объявляет — int32 NumMIDs = SplineMeshMIDs.Num();
350 Цикл — for (int32 Index = 0; Index < NumMIDs; ++Index)
352   Объявляет — UMaterialInstanceDynamic* MID = SplineMeshMIDs[Index];
353   Вызывает MID->SetScalarParameterValue(TEXT("SplineParamStart"), UKismetMathLibrary::SafeDivide((float)Index, (float)NumMIDs))
354   Вызывает MID->SetScalarParameterValue(TEXT("SplineParamEnd"), UKismetMathLibrary::SafeDivide((float)Index+1, (float)NumMIDs))
355   Если (IsValid(SplineMeshTexture))
357     Вызывает MID->SetTextureParameterValue(TEXT("SplineTexture"), SplineMeshTexture)
```

<a id="sym-226291"></a>

## ACineCameraRigRail::Tick

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 362 · function

```
void ACineCameraRigRail::Tick(float DeltaTime)
```

AST · строки 362–373

```
364 Вызывает Super::Tick(DeltaTime)
365 Если (DriveMode == ECineCameraRigRailDriveMode::Duration && bPlay)
367   Вызывает DriveByParam(DeltaTime)
369 Иначе
369   Если (DriveMode == ECineCameraRigRailDriveMode::Speed && bPlay)
371     Вызывает DriveBySpeed(DeltaTime)
```

<a id="sym-226292"></a>

## ACineCameraRigRail::PostLoad

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 374 · function

```
void ACineCameraRigRail::PostLoad()
```

AST · строки 374–387

```
376 Вызывает Super::PostLoad()
377 Если (CineSplineComponent)
379   Вызывает UpdateSpeedHeatmap()
380   Вызывает UpdateSplineMeshMID()
381   Вызывает SetMIDParameters()
384 Ветка препроцессора — #if WITH_EDITOR
385   Вызывает ConditionalRegisterTimerManager()
```

<a id="sym-226293"></a>

## ACineCameraRigRail::DriveByParam

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 389 · function

```
void ACineCameraRigRail::DriveByParam(float DeltaTime)
```

AST · строки 389–417

```
391 Объявляет — const float AdjustedDeltaTime = AdjustDeltaTime(DeltaTime);
392 Объявляет — const float PositionDuration = LastPositionValue() - StartPositionValue();
393 Объявляет — const float Increment = PlayForward() ? AdjustedDeltaTime : -AdjustedDeltaTime;
394 Объявляет — float Param = PositionDuration * UKismetMathLibrary::SafeDivide(Increment, CineSplineComponent->Duration);
395 Обновляет Param операцией += с bUseAbsolutePosition ? AbsolutePositionOnRail : CurrentPositionOnRail
398 Если (LoopMode == ECineCameraRigRailLoopMode::Bounce)
400   Если (Param < StartPositionValue() || Param > LastPositionValue())
402     Записывает в bBounceForward значение !bBounceForward
407 Если (LoopMode == ECineCameraRigRailLoopMode::Loop)
409   Записывает в Param значение PositionDuration > 0.0f ? FMath::Fmod(Param - StartPositionValue() + PositionDuration, PositionDuration) : 0.0
410   Обновляет Param операцией += с StartPositionValue()
412 Иначе
414   Записывает в Param значение FMath::Clamp(Param, StartPositionValue(), LastPositionValue())
416 Операция — bUseAbsolutePosition ? AbsolutePositionOnRail = Param : CurrentPositionOnRail = Param
```

<a id="sym-226294"></a>

## ACineCameraRigRail::DriveBySpeed

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 419 · function

```
void ACineCameraRigRail::DriveBySpeed(float DeltaTime)
```

AST · строки 419–455

```
421 Если (Speed == 0.0f)
423   Завершает вызов без значения
425 Объявляет — const float AdjustedDeltaTime = AdjustDeltaTime(DeltaTime);
426 Объявляет — const float TotalTime = CineSplineComponent->GetSplineLength() / FMath::Abs(Speed);
427 Объявляет — float CurrentTime = TotalTime * SpeedProgress;
428 Объявляет — const float Increment = PlayForward() ? AdjustedDeltaTime : -AdjustedDeltaTime;
429 Обновляет CurrentTime операцией += с (FMath::Sign(Speed) * Increment)
432 Если (LoopMode == ECineCameraRigRailLoopMode::Bounce)
434   Если (CurrentTime < 0.0f || CurrentTime > TotalTime)
436     Записывает в bBounceForward значение !bBounceForward
441 Записывает в CurrentTime значение LoopMode == ECineCameraRigRailLoopMode::Loop ? FMath::Fmod(CurrentTime + TotalTime, TotalTime) : FMath::Clamp(CurrentTime, 0.0f, TotalTime)
443 Записывает в SpeedProgress значение CurrentTime / TotalTime
445 Если (bUseAbsolutePosition)
447   Объявляет — const float Distance = CineSplineComponent->GetSplineLength() * SpeedProgress;
448   Объявляет — const float InputKey = CineSplineComponent->GetInputKeyValueAtDistanceAlongSpline(Distance);
449   Записывает в AbsolutePositionOnRail значение CineSplineComponent->GetPositionAtInputKey(InputKey)
451 Иначе
453   Записывает в CurrentPositionOnRail значение SpeedProgress
```

<a id="sym-226295"></a>

## ACineCameraRigRail::StartPositionValue

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 457 · function

```
float ACineCameraRigRail::StartPositionValue() const
```

AST · строки 457–460

```
459 Возвращает bUseAbsolutePosition ? CineSplineComponent->GetFloatPropertyAtSplinePoint(0, FName(TEXT("AbsolutePosition"))) : 0.0f
```

<a id="sym-226296"></a>

## ACineCameraRigRail::LastPositionValue

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 462 · function

```
float ACineCameraRigRail::LastPositionValue() const
```

AST · строки 462–466

```
464 Объявляет — int32 const NumPoints = CineSplineComponent->GetNumberOfSplinePoints();
465 Возвращает bUseAbsolutePosition ? CineSplineComponent->GetFloatPropertyAtSplinePoint(NumPoints - 1, FName(TEXT("AbsolutePosition"))) : 1.0f
```

<a id="sym-226297"></a>

## ACineCameraRigRail::SetDriveMode

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 468 · function

```
void ACineCameraRigRail::SetDriveMode(ECineCameraRigRailDriveMode InMode)
```

AST · строки 468–475

```
470 Записывает в DriveMode значение InMode
471 Вызывает UpdateSpeedProgress()
472 Вызывает UpdateSpeedHeatmap()
473 Вызывает UpdateSplineMeshMID()
474 Вызывает SetMIDParameters()
```

<a id="sym-226298"></a>

## ACineCameraRigRail::SetDisplaySpeedHeatmap

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 477 · function

```
void ACineCameraRigRail::SetDisplaySpeedHeatmap(bool bEnable)
```

AST · строки 477–483

```
479 Записывает в bDisplaySpeedHeatmap значение bEnable
480 Вызывает UpdateSpeedHeatmap()
481 Вызывает UpdateSplineMeshMID()
482 Вызывает SetMIDParameters()
```

<a id="sym-226299"></a>

## ACineCameraRigRail::UpdateSpeedProgress

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 485 · function

```
void ACineCameraRigRail::UpdateSpeedProgress()
```

AST · строки 485–498

```
487 Объявляет — const float Length = CineSplineComponent->GetSplineLength();
488 Если (bUseAbsolutePosition)
490   Объявляет — const float InputKey = CineSplineComponent->GetInputKeyAtPosition(AbsolutePositionOnRail);
491   Объявляет — const float Distance = CineSplineComponent->GetDistanceAlongSplineAtSplineInputKey(InputKey);
492   Записывает в SpeedProgress значение UKismetMathLibrary::SafeDivide(Distance, Length)
494 Иначе
496   Записывает в SpeedProgress значение CurrentPositionOnRail
```

<a id="sym-226300"></a>

## ACineCameraRigRail::UpdateSpeedHeatmap

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 500 · function

```
void ACineCameraRigRail::UpdateSpeedHeatmap()
```

AST · строки 500–574

```
506 Если (!bDisplaySpeedHeatmap || IsSequencerDriven())
508   Объявляет — UTexture2D* DefaultTexture = GetDefault<UCineCameraRigRailSettings>()->DefaultSplineMeshTexture.LoadSynchronous();
509   Если (DefaultTexture)
511     Записывает в SplineMeshTexture значение DefaultTexture
513   Завершает вызов без значения
515 Иначе
515   Если (DriveMode == ECineCameraRigRailDriveMode::Speed)
517     Объявляет — UTexture2D* SpeedModeTexture = GetDefault<UCineCameraRigRailSettings>()->SpeedModeSplineMeshTexture.LoadSynchronous();
518     Если (SpeedModeTexture)
520       Записывает в SplineMeshTexture значение SpeedModeTexture
522     Завершает вызов без значения
525 Объявляет — TArray<float> SpeedValues;
526 Объявляет — const int32 NumPoints = CineSplineComponent->GetNumberOfSplinePoints();
527 Объявляет — const int32 NumSegments = CineSplineComponent->GetNumberOfSplineSegments();
529 Вызывает SpeedValues.SetNum(NumSegments * SpeedSampleCountPerSegment + 1)
530 Объявляет — const float SplineLen = CineSplineComponent->GetSplineLength();
532 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < NumSegments; ++SegmentIndex)
534   Цикл — for (int32 PerSegmentIndex = 0; PerSegmentIndex < SpeedSampleCountPerSegment; ++PerSegmentIndex)
536     Объявляет — int32 Index = SegmentIndex * SpeedSampleCountPerSegment + PerSegmentIndex;
537     Объявляет — const float InputKey = (float)SegmentIndex + (float)PerSegmentIndex / (float)SpeedSampleCountPerSegment;
538     Если (bUseAbsolutePosition)
540       Объявляет — const float Position = CineSplineComponent->GetPositionAtInputKey(InputKey);
541       Записывает в SpeedValues[Index] значение GetVelocityAtPosition(Position).Length()
543     Иначе
545       Объявляет — const float Distance = CineSplineComponent->GetDistanceAlongSplineAtSplineInputKey(InputKey);
546       Записывает в SpeedValues[Index] значение GetVelocityAtPosition(UKismetMathLibrary::SafeDivide(Distance, SplineLen)).Length()
551 Объявляет — const int32 Index = NumSegments * SpeedSampleCountPerSegment;
552 Объявляет — const float InputKey = (float)NumPoints;
553 Если (bUseAbsolutePosition)
555   Объявляет — const float Position = CineSplineComponent->GetPositionAtInputKey(InputKey);
556   Записывает в SpeedValues[Index] значение GetVelocityAtPosition(Position).Length()
558 Иначе
560   Объявляет — const float Distance = CineSplineComponent->GetDistanceAlongSplineAtSplineInputKey(InputKey);
561   Записывает в SpeedValues[Index] значение GetVelocityAtPosition(UKismetMathLibrary::SafeDivide(Distance, SplineLen)).Length()
564 Объявляет — float AverageValue = 0.0f;
565 Перебор — for (float SpeedValue : SpeedValues)
567   Обновляет AverageValue операцией += с SpeedValue
569 Обновляет AverageValue операцией /= с (float)SpeedValues.Num()
571 Объявляет — float LowValue = AverageValue * 0.5f;
572 Объявляет — float HighValue = AverageValue * 2.0f;
573 Вызывает UCineCameraRigRailHelpers::CreateOrUpdateSplineHeatmapTexture(static_cast<UTexture2D*&>(SplineMeshTexture), SpeedValues, LowValue, AverageValue, HighValue)
```

<a id="sym-226301"></a>

## ACineCameraRigRail::IsSequencerDriven

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 576 · function

```
bool ACineCameraRigRail::IsSequencerDriven()
```

AST · строки 576–583

```
578 Ветка препроцессора — #if WITH_EDITOR
579   Возвращает bSequencerDriven
580   Ветка препроцессора — #else
581     Возвращает false
```

<a id="sym-226302"></a>

## ACineCameraRigRail::AdjustDeltaTime

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 585 · function

```
float ACineCameraRigRail::AdjustDeltaTime(float InDeltaTime) const
```

AST · строки 585–589

```
587 Объявляет — const float TimeDilation = FMath::Max(GetActorTimeDilation(), UE_KINDA_SMALL_NUMBER);
588 Возвращает bCompensateTimeScale ? InDeltaTime / TimeDilation : InDeltaTime
```

<a id="sym-226303"></a>

## ACineCameraRigRail::PlayForward

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 591 · function

```
bool ACineCameraRigRail::PlayForward() const
```

AST · строки 591–598

```
593 Если (LoopMode == ECineCameraRigRailLoopMode::Bounce)
595   Возвращает bBounceForward
597 Возвращает !bReverse
```

<a id="sym-226304"></a>

## ACineCameraRigRail::FindPositionTrack

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 601 · function

```
UMovieSceneFloatTrack * ACineCameraRigRail::FindPositionTrack(const UMovieSceneSequence * InSequence)
```

AST · строки 601–657

```
603 Если (!IsValid(InSequence) || !InSequence->GetMovieScene())
605   Возвращает nullptr
608 Объявляет — const UMovieScene* MovieScene = InSequence->GetMovieScene();
610 Объявляет — const TArray<FMovieSceneBinding>& Bindings = MovieScene->GetBindings();
611 Объявляет — const FName PropertyName = bUseAbsolutePosition ? FName(TEXT("AbsolutePositionOnRail")) : FName(TEXT("CurrentPositionOnRail"));
612 Перебор — for (const FMovieSceneBinding& Binding : Bindings)
614   Объявляет — TArray<UObject*, TInlineAllocator<1>> BoundObjects;
615   Вызывает InSequence->LocateBoundObjects(Binding.GetObjectGuid(), UE::UniversalObjectLocator::FResolveParams(GetWorld()), MovieSceneHelpers::CreateTransientSharedPlaybackState(GetWorld(), const_cast<UMovieSceneSequence*>(InSequence)), BoundObjects)
616   Если (BoundObjects.IsEmpty() || BoundObjects[0] != this)
618     Переходит к следующей итерации — continue;
620   Если (UMovieSceneFloatTrack* Track = MovieScene->FindTrack<UMovieSceneFloatTrack>(Binding.GetObjectGuid(), PropertyName))
622     Возвращает Track
627 Перебор — for (const UMovieSceneTrack* Track : MovieScene->GetTracks())
629   Объявляет — const UMovieSceneSubTrack* SubTrack = Cast<UMovieSceneSubTrack>(Track);
630   Если (!SubTrack || SubTrack->IsEvalDisabled())
632     Переходит к следующей итерации — continue;
635   Перебор — for( const UMovieSceneSection* Section : SubTrack->GetAllSections())
637     Объявляет — const UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section);
638     Если (!SubSection)
640       Переходит к следующей итерации — continue;
643     Объявляет — UMovieSceneSequence* SubSequence = SubSection->GetSequence();
644     Если (!SubSequence)
646       Переходит к следующей итерации — continue;
649     Если (UMovieSceneFloatTrack* SubSequenceTrack = FindPositionTrack(SubSequence))
651       Возвращает SubSequenceTrack
656 Возвращает nullptr
```

<a id="sym-226305"></a>

## ACineCameraRigRail::OnSequencerCheck

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 659 · function

```
void ACineCameraRigRail::OnSequencerCheck()
```

AST · строки 659–685

```
661 Если (!GetWorld())
663   Завершает вызов без значения
666 Объявляет — bool bHasKey = false;
667 Объявляет — ULevelSequence* LevelSequence = ULevelSequenceEditorBlueprintLibrary::GetCurrentLevelSequence();
668 Объявляет — UMovieSceneFloatTrack* Track = FindPositionTrack(LevelSequence);
669 Если (IsValid(Track) && !Track->IsEvalDisabled())
671   Записывает в bHasKey значение Algo::AnyOf(Track->GetAllSections(), [](const UMovieSceneSection* Section) { const FMovieSceneFloatChannel* Channel = Section->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>()[0]; return Channel->GetNumKeys() > 0; })
678 Если (bSequencerDriven != bHasKey)
680   Записывает в bSequencerDriven значение !bSequencerDriven
681   Вызывает UpdateSpeedHeatmap()
682   Вызывает UpdateSplineMeshMID()
683   Вызывает SetMIDParameters()
```

<a id="sym-226306"></a>

## ACineCameraRigRail::OnSequencerCheck::__anoneeaea3180102

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRail.cpp, строка 672 · function

```
ACineCameraRigRail::OnSequencerCheck::__anoneeaea3180102(const UMovieSceneSection* Section)
```

Лямбда AST · строки 672–675

```
671 Захват лямбды — []
673 Объявляет — const FMovieSceneFloatChannel* Channel = Section->GetChannelProxy().GetChannels<FMovieSceneFloatChannel>()[0];
674 Возвращает Channel->GetNumKeys() > 0
```

<a id="sym-226307"></a>

## UCineCameraRigRailHelpers::CreateOrUpdateSplineHeatmapTexture

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigRailHelpers.cpp, строка 11 · function

```
void UCineCameraRigRailHelpers::CreateOrUpdateSplineHeatmapTexture(UTexture2D * & Texture,const TArray<float> & DataValues,const float LowValue,const float MidValue,const float HighValue)
```

AST · строки 11–44

```
13 Ветка препроцессора — #if WITH_EDITOR
14   Объявляет — int32 Width = DataValues.Num();
15   Объявляет — int32 Height = 1;
16   Объявляет — TArray<FColor> Pixels;
17   Вызывает Pixels.Init(FColor::Black, Height * Width)
18   Объявляет — float HighRange = HighValue - MidValue;
19   Цикл — for (int32 Index = 0; Index < Width; ++Index)
21     Объявляет — float UpperWeight = UKismetMathLibrary::SafeDivide(FMath::Clamp(DataValues[Index] - MidValue, 0.0f, HighValue - MidValue), HighValue - MidValue);
22     Объявляет — float LowerWeight = UKismetMathLibrary::SafeDivide(FMath::Clamp(MidValue - DataValues[Index], 0.0f, MidValue - LowValue), MidValue - LowValue);
23     Записывает в Pixels[Index].R значение (uint8)(UpperWeight * 255)
24     Записывает в Pixels[Index].G значение (uint8)((1.0 - (UpperWeight + LowerWeight)) * 255)
25     Записывает в Pixels[Index].B значение (uint8)(LowerWeight * 255)
26     Записывает в Pixels[Index].A значение DataValues[Index] >= LowValue ? 255 : 0
29   Если (Texture == nullptr || Texture->GetSizeX() != Width || Texture->GetSizeY() != Height)
31     Записывает в Texture значение UTexture2D::CreateTransient(Width, Height, EPixelFormat::PF_B8G8R8A8)
32     Записывает в Texture->SRGB значение false
33     Записывает в Texture->Filter значение TextureFilter::TF_Bilinear
34     Записывает в Texture->MipGenSettings значение TextureMipGenSettings::TMGS_NoMipmaps
35     Записывает в Texture->CompressionSettings значение TextureCompressionSettings::TC_VectorDisplacementmap
36     Вызывает Texture->UpdateResource()
39   Объявляет — void* RawTextureData = Texture->GetPlatformData()->Mips[0].BulkData.Lock(LOCK_READ_WRITE);
40   Вызывает FMemory::Memcpy(RawTextureData, Pixels.GetData(), Pixels.Num() * sizeof(FColor))
41   Вызывает Texture->GetPlatformData()->Mips[0].BulkData.Unlock()
42   Вызывает Texture->UpdateResource()
```

<a id="sym-226308"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigs.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogCineSpline)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-226309"></a>

## FCineCameraRigsModule::StartupModule

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigs.cpp, строка 15 · function

```
void FCineCameraRigsModule::StartupModule()
```

AST · строки 15–44

```
20 Объявляет — UConcertSyncConfig* SyncConfig = GetMutableDefault<UConcertSyncConfig>();
21 Если (SyncConfig)
23   Объявляет — const FSoftClassPath MetadataClassPath = FSoftClassPath(TEXT("/Script/CineCameraRigs.CineSplineMetadata"));
24   Объявляет — const bool bIncluded = Algo::AnyOf(SyncConfig->IncludeObjectClassFilters, [MetadataClassPath](const FTransactionClassFilter& Filter) { return Filter.ObjectClasses.Contains(MetadataClassPath); });
29   Если (!bIncluded)
31     Объявляет — FTransactionClassFilter Filter;
32     Записывает в Filter.ObjectOuterClass значение FSoftClassPath(TEXT("/Script/Engine.World"))
33     Вызывает Filter.ObjectClasses.Add(MetadataClassPath)
34     Вызывает SyncConfig->IncludeObjectClassFilters.Add(Filter)
39 Объявляет — using namespace UE::MovieScene;
40 Объявляет — FMovieSceneTracksComponentTypes* TracksComponents = FMovieSceneTracksComponentTypes::Get();
41 Вызывает TracksComponents->Accessors.Float.Add( ACineCameraRigRail::StaticClass(), GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, AbsolutePositionOnRail), GetAbsolutePositionOnRail, SetAbsolutePositionOnRail)
```

<a id="sym-226310"></a>

## FCineCameraRigsModule::StartupModule::__anonacbd57c30102

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigs.cpp, строка 25 · function

```
FCineCameraRigsModule::StartupModule::__anonacbd57c30102(const FTransactionClassFilter& Filter)
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — [MetadataClassPath]
26 Возвращает Filter.ObjectClasses.Contains(MetadataClassPath)
```

<a id="sym-226311"></a>

## FCineCameraRigsModule::GetAbsolutePositionOnRail

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigs.cpp, строка 46 · function

```
float FCineCameraRigsModule::GetAbsolutePositionOnRail(const UObject * Object)
```

AST · строки 46–49

```
48 Возвращает CastChecked<const ACineCameraRigRail>(Object)->AbsolutePositionOnRail
```

<a id="sym-226312"></a>

## FCineCameraRigsModule::SetAbsolutePositionOnRail

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigs.cpp, строка 51 · function

```
void FCineCameraRigsModule::SetAbsolutePositionOnRail(UObject * Object,float InNewValue)
```

AST · строки 51–54

```
53 Вызывает CastChecked<ACineCameraRigRail>(Object)->SetAbsolutePositionOnRail(InNewValue)
```

<a id="sym-226313"></a>

## FCineCameraRigsModule::ShutdownModule

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineCameraRigs.cpp, строка 56 · function

```
void FCineCameraRigsModule::ShutdownModule()
```

AST · строки 56–60

```
57 Пустое тело функции.
```

<a id="sym-226314"></a>

## UCineSplineComponent::UCineSplineComponent

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineComponent.cpp, строка 7 · function

```
UCineSplineComponent::UCineSplineComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–27

```
8 Инициализирует — : Super(ObjectInitializer)
10 Вызывает ClearSplinePoints(false)
12 Записывает в CineSplineMetadata значение ObjectInitializer.CreateDefaultSubobject<UCineSplineMetadata>(this, TEXT("CineSplineMetadata"))
13 Вызывает CineSplineMetadata->Reset(10)
15 Объявляет — FCineSplinePointData Data;
16 Объявляет — FCineSplineCurveDefaults Defaults;
17 Записывает в Data.Location значение FVector(0, 0, 0)
18 Записывает в Data.Rotation значение FRotator(0, 0, 0)
19 Записывает в Data.FocalLength значение Defaults.DefaultFocalLength
20 Записывает в Data.Aperture значение Defaults.DefaultAperture
21 Записывает в Data.FocusDistance значение Defaults.DefaultFocusDistance
23 Вызывает AddSplineDataAtPosition(1.0f, Data)
25 Записывает в Data.Location.X значение 100.0
26 Вызывает AddSplineDataAtPosition(2.0f, Data)
```

<a id="sym-226315"></a>

## UCineSplineComponent::GetSplinePointsMetadata

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineComponent.cpp, строка 30 · function

```
USplineMetadata * UCineSplineComponent::GetSplinePointsMetadata()
```

AST · строки 30–33

```
32 Возвращает CineSplineMetadata
```

<a id="sym-226316"></a>

## UCineSplineComponent::GetSplinePointsMetadata

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineComponent.cpp, строка 35 · function

```
const USplineMetadata * UCineSplineComponent::GetSplinePointsMetadata() const
```

AST · строки 35–38

```
37 Возвращает CineSplineMetadata
```

<a id="sym-226317"></a>

## UCineSplineComponent::PostLoad

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineComponent.cpp, строка 40 · function

```
void UCineSplineComponent::PostLoad()
```

AST · строки 40–47

```
42 Вызывает Super::PostLoad()
43 Если (CineSplineMetadata)
45   Вызывает SynchronizeProperties()
```

<a id="sym-226318"></a>

## UCineSplineComponent::GetComponentInstanceData

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineComponent.cpp, строка 49 · function

```
TStructOnScope<FActorComponentInstanceData> UCineSplineComponent::GetComponentInstanceData() const
```

AST · строки 49–63

```
51 Объявляет — TStructOnScope<FActorComponentInstanceData> InstanceData = MakeStructOnScope<FActorComponentInstanceData, FCineSplineInstanceData>(this);
52 Объявляет — FCineSplineInstanceData* SplineInstanceData = InstanceData.Cast<FCineSplineInstanceData>();
54 Если (bSplineHasBeenEdited)
56   Записывает в SplineInstanceData->CineSplineMetadata значение CineSplineMetadata
57   Записывает в SplineInstanceData->SplineCurves значение GetSplineCurves()
60 Записывает в SplineInstanceData->bSplineHasBeenEdited значение bSplineHasBeenEdited
62 Возвращает InstanceData
```

<a id="sym-226319"></a>

## UCineSplineComponent::ApplyComponentInstanceData

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineComponent.cpp, строка 65 · function

```
void UCineSplineComponent::ApplyComponentInstanceData(FCineSplineInstanceData * SplineInstanceData,const bool bPostUCS)
```

AST · строки 65–111

```
67 Вызывает check(SplineInstanceData)
69 Если (bPostUCS)
71   Если (bInputSplinePointsToConstructionScript)
75     Завершает вызов без значения
77   Иначе
83     Объявляет — TArray<FProperty*> SplineProperties;
84     Перебор — for (const FName& Property : GetSplinePropertyNames())
86       Вызывает SplineProperties.Add(FindFProperty<FProperty>(StaticClass(), Property))
89     Вызывает RemoveUCSModifiedProperties(SplineProperties)
92 Иначе
97 Если (SplineInstanceData->bSplineHasBeenEdited)
100   Если (CineSplineMetadata && SplineInstanceData->CineSplineMetadata)
102     Вызывает CineSplineMetadata->Modify()
103     Вызывает UEngine::CopyPropertiesForUnrelatedObjects(SplineInstanceData->CineSplineMetadata, CineSplineMetadata)
106   Записывает в bModifiedByConstructionScript значение false
109 Вызывает UpdateSpline()
110 Вызывает SynchronizeProperties()
```

<a id="sym-226320"></a>

## UCineSplineComponent::SynchronizeProperties

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineComponent.cpp, строка 113 · function

```
void UCineSplineComponent::SynchronizeProperties()
```

AST · строки 113–134

```
115 Объявляет — int32 NumOfPoints = GetNumberOfSplinePoints();
116 Если (CineSplineMetadata && NumOfPoints > 0)
118   Вызывает CineSplineMetadata->Fixup(NumOfPoints, this)
122   Объявляет — float PreviousValue = CineSplineMetadata->AbsolutePosition.Points[0].OutVal;
123   Цикл — for (int32 Index = 1; Index < NumOfPoints; ++Index)
125     Объявляет — float CurrentValue = CineSplineMetadata->AbsolutePosition.Points[Index].OutVal;
126     Если (CurrentValue <= PreviousValue)
128       Записывает в CurrentValue значение PreviousValue + 1.0f
129       Записывает в CineSplineMetadata->AbsolutePosition.Points[Index].OutVal значение CurrentValue
131     Записывает в PreviousValue значение CurrentValue
```

<a id="sym-226321"></a>

## UCineSplineComponent::SetFocalLengthAtSplinePoint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineComponent.cpp, строка 136 · function

```
void UCineSplineComponent::SetFocalLengthAtSplinePoint(const int32 PointIndex,const float Value)
```

AST · строки 136–142

```
138 Объявляет — int32 NumPoints = CineSplineMetadata-> FocalLength.Points.Num();
139 Вызывает check(PointIndex >= 0 && PointIndex < NumPoints)
140 Вызывает CineSplineMetadata->Modify()
141 Записывает в CineSplineMetadata->FocalLength.Points[PointIndex].OutVal значение Value
```

<a id="sym-226322"></a>

## UCineSplineComponent::SetApertureAtSplinePoint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineComponent.cpp, строка 144 · function

```
void UCineSplineComponent::SetApertureAtSplinePoint(const int32 PointIndex,const float Value)
```

AST · строки 144–150

```
146 Объявляет — int32 NumPoints = CineSplineMetadata->Aperture.Points.Num();
147 Вызывает check(PointIndex >= 0 && PointIndex < NumPoints)
148 Вызывает CineSplineMetadata->Modify()
149 Записывает в CineSplineMetadata->Aperture.Points[PointIndex].OutVal значение Value
```

<a id="sym-226323"></a>

## UCineSplineComponent::SetFocusDistanceAtSplinePoint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineComponent.cpp, строка 152 · function

```
void UCineSplineComponent::SetFocusDistanceAtSplinePoint(const int32 PointIndex,const float Value)
```

AST · строки 152–158

```
154 Объявляет — int32 NumPoints = CineSplineMetadata->FocusDistance.Points.Num();
155 Вызывает check(PointIndex >= 0 && PointIndex < NumPoints)
156 Вызывает CineSplineMetadata->Modify()
157 Записывает в CineSplineMetadata->FocusDistance.Points[PointIndex].OutVal значение Value
```

<a id="sym-226324"></a>

## UCineSplineComponent::SetAbsolutePositionAtSplinePoint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineComponent.cpp, строка 161 · function

```
void UCineSplineComponent::SetAbsolutePositionAtSplinePoint(const int32 PointIndex,const float Value)
```

AST · строки 161–167

```
163 Объявляет — int32 NumPoints = CineSplineMetadata->AbsolutePosition.Points.Num();
164 Вызывает check(PointIndex >= 0 && PointIndex < NumPoints)
165 Вызывает CineSplineMetadata->Modify()
166 Записывает в CineSplineMetadata->AbsolutePosition.Points[PointIndex].OutVal значение Value
```

<a id="sym-226325"></a>

## UCineSplineComponent::SetPointRotationAtSplinePoint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineComponent.cpp, строка 169 · function

```
void UCineSplineComponent::SetPointRotationAtSplinePoint(const int32 PointIndex,const FQuat Value)
```

AST · строки 169–175

```
171 Объявляет — int32 NumPoints = CineSplineMetadata->PointRotation.Points.Num();
172 Вызывает check(PointIndex >= 0 && PointIndex < NumPoints)
173 Вызывает CineSplineMetadata->Modify()
174 Записывает в CineSplineMetadata->PointRotation.Points[PointIndex].OutVal значение Value
```

<a id="sym-226326"></a>

## UCineSplineComponent::FindSplineDataAtPosition

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineComponent.cpp, строка 177 · function

```
bool UCineSplineComponent::FindSplineDataAtPosition(const float InPosition,int32 & OutIndex,const float Tolerance) const
```

AST · строки 177–190

```
179 Объявляет — int32 NumPoints = CineSplineMetadata->AbsolutePosition.Points.Num();
180 Цикл — for (int32 i = 0; i < NumPoints; ++i)
182   Если (FMath::IsNearlyEqual(InPosition, CineSplineMetadata->AbsolutePosition.Points[i].OutVal, Tolerance))
184     Записывает в OutIndex значение i
185     Возвращает true
188 Записывает в OutIndex значение -1
189 Возвращает false
```

<a id="sym-226327"></a>

## UCineSplineComponent::GetInputKeyAtPosition

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineComponent.cpp, строка 192 · function

```
float UCineSplineComponent::GetInputKeyAtPosition(const float InPosition) const
```

AST · строки 192–215

```
196 Объявляет — float OutValue = 0.0f;
198 Объявляет — int32 NumPoints = CineSplineMetadata->AbsolutePosition.Points.Num();
199 Цикл — for (int32 i = 0; i < NumPoints; ++i)
201   Если (InPosition < CineSplineMetadata->AbsolutePosition.Points[i].OutVal)
203     Если (i > 0)
205       Объявляет — float Value0 = CineSplineMetadata->AbsolutePosition.Points[i - 1].OutVal;
206       Объявляет — float Value1 = CineSplineMetadata->AbsolutePosition.Points[i].OutVal;
207       Записывает в OutValue значение (InPosition - Value0) / (Value1 - Value0) + (float)(i-1)
209     Выходит из ближайшего цикла или switch — break;
211   Записывает в OutValue значение (float)i
214 Возвращает OutValue
```

<a id="sym-226328"></a>

## UCineSplineComponent::GetPositionAtInputKey

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineComponent.cpp, строка 217 · function

```
float UCineSplineComponent::GetPositionAtInputKey(const float InKey) const
```

AST · строки 217–220

```
219 Возвращает GetFloatPropertyAtSplineInputKey(InKey, FName(TEXT("AbsolutePosition")))
```

<a id="sym-226329"></a>

## UCineSplineComponent::GetPointRotationAtSplinePoint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineComponent.cpp, строка 222 · function

```
FQuat UCineSplineComponent::GetPointRotationAtSplinePoint(int32 Index) const
```

AST · строки 222–232

```
224 Объявляет — const int32 NumPoints = CineSplineMetadata->PointRotation.Points.Num();
225 Если (NumPoints > 0)
227   Объявляет — const int32 ClampedIndex = FMath::Clamp(Index, 0, NumPoints - 1);
228   Возвращает CineSplineMetadata->PointRotation.Points[ClampedIndex].OutVal
231 Возвращает FQuat::Identity
```

<a id="sym-226330"></a>

## UCineSplineComponent::GetPointRotationAtSplineInputKey

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineComponent.cpp, строка 234 · function

```
FQuat UCineSplineComponent::GetPointRotationAtSplineInputKey(float InKey) const
```

Возвращает результат CineSplineMetadata->PointRotation.Eval с аргументами InKey, FQuat::Identity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает CineSplineMetadata->PointRotation.Eval(InKey, FQuat::Identity)
```

<a id="sym-226331"></a>

## UCineSplineComponent::UpdateSplineDataAtIndex

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineComponent.cpp, строка 239 · function

```
void UCineSplineComponent::UpdateSplineDataAtIndex(const int InIndex,const FCineSplinePointData & InPointData)
```

AST · строки 239–251

```
241 Объявляет — ESplinePointType::Type PointType = GetSplinePointType(InIndex);
242 Вызывает SetLocationAtSplinePoint(InIndex, InPointData.Location, ESplineCoordinateSpace::World, false)
243 Вызывает SetRotationAtSplinePoint(InIndex, InPointData.Rotation, ESplineCoordinateSpace::World, false)
244 Вызывает SetSplinePointType(InIndex, PointType, false)
245 Вызывает SetFocalLengthAtSplinePoint(InIndex, InPointData.FocalLength)
246 Вызывает SetApertureAtSplinePoint(InIndex, InPointData.Aperture)
247 Вызывает SetFocusDistanceAtSplinePoint(InIndex, InPointData.FocusDistance)
248 Объявляет — const FQuat Quat = GetComponentTransform().InverseTransformRotation(InPointData.Rotation.Quaternion());
249 Вызывает SetPointRotationAtSplinePoint(InIndex, Quat)
250 Вызывает UpdateSpline()
```

<a id="sym-226332"></a>

## UCineSplineComponent::AddSplineDataAtPosition

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineComponent.cpp, строка 253 · function

```
void UCineSplineComponent::AddSplineDataAtPosition(const float InPosition,const FCineSplinePointData & InPointData)
```

AST · строки 253–275

```
255 Объявляет — int32 NewIndex = 0;
256 Объявляет — int32 NumPoints = CineSplineMetadata->AbsolutePosition.Points.Num();
257 Цикл — for (int32 i = 0; i < NumPoints; ++i)
259   Если (InPosition <= CineSplineMetadata->AbsolutePosition.Points[i].OutVal)
261     Выходит из ближайшего цикла или switch — break;
263   Операция — NewIndex++
265 Вызывает AddSplinePointAtIndex(InPointData.Location, NewIndex, ESplineCoordinateSpace::World, false)
266 Вызывает SetRotationAtSplinePoint(NewIndex, InPointData.Rotation, ESplineCoordinateSpace::World, false)
267 Вызывает SetFocalLengthAtSplinePoint(NewIndex, InPointData.FocalLength)
268 Вызывает SetApertureAtSplinePoint(NewIndex, InPointData.Aperture)
269 Вызывает SetFocusDistanceAtSplinePoint(NewIndex, InPointData.FocusDistance)
270 Вызывает SetAbsolutePositionAtSplinePoint(NewIndex, InPosition)
271 Вызывает SetSplinePointType(NewIndex, ESplinePointType::Curve, false)
272 Объявляет — const FQuat Quat = GetComponentTransform().InverseTransformRotation(InPointData.Rotation.Quaternion());
273 Вызывает SetPointRotationAtSplinePoint(NewIndex, Quat)
274 Вызывает UpdateSpline()
```

<a id="sym-226333"></a>

## UCineSplineComponent::GetSplineDataAtPosition

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineComponent.cpp, строка 277 · function

```
FCineSplinePointData UCineSplineComponent::GetSplineDataAtPosition(const float InPosition) const
```

AST · строки 277–287

```
279 Объявляет — FCineSplinePointData PointData;
280 Объявляет — const float InputKey = GetInputKeyAtPosition(InPosition);
281 Записывает в PointData.Location значение GetLocationAtSplineInputKey(InputKey, ESplineCoordinateSpace::World)
282 Записывает в PointData.Rotation значение GetPointRotationAtSplineInputKey(InputKey).Rotator()
283 Записывает в PointData.FocalLength значение GetFloatPropertyAtSplineInputKey(InputKey, FName(TEXT("FocalLength")))
284 Записывает в PointData.Aperture значение GetFloatPropertyAtSplineInputKey(InputKey, FName(TEXT("Aperture")))
285 Записывает в PointData.FocusDistance значение GetFloatPropertyAtSplineInputKey(InputKey, FName(TEXT("FocusDistance")))
286 Возвращает PointData
```

<a id="sym-226334"></a>

## UCineSplineComponent::UpdateSpline

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineComponent.cpp, строка 289 · function

```
void UCineSplineComponent::UpdateSpline()
```

AST · строки 289–304

```
291 Вызывает USplineComponent::UpdateSpline()
292 Если (CineSplineMetadata)
294   Вызывает CineSplineMetadata->AutoSetTangents()
296 Если (OnSplineEdited.IsBound())
298   Вызывает OnSplineEdited.Broadcast()
300 Если (OnSplineEdited_BP.IsBound())
302   Вызывает OnSplineEdited_BP.Broadcast()
```

<a id="sym-226335"></a>

## UCineSplineComponent::PostEditChangeProperty

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineComponent.cpp, строка 308 · function

```
void UCineSplineComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 308–345

```
310 Если (OnSplineEdited.IsBound())
312   Вызывает OnSplineEdited.Broadcast()
314 Если (OnSplineEdited_BP.IsBound())
316   Вызывает OnSplineEdited_BP.Broadcast()
319 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
320 Вызывает SynchronizeProperties()
322 Объявляет — const FProperty* TouchedProperty = PropertyChangedEvent.Property;
323 Объявляет — const FName TouchedName = TouchedProperty ? TouchedProperty->GetFName() : NAME_None;
325 Объявляет — static const FName AbsolutePositionName = GET_MEMBER_NAME_CHECKED(UCineSplineMetadata, AbsolutePosition);
326 Объявляет — static const FName FocalLengthName = GET_MEMBER_NAME_CHECKED(UCineSplineMetadata, FocalLength);
327 Объявляет — static const FName ApertureName = GET_MEMBER_NAME_CHECKED(UCineSplineMetadata, Aperture);
328 Объявляет — static const FName FocusDistanceName = GET_MEMBER_NAME_CHECKED(UCineSplineMetadata, FocusDistance);
329 Объявляет — static const FName PointRotationName = GET_MEMBER_NAME_CHECKED(UCineSplineMetadata, PointRotation);
330 Объявляет — static const FName SplineCurvesName = GET_MEMBER_NAME_CHECKED(USplineComponent, SplineCurves);
332 Объявляет — const bool bShouldBroadcast = TouchedProperty == nullptr || TouchedName == AbsolutePositionName || TouchedName == FocalLengthName || TouchedName == ApertureName || TouchedName == FocusDistanceName || TouchedName == PointRotationName || TouchedName == SplineCurvesName;
341 Если (bShouldBroadcast)
343   Вызывает OnSplineUpdated.Broadcast()
```

<a id="sym-226336"></a>

## FCineSplineInstanceData::ApplyToComponent

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineComponent.cpp, строка 348 · function

```
void FCineSplineInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

AST · строки 348–359

```
350 Если (UCineSplineComponent* SplineComp = CastChecked<UCineSplineComponent>(Component))
354   Вызывает SplineComp->UpdateSpline()
356   Вызывает Super::ApplyToComponent(Component, CacheApplyPhase)
357   Вызывает SplineComp->ApplyComponentInstanceData(this, (CacheApplyPhase == ECacheApplyPhase::PostUserConstructionScript))
```

<a id="sym-226337"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCineSpline,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-226338"></a>

## UCineSplineMetadata::InsertPoint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineMetadata.cpp, строка 7 · function

```
void UCineSplineMetadata::InsertPoint(int32 Index,float Alpha,bool bClosedLoop)
```

AST · строки 7–73

```
9 Если (Index < 0)
11   Вызывает UE_LOGF(LogCineSpline, Error, "InsertPoint - invalid Index: %d", Index)
12   Завершает вызов без значения
14 Записывает в Alpha значение FMath::Clamp(Alpha, 0.f, 1.f)
16 Вызывает Modify()
18 Объявляет — int32 NumPoints = FocalLength.Points.Num();
19 Объявляет — float InputKey = static_cast<float>(Index);
20 Если (Index >= NumPoints)
23   Вызывает AddPoint(InputKey)
25 Иначе
27   Объявляет — const int32 PrevIndex = (bClosedLoop && Index == 0 ? NumPoints - 1 : Index - 1);
28   Объявляет — const bool bHasPrevIndex = (PrevIndex >= 0 && PrevIndex < NumPoints);
29   Объявляет — float NewFocalLengthVal = FocalLength.Points[Index].OutVal;
30   Объявляет — float NewApertureVal = Aperture.Points[Index].OutVal;
31   Объявляет — float NewFocusDistanceVal = FocusDistance.Points[Index].OutVal;
32   Объявляет — float NewAbsolutePositionVal = AbsolutePosition.Points[Index].OutVal;
33   Объявляет — FQuat NewRotationVal = PointRotation.Points[Index].OutVal;
34   Если (bHasPrevIndex)
36     Объявляет — float PrevFocalLengthVal = FocalLength.Points[PrevIndex].OutVal;
37     Объявляет — float PrevApertureVal = Aperture.Points[PrevIndex].OutVal;
38     Объявляет — float PrevFocusDistanceVal = FocusDistance.Points[PrevIndex].OutVal;
39     Объявляет — float PrevAbsolutePositionVal = AbsolutePosition.Points[PrevIndex].OutVal;
40     Объявляет — FQuat PrevRotationVal = PointRotation.Points[PrevIndex].OutVal;
41     Записывает в NewFocalLengthVal значение FMath::LerpStable(PrevFocalLengthVal, NewFocalLengthVal, Alpha)
42     Записывает в NewApertureVal значение FMath::LerpStable(PrevApertureVal, NewApertureVal, Alpha)
43     Записывает в NewFocusDistanceVal значение FMath::LerpStable(PrevFocusDistanceVal, NewFocusDistanceVal, Alpha)
44     Записывает в NewAbsolutePositionVal значение FMath::LerpStable(PrevAbsolutePositionVal, NewAbsolutePositionVal, Alpha)
45     Записывает в NewRotationVal значение FMath::LerpStable(PrevRotationVal, NewRotationVal, Alpha)
47   Объявляет — FInterpCurvePoint<float> NewAbsolutePosition(InputKey, NewAbsolutePositionVal);
48   Вызывает AbsolutePosition.Points.Insert(NewAbsolutePosition, Index)
50   Объявляет — FInterpCurvePoint<float> NewFocalLength(InputKey, NewFocalLengthVal);
51   Вызывает FocalLength.Points.Insert(NewFocalLength, Index)
53   Объявляет — FInterpCurvePoint<float> NewAperture(InputKey, NewApertureVal);
54   Вызывает Aperture.Points.Insert(NewAperture, Index)
56   Объявляет — FInterpCurvePoint<float> NewFocusDistance(InputKey, NewFocusDistanceVal);
57   Вызывает FocusDistance.Points.Insert(NewFocusDistance, Index)
59   Объявляет — FInterpCurvePoint<FQuat> NewRotation(InputKey, NewRotationVal);
60   Вызывает PointRotation.Points.Insert(NewRotation, Index)
63   Цикл — for (int32 i = Index + 1; i < FocalLength.Points.Num(); ++i)
65     Обновляет FocalLength.Points[i].InVal операцией += с 1.0f
66     Обновляет Aperture.Points[i].InVal операцией += с 1.0f
67     Обновляет FocusDistance.Points[i].InVal операцией += с 1.0f
68     Обновляет AbsolutePosition.Points[i].InVal операцией += с 1.0f
69     Обновляет PointRotation.Points[i].InVal операцией += с 1.0f
71   Вызывает AutoSetTangents()
```

<a id="sym-226339"></a>

## UCineSplineMetadata::UpdatePoint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineMetadata.cpp, строка 75 · function

```
void UCineSplineMetadata::UpdatePoint(int32 Index,float Alpha,bool bClosedLoop)
```

AST · строки 75–113

```
77 Объявляет — int32 NumPoints = FocalLength.Points.Num();
78 Если (!FocalLength.Points.IsValidIndex(Index))
80   Вызывает UE_LOGF(LogCineSpline, Error, "UpdatePoint - invalid Index: %d", Index)
81   Завершает вызов без значения
83 Записывает в Alpha значение FMath::Clamp(Alpha, 0.f, 1.f)
85 Объявляет — int32 PrevIndex = (bClosedLoop && Index == 0 ? NumPoints - 1 : Index - 1);
86 Объявляет — int32 NextIndex = (bClosedLoop && Index + 1 > NumPoints ? 0 : Index + 1);
88 Объявляет — bool bHasPrevIndex = (PrevIndex >= 0 && PrevIndex < NumPoints);
89 Объявляет — bool bHasNextIndex = (NextIndex >= 0 && NextIndex < NumPoints);
91 Вызывает Modify()
93 Если (bHasPrevIndex && bHasNextIndex)
95   Объявляет — float PrevAbsolutePositionVal = AbsolutePosition.Points[PrevIndex].OutVal;
96   Объявляет — float PrevFocalLengthVal = FocalLength.Points[PrevIndex].OutVal;
97   Объявляет — float PrevApertureVal = Aperture.Points[PrevIndex].OutVal;
98   Объявляет — float PrevFocusDistanceVal = FocusDistance.Points[PrevIndex].OutVal;
99   Объявляет — FQuat PrevRotationVal = PointRotation.Points[PrevIndex].OutVal;
100   Объявляет — float NextAbsolutePositionVal = AbsolutePosition.Points[NextIndex].OutVal;
101   Объявляет — float NextFocalLengthVal = FocalLength.Points[NextIndex].OutVal;
102   Объявляет — float NextApertureVal = Aperture.Points[NextIndex].OutVal;
103   Объявляет — float NextFocusDistanceVal = FocusDistance.Points[NextIndex].OutVal;
104   Объявляет — FQuat NextRotationVal = PointRotation.Points[NextIndex].OutVal;
106   Записывает в AbsolutePosition.Points[Index].OutVal значение FMath::LerpStable(PrevAbsolutePositionVal, NextAbsolutePositionVal, Alpha)
107   Записывает в FocalLength.Points[Index].OutVal значение FMath::LerpStable(PrevFocalLengthVal, NextFocalLengthVal, Alpha)
108   Записывает в Aperture.Points[Index].OutVal значение FMath::LerpStable(PrevApertureVal, NextApertureVal, Alpha)
109   Записывает в FocusDistance.Points[Index].OutVal значение FMath::LerpStable(PrevFocusDistanceVal, NextFocusDistanceVal, Alpha)
110   Записывает в PointRotation.Points[Index].OutVal значение FMath::LerpStable(PrevRotationVal, NextRotationVal, Alpha)
112 Вызывает AutoSetTangents()
```

<a id="sym-226340"></a>

## UCineSplineMetadata::AddPoint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineMetadata.cpp, строка 115 · function

```
void UCineSplineMetadata::AddPoint(float InputKey)
```

AST · строки 115–143

```
117 Вызывает Modify()
119 Объявляет — float NewAbsolutePositionVal = -1.0f;
120 Объявляет — float NewFocalLengthVal = 35.0f;
121 Объявляет — float NewApertureVal = 2.8f;
122 Объявляет — float NewFocusDistanceVal = 100000.f;
123 Объявляет — FQuat NewRotationVal = FQuat::Identity;
125 Объявляет — int Index = FocalLength.Points.Num() - 1;
126 Если (Index >= 0)
128   Записывает в NewFocalLengthVal значение FocalLength.Points[Index].OutVal
129   Записывает в NewApertureVal значение Aperture.Points[Index].OutVal
130   Записывает в NewFocusDistanceVal значение FocusDistance.Points[Index].OutVal
131   Записывает в NewAbsolutePositionVal значение AbsolutePosition.Points[Index].OutVal + 1.0f
132   Записывает в NewRotationVal значение PointRotation.Points[Index].OutVal
135 Объявляет — float NewInputKey = static_cast<float>(++Index);
136 Вызывает FocalLength.Points.Emplace(NewInputKey, NewFocalLengthVal)
137 Вызывает Aperture.Points.Emplace(NewInputKey, NewApertureVal)
138 Вызывает FocusDistance.Points.Emplace(NewInputKey, NewFocusDistanceVal)
139 Вызывает AbsolutePosition.Points.Emplace(NewInputKey, NewAbsolutePositionVal)
140 Вызывает PointRotation.Points.Emplace(NewInputKey, NewRotationVal)
142 Вызывает AutoSetTangents()
```

<a id="sym-226341"></a>

## UCineSplineMetadata::RemovePoint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineMetadata.cpp, строка 145 · function

```
void UCineSplineMetadata::RemovePoint(int32 Index)
```

AST · строки 145–166

```
147 Вызывает check(Index < FocalLength.Points.Num())
149 Вызывает Modify()
150 Вызывает AbsolutePosition.Points.RemoveAt(Index)
151 Вызывает FocalLength.Points.RemoveAt(Index)
152 Вызывает Aperture.Points.RemoveAt(Index)
153 Вызывает FocusDistance.Points.RemoveAt(Index)
154 Вызывает PointRotation.Points.RemoveAt(Index)
156 Цикл — for (int32 i = Index; i < FocalLength.Points.Num(); ++i)
158   Обновляет AbsolutePosition.Points[i].InVal операцией -= с 1.0f
159   Обновляет FocalLength.Points[i].InVal операцией -= с 1.0f
160   Обновляет Aperture.Points[i].InVal операцией -= с 1.0f
161   Обновляет FocusDistance.Points[i].InVal операцией -= с 1.0f
162   Обновляет PointRotation.Points[i].InVal операцией -= с 1.0f
165 Вызывает AutoSetTangents()
```

<a id="sym-226342"></a>

## UCineSplineMetadata::DuplicatePoint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineMetadata.cpp, строка 168 · function

```
void UCineSplineMetadata::DuplicatePoint(int32 Index)
```

AST · строки 168–197

```
170 Вызывает check(Index < FocalLength.Points.Num())
172 Объявляет — int32 NumPoints = FocalLength.Points.Num();
173 Объявляет — float NewValue = AbsolutePosition.Points[Index].OutVal + 1.0f;
174 Если (Index < NumPoints - 1)
176   Записывает в NewValue значение (AbsolutePosition.Points[Index].OutVal + AbsolutePosition.Points[Index + 1].OutVal) * 0.5
179 Вызывает Modify()
180 Вызывает AbsolutePosition.Points.Insert(FInterpCurvePoint<float>(AbsolutePosition.Points[Index]), Index)
181 Вызывает FocalLength.Points.Insert(FInterpCurvePoint<float>(FocalLength.Points[Index]), Index)
182 Вызывает Aperture.Points.Insert(FInterpCurvePoint<float>(Aperture.Points[Index]), Index)
183 Вызывает FocusDistance.Points.Insert(FInterpCurvePoint<float>(FocusDistance.Points[Index]), Index)
184 Вызывает PointRotation.Points.Insert(FInterpCurvePoint<FQuat>(PointRotation.Points[Index]), Index)
185 Записывает в AbsolutePosition.Points[Index+1].OutVal значение NewValue
188 Цикл — for (int32 i = Index + 1; i < FocalLength.Points.Num(); ++i)
190   Обновляет AbsolutePosition.Points[i].InVal операцией += с 1.0f
191   Обновляет FocalLength.Points[i].InVal операцией += с 1.0f
192   Обновляет Aperture.Points[i].InVal операцией += с 1.0f
193   Обновляет FocusDistance.Points[i].InVal операцией += с 1.0f
194   Обновляет PointRotation.Points[i].InVal операцией += с 1.0f
196 Вызывает AutoSetTangents()
```

<a id="sym-226343"></a>

## UCineSplineMetadata::CopyPoint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineMetadata.cpp, строка 199 · function

```
void UCineSplineMetadata::CopyPoint(const USplineMetadata * FromSplineMetadata,int32 FromIndex,int32 ToIndex)
```

AST · строки 199–217

```
201 Вызывает check(FromSplineMetadata != nullptr)
203 Если (const UCineSplineMetadata* FromMetadata = Cast<UCineSplineMetadata>(FromSplineMetadata))
205   Вызывает check(ToIndex < FocalLength.Points.Num())
206   Вызывает check(FromIndex < FromMetadata->FocalLength.Points.Num())
208   Вызывает Modify()
209   Записывает в FocalLength.Points[ToIndex].OutVal значение FromMetadata->FocalLength.Points[FromIndex].OutVal
210   Записывает в Aperture.Points[ToIndex].OutVal значение FromMetadata->Aperture.Points[FromIndex].OutVal
211   Записывает в FocusDistance.Points[ToIndex].OutVal значение FromMetadata->FocusDistance.Points[FromIndex].OutVal
212   Записывает в AbsolutePosition.Points[ToIndex].OutVal значение FromMetadata->AbsolutePosition.Points[FromIndex].OutVal
213   Записывает в PointRotation.Points[ToIndex].OutVal значение FromMetadata->PointRotation.Points[FromIndex].OutVal
215   Вызывает AutoSetTangents()
```

<a id="sym-226344"></a>

## UCineSplineMetadata::Reset

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineMetadata.cpp, строка 219 · function

```
void UCineSplineMetadata::Reset(int32 NumPoints)
```

AST · строки 219–227

```
221 Вызывает Modify()
222 Вызывает FocalLength.Points.Reset(NumPoints)
223 Вызывает Aperture.Points.Reset(NumPoints)
224 Вызывает FocusDistance.Points.Reset(NumPoints)
225 Вызывает AbsolutePosition.Points.Reset(NumPoints)
226 Вызывает PointRotation.Points.Reset(NumPoints)
```

<a id="sym-226345"></a>

## UCineSplineMetadata::AutoSetTangents

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineMetadata.cpp, строка 229 · function

```
void UCineSplineMetadata::AutoSetTangents()
```

AST · строки 229–236

```
231 Вызывает Modify()
232 Вызывает FocalLength.AutoSetTangents(0.0f, false)
233 Вызывает Aperture.AutoSetTangents(0.0f, false)
234 Вызывает FocusDistance.AutoSetTangents(0.0f, false)
235 Вызывает PointRotation.AutoSetTangents(0.0f, false)
```

<a id="sym-226346"></a>

## UCineSplineMetadata::SetTangentType

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineMetadata.cpp, строка 238 · function

```
void UCineSplineMetadata::SetTangentType(int32 Index,ECineSplineMetadataTangentType TangentType)
```

AST · строки 238–252

```
240 Вызывает check(Index < FocalLength.Points.Num())
241 Вызывает check(Index >= 0)
243 Объявляет — EInterpCurveMode Mode = ConvertCineSplineMetadataTangentTypeToInterpCurveMode(TangentType);
244 Если (Mode != CIM_Unknown)
246   Вызывает Modify()
247   Записывает в FocalLength.Points[Index].InterpMode значение Mode
248   Записывает в Aperture.Points[Index].InterpMode значение Mode
249   Записывает в FocusDistance.Points[Index].InterpMode значение Mode
250   Записывает в PointRotation.Points[Index].InterpMode значение Mode
```

<a id="sym-226347"></a>

## ConvertCineSplineMetadataTangentTypeToInterpCurveMode

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineMetadata.cpp, строка 254 · function

```
EInterpCurveMode ConvertCineSplineMetadataTangentTypeToInterpCurveMode(ECineSplineMetadataTangentType MetadataTangentType)
```

AST · строки 254–270

```
256 Выбор ветви — switch (MetadataTangentType)
258   Ветка ECineSplineMetadataTangentType::Linear
259     Возвращает CIM_Linear
260   Ветка ECineSplineMetadataTangentType::Curve
261     Возвращает CIM_CurveAuto
262   Ветка ECineSplineMetadataTangentType::Constant
263     Возвращает CIM_Constant
264   Ветка ECineSplineMetadataTangentType::CurveClamped
265     Возвращает CIM_CurveAutoClamped
267   Ветка default
268     Возвращает CIM_Unknown
```

<a id="sym-226348"></a>

## ConvertInterpCurveModeToCineSplineMetadataTangentType

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineMetadata.cpp, строка 272 · function

```
ECineSplineMetadataTangentType ConvertInterpCurveModeToCineSplineMetadataTangentType(EInterpCurveMode InterpCurveMode)
```

AST · строки 272–288

```
274 Выбор ветви — switch (InterpCurveMode)
276   Ветка CIM_Linear
277     Возвращает ECineSplineMetadataTangentType::Linear
278   Ветка CIM_CurveAuto
279     Возвращает ECineSplineMetadataTangentType::Curve
280   Ветка CIM_Constant
281     Возвращает ECineSplineMetadataTangentType::Constant
282   Ветка CIM_CurveAutoClamped
283     Возвращает ECineSplineMetadataTangentType::CurveClamped
285   Ветка default
286     Возвращает ECineSplineMetadataTangentType::Linear
```

<a id="sym-226349"></a>

## FixupCurve

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineMetadata.cpp, строка 292 · function

```
void FixupCurve(FInterpCurve<T> & Curve,const T & DefaultValue,int32 NumPoints)
```

AST · строки 292–312

```
295 Цикл — for (int32 PointIndex = 0; PointIndex < Curve.Points.Num(); PointIndex++)
297   Объявляет — float InVal = PointIndex;
298   Записывает в Curve.Points[PointIndex].InVal значение InVal
301 Цикл с условием — while (Curve.Points.Num() < NumPoints)
304   Объявляет — float InVal = Curve.Points.Num() > 0 ? Curve.Points[Curve.Points.Num() - 1].InVal + 1.0f : 0.0f;
305   Вызывает Curve.Points.Add(FInterpCurvePoint<T>(InVal, DefaultValue))
308 Если (Curve.Points.Num() > NumPoints)
310   Вызывает Curve.Points.RemoveAt(NumPoints, Curve.Points.Num() - NumPoints)
```

<a id="sym-226350"></a>

## UCineSplineMetadata::Fixup

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineMetadata.cpp, строка 315 · function

```
void UCineSplineMetadata::Fixup(int32 NumPoints,USplineComponent * SplineComp)
```

AST · строки 315–325

```
317 Объявляет — const FCineSplineCurveDefaults& Defaults = CastChecked<UCineSplineComponent>(SplineComp)->CameraSplineDefaults;
318 Ветка препроцессора — #if WITH_EDITORONLY_DATA
319   Вызывает FixupCurve(FocalLength, Defaults.DefaultFocalLength, NumPoints)
320   Вызывает FixupCurve(Aperture, Defaults.DefaultAperture, NumPoints)
321   Вызывает FixupCurve(FocusDistance, Defaults.DefaultFocusDistance, NumPoints)
322   Вызывает FixupCurve(AbsolutePosition, Defaults.DefaultAbsolutePosition, NumPoints)
323   Вызывает FixupCurve(PointRotation, Defaults.DefaultPointRotation, NumPoints)
```

<a id="sym-226351"></a>

## UCineSplineMetadata::PostEditChangeProperty

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Private/CineSplineMetadata.cpp, строка 328 · function

```
void UCineSplineMetadata::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 328–362

```
330 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
332 Объявляет — const FProperty* TouchedProperty = PropertyChangedEvent.Property;
333 Объявляет — const FName TouchedName = TouchedProperty ? TouchedProperty->GetFName() : NAME_None;
335 Объявляет — static const FName AbsolutePositionName = GET_MEMBER_NAME_CHECKED(UCineSplineMetadata, AbsolutePosition);
336 Объявляет — static const FName FocalLengthName = GET_MEMBER_NAME_CHECKED(UCineSplineMetadata, FocalLength);
337 Объявляет — static const FName ApertureName = GET_MEMBER_NAME_CHECKED(UCineSplineMetadata, Aperture);
338 Объявляет — static const FName FocusDistanceName = GET_MEMBER_NAME_CHECKED(UCineSplineMetadata, FocusDistance);
339 Объявляет — static const FName PointRotationName = GET_MEMBER_NAME_CHECKED(UCineSplineMetadata, PointRotation);
340 Объявляет — static const FName SplineCurvesName = GET_MEMBER_NAME_CHECKED(USplineComponent, SplineCurves);
342 Объявляет — const bool bNeedsFixup = TouchedProperty == nullptr || TouchedName == AbsolutePositionName || TouchedName == FocalLengthName || TouchedName == ApertureName || TouchedName == FocusDistanceName || TouchedName == PointRotationName || TouchedName == SplineCurvesName;
351 Если (bNeedsFixup)
353   Если (UCineSplineComponent* OwningSpline = GetTypedOuter<UCineSplineComponent>())
355     Объявляет — const int32 NumOfPoints = OwningSpline->GetNumberOfSplinePoints();
356     Если (NumOfPoints > 0)
358       Вызывает Fixup(NumOfPoints, OwningSpline)
```

<a id="sym-226352"></a>

## ACineCameraAttachMount::ACineCameraAttachMount

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraAttachMount.h, строка 24 · prototype

```
UE_API ACineCameraAttachMount::ACineCameraAttachMount(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0227.md#sym-226260)

<a id="sym-226353"></a>

## ACineCameraAttachMount::Tick

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraAttachMount.h, строка 26 · prototype

```
UE_API void ACineCameraAttachMount::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0227.md#sym-226261)

<a id="sym-226354"></a>

## ACineCameraAttachMount::ShouldTickIfViewportsOnly

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraAttachMount.h, строка 27 · prototype

```
UE_API bool ACineCameraAttachMount::ShouldTickIfViewportsOnly() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226262)

<a id="sym-226355"></a>

## ACineCameraAttachMount::GetDefaultAttachComponent

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraAttachMount.h, строка 28 · prototype

```
UE_API class USceneComponent * ACineCameraAttachMount::GetDefaultAttachComponent() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226263)

<a id="sym-226356"></a>

## ACineCameraAttachMount::SetEnableLocationLag

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraAttachMount.h, строка 64 · prototype

```
UE_API void ACineCameraAttachMount::SetEnableLocationLag(bool bEnabled)
```

[Разбор связанной реализации](symbols-0227.md#sym-226273)

Комментарий исходника

```
Set bEnableLocationLag
```

<a id="sym-226357"></a>

## ACineCameraAttachMount::SetEnableRotationLag

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraAttachMount.h, строка 68 · prototype

```
UE_API void ACineCameraAttachMount::SetEnableRotationLag(bool bEnabled)
```

[Разбор связанной реализации](symbols-0227.md#sym-226274)

Комментарий исходника

```
Set bEnableRotationLag
```

<a id="sym-226358"></a>

## ACineCameraAttachMount::SetLocationLagSpeed

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraAttachMount.h, строка 72 · prototype

```
UE_API void ACineCameraAttachMount::SetLocationLagSpeed(float Speed)
```

[Разбор связанной реализации](symbols-0227.md#sym-226275)

Комментарий исходника

```
Set LocationLagSpeed
```

<a id="sym-226359"></a>

## ACineCameraAttachMount::SetRotationLagSpeed

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraAttachMount.h, строка 76 · prototype

```
UE_API void ACineCameraAttachMount::SetRotationLagSpeed(float Speed)
```

[Разбор связанной реализации](symbols-0227.md#sym-226276)

Комментарий исходника

```
Set RotationLagSpeed
```

<a id="sym-226360"></a>

## ACineCameraAttachMount::SetTransformFilter

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraAttachMount.h, строка 80 · prototype

```
UE_API void ACineCameraAttachMount::SetTransformFilter(const FTransformFilter & InFilter)
```

[Разбор связанной реализации](symbols-0227.md#sym-226277)

Комментарий исходника

```
Set TransformFilter for the internal constraint
```

<a id="sym-226361"></a>

## ACineCameraAttachMount::PostEditChangeProperty

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraAttachMount.h, строка 107 · prototype

```
UE_API void ACineCameraAttachMount::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0227.md#sym-226264)

<a id="sym-226362"></a>

## ACineCameraAttachMount::PostEditChangeChainProperty

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraAttachMount.h, строка 108 · prototype

```
UE_API void ACineCameraAttachMount::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0227.md#sym-226265)

<a id="sym-226363"></a>

## ACineCameraAttachMount::GetConstraint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraAttachMount.h, строка 113 · prototype

```
UE_API UTickableParentConstraint * ACineCameraAttachMount::GetConstraint()
```

[Разбор связанной реализации](symbols-0227.md#sym-226268)

Комментарий исходника

```
Get ParentConstraint object. Returns nullptr if there is no constraint
```

<a id="sym-226364"></a>

## ACineCameraAttachMount::ResetLocationOffset

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraAttachMount.h, строка 117 · prototype

```
UE_API void ACineCameraAttachMount::ResetLocationOffset()
```

[Разбор связанной реализации](symbols-0227.md#sym-226269)

Комментарий исходника

```
Reset constraint offset for location
```

<a id="sym-226365"></a>

## ACineCameraAttachMount::ResetRotationOffset

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraAttachMount.h, строка 121 · prototype

```
UE_API void ACineCameraAttachMount::ResetRotationOffset()
```

[Разбор связанной реализации](symbols-0227.md#sym-226270)

Комментарий исходника

```
Reset constraint offset for rotation
```

<a id="sym-226366"></a>

## ACineCameraAttachMount::ZeroRoll

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraAttachMount.h, строка 125 · prototype

```
UE_API void ACineCameraAttachMount::ZeroRoll()
```

[Разбор связанной реализации](symbols-0227.md#sym-226271)

Комментарий исходника

```
Zero out rotationX in world space. This can help setting the mount parallel to the ground.
```

<a id="sym-226367"></a>

## ACineCameraAttachMount::ZeroTilt

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraAttachMount.h, строка 129 · prototype

```
UE_API void ACineCameraAttachMount::ZeroTilt()
```

[Разбор связанной реализации](symbols-0227.md#sym-226272)

Комментарий исходника

```
Zero out rotationY in world space. This can help setting the mount parallel to the ground.
```

<a id="sym-226368"></a>

## ACineCameraAttachMount::CreateConstraint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraAttachMount.h, строка 134 · prototype

```
void ACineCameraAttachMount::CreateConstraint()
```

[Разбор связанной реализации](symbols-0227.md#sym-226267)

<a id="sym-226369"></a>

## ACineCameraAttachMount::UpdateAxisFilter

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraAttachMount.h, строка 135 · prototype

```
void ACineCameraAttachMount::UpdateAxisFilter()
```

[Разбор связанной реализации](symbols-0227.md#sym-226266)

<a id="sym-226370"></a>

## ACineCameraAttachMount::CreatePreviewMesh

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraAttachMount.h, строка 138 · prototype

```
void ACineCameraAttachMount::CreatePreviewMesh()
```

[Разбор связанной реализации](symbols-0227.md#sym-226278)

<a id="sym-226371"></a>

## ACineCameraAttachMount::UpdatePreviewMeshes

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraAttachMount.h, строка 139 · prototype

```
void ACineCameraAttachMount::UpdatePreviewMeshes()
```

[Разбор связанной реализации](symbols-0227.md#sym-226279)

<a id="sym-226372"></a>

## ACineCameraRigRail::ACineCameraRigRail

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 50 · prototype

```
ACineCameraRigRail::ACineCameraRigRail(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0227.md#sym-226280)

<a id="sym-226373"></a>

## ACineCameraRigRail::Tick

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 52 · prototype

```
void ACineCameraRigRail::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0227.md#sym-226291)

<a id="sym-226374"></a>

## ACineCameraRigRail::PostLoad

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 53 · prototype

```
void ACineCameraRigRail::PostLoad()
```

[Разбор связанной реализации](symbols-0227.md#sym-226292)

<a id="sym-226375"></a>

## ACineCameraRigRail::GetCineSplineComponent

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 57 · function

```
UCineSplineComponent * ACineCameraRigRail::GetCineSplineComponent() const
```

AST · строки 57–57

```
57 Возвращает CineSplineComponent
```

<a id="sym-226376"></a>

## ACineCameraRigRail::SetSplineComponent

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 60 · function

```
void ACineCameraRigRail::SetSplineComponent(UCineSplineComponent * NewSplineComponent)
```

Выполняет присваивание CineSplineComponent из NewSplineComponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–60

```
60 Записывает в CineSplineComponent значение NewSplineComponent
```

<a id="sym-226377"></a>

## ACineCameraRigRail::SetSplineMeshMaterial

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 159 · prototype

```
void ACineCameraRigRail::SetSplineMeshMaterial(UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0227.md#sym-226285)

Комментарий исходника

```
Set spline mesh material
```

<a id="sym-226378"></a>

## ACineCameraRigRail::SetSplineMeshTexture

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 163 · prototype

```
void ACineCameraRigRail::SetSplineMeshTexture(UTexture2D * InTexture)
```

[Разбор связанной реализации](symbols-0227.md#sym-226286)

Комментарий исходника

```
Set texture used in the spline mesh material
```

<a id="sym-226379"></a>

## ACineCameraRigRail::GetVelocityAtPosition

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 167 · prototype

```
FVector ACineCameraRigRail::GetVelocityAtPosition(const float InPosition,const float delta=0.001) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226288)

Комментарий исходника

```
Calculate internal velocity at the given position
```

<a id="sym-226380"></a>

## ACineCameraRigRail::SetDriveMode

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 171 · prototype

```
void ACineCameraRigRail::SetDriveMode(ECineCameraRigRailDriveMode InMode)
```

[Разбор связанной реализации](symbols-0227.md#sym-226297)

Комментарий исходника

```
Set drive mode
```

<a id="sym-226381"></a>

## ACineCameraRigRail::SetDisplaySpeedHeatmap

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 175 · prototype

```
void ACineCameraRigRail::SetDisplaySpeedHeatmap(bool bEnable)
```

[Разбор связанной реализации](symbols-0227.md#sym-226298)

Комментарий исходника

```
Enable display speed heatmap
```

<a id="sym-226382"></a>

## ACineCameraRigRail::IsSequencerDriven

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 179 · prototype

```
bool ACineCameraRigRail::IsSequencerDriven()
```

[Разбор связанной реализации](symbols-0227.md#sym-226301)

Комментарий исходника

```
Returns true if the rig rail is driven by Sequencer
```

<a id="sym-226383"></a>

## ACineCameraRigRail::SetAbsolutePositionOnRail

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 183 · prototype

```
void ACineCameraRigRail::SetAbsolutePositionOnRail(float Value)
```

[Разбор связанной реализации](symbols-0227.md#sym-226287)

Комментарий исходника

```
Set AbsolutePositionOnRail value
```

<a id="sym-226384"></a>

## ACineCameraRigRail::PostEditChangeProperty

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 186 · prototype

```
void ACineCameraRigRail::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0227.md#sym-226284)

<a id="sym-226385"></a>

## ACineCameraRigRail::UpdateRailComponents

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 193 · prototype

```
void ACineCameraRigRail::UpdateRailComponents()
```

[Разбор связанной реализации](symbols-0227.md#sym-226282)

<a id="sym-226386"></a>

## ACineCameraRigRail::UpdateSplineMeshMID

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 195 · prototype

```
void ACineCameraRigRail::UpdateSplineMeshMID()
```

[Разбор связанной реализации](symbols-0227.md#sym-226283)

<a id="sym-226387"></a>

## ACineCameraRigRail::SetMIDParameters

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 196 · prototype

```
void ACineCameraRigRail::SetMIDParameters()
```

[Разбор связанной реализации](symbols-0227.md#sym-226290)

<a id="sym-226388"></a>

## ACineCameraRigRail::UpdateSpeedHeatmap

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 197 · prototype

```
void ACineCameraRigRail::UpdateSpeedHeatmap()
```

[Разбор связанной реализации](symbols-0227.md#sym-226300)

<a id="sym-226389"></a>

## ACineCameraRigRail::OnSplineEdited

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 199 · prototype

```
void ACineCameraRigRail::OnSplineEdited()
```

[Разбор связанной реализации](symbols-0227.md#sym-226289)

<a id="sym-226390"></a>

## ACineCameraRigRail::DriveByParam

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 201 · prototype

```
void ACineCameraRigRail::DriveByParam(float DeltaTime)
```

[Разбор связанной реализации](symbols-0227.md#sym-226293)

<a id="sym-226391"></a>

## ACineCameraRigRail::DriveBySpeed

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 202 · prototype

```
void ACineCameraRigRail::DriveBySpeed(float DeltaTime)
```

[Разбор связанной реализации](symbols-0227.md#sym-226294)

<a id="sym-226392"></a>

## ACineCameraRigRail::StartPositionValue

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 203 · prototype

```
float ACineCameraRigRail::StartPositionValue() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226295)

<a id="sym-226393"></a>

## ACineCameraRigRail::LastPositionValue

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 204 · prototype

```
float ACineCameraRigRail::LastPositionValue() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226296)

<a id="sym-226394"></a>

## ACineCameraRigRail::UpdateSpeedProgress

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 206 · prototype

```
void ACineCameraRigRail::UpdateSpeedProgress()
```

[Разбор связанной реализации](symbols-0227.md#sym-226299)

<a id="sym-226395"></a>

## ACineCameraRigRail::AdjustDeltaTime

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 207 · prototype

```
float ACineCameraRigRail::AdjustDeltaTime(float InDeltaTime) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226302)

<a id="sym-226396"></a>

## ACineCameraRigRail::PlayForward

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 210 · prototype

```
bool ACineCameraRigRail::PlayForward() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226303)

<a id="sym-226397"></a>

## ACineCameraRigRail::ConditionalRegisterTimerManager

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 213 · prototype

```
void ACineCameraRigRail::ConditionalRegisterTimerManager()
```

[Разбор связанной реализации](symbols-0227.md#sym-226281)

<a id="sym-226398"></a>

## ACineCameraRigRail::FindPositionTrack

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 214 · prototype

```
UMovieSceneFloatTrack * ACineCameraRigRail::FindPositionTrack(const UMovieSceneSequence * InSequence)
```

[Разбор связанной реализации](symbols-0227.md#sym-226304)

<a id="sym-226399"></a>

## ACineCameraRigRail::OnSequencerCheck

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRail.h, строка 220 · prototype

```
void ACineCameraRigRail::OnSequencerCheck()
```

[Разбор связанной реализации](symbols-0227.md#sym-226305)

Комментарий исходника

```
Check if the rig rail is driven by Sequencer
```

<a id="sym-226400"></a>

## UCineCameraRigRailHelpers::CreateOrUpdateSplineHeatmapTexture

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigRailHelpers.h, строка 20 · prototype

```
UE_API void UCineCameraRigRailHelpers::CreateOrUpdateSplineHeatmapTexture(UTexture2D * & Texture,const TArray<float> & DataValues,const float LowValue,const float AverageValue,const float HighValue)
```

[Разбор связанной реализации](symbols-0227.md#sym-226307)

Комментарий исходника

```
Create a transient heatmap texture from data values
```

<a id="sym-226401"></a>

## FCineCameraRigsModule::StartupModule

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigs.h, строка 13 · prototype

```
void FCineCameraRigsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0227.md#sym-226309)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-226402"></a>

## FCineCameraRigsModule::ShutdownModule

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigs.h, строка 14 · prototype

```
void FCineCameraRigsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0227.md#sym-226313)

<a id="sym-226403"></a>

## FCineCameraRigsModule::GetAbsolutePositionOnRail

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigs.h, строка 16 · prototype

```
float FCineCameraRigsModule::GetAbsolutePositionOnRail(const UObject * Object)
```

[Разбор связанной реализации](symbols-0227.md#sym-226311)

<a id="sym-226404"></a>

## FCineCameraRigsModule::SetAbsolutePositionOnRail

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineCameraRigs.h, строка 17 · prototype

```
void FCineCameraRigsModule::SetAbsolutePositionOnRail(UObject * Object,float InNewValue)
```

[Разбор связанной реализации](symbols-0227.md#sym-226312)

<a id="sym-226405"></a>

## UCineSplineComponent::UCineSplineComponent

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 24 · prototype

```
UE_API UCineSplineComponent::UCineSplineComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0227.md#sym-226314)

<a id="sym-226406"></a>

## UCineSplineComponent::PostEditChangeProperty

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 34 · prototype

```
UE_API void UCineSplineComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0227.md#sym-226335)

<a id="sym-226407"></a>

## UCineSplineComponent::PostLoad

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 36 · prototype

```
UE_API void UCineSplineComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0227.md#sym-226317)

<a id="sym-226408"></a>

## UCineSplineComponent::GetSplinePointsMetadata

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 40 · prototype

```
UE_API USplineMetadata * UCineSplineComponent::GetSplinePointsMetadata()
```

[Разбор связанной реализации](symbols-0227.md#sym-226315)

Комментарий исходника

```
Spline component interface
```

<a id="sym-226409"></a>

## UCineSplineComponent::GetSplinePointsMetadata

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 41 · prototype

```
UE_API const USplineMetadata * UCineSplineComponent::GetSplinePointsMetadata() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226316)

<a id="sym-226410"></a>

## UCineSplineComponent::AllowsSplinePointScaleEditing

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 42 · function

```
bool UCineSplineComponent::AllowsSplinePointScaleEditing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-226411"></a>

## UCineSplineComponent::ApplyComponentInstanceData

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 44 · prototype

```
UE_API void UCineSplineComponent::ApplyComponentInstanceData(struct FCineSplineInstanceData * ComponentInstanceData,const bool bPostUCS)
```

[Разбор связанной реализации](symbols-0227.md#sym-226319)

<a id="sym-226412"></a>

## UCineSplineComponent::GetComponentInstanceData

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 47 · prototype

```
UE_API TStructOnScope<FActorComponentInstanceData> UCineSplineComponent::GetComponentInstanceData() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226318)

Комментарий исходника

```
UActorComponent Interface
```

<a id="sym-226413"></a>

## UCineSplineComponent::SetFocalLengthAtSplinePoint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 55 · prototype

```
UE_API void UCineSplineComponent::SetFocalLengthAtSplinePoint(const int32 PointIndex,const float Value)
```

[Разбор связанной реализации](symbols-0227.md#sym-226321)

Комментарий исходника

```
Set focal lenght metadata at a given splint point
```

<a id="sym-226414"></a>

## UCineSplineComponent::SetApertureAtSplinePoint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 59 · prototype

```
UE_API void UCineSplineComponent::SetApertureAtSplinePoint(const int32 PointIndex,const float value)
```

[Разбор связанной реализации](symbols-0227.md#sym-226322)

Комментарий исходника

```
Set aperture metadata at a given spline point
```

<a id="sym-226415"></a>

## UCineSplineComponent::SetFocusDistanceAtSplinePoint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 63 · prototype

```
UE_API void UCineSplineComponent::SetFocusDistanceAtSplinePoint(const int32 PointIndex,const float value)
```

[Разбор связанной реализации](symbols-0227.md#sym-226323)

Комментарий исходника

```
Set focus distance metadata at a given spline point
```

<a id="sym-226416"></a>

## UCineSplineComponent::SetAbsolutePositionAtSplinePoint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 67 · prototype

```
UE_API void UCineSplineComponent::SetAbsolutePositionAtSplinePoint(const int32 PointIndex,const float value)
```

[Разбор связанной реализации](symbols-0227.md#sym-226324)

Комментарий исходника

```
Set custom position metadata at a given spline point
```

<a id="sym-226417"></a>

## UCineSplineComponent::SetPointRotationAtSplinePoint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 71 · prototype

```
UE_API void UCineSplineComponent::SetPointRotationAtSplinePoint(const int32 PointIndex,const FQuat value)
```

[Разбор связанной реализации](symbols-0227.md#sym-226325)

Комментарий исходника

```
Set camera rotation metadata at a given spline point
```

<a id="sym-226418"></a>

## UCineSplineComponent::FindSplineDataAtPosition

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 75 · prototype

```
UE_API bool UCineSplineComponent::FindSplineDataAtPosition(const float InPosition,int32 & OutIndex,const float Tolerance=0.001f) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226326)

Комментарий исходника

```
Returns true if there is a spline point at given custom position
```

<a id="sym-226419"></a>

## UCineSplineComponent::UpdateSplineDataAtIndex

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 79 · prototype

```
UE_API void UCineSplineComponent::UpdateSplineDataAtIndex(const int InIndex,const FCineSplinePointData & InPointData)
```

[Разбор связанной реализации](symbols-0227.md#sym-226331)

Комментарий исходника

```
Update spline point data at the given spline point
```

<a id="sym-226420"></a>

## UCineSplineComponent::AddSplineDataAtPosition

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 83 · prototype

```
UE_API void UCineSplineComponent::AddSplineDataAtPosition(const float InPosition,const FCineSplinePointData & InPointData)
```

[Разбор связанной реализации](symbols-0227.md#sym-226332)

Комментарий исходника

```
Add a new spline point data at the given custom position
```

<a id="sym-226421"></a>

## UCineSplineComponent::GetSplineDataAtPosition

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 87 · prototype

```
UE_API FCineSplinePointData UCineSplineComponent::GetSplineDataAtPosition(const float InPosition) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226333)

Комментарий исходника

```
Get a spline point data at the given custom position
```

<a id="sym-226422"></a>

## UCineSplineComponent::GetInputKeyAtPosition

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 91 · prototype

```
UE_API float UCineSplineComponent::GetInputKeyAtPosition(const float InPosition) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226327)

Комментарий исходника

```
Get input key value from custom position
```

<a id="sym-226423"></a>

## UCineSplineComponent::GetPositionAtInputKey

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 95 · prototype

```
UE_API float UCineSplineComponent::GetPositionAtInputKey(const float InKey) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226328)

Комментарий исходника

```
Get custom position value at spline input key
```

<a id="sym-226424"></a>

## UCineSplineComponent::GetPointRotationAtSplinePoint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 99 · prototype

```
UE_API FQuat UCineSplineComponent::GetPointRotationAtSplinePoint(int32 Index) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226329)

Комментарий исходника

```
Get camera rotation metadata property value along the spline at spline point
```

<a id="sym-226425"></a>

## UCineSplineComponent::GetPointRotationAtSplineInputKey

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 103 · prototype

```
UE_API FQuat UCineSplineComponent::GetPointRotationAtSplineInputKey(float InKey) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226330)

Комментарий исходника

```
Get camera rotation metadata value along the spline at spline input key
```

<a id="sym-226426"></a>

## UCineSplineComponent::DECLARE_MULTICAST_DELEGATE

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 106 · prototype

```
UCineSplineComponent::DECLARE_MULTICAST_DELEGATE(FOnSplineEdited)
```

Явное объявление · строки 106–106

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSplineEdited). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-226427"></a>

## UCineSplineComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 107 · prototype

```
UCineSplineComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnSplineEdited_BP)
```

Явное объявление · строки 107–107

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSplineEdited_BP). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-226428"></a>

## UCineSplineComponent::UpdateSpline

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 116 · prototype

```
UE_API void UCineSplineComponent::UpdateSpline()
```

[Разбор связанной реализации](symbols-0227.md#sym-226334)

Комментарий исходника

```
Update the spline tangents and SplineReparamTable. And trigers OnSplineEdited delegates
```

<a id="sym-226429"></a>

## UCineSplineComponent::SynchronizeProperties

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 134 · prototype

```
void UCineSplineComponent::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-0227.md#sym-226320)

<a id="sym-226430"></a>

## FCineSplineInstanceData::FCineSplineInstanceData

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 143 · prototype

```
FCineSplineInstanceData::FCineSplineInstanceData()
```

Явное объявление · строки 143–143

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-226431"></a>

## FCineSplineInstanceData::FCineSplineInstanceData

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 144 · function

```
FCineSplineInstanceData::FCineSplineInstanceData(const UCineSplineComponent * SourceComponent)
```

AST · строки 144–144

```
144 Инициализирует — : FSplineInstanceData(SourceComponent)
144 Пустое тело функции.
```

<a id="sym-226432"></a>

## FCineSplineInstanceData::ApplyToComponent

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineComponent.h, строка 146 · prototype

```
void FCineSplineInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

[Разбор связанной реализации](symbols-0227.md#sym-226336)

<a id="sym-226433"></a>

## FCineSplineCurveDefaults::FCineSplineCurveDefaults

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineMetadata.h, строка 19 · function

```
FCineSplineCurveDefaults::FCineSplineCurveDefaults()
```

AST · строки 19–25

```
20 Инициализирует — : DefaultAbsolutePosition(-1.0f) , DefaultFocalLength(35.0f) , DefaultAperture(2.8f) , DefaultFocusDistance(100000.f) , DefaultPointRotation(FQuat::Identity)
25 Пустое тело функции.
```

<a id="sym-226434"></a>

## ConvertCineSplineMetadataTangentTypeToInterpCurveMode

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineMetadata.h, строка 54 · prototype

```
UE_API EInterpCurveMode ConvertCineSplineMetadataTangentTypeToInterpCurveMode(ECineSplineMetadataTangentType MetadataTangentType)
```

[Разбор связанной реализации](symbols-0227.md#sym-226347)

Комментарий исходника

```
Convert ECineSplineMetadataTangentType value to EInterpCurveMode value
```

<a id="sym-226435"></a>

## ConvertInterpCurveModeToCineSplineMetadataTangentType

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineMetadata.h, строка 57 · prototype

```
UE_API ECineSplineMetadataTangentType ConvertInterpCurveModeToCineSplineMetadataTangentType(EInterpCurveMode InterpCurveMode)
```

[Разбор связанной реализации](symbols-0227.md#sym-226348)

Комментарий исходника

```
Convert EInterpCurveMode value to ECineSplineMetadataTangentType value
```

<a id="sym-226436"></a>

## UCineSplineMetadata::InsertPoint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineMetadata.h, строка 66 · prototype

```
UE_API void UCineSplineMetadata::InsertPoint(int32 Index,float Alpha,bool bClosedLoop)
```

[Разбор связанной реализации](symbols-0227.md#sym-226338)

Комментарий исходника

```
Insert point before index, lerping metadata between previous and next key values
```

<a id="sym-226437"></a>

## UCineSplineMetadata::UpdatePoint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineMetadata.h, строка 68 · prototype

```
UE_API void UCineSplineMetadata::UpdatePoint(int32 Index,float Alpha,bool bClosedLoop)
```

[Разбор связанной реализации](symbols-0227.md#sym-226339)

Комментарий исходника

```
Update point at index by lerping metadata between previous and next key values
```

<a id="sym-226438"></a>

## UCineSplineMetadata::AddPoint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineMetadata.h, строка 69 · prototype

```
UE_API void UCineSplineMetadata::AddPoint(float InputKey)
```

[Разбор связанной реализации](symbols-0227.md#sym-226340)

<a id="sym-226439"></a>

## UCineSplineMetadata::RemovePoint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineMetadata.h, строка 70 · prototype

```
UE_API void UCineSplineMetadata::RemovePoint(int32 Index)
```

[Разбор связанной реализации](symbols-0227.md#sym-226341)

<a id="sym-226440"></a>

## UCineSplineMetadata::DuplicatePoint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineMetadata.h, строка 71 · prototype

```
UE_API void UCineSplineMetadata::DuplicatePoint(int32 Index)
```

[Разбор связанной реализации](symbols-0227.md#sym-226342)

<a id="sym-226441"></a>

## UCineSplineMetadata::CopyPoint

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineMetadata.h, строка 72 · prototype

```
UE_API void UCineSplineMetadata::CopyPoint(const USplineMetadata * FromSplineMetadata,int32 FromIndex,int32 ToIndex)
```

[Разбор связанной реализации](symbols-0227.md#sym-226343)

<a id="sym-226442"></a>

## UCineSplineMetadata::Reset

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineMetadata.h, строка 73 · prototype

```
UE_API void UCineSplineMetadata::Reset(int32 NumPoints)
```

[Разбор связанной реализации](symbols-0227.md#sym-226344)

<a id="sym-226443"></a>

## UCineSplineMetadata::Fixup

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineMetadata.h, строка 74 · prototype

```
UE_API void UCineSplineMetadata::Fixup(int32 NumPoints,USplineComponent * SplineComp)
```

[Разбор связанной реализации](symbols-0227.md#sym-226350)

<a id="sym-226444"></a>

## UCineSplineMetadata::PostEditChangeProperty

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineMetadata.h, строка 77 · prototype

```
UE_API void UCineSplineMetadata::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0227.md#sym-226351)

<a id="sym-226445"></a>

## UCineSplineMetadata::AutoSetTangents

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineMetadata.h, строка 96 · prototype

```
UE_API void UCineSplineMetadata::AutoSetTangents()
```

[Разбор связанной реализации](symbols-0227.md#sym-226345)

Комментарий исходника

```
Automatically set the tangents on the metadata parameters based on surrounding points
```

<a id="sym-226446"></a>

## UCineSplineMetadata::SetTangentType

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplineMetadata.h, строка 99 · prototype

```
UE_API void UCineSplineMetadata::SetTangentType(int32 Index,ECineSplineMetadataTangentType TangentType)
```

[Разбор связанной реализации](symbols-0227.md#sym-226346)

Комментарий исходника

```
Specify tangent type on the spline point metadata
```

<a id="sym-226447"></a>

## FCineSplinePointData::FCineSplinePointData

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigs/Public/CineSplinePointData.h, строка 16 · function

```
FCineSplinePointData::FCineSplinePointData()
```

AST · строки 16–22

```
17 Инициализирует — : Location(FVector::ZeroVector) , Rotation(FRotator::ZeroRotator) ,FocalLength(35.0f) , Aperture(2.8f) , FocusDistance(100000.f)
22 Пустое тело функции.
```

<a id="sym-226448"></a>

## FCineCameraRigRailDetails::CustomizeDetails

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 31 · function

```
void FCineCameraRigRailDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 31–53

```
33 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
34 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
36 Если (Objects.Num() != 1)
38   Завершает вызов без значения
41 Объявляет — ACineCameraRigRail* RigRailActor = Cast<ACineCameraRigRail>(Objects[0].Get());
42 Если (RigRailActor == nullptr)
44   Завершает вызов без значения
46 Записывает в RigRailActorPtr значение RigRailActor
48 Вызывает CustomizeRailControlCategory(DetailBuilder)
49 Вызывает CustomizeSplineVisualizationCategory(DetailBuilder)
50 Вызывает CustomizeAttachmentCategory(DetailBuilder)
51 Вызывает CustomizeDriveModeCategory(DetailBuilder)
52 Вызывает HideExtraCategories(DetailBuilder)
```

<a id="sym-226449"></a>

## FCineCameraRigRailDetails::CustomizeRailControlCategory

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 55 · function

```
void FCineCameraRigRailDetails::CustomizeRailControlCategory(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 55–115

```
57 Объявляет — TSharedRef<IPropertyHandle> AbsolutePositionPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, AbsolutePositionOnRail));
58 Объявляет — TSharedRef<IPropertyHandle> UseAbsolutePositionPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, bUseAbsolutePosition));
59 Объявляет — TSharedRef<IPropertyHandle> OrigPositionPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ACameraRig_Rail, CurrentPositionOnRail), ACameraRig_Rail::StaticClass());
60 Объявляет — TSharedRef<IPropertyHandle> LockOrientationPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ACameraRig_Rail, bLockOrientationToRail), ACameraRig_Rail::StaticClass());
62 Объявляет — const TAttribute<bool> EditCondition = TAttribute<bool>::Create([this, UseAbsolutePositionPropertyHandle]() { bool bCond = false; UseAbsolutePositionPropertyHandle->GetValue(bCond); return !bCond; });
69 Вызывает DetailBuilder.EditDefaultProperty(LockOrientationPropertyHandle)->Visibility(EVisibility::Hidden)
71 Объявляет — IDetailCategoryBuilder& RailControlsCategory = DetailBuilder.EditCategory("Rail Controls");
72 Объявляет — IDetailPropertyRow& UseAbsolutePositionRow = RailControlsCategory.AddProperty(UseAbsolutePositionPropertyHandle);
73 Объявляет — IDetailPropertyRow& AbsolutePositionRow = RailControlsCategory.AddProperty(AbsolutePositionPropertyHandle);
74 Вызывает RailControlsCategory.AddProperty(OrigPositionPropertyHandle) .EditCondition(EditCondition, nullptr)
77 Операция — UseAbsolutePositionRow.CustomWidget(false) .NameContent() [ UseAbsolutePositionPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(125.0f) [ SNew(SCheckBox) .IsChecked_Lambda([UseAbsolutePositionPropertyHandle]() -> ECheckBoxState { bool IsChecked; UseAbsolutePositionPropertyHandle.Get().GetValue(IsChecked); return IsChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged(this, &FCineCameraRigRailDetails::OnUseAbsolutePositionChanged, UseAbsolutePositionPropertyHandle) ]
95 Операция — AbsolutePositionRow.CustomWidget(false) .NameContent() [ AbsolutePositionPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(125.0f) [ SNew(SNumericEntryBox<float>) .ToolTipText(LOCTEXT("CurrentPostionToolTip", "Postion property using custom parameterization")) .AllowSpin(true) .MinSliderValue(this, &FCineCameraRigRailDetails::GetAbsolutePositionSliderMinValue) .MaxSliderValue(this, &FCineCameraRigRailDetails::GetAbsolutePositionSliderMaxValue) .Value(this, &FCineCameraRigRailDetails::GetAbsolutePosition) .OnValueChanged(this, &FCineCameraRigRailDetails::OnAbsolutePositionChanged) .OnValueCommitted(this, &FCineCameraRigRailDetails::OnAbsolutePositionCommitted) .OnBeginSliderMovement(this, &FCineCameraRigRailDetails::OnBeginAbsolutePositionSliderMovement) .OnEndSliderMovement(this, &FCineCameraRigRailDetails::OnEndAbsolutePositionSliderMovement) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
```

<a id="sym-226450"></a>

## FCineCameraRigRailDetails::CustomizeRailControlCategory::__anonfe5852650102

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 63 · function

```
FCineCameraRigRailDetails::CustomizeRailControlCategory::__anonfe5852650102()
```

Лямбда AST · строки 63–67

```
62 Захват лямбды — [this, UseAbsolutePositionPropertyHandle]
64 Объявляет — bool bCond = false;
65 Вызывает UseAbsolutePositionPropertyHandle->GetValue(bCond)
66 Возвращает !bCond
```

<a id="sym-226451"></a>

## FCineCameraRigRailDetails::CustomizeRailControlCategory::__anonfe5852650202

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 87 · function

```
ECheckBoxState FCineCameraRigRailDetails::CustomizeRailControlCategory::__anonfe5852650202()
```

Лямбда AST · строки 87–91

```
86 Захват лямбды — [UseAbsolutePositionPropertyHandle]
88 Объявляет — bool IsChecked;
89 Вызывает UseAbsolutePositionPropertyHandle.Get().GetValue(IsChecked)
90 Возвращает IsChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-226452"></a>

## FCineCameraRigRailDetails::CustomizeSplineVisualizationCategory

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 117 · function

```
void FCineCameraRigRailDetails::CustomizeSplineVisualizationCategory(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 117–128

```
119 Объявляет — IDetailCategoryBuilder& VisualizationCategory = DetailBuilder.EditCategory("SplineVisualization");
120 Объявляет — TSharedRef<IPropertyHandle> ShowRailPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ACameraRig_Rail, bShowRailVisualization), ACameraRig_Rail::StaticClass());
121 Объявляет — TSharedRef<IPropertyHandle> PreviewScalePropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ACameraRig_Rail, PreviewMeshScale), ACameraRig_Rail::StaticClass());
122 Объявляет — TSharedRef<IPropertyHandle> DisplaySpeedHeatmapPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, bDisplaySpeedHeatmap));
123 Объявляет — TSharedRef<IPropertyHandle> SampleCountPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, SpeedSampleCountPerSegment));
124 Вызывает VisualizationCategory.AddProperty(ShowRailPropertyHandle)
125 Вызывает VisualizationCategory.AddProperty(DisplaySpeedHeatmapPropertyHandle)
126 Вызывает VisualizationCategory.AddProperty(SampleCountPropertyHandle)
127 Вызывает VisualizationCategory.AddProperty(PreviewScalePropertyHandle)
```

<a id="sym-226453"></a>

## FCineCameraRigRailDetails::CustomizeAttachmentCategory

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 130 · function

```
void FCineCameraRigRailDetails::CustomizeAttachmentCategory(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 130–267

```
132 Объявляет — TSharedRef<IPropertyHandle> LockOrientationPropertyHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ACameraRig_Rail, bLockOrientationToRail), ACameraRig_Rail::StaticClass());
133 Объявляет — const TAttribute<bool> RotationEditCondition = TAttribute<bool>::Create([this, LockOrientationPropertyHandle]() { bool bCond = false; LockOrientationPropertyHandle->GetValue(bCond); return bCond; });
140 Объявляет — IDetailCategoryBuilder& AttachmentCategory = DetailBuilder.EditCategory("Attachment");
143 Объявляет — TArray<TSharedRef<IPropertyHandle>> LocationPropertyHandles;
144 Вызывает LocationPropertyHandles.Add(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, bAttachLocationX)))
145 Вызывает LocationPropertyHandles.Add(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, bAttachLocationY)))
146 Вызывает LocationPropertyHandles.Add(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, bAttachLocationZ)))
148 Объявляет — IDetailGroup& LocationGroup = AttachmentCategory.AddGroup(TEXT("Location"), LOCTEXT("LocationLabel", "Location"));
149 Операция — LocationGroup.HeaderRow() .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("LocationLabel", "Location")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FCineCameraRigRailDetails::IsAttachOptionChecked, LocationPropertyHandles) .OnCheckStateChanged(this, &FCineCameraRigRailDetails::OnAttachOptionChanged, LocationPropertyHandles) ]
163 Перебор — for (auto& PropertyHandle : LocationPropertyHandles)
165   Вызывает DetailBuilder.HideProperty(PropertyHandle)
166   Вызывает LocationGroup.AddPropertyRow(PropertyHandle)
171 Объявляет — TArray<TSharedRef<IPropertyHandle>> RotationPropertyHandles;
172 Вызывает RotationPropertyHandles.Add(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, bAttachRotationX)))
173 Вызывает RotationPropertyHandles.Add(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, bAttachRotationY)))
174 Вызывает RotationPropertyHandles.Add(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, bAttachRotationZ)))
176 Объявляет — IDetailGroup& RotationGroup = AttachmentCategory.AddGroup(TEXT("Rotation"), LOCTEXT("RotationLabel", "Rotation"));
177 Операция — RotationGroup.HeaderRow() .EditCondition(RotationEditCondition, nullptr) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("RotationLabel", "Rotation")) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText_Lambda([LockOrientationPropertyHandle]() { bool LockOrientation; LockOrientationPropertyHandle.Get().GetValue(LockOrientation); if (!LockOrientation) { return FText(LOCTEXT("RotationAttachmentDisabledToolTip", "Disabled because LockOrientationToRail is false")); } return LOCTEXT("RotationAttachmentToolTip", "Determines if camera mount inherits Rotation"); }) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FCineCameraRigRailDetails::IsAttachRotationOptionChecked, RotationPropertyHandles) .OnCheckStateChanged(this, &FCineCameraRigRailDetails::OnAttachOptionChanged, RotationPropertyHandles) ]
202 Перебор — for (auto& PropertyHandle : RotationPropertyHandles)
204   Вызывает DetailBuilder.HideProperty(PropertyHandle)
205   Объявляет — IDetailPropertyRow& RotationAxisRow = RotationGroup.AddPropertyRow(PropertyHandle);
206   Вызывает RotationAxisRow.EditCondition(RotationEditCondition, nullptr)
208   Операция — RotationAxisRow.CustomWidget(false) .NameContent() [ SNew(STextBlock) .Text(PropertyHandle->GetPropertyDisplayName()) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText_Lambda([PropertyHandle, LockOrientationPropertyHandle]() { bool LockOrientation; LockOrientationPropertyHandle.Get().GetValue(LockOrientation); if (!LockOrientation) { return FText(LOCTEXT("RotationAxisAttachmentToolTip", "Disabled because LockOrientationToRail is false")); } return PropertyHandle->GetToolTipText(); }) ] .ValueContent() .MinDesiredWidth(125.0f) [ SNew(SCheckBox) .IsChecked_Lambda([PropertyHandle, LockOrientationPropertyHandle]() -> ECheckBoxState { bool IsChecked; PropertyHandle.Get().GetValue(IsChecked); bool LockOrientation; LockOrientationPropertyHandle.Get().GetValue(LockOrientation); return IsChecked && LockOrientation ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged(this, &FCineCameraRigRailDetails::OnRotationAxisAttachmentChanged, PropertyHandle) ]
242 Объявляет — TArray<TSharedRef<IPropertyHandle>> CameraPropertyHandles;
243 Вызывает CameraPropertyHandles.Add(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, bInheritFocalLength)))
244 Вызывает CameraPropertyHandles.Add(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, bInheritAperture)))
245 Вызывает CameraPropertyHandles.Add(DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, bInheritFocusDistance)))
247 Объявляет — IDetailGroup& CameraGroup = AttachmentCategory.AddGroup(TEXT("Camera"), LOCTEXT("CameraLabel", "Camera"));
248 Операция — CameraGroup.HeaderRow() .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("CameraLabel", "Camera")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SCheckBox) .IsChecked(this, &FCineCameraRigRailDetails::IsAttachOptionChecked, CameraPropertyHandles) .OnCheckStateChanged(this, &FCineCameraRigRailDetails::OnAttachOptionChanged, CameraPropertyHandles) ]
262 Перебор — for (auto& PropertyHandle : CameraPropertyHandles)
264   Вызывает DetailBuilder.HideProperty(PropertyHandle)
265   Вызывает CameraGroup.AddPropertyRow(PropertyHandle)
```

<a id="sym-226454"></a>

## FCineCameraRigRailDetails::CustomizeAttachmentCategory::__anonfe5852650302

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 134 · function

```
FCineCameraRigRailDetails::CustomizeAttachmentCategory::__anonfe5852650302()
```

Лямбда AST · строки 134–138

```
133 Захват лямбды — [this, LockOrientationPropertyHandle]
135 Объявляет — bool bCond = false;
136 Вызывает LockOrientationPropertyHandle->GetValue(bCond)
137 Возвращает bCond
```

<a id="sym-226455"></a>

## FCineCameraRigRailDetails::CustomizeAttachmentCategory::__anonfe5852650402

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 185 · function

```
FCineCameraRigRailDetails::CustomizeAttachmentCategory::__anonfe5852650402()
```

Лямбда AST · строки 185–193

```
184 Захват лямбды — [LockOrientationPropertyHandle]
186 Объявляет — bool LockOrientation;
187 Вызывает LockOrientationPropertyHandle.Get().GetValue(LockOrientation)
188 Если (!LockOrientation)
190   Возвращает FText(LOCTEXT("RotationAttachmentDisabledToolTip", "Disabled because LockOrientationToRail is false"))
192 Возвращает LOCTEXT("RotationAttachmentToolTip", "Determines if camera mount inherits Rotation")
```

<a id="sym-226456"></a>

## FCineCameraRigRailDetails::CustomizeAttachmentCategory::__anonfe5852650502

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 215 · function

```
FCineCameraRigRailDetails::CustomizeAttachmentCategory::__anonfe5852650502()
```

Лямбда AST · строки 215–223

```
214 Захват лямбды — [PropertyHandle, LockOrientationPropertyHandle]
216 Объявляет — bool LockOrientation;
217 Вызывает LockOrientationPropertyHandle.Get().GetValue(LockOrientation)
218 Если (!LockOrientation)
220   Возвращает FText(LOCTEXT("RotationAxisAttachmentToolTip", "Disabled because LockOrientationToRail is false"))
222 Возвращает PropertyHandle->GetToolTipText()
```

<a id="sym-226457"></a>

## FCineCameraRigRailDetails::CustomizeAttachmentCategory::__anonfe5852650602

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 230 · function

```
ECheckBoxState FCineCameraRigRailDetails::CustomizeAttachmentCategory::__anonfe5852650602()
```

Лямбда AST · строки 230–236

```
229 Захват лямбды — [PropertyHandle, LockOrientationPropertyHandle]
231 Объявляет — bool IsChecked;
232 Вызывает PropertyHandle.Get().GetValue(IsChecked)
233 Объявляет — bool LockOrientation;
234 Вызывает LockOrientationPropertyHandle.Get().GetValue(LockOrientation)
235 Возвращает IsChecked && LockOrientation ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-226458"></a>

## FCineCameraRigRailDetails::CustomizeDriveModeCategory

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 269 · function

```
void FCineCameraRigRailDetails::CustomizeDriveModeCategory(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 269–292

```
271 Объявляет — IDetailCategoryBuilder& DriveModeCategory = DetailBuilder.EditCategory("DriveMode");
272 Записывает в DriveModeHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, DriveMode))
273 Объявляет — TSharedPtr<IPropertyHandle> DurationHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(USplineComponent, Duration), USplineComponent::StaticClass());
274 Объявляет — TSharedPtr<IPropertyHandle> SpeedHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, Speed));
275 Объявляет — TSharedPtr<IPropertyHandle> PlayHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, bPlay));
276 Объявляет — TSharedPtr<IPropertyHandle> LoopHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, bLoop));
277 Объявляет — TSharedPtr<IPropertyHandle> ReverseHandle = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, bReverse));
279 Вызывает DriveModeCategory.AddProperty(DriveModeHandle.ToSharedRef())
281 Вызывает DriveModeCategory.AddProperty(DurationHandle.ToSharedRef()) .EditCondition(TAttribute<bool>::Create([this]() { return GetDriveMode() == ECineCameraRigRailDriveMode::Duration; }), nullptr)
283 Вызывает DriveModeCategory.AddProperty(SpeedHandle.ToSharedRef()) .EditCondition(TAttribute<bool>::Create([this]() { return GetDriveMode() == ECineCameraRigRailDriveMode::Speed; }), nullptr)
285 Вызывает DriveModeCategory.AddProperty(PlayHandle.ToSharedRef()) .EditCondition(TAttribute<bool>::Create([this]() { return GetDriveMode() != ECineCameraRigRailDriveMode::Manual; }), nullptr)
287 Вызывает DriveModeCategory.AddProperty(LoopHandle.ToSharedRef()) .EditCondition(TAttribute<bool>::Create([this]() { return GetDriveMode() != ECineCameraRigRailDriveMode::Manual; }), nullptr)
289 Вызывает DriveModeCategory.AddProperty(ReverseHandle.ToSharedRef()) .EditCondition(TAttribute<bool>::Create([this]() { return GetDriveMode() != ECineCameraRigRailDriveMode::Manual; }), nullptr)
```

<a id="sym-226459"></a>

## FCineCameraRigRailDetails::CustomizeDriveModeCategory::__anonfe5852650702

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 282 · function

```
FCineCameraRigRailDetails::CustomizeDriveModeCategory::__anonfe5852650702()
```

Лямбда AST · строки 282–282

```
282 Захват лямбды — [this]
282 Возвращает GetDriveMode() == ECineCameraRigRailDriveMode::Duration
```

<a id="sym-226460"></a>

## FCineCameraRigRailDetails::CustomizeDriveModeCategory::__anonfe5852650802

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 284 · function

```
FCineCameraRigRailDetails::CustomizeDriveModeCategory::__anonfe5852650802()
```

Лямбда AST · строки 284–284

```
284 Захват лямбды — [this]
284 Возвращает GetDriveMode() == ECineCameraRigRailDriveMode::Speed
```

<a id="sym-226461"></a>

## FCineCameraRigRailDetails::CustomizeDriveModeCategory::__anonfe5852650902

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 286 · function

```
FCineCameraRigRailDetails::CustomizeDriveModeCategory::__anonfe5852650902()
```

Лямбда AST · строки 286–286

```
286 Захват лямбды — [this]
286 Возвращает GetDriveMode() != ECineCameraRigRailDriveMode::Manual
```

<a id="sym-226462"></a>

## FCineCameraRigRailDetails::CustomizeDriveModeCategory::__anonfe5852650a02

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 288 · function

```
FCineCameraRigRailDetails::CustomizeDriveModeCategory::__anonfe5852650a02()
```

Лямбда AST · строки 288–288

```
288 Захват лямбды — [this]
288 Возвращает GetDriveMode() != ECineCameraRigRailDriveMode::Manual
```

<a id="sym-226463"></a>

## FCineCameraRigRailDetails::CustomizeDriveModeCategory::__anonfe5852650b02

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 290 · function

```
FCineCameraRigRailDetails::CustomizeDriveModeCategory::__anonfe5852650b02()
```

Лямбда AST · строки 290–290

```
290 Захват лямбды — [this]
290 Возвращает GetDriveMode() != ECineCameraRigRailDriveMode::Manual
```

<a id="sym-226464"></a>

## FCineCameraRigRailDetails::HideExtraCategories

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 294 · function

```
void FCineCameraRigRailDetails::HideExtraCategories(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 294–308

```
296 Вызывает DetailBuilder.HideCategory("Editor")
297 Вызывает DetailBuilder.HideCategory("Selected Points")
298 Вызывает DetailBuilder.HideCategory("HLOD")
299 Вызывает DetailBuilder.HideCategory("PathTracing")
300 Вызывает DetailBuilder.HideCategory("Spline")
301 Вызывает DetailBuilder.HideCategory("Navigation")
302 Вызывает DetailBuilder.HideCategory("Tags")
303 Вызывает DetailBuilder.HideCategory("Cooking")
304 Вызывает DetailBuilder.HideCategory("LOD")
305 Вызывает DetailBuilder.HideCategory("TextureStreaming")
306 Вызывает DetailBuilder.HideCategory("RayTracing")
307 Вызывает DetailBuilder.HideCategory("AssetUserData")
```

<a id="sym-226465"></a>

## FCineCameraRigRailDetails::GetDriveMode

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 310 · function

```
ECineCameraRigRailDriveMode FCineCameraRigRailDetails::GetDriveMode() const
```

AST · строки 310–319

```
312 Если (!DriveModeHandle.IsValid())
314   Возвращает ECineCameraRigRailDriveMode::Manual
316 Объявляет — uint8 DriveModeValue;
317 Вызывает DriveModeHandle->GetValue(DriveModeValue)
318 Возвращает static_cast<ECineCameraRigRailDriveMode>(DriveModeValue)
```

<a id="sym-226466"></a>

## FCineCameraRigRailDetails::IsAttachOptionChecked

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 321 · function

```
ECheckBoxState FCineCameraRigRailDetails::IsAttachOptionChecked(TArray<TSharedRef<IPropertyHandle>> PropertyHandles) const
```

AST · строки 321–345

```
323 Объявляет — const bool bAllChecked = Algo::AllOf(PropertyHandles, [](const TSharedRef<IPropertyHandle>& PropertyHandle) { bool bValue; PropertyHandle->GetValue(bValue); return bValue; });
329 Объявляет — const bool bNoneChecked = Algo::NoneOf(PropertyHandles, [](const TSharedRef<IPropertyHandle>& PropertyHandle) { bool bValue; PropertyHandle->GetValue(bValue); return bValue; });
336 Если (bAllChecked)
338   Возвращает ECheckBoxState::Checked
340 Иначе
340   Если (bNoneChecked)
342     Возвращает ECheckBoxState::Unchecked
344 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-226467"></a>

## FCineCameraRigRailDetails::IsAttachOptionChecked::__anonfe5852650c02

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 324 · function

```
FCineCameraRigRailDetails::IsAttachOptionChecked::__anonfe5852650c02(const TSharedRef<IPropertyHandle>& PropertyHandle)
```

Лямбда AST · строки 324–328

```
323 Захват лямбды — []
325 Объявляет — bool bValue;
326 Вызывает PropertyHandle->GetValue(bValue)
327 Возвращает bValue
```

<a id="sym-226468"></a>

## FCineCameraRigRailDetails::IsAttachOptionChecked::__anonfe5852650d02

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 330 · function

```
FCineCameraRigRailDetails::IsAttachOptionChecked::__anonfe5852650d02(const TSharedRef<IPropertyHandle>& PropertyHandle)
```

Лямбда AST · строки 330–334

```
329 Захват лямбды — []
331 Объявляет — bool bValue;
332 Вызывает PropertyHandle->GetValue(bValue)
333 Возвращает bValue
```

<a id="sym-226469"></a>

## FCineCameraRigRailDetails::IsAttachRotationOptionChecked

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 347 · function

```
ECheckBoxState FCineCameraRigRailDetails::IsAttachRotationOptionChecked(TArray<TSharedRef<IPropertyHandle>> PropertyHandles) const
```

AST · строки 347–357

```
349 Если (ACineCameraRigRail* RigRailActor = RigRailActorPtr.Get())
351   Если (!RigRailActor->bLockOrientationToRail)
353     Возвращает ECheckBoxState::Unchecked
356 Возвращает IsAttachOptionChecked(PropertyHandles)
```

<a id="sym-226470"></a>

## FCineCameraRigRailDetails::OnAttachOptionChanged

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 359 · function

```
void FCineCameraRigRailDetails::OnAttachOptionChanged(ECheckBoxState NewState,TArray<TSharedRef<IPropertyHandle>> PropertyHandles)
```

AST · строки 359–371

```
361 Если (NewState == ECheckBoxState::Undetermined)
363   Завершает вызов без значения
366 Объявляет — const bool bValue = (NewState == ECheckBoxState::Checked) ? true : false;
367 Перебор — for (TSharedRef<IPropertyHandle>& PropertyHandle : PropertyHandles)
369   Вызывает PropertyHandle->SetValue(bValue)
```

<a id="sym-226471"></a>

## FCineCameraRigRailDetails::OnAbsolutePositionChanged

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 373 · function

```
void FCineCameraRigRailDetails::OnAbsolutePositionChanged(float NewValue)
```

AST · строки 373–386

```
375 Если (ACineCameraRigRail* RigRailActor = RigRailActorPtr.Get())
377   Записывает в RigRailActor->AbsolutePositionOnRail значение NewValue
378   Объявляет — static FProperty* AbsolutePositionProperty = FindFProperty<FProperty>(ACineCameraRigRail::StaticClass(), GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, AbsolutePositionOnRail));
379   Объявляет — FPropertyChangedEvent SetValueEvent(AbsolutePositionProperty);
380   Вызывает RigRailActor->PostEditChangeProperty(SetValueEvent)
381   Если (GEditor)
383     Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-226472"></a>

## FCineCameraRigRailDetails::OnUseAbsolutePositionChanged

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 388 · function

```
void FCineCameraRigRailDetails::OnUseAbsolutePositionChanged(ECheckBoxState NewState,TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 388–407

```
390 Если (NewState == ECheckBoxState::Undetermined)
392   Завершает вызов без значения
394 Объявляет — const bool bValue = (NewState == ECheckBoxState::Checked) ? true : false;
395 Если (PropertyHandle->IsValidHandle())
397   Вызывает PropertyHandle->SetValue(bValue)
400 Если (ACineCameraRigRail* RigRailActor = RigRailActorPtr.Get())
402   Если (UCineSplineComponent* SplineComp = RigRailActor->GetCineSplineComponent())
404     Записывает в SplineComp->bShouldVisualizeNormalizedPosition значение !bValue
```

<a id="sym-226473"></a>

## FCineCameraRigRailDetails::OnAbsolutePositionCommitted

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 409 · function

```
void FCineCameraRigRailDetails::OnAbsolutePositionCommitted(float NewValue,ETextCommit::Type CommitType)
```

AST · строки 409–425

```
411 Если (ACineCameraRigRail* RigRailActor = RigRailActorPtr.Get())
413   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetAbsolutePosition", "Set rig rail custom position"));
414   Вызывает RigRailActor->SetFlags(RF_Transactional)
415   Вызывает RigRailActor->Modify()
416   Записывает в RigRailActor->AbsolutePositionOnRail значение NewValue
417   Объявляет — static FProperty* AbsolutePositionProperty = FindFProperty<FProperty>(ACineCameraRigRail::StaticClass(), GET_MEMBER_NAME_CHECKED(ACineCameraRigRail, AbsolutePositionOnRail));
418   Объявляет — FPropertyChangedEvent SetValueEvent(AbsolutePositionProperty);
419   Вызывает RigRailActor->PostEditChangeProperty(SetValueEvent)
420   Если (GEditor)
422     Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-226474"></a>

## FCineCameraRigRailDetails::OnBeginAbsolutePositionSliderMovement

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 427 · function

```
void FCineCameraRigRailDetails::OnBeginAbsolutePositionSliderMovement()
```

AST · строки 427–442

```
429 Если (!bAbsolutePositionSliderStartedTransaction)
431   Если (GEditor)
433     Записывает в bAbsolutePositionSliderStartedTransaction значение true
434     Вызывает GEditor->BeginTransaction(LOCTEXT("AbsolutePositionSliderTransaction", "Set rig rail custom position via slider"))
435     Если (ACineCameraRigRail* RigRailActor = RigRailActorPtr.Get())
437       Вызывает RigRailActor->SetFlags(RF_Transactional)
438       Вызывает RigRailActor->Modify()
```

<a id="sym-226475"></a>

## FCineCameraRigRailDetails::OnEndAbsolutePositionSliderMovement

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 444 · function

```
void FCineCameraRigRailDetails::OnEndAbsolutePositionSliderMovement(float NewValue)
```

AST · строки 444–454

```
446 Если (bAbsolutePositionSliderStartedTransaction)
448   Если (GEditor)
450     Вызывает GEditor->EndTransaction()
451     Записывает в bAbsolutePositionSliderStartedTransaction значение false
```

<a id="sym-226476"></a>

## FCineCameraRigRailDetails::GetAbsolutePosition

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 456 · function

```
TOptional<float> FCineCameraRigRailDetails::GetAbsolutePosition() const
```

AST · строки 456–463

```
458 Если (ACineCameraRigRail* RigRailActor = RigRailActorPtr.Get())
460   Возвращает RigRailActor->AbsolutePositionOnRail
462 Возвращает 0.0f
```

<a id="sym-226477"></a>

## FCineCameraRigRailDetails::GetAbsolutePositionSliderMinValue

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 465 · function

```
TOptional<float> FCineCameraRigRailDetails::GetAbsolutePositionSliderMinValue() const
```

AST · строки 465–476

```
468 Объявляет — float MinValue = 1.0f;
469 Если (ACineCameraRigRail* RigRailActor = RigRailActorPtr.Get())
471   Объявляет — UCineSplineComponent* SplineComp = RigRailActor->GetCineSplineComponent();
472   Объявляет — const UCineSplineMetadata* MetaData = Cast<UCineSplineMetadata>(SplineComp->GetSplinePointsMetadata());
473   Записывает в MinValue значение MetaData->AbsolutePosition.Points[0].OutVal
475 Возвращает MinValue
```

<a id="sym-226478"></a>

## FCineCameraRigRailDetails::GetAbsolutePositionSliderMaxValue

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 478 · function

```
TOptional<float> FCineCameraRigRailDetails::GetAbsolutePositionSliderMaxValue() const
```

AST · строки 478–490

```
481 Объявляет — float MaxValue = 5.0f;
482 Если (ACineCameraRigRail* RigRailActor = RigRailActorPtr.Get())
484   Объявляет — UCineSplineComponent* SplineComp = RigRailActor->GetCineSplineComponent();
485   Объявляет — const UCineSplineMetadata* MetaData = Cast<UCineSplineMetadata>(SplineComp->GetSplinePointsMetadata());
486   Объявляет — int32 NumPoints = MetaData->AbsolutePosition.Points.Num();
487   Записывает в MaxValue значение MetaData->AbsolutePosition.Points[NumPoints - 1].OutVal
489 Возвращает MaxValue
```

<a id="sym-226479"></a>

## FCineCameraRigRailDetails::OnRotationAxisAttachmentChanged

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.cpp, строка 492 · function

```
void FCineCameraRigRailDetails::OnRotationAxisAttachmentChanged(ECheckBoxState NewState,TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 492–503

```
494 Если (NewState == ECheckBoxState::Undetermined)
496   Завершает вызов без значения
498 Объявляет — const bool bValue = (NewState == ECheckBoxState::Checked) ? true : false;
499 Если (PropertyHandle->IsValidHandle())
501   Вызывает PropertyHandle->SetValue(bValue)
```

<a id="sym-226480"></a>

## FCineCameraRigRailDetails::MakeInstance

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.h, строка 21 · function

```
TSharedRef<IDetailCustomization> FCineCameraRigRailDetails::MakeInstance()
```

AST · строки 21–24

```
23 Возвращает MakeShared<FCineCameraRigRailDetails>()
```

<a id="sym-226481"></a>

## FCineCameraRigRailDetails::CustomizeDetails

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.h, строка 26 · prototype

```
void FCineCameraRigRailDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0227.md#sym-226448)

<a id="sym-226482"></a>

## FCineCameraRigRailDetails::GetAbsolutePosition

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.h, строка 33 · prototype

```
TOptional<float> FCineCameraRigRailDetails::GetAbsolutePosition() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226476)

<a id="sym-226483"></a>

## FCineCameraRigRailDetails::GetAbsolutePositionSliderMinValue

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.h, строка 35 · prototype

```
TOptional<float> FCineCameraRigRailDetails::GetAbsolutePositionSliderMinValue() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226477)

<a id="sym-226484"></a>

## FCineCameraRigRailDetails::GetAbsolutePositionSliderMaxValue

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.h, строка 36 · prototype

```
TOptional<float> FCineCameraRigRailDetails::GetAbsolutePositionSliderMaxValue() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226478)

<a id="sym-226485"></a>

## FCineCameraRigRailDetails::OnBeginAbsolutePositionSliderMovement

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.h, строка 37 · prototype

```
void FCineCameraRigRailDetails::OnBeginAbsolutePositionSliderMovement()
```

[Разбор связанной реализации](symbols-0227.md#sym-226474)

<a id="sym-226486"></a>

## FCineCameraRigRailDetails::OnEndAbsolutePositionSliderMovement

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.h, строка 38 · prototype

```
void FCineCameraRigRailDetails::OnEndAbsolutePositionSliderMovement(float NewValue)
```

[Разбор связанной реализации](symbols-0227.md#sym-226475)

<a id="sym-226487"></a>

## FCineCameraRigRailDetails::OnAbsolutePositionCommitted

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.h, строка 39 · prototype

```
void FCineCameraRigRailDetails::OnAbsolutePositionCommitted(float NewValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0227.md#sym-226473)

<a id="sym-226488"></a>

## FCineCameraRigRailDetails::OnAbsolutePositionChanged

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.h, строка 40 · prototype

```
void FCineCameraRigRailDetails::OnAbsolutePositionChanged(float NewValue)
```

[Разбор связанной реализации](symbols-0227.md#sym-226471)

<a id="sym-226489"></a>

## FCineCameraRigRailDetails::IsAttachOptionChecked

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.h, строка 44 · prototype

```
ECheckBoxState FCineCameraRigRailDetails::IsAttachOptionChecked(TArray<TSharedRef<IPropertyHandle>> PropertyHandles) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226466)

<a id="sym-226490"></a>

## FCineCameraRigRailDetails::OnAttachOptionChanged

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.h, строка 45 · prototype

```
void FCineCameraRigRailDetails::OnAttachOptionChanged(ECheckBoxState NewState,TArray<TSharedRef<IPropertyHandle>> PropertyHandles)
```

[Разбор связанной реализации](symbols-0227.md#sym-226470)

<a id="sym-226491"></a>

## FCineCameraRigRailDetails::GetDriveMode

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.h, строка 48 · prototype

```
ECineCameraRigRailDriveMode FCineCameraRigRailDetails::GetDriveMode() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226465)

<a id="sym-226492"></a>

## FCineCameraRigRailDetails::OnUseAbsolutePositionChanged

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.h, строка 50 · prototype

```
void FCineCameraRigRailDetails::OnUseAbsolutePositionChanged(ECheckBoxState NewState,TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0227.md#sym-226472)

<a id="sym-226493"></a>

## FCineCameraRigRailDetails::CustomizeRailControlCategory

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.h, строка 52 · prototype

```
void FCineCameraRigRailDetails::CustomizeRailControlCategory(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0227.md#sym-226449)

<a id="sym-226494"></a>

## FCineCameraRigRailDetails::CustomizeSplineVisualizationCategory

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.h, строка 53 · prototype

```
void FCineCameraRigRailDetails::CustomizeSplineVisualizationCategory(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0227.md#sym-226452)

<a id="sym-226495"></a>

## FCineCameraRigRailDetails::CustomizeAttachmentCategory

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.h, строка 54 · prototype

```
void FCineCameraRigRailDetails::CustomizeAttachmentCategory(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0227.md#sym-226453)

<a id="sym-226496"></a>

## FCineCameraRigRailDetails::CustomizeDriveModeCategory

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.h, строка 55 · prototype

```
void FCineCameraRigRailDetails::CustomizeDriveModeCategory(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0227.md#sym-226458)

<a id="sym-226497"></a>

## FCineCameraRigRailDetails::HideExtraCategories

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.h, строка 56 · prototype

```
void FCineCameraRigRailDetails::HideExtraCategories(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0227.md#sym-226464)

<a id="sym-226498"></a>

## FCineCameraRigRailDetails::IsAttachRotationOptionChecked

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.h, строка 58 · prototype

```
ECheckBoxState FCineCameraRigRailDetails::IsAttachRotationOptionChecked(TArray<TSharedRef<IPropertyHandle>> PropertyHandles) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226469)

<a id="sym-226499"></a>

## FCineCameraRigRailDetails::OnRotationAxisAttachmentChanged

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigRailDetails.h, строка 59 · prototype

```
void FCineCameraRigRailDetails::OnRotationAxisAttachmentChanged(ECheckBoxState NewState,TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0227.md#sym-226479)

<a id="sym-226500"></a>

## FCineCameraRigsEditorModule::StartupModule

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigsEditor.cpp, строка 22 · function

```
void FCineCameraRigsEditorModule::StartupModule()
```

AST · строки 22–34

```
24 Записывает в CineSplineComponentName значение UCineSplineComponent::StaticClass()->GetFName()
26 Если (GUnrealEd)
28   Объявляет — TSharedPtr<FCineSplineComponentVisualizer> Visualizer = MakeShared<FCineSplineComponentVisualizer>();
29   Вызывает GUnrealEd->RegisterComponentVisualizer(CineSplineComponentName, Visualizer)
30   Вызывает Visualizer->OnRegister()
31   Вызывает RegisterCustomizations()
32   Вызывает RegisterPlacementModeItems()
```

<a id="sym-226501"></a>

## FCineCameraRigsEditorModule::ShutdownModule

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigsEditor.cpp, строка 36 · function

```
void FCineCameraRigsEditorModule::ShutdownModule()
```

AST · строки 36–46

```
38 Если (GUnrealEd)
40   Вызывает GUnrealEd->UnregisterComponentVisualizer(CineSplineComponentName)
41   Если (UObjectInitialized() && !IsEngineExitRequested())
43     Вызывает UnregisterCustomizations()
```

<a id="sym-226502"></a>

## FCineCameraRigsEditorModule::RegisterCustomizations

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigsEditor.cpp, строка 52 · function

```
void FCineCameraRigsEditorModule::RegisterCustomizations()
```

AST · строки 52–56

```
54 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
55 Вызывает PropertyModule.RegisterCustomClassLayout(ACineCameraRigRail::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FCineCameraRigRailDetails::MakeInstance))
```

<a id="sym-226503"></a>

## FCineCameraRigsEditorModule::UnregisterCustomizations

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigsEditor.cpp, строка 57 · function

```
void FCineCameraRigsEditorModule::UnregisterCustomizations()
```

AST · строки 57–61

```
59 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
60 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(ACineCameraRigRail::StaticClass()->GetFName())
```

<a id="sym-226504"></a>

## FCineCameraRigsEditorModule::RegisterPlacementModeItems

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigsEditor.cpp, строка 62 · function

```
void FCineCameraRigsEditorModule::RegisterPlacementModeItems()
```

AST · строки 62–70

```
64 Если (const FPlacementCategoryInfo* Info = GetCinematicPlacementCategoryInfo())
66   Вызывает IPlacementModeModule::Get().RegisterPlaceableItem(Info->UniqueHandle, MakeShared<FPlaceableItem>( *ACineCameraRigRail::StaticClass(), FAssetData(ACineCameraRigRail::StaticClass())))
```

<a id="sym-226505"></a>

## FCineCameraRigsEditorModule::GetCinematicPlacementCategoryInfo

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineCameraRigsEditor.cpp, строка 72 · function

```
const FPlacementCategoryInfo * FCineCameraRigsEditorModule::GetCinematicPlacementCategoryInfo() const
```

AST · строки 72–92

```
74 Объявляет — IPlacementModeModule& PlacmentModeModule = IPlacementModeModule::Get();
76 Если (const FPlacementCategoryInfo* RegisteredInfo = PlacmentModeModule.GetRegisteredPlacementCategory("Cinematic"))
78   Возвращает RegisteredInfo
81 Объявляет — FPlacementCategoryInfo Info( LOCTEXT("CinematicCategoryName", "Cinematic"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "PlacementBrowser.Icons.Cinematics"), "Cinematic", TEXT("PMCinematic"), 25 );
88 Записывает в Info.ShortDisplayName значение LOCTEXT("CinematicShortCategoryName", "Cine")
90 Вызывает PlacmentModeModule.RegisterPlacementCategory(Info)
91 Возвращает PlacmentModeModule.GetRegisteredPlacementCategory("Cinematic")
```

<a id="sym-226506"></a>

## FCineSplineComponentVisualizerCommands::FCineSplineComponentVisualizerCommands

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.cpp, строка 21 · function

```
FCineSplineComponentVisualizerCommands::FCineSplineComponentVisualizerCommands()
```

AST · строки 21–28

```
21 Инициализирует — : TCommands< FCineSplineComponentVisualizerCommands> ( "CineSplineComponentVisualizer", LOCTEXT("CineSplineComponentVisualizer", "CineSpline Component Visualizer"), NAME_None, FAppStyle::GetAppStyleSetName() )
28 Пустое тело функции.
```

<a id="sym-226507"></a>

## FCineSplineComponentVisualizerCommands::RegisterCommands

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.cpp, строка 30 · function

```
void FCineSplineComponentVisualizerCommands::RegisterCommands()
```

AST · строки 30–40

```
32 Вызывает UI_COMMAND(VisualizeNormalizedPosition, "Show Normalized Position Value", "Whether the visualization should show normalized position or absolute position.", EUserInterfaceActionType::ToggleButton, FInputChord())
33 Вызывает UI_COMMAND(VisualizeSplineLength, "Show Spline Length", "Whether the visualization should show spline length.", EUserInterfaceActionType::ToggleButton, FInputChord())
34 Вызывает UI_COMMAND(VisualizePointRotation, "Show Point Rotation", "Whether the visualization should show point rotation arrows.", EUserInterfaceActionType::ToggleButton, FInputChord())
35 Вызывает UI_COMMAND(ManipulatePointRotation, "Manipulate Point Rotation", "Use rotation manipulator to edit PointRotation metadata.", EUserInterfaceActionType::ToggleButton, FInputChord())
36 Вызывает UI_COMMAND(SetMetadataToLinear, "Linear", "Set spline point to Linear type", EUserInterfaceActionType::RadioButton, FInputChord())
37 Вызывает UI_COMMAND(SetMetadataToCurve, "Curve", "Set spline point to Curve type", EUserInterfaceActionType::RadioButton, FInputChord())
38 Вызывает UI_COMMAND(SetMetadataToConstant, "Constant", "Set spline point to Constant type", EUserInterfaceActionType::RadioButton, FInputChord())
39 Вызывает UI_COMMAND(SetMetadataToCurveClamped, "CurveClamped", "Set spline point to CurveClamped type", EUserInterfaceActionType::RadioButton, FInputChord())
```

<a id="sym-226508"></a>

## FCineSplineComponentVisualizer::FCineSplineComponentVisualizer

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.cpp, строка 54 · function

```
FCineSplineComponentVisualizer::FCineSplineComponentVisualizer()
```

AST · строки 54–59

```
55 Инициализирует — : FSplineComponentVisualizer()
57 Вызывает FCineSplineComponentVisualizerCommands::Register()
58 Записывает в CineSplineComponentVisualizerActions значение MakeShareable(new FUICommandList)
```

<a id="sym-226509"></a>

## FCineSplineComponentVisualizer::OnRegister

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.cpp, строка 61 · function

```
void FCineSplineComponentVisualizer::OnRegister()
```

AST · строки 61–119

```
63 Вызывает FSplineComponentVisualizer::OnRegister()
65 Объявляет — const auto& Commands = FCineSplineComponentVisualizerCommands::Get();
67 Вызывает SplineComponentVisualizerActions->MapAction( Commands.VisualizeNormalizedPosition, FExecuteAction::CreateSP(this, &FCineSplineComponentVisualizer::OnSetVisualizeNormalizedPosition), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCineSplineComponentVisualizer::IsVisualizeNormalizedPosition) )
74 Вызывает SplineComponentVisualizerActions->MapAction( Commands.VisualizeSplineLength, FExecuteAction::CreateSP(this, &FCineSplineComponentVisualizer::OnSetVisualizeSplineLength), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCineSplineComponentVisualizer::IsVisualizeSplineLength) )
81 Вызывает SplineComponentVisualizerActions->MapAction( Commands.VisualizePointRotation, FExecuteAction::CreateSP(this, &FCineSplineComponentVisualizer::OnSetVisualizePointRotation), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCineSplineComponentVisualizer::IsVisualizePointRotation) )
88 Вызывает SplineComponentVisualizerActions->MapAction( Commands.ManipulatePointRotation, FExecuteAction::CreateSP(this, &FCineSplineComponentVisualizer::OnSetManipulatePointRotation), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCineSplineComponentVisualizer::IsManipulatePointRotation) )
95 Вызывает SplineComponentVisualizerActions->MapAction( Commands.SetMetadataToLinear, FExecuteAction::CreateSP(this, &FCineSplineComponentVisualizer::OnSetMetadataTangent, ECineSplineMetadataTangentType::Linear), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCineSplineComponentVisualizer::IsMetadataTangent, ECineSplineMetadataTangentType::Linear) )
101 Вызывает SplineComponentVisualizerActions->MapAction( Commands.SetMetadataToCurve, FExecuteAction::CreateSP(this, &FCineSplineComponentVisualizer::OnSetMetadataTangent, ECineSplineMetadataTangentType::Curve), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCineSplineComponentVisualizer::IsMetadataTangent, ECineSplineMetadataTangentType::Curve) )
107 Вызывает SplineComponentVisualizerActions->MapAction( Commands.SetMetadataToConstant, FExecuteAction::CreateSP(this, &FCineSplineComponentVisualizer::OnSetMetadataTangent, ECineSplineMetadataTangentType::Constant), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCineSplineComponentVisualizer::IsMetadataTangent, ECineSplineMetadataTangentType::Constant) )
113 Вызывает SplineComponentVisualizerActions->MapAction( Commands.SetMetadataToCurveClamped, FExecuteAction::CreateSP(this, &FCineSplineComponentVisualizer::OnSetMetadataTangent, ECineSplineMetadataTangentType::CurveClamped), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FCineSplineComponentVisualizer::IsMetadataTangent, ECineSplineMetadataTangentType::CurveClamped) )
```

<a id="sym-226510"></a>

## FCineSplineComponentVisualizer::~FCineSplineComponentVisualizer

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.cpp, строка 121 · function

```
FCineSplineComponentVisualizer::~FCineSplineComponentVisualizer()
```

Передаёт управление FCineSplineComponentVisualizerCommands::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает FCineSplineComponentVisualizerCommands::Unregister()
```

<a id="sym-226511"></a>

## FCineSplineComponentVisualizer::DrawVisualizationHUD

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.cpp, строка 126 · function

```
void FCineSplineComponentVisualizer::DrawVisualizationHUD(const UActorComponent * Component,const FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

AST · строки 126–177

```
128 Вызывает FSplineComponentVisualizer::DrawVisualizationHUD(Component, Viewport, View, Canvas)
129 Если (Canvas == nullptr || View == nullptr)
131   Завершает вызов без значения
134 Объявляет — const FIntRect CanvasRect = Canvas->GetViewRect();
135 Объявляет — const float HalfX = CanvasRect.Width() / 2.f;
136 Объявляет — const float HalfY = CanvasRect.Height() / 2.f;
137 Объявляет — const float TextPositionOffset = 12.0f;
139 Если (const UCineSplineComponent* SplineComp = Cast<const UCineSplineComponent>(Component))
141   Если (UCineSplineMetadata* Metadata = SplineComp->CineSplineMetadata)
143     Объявляет — const int32 NumOfPoints = SplineComp->GetNumberOfSplinePoints();
144     Цикл — for (int32 i = 0; i < NumOfPoints; ++i)
146       Объявляет — FVector Location = SplineComp->GetLocationAtSplinePoint(i, ESplineCoordinateSpace::World);
147       Объявляет — FPlane Plane(0, 0, 0, 0);
148       Записывает в Plane значение View->Project(Location)
149       Если (Plane.Z < 0.0)
151         Переходит к следующей итерации — continue;
153       Объявляет — const FVector Position(Plane);
154       Объявляет — const float DrawPositionX = FMath::FloorToFloat(HalfX + Position.X * HalfX);
155       Объявляет — const float DrawPositionY = FMath::FloorToFloat(HalfY + -1.f * Position.Y * HalfY);
157       Объявляет — FNumberFormattingOptions FmtOptions;
158       Вызывает FmtOptions.SetMaximumFractionalDigits(4)
159       Вызывает FmtOptions.SetMinimumFractionalDigits(1)
162       Объявляет — const bool bShowNormalizedPosition = SplineComp->bShouldVisualizeNormalizedPosition;
163       Объявляет — const float Value = bShowNormalizedPosition ? UKismetMathLibrary::SafeDivide(SplineComp->GetDistanceAlongSplineAtSplinePoint(i), SplineComp->GetSplineLength()) : Metadata->AbsolutePosition.Points[i].OutVal;
164       Объявляет — const FLinearColor Color = bShowNormalizedPosition ? FLinearColor(0, 1, 1, 1) : FMath::IsNearlyEqual(FMath::Frac(Metadata->AbsolutePosition.Points[i].OutVal), 0.0f) ? FLinearColor(1, 1, 0, 1) : FLinearColor(0, 1, 1, 1);
165       Объявляет — const FText Text = FText::AsNumber(Value , &FmtOptions);
166       Вызывает Canvas->DrawShadowedString(DrawPositionX, DrawPositionY, *Text.ToString(), GEngine->GetLargeFont(), Color, FLinearColor::Black)
168       Если (SplineComp->bShouldVisualizeSplineLength)
170         Объявляет — const float Distance = SplineComp->GetDistanceAlongSplineAtSplinePoint(i);
171         Объявляет — const FText DistanceText = FText::AsNumber(Distance, &FmtOptions);
172         Вызывает Canvas->DrawShadowedString(DrawPositionX, (DrawPositionY+TextPositionOffset), *DistanceText.ToString(), GEngine->GetLargeFont(), FLinearColor::White, FLinearColor::Black)
```

<a id="sym-226512"></a>

## FCineSplineComponentVisualizer::DrawVisualization

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.cpp, строка 180 · function

```
void FCineSplineComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

AST · строки 180–210

```
186 Вызывает FSplineComponentVisualizer::DrawVisualization(Component, View, PDI)
188 Объявляет — const UCineSplineComponent* CineSplineComponent = Cast<const UCineSplineComponent>(Component);
190 Если (CineSplineComponent && CineSplineComponent->bShouldVisualizePointRotation)
192   Объявляет — const int32 NumSplinePoints = CineSplineComponent->GetNumberOfSplinePoints();
193   Объявляет — const float ArrowLength = 100.0f;
194   Объявляет — const float ArrowSize = 5.0f;
195   Объявляет — const FColor ArrowColor = FColor::Cyan;
197   Цикл — for (int32 PointIdx = 0; PointIdx < NumSplinePoints; PointIdx++)
199     Объявляет — const FVector Location = CineSplineComponent->GetLocationAtSplinePoint(PointIdx, ESplineCoordinateSpace::World);
200     Объявляет — const FQuat Rotation = CineSplineComponent->GetPointRotationAtSplinePoint(PointIdx);
202     Объявляет — const FVector ArrowDirection = Rotation.RotateVector(FVector::ForwardVector);
203     Объявляет — const FVector ArrowEndLocation = Location + ArrowDirection * ArrowLength;
204     Объявляет — const FTransform Transform = FTransform(Rotation, Location);
206     Вызывает PDI->DrawLine(Location, ArrowEndLocation, ArrowColor, SDPG_World, 1.0f, 0.0f, true)
207     Вызывает DrawDirectionalArrow(PDI, Transform.ToMatrixNoScale(), ArrowColor, ArrowLength, ArrowSize, SDPG_World)
```

<a id="sym-226513"></a>

## FCineSplineComponentVisualizer::GenerateContextMenuSections

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.cpp, строка 212 · function

```
void FCineSplineComponentVisualizer::GenerateContextMenuSections(FMenuBuilder & InMenuBuilder) const
```

AST · строки 212–231

```
214 Вызывает FSplineComponentVisualizer::GenerateContextMenuSections(InMenuBuilder)
215 Если (GetEditedSplineComponent() != nullptr)
217   Вызывает InMenuBuilder.BeginSection("CineSpline", LOCTEXT("CineSpline", "CineSpline"))
219   Вызывает InMenuBuilder.AddMenuEntry(FCineSplineComponentVisualizerCommands::Get().VisualizeNormalizedPosition)
220   Вызывает InMenuBuilder.AddMenuEntry(FCineSplineComponentVisualizerCommands::Get().VisualizeSplineLength)
221   Вызывает InMenuBuilder.AddMenuEntry(FCineSplineComponentVisualizerCommands::Get().VisualizePointRotation)
222   Вызывает InMenuBuilder.AddMenuEntry(FCineSplineComponentVisualizerCommands::Get().ManipulatePointRotation)
223   Вызывает InMenuBuilder.AddSubMenu( LOCTEXT("CineSplineMetadataTangentType", "Metadata Tangent Type"), LOCTEXT("CineSplineMetadataTangentTypeTooltip", "Define the type of the metadata tangent"), FNewMenuDelegate::CreateSP(this, &FCineSplineComponentVisualizer::GenerateMetadataTangentTypeSubMenu) )
229   Вызывает InMenuBuilder.EndSection()
```

<a id="sym-226514"></a>

## FCineSplineComponentVisualizer::HandleInputDelta

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.cpp, строка 233 · function

```
bool FCineSplineComponentVisualizer::HandleInputDelta(FEditorViewportClient * ViewportClient,FViewport * Viewport,FVector & DeltaTranslate,FRotator & DeltaRotate,FVector & DeltaScale)
```

AST · строки 233–243

```
235 Если (!DeltaRotate.IsZero() && bManipulatePointRotation)
237   Возвращает TransformPointRotation(DeltaRotate)
239 Иначе
241   Возвращает FSplineComponentVisualizer::HandleInputDelta(ViewportClient, Viewport, DeltaTranslate, DeltaRotate, DeltaScale)
```

<a id="sym-226515"></a>

## FCineSplineComponentVisualizer::TransformPointRotation

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.cpp, строка 245 · function

```
bool FCineSplineComponentVisualizer::TransformPointRotation(const FRotator & DeltaRotate)
```

AST · строки 245–273

```
247 Если (UCineSplineComponent* SplineComp = Cast<UCineSplineComponent>(GetEditedSplineComponent()))
249   Вызывает check(SelectionState)
251   Объявляет — const int32 NumPoints = SplineComp->GetNumberOfSplinePoints();
252   Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
253   Объявляет — int32 LastKeyIndexSelected = SelectionState->GetVerifiedLastKeyIndexSelected(NumPoints);
255   Вызывает check(SelectedKeys.Num() > 0)
256   Вызывает check(SelectedKeys.Contains(LastKeyIndexSelected))
258   Вызывает SplineComp->Modify()
260   Перебор — for (int32 SelectedKeyIndex : SelectedKeys)
262     Вызывает check(SelectedKeyIndex >= 0)
263     Вызывает check(SelectedKeyIndex < NumPoints)
265     Объявляет — const FQuat Rotation = SplineComp->GetPointRotationAtSplinePoint(SelectedKeyIndex);
266     Вызывает SplineComp->SetPointRotationAtSplinePoint(SelectedKeyIndex, DeltaRotate.Quaternion() * Rotation)
269   Возвращает true
272 Возвращает false
```

<a id="sym-226516"></a>

## FCineSplineComponentVisualizer::GetCustomInputCoordinateSystem

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.cpp, строка 275 · function

```
bool FCineSplineComponentVisualizer::GetCustomInputCoordinateSystem(const FEditorViewportClient * ViewportClient,FMatrix & OutMatrix) const
```

AST · строки 275–283

```
277 Если (bManipulatePointRotation && (ViewportClient->GetWidgetCoordSystemSpace() == COORD_Local || ViewportClient->GetWidgetMode() == UE::Widget::WM_Rotate))
279   Записывает в OutMatrix значение FRotationMatrix(FRotator())
280   Возвращает true
282 Возвращает FSplineComponentVisualizer::GetCustomInputCoordinateSystem(ViewportClient, OutMatrix)
```

<a id="sym-226517"></a>

## FCineSplineComponentVisualizer::OnSetVisualizeNormalizedPosition

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.cpp, строка 285 · function

```
void FCineSplineComponentVisualizer::OnSetVisualizeNormalizedPosition()
```

AST · строки 285–292

```
287 Если (UCineSplineComponent* SplineComp = Cast<UCineSplineComponent>(GetEditedSplineComponent()))
289   Записывает в SplineComp->bShouldVisualizeNormalizedPosition значение !SplineComp->bShouldVisualizeNormalizedPosition
290   Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-226518"></a>

## FCineSplineComponentVisualizer::IsVisualizeNormalizedPosition

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.cpp, строка 294 · function

```
bool FCineSplineComponentVisualizer::IsVisualizeNormalizedPosition() const
```

AST · строки 294–301

```
296 Если (UCineSplineComponent* SplineComp = Cast<UCineSplineComponent>(GetEditedSplineComponent()))
298   Возвращает SplineComp->bShouldVisualizeNormalizedPosition
300 Возвращает false
```

<a id="sym-226519"></a>

## FCineSplineComponentVisualizer::OnSetVisualizeSplineLength

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.cpp, строка 303 · function

```
void FCineSplineComponentVisualizer::OnSetVisualizeSplineLength()
```

AST · строки 303–310

```
305 Если (UCineSplineComponent* SplineComp = Cast<UCineSplineComponent>(GetEditedSplineComponent()))
307   Записывает в SplineComp->bShouldVisualizeSplineLength значение !SplineComp->bShouldVisualizeSplineLength
308   Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-226520"></a>

## FCineSplineComponentVisualizer::IsVisualizeSplineLength

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.cpp, строка 312 · function

```
bool FCineSplineComponentVisualizer::IsVisualizeSplineLength() const
```

AST · строки 312–319

```
314 Если (UCineSplineComponent* SplineComp = Cast<UCineSplineComponent>(GetEditedSplineComponent()))
316   Возвращает SplineComp->bShouldVisualizeSplineLength
318 Возвращает false
```

<a id="sym-226521"></a>

## FCineSplineComponentVisualizer::OnSetVisualizePointRotation

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.cpp, строка 321 · function

```
void FCineSplineComponentVisualizer::OnSetVisualizePointRotation()
```

AST · строки 321–328

```
323 Если (UCineSplineComponent* SplineComp = Cast<UCineSplineComponent>(GetEditedSplineComponent()))
325   Записывает в SplineComp->bShouldVisualizePointRotation значение !SplineComp->bShouldVisualizePointRotation
326   Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-226522"></a>

## FCineSplineComponentVisualizer::IsVisualizePointRotation

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.cpp, строка 330 · function

```
bool FCineSplineComponentVisualizer::IsVisualizePointRotation() const
```

AST · строки 330–337

```
332 Если (UCineSplineComponent* SplineComp = Cast<UCineSplineComponent>(GetEditedSplineComponent()))
334   Возвращает SplineComp->bShouldVisualizePointRotation
336 Возвращает false
```

<a id="sym-226523"></a>

## FCineSplineComponentVisualizer::OnSetManipulatePointRotation

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.cpp, строка 339 · function

```
void FCineSplineComponentVisualizer::OnSetManipulatePointRotation()
```

AST · строки 339–342

```
341 Записывает в bManipulatePointRotation значение !bManipulatePointRotation
```

<a id="sym-226524"></a>

## FCineSplineComponentVisualizer::IsManipulatePointRotation

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.cpp, строка 344 · function

```
bool FCineSplineComponentVisualizer::IsManipulatePointRotation() const
```

AST · строки 344–347

```
346 Возвращает bManipulatePointRotation
```

<a id="sym-226525"></a>

## FCineSplineComponentVisualizer::GenerateMetadataTangentTypeSubMenu

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.cpp, строка 349 · function

```
void FCineSplineComponentVisualizer::GenerateMetadataTangentTypeSubMenu(FMenuBuilder & MenuBuilder) const
```

AST · строки 349–358

```
351 Если (const UCineSplineComponent* SplineComp = Cast<UCineSplineComponent>(GetEditedSplineComponent()))
353   Вызывает MenuBuilder.AddMenuEntry(FCineSplineComponentVisualizerCommands::Get().SetMetadataToLinear)
354   Вызывает MenuBuilder.AddMenuEntry(FCineSplineComponentVisualizerCommands::Get().SetMetadataToCurve)
355   Вызывает MenuBuilder.AddMenuEntry(FCineSplineComponentVisualizerCommands::Get().SetMetadataToConstant)
356   Вызывает MenuBuilder.AddMenuEntry(FCineSplineComponentVisualizerCommands::Get().SetMetadataToCurveClamped)
```

<a id="sym-226526"></a>

## FCineSplineComponentVisualizer::OnSetMetadataTangent

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.cpp, строка 360 · function

```
void FCineSplineComponentVisualizer::OnSetMetadataTangent(ECineSplineMetadataTangentType TangentType)
```

AST · строки 360–374

```
362 Если (UCineSplineComponent* SplineComp = Cast<UCineSplineComponent>(GetEditedSplineComponent()))
364   Вызывает check(SelectionState)
365   Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
366   Перебор — for (int32 SelectedKeyIndex : SelectedKeys)
368     Вызывает check(SelectedKeyIndex >= 0)
369     Вызывает check(SelectedKeyIndex < SplineComp->GetNumberOfSplinePoints())
370     Вызывает SplineComp->CineSplineMetadata->SetTangentType(SelectedKeyIndex, TangentType)
372   Вызывает SplineComp->CineSplineMetadata->AutoSetTangents()
```

<a id="sym-226527"></a>

## FCineSplineComponentVisualizer::IsMetadataTangent

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.cpp, строка 376 · function

```
bool FCineSplineComponentVisualizer::IsMetadataTangent(ECineSplineMetadataTangentType TangentType)
```

AST · строки 376–402

```
378 Если (IsKeySelectionValid())
380   Объявляет — UCineSplineComponent* SplineComp = Cast<UCineSplineComponent>(GetEditedSplineComponent());
381   Вызывает check(SplineComp != nullptr)
382   Вызывает check(SelectionState)
384   Объявляет — EInterpCurveMode Mode = ConvertCineSplineMetadataTangentTypeToInterpCurveMode(TangentType);
385   Если (Mode != CIM_Unknown)
387     Объявляет — const TSet<int32>& SelectedKeys = SelectionState->GetSelectedKeys();
388     Перебор — for (int32 SelectedKeyIndex : SelectedKeys)
390       Вызывает check(SelectedKeyIndex >= 0)
391       Вызывает check(SelectedKeyIndex < SplineComp->GetNumberOfSplinePoints())
392       Объявляет — const auto& SelectedPoint = SplineComp->CineSplineMetadata->FocalLength.Points[SelectedKeyIndex];
393       Если (SelectedPoint.InterpMode == Mode)
395         Возвращает true
401 Возвращает false
```

<a id="sym-226528"></a>

## FCineSplineComponentVisualizer::FCineSplineComponentVisualizer

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.h, строка 22 · prototype

```
FCineSplineComponentVisualizer::FCineSplineComponentVisualizer()
```

[Разбор связанной реализации](symbols-0227.md#sym-226508)

<a id="sym-226529"></a>

## FCineSplineComponentVisualizer::~FCineSplineComponentVisualizer

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.h, строка 23 · prototype

```
FCineSplineComponentVisualizer::~FCineSplineComponentVisualizer()
```

[Разбор связанной реализации](symbols-0227.md#sym-226510)

<a id="sym-226530"></a>

## FCineSplineComponentVisualizer::OnRegister

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.h, строка 26 · prototype

```
void FCineSplineComponentVisualizer::OnRegister()
```

[Разбор связанной реализации](symbols-0227.md#sym-226509)

Комментарий исходника

```
~ Begin FComponentVisualizer Interface
```

<a id="sym-226531"></a>

## FCineSplineComponentVisualizer::DrawVisualizationHUD

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.h, строка 27 · prototype

```
void FCineSplineComponentVisualizer::DrawVisualizationHUD(const UActorComponent * Component,const FViewport * Viewport,const FSceneView * View,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0227.md#sym-226511)

<a id="sym-226532"></a>

## FCineSplineComponentVisualizer::DrawVisualization

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.h, строка 28 · prototype

```
void FCineSplineComponentVisualizer::DrawVisualization(const UActorComponent * Component,const FSceneView * View,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-0227.md#sym-226512)

<a id="sym-226533"></a>

## FCineSplineComponentVisualizer::GenerateContextMenuSections

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.h, строка 29 · prototype

```
void FCineSplineComponentVisualizer::GenerateContextMenuSections(FMenuBuilder & InMenuBuilder) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226513)

<a id="sym-226534"></a>

## FCineSplineComponentVisualizer::HandleInputDelta

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.h, строка 30 · prototype

```
bool FCineSplineComponentVisualizer::HandleInputDelta(FEditorViewportClient * ViewportClient,FViewport * Viewport,FVector & DeltaTranslate,FRotator & DeltaRotate,FVector & DeltaScale)
```

[Разбор связанной реализации](symbols-0227.md#sym-226514)

<a id="sym-226535"></a>

## FCineSplineComponentVisualizer::GetCustomInputCoordinateSystem

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.h, строка 31 · prototype

```
bool FCineSplineComponentVisualizer::GetCustomInputCoordinateSystem(const FEditorViewportClient * ViewportClient,FMatrix & OutMatrix) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226516)

<a id="sym-226536"></a>

## FCineSplineComponentVisualizer::TransformPointRotation

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.h, строка 36 · prototype

```
bool FCineSplineComponentVisualizer::TransformPointRotation(const FRotator & DeltaRotate)
```

[Разбор связанной реализации](symbols-0227.md#sym-226515)

<a id="sym-226537"></a>

## FCineSplineComponentVisualizer::OnSetVisualizeNormalizedPosition

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.h, строка 38 · prototype

```
void FCineSplineComponentVisualizer::OnSetVisualizeNormalizedPosition()
```

[Разбор связанной реализации](symbols-0227.md#sym-226517)

<a id="sym-226538"></a>

## FCineSplineComponentVisualizer::IsVisualizeNormalizedPosition

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.h, строка 39 · prototype

```
bool FCineSplineComponentVisualizer::IsVisualizeNormalizedPosition() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226518)

<a id="sym-226539"></a>

## FCineSplineComponentVisualizer::OnSetVisualizeSplineLength

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.h, строка 40 · prototype

```
void FCineSplineComponentVisualizer::OnSetVisualizeSplineLength()
```

[Разбор связанной реализации](symbols-0227.md#sym-226519)

<a id="sym-226540"></a>

## FCineSplineComponentVisualizer::IsVisualizeSplineLength

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.h, строка 41 · prototype

```
bool FCineSplineComponentVisualizer::IsVisualizeSplineLength() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226520)

<a id="sym-226541"></a>

## FCineSplineComponentVisualizer::OnSetVisualizePointRotation

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.h, строка 42 · prototype

```
void FCineSplineComponentVisualizer::OnSetVisualizePointRotation()
```

[Разбор связанной реализации](symbols-0227.md#sym-226521)

<a id="sym-226542"></a>

## FCineSplineComponentVisualizer::IsVisualizePointRotation

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.h, строка 43 · prototype

```
bool FCineSplineComponentVisualizer::IsVisualizePointRotation() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226522)

<a id="sym-226543"></a>

## FCineSplineComponentVisualizer::OnSetManipulatePointRotation

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.h, строка 44 · prototype

```
void FCineSplineComponentVisualizer::OnSetManipulatePointRotation()
```

[Разбор связанной реализации](symbols-0227.md#sym-226523)

<a id="sym-226544"></a>

## FCineSplineComponentVisualizer::IsManipulatePointRotation

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.h, строка 45 · prototype

```
bool FCineSplineComponentVisualizer::IsManipulatePointRotation() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226524)

<a id="sym-226545"></a>

## FCineSplineComponentVisualizer::OnSetMetadataTangent

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.h, строка 47 · prototype

```
void FCineSplineComponentVisualizer::OnSetMetadataTangent(ECineSplineMetadataTangentType TangentType)
```

[Разбор связанной реализации](symbols-0227.md#sym-226526)

<a id="sym-226546"></a>

## FCineSplineComponentVisualizer::IsMetadataTangent

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.h, строка 48 · prototype

```
bool FCineSplineComponentVisualizer::IsMetadataTangent(ECineSplineMetadataTangentType TangentType)
```

[Разбор связанной реализации](symbols-0227.md#sym-226527)

<a id="sym-226547"></a>

## FCineSplineComponentVisualizer::GenerateMetadataTangentTypeSubMenu

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineComponentVisualizer.h, строка 49 · prototype

```
void FCineSplineComponentVisualizer::GenerateMetadataTangentTypeSubMenu(FMenuBuilder & MenuBuilder) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226525)

<a id="sym-226548"></a>

## UCineSplineMetadataDetailsFactory::GetMetadataClass

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.cpp, строка 21 · function

```
UClass * UCineSplineMetadataDetailsFactory::GetMetadataClass() const
```

Возвращает результат UCineSplineMetadata::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает UCineSplineMetadata::StaticClass()
```

<a id="sym-226549"></a>

## UCineSplineMetadataDetailsFactory::Create

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.cpp, строка 26 · function

```
TSharedPtr<ISplineMetadataDetails> UCineSplineMetadataDetailsFactory::Create()
```

AST · строки 26–29

```
28 Возвращает MakeShared<FCineSplineMetadataDetails>()
```

<a id="sym-226550"></a>

## FCineSplineMetadataDetails::GetDisplayName

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.cpp, строка 31 · function

```
FText FCineSplineMetadataDetails::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "CineSplineMetadataDetails", "CineSplinePointData". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает LOCTEXT("CineSplineMetadataDetails", "CineSplinePointData")
```

<a id="sym-226551"></a>

## UpdateMultipleValue

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.cpp, строка 37 · function

```
bool UpdateMultipleValue(TOptional<T> & CurrentValue,T InValue)
```

AST · строки 37–50

```
39 Если (!CurrentValue.IsSet())
41   Записывает в CurrentValue значение InValue
43 Иначе
43   Если (CurrentValue.IsSet() && CurrentValue.GetValue() != InValue)
45     Вызывает CurrentValue.Reset()
46     Возвращает false
49 Возвращает true
```

<a id="sym-226552"></a>

## FCineSplineMetadataDetails::Update

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.cpp, строка 52 · function

```
void FCineSplineMetadataDetails::Update(USplineComponent * InSplineComponent,const TSet<int32> & InSelectedKeys)
```

AST · строки 52–89

```
54 Записывает в SplineComp значение InSplineComponent
55 Записывает в SelectedKeys значение InSelectedKeys
56 Вызывает AbsolutePositionValue.Reset()
57 Вызывает FocalLengthValue.Reset()
58 Вызывает ApertureValue.Reset()
59 Вызывает FocusDistanceValue.Reset()
60 Вызывает PointRotationValue.Reset()
61 Вызывает InterpTypeValue.Reset()
63 Если (!IsValid(InSplineComponent))
65   Завершает вызов без значения
67 Объявляет — UCineSplineMetadata* Metadata = Cast<UCineSplineMetadata>(InSplineComponent->GetSplinePointsMetadata());
68 Если (!Metadata)
70   Завершает вызов без значения
73 Объявляет — bool bUpdateAbsolutePosition = true;
74 Объявляет — bool bUpdateFocalLength = true;
75 Объявляет — bool bUpdateAperture = true;
76 Объявляет — bool bUpdateFocusDistance = true;
77 Объявляет — bool bUpdatePointRotation = true;
78 Объявляет — bool bUpdateInterpType = true;
80 Перебор — for (const int32 Index : InSelectedKeys)
82   Записывает в bUpdateAbsolutePosition значение bUpdateAbsolutePosition ? UpdateMultipleValue(AbsolutePositionValue, Metadata->AbsolutePosition.Points[Index].OutVal) : false
83   Записывает в bUpdateFocalLength значение bUpdateFocalLength ? UpdateMultipleValue(FocalLengthValue, Metadata->FocalLength.Points[Index].OutVal) : false
84   Записывает в bUpdateAperture значение bUpdateAperture ? UpdateMultipleValue(ApertureValue, Metadata->Aperture.Points[Index].OutVal) : false
85   Записывает в bUpdateFocusDistance значение bUpdateFocusDistance ? UpdateMultipleValue(FocusDistanceValue, Metadata->FocusDistance.Points[Index].OutVal) : false
86   Записывает в bUpdatePointRotation значение bUpdatePointRotation ? UpdateMultipleValue(PointRotationValue, Metadata->PointRotation.Points[Index].OutVal) : false
87   Записывает в bUpdateInterpType значение bUpdateInterpType ? UpdateMultipleValue(InterpTypeValue, ConvertInterpCurveModeToCineSplineMetadataTangentType(Metadata->PointRotation.Points[Index].InterpMode)) : false
```

<a id="sym-226553"></a>

## SetValues

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.cpp, строка 92 · function

```
void SetValues(FCineSplineMetadataDetails & Details,TArray<FInterpCurvePoint<T>> & Points,const T & NewValue)
```

AST · строки 92–120

```
94 Объявляет — const FScopedTransaction Transaction(LOCTEXT("EditSplinePointsMetadata", "Edit spline point metadata"), (Details.SliderEnterCount == 0) );
95 Вызывает Details.SplineComp->GetSplinePointsMetadata()->Modify()
96 Перебор — for (int32 Index : Details.SelectedKeys)
98   Записывает в Points[Index].OutVal значение NewValue
101 Вызывает Details.SplineComp->UpdateSpline()
102 Записывает в Details.SplineComp->bSplineHasBeenEdited значение true
104 Объявляет — static TArray<FProperty*> SplineProperties;
105 Если (SplineProperties.IsEmpty())
107   Перебор — for (const FName& Property : USplineComponent::GetSplinePropertyNames())
109     Вызывает SplineProperties.Add(FindFProperty<FProperty>(USplineComponent::StaticClass(), Property))
113 Вызывает FComponentVisualizer::NotifyPropertiesModified(Details.SplineComp, SplineProperties)
114 Вызывает Details.Update(Details.SplineComp, Details.SelectedKeys)
116 Если (GEditor)
118   Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-226554"></a>

## FCineSplineMetadataDetails::OnBeginSliderMovement

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.cpp, строка 122 · function

```
void FCineSplineMetadataDetails::OnBeginSliderMovement()
```

AST · строки 122–130

```
124 Если (SliderEnterCount == 0)
126   Вызывает GEditor->BeginTransaction(LOCTEXT("EditCineSplineProperty", "Edit CineSpline Property"))
128 Операция — SliderEnterCount++
129 Вызывает SplineComp->Modify()
```

<a id="sym-226555"></a>

## FCineSplineMetadataDetails::OnEndSliderMovement

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.cpp, строка 132 · function

```
void FCineSplineMetadataDetails::OnEndSliderMovement(float NewValue)
```

AST · строки 132–140

```
134 Операция — SliderEnterCount--
135 Вызывает check(SliderEnterCount >= 0)
136 Если (SliderEnterCount == 0)
138   Вызывает GEditor->EndTransaction()
```

<a id="sym-226556"></a>

## FCineSplineMetadataDetails::GetMetadata

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.cpp, строка 142 · function

```
UCineSplineMetadata * FCineSplineMetadataDetails::GetMetadata() const
```

AST · строки 142–145

```
144 Возвращает SplineComp ? Cast<UCineSplineMetadata>(SplineComp->GetSplinePointsMetadata()) : nullptr
```

<a id="sym-226557"></a>

## FCineSplineMetadataDetails::OnSetAbsolutePosition

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.cpp, строка 147 · function

```
void FCineSplineMetadataDetails::OnSetAbsolutePosition(float NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 147–153

```
149 Если (UCineSplineMetadata* Metadata = GetMetadata())
151   Вызывает SetValues<float>(*this, Metadata->AbsolutePosition.Points, NewValue)
```

<a id="sym-226558"></a>

## FCineSplineMetadataDetails::OnSetFocalLength

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.cpp, строка 155 · function

```
void FCineSplineMetadataDetails::OnSetFocalLength(float NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 155–161

```
157 Если (UCineSplineMetadata* Metadata = GetMetadata())
159   Вызывает SetValues<float>(*this, Metadata->FocalLength.Points, NewValue)
```

<a id="sym-226559"></a>

## FCineSplineMetadataDetails::OnSetAperture

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.cpp, строка 163 · function

```
void FCineSplineMetadataDetails::OnSetAperture(float NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 163–169

```
165 Если (UCineSplineMetadata* Metadata = GetMetadata())
167   Вызывает SetValues<float>(*this, Metadata->Aperture.Points, NewValue)
```

<a id="sym-226560"></a>

## FCineSplineMetadataDetails::OnSetFocusDistance

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.cpp, строка 171 · function

```
void FCineSplineMetadataDetails::OnSetFocusDistance(float NewValue,ETextCommit::Type CommitInfo)
```

AST · строки 171–177

```
173 Если (UCineSplineMetadata* Metadata = GetMetadata())
175   Вызывает SetValues<float>(*this, Metadata->FocusDistance.Points, NewValue)
```

<a id="sym-226561"></a>

## FCineSplineMetadataDetails::GetRotation

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.cpp, строка 179 · function

```
TOptional<float> FCineSplineMetadataDetails::GetRotation(EAxis::Type Axis) const
```

AST · строки 179–182

```
181 Возвращает static_cast<float>(PointRotationValue.Get(FQuat::Identity).Rotator().GetComponentForAxis(Axis))
```

<a id="sym-226562"></a>

## FCineSplineMetadataDetails::OnSetRotation

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.cpp, строка 183 · function

```
void FCineSplineMetadataDetails::OnSetRotation(float NewValue,ETextCommit::Type CommitInfo,EAxis::Type Axis)
```

AST · строки 183–196

```
185 Если (UCineSplineMetadata* Metadata = GetMetadata())
187   Объявляет — FRotator CurrentRotator(PointRotationValue.Get(FQuat::Identity));
188   Выбор ветви — switch (Axis)
190     Ветка EAxis::X
190       Записывает в CurrentRotator.Roll значение NewValue
190       Выходит из ближайшего цикла или switch — break;
191     Ветка EAxis::Y
191       Записывает в CurrentRotator.Pitch значение NewValue
191       Выходит из ближайшего цикла или switch — break;
192     Ветка EAxis::Z
192       Записывает в CurrentRotator.Yaw значение NewValue
192       Выходит из ближайшего цикла или switch — break;
194   Вызывает SetValues<FQuat>(*this, Metadata->PointRotation.Points, CurrentRotator.Quaternion())
```

<a id="sym-226563"></a>

## FCineSplineMetadataDetails::GetInterpType

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.cpp, строка 198 · function

```
FText FCineSplineMetadataDetails::GetInterpType() const
```

AST · строки 198–206

```
200 Если (InterpTypeValue.IsSet())
202   Объявляет — const UEnum* InterpTypeEnum = StaticEnum<ECineSplineMetadataTangentType>();
203   Возвращает InterpTypeEnum->GetDisplayNameTextByValue((int64)InterpTypeValue.GetValue())
205 Возвращает LOCTEXT("MultipleTypes", "Multiple Types")
```

<a id="sym-226564"></a>

## FCineSplineMetadataDetails::OnInterpTypeChanged

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.cpp, строка 208 · function

```
void FCineSplineMetadataDetails::OnInterpTypeChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 208–237

```
210 Если (SelectInfo == ESelectInfo::Direct)
212   Завершает вызов без значения
215 Если (UCineSplineMetadata* Metadata = GetMetadata())
217   Объявляет — const UEnum* InterpTypeEnum = StaticEnum<ECineSplineMetadataTangentType>();
218   Объявляет — const int64 InterpType =InterpTypeEnum->GetValueByNameString(*NewValue);
219   Если (InterpType != INDEX_NONE)
221     Объявляет — EInterpCurveMode Mode = ConvertCineSplineMetadataTangentTypeToInterpCurveMode(static_cast<ECineSplineMetadataTangentType>(InterpType));
223     Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetSplineMetadataInterpType", "Set spline metadata interp type"));
224     Вызывает Metadata->Modify()
225     Перебор — for (int32 Index : SelectedKeys)
227       Вызывает Metadata->SetTangentType(Index, static_cast<ECineSplineMetadataTangentType>(InterpType))
229     Вызывает Metadata->AutoSetTangents()
231     Если (GEditor)
233       Вызывает GEditor->RedrawLevelEditingViewports(true)
```

<a id="sym-226565"></a>

## FCineSplineMetadataDetails::UpdateInterpTypes

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.cpp, строка 239 · function

```
void FCineSplineMetadataDetails::UpdateInterpTypes()
```

AST · строки 239–247

```
241 Объявляет — const UEnum* InterpTypeEnum = StaticEnum<ECineSplineMetadataTangentType>();
242 Вызывает InterpTypes.Reset()
243 Цикл — for (int32 Index = 0; Index < InterpTypeEnum->NumEnums() - 1; ++Index)
245   Вызывает InterpTypes.Add(MakeShareable(new FString(InterpTypeEnum->GetNameStringByIndex(Index))))
```

<a id="sym-226566"></a>

## FCineSplineMetadataDetails::OnGenerateInterpTypeComboWidget

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.cpp, строка 249 · function

```
TSharedRef<SWidget> FCineSplineMetadataDetails::OnGenerateInterpTypeComboWidget(TSharedPtr<FString> InComboString)
```

AST · строки 249–254

```
251 Возвращает SNew(STextBlock) .Text(FText::FromString(*InComboString)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-226567"></a>

## FCineSplineMetadataDetails::OnInterpTypeComboWidgetOpened

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.cpp, строка 256 · function

```
void FCineSplineMetadataDetails::OnInterpTypeComboWidgetOpened()
```

AST · строки 256–267

```
258 Объявляет — TSharedPtr<FString> SelectedItem;
259 Перебор — for (TSharedPtr<FString> Item : InterpTypes)
261   Если (Item->Equals(GetInterpType().ToString()))
263     Записывает в SelectedItem значение Item
266 Вызывает InterpTypeComboBox->SetSelectedItem(SelectedItem)
```

<a id="sym-226568"></a>

## FCineSplineMetadataDetails::GenerateChildContent

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.cpp, строка 269 · function

```
void FCineSplineMetadataDetails::GenerateChildContent(IDetailGroup & DetailGroup)
```

AST · строки 269–452

```
271 Операция — DetailGroup.AddWidgetRow() .ShouldAutoExpand(true) .RowTag("AbsolutePosition") .Visibility(TAttribute<EVisibility>(this, &FCineSplineMetadataDetails::IsEnabled)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("AbsolutePosition", "Absolute Position")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(125.0f) .MaxDesiredWidth(125.0f) [ SNew(SNumericEntryBox<float>) .Value(this, &FCineSplineMetadataDetails::GetAbsolutePosition) .AllowSpin(true) .MinValue(TOptional<float>()) .MaxValue(TOptional<float>()) .MinSliderValue(TOptional<float>()) .MaxSliderValue(TOptional<float>()) .OnBeginSliderMovement(this, &FCineSplineMetadataDetails::OnBeginSliderMovement) .OnEndSliderMovement(this, &FCineSplineMetadataDetails::OnEndSliderMovement) .UndeterminedString(LOCTEXT("Multiple", "Multiple")) .OnValueCommitted(this, &FCineSplineMetadataDetails::OnSetAbsolutePosition) .OnValueChanged(this, &FCineSplineMetadataDetails::OnSetAbsolutePosition, ETextCommit::Default) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
302 Операция — DetailGroup.AddWidgetRow() .RowTag("PointRotation") .Visibility(TAttribute<EVisibility>(this, &FCineSplineMetadataDetails::IsEnabled)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("PointRotation", "Point Rotation")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(125.0f) .MaxDesiredWidth(125.0f) [ SNew(SRotatorInputBox) .Roll(this, &FCineSplineMetadataDetails::GetRotation, EAxis::X) .Pitch(this, &FCineSplineMetadataDetails::GetRotation, EAxis::Y) .Yaw(this, &FCineSplineMetadataDetails::GetRotation, EAxis::Z) .OnRollChanged(this, &FCineSplineMetadataDetails::OnSetRotation, ETextCommit::Default, EAxis::X) .OnPitchChanged(this, &FCineSplineMetadataDetails::OnSetRotation, ETextCommit::Default, EAxis::Y) .OnYawChanged(this, &FCineSplineMetadataDetails::OnSetRotation, ETextCommit::Default, EAxis::Z) .OnRollCommitted(this, &FCineSplineMetadataDetails::OnSetRotation, EAxis::X) .OnPitchCommitted(this, &FCineSplineMetadataDetails::OnSetRotation, EAxis::Y) .OnYawCommitted(this, &FCineSplineMetadataDetails::OnSetRotation, EAxis::Z) .AllowSpin(true) .bColorAxisLabels(false) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
332 Операция — DetailGroup.AddWidgetRow() .RowTag("FocalLength") .Visibility(TAttribute<EVisibility>(this, &FCineSplineMetadataDetails::IsEnabled)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("FocalLength", "Focal Length")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(125.0f) .MaxDesiredWidth(125.0f) [ SNew(SNumericEntryBox<float>) .Value(this, &FCineSplineMetadataDetails::GetFocalLength) .AllowSpin(true) .OnBeginSliderMovement(this, &FCineSplineMetadataDetails::OnBeginSliderMovement) .OnEndSliderMovement(this, &FCineSplineMetadataDetails::OnEndSliderMovement) .MinValue(0.0f) // Because we have no upper limit in MaxSliderValue, we need to "unspecify" the max value here, otherwise the spinner has a limited range, // with TNumericLimits<NumericType>::Max() as the MaxValue and the spinning increment is huge .MaxValue(TOptional<float>()) .MinSliderValue(0.0f) .MaxSliderValue(TOptional<float>()) // No upper limit .UndeterminedString(LOCTEXT("Multiple", "Multiple")) .OnValueCommitted(this, &FCineSplineMetadataDetails::OnSetFocalLength) .OnValueChanged(this, &FCineSplineMetadataDetails::OnSetFocalLength, ETextCommit::Default) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
364 Операция — DetailGroup.AddWidgetRow() .RowTag("Aperture") .Visibility(TAttribute<EVisibility>(this, &FCineSplineMetadataDetails::IsEnabled)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Aperture", "Aperture")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(125.0f) .MaxDesiredWidth(125.0f) [ SNew(SNumericEntryBox<float>) .Value(this, &FCineSplineMetadataDetails::GetAperture) .AllowSpin(true) .OnBeginSliderMovement(this, &FCineSplineMetadataDetails::OnBeginSliderMovement) .OnEndSliderMovement(this, &FCineSplineMetadataDetails::OnEndSliderMovement) .MinValue(TOptional<float>()) .MaxValue(TOptional<float>()) .MinSliderValue(TOptional<float>()) // No lower limit .MaxSliderValue(TOptional<float>()) // No upper limit .UndeterminedString(LOCTEXT("Multiple", "Multiple")) .OnValueCommitted(this, &FCineSplineMetadataDetails::OnSetAperture) .OnValueChanged(this, &FCineSplineMetadataDetails::OnSetAperture, ETextCommit::Default) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
394 Операция — DetailGroup.AddWidgetRow() .RowTag("FocusDistance") .Visibility(TAttribute<EVisibility>(this, &FCineSplineMetadataDetails::IsEnabled)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("FocusDistance", "Focus Distance")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(125.0f) .MaxDesiredWidth(125.0f) [ SNew(SNumericEntryBox<float>) .Value(this, &FCineSplineMetadataDetails::GetFocusDistance) .AllowSpin(true) .OnBeginSliderMovement(this, &FCineSplineMetadataDetails::OnBeginSliderMovement) .OnEndSliderMovement(this, &FCineSplineMetadataDetails::OnEndSliderMovement) .MinValue(TOptional<float>()) .MaxValue(TOptional<float>()) .MinSliderValue(TOptional<float>()) // No lower limit .MaxSliderValue(TOptional<float>()) // No upper limit .UndeterminedString(LOCTEXT("Multiple", "Multiple")) .OnValueCommitted(this, &FCineSplineMetadataDetails::OnSetFocusDistance) .OnValueChanged(this, &FCineSplineMetadataDetails::OnSetFocusDistance, ETextCommit::Default) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
424 Вызывает UpdateInterpTypes()
426 Операция — DetailGroup.AddWidgetRow() .RowTag("InterpType") .Visibility(TAttribute<EVisibility>(this, &FCineSplineMetadataDetails::IsEnabled)) .NameContent() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("InterpType", "Interp Type")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .MinDesiredWidth(125.0f) .MaxDesiredWidth(125.0f) [ SAssignNew(InterpTypeComboBox, SComboBox<TSharedPtr<FString>>) .OptionsSource(&InterpTypes) .OnGenerateWidget(this, &FCineSplineMetadataDetails::OnGenerateInterpTypeComboWidget) .OnSelectionChanged(this, &FCineSplineMetadataDetails::OnInterpTypeChanged) .OnComboBoxOpening(this, &FCineSplineMetadataDetails::OnInterpTypeComboWidgetOpened) [ SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(this, &FCineSplineMetadataDetails::GetInterpType) ] ]
```

<a id="sym-226569"></a>

## UCineSplineMetadataDetailsFactory::Create

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 25 · prototype

```
TSharedPtr<ISplineMetadataDetails> UCineSplineMetadataDetailsFactory::Create()
```

[Разбор связанной реализации](symbols-0227.md#sym-226549)

<a id="sym-226570"></a>

## UCineSplineMetadataDetailsFactory::GetMetadataClass

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 26 · prototype

```
UClass * UCineSplineMetadataDetailsFactory::GetMetadataClass() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226548)

<a id="sym-226571"></a>

## FCineSplineMetadataDetails::~FCineSplineMetadataDetails

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 32 · prototype

```
FCineSplineMetadataDetails::~FCineSplineMetadataDetails()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-226572"></a>

## FCineSplineMetadataDetails::GetName

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 33 · function

```
FName FCineSplineMetadataDetails::GetName() const
```

Возвращает результат FName с аргументами "CineSplineMetadataDetails". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает FName("CineSplineMetadataDetails")
```

<a id="sym-226573"></a>

## FCineSplineMetadataDetails::GetDisplayName

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 34 · prototype

```
FText FCineSplineMetadataDetails::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226550)

<a id="sym-226574"></a>

## FCineSplineMetadataDetails::Update

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 35 · prototype

```
void FCineSplineMetadataDetails::Update(USplineComponent * InSplineComponent,const TSet<int32> & InSelectedKeys)
```

[Разбор связанной реализации](symbols-0227.md#sym-226552)

<a id="sym-226575"></a>

## FCineSplineMetadataDetails::GenerateChildContent

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 36 · prototype

```
void FCineSplineMetadataDetails::GenerateChildContent(IDetailGroup & InGroup)
```

[Разбор связанной реализации](symbols-0227.md#sym-226568)

<a id="sym-226576"></a>

## FCineSplineMetadataDetails::OnBeginSliderMovement

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 50 · prototype

```
void FCineSplineMetadataDetails::OnBeginSliderMovement()
```

[Разбор связанной реализации](symbols-0227.md#sym-226554)

<a id="sym-226577"></a>

## FCineSplineMetadataDetails::OnEndSliderMovement

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 51 · prototype

```
void FCineSplineMetadataDetails::OnEndSliderMovement(float NewValue)
```

[Разбор связанной реализации](symbols-0227.md#sym-226555)

<a id="sym-226578"></a>

## FCineSplineMetadataDetails::IsEnabled

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 53 · function

```
EVisibility FCineSplineMetadataDetails::IsEnabled() const
```

AST · строки 53–53

```
53 Возвращает (SelectedKeys.Num() > 0) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-226579"></a>

## FCineSplineMetadataDetails::IsOnePointSelected

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 54 · function

```
bool FCineSplineMetadataDetails::IsOnePointSelected() const
```

AST · строки 54–54

```
54 Возвращает SelectedKeys.Num() == 1
```

<a id="sym-226580"></a>

## FCineSplineMetadataDetails::GetAbsolutePosition

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 56 · function

```
TOptional<float> FCineSplineMetadataDetails::GetAbsolutePosition() const
```

AST · строки 56–56

```
56 Возвращает AbsolutePositionValue
```

<a id="sym-226581"></a>

## FCineSplineMetadataDetails::OnSetAbsolutePosition

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 57 · prototype

```
void FCineSplineMetadataDetails::OnSetAbsolutePosition(float NewValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0227.md#sym-226557)

<a id="sym-226582"></a>

## FCineSplineMetadataDetails::GetFocalLength

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 59 · function

```
TOptional<float> FCineSplineMetadataDetails::GetFocalLength() const
```

AST · строки 59–59

```
59 Возвращает FocalLengthValue
```

<a id="sym-226583"></a>

## FCineSplineMetadataDetails::OnSetFocalLength

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 60 · prototype

```
void FCineSplineMetadataDetails::OnSetFocalLength(float NewValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0227.md#sym-226558)

<a id="sym-226584"></a>

## FCineSplineMetadataDetails::GetAperture

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 62 · function

```
TOptional<float> FCineSplineMetadataDetails::GetAperture() const
```

AST · строки 62–62

```
62 Возвращает ApertureValue
```

<a id="sym-226585"></a>

## FCineSplineMetadataDetails::OnSetAperture

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 63 · prototype

```
void FCineSplineMetadataDetails::OnSetAperture(float NewValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0227.md#sym-226559)

<a id="sym-226586"></a>

## FCineSplineMetadataDetails::GetFocusDistance

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 65 · function

```
TOptional<float> FCineSplineMetadataDetails::GetFocusDistance() const
```

AST · строки 65–65

```
65 Возвращает FocusDistanceValue
```

<a id="sym-226587"></a>

## FCineSplineMetadataDetails::OnSetFocusDistance

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 66 · prototype

```
void FCineSplineMetadataDetails::OnSetFocusDistance(float NewValue,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0227.md#sym-226560)

<a id="sym-226588"></a>

## FCineSplineMetadataDetails::GetRotation

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 68 · prototype

```
TOptional<float> FCineSplineMetadataDetails::GetRotation(EAxis::Type Axis) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226561)

<a id="sym-226589"></a>

## FCineSplineMetadataDetails::OnSetRotation

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 69 · prototype

```
void FCineSplineMetadataDetails::OnSetRotation(float NewValue,ETextCommit::Type CommitInfo,EAxis::Type Axis)
```

[Разбор связанной реализации](symbols-0227.md#sym-226562)

<a id="sym-226590"></a>

## FCineSplineMetadataDetails::GetInterpType

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 71 · prototype

```
FText FCineSplineMetadataDetails::GetInterpType() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226563)

<a id="sym-226591"></a>

## FCineSplineMetadataDetails::OnInterpTypeChanged

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 72 · prototype

```
void FCineSplineMetadataDetails::OnInterpTypeChanged(TSharedPtr<FString> NewValue,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0227.md#sym-226564)

<a id="sym-226592"></a>

## FCineSplineMetadataDetails::OnGenerateInterpTypeComboWidget

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 74 · prototype

```
TSharedRef<SWidget> FCineSplineMetadataDetails::OnGenerateInterpTypeComboWidget(TSharedPtr<FString> InComboString)
```

[Разбор связанной реализации](symbols-0227.md#sym-226566)

<a id="sym-226593"></a>

## FCineSplineMetadataDetails::OnInterpTypeComboWidgetOpened

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 75 · prototype

```
void FCineSplineMetadataDetails::OnInterpTypeComboWidgetOpened()
```

[Разбор связанной реализации](symbols-0227.md#sym-226567)

<a id="sym-226594"></a>

## FCineSplineMetadataDetails::UpdateInterpTypes

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 76 · prototype

```
void FCineSplineMetadataDetails::UpdateInterpTypes()
```

[Разбор связанной реализации](symbols-0227.md#sym-226565)

<a id="sym-226595"></a>

## FCineSplineMetadataDetails::GetMetadata

Plugins/Experimental/CineCameraRigs/Source/CineCameraRigsEditor/Private/CineSplineMetadataDetails.h, строка 78 · prototype

```
UCineSplineMetadata * FCineSplineMetadataDetails::GetMetadata() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226556)

<a id="sym-226596"></a>

## FCineCameraSceneCaptureModule::StartupModule

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Private/CineCameraSceneCapture.cpp, строка 7 · function

```
void FCineCameraSceneCaptureModule::StartupModule()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-226597"></a>

## FCineCameraSceneCaptureModule::ShutdownModule

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Private/CineCameraSceneCapture.cpp, строка 11 · function

```
void FCineCameraSceneCaptureModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-226598"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Private/CineCameraSceneCaptureComponent.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY(LogCineCapture)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-226599"></a>

## FCineCameraCaptureSceneViewExtension::FCineCameraCaptureSceneViewExtension

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Private/CineCameraSceneCaptureComponent.cpp, строка 29 · function

```
FCineCameraCaptureSceneViewExtension::FCineCameraCaptureSceneViewExtension(TWeakObjectPtr<UCineCaptureComponent2D> InCineCaptureComponent)
```

AST · строки 29–34

```
30 Инициализирует — : CineCaptureComponentWeak(InCineCaptureComponent) , DeltaTime(0.0f) , CachedResourcesRenderThread() , bIsOcioEnabledRenderThread(false)
34 Пустое тело функции.
```

<a id="sym-226600"></a>

## FCineCameraCaptureSceneViewExtension::~FCineCameraCaptureSceneViewExtension

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Private/CineCameraSceneCaptureComponent.cpp, строка 36 · prototype

```
FCineCameraCaptureSceneViewExtension::~FCineCameraCaptureSceneViewExtension()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-226601"></a>

## FCineCameraCaptureSceneViewExtension::SetupViewFamily

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Private/CineCameraSceneCaptureComponent.cpp, строка 39 · function

```
void FCineCameraCaptureSceneViewExtension::SetupViewFamily(FSceneViewFamily & InViewFamily)
```

Границы Ctags · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-226602"></a>

## FCineCameraCaptureSceneViewExtension::SetupView

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Private/CineCameraSceneCaptureComponent.cpp, строка 40 · function

```
void FCineCameraCaptureSceneViewExtension::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

AST · строки 40–97

```
42 Объявляет — TStrongObjectPtr<UCineCaptureComponent2D> CineCaptureComponent = CineCaptureComponentWeak.Pin();
44 Если (!CineCaptureComponent.IsValid())
46   Завершает вызов без значения
49 Объявляет — UCineCameraComponent* CineCameraComponent = CineCaptureComponent->CineCameraComponent.Get();
50 Если (!IsValid(CineCameraComponent))
52   Завершает вызов без значения
55 Объявляет — FMinimalViewInfo DesiredView;
58 Вызывает CineCameraComponent->GetCameraView(DeltaTime, DesiredView)
59 Объявляет — const FVector ViewLocation = CineCameraComponent->GetComponentToWorld().GetTranslation();
60 Вызывает InView.StartFinalPostprocessSettings(ViewLocation)
61 Если (CineCaptureComponent->bOverrideUserFlags)
63   Записывает в DesiredView.PostProcessSettings.bOverride_UserFlags значение CineCaptureComponent->bOverrideUserFlags
64   Записывает в DesiredView.PostProcessSettings.UserFlags значение CineCaptureComponent->UserFlags
66 Вызывает InView.OverridePostProcessSettings(DesiredView.PostProcessSettings, 1.0)
67 Объявляет — FSceneViewInitOptions ViewInitOptions;
68 Вызывает InView.EndFinalPostprocessSettings(ViewInitOptions)
71 Записывает в InView.bIsSceneCapture значение CineCaptureComponent->bFollowSceneCaptureRenderPath
73 Записывает в bIsOcioEnabledRenderThread значение CineCaptureComponent->OCIOConfiguration.bIsEnabled
76 Если (bIsOcioEnabledRenderThread)
78   Объявляет — FOpenColorIORenderPassResources PassResources = FOpenColorIORendering::GetRenderPassResources(CineCaptureComponent->OCIOConfiguration.ColorConfiguration, InViewFamily.GetFeatureLevel());
80   Если (PassResources.IsValid())
82     Вызывает FOpenColorIORendering::PrepareView(InViewFamily, InView)
85   Вызывает ENQUEUE_RENDER_COMMAND(ProcessColorSpaceTransform)( [WeakThis = AsWeak(), ResourcesRenderThread = MoveTemp(PassResources)](FRHICommandListImmediate& RHICmdList) { TSharedPtr<FCineCameraCaptureSceneViewExtension> This = WeakThis.Pin(); if (This.IsValid()) { //Caches render thread resource to be used when applying configuration in PostRenderViewFamily_RenderThread This->CachedResourcesRenderThread = ResourcesRenderThread; } } )
```

<a id="sym-226603"></a>

## FCineCameraCaptureSceneViewExtension::SetupView::__anon89c77bdd0102

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Private/CineCameraSceneCaptureComponent.cpp, строка 87 · function

```
FCineCameraCaptureSceneViewExtension::SetupView::__anon89c77bdd0102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 87–94

```
86 Захват лямбды — [WeakThis = AsWeak(), ResourcesRenderThread = MoveTemp(PassResources)]
88 Объявляет — TSharedPtr<FCineCameraCaptureSceneViewExtension> This = WeakThis.Pin();
89 Если (This.IsValid())
92   Записывает в This->CachedResourcesRenderThread значение ResourcesRenderThread
```

<a id="sym-226604"></a>

## FCineCameraCaptureSceneViewExtension::SetFrameDeltaTime

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Private/CineCameraSceneCaptureComponent.cpp, строка 104 · function

```
void FCineCameraCaptureSceneViewExtension::SetFrameDeltaTime(float InDeltaTime)
```

Выполняет присваивание DeltaTime из InDeltaTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–107

```
106 Записывает в DeltaTime значение InDeltaTime
```

<a id="sym-226605"></a>

## FCineCameraCaptureSceneViewExtension::SubscribeToPostProcessingPass

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Private/CineCameraSceneCaptureComponent.cpp, строка 109 · function

```
void FCineCameraCaptureSceneViewExtension::SubscribeToPostProcessingPass(EPostProcessingPass PassId,const FSceneView & View,FAfterPassCallbackDelegateArray & InOutPassCallbacks,bool bIsPassEnabled)
```

AST · строки 109–120

```
111 Если (!bIsOcioEnabledRenderThread)
113   Завершает вызов без значения
116 Если (PassId == EPostProcessingPass::Tonemap)
118   Вызывает InOutPassCallbacks.Add(FAfterPassCallbackDelegate::CreateRaw(this, &FCineCameraCaptureSceneViewExtension::PostProcessPassAfterTonemap_RenderThread))
```

<a id="sym-226606"></a>

## FCineCameraCaptureSceneViewExtension::PostProcessPassAfterTonemap_RenderThread

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Private/CineCameraSceneCaptureComponent.cpp, строка 122 · function

```
FScreenPassTexture FCineCameraCaptureSceneViewExtension::PostProcessPassAfterTonemap_RenderThread(FRDGBuilder & GraphBuilder,const FSceneView & View,const FPostProcessMaterialInputs & InOutInputs)
```

AST · строки 122–144

```
124 Объявляет — const FScreenPassTexture& SceneColor = FScreenPassTexture::CopyFromSlice(GraphBuilder, InOutInputs.GetInput(EPostProcessMaterialInput::SceneColor));
125 Вызывает check(SceneColor.IsValid())
127 Объявляет — FScreenPassRenderTarget Output = InOutInputs.OverrideOutput;
130 Если (!Output.IsValid())
132   Записывает в Output значение FScreenPassRenderTarget::CreateFromInput(GraphBuilder, SceneColor, View.GetOverwriteLoadAction(), TEXT("OCIORenderTarget"))
135 Вызывает FOpenColorIORendering::AddPass_RenderThread( GraphBuilder, View, SceneColor, Output, CachedResourcesRenderThread )
143 Возвращает MoveTemp(Output)
```

<a id="sym-226607"></a>

## UCineCaptureComponent2D::UCineCaptureComponent2D

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Private/CineCameraSceneCaptureComponent.cpp, строка 165 · function

```
UCineCaptureComponent2D::UCineCaptureComponent2D(const FObjectInitializer & ObjectInitializer)
```

AST · строки 165–173

```
166 Инициализирует — : Super(ObjectInitializer), RenderTargetHighestDimension(1280), bFollowSceneCaptureRenderPath(true)
168 Записывает в CaptureSource значение ESceneCaptureSource::SCS_FinalToneCurveHDR
169 Записывает в bAlwaysPersistRenderingState значение true
172 Записывает в bUseRayTracingIfEnabled значение true
```

<a id="sym-226608"></a>

## UCineCaptureComponent2D::UpdateSceneCaptureContents

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Private/CineCameraSceneCaptureComponent.cpp, строка 175 · function

```
void UCineCaptureComponent2D::UpdateSceneCaptureContents(FSceneInterface * Scene,ISceneRenderBuilder & SceneRenderBuilder)
```

AST · строки 175–194

```
177 Если (!CineCameraComponent.IsValid() || !CineCaptureSVE.IsValid())
179   Завершает вызов без значения
182 Вызывает SetRelativeTransform(FTransform::Identity)
184 Записывает в PostProcessSettings значение CineCameraComponent->PostProcessSettings
185 Записывает в FOVAngle значение CineCameraComponent->FieldOfView
186 Записывает в FirstPersonFieldOfView значение CineCameraComponent->FirstPersonFieldOfView
187 Записывает в FirstPersonScale значение CineCameraComponent->FirstPersonScale
188 Записывает в bOverride_CustomNearClippingPlane значение CineCameraComponent->bOverride_CustomNearClippingPlane
189 Записывает в CustomNearClippingPlane значение CineCameraComponent->CustomNearClippingPlane
190 Записывает в bEnableFirstPersonFieldOfView значение CineCameraComponent->bEnableFirstPersonFieldOfView
191 Записывает в bEnableFirstPersonScale значение CineCameraComponent->bEnableFirstPersonScale
193 Вызывает Scene->UpdateSceneCaptureContents(this, SceneRenderBuilder)
```

<a id="sym-226609"></a>

## UCineCaptureComponent2D::CheckResizeRenderTarget

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Private/CineCameraSceneCaptureComponent.cpp, строка 196 · function

```
void UCineCaptureComponent2D::CheckResizeRenderTarget()
```

AST · строки 196–218

```
199 Если (TextureTarget)
201   Объявляет — float Ratio = TextureTarget->GetSurfaceWidth() / TextureTarget->GetSurfaceHeight();
202   Объявляет — const float SmallNum = 1e-3f;
203   Если ((FMath::Abs(Ratio - CineCameraComponent->AspectRatio) > SmallNum) || (FMath::Max(TextureTarget->GetSurfaceWidth(), TextureTarget->GetSurfaceHeight()) != RenderTargetHighestDimension))
206     Если (CineCameraComponent->AspectRatio >= 1.)
208       Объявляет — int32 LowestDim = FMath::Max(RenderTargetHighestDimension / CineCameraComponent->AspectRatio, 1);
209       Вызывает TextureTarget->ResizeTarget(RenderTargetHighestDimension, LowestDim)
211     Иначе
213       Объявляет — int32 LowestDim = FMath::Max(RenderTargetHighestDimension * CineCameraComponent->AspectRatio, 1);
214       Вызывает TextureTarget->ResizeTarget(LowestDim, RenderTargetHighestDimension)
```

<a id="sym-226610"></a>

## UCineCaptureComponent2D::OnRegister

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Private/CineCameraSceneCaptureComponent.cpp, строка 220 · function

```
void UCineCaptureComponent2D::OnRegister()
```

AST · строки 220–241

```
222 Вызывает Super::OnRegister()
224 Ветка препроцессора — #if WITH_EDITORONLY_DATA
226   Если (ProxyMeshComponent)
228     Вызывает ProxyMeshComponent->DestroyComponent()
229     Записывает в ProxyMeshComponent значение nullptr
233 Если (!CineCaptureSVE.IsValid())
236   Записывает в CineCaptureSVE значение MakeShared<FCineCameraCaptureSceneViewExtension>(this)
237   Вызывает SceneViewExtensions.Add(CineCaptureSVE)
240 Вызывает ValidateCineCameraComponent()
```

<a id="sym-226611"></a>

## UCineCaptureComponent2D::OnUnregister

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Private/CineCameraSceneCaptureComponent.cpp, строка 243 · function

```
void UCineCaptureComponent2D::OnUnregister()
```

AST · строки 243–254

```
245 Вызывает Super::OnUnregister()
247 Если (CineCaptureSVE.IsValid())
249   Вызывает SceneViewExtensions.Remove(CineCaptureSVE)
250   Вызывает CineCaptureSVE.Reset()
253 Записывает в CineCameraComponent значение nullptr
```

<a id="sym-226612"></a>

## UCineCaptureComponent2D::OnAttachmentChanged

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Private/CineCameraSceneCaptureComponent.cpp, строка 256 · function

```
void UCineCaptureComponent2D::OnAttachmentChanged()
```

AST · строки 256–263

```
259 Если (USceneComponent* ParentComponent = GetAttachParent())
261   Вызывает ValidateCineCameraComponent()
```

<a id="sym-226613"></a>

## UCineCaptureComponent2D::TickComponent

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Private/CineCameraSceneCaptureComponent.cpp, строка 265 · function

```
void UCineCaptureComponent2D::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 265–280

```
267 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
269 Если (CineCaptureSVE.IsValid())
271   Вызывает CineCaptureSVE->SetFrameDeltaTime(DeltaTime)
276 Если (CineCameraComponent.IsValid())
278   Вызывает CheckResizeRenderTarget()
```

<a id="sym-226614"></a>

## UCineCaptureComponent2D::ValidateCineCameraComponent

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Private/CineCameraSceneCaptureComponent.cpp, строка 282 · function

```
void UCineCaptureComponent2D::ValidateCineCameraComponent()
```

AST с фрагментами · строки 282–303

```
284 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
291 Записывает в CineCameraComponent значение Cast<UCineCameraComponent>(GetAttachParent())
293 Если (!CineCameraComponent)
295   Ветка препроцессора — #if WITH_EDITOR
296     Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("AddCineCameraNotification", CINE_CAMERA_INVALID_PARENT_WARNING), FText::FromString(GetName()), FText::FromString(GetOuter()->GetName())));
297     Записывает в Info.ExpireDuration значение 5.0f
299     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
301   Вызывает UE_LOG(LogCineCapture, Warning, TEXT(CINE_CAMERA_INVALID_PARENT_WARNING_FMT), *GetName(), *GetOuter()->GetName())
```

<a id="sym-226615"></a>

## FCineCameraSceneCaptureModule::StartupModule

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Public/CineCameraSceneCapture.h, строка 13 · prototype

```
void FCineCameraSceneCaptureModule::StartupModule()
```

[Разбор связанной реализации](symbols-0227.md#sym-226596)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-226616"></a>

## FCineCameraSceneCaptureModule::ShutdownModule

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Public/CineCameraSceneCapture.h, строка 14 · prototype

```
void FCineCameraSceneCaptureModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0227.md#sym-226597)

<a id="sym-226617"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Public/CineCameraSceneCaptureComponent.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCineCapture,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-226618"></a>

## UCineCaptureComponent2D::UpdateSceneCaptureContents

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Public/CineCameraSceneCaptureComponent.h, строка 59 · prototype

```
void UCineCaptureComponent2D::UpdateSceneCaptureContents(FSceneInterface * Scene,ISceneRenderBuilder & SceneRenderBuilder)
```

[Разбор связанной реализации](symbols-0227.md#sym-226608)

<a id="sym-226619"></a>

## UCineCaptureComponent2D::OnRegister

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Public/CineCameraSceneCaptureComponent.h, строка 60 · prototype

```
void UCineCaptureComponent2D::OnRegister()
```

[Разбор связанной реализации](symbols-0227.md#sym-226610)

<a id="sym-226620"></a>

## UCineCaptureComponent2D::OnUnregister

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Public/CineCameraSceneCaptureComponent.h, строка 61 · prototype

```
void UCineCaptureComponent2D::OnUnregister()
```

[Разбор связанной реализации](symbols-0227.md#sym-226611)

<a id="sym-226621"></a>

## UCineCaptureComponent2D::OnAttachmentChanged

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Public/CineCameraSceneCaptureComponent.h, строка 64 · prototype

```
void UCineCaptureComponent2D::OnAttachmentChanged()
```

[Разбор связанной реализации](symbols-0227.md#sym-226612)

Комментарий исходника

```
Used for validation of this componet's attachment to Cine Camera Component.
```

<a id="sym-226622"></a>

## UCineCaptureComponent2D::TickComponent

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Public/CineCameraSceneCaptureComponent.h, строка 65 · prototype

```
void UCineCaptureComponent2D::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0227.md#sym-226613)

<a id="sym-226623"></a>

## UCineCaptureComponent2D::CheckResizeRenderTarget

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Public/CineCameraSceneCaptureComponent.h, строка 68 · prototype

```
void UCineCaptureComponent2D::CheckResizeRenderTarget()
```

[Разбор связанной реализации](symbols-0227.md#sym-226609)

<a id="sym-226624"></a>

## UCineCaptureComponent2D::ValidateCineCameraComponent

Plugins/Experimental/CineCameraSceneCapture/Source/CineCameraSceneCapture/Public/CineCameraSceneCaptureComponent.h, строка 69 · prototype

```
void UCineCaptureComponent2D::ValidateCineCameraComponent()
```

[Разбор связанной реализации](symbols-0227.md#sym-226614)

<a id="sym-226625"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::FCinematicNavigationToolProvider

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.cpp, строка 49 · function

```
UE::CineAssemblyTools::FCinematicNavigationToolProvider::FCinematicNavigationToolProvider(const TSharedRef<ISequencer> & InSequencer)
```

AST · строки 49–53

```
50 Инициализирует — : WeakSequencer(InSequencer) , ToolCommands(MakeShared<FUICommandList>())
52 Пустое тело функции.
```

<a id="sym-226626"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::GetIdentifier

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.cpp, строка 55 · function

```
FName UE::CineAssemblyTools::FCinematicNavigationToolProvider::GetIdentifier() const
```

AST · строки 55–58

```
57 Возвращает Identifier
```

<a id="sym-226627"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::GetSupportedSequenceClasses

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.cpp, строка 60 · function

```
TSet<TSubclassOf<UMovieSceneSequence>> UE::CineAssemblyTools::FCinematicNavigationToolProvider::GetSupportedSequenceClasses() const
```

AST · строки 60–63

```
62 Возвращает { UCineAssembly::StaticClass() }
```

<a id="sym-226628"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::GetDefaultColumnView

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.cpp, строка 65 · function

```
FText UE::CineAssemblyTools::FCinematicNavigationToolProvider::GetDefaultColumnView() const
```

AST · строки 65–68

```
67 Возвращает CinematicColumnViewName
```

<a id="sym-226629"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::GetRootMovieSceneEditorData

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.cpp, строка 70 · function

```
FMovieSceneEditorData * UE::CineAssemblyTools::FCinematicNavigationToolProvider::GetRootMovieSceneEditorData(const UE::SequenceNavigator::INavigationTool & InTool) const
```

AST · строки 70–91

```
72 Объявляет — const TSharedPtr<ISequencer> Sequencer = InTool.GetSequencer();
73 Если (!Sequencer.IsValid())
75   Возвращает nullptr
78 Объявляет — UMovieSceneSequence* const RootMovieSceneSequence = Sequencer->GetRootMovieSceneSequence();
79 Если (!RootMovieSceneSequence)
81   Возвращает nullptr
84 Объявляет — UMovieScene* const RootMovieScene = RootMovieSceneSequence->GetMovieScene();
85 Если (!RootMovieScene)
87   Возвращает nullptr
90 Возвращает &RootMovieScene->GetEditorData()
```

<a id="sym-226630"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::GetSaveState

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.cpp, строка 93 · function

```
FNavigationToolSaveState * UE::CineAssemblyTools::FCinematicNavigationToolProvider::GetSaveState(const UE::SequenceNavigator::INavigationTool & InTool) const
```

AST · строки 93–100

```
95 Если (FMovieSceneEditorData* const EditorData = GetRootMovieSceneEditorData(InTool))
97   Возвращает &EditorData->NavigationToolState
99 Возвращает nullptr
```

<a id="sym-226631"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::SetSaveState

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.cpp, строка 102 · function

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::SetSaveState(const UE::SequenceNavigator::INavigationTool & InTool,const FNavigationToolSaveState & InSaveState) const
```

AST · строки 102–109

```
105 Если (FMovieSceneEditorData* const EditorData = GetRootMovieSceneEditorData(InTool))
107   Записывает в EditorData->NavigationToolState значение InSaveState
```

<a id="sym-226632"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::BindCommands

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.cpp, строка 111 · function

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

Передаёт управление InCommandList->Append с аргументами ToolCommands. Сам вызов записан как отдельная инструкция.

AST · строки 111–116

```
113 Вызывает InCommandList->Append(ToolCommands)
```

<a id="sym-226633"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::OnActivate

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.cpp, строка 118 · function

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::OnActivate()
```

AST · строки 118–122

```
120 Вызывает ExtendToolToolBar()
121 Вызывает ExtendToolItemContextMenu()
```

<a id="sym-226634"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::OnDeactivate

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.cpp, строка 124 · function

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::OnDeactivate()
```

AST · строки 124–128

```
126 Вызывает RemoveToolToolBarExtension()
127 Вызывает RemoveToolItemContextMenuExtension()
```

<a id="sym-226635"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::OnExtendColumns

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.cpp, строка 130 · function

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::OnExtendColumns(UE::SequenceNavigator::FNavigationToolColumnExtender & OutExtender)
```

AST · строки 130–160

```
132 Объявляет — using namespace UE::SequenceNavigator;
135 Вызывает OutExtender.AddColumn<FNavigationToolPlayheadColumn>()
136 Вызывает OutExtender.AddColumn<FNavigationToolDeactiveStateColumn>()
137 Вызывает OutExtender.AddColumn<FNavigationToolMarkerVisibilityColumn>()
138 Вызывает OutExtender.AddColumn<FNavigationToolLockColumn>()
139 Вызывает OutExtender.AddColumn<FNavigationToolColorColumn>()
140 Вызывает OutExtender.AddColumn<FNavigationToolLabelColumn>()
141 Вызывает OutExtender.AddColumn<FNavigationToolIdColumn>()
142 Вызывает OutExtender.AddColumn<FNavigationToolItemsColumn>()
143 Вызывает OutExtender.AddColumn<FNavigationToolInTimeColumn>()
144 Вызывает OutExtender.AddColumn<FNavigationToolOutTimeColumn>()
145 Вызывает OutExtender.AddColumn<FNavigationToolLengthColumn>()
146 Вызывает OutExtender.AddColumn<FNavigationToolHBiasColumn>()
147 Вызывает OutExtender.AddColumn<FNavigationToolStartFrameOffsetColumn>()
148 Вызывает OutExtender.AddColumn<FNavigationToolTakeColumn>()
149 Вызывает OutExtender.AddColumn<FNavigationToolCommentColumn>()
151 Объявляет — ISourceControlModule& SourceControlModule = ISourceControlModule::Get();
152 Если (SourceControlModule.IsEnabled())
154   Вызывает OutExtender.AddColumn<FNavigationToolRevisionControlColumn>()
159 Вызывает FNavigationToolProvider::OnExtendColumns(OutExtender)
```

<a id="sym-226636"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::OnExtendColumnViews

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.cpp, строка 162 · function

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::OnExtendColumnViews(TSet<FNavigationToolColumnView> & OutColumnViews)
```

AST · строки 162–181

```
164 Объявляет — using namespace UE::SequenceNavigator;
166 Объявляет — FNavigationToolColumnView& CinematicColumnView = OutColumnViews .FindOrAdd(FNavigationToolColumnView(CinematicColumnViewName));
169 Записывает в CinematicColumnView.VisibleColumns значение { FNavigationToolPlayheadColumn::StaticColumnId(), FNavigationToolColorColumn::StaticColumnId(), FNavigationToolLabelColumn::StaticColumnId(), FNavigationToolItemsColumn::StaticColumnId(), FNavigationToolInTimeColumn::StaticColumnId(), FNavigationToolOutTimeColumn::StaticColumnId(), FNavigationToolHBiasColumn::StaticColumnId() }
180 Вызывает FNavigationToolProvider::OnExtendColumnViews(OutColumnViews)
```

<a id="sym-226637"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::OnExtendItemChildren

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.cpp, строка 183 · function

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::OnExtendItemChildren(SequenceNavigator::INavigationTool & InTool,const SequenceNavigator::FNavigationToolViewModelPtr & InParentItem,TArray<SequenceNavigator::FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

AST · строки 183–220

```
188 Объявляет — using namespace UE::SequenceNavigator;
190 Вызывает FNavigationToolProvider::OnExtendItemChildren(InTool, InParentItem, OutWeakChildren, bInRecursive)
193 Если (InParentItem->GetItemId() != FNavigationToolItemId::RootId)
195   Завершает вызов без значения
198 Объявляет — const TSharedPtr<ISequencer> Sequencer = InTool.GetSequencer();
199 Если (!Sequencer.IsValid())
201   Завершает вызов без значения
204 Объявляет — UMovieSceneSequence* const RootSequence = Sequencer->GetRootMovieSceneSequence();
205 Если (!RootSequence)
207   Завершает вызов без значения
210 Объявляет — const TSharedRef<FCinematicNavigationToolProvider> ProviderRef = SharedThis(this);
212 Объявляет — const FNavigationToolViewModelPtr NewItem = InTool.FindOrAdd<FNavigationToolSequence>(ProviderRef , InParentItem, RootSequence, nullptr, 0);
214 Объявляет — const FNavigationToolItemFlagGuard Guard(NewItem, ENavigationToolItemFlags::IgnorePendingKill);
215 Вызывает OutWeakChildren.Add(NewItem)
216 Если (bInRecursive)
218   Вызывает NewItem->FindChildren(OutWeakChildren, bInRecursive)
```

<a id="sym-226638"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::OnExtendBuiltInFilters

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.cpp, строка 222 · function

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::OnExtendBuiltInFilters(TArray<FNavigationToolBuiltInFilterParams> & OutFilterParams)
```

AST · строки 222–230

```
224 Вызывает OutFilterParams.Add(FNavigationToolBuiltInFilterParams::CreateSequenceFilter())
225 Вызывает OutFilterParams.Add(FNavigationToolBuiltInFilterParams::CreateTrackFilter())
226 Вызывает OutFilterParams.Add(FNavigationToolBuiltInFilterParams::CreateBindingFilter())
227 Вызывает OutFilterParams.Add(FNavigationToolBuiltInFilterParams::CreateMarkerFilter())
229 Вызывает FNavigationToolProvider::OnExtendBuiltInFilters(OutFilterParams)
```

<a id="sym-226639"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::GetNavigationTool

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.cpp, строка 232 · function

```
TSharedPtr<SequenceNavigator::INavigationTool> UE::CineAssemblyTools::FCinematicNavigationToolProvider::GetNavigationTool() const
```

AST · строки 232–239

```
234 Если (const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin())
236   Возвращает SequenceNavigator::FNavigationToolExtender::FindNavigationTool(Sequencer.ToSharedRef())
238 Возвращает nullptr
```

<a id="sym-226640"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::ExtendToolToolBar

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.cpp, строка 241 · function

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::ExtendToolToolBar()
```

AST · строки 241–244

```
242 Пустое тело функции.
```

<a id="sym-226641"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::ExtendToolItemContextMenu

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.cpp, строка 246 · function

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::ExtendToolItemContextMenu()
```

AST · строки 246–263

```
248 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
249 Если (!ToolMenus)
251   Завершает вызов без значения
254 Объявляет — UToolMenu* const ExtendedMenu = ToolMenus->ExtendMenu(UE::SequenceNavigator::GetItemContextMenuName());
255 Если (!ExtendedMenu)
257   Завершает вызов без значения
```

<a id="sym-226642"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::RemoveToolToolBarExtension

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.cpp, строка 265 · function

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::RemoveToolToolBarExtension()
```

AST · строки 265–271

```
267 Если (UToolMenu* const Menu = UToolMenus::Get()->FindMenu(UE::SequenceNavigator::GetToolBarMenuName()))
269   Вызывает Menu->RemoveSection(ToolbarSectionName)
```

<a id="sym-226643"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::RemoveToolItemContextMenuExtension

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.cpp, строка 273 · function

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::RemoveToolItemContextMenuExtension()
```

AST · строки 273–279

```
275 Если (UToolMenu* const Menu = UToolMenus::Get()->FindMenu(UE::SequenceNavigator::GetItemContextMenuName()))
277   Вызывает Menu->RemoveSection(ContextMenuSectionName)
```

<a id="sym-226644"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::ExtendToolItemDragDropOp

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.cpp, строка 281 · function

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::ExtendToolItemDragDropOp(UE::SequenceNavigator::FNavigationToolItemDragDropOp & InDragDropOp)
```

AST · строки 281–284

```
282 Пустое тело функции.
```

<a id="sym-226645"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::FCinematicNavigationToolProvider

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.h, строка 35 · prototype

```
UE::CineAssemblyTools::FCinematicNavigationToolProvider::FCinematicNavigationToolProvider(const TSharedRef<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0227.md#sym-226625)

<a id="sym-226646"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::~FCinematicNavigationToolProvider

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.h, строка 36 · prototype

```
UE::CineAssemblyTools::FCinematicNavigationToolProvider::~FCinematicNavigationToolProvider()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-226647"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::GetIdentifier

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.h, строка 40 · prototype

```
FName UE::CineAssemblyTools::FCinematicNavigationToolProvider::GetIdentifier() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226626)

<a id="sym-226648"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::GetSupportedSequenceClasses

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.h, строка 42 · prototype

```
TSet<TSubclassOf<UMovieSceneSequence>> UE::CineAssemblyTools::FCinematicNavigationToolProvider::GetSupportedSequenceClasses() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226627)

<a id="sym-226649"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::GetDefaultColumnView

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.h, строка 44 · prototype

```
FText UE::CineAssemblyTools::FCinematicNavigationToolProvider::GetDefaultColumnView() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226628)

<a id="sym-226650"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::GetSaveState

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.h, строка 46 · prototype

```
FNavigationToolSaveState * UE::CineAssemblyTools::FCinematicNavigationToolProvider::GetSaveState(const SequenceNavigator::INavigationTool & InTool) const
```

Реализация для этой записи пока не установлена.

<a id="sym-226651"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::SetSaveState

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.h, строка 47 · prototype

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::SetSaveState(const SequenceNavigator::INavigationTool & InTool,const FNavigationToolSaveState & InSaveState) const
```

Реализация для этой записи пока не установлена.

<a id="sym-226652"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::BindCommands

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.h, строка 49 · prototype

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::BindCommands(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0227.md#sym-226632)

<a id="sym-226653"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::OnActivate

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.h, строка 51 · prototype

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::OnActivate()
```

[Разбор связанной реализации](symbols-0227.md#sym-226633)

<a id="sym-226654"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::OnDeactivate

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.h, строка 52 · prototype

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::OnDeactivate()
```

[Разбор связанной реализации](symbols-0227.md#sym-226634)

<a id="sym-226655"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::OnExtendColumns

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.h, строка 54 · prototype

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::OnExtendColumns(SequenceNavigator::FNavigationToolColumnExtender & OutExtender)
```

Реализация для этой записи пока не установлена.

<a id="sym-226656"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::OnExtendColumnViews

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.h, строка 55 · prototype

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::OnExtendColumnViews(TSet<FNavigationToolColumnView> & OutColumnViews)
```

[Разбор связанной реализации](symbols-0227.md#sym-226636)

<a id="sym-226657"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::OnExtendItemChildren

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.h, строка 56 · prototype

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::OnExtendItemChildren(SequenceNavigator::INavigationTool & InTool,const SequenceNavigator::FNavigationToolViewModelPtr & InParentItem,TArray<SequenceNavigator::FNavigationToolViewModelWeakPtr> & OutWeakChildren,const bool bInRecursive)
```

[Разбор связанной реализации](symbols-0227.md#sym-226637)

<a id="sym-226658"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::OnExtendBuiltInFilters

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.h, строка 60 · prototype

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::OnExtendBuiltInFilters(TArray<FNavigationToolBuiltInFilterParams> & OutFilterParams)
```

[Разбор связанной реализации](symbols-0227.md#sym-226638)

<a id="sym-226659"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::GetNavigationTool

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.h, строка 68 · prototype

```
TSharedPtr<SequenceNavigator::INavigationTool> UE::CineAssemblyTools::FCinematicNavigationToolProvider::GetNavigationTool() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226639)

<a id="sym-226660"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::ExtendToolToolBar

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.h, строка 70 · prototype

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::ExtendToolToolBar()
```

[Разбор связанной реализации](symbols-0227.md#sym-226640)

<a id="sym-226661"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::ExtendToolItemContextMenu

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.h, строка 71 · prototype

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::ExtendToolItemContextMenu()
```

[Разбор связанной реализации](symbols-0227.md#sym-226641)

<a id="sym-226662"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::RemoveToolToolBarExtension

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.h, строка 73 · prototype

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::RemoveToolToolBarExtension()
```

[Разбор связанной реализации](symbols-0227.md#sym-226642)

<a id="sym-226663"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::RemoveToolItemContextMenuExtension

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.h, строка 74 · prototype

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::RemoveToolItemContextMenuExtension()
```

[Разбор связанной реализации](symbols-0227.md#sym-226643)

<a id="sym-226664"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::ExtendToolItemDragDropOp

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.h, строка 76 · prototype

```
void UE::CineAssemblyTools::FCinematicNavigationToolProvider::ExtendToolItemDragDropOp(SequenceNavigator::FNavigationToolItemDragDropOp & InDragDropOp)
```

Реализация для этой записи пока не установлена.

<a id="sym-226665"></a>

## UE::CineAssemblyTools::FCinematicNavigationToolProvider::GetRootMovieSceneEditorData

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicNavigationToolProvider.h, строка 78 · prototype

```
FMovieSceneEditorData * UE::CineAssemblyTools::FCinematicNavigationToolProvider::GetRootMovieSceneEditorData(const UE::SequenceNavigator::INavigationTool & InTool) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226629)

<a id="sym-226666"></a>

## FCinematicSequenceNavigatorCommands::RegisterCommands

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicSequenceNavigatorCommands.cpp, строка 7 · function

```
void FCinematicSequenceNavigatorCommands::RegisterCommands()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-226667"></a>

## FCinematicSequenceNavigatorCommands::FCinematicSequenceNavigatorCommands

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicSequenceNavigatorCommands.h, строка 11 · function

```
FCinematicSequenceNavigatorCommands::FCinematicSequenceNavigatorCommands()
```

AST · строки 11–18

```
12 Инициализирует — : TCommands<FCinematicSequenceNavigatorCommands>(TEXT("CinematicSequenceNavigatorCommands") , NSLOCTEXT("CinematicSequenceNavigatorCommands" , "CinematicSequenceNavigatorCommands", "Cinematic Sequence Navigator Commands") , NAME_None , FAppStyle::GetAppStyleSetName())
17 Пустое тело функции.
```

<a id="sym-226668"></a>

## FCinematicSequenceNavigatorCommands::RegisterCommands

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicSequenceNavigatorCommands.h, строка 20 · prototype

```
void FCinematicSequenceNavigatorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0227.md#sym-226666)

<a id="sym-226669"></a>

## FCinematicSequenceNavigatorModule::StartupModule

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicSequenceNavigatorModule.cpp, строка 16 · function

```
void FCinematicSequenceNavigatorModule::StartupModule()
```

AST · строки 16–25

```
18 Вызывает FCinematicSequenceNavigatorCommands::Register()
20 Если (ISequencerModule* const SequencerModule = FModuleManager::LoadModulePtr<ISequencerModule>(TEXT("Sequencer")))
22   Записывает в SequencerCreatedHandle значение SequencerModule->RegisterOnSequencerCreated( FOnSequencerCreated::FDelegate::CreateRaw(this, &FCinematicSequenceNavigatorModule::OnSequencerCreated))
```

<a id="sym-226670"></a>

## FCinematicSequenceNavigatorModule::ShutdownModule

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicSequenceNavigatorModule.cpp, строка 27 · function

```
void FCinematicSequenceNavigatorModule::ShutdownModule()
```

AST · строки 27–36

```
29 Если (ISequencerModule* const SequencerModule = FModuleManager::LoadModulePtr<ISequencerModule>(TEXT("Sequencer")))
31   Вызывает SequencerModule->UnregisterOnSequencerCreated(SequencerCreatedHandle)
32   Вызывает SequencerCreatedHandle.Reset()
35 Вызывает FCinematicSequenceNavigatorCommands::Unregister()
```

<a id="sym-226671"></a>

## FCinematicSequenceNavigatorModule::OnSequencerCreated

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicSequenceNavigatorModule.cpp, строка 38 · function

```
void FCinematicSequenceNavigatorModule::OnSequencerCreated(const TSharedRef<ISequencer> InSequencer)
```

AST · строки 38–58

```
40 Объявляет — const FName ToolId = FNavigationToolExtender::GetToolInstanceId(*InSequencer);
42 Объявляет — const TSharedPtr<FNavigationToolProvider> FoundProvider = FNavigationToolExtender::FindToolProvider(ToolId , FCinematicNavigationToolProvider::Identifier);
44 Если (!FoundProvider.IsValid())
46   Записывает в NavigationToolProvider значение MakeShared<FCinematicNavigationToolProvider>(InSequencer)
47   Если (NavigationToolProvider->IsSequenceSupported(InSequencer->GetRootMovieSceneSequence()))
49     Вызывает FNavigationToolExtender::RegisterToolProvider(InSequencer, NavigationToolProvider.ToSharedRef())
51   Иначе
53     Вызывает NavigationToolProvider.Reset()
57 Записывает в SequencerClosedHandle значение InSequencer->OnCloseEvent().AddRaw(this, &FCinematicSequenceNavigatorModule::OnSequencerClosed)
```

<a id="sym-226672"></a>

## FCinematicSequenceNavigatorModule::OnSequencerClosed

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicSequenceNavigatorModule.cpp, строка 60 · function

```
void FCinematicSequenceNavigatorModule::OnSequencerClosed(const TSharedRef<ISequencer> InSequencer)
```

AST · строки 60–74

```
62 Если (!NavigationToolProvider.IsValid())
64   Завершает вызов без значения
67 Объявляет — const FName ToolId = FNavigationToolExtender::GetToolInstanceId(*InSequencer);
69 Если (FNavigationToolExtender::UnregisterToolProvider(ToolId, NavigationToolProvider->GetIdentifier()))
71   Вызывает NavigationToolProvider.Reset()
72   Вызывает SequencerClosedHandle.Reset()
```

<a id="sym-226673"></a>

## FCinematicSequenceNavigatorModule::StartupModule

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicSequenceNavigatorModule.h, строка 20 · prototype

```
void FCinematicSequenceNavigatorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0227.md#sym-226669)

Комментарий исходника

```
~ Begin IModuleInterface
```

<a id="sym-226674"></a>

## FCinematicSequenceNavigatorModule::ShutdownModule

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicSequenceNavigatorModule.h, строка 21 · prototype

```
void FCinematicSequenceNavigatorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0227.md#sym-226670)

<a id="sym-226675"></a>

## FCinematicSequenceNavigatorModule::OnSequencerCreated

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicSequenceNavigatorModule.h, строка 25 · prototype

```
void FCinematicSequenceNavigatorModule::OnSequencerCreated(const TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0227.md#sym-226671)

<a id="sym-226676"></a>

## FCinematicSequenceNavigatorModule::OnSequencerClosed

Plugins/Experimental/CinematicSequenceNavigator/Source/CinematicSequenceNavigator/Private/CinematicSequenceNavigatorModule.h, строка 26 · prototype

```
void FCinematicSequenceNavigatorModule::OnSequencerClosed(const TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0227.md#sym-226672)

<a id="sym-226677"></a>

## FCPPRichTextSyntaxHighlighterTextLayoutMarshaller::Create

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CPPRichTextSyntaxHighlighterTextLayoutMarshaller.cpp, строка 166 · function

```
TSharedRef<FCPPRichTextSyntaxHighlighterTextLayoutMarshaller> FCPPRichTextSyntaxHighlighterTextLayoutMarshaller::Create(const FSyntaxTextStyle & InSyntaxTextStyle)
```

AST · строки 166–189

```
168 Объявляет — TArray<FSyntaxTokenizer::FRule> TokenizerRules;
171 Перебор — for(const auto& Operator : Operators)
173   Вызывает TokenizerRules.Emplace(FSyntaxTokenizer::FRule(Operator))
177 Перебор — for(const auto& Keyword : Keywords)
179   Вызывает TokenizerRules.Emplace(FSyntaxTokenizer::FRule(Keyword))
183 Перебор — for(const auto& PreProcessorKeyword : PreProcessorKeywords)
185   Вызывает TokenizerRules.Emplace(FSyntaxTokenizer::FRule(PreProcessorKeyword))
188 Возвращает MakeShareable(new FCPPRichTextSyntaxHighlighterTextLayoutMarshaller(FSyntaxTokenizer::Create(TokenizerRules), InSyntaxTextStyle))
```

<a id="sym-226678"></a>

## FCPPRichTextSyntaxHighlighterTextLayoutMarshaller::~FCPPRichTextSyntaxHighlighterTextLayoutMarshaller

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CPPRichTextSyntaxHighlighterTextLayoutMarshaller.cpp, строка 191 · function

```
FCPPRichTextSyntaxHighlighterTextLayoutMarshaller::~FCPPRichTextSyntaxHighlighterTextLayoutMarshaller()
```

AST · строки 191–194

```
192 Пустое тело функции.
```

<a id="sym-226679"></a>

## FCPPRichTextSyntaxHighlighterTextLayoutMarshaller::ParseTokens

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CPPRichTextSyntaxHighlighterTextLayoutMarshaller.cpp, строка 196 · function

```
void FCPPRichTextSyntaxHighlighterTextLayoutMarshaller::ParseTokens(const FString & SourceString,FTextLayout & TargetTextLayout,TArray<ISyntaxTokenizer::FTokenizedLine> TokenizedLines)
```

AST · строки 196–343

```
198 Операция — enum class EParseState : uint8 { None, LookingForString, LookingForCharacter, LookingForSingleLineComment, LookingForMultiLineComment, }
207 Объявляет — TArray<FTextLayout::FNewLineData> LinesToAdd;
208 Вызывает LinesToAdd.Reserve(TokenizedLines.Num())
211 Объявляет — EParseState ParseState = EParseState::None;
212 Перебор — for(const ISyntaxTokenizer::FTokenizedLine& TokenizedLine : TokenizedLines)
214   Объявляет — TSharedRef<FString> ModelString = MakeShareable(new FString());
215   Объявляет — TArray< TSharedRef< IRun > > Runs;
217   Если (ParseState == EParseState::LookingForSingleLineComment)
219     Записывает в ParseState значение EParseState::None
222   Перебор — for(const ISyntaxTokenizer::FToken& Token : TokenizedLine.Tokens)
224     Объявляет — const FString TokenText = SourceString.Mid(Token.Range.BeginIndex, Token.Range.Len());
226     Объявляет — const FTextRange ModelRange(ModelString->Len(), ModelString->Len() + TokenText.Len());
227     Вызывает ModelString->Append(TokenText)
229     Объявляет — FRunInfo RunInfo(TEXT("SyntaxHighlight.CPP.Normal"));
230     Объявляет — FTextBlockStyle TextBlockStyle = SyntaxTextStyle.NormalTextStyle;
232     Объявляет — const bool bIsWhitespace = FString(TokenText).TrimEnd().IsEmpty();
233     Если (!bIsWhitespace)
235       Объявляет — bool bHasMatchedSyntax = false;
236       Если (Token.Type == ISyntaxTokenizer::ETokenType::Syntax)
238         Если (ParseState == EParseState::None && TokenText == TEXT("\""))
240           Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.CPP.String")
241           Записывает в TextBlockStyle значение SyntaxTextStyle.StringTextStyle
242           Записывает в ParseState значение EParseState::LookingForString
243           Записывает в bHasMatchedSyntax значение true
245         Иначе
245           Если (ParseState == EParseState::LookingForString && TokenText == TEXT("\""))
247             Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.CPP.Normal")
248             Записывает в TextBlockStyle значение SyntaxTextStyle.StringTextStyle
249             Записывает в ParseState значение EParseState::None
251           Иначе
251             Если (ParseState == EParseState::None && TokenText == TEXT("\'"))
253               Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.CPP.String")
254               Записывает в TextBlockStyle значение SyntaxTextStyle.StringTextStyle
255               Записывает в ParseState значение EParseState::LookingForCharacter
256               Записывает в bHasMatchedSyntax значение true
258             Иначе
258               Если (ParseState == EParseState::LookingForCharacter && TokenText == TEXT("\'"))
260                 Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.CPP.Normal")
261                 Записывает в TextBlockStyle значение SyntaxTextStyle.StringTextStyle
262                 Записывает в ParseState значение EParseState::None
264               Иначе
264                 Если (ParseState == EParseState::None && TokenText.StartsWith(TEXT("#")))
266                   Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.CPP.PreProcessorKeyword")
267                   Записывает в TextBlockStyle значение SyntaxTextStyle.PreProcessorKeywordTextStyle
268                   Записывает в ParseState значение EParseState::None
270                 Иначе
270                   Если (ParseState == EParseState::None && TokenText == TEXT("//"))
272                     Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.CPP.Comment")
273                     Записывает в TextBlockStyle значение SyntaxTextStyle.CommentTextStyle
274                     Записывает в ParseState значение EParseState::LookingForSingleLineComment
276                   Иначе
276                     Если (ParseState == EParseState::None && TokenText == TEXT("/*"))
278                       Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.CPP.Comment")
279                       Записывает в TextBlockStyle значение SyntaxTextStyle.CommentTextStyle
280                       Записывает в ParseState значение EParseState::LookingForMultiLineComment
282                     Иначе
282                       Если (ParseState == EParseState::LookingForMultiLineComment && TokenText == TEXT("*/"))
284                         Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.CPP.Comment")
285                         Записывает в TextBlockStyle значение SyntaxTextStyle.CommentTextStyle
286                         Записывает в ParseState значение EParseState::None
288                       Иначе
288                         Если (ParseState == EParseState::None && TChar<WIDECHAR>::IsAlpha(TokenText[0]))
290                           Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.CPP.Keyword")
291                           Записывает в TextBlockStyle значение SyntaxTextStyle.KeywordTextStyle
292                           Записывает в ParseState значение EParseState::None
294                         Иначе
294                           Если (ParseState == EParseState::None && !TChar<WIDECHAR>::IsAlpha(TokenText[0]))
296                             Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.CPP.Operator")
297                             Записывает в TextBlockStyle значение SyntaxTextStyle.OperatorTextStyle
298                             Записывает в ParseState значение EParseState::None
304       Если (Token.Type == ISyntaxTokenizer::ETokenType::Literal || !bHasMatchedSyntax)
306         Если (ParseState == EParseState::LookingForString)
308           Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.CPP.String")
309           Записывает в TextBlockStyle значение SyntaxTextStyle.StringTextStyle
311         Иначе
311           Если (ParseState == EParseState::LookingForCharacter)
313             Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.CPP.String")
314             Записывает в TextBlockStyle значение SyntaxTextStyle.StringTextStyle
316           Иначе
316             Если (ParseState == EParseState::LookingForSingleLineComment)
318               Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.CPP.Comment")
319               Записывает в TextBlockStyle значение SyntaxTextStyle.CommentTextStyle
321             Иначе
321               Если (ParseState == EParseState::LookingForMultiLineComment)
323                 Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.CPP.Comment")
324                 Записывает в TextBlockStyle значение SyntaxTextStyle.CommentTextStyle
328       Объявляет — TSharedRef< ISlateRun > Run = FSlateTextRun::Create(RunInfo, ModelString, TextBlockStyle, ModelRange);
329       Вызывает Runs.Add(Run)
331     Иначе
333       Записывает в RunInfo.Name значение TEXT("SyntaxHighlight.CPP.WhiteSpace")
334       Объявляет — TSharedRef< ISlateRun > Run = FWhiteSpaceTextRun::Create(RunInfo, ModelString, TextBlockStyle, ModelRange, 4);
335       Вызывает Runs.Add(Run)
339   Вызывает LinesToAdd.Emplace(MoveTemp(ModelString), MoveTemp(Runs))
342 Вызывает TargetTextLayout.AddLines(LinesToAdd)
```

<a id="sym-226680"></a>

## FCPPRichTextSyntaxHighlighterTextLayoutMarshaller::FCPPRichTextSyntaxHighlighterTextLayoutMarshaller

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CPPRichTextSyntaxHighlighterTextLayoutMarshaller.cpp, строка 345 · function

```
FCPPRichTextSyntaxHighlighterTextLayoutMarshaller::FCPPRichTextSyntaxHighlighterTextLayoutMarshaller(TSharedPtr<ISyntaxTokenizer> InTokenizer,const FSyntaxTextStyle & InSyntaxTextStyle)
```

AST · строки 345–349

```
346 Инициализирует — : FSyntaxHighlighterTextLayoutMarshaller(MoveTemp(InTokenizer)) , SyntaxTextStyle(InSyntaxTextStyle)
348 Пустое тело функции.
```

<a id="sym-226681"></a>

## FCPPRichTextSyntaxHighlighterTextLayoutMarshaller::FSyntaxTextStyle::FSyntaxTextStyle

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CPPRichTextSyntaxHighlighterTextLayoutMarshaller.h, строка 18 · function

```
FCPPRichTextSyntaxHighlighterTextLayoutMarshaller::FSyntaxTextStyle::FSyntaxTextStyle()
```

AST · строки 18–27

```
19 Инициализирует — : NormalTextStyle(FCodeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.CPP.Normal")) , OperatorTextStyle(FCodeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.CPP.Operator")) , KeywordTextStyle(FCodeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.CPP.Keyword")) , StringTextStyle(FCodeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.CPP.String")) , NumberTextStyle(FCodeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.CPP.Number")) , CommentTextStyle(FCodeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.CPP.Comment")) , PreProcessorKeywordTextStyle(FCodeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("SyntaxHighlight.CPP.PreProcessorKeyword"))
26 Пустое тело функции.
```

<a id="sym-226682"></a>

## FCPPRichTextSyntaxHighlighterTextLayoutMarshaller::FSyntaxTextStyle::FSyntaxTextStyle

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CPPRichTextSyntaxHighlighterTextLayoutMarshaller.h, строка 29 · function

```
FCPPRichTextSyntaxHighlighterTextLayoutMarshaller::FSyntaxTextStyle::FSyntaxTextStyle(const FTextBlockStyle & InNormalTextStyle,const FTextBlockStyle & InOperatorTextStyle,const FTextBlockStyle & InKeywordTextStyle,const FTextBlockStyle & InStringTextStyle,const FTextBlockStyle & InNumberTextStyle,const FTextBlockStyle & InCommentTextStyle,const FTextBlockStyle & InPreProcessorKeywordTextStyle)
```

AST · строки 29–38

```
30 Инициализирует — : NormalTextStyle(InNormalTextStyle) , OperatorTextStyle(InOperatorTextStyle) , KeywordTextStyle(InKeywordTextStyle) , StringTextStyle(InStringTextStyle) , NumberTextStyle(InNumberTextStyle) , CommentTextStyle(InCommentTextStyle) , PreProcessorKeywordTextStyle(InPreProcessorKeywordTextStyle)
37 Пустое тело функции.
```

<a id="sym-226683"></a>

## FCPPRichTextSyntaxHighlighterTextLayoutMarshaller::Create

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CPPRichTextSyntaxHighlighterTextLayoutMarshaller.h, строка 49 · prototype

```
TSharedRef<FCPPRichTextSyntaxHighlighterTextLayoutMarshaller> FCPPRichTextSyntaxHighlighterTextLayoutMarshaller::Create(const FSyntaxTextStyle & InSyntaxTextStyle)
```

[Разбор связанной реализации](symbols-0227.md#sym-226677)

<a id="sym-226684"></a>

## FCPPRichTextSyntaxHighlighterTextLayoutMarshaller::~FCPPRichTextSyntaxHighlighterTextLayoutMarshaller

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CPPRichTextSyntaxHighlighterTextLayoutMarshaller.h, строка 51 · prototype

```
FCPPRichTextSyntaxHighlighterTextLayoutMarshaller::~FCPPRichTextSyntaxHighlighterTextLayoutMarshaller()
```

[Разбор связанной реализации](symbols-0227.md#sym-226678)

<a id="sym-226685"></a>

## FCPPRichTextSyntaxHighlighterTextLayoutMarshaller::ParseTokens

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CPPRichTextSyntaxHighlighterTextLayoutMarshaller.h, строка 55 · prototype

```
void FCPPRichTextSyntaxHighlighterTextLayoutMarshaller::ParseTokens(const FString & SourceString,FTextLayout & TargetTextLayout,TArray<ISyntaxTokenizer::FTokenizedLine> TokenizedLines)
```

[Разбор связанной реализации](symbols-0227.md#sym-226679)

<a id="sym-226686"></a>

## FCPPRichTextSyntaxHighlighterTextLayoutMarshaller::FCPPRichTextSyntaxHighlighterTextLayoutMarshaller

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CPPRichTextSyntaxHighlighterTextLayoutMarshaller.h, строка 57 · prototype

```
FCPPRichTextSyntaxHighlighterTextLayoutMarshaller::FCPPRichTextSyntaxHighlighterTextLayoutMarshaller(TSharedPtr<ISyntaxTokenizer> InTokenizer,const FSyntaxTextStyle & InSyntaxTextStyle)
```

[Разбор связанной реализации](symbols-0227.md#sym-226680)

<a id="sym-226687"></a>

## FCodeAssetTypeActions::GetName

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeAssetTypeActions.cpp, строка 11 · function

```
FText FCodeAssetTypeActions::GetName() const
```

Возвращает результат LOCTEXT с аргументами "CodeProjectActionsName", "Code Project". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("CodeProjectActionsName", "Code Project")
```

<a id="sym-226688"></a>

## FCodeAssetTypeActions::GetTypeColor

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeAssetTypeActions.cpp, строка 16 · function

```
FColor FCodeAssetTypeActions::GetTypeColor() const
```

Возвращает результат FColor с аргументами 255, 255, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает FColor(255, 255, 0)
```

<a id="sym-226689"></a>

## FCodeAssetTypeActions::GetSupportedClass

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeAssetTypeActions.cpp, строка 21 · function

```
UClass * FCodeAssetTypeActions::GetSupportedClass() const
```

Возвращает результат UCodeProject::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает UCodeProject::StaticClass()
```

<a id="sym-226690"></a>

## FCodeAssetTypeActions::OpenAssetEditor

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeAssetTypeActions.cpp, строка 26 · function

```
void FCodeAssetTypeActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor)
```

AST · строки 26–38

```
28 Объявляет — EToolkitMode::Type Mode = EditWithinLevelEditor.IsValid() ? EToolkitMode::WorldCentric : EToolkitMode::Standalone;
30 Цикл — for (auto ObjIt = InObjects.CreateConstIterator(); ObjIt; ++ObjIt)
32   Если (UCodeProject* CodeProject = Cast<UCodeProject>(*ObjIt))
34     Объявляет — TSharedRef<FCodeProjectEditor> NewCodeProjectEditor(new FCodeProjectEditor());
35     Вызывает NewCodeProjectEditor->InitCodeEditor(Mode, EditWithinLevelEditor, CodeProject)
```

<a id="sym-226691"></a>

## FCodeAssetTypeActions::GetCategories

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeAssetTypeActions.cpp, строка 40 · function

```
uint32 FCodeAssetTypeActions::GetCategories()
```

AST · строки 40–43

```
42 Возвращает EAssetTypeCategories::Misc
```

<a id="sym-226692"></a>

## FCodeAssetTypeActions::GetName

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeAssetTypeActions.h, строка 11 · prototype

```
FText FCodeAssetTypeActions::GetName() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226687)

Комментарий исходника

```
IAssetTypeActions interface
```

<a id="sym-226693"></a>

## FCodeAssetTypeActions::GetTypeColor

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeAssetTypeActions.h, строка 12 · prototype

```
FColor FCodeAssetTypeActions::GetTypeColor() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226688)

<a id="sym-226694"></a>

## FCodeAssetTypeActions::GetSupportedClass

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeAssetTypeActions.h, строка 13 · prototype

```
UClass * FCodeAssetTypeActions::GetSupportedClass() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226689)

<a id="sym-226695"></a>

## FCodeAssetTypeActions::OpenAssetEditor

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeAssetTypeActions.h, строка 14 · prototype

```
void FCodeAssetTypeActions::OpenAssetEditor(const TArray<UObject * > & InObjects,TSharedPtr<class IToolkitHost> EditWithinLevelEditor=TSharedPtr<IToolkitHost> ())
```

[Разбор связанной реализации](symbols-0227.md#sym-226690)

<a id="sym-226696"></a>

## FCodeAssetTypeActions::GetCategories

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeAssetTypeActions.h, строка 15 · prototype

```
uint32 FCodeAssetTypeActions::GetCategories()
```

[Разбор связанной реализации](symbols-0227.md#sym-226691)

<a id="sym-226697"></a>

## FCodeEditor::SpawnCodeEditorTab

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeEditor.cpp, строка 19 · function

```
TSharedRef<SDockTab> FCodeEditor::SpawnCodeEditorTab(const FSpawnTabArgs & TabArgs)
```

AST · строки 19–25

```
21 Объявляет — TSharedRef<FCodeProjectEditor> NewCodeProjectEditor(new FCodeProjectEditor());
22 Вызывает NewCodeProjectEditor->InitCodeEditor(EToolkitMode::Standalone, TSharedPtr<class IToolkitHost>(), GetMutableDefault<UCodeProject>())
24 Возвращает FGlobalTabmanager::Get()->GetMajorTabForTabManager(NewCodeProjectEditor->GetTabManager().ToSharedRef()).ToSharedRef()
```

<a id="sym-226698"></a>

## FCodeEditor::OpenCodeEditor

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeEditor.cpp, строка 27 · function

```
void FCodeEditor::OpenCodeEditor()
```

AST · строки 27–30

```
29 Вызывает SpawnCodeEditorTab(FSpawnTabArgs(TSharedPtr<SWindow>(), FTabId()))
```

<a id="sym-226699"></a>

## FCodeEditor::OnPostEngineInit

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeEditor.cpp, строка 34 · function

```
void FCodeEditor::OnPostEngineInit()
```

AST · строки 34–56

```
36 Если (UToolMenus::IsToolMenuUIEnabled())
38   Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("LevelEditor.MainMenu.Tools");
39   Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection("FileProject");
41   Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
43   Объявляет — FToolMenuEntry& MenuEntry = Section.AddMenuEntry( "EditSourceCode", LOCTEXT("CodeEditorTabTitle", "Edit Source Code"), LOCTEXT("CodeEditorTooltipText", "Open the Code Editor tab."), FSlateIcon(FCodeEditorStyle::Get().GetStyleSetName(), "CodeEditor.TabIcon"), FUIAction ( FExecuteAction::CreateStatic(&FCodeEditor::OpenCodeEditor) ) );
53   Записывает в MenuEntry.InsertPosition значение FToolMenuInsert(NAME_None, EToolMenuInsertType::First)
```

<a id="sym-226700"></a>

## FCodeEditor::StartupModule

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeEditor.cpp, строка 59 · function

```
void FCodeEditor::StartupModule()
```

AST · строки 59–70

```
61 Вызывает FCodeEditorStyle::Initialize()
64 Вызывает FGlobalTabmanager::Get()->RegisterTabSpawner( CodeEditorTabName, FOnSpawnTab::CreateStatic( &FCodeEditor::SpawnCodeEditorTab ) ) .SetDisplayName( LOCTEXT( "CodeEditorTabTitle", "Edit Source Code" ) ) .SetTooltipText( LOCTEXT( "CodeEditorTooltipText", "Open the Code Editor tab." ) ) .SetIcon(FSlateIcon(FCodeEditorStyle::Get().GetStyleSetName(), "CodeEditor.TabIcon"))
69 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FCodeEditor::OnPostEngineInit)
```

<a id="sym-226701"></a>

## FCodeEditor::ShutdownModule

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeEditor.cpp, строка 72 · function

```
void FCodeEditor::ShutdownModule()
```

AST · строки 72–81

```
75 Вызывает FGlobalTabmanager::Get()->UnregisterTabSpawner( CodeEditorTabName )
77 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
78 Вызывает UToolMenus::UnregisterOwner(this)
80 Вызывает FCodeEditorStyle::Shutdown()
```

<a id="sym-226702"></a>

## UCodeEditorCustomization::UCodeEditorCustomization

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeEditorCustomization.cpp, строка 5 · function

```
UCodeEditorCustomization::UCodeEditorCustomization(const FObjectInitializer & ObjectInitializer)
```

AST · строки 5–8

```
6 Инициализирует — : Super(ObjectInitializer)
7 Пустое тело функции.
```

<a id="sym-226703"></a>

## UCodeEditorCustomization::GetControl

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeEditorCustomization.cpp, строка 10 · function

```
const FCodeEditorControlCustomization & UCodeEditorCustomization::GetControl(const FName & ControlCustomizationName)
```

Границы Ctags · строки 10–15

```
12 Объявляет — static FCodeEditorControlCustomization Default;
14 Возвращает Default
```

<a id="sym-226704"></a>

## UCodeEditorCustomization::GetText

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeEditorCustomization.cpp, строка 17 · function

```
const FCodeEditorTextCustomization & UCodeEditorCustomization::GetText(const FName & TextCustomizationName)
```

Границы Ctags · строки 17–22

```
19 Объявляет — static FCodeEditorTextCustomization Default;
21 Возвращает Default
```

<a id="sym-226705"></a>

## FCodeEditorTextCustomization::FCodeEditorTextCustomization

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeEditorCustomization.h, строка 12 · function

```
GENERATED_USTRUCT_BODY () FCodeEditorTextCustomization::FCodeEditorTextCustomization()
```

AST · строки 12–16

```
13 Инициализирует — : Font("") , Color(0.0f, 0.0f, 0.0f, 1.0f)
15 Пустое тело функции.
```

<a id="sym-226706"></a>

## FCodeEditorControlCustomization::FCodeEditorControlCustomization

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeEditorCustomization.h, строка 30 · function

```
GENERATED_USTRUCT_BODY () FCodeEditorControlCustomization::FCodeEditorControlCustomization()
```

AST · строки 30–33

```
31 Инициализирует — : Color(0.0f, 0.0f, 0.0f, 1.0f)
32 Пустое тело функции.
```

<a id="sym-226707"></a>

## UCodeEditorCustomization::GetControl

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeEditorCustomization.h, строка 44 · prototype

```
const FCodeEditorControlCustomization & UCodeEditorCustomization::GetControl(const FName & ControlCustomizationName)
```

[Разбор связанной реализации](symbols-0227.md#sym-226703)

<a id="sym-226708"></a>

## UCodeEditorCustomization::GetText

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeEditorCustomization.h, строка 46 · prototype

```
const FCodeEditorTextCustomization & UCodeEditorCustomization::GetText(const FName & TextCustomizationName)
```

[Разбор связанной реализации](symbols-0227.md#sym-226704)

<a id="sym-226709"></a>

## FCodeEditorStyle::Initialize

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeEditorStyle.cpp, строка 37 · function

```
void FCodeEditorStyle::Initialize()
```

AST · строки 37–104

```
40 Если ( StyleSet.IsValid() )
42   Завершает вызов без значения
45 Записывает в StyleSet значение MakeShareable(new FSlateStyleSet("CodeEditor") )
47 Вызывает StyleSet->SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Experimental/CodeEditor/Resources"))
51 Вызывает StyleSet->Set("CodeEditor.TabIcon", new IMAGE_BRUSH("UI/CodeEditor_16x", Icon16x16))
53 Вызывает StyleSet->Set("CodeEditor.Save", new IMAGE_BRUSH("UI/Save_40x", Icon40x40))
54 Вызывает StyleSet->Set("CodeEditor.Save.Small", new IMAGE_BRUSH("UI/Save_40x", Icon16x16))
55 Вызывает StyleSet->Set("CodeEditor.SaveAll", new IMAGE_BRUSH("UI/SaveAll_40x", Icon40x40))
56 Вызывает StyleSet->Set("CodeEditor.SaveAll.Small", new IMAGE_BRUSH("UI/SaveAll_40x", Icon16x16))
59 Объявляет — const FSlateFontInfo Consolas10 = DEFAULT_FONT("Mono", 9);
61 Объявляет — const FTextBlockStyle NormalText = FTextBlockStyle() .SetFont(Consolas10) .SetColorAndOpacity(FLinearColor::White) .SetShadowOffset(FVector2D::ZeroVector) .SetShadowColorAndOpacity(FLinearColor::Black) .SetHighlightColor(FLinearColor(0.02f, 0.3f, 0.0f)) .SetHighlightShape(BOX_BRUSH("UI/TextBlockHighlightShape", FMargin(3.f / 8.f)));
71 Вызывает StyleSet->Set("TextEditor.NormalText", NormalText)
73 Вызывает StyleSet->Set("SyntaxHighlight.CPP.Normal", FTextBlockStyle(NormalText).SetColorAndOpacity(FLinearColor(FColor(0xffdfd706))))
74 Вызывает StyleSet->Set("SyntaxHighlight.CPP.Operator", FTextBlockStyle(NormalText).SetColorAndOpacity(FLinearColor(FColor(0xffcfcfcf))))
75 Вызывает StyleSet->Set("SyntaxHighlight.CPP.Keyword", FTextBlockStyle(NormalText).SetColorAndOpacity(FLinearColor(FColor(0xff006ab4))))
76 Вызывает StyleSet->Set("SyntaxHighlight.CPP.String", FTextBlockStyle(NormalText).SetColorAndOpacity(FLinearColor(FColor(0xff9e4a1e))))
77 Вызывает StyleSet->Set("SyntaxHighlight.CPP.Number", FTextBlockStyle(NormalText).SetColorAndOpacity(FLinearColor(FColor(0xff6db3a8))))
78 Вызывает StyleSet->Set("SyntaxHighlight.CPP.Comment", FTextBlockStyle(NormalText).SetColorAndOpacity(FLinearColor(FColor(0xff57a64a))))
79 Вызывает StyleSet->Set("SyntaxHighlight.CPP.PreProcessorKeyword", FTextBlockStyle(NormalText).SetColorAndOpacity(FLinearColor(FColor(0xffcfcfcf))))
81 Вызывает StyleSet->Set("TextEditor.Border", new BOX_BRUSH("UI/TextEditorBorder", FMargin(4.0f/16.0f), FLinearColor(0.02f,0.02f,0.02f,1)))
83 Объявляет — const FEditableTextBoxStyle EditableTextBoxStyle = FEditableTextBoxStyle() .SetTextStyle(NormalText) .SetBackgroundImageNormal( FSlateNoResource() ) .SetBackgroundImageHovered( FSlateNoResource() ) .SetBackgroundImageFocused( FSlateNoResource() ) .SetBackgroundImageReadOnly( FSlateNoResource() );
90 Вызывает StyleSet->Set("TextEditor.EditableTextBox", EditableTextBoxStyle)
95 Вызывает StyleSet->Set("ProjectEditor.Border", new BOX_BRUSH("UI/TextEditorBorder", FMargin(4.0f/16.0f), FLinearColor(0.048f,0.048f,0.048f,1)))
97 Вызывает StyleSet->Set("ProjectEditor.Icon.Project", new IMAGE_BRUSH("UI/FolderClosed", Icon16x16, FLinearColor(0.25f,0.25f,0.25f,1)))
98 Вызывает StyleSet->Set("ProjectEditor.Icon.Folder", new IMAGE_BRUSH("UI/FolderClosed", Icon16x16, FLinearColor(0.25f,0.25f,0.25f,1)))
99 Вызывает StyleSet->Set("ProjectEditor.Icon.File", new IMAGE_BRUSH("UI/GenericFile", Icon16x16))
100 Вызывает StyleSet->Set("ProjectEditor.Icon.GenericFile", new IMAGE_BRUSH("UI/GenericFile", Icon16x16))
103 Вызывает FSlateStyleRegistry::RegisterSlateStyle( *StyleSet.Get() )
```

<a id="sym-226710"></a>

## FCodeEditorStyle::Shutdown

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeEditorStyle.cpp, строка 108 · function

```
void FCodeEditorStyle::Shutdown()
```

AST · строки 108–116

```
110 Если ( StyleSet.IsValid() )
112   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle( *StyleSet.Get() )
113   Вызывает ensure( StyleSet.IsUnique() )
114   Вызывает StyleSet.Reset()
```

<a id="sym-226711"></a>

## FCodeEditorStyle::Get

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeEditorStyle.cpp, строка 118 · function

```
const ISlateStyle & FCodeEditorStyle::Get()
```

Границы Ctags · строки 118–121

```
120 Возвращает *( StyleSet.Get() )
```

<a id="sym-226712"></a>

## FCodeEditorStyle::GetStyleSetName

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeEditorStyle.cpp, строка 123 · function

```
const FName & FCodeEditorStyle::GetStyleSetName()
```

Возвращает результат StyleSet->GetStyleSetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 123–126

```
125 Возвращает StyleSet->GetStyleSetName()
```

<a id="sym-226713"></a>

## FCodeEditorStyle::Initialize

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeEditorStyle.h, строка 13 · prototype

```
void FCodeEditorStyle::Initialize()
```

[Разбор связанной реализации](symbols-0227.md#sym-226709)

<a id="sym-226714"></a>

## FCodeEditorStyle::Shutdown

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeEditorStyle.h, строка 14 · prototype

```
void FCodeEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0227.md#sym-226710)

<a id="sym-226715"></a>

## FCodeEditorStyle::Get

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeEditorStyle.h, строка 16 · prototype

```
const ISlateStyle & FCodeEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0227.md#sym-226711)

<a id="sym-226716"></a>

## FCodeEditorStyle::GetStyleSetName

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeEditorStyle.h, строка 18 · prototype

```
const FName & FCodeEditorStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0227.md#sym-226712)

<a id="sym-226717"></a>

## UCodeProject::UCodeProject

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProject.cpp, строка 7 · function

```
UCodeProject::UCodeProject(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в Path значение FPaths::GameSourceDir()
```

<a id="sym-226718"></a>

## FCodeTabSummoner::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 39 · prototype

```
FCodeTabSummoner::DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<SWidget>,FOnCreateCodeEditorWidget,TSharedRef<FTabInfo>,UCodeProjectItem *)
```

Явное объявление · строки 39–39

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOnCreateCodeEditorWidget,TSharedRef<FTabInfo>,UCodeProjectItem *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-226719"></a>

## FCodeTabSummoner::FCodeTabSummoner

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 42 · function

```
FCodeTabSummoner::FCodeTabSummoner(TSharedPtr<class FCodeProjectEditor> InCodeProjectEditorPtr,FOnCreateCodeEditorWidget CreateCodeEditorWidgetCallback)
```

AST · строки 42–47

```
43 Инициализирует — : FDocumentTabFactoryForObjects<UCodeProjectItem>(CodeEditorTabs::CodeViewID, InCodeProjectEditorPtr) , CodeProjectEditorPtr(InCodeProjectEditorPtr) , OnCreateCodeEditorWidget(CreateCodeEditorWidgetCallback)
46 Пустое тело функции.
```

<a id="sym-226720"></a>

## FCodeTabSummoner::OnTabActivated

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 49 · function

```
void FCodeTabSummoner::OnTabActivated(TSharedPtr<SDockTab> Tab) const
```

AST · строки 49–53

```
51 Объявляет — TSharedRef<SCodeEditor> CodeEditor = StaticCastSharedRef<SCodeEditor>(Tab->GetContent());
```

<a id="sym-226721"></a>

## FCodeTabSummoner::OnTabRefreshed

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 55 · function

```
void FCodeTabSummoner::OnTabRefreshed(TSharedPtr<SDockTab> Tab) const
```

AST · строки 55–59

```
57 Объявляет — TSharedRef<SCodeEditor> GraphEditor = StaticCastSharedRef<SCodeEditor>(Tab->GetContent());
```

<a id="sym-226722"></a>

## FCodeTabSummoner::SaveState

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 61 · function

```
void FCodeTabSummoner::SaveState(TSharedPtr<SDockTab> Tab,TSharedPtr<FTabPayload> Payload) const
```

AST · строки 61–67

```
63 Объявляет — TSharedRef<SCodeEditor> GraphEditor = StaticCastSharedRef<SCodeEditor>(Tab->GetContent());
```

<a id="sym-226723"></a>

## FCodeTabSummoner::ConstructTabNameForObject

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 70 · function

```
TAttribute<FText> FCodeTabSummoner::ConstructTabNameForObject(UCodeProjectItem * DocumentID) const
```

Возвращает результат FText::FromString с аргументами DocumentID->Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает FText::FromString(DocumentID->Name)
```

<a id="sym-226724"></a>

## FCodeTabSummoner::CreateTabBodyForObject

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 75 · function

```
TSharedRef<SWidget> FCodeTabSummoner::CreateTabBodyForObject(const FWorkflowTabSpawnInfo & Info,UCodeProjectItem * DocumentID) const
```

AST · строки 75–79

```
77 Вызывает check(Info.TabInfo.IsValid())
78 Возвращает OnCreateCodeEditorWidget.Execute(Info.TabInfo.ToSharedRef(), DocumentID)
```

<a id="sym-226725"></a>

## FCodeTabSummoner::GetTabIconForObject

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 81 · function

```
const FSlateBrush * FCodeTabSummoner::GetTabIconForObject(const FWorkflowTabSpawnInfo & Info,UCodeProjectItem * DocumentID) const
```

AST · строки 81–84

```
83 Возвращает FCodeEditorStyle::Get().GetBrush("ProjectEditor.Icon.File")
```

<a id="sym-226726"></a>

## FProjectViewSummoner::FProjectViewSummoner

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 100 · function

```
FProjectViewSummoner::FProjectViewSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

AST · строки 100–109

```
101 Инициализирует — : FWorkflowTabFactory(CodeEditorTabs::ProjectViewID, InHostingApp)
103 Записывает в TabLabel значение LOCTEXT("ProjectTabLabel", "Project")
105 Записывает в bIsSingleton значение true
107 Записывает в ViewMenuDescription значение LOCTEXT("ProjectTabMenu_Description", "Project")
108 Записывает в ViewMenuTooltip значение LOCTEXT("ProjectTabMenu_ToolTip", "Shows the project panel")
```

<a id="sym-226727"></a>

## FProjectViewSummoner::CreateTabBody

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 111 · function

```
TSharedRef<SWidget> FProjectViewSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 111–115

```
113 Объявляет — TSharedPtr<FCodeProjectEditor> CodeEditorPtr = StaticCastSharedPtr<FCodeProjectEditor>(HostingApp.Pin());
114 Возвращает SNew(SCodeProjectEditor, CodeEditorPtr->GetCodeProjectBeingEdited())
```

<a id="sym-226728"></a>

## FBasicCodeEditorMode::FBasicCodeEditorMode

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 122 · prototype

```
FBasicCodeEditorMode::FBasicCodeEditorMode(TSharedPtr<class FCodeProjectEditor> InCodeEditor,FName InModeName)
```

[Разбор связанной реализации](symbols-0227.md#sym-226730)

<a id="sym-226729"></a>

## FBasicCodeEditorMode::RegisterTabFactories

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 125 · prototype

```
void FBasicCodeEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0227.md#sym-226731)

Комментарий исходника

```
FApplicationMode interface
```

<a id="sym-226730"></a>

## FBasicCodeEditorMode::FBasicCodeEditorMode

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 133 · function

```
FBasicCodeEditorMode::FBasicCodeEditorMode(TSharedPtr<class FCodeProjectEditor> InCodeEditor,FName InModeName)
```

AST · строки 133–168

```
134 Инициализирует — : FApplicationMode(InModeName)
136 Записывает в MyCodeEditor значение InCodeEditor
138 Вызывает TabFactories.RegisterFactory(MakeShareable(new FProjectViewSummoner(InCodeEditor)))
140 Записывает в TabLayout значение FTabManager::NewLayout("Standalone_CodeEditor_Layout_v1.2") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.9f) ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) ->SetHideTabWell(true) ->AddTab(CodeEditorTabs::ProjectViewID, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.8f) ->SetHideTabWell(false) ->AddTab(CodeEditorTabs::CodeViewID, ETabState::ClosedTab) ) ) )
167 Вызывает InCodeEditor->GetToolbarBuilder()->AddEditorToolbar(ToolbarExtender)
```

<a id="sym-226731"></a>

## FBasicCodeEditorMode::RegisterTabFactories

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 170 · function

```
void FBasicCodeEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 170–177

```
172 Объявляет — TSharedPtr<FCodeProjectEditor> Editor = MyCodeEditor.Pin();
174 Вызывает Editor->RegisterToolbarTab(InTabManager.ToSharedRef())
176 Вызывает Editor->PushTabFactories(TabFactories)
```

<a id="sym-226732"></a>

## FCodeProjectEditor::FCodeProjectEditor

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 179 · function

```
FCodeProjectEditor::FCodeProjectEditor()
```

AST · строки 179–181

```
180 Пустое тело функции.
```

<a id="sym-226733"></a>

## FCodeProjectEditor::RegisterTabSpawners

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 183 · function

```
void FCodeProjectEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 183–188

```
185 Вызывает DocumentManager->SetTabManager(InTabManager)
187 Вызывает FWorkflowCentricApplication::RegisterTabSpawners(InTabManager)
```

<a id="sym-226734"></a>

## FCodeProjectEditor::RegisterToolbarTab

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 190 · function

```
void FCodeProjectEditor::RegisterToolbarTab(const TSharedRef<class FTabManager> & InTabManager)
```

Передаёт управление FAssetEditorToolkit::RegisterTabSpawners с аргументами InTabManager. Сам вызов записан как отдельная инструкция.

AST · строки 190–193

```
192 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
```

<a id="sym-226735"></a>

## FCodeProjectEditor::InitCodeEditor

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 195 · function

```
void FCodeProjectEditor::InitCodeEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class UCodeProject * CodeProject)
```

AST · строки 195–231

```
197 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->CloseOtherEditors(CodeProject, this)
198 Записывает в CodeProjectBeingEdited значение CodeProject
200 Объявляет — TSharedPtr<FCodeProjectEditor> ThisPtr(SharedThis(this));
201 Если (!DocumentManager.IsValid())
203   Записывает в DocumentManager значение MakeShareable(new FDocumentTracker)
204   Вызывает DocumentManager->Initialize(ThisPtr)
207 Записывает в CodeEditor значение ThisPtr
209 Объявляет — TSharedRef<FDocumentTabFactory> GraphEditorFactory = MakeShareable(new FCodeTabSummoner(ThisPtr, FCodeTabSummoner::FOnCreateCodeEditorWidget::CreateSP(this, &FCodeProjectEditor::CreateCodeEditorWidget)));
210 Вызывает DocumentManager->RegisterDocumentFactory(GraphEditorFactory)
212 Если (!ToolbarBuilder.IsValid())
214   Записывает в ToolbarBuilder значение MakeShareable(new FCodeProjectEditorToolbar(SharedThis(this)))
217 Вызывает FCodeProjectEditorCommands::Register()
220 Вызывает InitAssetEditor(Mode, InitToolkitHost, CodeEditorAppName, FTabManager::FLayout::NullLayout, /*bCreateDefaultStandaloneMenu=*/ true, /*bCreateDefaultToolbar=*/ true, CodeProject)
222 Вызывает BindCommands()
225 Вызывает AddApplicationMode( CodeEditorModes::StandardMode, MakeShareable(new FBasicCodeEditorMode(ThisPtr, CodeEditorModes::StandardMode)))
228 Вызывает SetCurrentMode(CodeEditorModes::StandardMode)
230 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-226736"></a>

## FCodeProjectEditor::BindCommands

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 233 · function

```
void FCodeProjectEditor::BindCommands()
```

AST · строки 233–244

```
235 Вызывает ToolkitCommands->MapAction(FCodeProjectEditorCommands::Get().Save, FExecuteAction::CreateSP(this, &FCodeProjectEditor::Save_Internal), FCanExecuteAction::CreateSP(this, &FCodeProjectEditor::CanSave) )
240 Вызывает ToolkitCommands->MapAction(FCodeProjectEditorCommands::Get().SaveAll, FExecuteAction::CreateSP(this, &FCodeProjectEditor::SaveAll_Internal), FCanExecuteAction::CreateSP(this, &FCodeProjectEditor::CanSaveAll) )
```

<a id="sym-226737"></a>

## FCodeProjectEditor::OpenFileForEditing

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 246 · function

```
void FCodeProjectEditor::OpenFileForEditing(UCodeProjectItem * Item)
```

AST · строки 246–250

```
248 Объявляет — TSharedRef<FTabPayload_UObject> Payload = FTabPayload_UObject::Make(Item);
249 Вызывает DocumentManager->OpenDocument(Payload, FDocumentTracker::OpenNewDocument)
```

<a id="sym-226738"></a>

## FCodeProjectEditor::GetToolkitFName

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 252 · function

```
FName FCodeProjectEditor::GetToolkitFName() const
```

Возвращает результат FName с аргументами "CodeEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–255

```
254 Возвращает FName("CodeEditor")
```

<a id="sym-226739"></a>

## FCodeProjectEditor::GetBaseToolkitName

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 257 · function

```
FText FCodeProjectEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Code Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает LOCTEXT("AppLabel", "Code Editor")
```

<a id="sym-226740"></a>

## FCodeProjectEditor::GetToolkitName

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 262 · function

```
FText FCodeProjectEditor::GetToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "CodeAppToolkitName", "Code Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает LOCTEXT("CodeAppToolkitName", "Code Editor")
```

<a id="sym-226741"></a>

## FCodeProjectEditor::GetToolkitToolTipText

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 267 · function

```
FText FCodeProjectEditor::GetToolkitToolTipText() const
```

Возвращает результат LOCTEXT с аргументами "CodeAppLabel", "Code Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает LOCTEXT("CodeAppLabel", "Code Editor")
```

<a id="sym-226742"></a>

## FCodeProjectEditor::GetWorldCentricTabPrefix

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 272 · function

```
FString FCodeProjectEditor::GetWorldCentricTabPrefix() const
```

Возвращает результат TEXT с аргументами "CodeEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает TEXT("CodeEditor")
```

<a id="sym-226743"></a>

## FCodeProjectEditor::GetWorldCentricTabColorScale

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 277 · function

```
FLinearColor FCodeProjectEditor::GetWorldCentricTabColorScale() const
```

AST · строки 277–280

```
279 Возвращает FLinearColor::White
```

<a id="sym-226744"></a>

## FCodeProjectEditor::AddReferencedObjects

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 282 · function

```
void FCodeProjectEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами CodeProjectBeingEdited. Сам вызов записан как отдельная инструкция.

AST · строки 282–285

```
284 Вызывает Collector.AddReferencedObject(CodeProjectBeingEdited)
```

<a id="sym-226745"></a>

## FCodeProjectEditor::CreateCodeEditorWidget

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 287 · function

```
TSharedRef<SWidget> FCodeProjectEditor::CreateCodeEditorWidget(TSharedRef<FTabInfo> TabInfo,UCodeProjectItem * Item)
```

Возвращает результат SNew с аргументами SCodeEditor, Item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–290

```
289 Возвращает SNew(SCodeEditor, Item)
```

<a id="sym-226746"></a>

## FCodeProjectEditor::Save_Internal

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 292 · function

```
void FCodeProjectEditor::Save_Internal()
```

Передаёт управление Save без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 292–295

```
294 Вызывает Save()
```

<a id="sym-226747"></a>

## FCodeProjectEditor::Save

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 297 · function

```
bool FCodeProjectEditor::Save()
```

AST · строки 297–306

```
299 Если (DocumentManager.IsValid() && DocumentManager->GetActiveTab().IsValid())
301   Объявляет — TSharedRef<SCodeEditor> CodeEditorRef = StaticCastSharedRef<SCodeEditor>(DocumentManager->GetActiveTab()->GetContent());
302   Возвращает CodeEditorRef->Save()
305 Возвращает false
```

<a id="sym-226748"></a>

## FCodeProjectEditor::CanSave

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 308 · function

```
bool FCodeProjectEditor::CanSave() const
```

AST · строки 308–318

```
310 Если (DocumentManager.IsValid() && DocumentManager->GetActiveTab().IsValid())
312   Объявляет — TSharedRef<SWidget> Content = DocumentManager->GetActiveTab()->GetContent();
313   Объявляет — TSharedRef<SCodeEditor> CodeEditorRef = StaticCastSharedRef<SCodeEditor>(Content);
314   Возвращает CodeEditorRef->CanSave()
317 Возвращает false
```

<a id="sym-226749"></a>

## FCodeProjectEditor::SaveAll_Internal

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 320 · function

```
void FCodeProjectEditor::SaveAll_Internal()
```

Передаёт управление SaveAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 320–323

```
322 Вызывает SaveAll()
```

<a id="sym-226750"></a>

## FCodeProjectEditor::SaveAll

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 325 · function

```
bool FCodeProjectEditor::SaveAll()
```

AST · строки 325–346

```
327 Объявляет — bool bResult = true;
329 Если (DocumentManager.IsValid())
331   Объявляет — TArray<TSharedPtr<SDockTab>> AllTabs = DocumentManager->GetAllDocumentTabs();
332   Перебор — for(auto& Tab : AllTabs)
334     Если (Tab.IsValid())
336       Объявляет — TSharedRef<SCodeEditor> CodeEditorRef = StaticCastSharedRef<SCodeEditor>(Tab->GetContent());
337       Если (!CodeEditorRef->Save())
339         Записывает в bResult значение false
345 Возвращает bResult
```

<a id="sym-226751"></a>

## FCodeProjectEditor::CanSaveAll

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.cpp, строка 348 · function

```
bool FCodeProjectEditor::CanSaveAll() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 348–351

```
350 Возвращает true
```

<a id="sym-226752"></a>

## FCodeProjectEditor::FCodeProjectEditor

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.h, строка 16 · prototype

```
FCodeProjectEditor::FCodeProjectEditor()
```

[Разбор связанной реализации](symbols-0227.md#sym-226732)

<a id="sym-226753"></a>

## FCodeProjectEditor::RegisterTabSpawners

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.h, строка 19 · prototype

```
void FCodeProjectEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0227.md#sym-226733)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-226754"></a>

## FCodeProjectEditor::GetToolkitFName

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.h, строка 23 · prototype

```
FName FCodeProjectEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226738)

Комментарий исходника

```
FAssetEditorToolkit
```

<a id="sym-226755"></a>

## FCodeProjectEditor::GetBaseToolkitName

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.h, строка 24 · prototype

```
FText FCodeProjectEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226739)

<a id="sym-226756"></a>

## FCodeProjectEditor::GetToolkitName

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.h, строка 25 · prototype

```
FText FCodeProjectEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226740)

<a id="sym-226757"></a>

## FCodeProjectEditor::GetToolkitToolTipText

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.h, строка 26 · prototype

```
FText FCodeProjectEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226741)

<a id="sym-226758"></a>

## FCodeProjectEditor::GetWorldCentricTabColorScale

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.h, строка 27 · prototype

```
FLinearColor FCodeProjectEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226743)

<a id="sym-226759"></a>

## FCodeProjectEditor::GetWorldCentricTabPrefix

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.h, строка 28 · prototype

```
FString FCodeProjectEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226742)

<a id="sym-226760"></a>

## FCodeProjectEditor::AddReferencedObjects

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.h, строка 32 · prototype

```
void FCodeProjectEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0227.md#sym-226744)

Комментарий исходника

```
FSerializableObject interface
```

<a id="sym-226761"></a>

## FCodeProjectEditor::GetReferencerName

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.h, строка 33 · function

```
FString FCodeProjectEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FCodeProjectEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает TEXT("FCodeProjectEditor")
```

<a id="sym-226762"></a>

## FCodeProjectEditor::Get

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.h, строка 39 · function

```
TSharedPtr<FCodeProjectEditor> FCodeProjectEditor::Get()
```

Возвращает результат CodeEditor.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–42

```
41 Возвращает CodeEditor.Pin()
```

<a id="sym-226763"></a>

## FCodeProjectEditor::InitCodeEditor

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.h, строка 46 · prototype

```
void FCodeProjectEditor::InitCodeEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,class UCodeProject * CodeProject)
```

[Разбор связанной реализации](symbols-0227.md#sym-226735)

Комментарий исходника

```
Initialize the code editor
```

<a id="sym-226764"></a>

## FCodeProjectEditor::OpenFileForEditing

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.h, строка 49 · prototype

```
void FCodeProjectEditor::OpenFileForEditing(class UCodeProjectItem * Item)
```

[Разбор связанной реализации](symbols-0227.md#sym-226737)

Комментарий исходника

```
Try to open a new file for editing
```

<a id="sym-226765"></a>

## FCodeProjectEditor::GetCodeProjectBeingEdited

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.h, строка 52 · function

```
UCodeProject * FCodeProjectEditor::GetCodeProjectBeingEdited() const
```

Возвращает результат CodeProjectBeingEdited.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает CodeProjectBeingEdited.Get()
```

<a id="sym-226766"></a>

## FCodeProjectEditor::CreateCodeEditorWidget

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.h, строка 54 · prototype

```
TSharedRef<SWidget> FCodeProjectEditor::CreateCodeEditorWidget(TSharedRef<FTabInfo> TabInfo,UCodeProjectItem * Item)
```

[Разбор связанной реализации](symbols-0227.md#sym-226745)

<a id="sym-226767"></a>

## FCodeProjectEditor::RegisterToolbarTab

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.h, строка 56 · prototype

```
void FCodeProjectEditor::RegisterToolbarTab(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0227.md#sym-226734)

<a id="sym-226768"></a>

## FCodeProjectEditor::GetToolbarBuilder

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.h, строка 59 · function

```
TSharedPtr<class FCodeProjectEditorToolbar> FCodeProjectEditor::GetToolbarBuilder()
```

AST · строки 59–59

```
59 Возвращает ToolbarBuilder
```

<a id="sym-226769"></a>

## FCodeProjectEditor::Save

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.h, строка 61 · prototype

```
bool FCodeProjectEditor::Save()
```

[Разбор связанной реализации](symbols-0227.md#sym-226747)

<a id="sym-226770"></a>

## FCodeProjectEditor::SaveAll

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.h, строка 63 · prototype

```
bool FCodeProjectEditor::SaveAll()
```

[Разбор связанной реализации](symbols-0227.md#sym-226750)

<a id="sym-226771"></a>

## FCodeProjectEditor::BindCommands

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.h, строка 66 · prototype

```
void FCodeProjectEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0227.md#sym-226736)

<a id="sym-226772"></a>

## FCodeProjectEditor::Save_Internal

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.h, строка 68 · prototype

```
void FCodeProjectEditor::Save_Internal()
```

[Разбор связанной реализации](symbols-0227.md#sym-226746)

<a id="sym-226773"></a>

## FCodeProjectEditor::SaveAll_Internal

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.h, строка 70 · prototype

```
void FCodeProjectEditor::SaveAll_Internal()
```

[Разбор связанной реализации](symbols-0227.md#sym-226749)

<a id="sym-226774"></a>

## FCodeProjectEditor::CanSave

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.h, строка 72 · prototype

```
bool FCodeProjectEditor::CanSave() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226748)

<a id="sym-226775"></a>

## FCodeProjectEditor::CanSaveAll

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditor.h, строка 74 · prototype

```
bool FCodeProjectEditor::CanSaveAll() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226751)

<a id="sym-226776"></a>

## FCodeProjectEditorCommands::FCodeProjectEditorCommands

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditorCommands.cpp, строка 10 · function

```
FCodeProjectEditorCommands::FCodeProjectEditorCommands()
```

AST · строки 10–13

```
11 Инициализирует — : TCommands<FCodeProjectEditorCommands>("CodeEditor", LOCTEXT("General", "General"), NAME_None, FCodeEditorStyle::GetStyleSetName())
12 Пустое тело функции.
```

<a id="sym-226777"></a>

## FCodeProjectEditorCommands::RegisterCommands

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditorCommands.cpp, строка 16 · function

```
void FCodeProjectEditorCommands::RegisterCommands()
```

AST · строки 16–20

```
18 Вызывает UI_COMMAND(Save, "Save", "Save the currently active document.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control, EKeys::S))
19 Вызывает UI_COMMAND(SaveAll, "Save All", "Save all open documents.", EUserInterfaceActionType::Button, FInputChord(EModifierKey::Control | EModifierKey::Shift, EKeys::S))
```

<a id="sym-226778"></a>

## FCodeProjectEditorCommands::FCodeProjectEditorCommands

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditorCommands.h, строка 10 · prototype

```
FCodeProjectEditorCommands::FCodeProjectEditorCommands()
```

[Разбор связанной реализации](symbols-0227.md#sym-226776)

<a id="sym-226779"></a>

## FCodeProjectEditorCommands::RegisterCommands

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditorCommands.h, строка 16 · prototype

```
void FCodeProjectEditorCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0227.md#sym-226777)

Комментарий исходника

```
Initialize commands
```

<a id="sym-226780"></a>

## FCodeProjectEditorToolbar::AddEditorToolbar

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditorToolbar.cpp, строка 11 · function

```
void FCodeProjectEditorToolbar::AddEditorToolbar(TSharedPtr<FExtender> Extender)
```

AST · строки 11–21

```
13 Вызывает check(CodeProjectEditor.IsValid())
14 Объявляет — TSharedPtr<FCodeProjectEditor> CodeProjectEditorPtr = CodeProjectEditor.Pin();
16 Вызывает Extender->AddToolBarExtension( "Asset", EExtensionHook::After, CodeProjectEditorPtr->GetToolkitCommands(), FToolBarExtensionDelegate::CreateSP( this, &FCodeProjectEditorToolbar::FillEditorToolbar ) )
```

<a id="sym-226781"></a>

## FCodeProjectEditorToolbar::FillEditorToolbar

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditorToolbar.cpp, строка 23 · function

```
void FCodeProjectEditorToolbar::FillEditorToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 23–65

```
25 Объявляет — TSharedPtr<FCodeProjectEditor> CodeProjectEditorPtr = CodeProjectEditor.Pin();
27 Вызывает ToolbarBuilder.BeginSection(TEXT("FileManagement"))
29 Вызывает ToolbarBuilder.AddToolBarButton(FCodeProjectEditorCommands::Get().Save)
30 Вызывает ToolbarBuilder.AddToolBarButton(FCodeProjectEditorCommands::Get().SaveAll)
32 Вызывает ToolbarBuilder.EndSection()
35 Если ( FSourceCodeNavigation::IsCompilerAvailable() )
37   Вызывает ToolbarBuilder.BeginSection(TEXT("Build"))
39   Операция — struct Local { static void ExecuteCompile(TSharedPtr<FCodeProjectEditor> InCodeProjectEditorPtr) { if(InCodeProjectEditorPtr->SaveAll()) { FLevelEditorActionCallbacks::RecompileGameCode_Clicked(); } } }
51   Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateStatic(&Local::ExecuteCompile, CodeProjectEditorPtr), FCanExecuteAction::CreateStatic(&FLevelEditorActionCallbacks::Recompile_CanExecute), FIsActionChecked(), FIsActionButtonVisible::CreateStatic(FLevelEditorActionCallbacks::CanShowSourceCodeActions)), NAME_None, NSLOCTEXT( "LevelEditorToolBar", "CompileMenuButton", "Compile" ), NSLOCTEXT( "LevelEditorActions", "RecompileGameCode_ToolTip", "Recompiles and reloads C++ code for game systems on the fly" ), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Recompile") )
63   Вызывает ToolbarBuilder.EndSection()
```

<a id="sym-226782"></a>

## FCodeProjectEditorToolbar::FillEditorToolbar::Local::ExecuteCompile

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditorToolbar.cpp, строка 41 · function

```
void FCodeProjectEditorToolbar::FillEditorToolbar::Local::ExecuteCompile(TSharedPtr<FCodeProjectEditor> InCodeProjectEditorPtr)
```

AST · строки 41–47

```
43 Если (InCodeProjectEditorPtr->SaveAll())
45   Вызывает FLevelEditorActionCallbacks::RecompileGameCode_Clicked()
```

<a id="sym-226783"></a>

## FCodeProjectEditorToolbar::FCodeProjectEditorToolbar

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditorToolbar.h, строка 12 · function

```
FCodeProjectEditorToolbar::FCodeProjectEditorToolbar(TSharedPtr<class FCodeProjectEditor> InCodeProjectEditor)
```

AST · строки 12–13

```
13 Инициализирует — : CodeProjectEditor(InCodeProjectEditor)
13 Пустое тело функции.
```

<a id="sym-226784"></a>

## FCodeProjectEditorToolbar::AddEditorToolbar

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditorToolbar.h, строка 15 · prototype

```
void FCodeProjectEditorToolbar::AddEditorToolbar(TSharedPtr<FExtender> Extender)
```

[Разбор связанной реализации](symbols-0227.md#sym-226780)

<a id="sym-226785"></a>

## FCodeProjectEditorToolbar::FillEditorToolbar

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectEditorToolbar.h, строка 18 · prototype

```
void FCodeProjectEditorToolbar::FillEditorToolbar(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0227.md#sym-226781)

<a id="sym-226786"></a>

## UCodeProjectFactory::UCodeProjectFactory

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectFactory.cpp, строка 10 · function

```
UCodeProjectFactory::UCodeProjectFactory(const class FObjectInitializer & ObjectInitializer)
```

AST · строки 10–16

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в bCreateNew значение true
14 Записывает в bEditAfterNew значение true
15 Записывает в SupportedClass значение UCodeProject::StaticClass()
```

<a id="sym-226787"></a>

## UCodeProjectFactory::FactoryCreateNew

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectFactory.cpp, строка 19 · function

```
UObject * UCodeProjectFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 19–23

```
21 Объявляет — UCodeProject* NewCodeProject = NewObject<UCodeProject>(InParent, Class, Name, Flags);
22 Возвращает NewCodeProject
```

<a id="sym-226788"></a>

## UCodeProjectFactory::FactoryCreateNew

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectFactory.h, строка 14 · prototype

```
UObject * UCodeProjectFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0227.md#sym-226787)

Комментарий исходника

```
UFactory interface
```

<a id="sym-226789"></a>

## UCodeProjectItem::UCodeProjectItem

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectItem.cpp, строка 8 · function

```
UCodeProjectItem::UCodeProjectItem(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-226790"></a>

## UCodeProjectItem::RescanChildren

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectItem.cpp, строка 13 · function

```
void UCodeProjectItem::RescanChildren()
```

AST · строки 13–19

```
15 Если (Path.Len() > 0)
17   Вызывает FDirectoryScanner::AddDirectory(Path, FOnDirectoryScanned::CreateUObject(this, &UCodeProjectItem::HandleDirectoryScanned))
```

<a id="sym-226791"></a>

## UCodeProjectItem::HandleDirectoryScanned

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectItem.cpp, строка 21 · function

```
void UCodeProjectItem::HandleDirectoryScanned(const FString & InPathName,ECodeProjectItemType::Type InType)
```

AST · строки 21–70

```
24 Объявляет — bool bCreateNew = true;
25 Перебор — for(const auto& Child : Children)
27   Если (Child->Type == InType && Child->Path == InPathName)
29     Записывает в bCreateNew значение false
30     Выходит из ближайшего цикла или switch — break;
35 Если (bCreateNew)
37   Объявляет — UCodeProjectItem* NewItem = NewObject<UCodeProjectItem>(GetOutermost(), UCodeProjectItem::StaticClass());
38   Записывает в NewItem->Type значение InType
39   Записывает в NewItem->Path значение InPathName
40   Записывает в NewItem->Name значение FPaths::GetCleanFilename(InPathName)
41   Если (InType != ECodeProjectItemType::Folder)
43     Записывает в NewItem->Extension значение FPaths::GetExtension(InPathName)
46   Вызывает Children.Add(NewItem)
48   Вызывает Children.Sort( [](const UCodeProjectItem& ItemA, const UCodeProjectItem& ItemB) -> bool { if(ItemA.Type != ItemB.Type) { return ItemA.Type < ItemB.Type; } return ItemA.Name.Compare(ItemB.Name) < 0; } )
60   Если (InType == ECodeProjectItemType::Folder)
63     Вызывает FDirectoryScanner::AddDirectory(InPathName, FOnDirectoryScanned::CreateUObject(NewItem, &UCodeProjectItem::HandleDirectoryScanned))
```

<a id="sym-226792"></a>

## UCodeProjectItem::HandleDirectoryScanned::__anon34689d510102

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectItem.cpp, строка 50 · function

```
bool UCodeProjectItem::HandleDirectoryScanned::__anon34689d510102(const UCodeProjectItem& ItemA, const UCodeProjectItem& ItemB)
```

Лямбда AST · строки 50–57

```
49 Захват лямбды — []
51 Если (ItemA.Type != ItemB.Type)
53   Возвращает ItemA.Type < ItemB.Type
56 Возвращает ItemA.Name.Compare(ItemB.Name) < 0
```

<a id="sym-226793"></a>

## UCodeProjectItem::HandleDirectoryChanged

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectItem.cpp, строка 72 · function

```
void UCodeProjectItem::HandleDirectoryChanged(const TArray<FFileChangeData> & FileChanges)
```

AST · строки 72–99

```
75 Перебор — for(const auto& Change : FileChanges)
77   Выбор ветви — switch(Change.Action)
79     Ветка default
80     Ветка FFileChangeData::FCA_Unknown
81       Выходит из ближайшего цикла или switch — break;
82     Ветка FFileChangeData::FCA_Added
86       Выходит из ближайшего цикла или switch — break;
87     Ветка FFileChangeData::FCA_Modified
91       Выходит из ближайшего цикла или switch — break;
92     Ветка FFileChangeData::FCA_Removed
96       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-226794"></a>

## UCodeProjectItem::RescanChildren

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectItem.h, строка 26 · prototype

```
void UCodeProjectItem::RescanChildren()
```

[Разбор связанной реализации](symbols-0227.md#sym-226790)

<a id="sym-226795"></a>

## UCodeProjectItem::HandleDirectoryScanned

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectItem.h, строка 28 · prototype

```
void UCodeProjectItem::HandleDirectoryScanned(const FString & InPathName,ECodeProjectItemType::Type InType)
```

[Разбор связанной реализации](symbols-0227.md#sym-226791)

<a id="sym-226796"></a>

## UCodeProjectItem::HandleDirectoryChanged

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/CodeProjectItem.h, строка 31 · prototype

```
void UCodeProjectItem::HandleDirectoryChanged(const TArray<struct FFileChangeData> & FileChanges)
```

[Разбор связанной реализации](symbols-0227.md#sym-226793)

Комментарий исходника

```
Handle directory changing
```

<a id="sym-226797"></a>

## FDirectoryResult::FDirectoryResult

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/DirectoryScanner.cpp, строка 12 · function

```
FDirectoryResult::FDirectoryResult(const FString & InPathName,ECodeProjectItemType::Type InType)
```

AST · строки 12–16

```
13 Инициализирует — : PathName(InPathName) , Type(InType)
15 Пустое тело функции.
```

<a id="sym-226798"></a>

## FDirectoryScannerCommand::FDirectoryScannerCommand

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/DirectoryScanner.cpp, строка 25 · function

```
FDirectoryScannerCommand::FDirectoryScannerCommand(const FString & InPathName,const FOnDirectoryScanned & InOnDirectoryScanned)
```

AST · строки 25–30

```
26 Инициализирует — : PathName(InPathName) , OnDirectoryScanned(InOnDirectoryScanned) , bExecuted(0)
29 Пустое тело функции.
```

<a id="sym-226799"></a>

## FDirectoryScannerCommand::Abandon

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/DirectoryScanner.cpp, строка 33 · function

```
void FDirectoryScannerCommand::Abandon()
```

Передаёт управление FPlatformAtomics::InterlockedExchange с аргументами &bExecuted, 1. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает FPlatformAtomics::InterlockedExchange(&bExecuted, 1)
```

<a id="sym-226800"></a>

## FDirectoryScannerCommand::DoThreadedWork

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/DirectoryScanner.cpp, строка 38 · function

```
void FDirectoryScannerCommand::DoThreadedWork()
```

AST · строки 38–70

```
40 Операция — class FDirectoryEnumerator : public IPlatformFile::FDirectoryVisitor { public: FDirectoryEnumerator(TLockFreePointerListUnordered<FDirectoryResult, PLATFORM_CACHE_LINE_SIZE>& InFoundFiles) : FoundFiles(InFoundFiles) { } virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) override { if(bIsDirectory) { FoundFiles.Push(new FDirectoryResult(FilenameOrDirectory, ECodeProjectItemType::Folder)); } else { FoundFiles.Push(new FDirectoryResult(FilenameOrDirectory, ECodeProjectItemType::File)); } return true; } TLockFreePointerListUnordered<FDirectoryResult, PLATFORM_CACHE_LINE_SIZE>& FoundFiles; }
65 Объявляет — FDirectoryEnumerator DirectoryEnumerator(FoundFiles);
66 Объявляет — IPlatformFile& PlatformFile = IPlatformFile::GetPlatformPhysical();
67 Вызывает PlatformFile.IterateDirectory(*PathName, DirectoryEnumerator)
69 Вызывает FPlatformAtomics::InterlockedExchange(&bExecuted, 1)
```

<a id="sym-226801"></a>

## FDirectoryScannerCommand::DoThreadedWork::FDirectoryEnumerator::FDirectoryEnumerator

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/DirectoryScanner.cpp, строка 43 · function

```
FDirectoryScannerCommand::DoThreadedWork::FDirectoryEnumerator::FDirectoryEnumerator(TLockFreePointerListUnordered<FDirectoryResult,PLATFORM_CACHE_LINE_SIZE> & InFoundFiles)
```

AST · строки 43–46

```
44 Инициализирует — : FoundFiles(InFoundFiles)
45 Пустое тело функции.
```

<a id="sym-226802"></a>

## FDirectoryScannerCommand::DoThreadedWork::FDirectoryEnumerator::Visit

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/DirectoryScanner.cpp, строка 48 · function

```
bool FDirectoryScannerCommand::DoThreadedWork::FDirectoryEnumerator::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 48–60

```
50 Если (bIsDirectory)
52   Вызывает FoundFiles.Push(new FDirectoryResult(FilenameOrDirectory, ECodeProjectItemType::Folder))
54 Иначе
56   Вызывает FoundFiles.Push(new FDirectoryResult(FilenameOrDirectory, ECodeProjectItemType::File))
59 Возвращает true
```

<a id="sym-226803"></a>

## FDirectoryScanner::Tick

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/DirectoryScanner.cpp, строка 83 · function

```
bool FDirectoryScanner::Tick()
```

AST · строки 83–107

```
85 Объявляет — bool bAddedData = false;
86 Цикл — for (int32 CommandIndex = 0; CommandIndex < CommandQueue.Num(); ++CommandIndex)
88   Объявляет — FDirectoryScannerCommand& Command = *CommandQueue[CommandIndex];
89   Если (Command.bExecuted)
91     Цикл с условием — while(!Command.FoundFiles.IsEmpty())
93       Объявляет — FDirectoryResult* DirectoryResult = Command.FoundFiles.Pop();
94       Вызывает Command.OnDirectoryScanned.ExecuteIfBound(DirectoryResult->PathName, DirectoryResult->Type)
95       Операция — delete DirectoryResult
96       Записывает в bAddedData значение true
100     Вызывает CommandQueue.RemoveAt(CommandIndex)
101     Операция — delete &Command
102     Выходит из ближайшего цикла или switch — break;
106 Возвращает bAddedData
```

<a id="sym-226804"></a>

## FDirectoryScanner::AddDirectory

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/DirectoryScanner.cpp, строка 109 · function

```
void FDirectoryScanner::AddDirectory(const FString & PathName,const FOnDirectoryScanned & OnDirectoryScanned)
```

AST · строки 109–114

```
111 Объявляет — FDirectoryScannerCommand* NewCommand = new FDirectoryScannerCommand(PathName, OnDirectoryScanned);
112 Вызывает CommandQueue.Add(NewCommand)
113 Вызывает GThreadPool->AddQueuedWork(NewCommand)
```

<a id="sym-226805"></a>

## FDirectoryScanner::IsScanning

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/DirectoryScanner.cpp, строка 116 · function

```
bool FDirectoryScanner::IsScanning()
```

AST · строки 116–119

```
118 Возвращает CommandQueue.Num() > 0
```

<a id="sym-226806"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/DirectoryScanner.h, строка 7 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnDirectoryScanned,const FString &,ECodeProjectItemType::Type)
```

Явное объявление · строки 7–7

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDirectoryScanned,const FString &,ECodeProjectItemType::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-226807"></a>

## FDirectoryScanner::Tick

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/DirectoryScanner.h, строка 12 · prototype

```
bool FDirectoryScanner::Tick()
```

[Разбор связанной реализации](symbols-0227.md#sym-226803)

<a id="sym-226808"></a>

## FDirectoryScanner::AddDirectory

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/DirectoryScanner.h, строка 14 · prototype

```
void FDirectoryScanner::AddDirectory(const FString & PathName,const FOnDirectoryScanned & OnDirectoryScanned)
```

[Разбор связанной реализации](symbols-0227.md#sym-226804)

<a id="sym-226809"></a>

## FDirectoryScanner::IsScanning

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/DirectoryScanner.h, строка 16 · prototype

```
bool FDirectoryScanner::IsScanning()
```

[Разбор связанной реализации](symbols-0227.md#sym-226805)

<a id="sym-226810"></a>

## SCodeEditableText::Construct

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeEditableText.cpp, строка 7 · function

```
void SCodeEditableText::Construct(const FArguments & InArgs)
```

AST · строки 7–21

```
9 Вызывает SMultiLineEditableText::Construct( SMultiLineEditableText::FArguments() .Font(FCodeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("TextEditor.NormalText").Font) .TextStyle(&FCodeEditorStyle::Get().GetWidgetStyle<FTextBlockStyle>("TextEditor.NormalText")) .Text(InArgs._Text) .Marshaller(InArgs._Marshaller) .AutoWrapText(false) .Margin(0.0f) .HScrollBar(InArgs._HScrollBar) .VScrollBar(InArgs._VScrollBar) .OnTextChanged(InArgs._OnTextChanged) )
```

<a id="sym-226811"></a>

## SCodeEditableText::OnKeyChar

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeEditableText.cpp, строка 23 · function

```
FReply SCodeEditableText::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

AST · строки 23–48

```
25 Объявляет — FReply Reply = FReply::Unhandled();
27 Объявляет — const TCHAR Character = InCharacterEvent.GetCharacter();
28 Если (Character == TEXT('\t'))
30   Если (!IsTextReadOnly())
32     Объявляет — FString String;
33     Вызывает String.AppendChar(Character)
34     Вызывает InsertTextAtCursor(String)
35     Записывает в Reply значение FReply::Handled()
37   Иначе
39     Записывает в Reply значение FReply::Unhandled()
42 Иначе
44   Записывает в Reply значение SMultiLineEditableText::OnKeyChar( MyGeometry, InCharacterEvent )
47 Возвращает Reply
```

<a id="sym-226812"></a>

## SCodeEditableText::SLATE_BEGIN_ARGS

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeEditableText.h, строка 13 · function

```
SCodeEditableText::SLATE_BEGIN_ARGS(SCodeEditableText)
```

AST · строки 13–14

```
14 Пустое тело функции.
```

<a id="sym-226813"></a>

## SCodeEditableText::SLATE_ATTRIBUTE

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeEditableText.h, строка 16 · prototype

```
SCodeEditableText::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The initial text that will appear in the widget.
```

<a id="sym-226814"></a>

## SCodeEditableText::OnKeyChar

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeEditableText.h, строка 35 · prototype

```
FReply SCodeEditableText::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

[Разбор связанной реализации](symbols-0227.md#sym-226811)

<a id="sym-226815"></a>

## SCodeEditor::Construct

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeEditor.cpp, строка 14 · function

```
void SCodeEditor::Construct(const FArguments & InArgs,UCodeProjectItem * InCodeProjectItem)
```

AST · строки 14–65

```
16 Записывает в bDirty значение false
18 Вызывает check(InCodeProjectItem)
19 Записывает в CodeProjectItem значение InCodeProjectItem
21 Объявляет — FString FileText = "File Loading, please wait";
22 Вызывает FFileHelper::LoadFileToString(FileText, *InCodeProjectItem->Path)
24 Объявляет — TSharedRef<FCPPRichTextSyntaxHighlighterTextLayoutMarshaller> RichTextMarshaller = FCPPRichTextSyntaxHighlighterTextLayoutMarshaller::Create( FCPPRichTextSyntaxHighlighterTextLayoutMarshaller::FSyntaxTextStyle() );
28 Записывает в HorizontalScrollbar значение SNew(SScrollBar) .Orientation(Orient_Horizontal) .Thickness(FVector2D(14.0f, 14.0f))
33 Записывает в VerticalScrollbar значение SNew(SScrollBar) .Orientation(Orient_Vertical) .Thickness(FVector2D(14.0f, 14.0f))
38 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FCodeEditorStyle::Get().GetBrush("TextEditor.Border")) [ SNew(SGridPanel) .FillColumn(0, 1.0f) .FillRow(0, 1.0f) +SGridPanel::Slot(0, 0) [ SAssignNew(CodeEditableText, SCodeEditableText) .Text(FText::FromString(FileText)) .Marshaller(RichTextMarshaller) .HScrollBar(HorizontalScrollbar) .VScrollBar(VerticalScrollbar) .OnTextChanged(this, &SCodeEditor::OnTextChanged) ] +SGridPanel::Slot(1, 0) [ VerticalScrollbar.ToSharedRef() ] +SGridPanel::Slot(0, 1) [ HorizontalScrollbar.ToSharedRef() ] ] ]
```

<a id="sym-226816"></a>

## SCodeEditor::OnTextChanged

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeEditor.cpp, строка 67 · function

```
void SCodeEditor::OnTextChanged(const FText & NewText)
```

Выполняет присваивание bDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–70

```
69 Записывает в bDirty значение true
```

<a id="sym-226817"></a>

## SCodeEditor::Save

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeEditor.cpp, строка 72 · function

```
bool SCodeEditor::Save() const
```

AST · строки 72–85

```
74 Если (bDirty)
76   Объявляет — bool bResult = FFileHelper::SaveStringToFile(CodeEditableText->GetText().ToString(), *CodeProjectItem->Path);
77   Если (bResult)
79     Записывает в bDirty значение false
82   Возвращает bResult
84 Возвращает true
```

<a id="sym-226818"></a>

## SCodeEditor::CanSave

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeEditor.cpp, строка 87 · function

```
bool SCodeEditor::CanSave() const
```

AST · строки 87–90

```
89 Возвращает bDirty
```

<a id="sym-226819"></a>

## SCodeEditor::GotoLineAndColumn

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeEditor.cpp, строка 92 · function

```
void SCodeEditor::GotoLineAndColumn(int32 LineNumber,int32 ColumnNumber)
```

AST · строки 92–97

```
94 Объявляет — FTextLocation Location(LineNumber, ColumnNumber);
95 Вызывает CodeEditableText->GoTo(Location)
96 Вызывает CodeEditableText->ScrollTo(Location)
```

<a id="sym-226820"></a>

## SCodeEditor::SLATE_BEGIN_ARGS

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeEditor.h, строка 13 · function

```
SCodeEditor::SLATE_BEGIN_ARGS(SCodeEditor)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-226821"></a>

## SCodeEditor::SLATE_END_ARGS

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeEditor.h, строка 14 · prototype

```
SCodeEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-226822"></a>

## SCodeEditor::Save

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeEditor.h, строка 18 · prototype

```
bool SCodeEditor::Save() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226817)

<a id="sym-226823"></a>

## SCodeEditor::CanSave

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeEditor.h, строка 20 · prototype

```
bool SCodeEditor::CanSave() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226818)

<a id="sym-226824"></a>

## SCodeEditor::GotoLineAndColumn

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeEditor.h, строка 22 · prototype

```
void SCodeEditor::GotoLineAndColumn(int32 LineNumber,int32 ColumnNumber)
```

[Разбор связанной реализации](symbols-0227.md#sym-226819)

<a id="sym-226825"></a>

## SCodeEditor::OnTextChanged

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeEditor.h, строка 25 · prototype

```
void SCodeEditor::OnTextChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-0227.md#sym-226816)

<a id="sym-226826"></a>

## SCodeProjectEditor::Construct

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeProjectEditor.cpp, строка 17 · function

```
void SCodeProjectEditor::Construct(const FArguments & InArgs,UCodeProject * InCodeProject)
```

AST · строки 17–47

```
19 Вызывает check(InCodeProject)
20 Записывает в CodeProject значение InCodeProject
22 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FCodeEditorStyle::Get().GetBrush("ProjectEditor.Border")) [ SNew(SOverlay) +SOverlay::Slot() [ SAssignNew(ProjectTree, STreeView<UCodeProjectItem*>) .TreeItemsSource(&ToRawPtrTArrayUnsafe(CodeProject->Children)) .OnGenerateRow(this, &SCodeProjectEditor::OnGenerateRow) .OnGetChildren(this, &SCodeProjectEditor::OnGetChildren) .OnMouseButtonDoubleClick(this, &SCodeProjectEditor::HandleMouseButtonDoubleClick) ] +SOverlay::Slot() .VAlign(VAlign_Bottom) .Padding(10.0f) [ SNew(SThrobber) .Visibility(this, &SCodeProjectEditor::GetThrobberVisibility) ] ] ]
46 Вызывает InCodeProject->RescanChildren()
```

<a id="sym-226827"></a>

## SCodeProjectEditor::Tick

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeProjectEditor.cpp, строка 49 · function

```
void SCodeProjectEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 49–57

```
51 Если (FDirectoryScanner::Tick())
53   Вызывает ProjectTree->SetTreeItemsSource(&ToRawPtrTArrayUnsafe(CodeProject->Children))
56 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-226828"></a>

## SCodeProjectEditor::GetIconForItem

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeProjectEditor.cpp, строка 59 · function

```
FName SCodeProjectEditor::GetIconForItem(UCodeProjectItem * Item) const
```

AST · строки 59–72

```
61 Выбор ветви — switch(Item->Type)
63   Ветка ECodeProjectItemType::Project
64     Возвращает "ProjectEditor.Icon.Project"
65   Ветка ECodeProjectItemType::Folder
66     Возвращает "ProjectEditor.Icon.Folder"
67   Ветка ECodeProjectItemType::File
68     Возвращает "ProjectEditor.Icon.File"
69   Ветка default
70     Возвращает "ProjectEditor.Icon.GenericFile"
```

<a id="sym-226829"></a>

## SCodeProjectEditor::OnGenerateRow

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeProjectEditor.cpp, строка 74 · function

```
TSharedRef<class ITableRow> SCodeProjectEditor::OnGenerateRow(UCodeProjectItem * Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 74–83

```
76 Возвращает SNew(STableRow<UCodeProjectItem*>, OwnerTable) [ SNew(SProjectViewItem) .Text(FText::FromString(Item->Name)) .IconName(GetIconForItem(Item)) ]
```

<a id="sym-226830"></a>

## SCodeProjectEditor::OnGetChildren

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeProjectEditor.cpp, строка 85 · function

```
void SCodeProjectEditor::OnGetChildren(UCodeProjectItem * Item,TArray<UCodeProjectItem * > & OutChildItems)
```

Выполняет присваивание OutChildItems из Item->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–88

```
87 Записывает в OutChildItems значение Item->Children
```

<a id="sym-226831"></a>

## SCodeProjectEditor::GetThrobberVisibility

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeProjectEditor.cpp, строка 90 · function

```
EVisibility SCodeProjectEditor::GetThrobberVisibility() const
```

AST · строки 90–93

```
92 Возвращает FDirectoryScanner::IsScanning() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-226832"></a>

## SCodeProjectEditor::HandleMouseButtonDoubleClick

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeProjectEditor.cpp, строка 95 · function

```
void SCodeProjectEditor::HandleMouseButtonDoubleClick(UCodeProjectItem * Item) const
```

AST · строки 95–101

```
97 Если (Item->Type == ECodeProjectItemType::File)
99   Вызывает FCodeProjectEditor::Get()->OpenFileForEditing(Item)
```

<a id="sym-226833"></a>

## SCodeProjectEditor::SLATE_BEGIN_ARGS

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeProjectEditor.h, строка 12 · function

```
SCodeProjectEditor::SLATE_BEGIN_ARGS(SCodeProjectEditor)
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-226834"></a>

## SCodeProjectEditor::SLATE_END_ARGS

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeProjectEditor.h, строка 13 · prototype

```
SCodeProjectEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-226835"></a>

## SCodeProjectEditor::Tick

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeProjectEditor.h, строка 19 · prototype

```
void SCodeProjectEditor::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0227.md#sym-226827)

Комментарий исходника

```
Begin SWidget interface
```

<a id="sym-226836"></a>

## SCodeProjectEditor::OnGenerateRow

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeProjectEditor.h, строка 22 · prototype

```
TSharedRef<class ITableRow> SCodeProjectEditor::OnGenerateRow(class UCodeProjectItem * Item,const TSharedRef<class STableViewBase> & TableView)
```

[Разбор связанной реализации](symbols-0227.md#sym-226829)

<a id="sym-226837"></a>

## SCodeProjectEditor::OnGetChildren

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeProjectEditor.h, строка 24 · prototype

```
void SCodeProjectEditor::OnGetChildren(class UCodeProjectItem * Item,TArray<class UCodeProjectItem * > & OutChildItems)
```

[Разбор связанной реализации](symbols-0227.md#sym-226830)

<a id="sym-226838"></a>

## SCodeProjectEditor::GetThrobberVisibility

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeProjectEditor.h, строка 26 · prototype

```
EVisibility SCodeProjectEditor::GetThrobberVisibility() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226831)

<a id="sym-226839"></a>

## SCodeProjectEditor::GetIconForItem

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeProjectEditor.h, строка 28 · prototype

```
FName SCodeProjectEditor::GetIconForItem(class UCodeProjectItem * Item) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226828)

<a id="sym-226840"></a>

## SCodeProjectEditor::HandleMouseButtonDoubleClick

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SCodeProjectEditor.h, строка 30 · prototype

```
void SCodeProjectEditor::HandleMouseButtonDoubleClick(class UCodeProjectItem * Item) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226832)

<a id="sym-226841"></a>

## SProjectViewItem::Construct

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SProjectViewItem.cpp, строка 13 · function

```
void SProjectViewItem::Construct(const FArguments & InArgs)
```

AST · строки 13–37

```
15 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(1.0f) .AutoWidth() [ SNew(SImage) .Image(FCodeEditorStyle::Get().GetBrush(InArgs._IconName)) ] +SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(1.0f) .FillWidth(1.0f) [ SNew(STextBlock) .Text(InArgs._Text) ] ]
```

<a id="sym-226842"></a>

## SProjectViewItem::SLATE_BEGIN_ARGS

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SProjectViewItem.h, строка 10 · function

```
SProjectViewItem::SLATE_BEGIN_ARGS(SProjectViewItem)
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-226843"></a>

## SProjectViewItem::SLATE_ARGUMENT

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/SProjectViewItem.h, строка 12 · prototype

```
SProjectViewItem::SLATE_ARGUMENT(FName,IconName)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-226844"></a>

## FWhiteSpaceTextRun::Create

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/WhiteSpaceTextRun.cpp, строка 8 · function

```
TSharedRef<FWhiteSpaceTextRun> FWhiteSpaceTextRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & Style,const FTextRange & InRange,int32 NumSpacesPerTab)
```

AST · строки 8–11

```
10 Возвращает MakeShareable( new FWhiteSpaceTextRun( InRunInfo, InText, Style, InRange, NumSpacesPerTab ) )
```

<a id="sym-226845"></a>

## FWhiteSpaceTextRun::Measure

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/WhiteSpaceTextRun.cpp, строка 13 · function

```
FVector2D FWhiteSpaceTextRun::Measure(int32 StartIndex,int32 EndIndex,float Scale,const FRunTextContext & TextContext) const
```

AST · строки 13–39

```
15 Объявляет — const FVector2D ShadowOffsetToApply((EndIndex == Range.EndIndex) ? FMath::Abs(Style.ShadowOffset.X * Scale) : 0.0f, FMath::Abs(Style.ShadowOffset.Y * Scale));
17 Если ( EndIndex - StartIndex == 0 )
19   Возвращает FVector2D( ShadowOffsetToApply.X * Scale, GetMaxHeight( Scale ) )
23 Объявляет — int32 TabCount = 0;
24 Цикл — for(int32 Index = StartIndex; Index < EndIndex; Index++)
26   Если ((*Text)[Index] == TEXT('\t'))
28     Операция — TabCount++
32 Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
33 Объявляет — FVector2D Size = FontMeasure->Measure( **Text, StartIndex, EndIndex, Style.Font, true, Scale ) + ShadowOffsetToApply;
35 Обновляет Size.X операцией -= с TabWidth * (float)TabCount * Scale
36 Обновляет Size.X операцией += с SpaceWidth * (float)(TabCount * NumSpacesPerTab) * Scale
38 Возвращает Size
```

<a id="sym-226846"></a>

## FWhiteSpaceTextRun::FWhiteSpaceTextRun

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/WhiteSpaceTextRun.cpp, строка 41 · function

```
FWhiteSpaceTextRun::FWhiteSpaceTextRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & InStyle,const FTextRange & InRange,int32 InNumSpacesPerTab)
```

AST · строки 41–49

```
42 Инициализирует — : FSlateTextRun(InRunInfo, InText, InStyle, InRange) , NumSpacesPerTab(InNumSpacesPerTab)
46 Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasure = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
47 Записывает в TabWidth значение FontMeasure->Measure( TEXT("\t"), 0, 1, Style.Font, true, 1.0f ).X
48 Записывает в SpaceWidth значение FontMeasure->Measure( TEXT(" "), 0, 1, Style.Font, true, 1.0f ).X
```

<a id="sym-226847"></a>

## FWhiteSpaceTextRun::Create

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/WhiteSpaceTextRun.h, строка 12 · prototype

```
TSharedRef<FWhiteSpaceTextRun> FWhiteSpaceTextRun::Create(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & Style,const FTextRange & InRange,int32 NumSpacesPerTab)
```

[Разбор связанной реализации](symbols-0227.md#sym-226844)

<a id="sym-226848"></a>

## FWhiteSpaceTextRun::Measure

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/WhiteSpaceTextRun.h, строка 15 · prototype

```
FVector2D FWhiteSpaceTextRun::Measure(int32 StartIndex,int32 EndIndex,float Scale,const FRunTextContext & TextContext) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226845)

<a id="sym-226849"></a>

## FWhiteSpaceTextRun::FWhiteSpaceTextRun

Plugins/Experimental/CodeEditor/Source/CodeEditor/Private/WhiteSpaceTextRun.h, строка 18 · prototype

```
FWhiteSpaceTextRun::FWhiteSpaceTextRun(const FRunInfo & InRunInfo,const TSharedRef<const FString> & InText,const FTextBlockStyle & InStyle,const FTextRange & InRange,int32 InNumSpacesPerTab)
```

[Разбор связанной реализации](symbols-0227.md#sym-226846)

<a id="sym-226850"></a>

## FCodeViewPlugin::StartupModule

Plugins/Experimental/CodeView/Source/CodeView/Private/CodeViewPlugin.cpp, строка 14 · function

```
void FCodeViewPlugin::StartupModule()
```

Передаёт управление OnExtendActorDetails.AddRaw с аргументами this, &FCodeViewPlugin::AddCodeViewCategory. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает OnExtendActorDetails.AddRaw(this, &FCodeViewPlugin::AddCodeViewCategory)
```

<a id="sym-226851"></a>

## FCodeViewPlugin::ShutdownModule

Plugins/Experimental/CodeView/Source/CodeView/Private/CodeViewPlugin.cpp, строка 19 · function

```
void FCodeViewPlugin::ShutdownModule()
```

Передаёт управление OnExtendActorDetails.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает OnExtendActorDetails.RemoveAll(this)
```

<a id="sym-226852"></a>

## FCodeViewPlugin::AddCodeViewCategory

Plugins/Experimental/CodeView/Source/CodeView/Private/CodeViewPlugin.cpp, строка 25 · function

```
void FCodeViewPlugin::AddCodeViewCategory(IDetailLayoutBuilder & DetailBuilder,const FGetSelectedActors & GetSelectedActors)
```

AST · строки 25–51

```
27 Объявляет — ISourceCodeAccessModule* SourceCodeAccessModule = FModuleManager::GetModulePtr<ISourceCodeAccessModule>("SourceCodeAccess");
28 Если (SourceCodeAccessModule != nullptr && SourceCodeAccessModule->GetAccessor().CanAccessSourceCode())
30   Объявляет — TSharedRef< CodeView::SCodeView > CodeViewWidget = SNew( CodeView::SCodeView ) .GetSelectedActors( GetSelectedActors );
38   Объявляет — const bool bShouldInitiallyExpand = CodeViewWidget->IsReadyToPopulate();
40   Операция — DetailBuilder.EditCategory( "CodeView", NSLOCTEXT("ActorDetails", "CodeViewSection", "Code View"), ECategoryPriority::Uncommon ) .InitiallyCollapsed( !bShouldInitiallyExpand ) // The expansion state should not be restored .RestoreExpansionState( false ) .OnExpansionChanged( FOnBooleanValueChanged::CreateSP( CodeViewWidget, &CodeView::SCodeView::OnDetailSectionExpansionChanged ) ) .AddCustomRow( NSLOCTEXT("ActorDetails", "CodeViewSection", "Code View") ) [ // @todo editcode1: Width of item is too big for detail view?! CodeViewWidget ]
```

<a id="sym-226853"></a>

## CodeView::Helpers::FTreeItemSorter::operator ()

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 30 · function

```
bool CodeView::Helpers::FTreeItemSorter::operator ()(const FTreeItemPtr & A,const FTreeItemPtr & B) const
```

AST · строки 30–40

```
32 Объявляет — const auto* ItemA = A.Get();
33 Объявляет — const auto* ItemB = B.Get();
34 Если ( ItemA != NULL && ItemB != NULL )
36   Возвращает ItemA->GetAsString() < ItemB->GetAsString()
39 Возвращает false
```

<a id="sym-226854"></a>

## CodeView::Helpers::PassesFilter

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 45 · function

```
bool CodeView::Helpers::PassesFilter(const FTreeItem & TreeItem,const ECustomColumnMode::Type CustomColumnMode,const FString & FilterText)
```

AST · строки 45–54

```
47 Если ( ( FilterText.IsEmpty() || // No filter text, so always passes search TreeItem.GetAsString().Contains(FilterText) ) )
50   Возвращает true
53 Возвращает TreeItem.ModuleName.Contains(FilterText)
```

<a id="sym-226855"></a>

## CodeView::Helpers::MakeCustomColumnComboText

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 56 · function

```
FText CodeView::Helpers::MakeCustomColumnComboText(const ECustomColumnMode::Type & Mode)
```

AST · строки 56–74

```
58 Объявляет — FText ModeName;
59 Выбор ветви — switch( Mode )
61   Ветка ECustomColumnMode::None
62     Записывает в ModeName значение LOCTEXT("CustomColumnMode_None", " - ")
63     Выходит из ближайшего цикла или switch — break;
65   Ветка ECustomColumnMode::ModuleName
66     Записывает в ModeName значение LOCTEXT("CustomColumnMode_ModuleName", "Module")
67     Выходит из ближайшего цикла или switch — break;
69   Ветка default
70     Вызывает ensure(0)
71     Выходит из ближайшего цикла или switch — break;
73 Возвращает ModeName
```

<a id="sym-226856"></a>

## CodeView::SCodeViewTreeRow::SLATE_BEGIN_ARGS

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 86 · function

```
CodeView::SCodeViewTreeRow::SLATE_BEGIN_ARGS(SCodeViewTreeRow)
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-226857"></a>

## CodeView::SCodeViewTreeRow::SLATE_ARGUMENT

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 89 · function

```
CodeView::SCodeViewTreeRow::SLATE_ARGUMENT(TSharedPtr<SCodeView>,CodeView)
```

Границы Ctags · строки 89–104

```
100 Записывает в CodeViewWeak значение InArgs._CodeView
101 Записывает в Item значение InArgs._Item
103 Вызывает SMultiColumnTableRow< FTreeItemPtr >::Construct( FSuperRowType::FArguments(), InOwnerTableView )
```

<a id="sym-226858"></a>

## CodeView::SCodeViewTreeRow::GenerateWidgetForColumn

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 108 · function

```
TSharedRef<SWidget> CodeView::SCodeViewTreeRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 108–136

```
111 Объявляет — auto ItemWidget = CodeViewWeak.Pin()->GenerateWidgetForItemAndColumn( Item, ColumnName );
113 Если ( ColumnName == ColumnID_ClassesAndFunctions )
116   Возвращает SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() [ SNew( SExpanderArrow, SharedThis(this) ) ] +SHorizontalBox::Slot() .AutoWidth() [ ItemWidget ]
131 Иначе
134   Возвращает ItemWidget
```

<a id="sym-226859"></a>

## CodeView::SCodeView::Construct

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 149 · function

```
void CodeView::SCodeView::Construct(const FArguments & InArgs)
```

AST · строки 149–333

```
151 Записывает в TotalClassesAndFunctions значение 0
155 Записывает в CurrentCustomColumnMode значение ECustomColumnMode::None
158 Записывает в GetSelectedActorsDelegate значение InArgs._GetSelectedActors
159 Вызывает check( GetSelectedActorsDelegate.IsBound() )
163 Объявляет — static TArray< TSharedPtr< ECustomColumnMode::Type > > CustomColumnModeOptions;
164 Если ( CustomColumnModeOptions.Num() == 0 )
166   Цикл — for( auto CurModeIndex = 0; CurModeIndex < ECustomColumnMode::Count; ++CurModeIndex )
168     Вызывает CustomColumnModeOptions.Add( MakeShareable( new ECustomColumnMode::Type( ( ECustomColumnMode::Type )CurModeIndex ) ) )
172 Операция — struct Local { static FText MakeCustomColumnComboToolTipText(const ECustomColumnMode::Type& Mode) { FText ToolTipText; switch( Mode ) { case ECustomColumnMode::None: ToolTipText = LOCTEXT("CustomColumnModeToolTip_None", "Hides all extra function info"); break; case ECustomColumnMode::ModuleName: ToolTipText = LOCTEXT("CustomColumnModeToolTip_ModuleName", "Displays the name of the module each function resides within"); break; default: ensure(0); break; } return ToolTipText; } static TSharedRef< SWidget > MakeCustomColumnComboButtonItemWidget( TSharedPtr< ECustomColumnMode::Type > Mode ) { return SNew( STextBlock ) .Text( Helpers::MakeCustomColumnComboText( *Mode ) ) .ToolTipText( MakeCustomColumnComboToolTipText( *Mode ) ) ; } }
207 Объявляет — TSharedRef< SHeaderRow > HeaderRowWidget = SNew( SHeaderRow ) /** Class/Function label column */ + SHeaderRow::Column( ColumnID_ClassesAndFunctions ) .FillWidth( 0.80f ) [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() .Padding( 0.0f, 3.0f, 0.0f, 0.0f ) [ SNew( STextBlock ) .Text( LOCTEXT("TreeColumn_FunctionLabel", "Function") ) ] ] /** Customizable data column */ + SHeaderRow::Column( ColumnID_Custom ) .FillWidth( 0.20f ) [ SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() .Padding( 0.0f, 3.0f, 0.0f, 0.0f ) [ SNew( STextBlock ) .Text( LOCTEXT("TreeColumn_CustomColumn", "Info") ) ] +SHorizontalBox::Slot() .AutoWidth() .Padding( 5.0f, 0.0f, 0.0f, 0.0f ) [ SAssignNew( CustomColumnModeComboBox, SCustomColumnModeComboBoxType ) .ContentPadding(FMargin(1)) .ToolTipText( LOCTEXT("CustomColumnModeComboBox_ToolTip", "Choose what type of information to display in this column") ) .OptionsSource( &CustomColumnModeOptions ) .OnGenerateWidget_Static( &Local::MakeCustomColumnComboButtonItemWidget ) .OnSelectionChanged( this, &SCodeView::OnCustomColumnModeChanged ) // Synchronize the initial custom column mode selection .InitiallySelectedItem( CustomColumnModeOptions[ CurrentCustomColumnMode ] ) [ SNew(STextBlock) .Text(this, &SCodeView::GetSelectedModeText) ] ] ] ;
259 Операция — ChildSlot [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() [ SNew( SVerticalBox ) +SVerticalBox::Slot() .AutoHeight() .Padding( 2.0f, 0.0f ) [ SAssignNew( FilterTextBoxWidget, SSearchBox ) .ToolTipText( LOCTEXT("FilterSearchHint", "Type here to search functions") ) .OnTextChanged( this, &SCodeView::OnFilterTextChanged ) .OnTextCommitted( this, &SCodeView::OnFilterTextCommitted ) ] // The filter status line; shows how many items made it past the filter +SVerticalBox::Slot() .AutoHeight() .HAlign( HAlign_Center ) [ SNew( STextBlock ) .Visibility( this, &SCodeView::GetFilterStatusVisibility ) .Text( this, &SCodeView::GetFilterStatusText ) .ColorAndOpacity( this, &SCodeView::GetFilterStatusTextColor ) ] +SVerticalBox::Slot() .AutoHeight() // NOTE: We enforce a fixed height to avoid weird list scrolling issues while embedded within the details view .MaxHeight( 200.0f ) [ SAssignNew( CodeTreeView, SCodeTreeView ) // Currently, we only need single-selection for this tree .SelectionMode( ESelectionMode::Single ) // Point the tree to our array of root-level items. Whenever this changes, we'll call RequestTreeRefresh() .TreeItemsSource( &RootTreeItems ) // Find out when the user selects something in the tree .OnSelectionChanged( this, &SCodeView::OnTreeSelectionChanged ) // Called when the user double-clicks with LMB on an item in the list .OnMouseButtonDoubleClick( this, &SCodeView::OnTreeDoubleClick ) // Called to child items for any given parent item .OnGetChildren( this, &SCodeView::OnGetChildrenForTree ) // Generates the actual widget for a tree item .OnGenerateRow( this, &SCodeView::OnGenerateRowForTree ) // Header for the tree .HeaderRow( HeaderRowWidget ) ] ] ]
320 Вызывает HeaderRowWidget->EnableToolTipForceField( true )
323 Вызывает FSourceCodeNavigation::AccessOnSymbolQueryFinished().AddSP( SharedThis( this ), &SCodeView::OnSymbolQueryFinished )
329 Если ( bReadyToPopulate )
331   Вызывает Populate()
```

<a id="sym-226860"></a>

## CodeView::SCodeView::Construct::Local::MakeCustomColumnComboToolTipText

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 174 · function

```
FText CodeView::SCodeView::Construct::Local::MakeCustomColumnComboToolTipText(const ECustomColumnMode::Type & Mode)
```

AST · строки 174–192

```
176 Объявляет — FText ToolTipText;
177 Выбор ветви — switch( Mode )
179   Ветка ECustomColumnMode::None
180     Записывает в ToolTipText значение LOCTEXT("CustomColumnModeToolTip_None", "Hides all extra function info")
181     Выходит из ближайшего цикла или switch — break;
183   Ветка ECustomColumnMode::ModuleName
184     Записывает в ToolTipText значение LOCTEXT("CustomColumnModeToolTip_ModuleName", "Displays the name of the module each function resides within")
185     Выходит из ближайшего цикла или switch — break;
187   Ветка default
188     Вызывает ensure(0)
189     Выходит из ближайшего цикла или switch — break;
191 Возвращает ToolTipText
```

<a id="sym-226861"></a>

## CodeView::SCodeView::Construct::Local::MakeCustomColumnComboButtonItemWidget

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 195 · function

```
TSharedRef<SWidget> CodeView::SCodeView::Construct::Local::MakeCustomColumnComboButtonItemWidget(TSharedPtr<ECustomColumnMode::Type> Mode)
```

AST · строки 195–202

```
197 Возвращает SNew( STextBlock ) .Text( Helpers::MakeCustomColumnComboText( *Mode ) ) .ToolTipText( MakeCustomColumnComboToolTipText( *Mode ) )
```

<a id="sym-226862"></a>

## CodeView::SCodeView::~SCodeView

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 336 · function

```
CodeView::SCodeView::~SCodeView()
```

AST · строки 336–340

```
339 Вызывает FSourceCodeNavigation::AccessOnSymbolQueryFinished().RemoveAll( this )
```

<a id="sym-226863"></a>

## CodeView::SCodeView::Populate

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 343 · function

```
void CodeView::SCodeView::Populate()
```

AST · строки 343–446

```
345 Вызывает ensure( bReadyToPopulate == true )
347 Если ( GetSelectedActorsDelegate.IsBound() )
349   Записывает в TotalClassesAndFunctions значение 0
350   Вызывает RootTreeItems.Empty()
351   Вызывает CodeTreeView->ClearSelection()
352   Вызывает SignatureToTreeItemMap.Reset()
353   Вызывает ClassNameToTreeItemMap.Reset()
355   Объявляет — TArray< AActor* > SelectedActors;
356   Цикл — for( TArray< TWeakObjectPtr< AActor > >::TConstIterator It( GetSelectedActorsDelegate.Execute() ); It ; ++It )
358     Объявляет — AActor* Actor = static_cast<AActor*>( It->Get() );
359     Вызывает SelectedActors.Add( Actor )
363   Объявляет — TArray< FSourceCodeNavigation::FEditCodeMenuClass > Classes;
364   Вызывает FSourceCodeNavigation::GatherFunctionsForActors( SelectedActors, FSourceCodeNavigation::EGatherMode::ClassesAndFunctions, Classes )
365   Цикл — for( int32 CurClassIndex = 0; CurClassIndex < Classes.Num(); ++CurClassIndex )
367     Объявляет — FSourceCodeNavigation::FEditCodeMenuClass& CurClass = Classes[ CurClassIndex ];
370     Объявляет — TSharedPtr< FClassTreeItem > ClassTreeItemPtr( new FClassTreeItem() );
371     Записывает в ClassTreeItemPtr->ClassName значение CurClass.Name
372     Записывает в ClassTreeItemPtr->bIsCompleteList значение CurClass.bIsCompleteList
373     Записывает в ClassTreeItemPtr->ModuleName значение CurClass.ModuleName
374     Записывает в ClassTreeItemPtr->AnyFunctionSymbolName значение FString()
375     Операция — ++TotalClassesAndFunctions
377     Объявляет — bool bAnyChildFunctionPassedFilter = false;
378     Объявляет — TArray< FTreeItemPtr > FunctionList;
380     Цикл — for( TArray< FSourceCodeNavigation::FFunctionSymbolInfo >::TConstIterator CurFunctionIt( CurClass.Functions ); CurFunctionIt; ++CurFunctionIt )
382       Объявляет — const FSourceCodeNavigation::FFunctionSymbolInfo& FunctionSymbolInfo = *CurFunctionIt;
383       Объявляет — const FString& FunctionSymbolName = FunctionSymbolInfo.SymbolName;
386       Объявляет — FString FunctionOnly = FunctionSymbolName;
387       Объявляет — const int32 ClassDelimeterPos = FunctionSymbolName.Find( TEXT( "::" ) );
388       Если ( ClassDelimeterPos != INDEX_NONE )
391         Записывает в FunctionOnly значение FunctionSymbolName.Mid( ClassDelimeterPos + 2 )
396       Объявляет — TSharedPtr< FFunctionTreeItem > FunctionTreeItemPtr( new FFunctionTreeItem() );
397       Записывает в FunctionTreeItemPtr->FunctionName значение FunctionOnly
398       Записывает в FunctionTreeItemPtr->FunctionSymbolName значение FunctionSymbolName
399       Записывает в FunctionTreeItemPtr->ModuleName значение FunctionSymbolInfo.ModuleName
400       Операция — ++TotalClassesAndFunctions
402       Если ( ClassTreeItemPtr->AnyFunctionSymbolName.IsEmpty() )
404         Записывает в ClassTreeItemPtr->AnyFunctionSymbolName значение FunctionTreeItemPtr->FunctionSymbolName
407       Если ( Helpers::PassesFilter( *FunctionTreeItemPtr, CurrentCustomColumnMode, FilterTextBoxWidget->GetText().ToString() ) )
409         Записывает в bAnyChildFunctionPassedFilter значение true
411         Вызывает SignatureToTreeItemMap.Add( FunctionSymbolName, FunctionTreeItemPtr )
412         Вызывает FunctionList.Add( FunctionTreeItemPtr )
418     Если ( bAnyChildFunctionPassedFilter || Helpers::PassesFilter( *ClassTreeItemPtr, CurrentCustomColumnMode, FilterTextBoxWidget->GetText().ToString() ) )
421       Вызывает SignatureToTreeItemMap.Add( CurClass.Name, ClassTreeItemPtr )
422       Вызывает RootTreeItems.Add( ClassTreeItemPtr )
426     Вызывает FunctionList.Sort( Helpers::FTreeItemSorter() )
428     Вызывает ClassNameToTreeItemMap.Add( CurClass.Name, FunctionList )
435   Вызывает CodeTreeView->RequestTreeRefresh()
439   Объявляет — const auto bShouldAlwaysExpand = true;
440   Объявляет — const auto bShouldExpand = bShouldAlwaysExpand || IsFilterActive();
441   Цикл — for( auto CurItemIndex = 0; CurItemIndex < RootTreeItems.Num(); ++CurItemIndex )
443     Вызывает CodeTreeView->SetItemExpansion( RootTreeItems[ CurItemIndex ], bShouldExpand )
```

<a id="sym-226864"></a>

## CodeView::SCodeView::GetCustomColumnTextForTreeItem

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 449 · function

```
FText CodeView::SCodeView::GetCustomColumnTextForTreeItem(FTreeItemPtr TreeItem) const
```

AST · строки 449–461

```
451 Объявляет — FText CustomColumnText = FText::GetEmpty();
453 Выбор ветви — switch( CurrentCustomColumnMode )
455   Ветка ECustomColumnMode::ModuleName
456     Записывает в CustomColumnText значение FText::FromString(TreeItem->ModuleName)
457     Выходит из ближайшего цикла или switch — break;
458 Операция — ;
460 Возвращает CustomColumnText
```

<a id="sym-226865"></a>

## CodeView::SCodeView::GenerateWidgetForItemAndColumn

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 464 · function

```
TSharedRef<SWidget> CodeView::SCodeView::GenerateWidgetForItemAndColumn(FTreeItemPtr Item,const FName ColumnID) const
```

AST · строки 464–562

```
467 Объявляет — const FSlateBrush* IconBrush = NULL;
468 Объявляет — FText IconToolTipText;
469 Если ( Item->GetType() == ETreeItemType::Class )
471   Записывает в IconBrush значение FAppStyle::GetBrush( TEXT( "CodeView.ClassIcon" ) )
472   Записывает в IconToolTipText значение LOCTEXT("ClassIconToolTip", "Class")
474 Иначе
474   Если ( ensure( Item->GetType() == ETreeItemType::Function ) )
476     Записывает в IconBrush значение FAppStyle::GetBrush( TEXT( "CodeView.FunctionIcon" ) )
477     Записывает в IconToolTipText значение LOCTEXT("FunctionIconToolTip", "Function")
480 Объявляет — TSharedPtr< SHorizontalBox > TableRowContent;
482 Если ( ColumnID == ColumnID_ClassesAndFunctions )
485   Объявляет — bool bShowThrobber = false;
486   Если ( Item->GetType() == ETreeItemType::Class )
488     Объявляет — const FClassTreeItem& ClassTreeItem = static_cast< FClassTreeItem& >( *Item );
489     Если ( !ClassTreeItem.bIsCompleteList)
491       Записывает в bShowThrobber значение true
495   Записывает в TableRowContent значение SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding( 0.0f, 0.0f, 6.0f, 0.0f ) [ SNew( SImage ) .Image( IconBrush ) .ToolTipText( IconToolTipText ) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew( STextBlock ) .Text( FText::FromString(Item->GetAsString()) ) // Bind our filter text as the highlight string for the text block, so that when the user // starts typing search criteria, this text highlights .HighlightText( this, &SCodeView::GetFilterText ) // Use the module name as the tool-tip .ToolTipText( FText::FromString(Item->ModuleName) ) ]
523   Если ( bShowThrobber )
525     Операция — TableRowContent->AddSlot() .AutoWidth() .Padding( 20.0f, 0.0f, 0.0f, 0.0f ) [ SNew( SThrobber ) .PieceImage( FAppStyle::GetBrush("SmallThrobber.Chunk") ) .NumPieces( 3 ) .Animate( SThrobber::Opacity ) ]
537 Иначе
537   Если ( ensure( ColumnID == ColumnID_Custom ) )
539     Записывает в TableRowContent значение SNew( SHorizontalBox ) +SHorizontalBox::Slot() .AutoWidth() .Padding( 0.0f, 3.0f, 0.0f, 0.0f ) [ SNew( STextBlock ) // Bind a delegate for custom text for this item's row .Text( this, &SCodeView::GetCustomColumnTextForTreeItem, Item ) // Bind our filter text as the highlight string for the text block, so that when the user // starts typing search criteria, this text highlights .HighlightText( this, &SCodeView::GetFilterText ) // Use a slightly darker text color for the info column. We want the label to stand out over this. .ColorAndOpacity( FLinearColor( 0.6f, 0.6f, 0.6f ) ) ]
561 Возвращает TableRowContent.ToSharedRef()
```

<a id="sym-226866"></a>

## CodeView::SCodeView::IsReadyToPopulate

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 564 · function

```
bool CodeView::SCodeView::IsReadyToPopulate() const
```

AST · строки 564–567

```
566 Возвращает bReadyToPopulate
```

<a id="sym-226867"></a>

## CodeView::SCodeView::OnDetailSectionExpansionChanged

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 569 · function

```
void CodeView::SCodeView::OnDetailSectionExpansionChanged(bool bIsExpanded)
```

AST · строки 569–577

```
571 Записывает в bReadyToPopulate значение bIsExpanded
572 Если ( bReadyToPopulate )
575   Вызывает Populate()
```

<a id="sym-226868"></a>

## CodeView::SCodeView::OnGenerateRowForTree

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 580 · function

```
TSharedRef<ITableRow> CodeView::SCodeView::OnGenerateRowForTree(FTreeItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 580–586

```
582 Возвращает SNew( SCodeViewTreeRow, OwnerTable ) .CodeView( SharedThis( this ) ) .Item( Item )
```

<a id="sym-226869"></a>

## CodeView::SCodeView::OnGetChildrenForTree

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 589 · function

```
void CodeView::SCodeView::OnGetChildrenForTree(FTreeItemPtr Parent,TArray<FTreeItemPtr> & OutChildren)
```

AST · строки 589–605

```
591 Если ( Parent.IsValid() )
594   Если ( Parent->GetType() == ETreeItemType::Class )
597     Объявляет — const auto& ClassFunctions = ClassNameToTreeItemMap.FindChecked( Parent->GetAsString() );
598     Цикл — for( auto CurFunctionIndex = 0; CurFunctionIndex < ClassFunctions.Num(); ++CurFunctionIndex )
600       Объявляет — auto& CurFunctionTreeItem = ClassFunctions[ CurFunctionIndex ];
601       Вызывает OutChildren.Add( CurFunctionTreeItem )
```

<a id="sym-226870"></a>

## CodeView::SCodeView::OnTreeSelectionChanged

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 608 · function

```
void CodeView::SCodeView::OnTreeSelectionChanged(FTreeItemPtr TreeItem,ESelectInfo::Type)
```

AST · строки 608–611

```
609 Пустое тело функции.
```

<a id="sym-226871"></a>

## CodeView::SCodeView::OnTreeDoubleClick

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 614 · function

```
void CodeView::SCodeView::OnTreeDoubleClick(FTreeItemPtr TreeItem)
```

AST · строки 614–635

```
617 Если ( TreeItem->GetType() == ETreeItemType::Function )
619   Объявляет — auto const& FunctionTreeItem = StaticCastSharedPtr< FFunctionTreeItem >( TreeItem );
622   Объявляет — const bool bIgnoreLineNumber = false;
623   Вызывает FSourceCodeNavigation::NavigateToFunctionSourceAsync( FunctionTreeItem->FunctionSymbolName, FunctionTreeItem->ModuleName, bIgnoreLineNumber )
625 Иначе
627   Объявляет — auto const& ClassTreeItem = StaticCastSharedPtr< FClassTreeItem >( TreeItem );
629   Если ( !ClassTreeItem->AnyFunctionSymbolName.IsEmpty() )
631     Объявляет — const bool bIgnoreLineNumber = true;
632     Вызывает FSourceCodeNavigation::NavigateToFunctionSourceAsync( ClassTreeItem->AnyFunctionSymbolName, ClassTreeItem->ModuleName, bIgnoreLineNumber )
```

<a id="sym-226872"></a>

## CodeView::SCodeView::OnFilterTextChanged

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 639 · function

```
void CodeView::SCodeView::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 639–645

```
641 Если ( bReadyToPopulate )
643   Вызывает Populate()
```

<a id="sym-226873"></a>

## CodeView::SCodeView::OnFilterTextCommitted

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 648 · function

```
void CodeView::SCodeView::OnFilterTextCommitted(const FText & InFilterText,ETextCommit::Type CommitInfo)
```

AST · строки 648–667

```
652 Если ( CommitInfo == ETextCommit::OnEnter )
655   Если ( !FilterTextBoxWidget->GetText().IsEmpty() )
660   Ветка препроцессора — #if( 0 ) // NOTE: We're experimenting with leaving the filter active after committing text
663     Вызывает FilterTextBoxWidget->SetText( FText::GetEmpty() )
```

<a id="sym-226874"></a>

## CodeView::SCodeView::GetFilterStatusVisibility

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 670 · function

```
EVisibility CodeView::SCodeView::GetFilterStatusVisibility() const
```

AST · строки 670–673

```
672 Возвращает IsFilterActive() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-226875"></a>

## CodeView::SCodeView::GetFilterStatusText

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 676 · function

```
FText CodeView::SCodeView::GetFilterStatusText() const
```

AST · строки 676–688

```
678 Объявляет — FFormatNamedArguments Args;
679 Вызывает Args.Add(TEXT("TotalClassesAndFunctions"), TotalClassesAndFunctions)
680 Вызывает Args.Add(TEXT("VisibleClassesAndFunctions"), SignatureToTreeItemMap.Num())
682 Если ( SignatureToTreeItemMap.Num() == 0 )
684   Возвращает FText::Format(LOCTEXT("ShowingNoFunctions", "No matching items ({TotalClassesAndFunctions} total)"), Args)
687 Возвращает FText::Format(LOCTEXT("ShowingOnlySomeFunctions", "Showing {VisibleClassesAndFunctions} of {TotalClassesAndFunctions} items"), Args)
```

<a id="sym-226876"></a>

## CodeView::SCodeView::GetFilterStatusTextColor

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 690 · function

```
FSlateColor CodeView::SCodeView::GetFilterStatusTextColor() const
```

AST · строки 690–702

```
692 Если ( SignatureToTreeItemMap.Num() == 0 )
695   Возвращает FLinearColor( 1.0f, 0.4f, 0.4f )
697 Иначе
700   Возвращает FLinearColor( 0.4f, 1.0f, 0.4f )
```

<a id="sym-226877"></a>

## CodeView::SCodeView::IsFilterActive

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 705 · function

```
bool CodeView::SCodeView::IsFilterActive() const
```

AST · строки 705–708

```
707 Возвращает TotalClassesAndFunctions != SignatureToTreeItemMap.Num()
```

<a id="sym-226878"></a>

## CodeView::SCodeView::GetFilterButtonGlyph

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 711 · function

```
const FSlateBrush * CodeView::SCodeView::GetFilterButtonGlyph() const
```

AST · строки 711–721

```
713 Если ( IsFilterActive() )
715   Возвращает FAppStyle::GetBrush(TEXT("SceneOutliner.FilterCancel"))
717 Иначе
719   Возвращает FAppStyle::GetBrush(TEXT("SceneOutliner.FilterSearch"))
```

<a id="sym-226879"></a>

## CodeView::SCodeView::GetFilterButtonToolTip

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 724 · function

```
FText CodeView::SCodeView::GetFilterButtonToolTip() const
```

AST · строки 724–727

```
726 Возвращает IsFilterActive() ? LOCTEXT("ClearSearchFilter", "Clear search filter") : LOCTEXT("StartSearching", "Search")
```

<a id="sym-226880"></a>

## CodeView::SCodeView::GetFilterText

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 729 · function

```
FText CodeView::SCodeView::GetFilterText() const
```

Возвращает результат FilterTextBoxWidget->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 729–732

```
731 Возвращает FilterTextBoxWidget->GetText()
```

<a id="sym-226881"></a>

## CodeView::SCodeView::OnCustomColumnModeChanged

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 734 · function

```
void CodeView::SCodeView::OnCustomColumnModeChanged(TSharedPtr<ECustomColumnMode::Type> NewSelection,ESelectInfo::Type)
```

AST · строки 734–743

```
736 Записывает в CurrentCustomColumnMode значение *NewSelection
738 Если ( bReadyToPopulate )
741   Вызывает Populate()
```

<a id="sym-226882"></a>

## CodeView::SCodeView::OnSymbolQueryFinished

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 746 · function

```
void CodeView::SCodeView::OnSymbolQueryFinished()
```

AST · строки 746–753

```
748 Если ( bReadyToPopulate )
751   Вызывает Populate()
```

<a id="sym-226883"></a>

## CodeView::SCodeView::GetSelectedModeText

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.cpp, строка 755 · function

```
FText CodeView::SCodeView::GetSelectedModeText() const
```

AST · строки 755–761

```
757 Объявляет — TSharedPtr< ECustomColumnMode::Type > Selected = CustomColumnModeComboBox->GetSelectedItem();
758 Возвращает (Selected.IsValid()) ? Helpers::MakeCustomColumnComboText(*Selected) : FText::GetEmpty()
```

<a id="sym-226884"></a>

## CodeView::FTreeItem::FTreeItem

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 38 · function

```
CodeView::FTreeItem::FTreeItem()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-226885"></a>

## CodeView::FTreeItem::~FTreeItem

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 42 · function

```
CodeView::FTreeItem::~FTreeItem()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-226886"></a>

## CodeView::FTreeItem::GetType

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 46 · prototype

```
ETreeItemType::Type CodeView::FTreeItem::GetType() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-226887"></a>

## CodeView::FTreeItem::GetAsString

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 48 · prototype

```
const FString & CodeView::FTreeItem::GetAsString() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-226888"></a>

## CodeView::FClassTreeItem::GetType

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 60 · function

```
ETreeItemType::Type CodeView::FClassTreeItem::GetType() const
```

AST · строки 60–63

```
62 Возвращает ETreeItemType::Class
```

<a id="sym-226889"></a>

## CodeView::FClassTreeItem::GetAsString

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 65 · function

```
const FString & CodeView::FClassTreeItem::GetAsString() const
```

Границы Ctags · строки 65–68

```
67 Возвращает ClassName
```

<a id="sym-226890"></a>

## CodeView::FClassTreeItem::~FClassTreeItem

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 70 · function

```
CodeView::FClassTreeItem::~FClassTreeItem()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-226891"></a>

## CodeView::FFunctionTreeItem::GetType

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 88 · function

```
ETreeItemType::Type CodeView::FFunctionTreeItem::GetType() const
```

AST · строки 88–91

```
90 Возвращает ETreeItemType::Function
```

<a id="sym-226892"></a>

## CodeView::FFunctionTreeItem::GetAsString

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 93 · function

```
const FString & CodeView::FFunctionTreeItem::GetAsString() const
```

Границы Ctags · строки 93–96

```
95 Возвращает FunctionName
```

<a id="sym-226893"></a>

## CodeView::FFunctionTreeItem::~FFunctionTreeItem

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 98 · function

```
CodeView::FFunctionTreeItem::~FFunctionTreeItem()
```

AST · строки 98–98

```
98 Пустое тело функции.
```

<a id="sym-226894"></a>

## CodeView::SCodeView::SLATE_BEGIN_ARGS

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 144 · function

```
CodeView::SCodeView::SLATE_BEGIN_ARGS(SCodeView)
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-226895"></a>

## CodeView::SCodeView::SLATE_EVENT

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 146 · prototype

```
CodeView::SCodeView::SLATE_EVENT(FGetSelectedActors,GetSelectedActors)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-226896"></a>

## CodeView::SCodeView::~SCodeView

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 158 · prototype

```
CodeView::SCodeView::~SCodeView()
```

[Разбор связанной реализации](symbols-0227.md#sym-226862)

Комментарий исходника

```
SCodeView destructor
```

<a id="sym-226897"></a>

## CodeView::SCodeView::GenerateWidgetForItemAndColumn

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 161 · prototype

```
TSharedRef<SWidget> CodeView::SCodeView::GenerateWidgetForItemAndColumn(FTreeItemPtr Item,const FName ColumnID) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226865)

Комментарий исходника

```
Called by our list to generate a widget that represents the specified item at the specified column in the tree
```

<a id="sym-226898"></a>

## CodeView::SCodeView::OnDetailSectionExpansionChanged

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 164 · prototype

```
void CodeView::SCodeView::OnDetailSectionExpansionChanged(bool bIsExpanded)
```

[Разбор связанной реализации](symbols-0227.md#sym-226867)

Комментарий исходника

```
Hooked up to the SDetailSection, so that it can notify the CodeView when it has been expanded
```

<a id="sym-226899"></a>

## CodeView::SCodeView::IsReadyToPopulate

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 167 · prototype

```
bool CodeView::SCodeView::IsReadyToPopulate() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226866)

Комментарий исходника

```
Returns true we're ready to populate the list.  This is used to set whether we should be initially expanded.
```

<a id="sym-226900"></a>

## CodeView::SCodeView::Populate

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 173 · prototype

```
void CodeView::SCodeView::Populate()
```

[Разбор связанной реализации](symbols-0227.md#sym-226863)

Комментарий исходника

```
Populates our data set
```

<a id="sym-226901"></a>

## CodeView::SCodeView::GetCustomColumnTextForTreeItem

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 176 · prototype

```
FText CodeView::SCodeView::GetCustomColumnTextForTreeItem(FTreeItemPtr TreeItem) const
```

[Разбор связанной реализации](symbols-0227.md#sym-226864)

Комментарий исходника

```
Gets text for the specified item to display in the custom column for the tree
```

<a id="sym-226902"></a>

## CodeView::SCodeView::OnGenerateRowForTree

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 179 · prototype

```
TSharedRef<ITableRow> CodeView::SCodeView::OnGenerateRowForTree(FTreeItemPtr Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0227.md#sym-226868)

Комментарий исходника

```
Called by STreeView to generate a table row for the specified item
```

<a id="sym-226903"></a>

## CodeView::SCodeView::OnGetChildrenForTree

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 182 · prototype

```
void CodeView::SCodeView::OnGetChildrenForTree(FTreeItemPtr Parent,TArray<FTreeItemPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0227.md#sym-226869)

Комментарий исходника

```
Called by STreeView to get child items for the specified parent item
```

<a id="sym-226904"></a>

## CodeView::SCodeView::OnTreeSelectionChanged

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 185 · prototype

```
void CodeView::SCodeView::OnTreeSelectionChanged(FTreeItemPtr TreeItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0227.md#sym-226870)

Комментарий исходника

```
Called by STreeView when the tree's selection has changed
```

<a id="sym-226905"></a>

## CodeView::SCodeView::OnTreeDoubleClick

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 188 · prototype

```
void CodeView::SCodeView::OnTreeDoubleClick(FTreeItemPtr TreeItem)
```

[Разбор связанной реализации](symbols-0227.md#sym-226871)

Комментарий исходника

```
Called by STreeView when the user double-clicks on an item in the tree
```

<a id="sym-226906"></a>

## CodeView::SCodeView::GetFilterText

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 193 · prototype

```
FText CodeView::SCodeView::GetFilterText() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226880)

Комментарий исходника

```
@return Returns the current filter text
```

<a id="sym-226907"></a>

## CodeView::SCodeView::OnFilterTextChanged

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 200 · prototype

```
void CodeView::SCodeView::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-0227.md#sym-226872)

Комментарий исходника

```
Called by the editable text control when the filter text is changed by the user

@param	InFilterText	The new text
```

<a id="sym-226908"></a>

## CodeView::SCodeView::OnFilterTextCommitted

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 203 · prototype

```
void CodeView::SCodeView::OnFilterTextCommitted(const FText & InFilterText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-0227.md#sym-226873)

Комментарий исходника

```
Called by the editable text control when a user presses enter or commits their text change
```

<a id="sym-226909"></a>

## CodeView::SCodeView::GetFilterButtonGlyph

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 210 · prototype

```
const FSlateBrush * CodeView::SCodeView::GetFilterButtonGlyph() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226878)

Комментарий исходника

```
Called by the filter button to get the image to display in the button

@return	Slate brush for the button to display
```

<a id="sym-226910"></a>

## CodeView::SCodeView::GetFilterButtonToolTip

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 213 · prototype

```
FText CodeView::SCodeView::GetFilterButtonToolTip() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226879)

Комментарий исходника

```
@return	The filter button tool-tip text
```

<a id="sym-226911"></a>

## CodeView::SCodeView::GetFilterStatusVisibility

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 216 · prototype

```
EVisibility CodeView::SCodeView::GetFilterStatusVisibility() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226874)

Комментарий исходника

```
@return	Returns whether the filter status line should be drawn
```

<a id="sym-226912"></a>

## CodeView::SCodeView::GetFilterStatusText

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 219 · prototype

```
FText CodeView::SCodeView::GetFilterStatusText() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226875)

Комментарий исходника

```
@return	Returns the filter status text
```

<a id="sym-226913"></a>

## CodeView::SCodeView::GetFilterStatusTextColor

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 222 · prototype

```
FSlateColor CodeView::SCodeView::GetFilterStatusTextColor() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226876)

Комментарий исходника

```
@return Returns color for the filter status text message, based on success of search filter
```

<a id="sym-226914"></a>

## CodeView::SCodeView::IsFilterActive

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 225 · prototype

```
bool CodeView::SCodeView::IsFilterActive() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226877)

Комментарий исходника

```
@return	Returns true if the filter is currently active
```

<a id="sym-226915"></a>

## CodeView::SCodeView::OnCustomColumnModeChanged

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 228 · prototype

```
void CodeView::SCodeView::OnCustomColumnModeChanged(TSharedPtr<ECustomColumnMode::Type> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0227.md#sym-226881)

Комментарий исходника

```
Called by our custom column mode combo box when a new mode is selected
```

<a id="sym-226916"></a>

## CodeView::SCodeView::OnSymbolQueryFinished

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 231 · prototype

```
void CodeView::SCodeView::OnSymbolQueryFinished()
```

[Разбор связанной реализации](symbols-0227.md#sym-226882)

Комментарий исходника

```
Called by FSourceCodeNavigation after a symbol query finishes
```

<a id="sym-226917"></a>

## CodeView::SCodeView::GetSelectedModeText

Plugins/Experimental/CodeView/Source/CodeView/Private/SCodeView.h, строка 234 · prototype

```
FText CodeView::SCodeView::GetSelectedModeText() const
```

[Разбор связанной реализации](symbols-0227.md#sym-226883)

Комментарий исходника

```
Helper method to set the displayed text for the mode combo box
```

<a id="sym-226918"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Plugins/Experimental/ColorCorrectRegions/Shaders/Private/ColorCorrectRegionsCommon.usf, строка 12 · prototype

```
PostProcessInput_0 SCREEN_PASS_TEXTURE_VIEWPORT(PostProcessInput_1)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-226919"></a>

## ComposureColorGradePerRange

Plugins/Experimental/ColorCorrectRegions/Shaders/Private/ColorCorrectRegionsCommon.usf, строка 171 · function

```
MaterialFloat3 ComposureColorGradePerRange(MaterialFloat3 ColorAP1,MaterialFloat4 ColorSaturation,MaterialFloat4 ColorContrast,MaterialFloat4 ColorGamma,MaterialFloat4 ColorGain,MaterialFloat4 ColorOffset)
```

AST · строки 171–179

```
173 Объявляет — MaterialFloat Luma = dot(ColorAP1, MaterialFloat3(0.2722287168, 0.6740817658, 0.0536895174));
174 Записывает в ColorAP1 значение max(0, lerp(Luma.xxx, ColorAP1, ColorSaturation.xyz * ColorSaturation.w))
175 Записывает в ColorAP1 значение pow(ColorAP1 * (5.55555555), ColorContrast.xyz * ColorContrast.w) * 0.18
176 Записывает в ColorAP1 значение pow(ColorAP1, 1.0 / (ColorGamma.xyz * ColorGamma.w))
177 Записывает в ColorAP1 значение ColorAP1 * (ColorGain.xyz * ColorGain.w) + (ColorOffset.xyz + ColorOffset.w)
178 Возвращает ColorAP1
```

<a id="sym-226920"></a>

## ReflectionAboutCustomWorldNormal

Plugins/Experimental/ColorCorrectRegions/Shaders/Private/ColorCorrectRegionsCommon.usf, строка 183 · function

```
MaterialFloat3 ReflectionAboutCustomWorldNormal(FMaterialPixelParameters Parameters,MaterialFloat3 WorldNormal,bool bNormalizeInputNormal)
```

AST · строки 183–191

```
185 Если (bNormalizeInputNormal)
187   Записывает в WorldNormal значение normalize(WorldNormal)
190 Возвращает -Parameters.CameraVector + WorldNormal * dot(WorldNormal, Parameters.CameraVector) * 2.0
```

<a id="sym-226921"></a>

## GetWorldPosition

Plugins/Experimental/ColorCorrectRegions/Shaders/Private/ColorCorrectRegionsCommon.usf, строка 194 · function

```
MaterialFloat3 GetWorldPosition(FMaterialPixelParameters Parameters)
```

AST · строки 194–197

```
196 Возвращает Parameters.AbsoluteWorldPosition
```

<a id="sym-226922"></a>

## GetPixelPosition

Plugins/Experimental/ColorCorrectRegions/Shaders/Private/ColorCorrectRegionsCommon.usf, строка 199 · function

```
MaterialFloat2 GetPixelPosition(FMaterialPixelParameters Parameters)
```

AST · строки 199–202

```
201 Возвращает Parameters.SvPosition.xy - MaterialFloat2(PostProcessOutput_ViewportMin)
```

<a id="sym-226923"></a>

## GetViewportUV

Plugins/Experimental/ColorCorrectRegions/Shaders/Private/ColorCorrectRegionsCommon.usf, строка 204 · function

```
MaterialFloat2 GetViewportUV(FMaterialPixelParameters Parameters)
```

AST · строки 204–207

```
206 Возвращает GetPixelPosition(Parameters) * PostProcessOutput_ViewportSizeInverse
```

<a id="sym-226924"></a>

## GetMaterialNormalRaw

Plugins/Experimental/ColorCorrectRegions/Shaders/Private/ColorCorrectRegionsCommon.usf, строка 209 · function

```
half3 GetMaterialNormalRaw(FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 209–212

```
211 Возвращает PixelMaterialInputs.Normal
```

<a id="sym-226925"></a>

## GetMaterialNormal

Plugins/Experimental/ColorCorrectRegions/Shaders/Private/ColorCorrectRegionsCommon.usf, строка 214 · function

```
half3 GetMaterialNormal(FMaterialPixelParameters Parameters,FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 214–219

```
216 Объявляет — half3 RetNormal;
217 Записывает в RetNormal значение GetMaterialNormalRaw(PixelMaterialInputs)
218 Возвращает RetNormal
```

<a id="sym-226926"></a>

## IsPostProcessInputSceneTexture

Plugins/Experimental/ColorCorrectRegions/Shaders/Private/ColorCorrectRegionsCommon.usf, строка 222 · function

```
bool IsPostProcessInputSceneTexture(const uint SceneTextureId)
```

AST · строки 222–225

```
224 Возвращает (SceneTextureId >= PPI_PostProcessInput0 && SceneTextureId <= PPI_PostProcessInput6)
```

<a id="sym-226927"></a>

## ViewportUVToSceneTextureUV

Plugins/Experimental/ColorCorrectRegions/Shaders/Private/ColorCorrectRegionsCommon.usf, строка 228 · function

```
MaterialFloat2 ViewportUVToSceneTextureUV(MaterialFloat2 ViewportUV,const uint SceneTextureId)
```

AST · строки 228–250

```
230 Если (IsPostProcessInputSceneTexture(SceneTextureId))
232   Выбор ветви — switch (SceneTextureId)
234     Ветка PPI_PostProcessInput0
235       Возвращает ViewportUV * PostProcessInput_0_UVViewportSize + PostProcessInput_0_UVViewportMin
236     Ветка PPI_PostProcessInput1
237       Возвращает ViewportUV * PostProcessInput_1_UVViewportSize + PostProcessInput_1_UVViewportMin
238     Ветка PPI_PostProcessInput2
239       Возвращает ViewportUV * PostProcessInput_2_UVViewportSize + PostProcessInput_2_UVViewportMin
240     Ветка PPI_PostProcessInput3
241       Возвращает ViewportUV * PostProcessInput_3_UVViewportSize + PostProcessInput_3_UVViewportMin
242     Ветка PPI_PostProcessInput4
243       Возвращает ViewportUV * PostProcessInput_4_UVViewportSize + PostProcessInput_4_UVViewportMin
244     Ветка default
245       Возвращает ViewportUV
249 Возвращает ViewportUVToBufferUV(ViewportUV)
```

<a id="sym-226928"></a>

## GetDefaultSceneTextureUV

Plugins/Experimental/ColorCorrectRegions/Shaders/Private/ColorCorrectRegionsCommon.usf, строка 253 · function

```
MaterialFloat2 GetDefaultSceneTextureUV(FMaterialPixelParameters Parameters,const uint SceneTextureId)
```

AST · строки 253–256

```
255 Возвращает ViewportUVToSceneTextureUV(GetViewportUV(Parameters), SceneTextureId)
```

<a id="sym-226929"></a>

## RotateAboutAxis

Plugins/Experimental/ColorCorrectRegions/Shaders/Private/ColorCorrectRegionsCommon.usf, строка 259 · function

```
MaterialFloat3 RotateAboutAxis(MaterialFloat4 NormalizedRotationAxisAndAngle,MaterialFloat3 PositionOnAxis,MaterialFloat3 Position)
```

AST · строки 259–275

```
262 Объявляет — MaterialFloat3 ClosestPointOnAxis = PositionOnAxis + NormalizedRotationAxisAndAngle.xyz * dot(NormalizedRotationAxisAndAngle.xyz, Position - PositionOnAxis);
264 Объявляет — MaterialFloat3 UAxis = Position - ClosestPointOnAxis;
265 Объявляет — MaterialFloat3 VAxis = cross(NormalizedRotationAxisAndAngle.xyz, UAxis);
266 Объявляет — MaterialFloat CosAngle;
267 Объявляет — MaterialFloat SinAngle;
268 Вызывает sincos(NormalizedRotationAxisAndAngle.w, SinAngle, CosAngle)
270 Объявляет — MaterialFloat3 R = UAxis * CosAngle + VAxis * SinAngle;
272 Объявляет — MaterialFloat3 RotatedPosition = ClosestPointOnAxis + R;
274 Возвращает RotatedPosition - Position
```

<a id="sym-226930"></a>

## RotateTranslateScale

Plugins/Experimental/ColorCorrectRegions/Shaders/Private/ColorCorrectRegionsCommon.usf, строка 277 · function

```
MaterialFloat3 RotateTranslateScale(MaterialFloat3 OriginalVec,MaterialFloat3 Translation,MaterialFloat3 Rotation,MaterialFloat3 Scale)
```

AST · строки 277–289

```
280 Объявляет — MaterialFloat3 Translated = (OriginalVec - Translation);
282 Объявляет — MaterialFloat3 RotatedZ = RotateAboutAxis(MaterialFloat4(MaterialFloat3(0.00000000, 0.00000000, 1.00000000), Rotation.b * -1), MaterialFloat3(0.00000000, 0.00000000, 0.00000000), Translated);
283 Объявляет — MaterialFloat3 RotatedTranslatedZ = (RotatedZ + Translated);
284 Объявляет — MaterialFloat3 RotatedY = RotateAboutAxis(MaterialFloat4(MaterialFloat3(0.00000000, 1.00000000, 0.00000000), Rotation.g), MaterialFloat3(0.00000000, 0.00000000, 0.00000000), RotatedTranslatedZ);
285 Объявляет — MaterialFloat3 RotatedTranslatedYZ = (RotatedY + RotatedTranslatedZ);
286 Объявляет — MaterialFloat3 RotatedX = RotateAboutAxis(MaterialFloat4(MaterialFloat3(1.00000000, 0.00000000, 0.00000000), Rotation.r), MaterialFloat3(0.00000000, 0.00000000, 0.00000000), RotatedTranslatedYZ);
287 Объявляет — MaterialFloat3 RotatedTranslated = (RotatedX + RotatedTranslatedYZ);
288 Возвращает (RotatedTranslated / (Scale))
```

<a id="sym-226931"></a>

## SceneTextureLookup

Plugins/Experimental/ColorCorrectRegions/Shaders/Private/ColorCorrectRegionsCommon.usf, строка 305 · function

```
float4 SceneTextureLookup(float2 UV,int SceneTextureIndex,bool bFiltered)
```

AST · строки 305–377

```
307 Ветка препроцессора — #if SHADING_PATH_DEFERRED
308   Объявляет — FScreenSpaceData ScreenSpaceData = GetScreenSpaceData(UV, false);
310 Выбор ветви — switch (SceneTextureIndex)
314   Ветка PPI_SceneColor
315     Возвращает float4(CalcSceneColor(UV), 0)
316   Ветка PPI_SeparateTranslucency
317     Возвращает float4(1, 1, 1, 1)
319   Ветка PPI_PostProcessInput0
320     Вызывает POST_PROCESS_INPUT(0)
321   Ветка PPI_PostProcessInput1
322     Вызывает POST_PROCESS_INPUT(1)
323   Ветка PPI_PostProcessInput2
324     Вызывает POST_PROCESS_INPUT(2)
325   Ветка PPI_PostProcessInput3
326     Вызывает POST_PROCESS_INPUT(3)
327   Ветка PPI_PostProcessInput4
328     Вызывает POST_PROCESS_INPUT(4)
329   Ветка препроцессора — #if SHADING_PATH_DEFERRED
330     Ветка PPI_SceneDepth
331       Возвращает ScreenSpaceData.GBuffer.Depth
332     Ветка PPI_DiffuseColor
333       Возвращает float4(ScreenSpaceData.GBuffer.DiffuseColor, 0)
334     Ветка PPI_SpecularColor
335       Возвращает float4(ScreenSpaceData.GBuffer.SpecularColor, 0)
336     Ветка PPI_SubsurfaceColor
337       Возвращает IsSubsurfaceModel(ScreenSpaceData.GBuffer.ShadingModelID) ? float4(ExtractSubsurfaceColor(ScreenSpaceData.GBuffer), ScreenSpaceData.GBuffer.CustomData.a) : ScreenSpaceData.GBuffer.CustomData
338     Ветка PPI_BaseColor
339       Возвращает float4(ScreenSpaceData.GBuffer.BaseColor, 0)
340     Ветка PPI_Specular
341       Возвращает ScreenSpaceData.GBuffer.Specular
342     Ветка PPI_Metallic
343       Возвращает ScreenSpaceData.GBuffer.Metallic
344     Ветка PPI_WorldNormal
345       Возвращает float4(ScreenSpaceData.GBuffer.WorldNormal, 0)
346     Ветка PPI_Opacity
347       Возвращает ScreenSpaceData.GBuffer.CustomData.a
348     Ветка PPI_Roughness
349       Возвращает ScreenSpaceData.GBuffer.Roughness
350     Ветка PPI_MaterialAO
351       Возвращает ScreenSpaceData.GBuffer.GBufferAO
352     Ветка PPI_CustomDepth
353       Возвращает ScreenSpaceData.GBuffer.CustomDepth
354     Ветка PPI_ShadingModelColor
355       Возвращает float4(GetShadingModelColor(ScreenSpaceData.GBuffer.ShadingModelID), 1)
356     Ветка PPI_ShadingModelID
357       Возвращает float4(ScreenSpaceData.GBuffer.ShadingModelID, 0, 0, 0)
358     Ветка PPI_AmbientOcclusion
359       Возвращает ScreenSpaceData.AmbientOcclusion
360     Ветка PPI_CustomStencil
361       Возвращает ScreenSpaceData.GBuffer.CustomStencil
362     Ветка PPI_StoredBaseColor
363       Возвращает float4(ScreenSpaceData.GBuffer.StoredBaseColor, 0)
364     Ветка PPI_StoredSpecular
365       Возвращает float4(ScreenSpaceData.GBuffer.StoredSpecular.rrr, 0)
367     Ветка PPI_WorldTangent
368       Возвращает float4(ScreenSpaceData.GBuffer.WorldTangent, 0)
369     Ветка PPI_Anisotropy
370       Возвращает ScreenSpaceData.GBuffer.Anisotropy
371     Ветка PPI_IsFirstPerson
372       Возвращает IsFirstPerson(ScreenSpaceData.GBuffer) ? 1.0f : 0.0f
374   Ветка default
375     Возвращает float4(0, 0, 0, 0)
```

<a id="sym-226932"></a>

## DrawRectangle

Plugins/Experimental/ColorCorrectRegions/Shaders/Private/ColorCorrectRegionsScreenPass.usf, строка 16 · prototype

```
DrawRectangle(InPosition,InTexCoord,OutPosition,OutUVAndScreenPos)
```

Вхождение вызова · строки 16–16

```
16 В теле другой функции вызывается DrawRectangle(InPosition, InTexCoord, OutPosition, OutUVAndScreenPos). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-226933"></a>

## ProcessColor

Plugins/Experimental/ColorCorrectRegions/Shaders/Private/ColorCorrectRegionsShader.usf, строка 87 · function

```
MaterialFloat3 ProcessColor(in FExternalExpressions ExternalExpressions)
```

AST · строки 87–150

```
89 Объявляет — MaterialFloat3 ColorAP1 = mul((float3x3)WorkingColorSpace.ToAP1, ExternalExpressions.SceneTexture.xyz);
90 Объявляет — MaterialFloat3 BasicColorGrade = ComposureColorGradePerRange(ColorAP1, ExternalExpressions.ColorSaturation, ExternalExpressions.ColorContrast, ExternalExpressions.ColorGamma, ExternalExpressions.ColorGain, ExternalExpressions.ColorOffset);
91 Объявляет — MaterialFloat3 FinalColor = BasicColorGrade;
92 Ветка препроцессора — #if ADVANCED_CC
94   Операция — #define HIGHLIGHT_INTERPOLATION_THRESHOLD_WIDTH 1.0
95   Объявляет — MaterialFloat3 Local3 = ComposureColorGradePerRange(BasicColorGrade, ExternalExpressions.ColorSaturationShadows, ExternalExpressions.ColorContrastShadows, ExternalExpressions.ColorGammaShadows, ExternalExpressions.ColorGainShadows, ExternalExpressions.ColorOffsetShadows);
96   Объявляет — MaterialFloat BasicColorGrade_Mul = dot(BasicColorGrade, MaterialFloat3(0.30000001, 0.58999997, 0.11000000));
98   Объявляет — MaterialFloat Local5 = smoothstep(0.0 /*ExternalExpressions.ShadowMax - SHADOW_INTERPOLATION_THRESHOLD_WIDTH*/, ExternalExpressions.ShadowMax, BasicColorGrade_Mul);
99   Объявляет — MaterialFloat Local6 = (1.0 - Local5);
100   Объявляет — MaterialFloat3 Local7 = (Local3 * Local6);
101   Объявляет — MaterialFloat3 Local8 = ComposureColorGradePerRange(BasicColorGrade, ExternalExpressions.ColorSaturationMidtones, ExternalExpressions.ColorContrastMidtones, ExternalExpressions.ColorGammaMidtones, ExternalExpressions.ColorGainMidtones, ExternalExpressions.ColorOffsetMidtones);
104   Объявляет — MaterialFloat Local9 = smoothstep(ExternalExpressions.HighlightsMin, ExternalExpressions.HighlightsMin + HIGHLIGHT_INTERPOLATION_THRESHOLD_WIDTH, BasicColorGrade_Mul);
105   Объявляет — MaterialFloat Local10 = (Local6 + Local9);
106   Объявляет — MaterialFloat Local11 = (1.0 - Local10);
107   Объявляет — MaterialFloat3 Local12 = (Local8 * Local11);
108   Объявляет — MaterialFloat3 Local13 = (Local7 + Local12);
109   Объявляет — MaterialFloat3 Local14 = ComposureColorGradePerRange(BasicColorGrade, ExternalExpressions.ColorSaturationHighlights, ExternalExpressions.ColorContrastHighlights, ExternalExpressions.ColorGammaHighlights, ExternalExpressions.ColorGainHighlights, ExternalExpressions.ColorOffsetHighlights);
110   Объявляет — MaterialFloat3 Local15 = (Local14 * Local9);
111   Записывает в FinalColor значение (Local13 + Local15)
114 Записывает в FinalColor значение mul((float3x3)WorkingColorSpace.FromAP1, FinalColor.xyz)
117 Объявляет — MaterialFloat3 AfterTemperature = FinalColor;
119 Ветка препроцессора — #if TEMPERATURE_TYPE == TEMPERATURE_TYPE_LEGACY
120   Объявляет — MaterialFloat Local4 = smoothstep(0.0, 13000.0, ExternalExpressions.WhiteTemp);
121   Объявляет — MaterialFloat Local5 = (Local4 * 2.0 - 1.0);
125   Объявляет — MaterialFloat Local7 = (Local5 * 3.0);
126   Объявляет — MaterialFloat Local8 = clamp(Local7, 0.0, 5.0);
127   Объявляет — MaterialFloat Local9 = (FinalColor.b * Local8);
128   Объявляет — MaterialFloat Local10 = (Local9 * 0.36666000);
129   Объявляет — MaterialFloat Local11 = (FinalColor.r + Local10);
130   Объявляет — MaterialFloat Local12 = (1.0 - Local8);
131   Объявляет — MaterialFloat Local13 = (Local12 * FinalColor.b);
132   Объявляет — MaterialFloat Local14 = (Local5 * -3.0);
133   Объявляет — MaterialFloat Local15 = clamp(Local14, 0.0, 5.0);
134   Объявляет — MaterialFloat Local16 = (1.0 - Local15);
135   Объявляет — MaterialFloat Local17 = (Local16 * FinalColor.r);
136   Объявляет — MaterialFloat Local18 = (FinalColor.r * Local15);
137   Объявляет — MaterialFloat Local19 = (Local18 * 2.72000003);
138   Объявляет — MaterialFloat Local20 = (FinalColor.b + Local19);
139   Объявляет — MaterialFloat Local21 = smoothstep(0.0001, 0.0, Local5);
141   Записывает в AfterTemperature значение lerp(MaterialFloat3(Local11, FinalColor.g, Local13), MaterialFloat3(Local17, FinalColor.g, Local20), Local21)
142   Записывает в AfterTemperature.g значение AfterTemperature.g - ExternalExpressions.Tint
144   Ветка препроцессора — #elif TEMPERATURE_TYPE == TEMPERATURE_TYPE_WHITE_BALANCE
145     Записывает в AfterTemperature значение WhiteBalance(FinalColor, ExternalExpressions.WhiteTemp, ExternalExpressions.Tint, true /*bIsTemperatureWhiteBalance*/, (float3x3)WorkingColorSpace.ToXYZ, (float3x3)WorkingColorSpace.FromXYZ)
146     Ветка препроцессора — #elif TEMPERATURE_TYPE == TEMPERATURE_TYPE_COLOR_TEMP
147       Записывает в AfterTemperature значение WhiteBalance(FinalColor, ExternalExpressions.WhiteTemp, ExternalExpressions.Tint, false /*bIsTemperatureWhiteBalance*/, (float3x3)WorkingColorSpace.ToXYZ, (float3x3)WorkingColorSpace.FromXYZ)
149 Возвращает AfterTemperature
```

<a id="sym-226934"></a>

## GetShapeAlpha

Plugins/Experimental/ColorCorrectRegions/Shaders/Private/ColorCorrectRegionsShader.usf, строка 153 · function

```
float GetShapeAlpha(in out FMaterialPixelParameters Parameters,in FExternalExpressions ExternalExpressions)
```

AST · строки 153–193

```
156 Объявляет — float3 RotatedTranslatedScaled = RotateTranslateScale(GetWorldPosition(Parameters), ExternalExpressions.Translate.xyz, ExternalExpressions.Rotate, ExternalExpressions.Scale);
159 Объявляет — float3 CameraVectorPlaneSpace = RotateTranslateScale(DFHackToFloat(ResolvedView.WorldCameraOrigin).xyz, ExternalExpressions.Translate.xyz, ExternalExpressions.Rotate, ExternalExpressions.Scale);
161 Объявляет — float3 PositionOnPlane;
162 Объявляет — float DirectionSign;
164 Объявляет — float IntersectionSide;
166 Объявляет — float3 PlaneNormal = float3(0., 0., -1.);
167 Объявляет — float3 CamToPos = RotatedTranslatedScaled - CameraVectorPlaneSpace;
168 Объявляет — float3 DirVector = normalize(CamToPos);
169 Записывает в DirectionSign значение sign(dot(-PlaneNormal, DirVector))
170 Обновляет PlaneNormal операцией *= с DirectionSign
171 Записывает в IntersectionSide значение dot(-CameraVectorPlaneSpace, PlaneNormal)
173 Записывает в PositionOnPlane значение CameraVectorPlaneSpace + IntersectionSide / dot(DirVector, PlaneNormal) * DirVector
177 Объявляет — float ClipZ = step(-RotatedTranslatedScaled.z * DirectionSign, 0.);
178 Ветка препроцессора — #if WINDOW_TYPE == WINDOW_TYPE_PLANE
179   Объявляет — float2 Interpolator = smoothstep(ExternalExpressions.Outer, ExternalExpressions.Inner, abs(PositionOnPlane.xy)) * ClipZ * step(IntersectionSide, 0.);
180   Объявляет — float ShapeAlpha = Interpolator.x * step(0., Interpolator.y) * Interpolator.g * step(0., Interpolator.x);
181   Ветка препроцессора — #elif WINDOW_TYPE == WINDOW_TYPE_CIRCLE
182     Объявляет — float ShapeAlpha = smoothstep(ExternalExpressions.Outer, ExternalExpressions.Inner, length(PositionOnPlane)) * ClipZ * step(IntersectionSide, 0.);
185 Ветка препроцессора — #if CLIP_PIXELS_OUTSIDE_AABB
188   Вызывает clip(ShapeAlpha + ExternalExpressions.Invert - 0.00001)
192 Возвращает ShapeAlpha
```

<a id="sym-226935"></a>

## GetShapeAlpha

Plugins/Experimental/ColorCorrectRegions/Shaders/Private/ColorCorrectRegionsShader.usf, строка 196 · function

```
float GetShapeAlpha(in out FMaterialPixelParameters Parameters,in FExternalExpressions ExternalExpressions)
```

AST · строки 196–247

```
198 Объявляет — float3 RotatedTranslatedScaled = RotateTranslateScale(GetWorldPosition(Parameters), ExternalExpressions.Translate.xyz, ExternalExpressions.Rotate, ExternalExpressions.Scale);
200 Объявляет — float Shape = 0;
202 Ветка препроцессора — #if CLIP_PIXELS_OUTSIDE_AABB
205   Объявляет — float3 ComparisonShape_3D = max(RotatedTranslatedScaled, -RotatedTranslatedScaled);
206   Объявляет — float ComparisonShape = max(max(ComparisonShape_3D.r, ComparisonShape_3D.g), ComparisonShape_3D.b);
207   Вызывает clip(1. - ComparisonShape * (1. - ExternalExpressions.Invert))
211 Ветка препроцессора — #if SHAPE_TYPE == SHAPE_TYPE_BOX
214   Объявляет — float3 boxBoundsMax = smoothstep(ExternalExpressions.Inner, ExternalExpressions.Outer, RotatedTranslatedScaled);
215   Объявляет — float3 boxBoundsMin = smoothstep(ExternalExpressions.Inner, ExternalExpressions.Outer, -RotatedTranslatedScaled);
216   Объявляет — float3 result = max(boxBoundsMax, boxBoundsMin);
217   Записывает в Shape значение max(max(result.r, result.g), result.b)
219   Ветка препроцессора — #elif SHAPE_TYPE == SHAPE_TYPE_CYLINDER
222     Объявляет — float Distance = length(RotatedTranslatedScaled.xy);
223     Объявляет — float Local35 = smoothstep(ExternalExpressions.Inner, ExternalExpressions.Outer, Distance);
224     Объявляет — float Local36 = smoothstep(ExternalExpressions.Inner, ExternalExpressions.Outer, RotatedTranslatedScaled.b);
225     Объявляет — float Local39 = smoothstep(ExternalExpressions.Inner, ExternalExpressions.Outer, -RotatedTranslatedScaled.b);
226     Записывает в Shape значение max(max(Local35, Local36), Local39)
228     Ветка препроцессора — #elif SHAPE_TYPE == SHAPE_TYPE_CONE
231       Объявляет — float local33 = length(RotatedTranslatedScaled.xy);
232       Объявляет — float local36 = saturate(-RotatedTranslatedScaled.b);
233       Объявляет — float local39 = smoothstep(ExternalExpressions.Inner * local36, ExternalExpressions.Outer * local36, local33);
234       Объявляет — float local40 = smoothstep(ExternalExpressions.Inner, ExternalExpressions.Outer, RotatedTranslatedScaled.b);
235       Объявляет — float local42 = smoothstep(ExternalExpressions.Inner, ExternalExpressions.Outer, -RotatedTranslatedScaled.b);
236       Записывает в Shape значение max(max(local39, local40), local42)
238       Ветка препроцессора — #elif SHAPE_TYPE == SHAPE_TYPE_SPHERE
241         Объявляет — float Distance = length(RotatedTranslatedScaled);
242         Записывает в Shape значение smoothstep(ExternalExpressions.Inner, ExternalExpressions.Outer, Distance)
245 Объявляет — float ShapeAlpha = (1.0 - Shape);
246 Возвращает ShapeAlpha
```

<a id="sym-226936"></a>

## ProcessRegion

Plugins/Experimental/ColorCorrectRegions/Shaders/Private/ColorCorrectRegionsShader.usf, строка 250 · function

```
MaterialFloat4 ProcessRegion(in out FMaterialPixelParameters Parameters,in FExternalExpressions ExternalExpressions)
```

AST · строки 250–300

```
252 Ветка препроцессора — #if STENCIL_ENABLED
253   Объявляет — int CustomStencil = MergedStencilTexture.Load(int3(Parameters.SvPosition.xy, 0.)).r;
256   Если (ExternalExpressions.ExcludeStencil == EXCLUDE_STENCIL)
258     Если (CustomStencil > 0)
260       Вызывает clip(-1.)
261       Возвращает MaterialFloat4(ExternalExpressions.SceneTexture.rgb, 1.)
264   Иначе
266     Если (CustomStencil == 0)
268       Вызывает clip(-1.)
269       Возвращает MaterialFloat4(ExternalExpressions.SceneTexture.rgb, 1.)
275 Объявляет — float ShapeAlpha = GetShapeAlpha(Parameters, ExternalExpressions);
278 Если (ShapeAlpha < 0.00001 && !ExternalExpressions.Invert)
280   Ветка препроцессора — #if CCR_SHADER_DISPLAY_BOUNDING_RECT
281     Возвращает float4(1, 0, 0, 0.4)
282     Ветка препроцессора — #else
283       Возвращает float4(0, 0, 0, 0)
287 Объявляет — float3 AfterTemperature = ProcessColor(ExternalExpressions);
290 Объявляет — float ShapeWithFalloff = PositiveClampedPow(ShapeAlpha, ExternalExpressions.Falloff);
291 Объявляет — float ShapeWithFalloffInverse = (1.0 - ShapeWithFalloff);
293 Объявляет — float FinalShape = lerp(ShapeWithFalloff, ShapeWithFalloffInverse, ExternalExpressions.Invert);
295 Объявляет — float FinalAlpha = lerp(0.0, ExternalExpressions.Intensity, FinalShape);
297 Объявляет — MaterialFloat3 FinalColor = lerp(ExternalExpressions.SceneTexture.rgb, AfterTemperature, FinalAlpha);
299 Возвращает MaterialFloat4(FinalColor, FinalAlpha)
```

<a id="sym-226937"></a>

## CalcPixelMaterialInputs

Plugins/Experimental/ColorCorrectRegions/Shaders/Private/ColorCorrectRegionsShader.usf, строка 302 · function

```
void CalcPixelMaterialInputs(in out FMaterialPixelParameters Parameters,in out FPixelMaterialInputs PixelMaterialInputs)
```

AST · строки 302–387

```
305 Записывает в PixelMaterialInputs.Normal значение MaterialFloat3(0.0, 0.0, 1.0)
308 Объявляет — half3 MaterialNormal = GetMaterialNormal(Parameters, PixelMaterialInputs);
310 Записывает в Parameters.WorldNormal значение normalize(MaterialNormal)
312 Записывает в Parameters.ReflectionVector значение ReflectionAboutCustomWorldNormal(Parameters, Parameters.WorldNormal, false)
314 Объявляет — MaterialFloat4 SceneTexture = float4(View.OneOverPreExposure.xxx, 1) * SceneTextureLookup(GetDefaultSceneTextureUV(Parameters, PPI_PostProcessInput0), PPI_PostProcessInput0, false);
316 Объявляет — MaterialFloat4 FinalColor = SceneTexture;
319 Объявляет — FExternalExpressions ExtExpressions;
320 Записывает в ExtExpressions.Rotate значение RegionData.Rotate
321 Записывает в ExtExpressions.Translate значение RegionData.Translate
322 Записывает в ExtExpressions.Scale значение RegionData.Scale
324 Записывает в ExtExpressions.ColorSaturation значение ColorCorrectBase.ColorSaturation
325 Записывает в ExtExpressions.ColorContrast значение ColorCorrectBase.ColorContrast
326 Записывает в ExtExpressions.ColorGamma значение ColorCorrectBase.ColorGamma
327 Записывает в ExtExpressions.ColorGain значение ColorCorrectBase.ColorGain
328 Записывает в ExtExpressions.ColorOffset значение ColorCorrectBase.ColorOffset
329 Записывает в ExtExpressions.WhiteTemp значение RegionData.WhiteTemp
330 Записывает в ExtExpressions.Tint значение RegionData.Tint
331 Записывает в ExtExpressions.Inner значение RegionData.Inner
332 Записывает в ExtExpressions.Outer значение RegionData.Outer
333 Записывает в ExtExpressions.Falloff значение RegionData.Falloff
334 Записывает в ExtExpressions.Invert значение RegionData.Invert
335 Записывает в ExtExpressions.Intensity значение RegionData.Intensity
336 Записывает в ExtExpressions.FakeLight значение RegionData.FakeLight
337 Записывает в ExtExpressions.ExcludeStencil значение RegionData.ExcludeStencil
338 Записывает в ExtExpressions.SceneTexture значение SceneTexture.rgba
339 Ветка препроцессора — #if ADVANCED_CC
341   Записывает в ExtExpressions.ColorSaturationShadows значение ColorCorrectShadows.ColorSaturation
342   Записывает в ExtExpressions.ColorContrastShadows значение ColorCorrectShadows.ColorContrast
343   Записывает в ExtExpressions.ColorGammaShadows значение ColorCorrectShadows.ColorGamma
344   Записывает в ExtExpressions.ColorGainShadows значение ColorCorrectShadows.ColorGain
345   Записывает в ExtExpressions.ColorOffsetShadows значение ColorCorrectShadows.ColorOffset
346   Записывает в ExtExpressions.ShadowMax значение ColorCorrectShadows.ShadowMax
348   Записывает в ExtExpressions.ColorSaturationMidtones значение ColorCorrectMidtones.ColorSaturation
349   Записывает в ExtExpressions.ColorContrastMidtones значение ColorCorrectMidtones.ColorContrast
350   Записывает в ExtExpressions.ColorGammaMidtones значение ColorCorrectMidtones.ColorGamma
351   Записывает в ExtExpressions.ColorGainMidtones значение ColorCorrectMidtones.ColorGain
352   Записывает в ExtExpressions.ColorOffsetMidtones значение ColorCorrectMidtones.ColorOffset
354   Записывает в ExtExpressions.ColorSaturationHighlights значение ColorCorrectHighlights.ColorSaturation
355   Записывает в ExtExpressions.ColorContrastHighlights значение ColorCorrectHighlights.ColorContrast
356   Записывает в ExtExpressions.ColorGammaHighlights значение ColorCorrectHighlights.ColorGamma
357   Записывает в ExtExpressions.ColorGainHighlights значение ColorCorrectHighlights.ColorGain
358   Записывает в ExtExpressions.ColorOffsetHighlights значение ColorCorrectHighlights.ColorOffset
359   Записывает в ExtExpressions.HighlightsMin значение ColorCorrectHighlights.HighlightsMin
363 Объявляет — MaterialFloat4 RegionColor = ProcessRegion(Parameters, ExtExpressions);
364 Записывает в FinalColor значение lerp(FinalColor.rgba, RegionColor.rgba, RegionColor.a)
367 Записывает в PixelMaterialInputs.EmissiveColor значение FinalColor.rgb
368 Ветка препроцессора — #if CLIP_PIXELS_OUTSIDE_AABB
369   Записывает в PixelMaterialInputs.Opacity значение FinalColor.a
370   Ветка препроцессора — #else
371     Записывает в PixelMaterialInputs.Opacity значение 1.0
374 Записывает в PixelMaterialInputs.OpacityMask значение 1.0
375 Записывает в PixelMaterialInputs.BaseColor значение MaterialFloat3(0.0, 0.0, 0.0)
376 Записывает в PixelMaterialInputs.Metallic значение 0.0
377 Записывает в PixelMaterialInputs.Specular значение 0.50000000
378 Записывает в PixelMaterialInputs.Roughness значение 0.50000000
379 Записывает в PixelMaterialInputs.Anisotropy значение 0.0
380 Записывает в PixelMaterialInputs.Tangent значение MaterialFloat3(1.0, 0.0, 0.0)
381 Записывает в PixelMaterialInputs.Subsurface значение 0
382 Записывает в PixelMaterialInputs.AmbientOcclusion значение 1.0
383 Записывает в PixelMaterialInputs.Refraction значение 0
384 Записывает в PixelMaterialInputs.PixelDepthOffset значение 0.0
385 Записывает в PixelMaterialInputs.ShadingModel значение 0
386 Записывает в Parameters.WorldTangent значение 0
```

<a id="sym-226938"></a>

## BuildParameters

Plugins/Experimental/ColorCorrectRegions/Shaders/Private/ColorCorrectRegionsShader.usf, строка 404 · function

```
void BuildParameters(in FPostProcessMaterialVSToPS Input,inout FMaterialPixelParameters Parameters)
```

AST · строки 404–427

```
406 Записывает в Parameters значение (FMaterialPixelParameters)0
408 Записывает в ResolvedView значение ResolveView()
410 Объявляет — float4 SvPosition = Input.Position;
411 Объявляет — float2 ViewportUV = (SvPosition.xy - PostProcessOutput_ViewportMin.xy) * PostProcessOutput_ViewportSizeInverse.xy;
413 Записывает в SvPosition.z значение LookupDeviceZ(ViewportUVToBufferUV(ViewportUV))
414 Записывает в SvPosition.z значение max(SvPosition.z, 1e-18)
416 Объявляет — float4 ScreenPosition = SvPositionToScreenPosition(SvPosition);
417 Объявляет — float3 TranslatedWorldPosition = SvPositionToTranslatedWorld(SvPosition);
420 Записывает в Parameters.WorldPosition_CamRelative значение TranslatedWorldPosition.xyz
421 Записывает в Parameters.AbsoluteWorldPosition значение TranslatedWorldPosition.xyz - DFHackToFloat(ResolvedView.PreViewTranslation).xyz
423 Записывает в Parameters.SvPosition значение SvPosition
424 Записывает в Parameters.ScreenPosition значение ScreenPosition
426 Записывает в Parameters.CameraVector значение normalize(-Parameters.WorldPosition_CamRelative.xyz)
```

<a id="sym-226939"></a>

## BuildParameters

Plugins/Experimental/ColorCorrectRegions/Shaders/Private/ColorCorrectRegionsShader.usf, строка 437 · prototype

```
BuildParameters(Input,Parameters)
```

Вхождение вызова · строки 437–437

```
437 В теле другой функции вызывается BuildParameters(Input, Parameters). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-226940"></a>

## CalcPixelMaterialInputs

Plugins/Experimental/ColorCorrectRegions/Shaders/Private/ColorCorrectRegionsShader.usf, строка 440 · prototype

```
CalcPixelMaterialInputs(Parameters,PixelMaterialInputs)
```

Комментарий исходника

```
Now that we have all the pixel-related parameters setup, calculate the Material Input/Attributes and Normal
```

<a id="sym-226941"></a>

## ENUM_RANGE_BY_COUNT

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 23 · function

```
ENUM_RANGE_BY_COUNT(EColorCorrectRegionsType,EColorCorrectRegionsType::MAX)
```

Границы Ctags · строки 23–60

```
42 Записывает в PrimaryActorTick.bCanEverTick значение true
45 Записывает в RootComponent значение ObjectInitializer.CreateDefaultSubobject<USceneComponent>(this, TEXT("Root"))
46 Вызывает RootComponent->SetMobility(EComponentMobility::Movable)
48 Записывает в IdentityComponent значение CreateDefaultSubobject<UColorCorrectionInvisibleComponent>("IdentityComponent")
49 Вызывает IdentityComponent->SetupAttachment(RootComponent)
50 Записывает в IdentityComponent->CastShadow значение false
51 Вызывает IdentityComponent->SetHiddenInGame(false)
53 Ветка препроцессора — #if WITH_EDITOR
54   Если (!IsTemplate())
56     Объявляет — IDisplayClusterLightCardExtenderModule& LightCardExtenderModule = IDisplayClusterLightCardExtenderModule::Get();
57     Вызывает LightCardExtenderModule.GetOnSequencerTimeChanged().AddUObject(this, &AColorCorrectRegion::OnSequencerTimeChanged)
```

<a id="sym-226942"></a>

## AColorCorrectRegion::ShouldTickIfViewportsOnly

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 62 · function

```
bool AColorCorrectRegion::ShouldTickIfViewportsOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 62–65

```
64 Возвращает true
```

<a id="sym-226943"></a>

## AColorCorrectRegion::OnSequencerTimeChanged

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 69 · function

```
void AColorCorrectRegion::OnSequencerTimeChanged(TWeakPtr<ISequencer> InSequencer)
```

AST · строки 69–74

```
71 Записывает в bNotifyOnParamSetter значение false
72 Вызывает UpdatePositionalParamsFromTransform()
73 Записывает в bNotifyOnParamSetter значение true
```

<a id="sym-226944"></a>

## AColorCorrectRegion::HandleAffectedActorsPropertyChange

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 77 · function

```
void AColorCorrectRegion::HandleAffectedActorsPropertyChange(uint32 ActorListChangeType)
```

AST · строки 77–132

```
79 Объявляет — TWeakObjectPtr<UColorCorrectRegionsSubsystem> ColorCorrectRegionsSubsystem;
80 Если (const UWorld* World = GetWorld())
82   Записывает в ColorCorrectRegionsSubsystem значение World->GetSubsystem<UColorCorrectRegionsSubsystem>()
85 Если (ActorListChangeType == EPropertyChangeType::ArrayClear || ActorListChangeType == EPropertyChangeType::ArrayRemove || ActorListChangeType == EPropertyChangeType::ValueSet || ActorListChangeType == EPropertyChangeType::Unspecified)
90   Если (ColorCorrectRegionsSubsystem.IsValid())
92     Вызывает ColorCorrectRegionsSubsystem->ClearStencilIdsToPerActorCC(this)
96 Если (ActorListChangeType == EPropertyChangeType::ArrayAdd || ActorListChangeType == EPropertyChangeType::ValueSet || ActorListChangeType == EPropertyChangeType::Unspecified)
102   Объявляет — TArray<TSoftObjectPtr<AActor>> ActorsToRemove;
103   Перебор — for (const TSoftObjectPtr<AActor>& StencilActor : AffectedActors)
105     Если (AColorCorrectRegion* CCRCast = Cast<AColorCorrectRegion>(StencilActor.Get()))
107       Вызывает ActorsToRemove.Add(StencilActor)
110   Если (ActorsToRemove.Num() > 0)
112     Вызывает UE_LOGF(ColorCorrectRegions, Warning, "Color Correct Region or Window assignment to Per Actor CC is not supported.")
114   Перебор — for (const TSoftObjectPtr<AActor>& StencilActor : ActorsToRemove)
116     Вызывает AffectedActors.Remove(StencilActor)
117     Вызывает AffectedActors.FindOrAdd(TSoftObjectPtr<AActor>())
121   Если (ColorCorrectRegionsSubsystem.IsValid())
123     Вызывает ColorCorrectRegionsSubsystem->AssignStencilIdsToPerActorCC(this)
128 Если (ColorCorrectRegionsSubsystem.IsValid())
130   Вызывает ColorCorrectRegionsSubsystem->NotifyPerActorCCChanged(this)
```

<a id="sym-226945"></a>

## AColorCorrectionRegion::CreateIcon

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 135 · function

```
void AColorCorrectionRegion::CreateIcon()
```

AST · строки 135–175

```
138 Если (GIsEditor && !IsRunningCommandlet())
142   Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> SpriteTextureObject; FName ID_ColorCorrectRegion; FText NAME_ColorCorrectRegion; FConstructorStatics() : SpriteTextureObject(TEXT("/ColorCorrectRegions/Icons/S_ColorCorrectRegionIcon")) , ID_ColorCorrectRegion(TEXT("Color Correct Region")) , NAME_ColorCorrectRegion(NSLOCTEXT("SpriteCategory", "ColorCorrectRegion", "Color Correct Region")) { } }
156   Объявляет — static FConstructorStatics ConstructorStatics;
158   Записывает в SpriteComponent значение CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("Color Correct Region Icon"))
160   Если (SpriteComponent)
162     Записывает в SpriteComponent->Sprite значение ConstructorStatics.SpriteTextureObject.Get()
163     Записывает в SpriteComponent->SpriteInfo.Category значение ConstructorStatics.ID_ColorCorrectRegion
164     Записывает в SpriteComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_ColorCorrectRegion
165     Вызывает SpriteComponent->SetIsVisualizationComponent(true)
166     Вызывает SpriteComponent->SetRelativeLocationAndRotation(FVector::ZeroVector, FRotator::ZeroRotator)
167     Вызывает SpriteComponent->SetMobility(EComponentMobility::Movable)
168     Записывает в SpriteComponent->bHiddenInGame значение true
169     Записывает в SpriteComponent->bIsScreenSizeScaled значение true
171     Вызывает SpriteComponent->AttachToComponent(RootComponent, FAttachmentTransformRules::KeepRelativeTransform)
```

<a id="sym-226946"></a>

## AColorCorrectionRegion::CreateIcon::FConstructorStatics::FConstructorStatics

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 148 · function

```
AColorCorrectionRegion::CreateIcon::FConstructorStatics::FConstructorStatics()
```

AST · строки 148–153

```
149 Инициализирует — : SpriteTextureObject(TEXT("/ColorCorrectRegions/Icons/S_ColorCorrectRegionIcon")) , ID_ColorCorrectRegion(TEXT("Color Correct Region")) , NAME_ColorCorrectRegion(NSLOCTEXT("SpriteCategory", "ColorCorrectRegion", "Color Correct Region"))
152 Пустое тело функции.
```

<a id="sym-226947"></a>

## AColorCorrectRegion::~AColorCorrectRegion

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 178 · function

```
AColorCorrectRegion::~AColorCorrectRegion()
```

AST · строки 178–187

```
180 Ветка препроцессора — #if WITH_EDITOR
181   Если (!IsTemplate())
183     Объявляет — IDisplayClusterLightCardExtenderModule& LightCardExtenderModule = IDisplayClusterLightCardExtenderModule::Get();
184     Вызывает LightCardExtenderModule.GetOnSequencerTimeChanged().RemoveAll(this)
```

<a id="sym-226948"></a>

## AColorCorrectRegion::PostEditChangeProperty

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 190 · function

```
void AColorCorrectRegion::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 190–231

```
192 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
197 Объявляет — const FName MemberPropertyName = PropertyChangedEvent.MemberProperty ? PropertyChangedEvent.MemberProperty->GetFName() : PropertyName;
201 Если (MemberPropertyName == GET_MEMBER_NAME_CHECKED(AColorCorrectRegion, AffectedActors))
203   Вызывает HandleAffectedActorsPropertyChange(PropertyChangedEvent.ChangeType)
208 Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(PropertyChangedEvent.MemberProperty);
209 Объявляет — const bool bIsOrientation = StructProperty ? StructProperty->Struct == FDisplayClusterPositionalParams::StaticStruct() : false;
211 Если (bIsOrientation)
213   Вызывает UpdateStageActorTransform()
215   Вызывает AActor::PostEditMove(PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
217 Иначе
217   Если ( PropertyName == USceneComponent::GetRelativeLocationPropertyName() || PropertyName == USceneComponent::GetRelativeRotationPropertyName() || PropertyName == USceneComponent::GetRelativeScale3DPropertyName())
222     Записывает в bNotifyOnParamSetter значение false
223     Вызывает UpdatePositionalParamsFromTransform()
224     Записывает в bNotifyOnParamSetter значение true
230 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-226949"></a>

## AColorCorrectRegion::PostEditMove

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 233 · function

```
void AColorCorrectRegion::PostEditMove(bool bFinished)
```

AST · строки 233–240

```
235 Вызывает Super::PostEditMove(bFinished)
237 Записывает в bNotifyOnParamSetter значение false
238 Вызывает UpdatePositionalParamsFromTransform()
239 Записывает в bNotifyOnParamSetter значение true
```

<a id="sym-226950"></a>

## AColorCorrectRegion::PostTransacted

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 242 · function

```
void AColorCorrectRegion::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 242–254

```
244 Вызывает Super::PostTransacted(TransactionEvent)
245 Вызывает FixMeshComponentReferences()
250 Если (TransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
252   Вызывает PerAffectedActorStencilData.Empty()
```

<a id="sym-226951"></a>

## AColorCorrectRegion::SetLongitude

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 263 · function

```
void AColorCorrectRegion::SetLongitude(double InValue)
```

AST с фрагментами · строки 263–267

```
265 Записывает в PositionalParams.Longitude значение InValue
266 Вызывает NOTIFY_PARAM_SETTER()
```

<a id="sym-226952"></a>

## AColorCorrectRegion::GetLongitude

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 269 · function

```
double AColorCorrectRegion::GetLongitude() const
```

AST · строки 269–272

```
271 Возвращает PositionalParams.Longitude
```

<a id="sym-226953"></a>

## AColorCorrectRegion::SetLatitude

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 274 · function

```
void AColorCorrectRegion::SetLatitude(double InValue)
```

AST с фрагментами · строки 274–278

```
276 Записывает в PositionalParams.Latitude значение InValue
277 Вызывает NOTIFY_PARAM_SETTER()
```

<a id="sym-226954"></a>

## AColorCorrectRegion::GetLatitude

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 280 · function

```
double AColorCorrectRegion::GetLatitude() const
```

AST · строки 280–283

```
282 Возвращает PositionalParams.Latitude
```

<a id="sym-226955"></a>

## AColorCorrectRegion::SetDistanceFromCenter

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 285 · function

```
void AColorCorrectRegion::SetDistanceFromCenter(double InValue)
```

AST с фрагментами · строки 285–289

```
287 Записывает в PositionalParams.DistanceFromCenter значение InValue
288 Вызывает NOTIFY_PARAM_SETTER()
```

<a id="sym-226956"></a>

## AColorCorrectRegion::GetDistanceFromCenter

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 291 · function

```
double AColorCorrectRegion::GetDistanceFromCenter() const
```

AST · строки 291–294

```
293 Возвращает PositionalParams.DistanceFromCenter
```

<a id="sym-226957"></a>

## AColorCorrectRegion::SetSpin

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 296 · function

```
void AColorCorrectRegion::SetSpin(double InValue)
```

AST с фрагментами · строки 296–300

```
298 Записывает в PositionalParams.Spin значение InValue
299 Вызывает NOTIFY_PARAM_SETTER()
```

<a id="sym-226958"></a>

## AColorCorrectRegion::GetSpin

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 302 · function

```
double AColorCorrectRegion::GetSpin() const
```

AST · строки 302–305

```
304 Возвращает PositionalParams.Spin
```

<a id="sym-226959"></a>

## AColorCorrectRegion::SetPitch

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 307 · function

```
void AColorCorrectRegion::SetPitch(double InValue)
```

AST с фрагментами · строки 307–311

```
309 Записывает в PositionalParams.Pitch значение InValue
310 Вызывает NOTIFY_PARAM_SETTER()
```

<a id="sym-226960"></a>

## AColorCorrectRegion::GetPitch

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 313 · function

```
double AColorCorrectRegion::GetPitch() const
```

AST · строки 313–316

```
315 Возвращает PositionalParams.Pitch
```

<a id="sym-226961"></a>

## AColorCorrectRegion::SetYaw

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 318 · function

```
void AColorCorrectRegion::SetYaw(double InValue)
```

AST с фрагментами · строки 318–322

```
320 Записывает в PositionalParams.Yaw значение InValue
321 Вызывает NOTIFY_PARAM_SETTER()
```

<a id="sym-226962"></a>

## AColorCorrectRegion::GetYaw

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 324 · function

```
double AColorCorrectRegion::GetYaw() const
```

AST · строки 324–327

```
326 Возвращает PositionalParams.Yaw
```

<a id="sym-226963"></a>

## AColorCorrectRegion::SetRadialOffset

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 329 · function

```
void AColorCorrectRegion::SetRadialOffset(double InValue)
```

AST с фрагментами · строки 329–333

```
331 Записывает в PositionalParams.RadialOffset значение InValue
332 Вызывает NOTIFY_PARAM_SETTER()
```

<a id="sym-226964"></a>

## AColorCorrectRegion::GetRadialOffset

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 335 · function

```
double AColorCorrectRegion::GetRadialOffset() const
```

AST · строки 335–338

```
337 Возвращает PositionalParams.RadialOffset
```

<a id="sym-226965"></a>

## AColorCorrectRegion::SetScale

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 340 · function

```
void AColorCorrectRegion::SetScale(const FVector2D & InScale)
```

AST с фрагментами · строки 340–344

```
342 Записывает в PositionalParams.Scale значение InScale
343 Вызывает NOTIFY_PARAM_SETTER()
```

<a id="sym-226966"></a>

## AColorCorrectRegion::GetScale

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 346 · function

```
FVector2D AColorCorrectRegion::GetScale() const
```

AST · строки 346–349

```
348 Возвращает PositionalParams.Scale
```

<a id="sym-226967"></a>

## AColorCorrectRegion::SetOrigin

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 351 · function

```
void AColorCorrectRegion::SetOrigin(const FTransform & InOrigin)
```

Выполняет присваивание Origin из InOrigin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 351–354

```
353 Записывает в Origin значение InOrigin
```

<a id="sym-226968"></a>

## AColorCorrectRegion::GetOrigin

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 356 · function

```
FTransform AColorCorrectRegion::GetOrigin() const
```

AST · строки 356–359

```
358 Возвращает Origin
```

<a id="sym-226969"></a>

## AColorCorrectRegion::SetPositionalParams

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 361 · function

```
void AColorCorrectRegion::SetPositionalParams(const FDisplayClusterPositionalParams & InParams)
```

AST с фрагментами · строки 361–365

```
363 Записывает в PositionalParams значение InParams
364 Вызывает NOTIFY_PARAM_SETTER()
```

<a id="sym-226970"></a>

## AColorCorrectRegion::GetPositionalParams

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 367 · function

```
FDisplayClusterPositionalParams AColorCorrectRegion::GetPositionalParams() const
```

AST · строки 367–370

```
369 Возвращает PositionalParams
```

<a id="sym-226971"></a>

## AColorCorrectRegion::GetPositionalProperties

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 372 · function

```
void AColorCorrectRegion::GetPositionalProperties(FPositionalPropertyArray & OutPropertyPairs) const
```

AST · строки 372–391

```
374 Объявляет — void* Container = (void*)(&PositionalParams);
376 Объявляет — const TSet<FName>& PropertyNames = GetPositionalPropertyNames();
377 Вызывает OutPropertyPairs.Reserve(PropertyNames.Num())
379 Перебор — for (const FName& PropertyName : PropertyNames)
381   Если (FProperty* Property = FindFProperty<FProperty>(FDisplayClusterPositionalParams::StaticStruct(), PropertyName))
383     Вызывает OutPropertyPairs.Emplace(Container, Property)
387 Если (FStructProperty* ParamsProperty = FindFProperty<FStructProperty>(GetClass(), GET_MEMBER_NAME_CHECKED(AColorCorrectRegion, PositionalParams)))
389   Вызывает OutPropertyPairs.Emplace((void*)this, ParamsProperty)
```

<a id="sym-226972"></a>

## AColorCorrectRegion::GetPositionalPropertiesMemberName

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 393 · function

```
FName AColorCorrectRegion::GetPositionalPropertiesMemberName() const
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами AColorCorrectRegion, PositionalParams. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 393–396

```
395 Возвращает GET_MEMBER_NAME_CHECKED(AColorCorrectRegion, PositionalParams)
```

<a id="sym-226973"></a>

## AColorCorrectionRegion::AColorCorrectionRegion

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 398 · function

```
AColorCorrectionRegion::AColorCorrectionRegion(const FObjectInitializer & ObjectInitializer)
```

AST · строки 398–428

```
399 Инициализирует — : Super(ObjectInitializer)
402 Ветка препроцессора — #if WITH_METADATA
403   Вызывает CreateIcon()
406 Объявляет — UMaterial* Material = LoadObject<UMaterial>(NULL, TEXT("/ColorCorrectRegions/Materials/M_ColorCorrectRegionTransparentPreview.M_ColorCorrectRegionTransparentPreview"), NULL, LOAD_None, NULL);
407 Объявляет — const TArray<UStaticMesh*> StaticMeshes = { Cast<UStaticMesh>(StaticLoadObject(UStaticMesh::StaticClass(), NULL, TEXT("/Engine/BasicShapes/Sphere"))), Cast<UStaticMesh>(StaticLoadObject(UStaticMesh::StaticClass(), NULL, TEXT("/Engine/BasicShapes/Cube"))), Cast<UStaticMesh>(StaticLoadObject(UStaticMesh::StaticClass(), NULL, TEXT("/Engine/BasicShapes/Cylinder"))), Cast<UStaticMesh>(StaticLoadObject(UStaticMesh::StaticClass(), NULL, TEXT("/Engine/BasicShapes/Cone"))) };
415 Перебор — for (EColorCorrectRegionsType CCRType : TEnumRange<EColorCorrectRegionsType>())
417   Объявляет — UStaticMeshComponent* MeshComponent = CreateDefaultSubobject<UStaticMeshComponent>(*UEnum::GetValueAsString(CCRType));
418   Вызывает MeshComponents.Add(MeshComponent)
419   Вызывает MeshComponent->SetupAttachment(RootComponent)
420   Вызывает MeshComponent->SetStaticMesh(StaticMeshes[static_cast<uint8>(CCRType)])
421   Вызывает MeshComponent->SetMaterial(0, Material)
422   Вызывает MeshComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
423   Вызывает MeshComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
424   Записывает в MeshComponent->CastShadow значение false
425   Вызывает MeshComponent->SetHiddenInGame(true)
427 Вызывает ChangeShapeVisibilityForActorType()
```

<a id="sym-226974"></a>

## AColorCorrectionRegion::ChangeShapeVisibilityForActorType

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 430 · function

```
void AColorCorrectionRegion::ChangeShapeVisibilityForActorType()
```

AST · строки 430–433

```
432 Вызывает ChangeShapeVisibilityForActorTypeInternal<EColorCorrectRegionsType>(Type)
```

<a id="sym-226975"></a>

## AColorCorrectionRegion::PostEditChangeProperty

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 436 · function

```
void AColorCorrectionRegion::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 436–445

```
438 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
439 Объявляет — const FName PropertyName = PropertyChangedEvent.GetPropertyName();
441 Если (PropertyName == GET_MEMBER_NAME_CHECKED(AColorCorrectRegion, Type) || PropertyChangedEvent.Property == nullptr)
443   Вызывает ChangeShapeVisibilityForActorType()
```

<a id="sym-226976"></a>

## AColorCorrectionRegion::GetCustomIconName

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 447 · function

```
FName AColorCorrectionRegion::GetCustomIconName() const
```

Возвращает результат TEXT с аргументами "CCR.OutlinerThumbnail". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–450

```
449 Возвращает TEXT("CCR.OutlinerThumbnail")
```

<a id="sym-226977"></a>

## AColorCorrectionRegion::FixMeshComponentReferences

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegion.cpp, строка 452 · function

```
void AColorCorrectionRegion::FixMeshComponentReferences()
```

AST · строки 452–455

```
454 Вызывает FixMeshComponentReferencesInternal<EColorCorrectRegionsType>(Type)
```

<a id="sym-226978"></a>

## __anon5e18dc000111::IsRegionValid

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionSubsystem.cpp, строка 30 · function

```
bool __anon5e18dc000111::IsRegionValid(AColorCorrectRegion * InRegion,UWorld * CurrentWorld)
```

AST · строки 30–40

```
35 Ветка препроцессора — #if WITH_EDITOR
36   Возвращает InRegion && !InRegion->bIsEditorPreviewActor && InRegion->GetWorld() == CurrentWorld
37   Ветка препроцессора — #else
38     Возвращает InRegion && InRegion->GetWorld() == CurrentWorld
```

<a id="sym-226979"></a>

## __anon5e18dc000111::AssignNewPriorityIfNeeded

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionSubsystem.cpp, строка 42 · function

```
void __anon5e18dc000111::AssignNewPriorityIfNeeded(AColorCorrectRegion * InRegion,const TArray<TWeakObjectPtr<AColorCorrectRegion>> & RegionsPriorityBased)
```

AST · строки 42–62

```
44 Объявляет — int32 HighestPriority = 0;
45 Объявляет — bool bAssignNewPriority = InRegion->Priority == 0;
46 Перебор — for (const TWeakObjectPtr<AColorCorrectRegion> Region : RegionsPriorityBased)
48   Если (InRegion->Priority == Region->Priority)
50     Записывает в bAssignNewPriority значение true
52   Записывает в HighestPriority значение HighestPriority < Region->Priority ? Region->Priority : HighestPriority
54 Если (bAssignNewPriority)
56   Записывает в InRegion->Priority значение HighestPriority + (HighestPriority == 0 ? 1 : FMath::Max(CVarCCRPriorityIncrement.GetValueOnAnyThread(), 1))
57   Ветка препроцессора — #if WITH_EDITOR
58     Объявляет — const FScopedTransaction Transaction(LOCTEXT("NewPriorityAssigned", "New Priority Assigned to CC Actor."));
59     Вызывает InRegion->Modify()
```

<a id="sym-226980"></a>

## __anon5e18dc000111::CreateRenderStateForCCActor

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionSubsystem.cpp, строка 64 · function

```
FColorCorrectRenderProxyPtr __anon5e18dc000111::CreateRenderStateForCCActor(TWeakObjectPtr<AColorCorrectRegion> InActorWeakPtr,const bool bInSupportsStencil)
```

AST с фрагментами · строки 64–151

```
66 Объявляет — TStrongObjectPtr<AColorCorrectRegion> InActor = InActorWeakPtr.Pin();
67 Если (!InActor.IsValid() || !IsValid(InActor->GetWorld()))
69   Возвращает nullptr
72 Объявляет — FColorCorrectRenderProxyPtr TempCCRStateRenderThread = MakeShared<FColorCorrectRenderProxy>();
74 Записывает в TempCCRStateRenderThread->bIsActiveThisFrame значение InActor->Enabled
75 Ветка препроцессора — #if WITH_EDITOR
76   Фрагмент с неоднозначным синтаксисом — && !InActor->IsHiddenEd()
78 Фрагмент с неоднозначным синтаксисом — &&
78 Операция — !(InActor->GetWorld()->HasBegunPlay() && InActor->IsHidden())
80 Если (!TempCCRStateRenderThread->bIsActiveThisFrame)
82   Возвращает nullptr
85 Если (AColorCorrectionWindow* CCWindow = Cast<AColorCorrectionWindow>(InActor.Get()))
87   Записывает в TempCCRStateRenderThread->WindowType значение CCWindow->WindowType
88   Записывает в TempCCRStateRenderThread->ProxyType значение FColorCorrectRenderProxy::DistanceBased
90 Иначе
92   Записывает в TempCCRStateRenderThread->Type значение InActor->Type
93   Записывает в TempCCRStateRenderThread->ProxyType значение FColorCorrectRenderProxy::PriorityBased
96 Записывает в TempCCRStateRenderThread->World значение InActor->GetWorld()
97 Записывает в TempCCRStateRenderThread->Priority значение InActor->Priority
98 Записывает в TempCCRStateRenderThread->Intensity значение InActor->Intensity
101 Записывает в TempCCRStateRenderThread->Inner значение FMath::Min<float>(InActor->Outer, InActor->Inner)
102 Записывает в TempCCRStateRenderThread->Outer значение FMath::Max<float>(InActor->Outer, InActor->Inner)
104 Если (TempCCRStateRenderThread->Inner == TempCCRStateRenderThread->Outer)
106   Обновляет TempCCRStateRenderThread->Inner операцией -= с 0.0001f
109 Записывает в TempCCRStateRenderThread->Falloff значение InActor->Falloff
110 Записывает в TempCCRStateRenderThread->Invert значение InActor->Invert
111 Записывает в TempCCRStateRenderThread->TemperatureType значение InActor->TemperatureType
112 Записывает в TempCCRStateRenderThread->Temperature значение InActor->Temperature
113 Записывает в TempCCRStateRenderThread->Tint значение InActor->Tint
114 Записывает в TempCCRStateRenderThread->ColorGradingSettings значение InActor->ColorGradingSettings
115 Записывает в TempCCRStateRenderThread->bEnablePerActorCC значение bInSupportsStencil && InActor->bEnablePerActorCC
116 Записывает в TempCCRStateRenderThread->PerActorColorCorrection значение InActor->PerActorColorCorrection
118 Вызывает InActor->GetActorBounds(false, TempCCRStateRenderThread->BoxOrigin, TempCCRStateRenderThread->BoxExtent)
120 Записывает в TempCCRStateRenderThread->ActorLocation значение (FVector3f)InActor->GetActorLocation()
121 Записывает в TempCCRStateRenderThread->ActorRotation значение (FVector3f)InActor->GetActorRotation().Euler()
122 Записывает в TempCCRStateRenderThread->ActorScale значение (FVector3f)InActor->GetActorScale()
127 Перебор — for (const TSoftObjectPtr<AActor>& StencilActor : InActor->AffectedActors)
129   Если (!StencilActor.IsValid())
131     Переходит к следующей итерации — continue;
133   Объявляет — TArray<UPrimitiveComponent*> PrimitiveComponents;
134   Вызывает StencilActor->GetComponents<UPrimitiveComponent>(PrimitiveComponents)
135   Перебор — for (UPrimitiveComponent* PrimitiveComponent : PrimitiveComponents)
137     Если (PrimitiveComponent->bRenderCustomDepth)
139       Вызывает TempCCRStateRenderThread->StencilIds.Add(static_cast<uint32>(PrimitiveComponent->CustomDepthStencilValue))
146 Если (!(TempCCRStateRenderThread->FirstPrimitiveId == InActor->IdentityComponent->GetPrimitiveSceneId()))
148   Записывает в TempCCRStateRenderThread->FirstPrimitiveId значение InActor->IdentityComponent->GetPrimitiveSceneId()
150 Возвращает TempCCRStateRenderThread
```

<a id="sym-226981"></a>

## UColorCorrectRegionsSubsystem::Initialize

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionSubsystem.cpp, строка 154 · function

```
void UColorCorrectRegionsSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 154–181

```
156 Ветка препроцессора — #if WITH_EDITOR
157   Если (GetWorld()->WorldType == EWorldType::Editor)
159     Вызывает GEngine->OnLevelActorAdded().AddUObject(this, &UColorCorrectRegionsSubsystem::OnActorSpawned)
160     Вызывает GEngine->OnLevelActorDeleted().AddUObject(this, &UColorCorrectRegionsSubsystem::OnActorDeleted, true)
162     Вызывает FEditorDelegates::OnDuplicateActorsBegin.AddUObject(this, &UColorCorrectRegionsSubsystem::OnDuplicateActorsBegin)
163     Вызывает FEditorDelegates::OnDuplicateActorsEnd.AddUObject(this, &UColorCorrectRegionsSubsystem::OnDuplicateActorsEnd)
165     Вызывает FEditorDelegates::OnEditPasteActorsBegin.AddUObject(this, &UColorCorrectRegionsSubsystem::OnDuplicateActorsBegin)
166     Вызывает FEditorDelegates::OnEditPasteActorsEnd.AddUObject(this, &UColorCorrectRegionsSubsystem::OnDuplicateActorsEnd)
171 Записывает в PostProcessSceneViewExtension значение FSceneViewExtensions::NewExtension<FColorCorrectRegionsSceneViewExtension>(GetWorld(), this)
173 Ветка препроцессора — #if WITH_EDITOR
174   Если (GetWorld()->WorldType == EWorldType::Editor)
176     Записывает в MultiUserManager значение MakeUnique<FCCRMultiUserManager>(this)
180 Вызывает Super::Initialize(Collection)
```

<a id="sym-226982"></a>

## UColorCorrectRegionsSubsystem::Deinitialize

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionSubsystem.cpp, строка 183 · function

```
void UColorCorrectRegionsSubsystem::Deinitialize()
```

AST · строки 183–242

```
185 Ветка препроцессора — #if WITH_EDITOR
186   Если (GetWorld()->WorldType == EWorldType::Editor)
188     Вызывает MultiUserManager.Reset()
190     Вызывает GEngine->OnLevelActorAdded().RemoveAll(this)
191     Вызывает GEngine->OnLevelActorDeleted().RemoveAll(this)
193     Вызывает FEditorDelegates::OnDuplicateActorsBegin.RemoveAll(this)
194     Вызывает FEditorDelegates::OnDuplicateActorsEnd.RemoveAll(this)
196     Вызывает FEditorDelegates::OnEditPasteActorsBegin.RemoveAll(this)
197     Вызывает FEditorDelegates::OnEditPasteActorsEnd.RemoveAll(this)
203 Вызывает PostProcessSceneViewExtension->IsActiveThisFrameFunctions.Empty()
205 Объявляет — FSceneViewExtensionIsActiveFunctor IsActiveFunctor;
207 Записывает в IsActiveFunctor.IsActiveFunction значение [](const ISceneViewExtension* SceneViewExtension, const FSceneViewExtensionContext& Context) { return TOptional<bool>(false); }
212 Вызывает PostProcessSceneViewExtension->IsActiveThisFrameFunctions.Add(IsActiveFunctor)
215 Вызывает ENQUEUE_RENDER_COMMAND(ReleaseSVE)([this](FRHICommandListImmediate& RHICmdList) { // Prevent this SVE from being gathered, in case it is kept alive by a strong reference somewhere else. { PostProcessSceneViewExtension->IsActiveThisFrameFunctions.Empty(); FSceneViewExtensionIsActiveFunctor IsActiveFunctor; IsActiveFunctor.IsActiveFunction = [](const ISceneViewExtension* SceneViewExtension, const FSceneViewExtensionContext& Context) { return TOptional<bool>(false); }; PostProcessSceneViewExtension->IsActiveThisFrameFunctions.Add(IsActiveFunctor); } PostProcessSceneViewExtension->Invalidate(); PostProcessSceneViewExtension.Reset(); PostProcessSceneViewExtension = nullptr; })
237 Вызывает FlushRenderingCommands()
239 Вызывает RegionsPriorityBased.Reset()
240 Вызывает RegionsDistanceBased.Reset()
241 Вызывает Super::Deinitialize()
```

<a id="sym-226983"></a>

## UColorCorrectRegionsSubsystem::Deinitialize::__anon5e18dc000202

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionSubsystem.cpp, строка 208 · function

```
UColorCorrectRegionsSubsystem::Deinitialize::__anon5e18dc000202(const ISceneViewExtension* SceneViewExtension, const FSceneViewExtensionContext& Context)
```

Лямбда AST · строки 208–210

```
207 Захват лямбды — []
209 Возвращает TOptional<bool>(false)
```

<a id="sym-226984"></a>

## UColorCorrectRegionsSubsystem::Deinitialize::__anon5e18dc000302

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionSubsystem.cpp, строка 216 · function

```
UColorCorrectRegionsSubsystem::Deinitialize::__anon5e18dc000302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 216–234

```
215 Захват лямбды — [this]
219 Вызывает PostProcessSceneViewExtension->IsActiveThisFrameFunctions.Empty()
221 Объявляет — FSceneViewExtensionIsActiveFunctor IsActiveFunctor;
223 Записывает в IsActiveFunctor.IsActiveFunction значение [](const ISceneViewExtension* SceneViewExtension, const FSceneViewExtensionContext& Context) { return TOptional<bool>(false); }
228 Вызывает PostProcessSceneViewExtension->IsActiveThisFrameFunctions.Add(IsActiveFunctor)
231 Вызывает PostProcessSceneViewExtension->Invalidate()
232 Вызывает PostProcessSceneViewExtension.Reset()
233 Записывает в PostProcessSceneViewExtension значение nullptr
```

<a id="sym-226985"></a>

## UColorCorrectRegionsSubsystem::Deinitialize::__anon5e18dc000302::__anon5e18dc000402

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionSubsystem.cpp, строка 224 · function

```
UColorCorrectRegionsSubsystem::Deinitialize::__anon5e18dc000302::__anon5e18dc000402(const ISceneViewExtension* SceneViewExtension, const FSceneViewExtensionContext& Context)
```

Лямбда AST · строки 224–226

```
223 Захват лямбды — []
225 Возвращает TOptional<bool>(false)
```

<a id="sym-226986"></a>

## UColorCorrectRegionsSubsystem::Tick

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionSubsystem.cpp, строка 244 · function

```
void UColorCorrectRegionsSubsystem::Tick(float DeltaTime)
```

AST · строки 244–277

```
246 Вызывает Super::Tick(DeltaTime)
247 Вызывает RefreshRegions()
251 Обновляет TimeSinceLastValidityCheck операцией += с DeltaTime
252 Объявляет — const float WaitTimeInSecs = 1.0;
253 Если (TimeSinceLastValidityCheck >= WaitTimeInSecs)
255   Объявляет — auto CheckRegion = [this](const TWeakObjectPtr<AColorCorrectRegion>& Region) { if (!Region.IsValid()) { return; } CheckAssignedActorsValidity(Region.Get()); };
264   Перебор — for (const TWeakObjectPtr<AColorCorrectRegion>& Region : RegionsPriorityBased)
266     Вызывает CheckRegion(Region)
268   Перебор — for (const TWeakObjectPtr<AColorCorrectRegion>& Region : RegionsDistanceBased)
270     Вызывает CheckRegion(Region)
273   Записывает в TimeSinceLastValidityCheck значение 0
```

<a id="sym-226987"></a>

## UColorCorrectRegionsSubsystem::Tick::__anon5e18dc000502

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionSubsystem.cpp, строка 256 · function

```
UColorCorrectRegionsSubsystem::Tick::__anon5e18dc000502(const TWeakObjectPtr<AColorCorrectRegion>& Region)
```

Лямбда AST · строки 256–262

```
255 Захват лямбды — [this]
257 Если (!Region.IsValid())
259   Завершает вызов без значения
261 Вызывает CheckAssignedActorsValidity(Region.Get())
```

<a id="sym-226988"></a>

## UColorCorrectRegionsSubsystem::TransferStates

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionSubsystem.cpp, строка 279 · function

```
void UColorCorrectRegionsSubsystem::TransferStates()
```

AST · строки 279–340

```
281 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(CCR.TransferStates)
283 Объявляет — TArray<FColorCorrectRenderProxyPtr> TempProxiesPriority;
284 Объявляет — TArray<FColorCorrectRenderProxyPtr> TempProxiesDistance;
287 Объявляет — static bool bNotifiedAboutCustomDepth = false;
288 Объявляет — static const auto CVarCustomDepth = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.CustomDepth"));
289 Объявляет — constexpr int32 EnabledWithStencil = 3;
290 Объявляет — const bool bSupportsStencil = CVarCustomDepth->GetValueOnAnyThread() == EnabledWithStencil;
292 Перебор — for (TWeakObjectPtr<AColorCorrectRegion> Region : RegionsPriorityBased)
294   Если (FColorCorrectRenderProxyPtr ProxyPtr = CreateRenderStateForCCActor(Region, bSupportsStencil))
296     Вызывает TempProxiesPriority.Add(ProxyPtr)
300 Перебор — for (TWeakObjectPtr<AColorCorrectRegion> Region : RegionsDistanceBased)
302   Если (FColorCorrectRenderProxyPtr ProxyPtr = CreateRenderStateForCCActor(Region, bSupportsStencil))
304     Вызывает TempProxiesDistance.Add(ProxyPtr)
309 Вызывает TempProxiesPriority.Sort([](const FColorCorrectRenderProxyPtr& A, const FColorCorrectRenderProxyPtr& B) { // Regions with the same priority could potentially cause flickering on overlap return A->Priority < B->Priority; })
314 Объявляет — const int32 TransferCount = TempProxiesPriority.Num() + TempProxiesDistance.Num();
315 Если (TransferCount > 0)
317   Если (!bNotifiedAboutCustomDepth && !bSupportsStencil)
319     Объявляет — FString InvalidCustomDepthSettingString = "Per Actor Color Correction requires Custom Depth Mode to be set to \"Enabled With Stencil\"";
320     Вызывает UE_LOGF(ColorCorrectRegions, Error, "%ls", *InvalidCustomDepthSettingString)
322     Ветка препроцессора — #if WITH_EDITOR
323       Объявляет — FNotificationInfo Info(FText::FromString(InvalidCustomDepthSettingString));
324       Записывает в Info.ExpireDuration значение 5.0f
325       Записывает в Info.Image значение FCoreStyle::Get().GetBrush(TEXT("MessageLog.Warning"))
327       Вызывает FSlateNotificationManager::Get().AddNotification(Info)
330     Записывает в bNotifiedAboutCustomDepth значение true
334 Вызывает ENQUEUE_RENDER_COMMAND(CopyCCProxies)([this, TempProxiesPriority = MoveTemp(TempProxiesPriority), TempProxiesDistance = MoveTemp(TempProxiesDistance)](FRHICommandListImmediate& RHICmdList) { ProxiesPriorityBased = TempProxiesPriority; ProxiesDistanceBased = TempProxiesDistance; } )
```

<a id="sym-226989"></a>

## UColorCorrectRegionsSubsystem::TransferStates::__anon5e18dc000602

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionSubsystem.cpp, строка 309 · function

```
UColorCorrectRegionsSubsystem::TransferStates::__anon5e18dc000602(const FColorCorrectRenderProxyPtr& A, const FColorCorrectRenderProxyPtr& B)
```

Лямбда AST · строки 309–312

```
309 Захват лямбды — []
311 Возвращает A->Priority < B->Priority
```

<a id="sym-226990"></a>

## UColorCorrectRegionsSubsystem::TransferStates::__anon5e18dc000702

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionSubsystem.cpp, строка 335 · function

```
UColorCorrectRegionsSubsystem::TransferStates::__anon5e18dc000702(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 335–338

```
334 Захват лямбды — [this, TempProxiesPriority = MoveTemp(TempProxiesPriority), TempProxiesDistance = MoveTemp(TempProxiesDistance)]
336 Записывает в ProxiesPriorityBased значение TempProxiesPriority
337 Записывает в ProxiesDistanceBased значение TempProxiesDistance
```

<a id="sym-226991"></a>

## UColorCorrectRegionsSubsystem::OnActorSpawned

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionSubsystem.cpp, строка 343 · function

```
void UColorCorrectRegionsSubsystem::OnActorSpawned(AActor * InActor)
```

AST · строки 343–349

```
345 Если (bDuplicationStarted)
347   Вызывает DuplicatedActors.Add(InActor)
```

<a id="sym-226992"></a>

## UColorCorrectRegionsSubsystem::OnActorDeleted

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionSubsystem.cpp, строка 351 · function

```
void UColorCorrectRegionsSubsystem::OnActorDeleted(AActor * InActor,bool bClearStencilIdValues)
```

AST с фрагментами · строки 351–370

```
353 Объявляет — AColorCorrectRegion* AsRegion = Cast<AColorCorrectRegion>(InActor);
354 Фрагмент с неоднозначным синтаксисом — if (AsRegion
355 Ветка препроцессора — #if WITH_EDITORONLY_DATA
356   Фрагмент с неоднозначным синтаксисом — && !AsRegion->bIsEditorPreviewActor)
357   Ветка препроцессора — #else
358   Фрагмент с неоднозначным синтаксисом — )
361 Ветка препроцессора — #if WITH_EDITOR
364   Если (bClearStencilIdValues)
366     Вызывает FColorCorrectRegionsStencilManager::OnCCRRemoved(GetWorld(), AsRegion)
```

<a id="sym-226993"></a>

## UColorCorrectRegionsSubsystem::OnDuplicateActorsEnd

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionSubsystem.cpp, строка 372 · function

```
void UColorCorrectRegionsSubsystem::OnDuplicateActorsEnd()
```

AST · строки 372–389

```
374 Записывает в bDuplicationStarted значение false
376 Перебор — for (AActor* DuplicatedActor : DuplicatedActors)
378   Если (AColorCorrectRegion* AsRegion = Cast<AColorCorrectRegion>(DuplicatedActor))
380     Вызывает AssignNewPriorityIfNeeded(AsRegion, RegionsPriorityBased)
382   Иначе
384     Вызывает FColorCorrectRegionsStencilManager::CleanActor(DuplicatedActor)
388 Вызывает DuplicatedActors.Empty()
```

<a id="sym-226994"></a>

## UColorCorrectRegionsSubsystem::AssignStencilIdsToPerActorCC

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionSubsystem.cpp, строка 391 · function

```
void UColorCorrectRegionsSubsystem::AssignStencilIdsToPerActorCC(AColorCorrectRegion * Region,bool bIgnoreUserNotificaion,bool bSoftAssign)
```

AST · строки 391–408

```
393 Ветка препроцессора — #if WITH_EDITOR
394   Если (!bSoftAssign && GEditor)
396     Вызывает GEditor->BeginTransaction(LOCTEXT("PerActorCCActorAssigned", "Per actor CC Actor Assigned"))
399 Вызывает FColorCorrectRegionsStencilManager::AssignStencilIdsToAllActorsForCCR(GetWorld(), Region, bIgnoreUserNotificaion, bSoftAssign)
401 Ветка препроцессора — #if WITH_EDITOR
402   Если (!bSoftAssign && GEditor)
404     Вызывает this->Modify()
405     Вызывает GEditor->EndTransaction()
```

<a id="sym-226995"></a>

## UColorCorrectRegionsSubsystem::ClearStencilIdsToPerActorCC

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionSubsystem.cpp, строка 410 · function

```
void UColorCorrectRegionsSubsystem::ClearStencilIdsToPerActorCC(AColorCorrectRegion * Region)
```

AST · строки 410–428

```
412 Ветка препроцессора — #if WITH_EDITOR
413   Если (GEditor)
415     Вызывает GEditor->BeginTransaction(LOCTEXT("PerActorCCActorRemoved", "Per actor CC Actor Removed"))
419 Вызывает FColorCorrectRegionsStencilManager::RemoveStencilNumberForSelectedRegion(GetWorld(), Region)
420 Вызывает this->Modify()
422 Ветка препроцессора — #if WITH_EDITOR
423   Если (GEditor)
425     Вызывает GEditor->EndTransaction()
```

<a id="sym-226996"></a>

## UColorCorrectRegionsSubsystem::CheckAssignedActorsValidity

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionSubsystem.cpp, строка 430 · function

```
void UColorCorrectRegionsSubsystem::CheckAssignedActorsValidity(AColorCorrectRegion * Region)
```

Передаёт управление FColorCorrectRegionsStencilManager::CheckAssignedActorsValidity с аргументами Region. Сам вызов записан как отдельная инструкция.

AST · строки 430–433

```
432 Вызывает FColorCorrectRegionsStencilManager::CheckAssignedActorsValidity(Region)
```

<a id="sym-226997"></a>

## UColorCorrectRegionsSubsystem::NotifyPerActorCCChanged

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionSubsystem.cpp, строка 435 · function

```
void UColorCorrectRegionsSubsystem::NotifyPerActorCCChanged(AColorCorrectRegion * Region)
```

AST · строки 435–443

```
437 Ветка препроцессора — #if WITH_EDITOR
438   Если (MultiUserManager)
440     Вызывает MultiUserManager->SendPerActorAssignmentEvent(Region)
```

<a id="sym-226998"></a>

## UColorCorrectRegionsSubsystem::RefreshRegions

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionSubsystem.cpp, строка 445 · function

```
void UColorCorrectRegionsSubsystem::RefreshRegions()
```

AST · строки 445–464

```
447 Вызывает RegionsPriorityBased.Reset()
448 Вызывает RegionsDistanceBased.Reset()
449 Цикл — for (TActorIterator<AColorCorrectRegion> It(GetWorld()); It; ++It)
451   Объявляет — AColorCorrectRegion* AsRegion = *It;
452   Если (IsRegionValid(AsRegion, GetWorld()))
454     Если (!Cast<AColorCorrectionWindow>(AsRegion))
456       Вызывает RegionsPriorityBased.Add(AsRegion)
458     Иначе
460       Вызывает RegionsDistanceBased.Add(AsRegion)
```

<a id="sym-226999"></a>

## FColorCorrectRegionsModule::StartupModule

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsModule.cpp, строка 19 · function

```
void FColorCorrectRegionsModule::StartupModule()
```

AST · строки 19–27

```
21 Объявляет — FString PluginShaderDir = FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("ColorCorrectRegions"))->GetBaseDir(), TEXT("Shaders"));
22 Вызывает AddShaderSourceDirectoryMapping(TEXT("/ColorCorrectRegionsShaders"), PluginShaderDir)
24 Ветка препроцессора — #if WITH_EDITOR
25   Вызывает RegisterOutlinerFilters()
```

<a id="sym-227000"></a>

## FColorCorrectRegionsModule::ShutdownModule

Plugins/Experimental/ColorCorrectRegions/Source/ColorCorrectRegions/Private/ColorCorrectRegionsModule.cpp, строка 29 · function

```
void FColorCorrectRegionsModule::ShutdownModule()
```

AST · строки 29–32

```
30 Пустое тело функции.
```

