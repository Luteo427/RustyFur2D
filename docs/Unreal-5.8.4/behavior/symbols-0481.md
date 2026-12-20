# Записи 480001–481000

[По модулям](README.md) · [Предыдущий том](symbols-0480.md) · [Следующий том](symbols-0482.md)

<a id="sym-480001"></a>

## FMetaHumanFaceFittingSolverStyle::GetStyleSetName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Private/MetaHumanFaceFittingSolverStyle.cpp, строка 24 · function

```
const FName & FMetaHumanFaceFittingSolverStyle::GetStyleSetName() const
```

Границы Ctags · строки 24–27

```
26 Возвращает StyleName
```

<a id="sym-480002"></a>

## FMetaHumanFaceFittingSolverStyle::Get

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Private/MetaHumanFaceFittingSolverStyle.cpp, строка 29 · function

```
const FMetaHumanFaceFittingSolverStyle & FMetaHumanFaceFittingSolverStyle::Get()
```

Границы Ctags · строки 29–34

```
31 Объявляет — static FMetaHumanFaceFittingSolverStyle StyleInstance;
33 Возвращает StyleInstance
```

<a id="sym-480003"></a>

## FMetaHumanFaceFittingSolverStyle::ReloadTextures

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Private/MetaHumanFaceFittingSolverStyle.cpp, строка 36 · function

```
void FMetaHumanFaceFittingSolverStyle::ReloadTextures()
```

AST · строки 36–42

```
38 Если (FSlateApplication::IsInitialized())
40   Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-480004"></a>

## FMetaHumanFaceFittingSolverStyle::Register

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Private/MetaHumanFaceFittingSolverStyle.cpp, строка 44 · function

```
void FMetaHumanFaceFittingSolverStyle::Register()
```

AST · строки 44–47

```
46 Вызывает FSlateStyleRegistry::RegisterSlateStyle(Get())
```

<a id="sym-480005"></a>

## FMetaHumanFaceFittingSolverStyle::Unregister

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Private/MetaHumanFaceFittingSolverStyle.cpp, строка 49 · function

```
void FMetaHumanFaceFittingSolverStyle::Unregister()
```

AST · строки 49–52

```
51 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
```

<a id="sym-480006"></a>

## FMetaHumanFaceFittingSolverStyle::GetStyleSetName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Private/MetaHumanFaceFittingSolverStyle.h, строка 13 · prototype

```
const FName & FMetaHumanFaceFittingSolverStyle::GetStyleSetName() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480001)

<a id="sym-480007"></a>

## FMetaHumanFaceFittingSolverStyle::Get

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Private/MetaHumanFaceFittingSolverStyle.h, строка 14 · prototype

```
const FMetaHumanFaceFittingSolverStyle & FMetaHumanFaceFittingSolverStyle::Get()
```

[Разбор связанной реализации](symbols-0481.md#sym-480002)

<a id="sym-480008"></a>

## FMetaHumanFaceFittingSolverStyle::ReloadTextures

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Private/MetaHumanFaceFittingSolverStyle.h, строка 16 · prototype

```
void FMetaHumanFaceFittingSolverStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-0481.md#sym-480003)

<a id="sym-480009"></a>

## FMetaHumanFaceFittingSolverStyle::Register

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Private/MetaHumanFaceFittingSolverStyle.h, строка 18 · prototype

```
void FMetaHumanFaceFittingSolverStyle::Register()
```

[Разбор связанной реализации](symbols-0481.md#sym-480004)

<a id="sym-480010"></a>

## FMetaHumanFaceFittingSolverStyle::Unregister

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Private/MetaHumanFaceFittingSolverStyle.h, строка 19 · prototype

```
void FMetaHumanFaceFittingSolverStyle::Unregister()
```

[Разбор связанной реализации](symbols-0481.md#sym-480005)

<a id="sym-480011"></a>

## FMetaHumanFaceFittingSolverStyle::FMetaHumanFaceFittingSolverStyle

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Private/MetaHumanFaceFittingSolverStyle.h, строка 23 · prototype

```
FMetaHumanFaceFittingSolverStyle::FMetaHumanFaceFittingSolverStyle()
```

[Разбор связанной реализации](symbols-0480.md#sym-480000)

<a id="sym-480012"></a>

## FMetaHumanFaceFittingSolverTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Private/Tests/MetaHumanFaceFittingSolverTests.cpp, строка 14 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMetaHumanFaceFittingSolverTest,"MetaHuman.FaceFittingSolver",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)bool FMetaHumanFaceFittingSolverTest::RunTest(const FString & InParameters)
```

AST с фрагментами · строки 14–35

```
16 Объявляет — bool bIsOK = true;
18 Объявляет — UMetaHumanFaceFittingSolver* FaceFittingSolver = LoadObject<UMetaHumanFaceFittingSolver>(GetTransientPackage(), TEXT("/" UE_PLUGIN_NAME "/MeshFitting/GenericFaceFittingSolver.GenericFaceFittingSolver"));
19 Объявляет — UMetaHumanFaceAnimationSolver* FaceAnimationSolver = LoadObject<UMetaHumanFaceAnimationSolver>(GetTransientPackage(), TEXT("/" UE_PLUGIN_NAME "/Solver/GenericFaceAnimationSolver.GenericFaceAnimationSolver"));
20 Объявляет — UMetaHumanConfig* PredictiveSolver = LoadObject<UMetaHumanConfig>(GetTransientPackage(), TEXT("/MetaHumanDepthProcessing/Solver/GenericPredictiveSolver.GenericPredictiveSolver"));
22 Если (FaceFittingSolver && FaceAnimationSolver && PredictiveSolver)
24   Обновляет bIsOK операцией &= с TestFalse(TEXT("Override device config"), FaceFittingSolver->bOverrideDeviceConfig)
25   Обновляет bIsOK операцией &= с TestNull(TEXT("Device config"), FaceFittingSolver->DeviceConfig)
26   Обновляет bIsOK операцией &= с TestEqual(TEXT("Face animation solver"), FaceFittingSolver->FaceAnimationSolver.Get(), FaceAnimationSolver)
27   Обновляет bIsOK операцией &= с TestEqual(TEXT("Predictive solver"), FaceFittingSolver->PredictiveSolver.Get(), PredictiveSolver)
29 Иначе
31   Обновляет bIsOK операцией &= с TestTrue(TEXT("Loaded asset"), false)
34 Возвращает bIsOK
```

<a id="sym-480013"></a>

## UMetaHumanFaceFittingSolver::DECLARE_MULTICAST_DELEGATE

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Public/MetaHumanFaceFittingSolver.h, строка 26 · prototype

```
UMetaHumanFaceFittingSolver::DECLARE_MULTICAST_DELEGATE(FOnInternalsChanged)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnInternalsChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-480014"></a>

## UMetaHumanFaceFittingSolver::PostTransacted

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Public/MetaHumanFaceFittingSolver.h, строка 32 · prototype

```
UE_API void UMetaHumanFaceFittingSolver::PostTransacted(const FTransactionObjectEvent & InTransactionEvent)
```

[Разбор связанной реализации](symbols-0480.md#sym-479982)

<a id="sym-480015"></a>

## UMetaHumanFaceFittingSolver::LoadFaceFittingSolvers

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Public/MetaHumanFaceFittingSolver.h, строка 50 · prototype

```
UE_API void UMetaHumanFaceFittingSolver::LoadFaceFittingSolvers()
```

[Разбор связанной реализации](symbols-0480.md#sym-479983)

Комментарий исходника

```
Load the solvers for face fitting
```

<a id="sym-480016"></a>

## UMetaHumanFaceFittingSolver::LoadPredictiveSolver

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Public/MetaHumanFaceFittingSolver.h, строка 53 · prototype

```
UE_API void UMetaHumanFaceFittingSolver::LoadPredictiveSolver()
```

[Разбор связанной реализации](symbols-0480.md#sym-479984)

Комментарий исходника

```
Load Solver that will be trained as part of preparing identity for performance
```

<a id="sym-480017"></a>

## UMetaHumanFaceFittingSolver::CanProcess

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Public/MetaHumanFaceFittingSolver.h, строка 55 · prototype

```
UE_API bool UMetaHumanFaceFittingSolver::CanProcess() const
```

[Разбор связанной реализации](symbols-0480.md#sym-479985)

<a id="sym-480018"></a>

## UMetaHumanFaceFittingSolver::GetConfigDisplayName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Public/MetaHumanFaceFittingSolver.h, строка 56 · prototype

```
UE_API bool UMetaHumanFaceFittingSolver::GetConfigDisplayName(class UCaptureData * InCaptureData,FString & OutName) const
```

[Разбор связанной реализации](symbols-0480.md#sym-479986)

<a id="sym-480019"></a>

## UMetaHumanFaceFittingSolver::GetFittingTemplateData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Public/MetaHumanFaceFittingSolver.h, строка 58 · prototype

```
UE_API FString UMetaHumanFaceFittingSolver::GetFittingTemplateData(class UCaptureData * InCaptureData=nullptr) const
```

[Разбор связанной реализации](symbols-0480.md#sym-479987)

<a id="sym-480020"></a>

## UMetaHumanFaceFittingSolver::GetFittingConfigData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Public/MetaHumanFaceFittingSolver.h, строка 59 · prototype

```
UE_API FString UMetaHumanFaceFittingSolver::GetFittingConfigData(class UCaptureData * InCaptureData=nullptr) const
```

[Разбор связанной реализации](symbols-0480.md#sym-479988)

<a id="sym-480021"></a>

## UMetaHumanFaceFittingSolver::GetFittingConfigTeethData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Public/MetaHumanFaceFittingSolver.h, строка 60 · prototype

```
UE_API FString UMetaHumanFaceFittingSolver::GetFittingConfigTeethData(class UCaptureData * InCaptureData=nullptr) const
```

[Разбор связанной реализации](symbols-0480.md#sym-479989)

<a id="sym-480022"></a>

## UMetaHumanFaceFittingSolver::GetFittingIdentityModelData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Public/MetaHumanFaceFittingSolver.h, строка 61 · prototype

```
UE_API FString UMetaHumanFaceFittingSolver::GetFittingIdentityModelData(class UCaptureData * InCaptureData=nullptr) const
```

[Разбор связанной реализации](symbols-0480.md#sym-479990)

<a id="sym-480023"></a>

## UMetaHumanFaceFittingSolver::GetFittingControlsData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Public/MetaHumanFaceFittingSolver.h, строка 62 · prototype

```
UE_API FString UMetaHumanFaceFittingSolver::GetFittingControlsData(class UCaptureData * InCaptureData=nullptr) const
```

[Разбор связанной реализации](symbols-0480.md#sym-479991)

<a id="sym-480024"></a>

## UMetaHumanFaceFittingSolver::GetPredictiveGlobalTeethTrainingData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Public/MetaHumanFaceFittingSolver.h, строка 64 · prototype

```
UE_API TArray<uint8> UMetaHumanFaceFittingSolver::GetPredictiveGlobalTeethTrainingData() const
```

[Разбор связанной реализации](symbols-0480.md#sym-479992)

<a id="sym-480025"></a>

## UMetaHumanFaceFittingSolver::GetPredictiveTrainingData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Public/MetaHumanFaceFittingSolver.h, строка 65 · prototype

```
UE_API TArray<uint8> UMetaHumanFaceFittingSolver::GetPredictiveTrainingData() const
```

[Разбор связанной реализации](symbols-0480.md#sym-479993)

<a id="sym-480026"></a>

## UMetaHumanFaceFittingSolver::OnInternalsChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Public/MetaHumanFaceFittingSolver.h, строка 67 · prototype

```
UE_API FOnInternalsChanged & UMetaHumanFaceFittingSolver::OnInternalsChanged()
```

[Разбор связанной реализации](symbols-0480.md#sym-479994)

<a id="sym-480027"></a>

## UMetaHumanFaceFittingSolver::GetEffectiveConfig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Public/MetaHumanFaceFittingSolver.h, строка 71 · prototype

```
UE_API class UMetaHumanConfig * UMetaHumanFaceFittingSolver::GetEffectiveConfig(class UCaptureData * InCaptureData) const
```

[Разбор связанной реализации](symbols-0480.md#sym-479995)

<a id="sym-480028"></a>

## UMetaHumanFaceFittingSolver::JsonObjectAsString

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Public/MetaHumanFaceFittingSolver.h, строка 73 · prototype

```
UE_API FString UMetaHumanFaceFittingSolver::JsonObjectAsString(TSharedPtr<class FJsonObject> InJsonObject) const
```

[Разбор связанной реализации](symbols-0480.md#sym-479996)

<a id="sym-480029"></a>

## UMetaHumanFaceFittingSolver::NotifyInternalsChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolver/Public/MetaHumanFaceFittingSolver.h, строка 77 · prototype

```
UE_API void UMetaHumanFaceFittingSolver::NotifyInternalsChanged()
```

[Разбор связанной реализации](symbols-0480.md#sym-479997)

<a id="sym-480030"></a>

## UAssetDefinition_MetaHumanFaceFittingSolver::GetAssetDisplayName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolverEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanFaceFittingSolver.cpp, строка 9 · function

```
FText UAssetDefinition_MetaHumanFaceFittingSolver::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "MetaHuman", "MetaHumanFaceFittingSolverAssetName", "Face Fitting Solver". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает NSLOCTEXT("MetaHuman", "MetaHumanFaceFittingSolverAssetName", "Face Fitting Solver")
```

<a id="sym-480031"></a>

## UAssetDefinition_MetaHumanFaceFittingSolver::GetAssetColor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolverEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanFaceFittingSolver.cpp, строка 14 · function

```
FLinearColor UAssetDefinition_MetaHumanFaceFittingSolver::GetAssetColor() const
```

AST · строки 14–17

```
16 Возвращает FColor::Orange
```

<a id="sym-480032"></a>

## UAssetDefinition_MetaHumanFaceFittingSolver::GetAssetClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolverEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanFaceFittingSolver.cpp, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_MetaHumanFaceFittingSolver::GetAssetClass() const
```

Возвращает результат UMetaHumanFaceFittingSolver::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает UMetaHumanFaceFittingSolver::StaticClass()
```

<a id="sym-480033"></a>

## UAssetDefinition_MetaHumanFaceFittingSolver::GetAssetCategories

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolverEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanFaceFittingSolver.cpp, строка 24 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MetaHumanFaceFittingSolver::GetAssetCategories() const
```

AST · строки 24–27

```
26 Возвращает FModuleManager::GetModuleChecked<IMetaHumanCoreEditorModule>(TEXT("MetaHumanCoreEditor")).GetMetaHumanAdvancedAssetCategoryPath()
```

<a id="sym-480034"></a>

## UAssetDefinition_MetaHumanFaceFittingSolver::GetAssetDisplayName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolverEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanFaceFittingSolver.h, строка 17 · prototype

```
FText UAssetDefinition_MetaHumanFaceFittingSolver::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480030)

Комментарий исходника

```
~Begin UAssetDefinitionDefault interface
```

<a id="sym-480035"></a>

## UAssetDefinition_MetaHumanFaceFittingSolver::GetAssetColor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolverEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanFaceFittingSolver.h, строка 18 · prototype

```
FLinearColor UAssetDefinition_MetaHumanFaceFittingSolver::GetAssetColor() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480031)

<a id="sym-480036"></a>

## UAssetDefinition_MetaHumanFaceFittingSolver::GetAssetClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolverEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanFaceFittingSolver.h, строка 19 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_MetaHumanFaceFittingSolver::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480032)

<a id="sym-480037"></a>

## UAssetDefinition_MetaHumanFaceFittingSolver::GetAssetCategories

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolverEditor/Private/AssetDefinitions/AssetDefinition_MetaHumanFaceFittingSolver.h, строка 20 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_MetaHumanFaceFittingSolver::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480033)

<a id="sym-480038"></a>

## FMetaHumanFaceFittingSolverCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolverEditor/Private/Customizations/MetaHumanFaceFittingSolverCustomizations.cpp, строка 16 · function

```
TSharedRef<IDetailCustomization> FMetaHumanFaceFittingSolverCustomization::MakeInstance()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FMetaHumanFaceFittingSolverCustomization>()
```

<a id="sym-480039"></a>

## FMetaHumanFaceFittingSolverCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolverEditor/Private/Customizations/MetaHumanFaceFittingSolverCustomizations.cpp, строка 21 · function

```
void FMetaHumanFaceFittingSolverCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

AST · строки 21–92

```
23 Объявляет — TSharedRef<IPropertyHandle> DeviceConfigProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanFaceFittingSolver, DeviceConfig));
24 Объявляет — IDetailPropertyRow* DeviceConfigRow = InDetailBuilder.EditDefaultProperty(DeviceConfigProperty);
25 Вызывает check(DeviceConfigRow)
27 Объявляет — TSharedPtr<FAssetThumbnailPool> ThumbnailPool = MakeShared<FAssetThumbnailPool>(16);
29 Объявляет — TSharedPtr<SWidget> NameWidget, ValueWidget;
30 Вызывает DeviceConfigRow->GetDefaultWidgets(NameWidget, ValueWidget)
32 Объявляет — TArray<TWeakObjectPtr<UObject>> ObjectsBeingCustomized;
33 Вызывает InDetailBuilder.GetObjectsBeingCustomized(ObjectsBeingCustomized)
35 Если (!ObjectsBeingCustomized.IsEmpty() && ObjectsBeingCustomized[0].IsValid())
37   Если (UMetaHumanFaceFittingSolver* MetaHumanFaceFittingSolver = Cast<UMetaHumanFaceFittingSolver>(ObjectsBeingCustomized[0]))
39     Операция — DeviceConfigRow->CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(0.0f) [ // The use of the SMetaHumanConfigCombo custom asset picker is hopefully a temporary measure. // Its currently needed since SObjectPropertyEntryBox will not list the MHA plugin content assets in UEFN. // The MHA plugin content assets should really be exposed in UEFN, but this will involve enabling the // MetaHuman plugin for FortniteGame which is not a step we have time to investigate right now. // SMetaHumanConfigCombo works around this problem but is not as user-friendly as a SObjectPropertyEntryBox. SNew(SMetaHumanConfigCombo, EMetaHumanConfigType::Fitting, MetaHumanFaceFittingSolver, DeviceConfigProperty) ]
58 Объявляет — TSharedRef<IPropertyHandle> PredictiveSolverProperty = InDetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMetaHumanFaceFittingSolver, PredictiveSolver));
59 Объявляет — IDetailPropertyRow* PredictiveSolverRow = InDetailBuilder.EditDefaultProperty(PredictiveSolverProperty);
60 Вызывает check(PredictiveSolverRow)
62 Вызывает PredictiveSolverRow->GetDefaultWidgets(NameWidget, ValueWidget)
64 Операция — PredictiveSolverRow->CustomWidget() .NameContent() [ NameWidget.ToSharedRef() ] .ValueContent() .MinDesiredWidth(250.0f) .MaxDesiredWidth(0.0f) [ SNew(SObjectPropertyEntryBox) .PropertyHandle(PredictiveSolverProperty) .DisplayThumbnail(true) .ThumbnailPool(ThumbnailPool) .AllowCreate(false) .AllowClear(false) .AllowedClass(UMetaHumanConfig::StaticClass()) .OnShouldFilterAsset_Lambda([](const FAssetData& InAssetData) { const FAssetDataTagMapSharedView::FFindTagResult Tag = InAssetData.TagsAndValues.FindTag(GET_MEMBER_NAME_CHECKED(UMetaHumanConfig, Type)); if (Tag.IsSet()) { return Tag.GetValue() != StaticEnum<EMetaHumanConfigType>()->GetNameStringByValue(static_cast<int64>(EMetaHumanConfigType::PredictiveSolver)); } return true; }) ]
```

<a id="sym-480040"></a>

## FMetaHumanFaceFittingSolverCustomization::CustomizeDetails::__anond81fb6250102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolverEditor/Private/Customizations/MetaHumanFaceFittingSolverCustomizations.cpp, строка 81 · function

```
FMetaHumanFaceFittingSolverCustomization::CustomizeDetails::__anond81fb6250102(const FAssetData& InAssetData)
```

Лямбда AST · строки 81–90

```
80 Захват лямбды — []
82 Объявляет — const FAssetDataTagMapSharedView::FFindTagResult Tag = InAssetData.TagsAndValues.FindTag(GET_MEMBER_NAME_CHECKED(UMetaHumanConfig, Type));
84 Если (Tag.IsSet())
86   Возвращает Tag.GetValue() != StaticEnum<EMetaHumanConfigType>()->GetNameStringByValue(static_cast<int64>(EMetaHumanConfigType::PredictiveSolver))
89 Возвращает true
```

<a id="sym-480041"></a>

## FMetaHumanFaceFittingSolverCustomization::MakeInstance

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolverEditor/Private/Customizations/MetaHumanFaceFittingSolverCustomizations.h, строка 12 · prototype

```
TSharedRef<IDetailCustomization> FMetaHumanFaceFittingSolverCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0481.md#sym-480038)

<a id="sym-480042"></a>

## FMetaHumanFaceFittingSolverCustomization::CustomizeDetails

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolverEditor/Private/Customizations/MetaHumanFaceFittingSolverCustomizations.h, строка 15 · prototype

```
void FMetaHumanFaceFittingSolverCustomization::CustomizeDetails(IDetailLayoutBuilder & InDetailBuilder)
```

[Разбор связанной реализации](symbols-0481.md#sym-480039)

Комментарий исходника

```
~Begin IDetailCustomization interface
```

<a id="sym-480043"></a>

## FMetaHumanFaceFittingSolverEditorModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolverEditor/Private/MetaHumanFaceFittingSolverEditorModule.cpp, строка 14 · prototype

```
void FMetaHumanFaceFittingSolverEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0481.md#sym-480045)

Комментарий исходника

```
~ IModuleInterface interface
```

<a id="sym-480044"></a>

## FMetaHumanFaceFittingSolverEditorModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolverEditor/Private/MetaHumanFaceFittingSolverEditorModule.cpp, строка 15 · prototype

```
void FMetaHumanFaceFittingSolverEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0481.md#sym-480046)

<a id="sym-480045"></a>

## FMetaHumanFaceFittingSolverEditorModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolverEditor/Private/MetaHumanFaceFittingSolverEditorModule.cpp, строка 22 · function

```
void FMetaHumanFaceFittingSolverEditorModule::StartupModule()
```

AST · строки 22–27

```
24 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
25 Записывает в ClassToUnregisterOnShutdown значение UMetaHumanFaceFittingSolver::StaticClass()->GetFName()
26 Вызывает PropertyEditorModule.RegisterCustomClassLayout(ClassToUnregisterOnShutdown, FOnGetDetailCustomizationInstance::CreateStatic(&FMetaHumanFaceFittingSolverCustomization::MakeInstance))
```

<a id="sym-480046"></a>

## FMetaHumanFaceFittingSolverEditorModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolverEditor/Private/MetaHumanFaceFittingSolverEditorModule.cpp, строка 29 · function

```
void FMetaHumanFaceFittingSolverEditorModule::ShutdownModule()
```

AST · строки 29–37

```
31 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
33   Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
35   Вызывает PropertyEditorModule.UnregisterCustomClassLayout(ClassToUnregisterOnShutdown)
```

<a id="sym-480047"></a>

## UMetaHumanFaceFittingSolverFactoryNew::UMetaHumanFaceFittingSolverFactoryNew

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolverEditor/Private/MetaHumanFaceFittingSolverFactoryNew.cpp, строка 13 · function

```
UMetaHumanFaceFittingSolverFactoryNew::UMetaHumanFaceFittingSolverFactoryNew()
```

AST · строки 13–18

```
15 Записывает в bCreateNew значение true
16 Записывает в bEditAfterNew значение true
17 Записывает в SupportedClass значение UMetaHumanFaceFittingSolver::StaticClass()
```

<a id="sym-480048"></a>

## UMetaHumanFaceFittingSolverFactoryNew::FactoryCreateNew

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolverEditor/Private/MetaHumanFaceFittingSolverFactoryNew.cpp, строка 20 · function

```
UObject * UMetaHumanFaceFittingSolverFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * InContext,FFeedbackContext * InWarn)
```

AST · строки 20–23

```
22 Возвращает NewObject<UMetaHumanFaceFittingSolver>(InParent, InClass, InName, InFlags)
```

<a id="sym-480049"></a>

## UMetaHumanFaceFittingSolverFactoryNew::GetToolTip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolverEditor/Private/MetaHumanFaceFittingSolverFactoryNew.cpp, строка 25 · function

```
FText UMetaHumanFaceFittingSolverFactoryNew::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "MetaHumanFaceFittingSolverFactory_ToolTip", "MetaHuman Face Fitting Solver\n" "\nHolds configuration info used by the solver.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–30

```
27 Возвращает LOCTEXT("MetaHumanFaceFittingSolverFactory_ToolTip", "MetaHuman Face Fitting Solver\n" "\nHolds configuration info used by the solver.")
```

<a id="sym-480050"></a>

## UMetaHumanFaceFittingSolverFactoryNew::UMetaHumanFaceFittingSolverFactoryNew

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolverEditor/Private/MetaHumanFaceFittingSolverFactoryNew.h, строка 21 · prototype

```
UMetaHumanFaceFittingSolverFactoryNew::UMetaHumanFaceFittingSolverFactoryNew()
```

[Разбор связанной реализации](symbols-0481.md#sym-480047)

<a id="sym-480051"></a>

## UMetaHumanFaceFittingSolverFactoryNew::FactoryCreateNew

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolverEditor/Private/MetaHumanFaceFittingSolverFactoryNew.h, строка 24 · prototype

```
UObject * UMetaHumanFaceFittingSolverFactoryNew::FactoryCreateNew(UClass * InClass,UObject * InParent,FName InName,EObjectFlags InFlags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0481.md#sym-480048)

Комментарий исходника

```
~Begin UFactory interface
```

<a id="sym-480052"></a>

## UMetaHumanFaceFittingSolverFactoryNew::GetToolTip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFaceFittingSolverEditor/Private/MetaHumanFaceFittingSolverFactoryNew.h, строка 25 · prototype

```
FText UMetaHumanFaceFittingSolverFactoryNew::GetToolTip() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480049)

<a id="sym-480053"></a>

## FCaptureManager::Get

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManager.cpp, строка 39 · function

```
FCaptureManager * FCaptureManager::Get()
```

AST · строки 39–42

```
41 Возвращает Instance
```

<a id="sym-480054"></a>

## FCaptureManager::Initialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManager.cpp, строка 44 · function

```
void FCaptureManager::Initialize()
```

AST · строки 44–50

```
46 Если (!Instance)
48   Записывает в Instance значение new FCaptureManager()
```

<a id="sym-480055"></a>

## FCaptureManager::Terminate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManager.cpp, строка 52 · function

```
void FCaptureManager::Terminate()
```

AST · строки 52–58

```
54 Если (Instance)
56   Операция — delete Instance
```

<a id="sym-480056"></a>

## FCaptureManager::Show

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManager.cpp, строка 60 · function

```
void FCaptureManager::Show()
```

AST · строки 60–63

```
62 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(TabName)
```

<a id="sym-480057"></a>

## FCaptureManager::ShowMonitoringTab

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManager.cpp, строка 65 · function

```
TWeakPtr<SDockTab> FCaptureManager::ShowMonitoringTab(UMetaHumanCaptureSource * const CaptureSource)
```

AST · строки 65–72

```
67 Если (CaptureManagerWidget.IsValid())
69   Возвращает CaptureManagerWidget->ShowMonitoringTab(CaptureSource)
71 Возвращает nullptr
```

<a id="sym-480058"></a>

## FCaptureManager::FCaptureManager

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManager.cpp, строка 74 · function

```
FCaptureManager::FCaptureManager()
```

AST · строки 74–83

```
76 Записывает в Commands значение MakeShared<FCaptureManagerCommands>()
77 Вызывает Commands->RegisterCommands()
78 Вызывает RegisterTabSpawner()
82 Записывает в OnMapOpenedDelegateHandle значение FEditorDelegates::OnMapOpened.AddRaw(this, &FCaptureManager::OnMapOpened)
```

<a id="sym-480059"></a>

## FCaptureManager::~FCaptureManager

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManager.cpp, строка 85 · function

```
FCaptureManager::~FCaptureManager()
```

AST · строки 85–91

```
87 Вызывает Commands->Unregister()
88 Вызывает UnregisterTabSpawner()
90 Вызывает FEditorDelegates::OnMapOpened.Remove(OnMapOpenedDelegateHandle)
```

<a id="sym-480060"></a>

## FCaptureManager::RegisterTabSpawner

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManager.cpp, строка 93 · function

```
void FCaptureManager::RegisterTabSpawner()
```

AST · строки 93–117

```
95 Объявляет — auto SpawnMainTab = [this](const FSpawnTabArgs& Args) -> TSharedRef<SDockTab> { const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("MainTabTitle", "Capture Manager")) .TabRole(ETabRole::MajorTab) .OnCanCloseTab_Raw(this, &FCaptureManager::OnCanCloseCaptureTab) .OnTabClosed_Raw(this, &FCaptureManager::OnCaptureManagerTabClosed); DockTab->SetContent( SAssignNew(CaptureManagerWidget, SCaptureManagerWidget, Args.GetOwnerWindow(), DockTab) .CaptureManagerCommands(Commands) ); return DockTab; };
112 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(TabName, FOnSpawnTab::CreateLambda(MoveTemp(SpawnMainTab))) .SetDisplayName(LOCTEXT("MainTabTitle", "Capture Manager")) .SetTooltipText(LOCTEXT("CaptureManagerToolTip", "Control capture sources and ingest footage")) .SetIcon(FSlateIcon(FMetaHumanFootageRetrievalWindowStyle::Get().GetStyleSetName(), TEXT("CaptureManager.Tabs.CaptureManager"))) .SetGroup(WorkspaceMenu::GetMenuStructure().GetToolsCategory())
```

<a id="sym-480061"></a>

## FCaptureManager::RegisterTabSpawner::__anonb043da970102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManager.cpp, строка 96 · function

```
TSharedRef<SDockTab> FCaptureManager::RegisterTabSpawner::__anonb043da970102(const FSpawnTabArgs& Args)
```

Лямбда AST · строки 96–110

```
95 Захват лямбды — [this]
97 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("MainTabTitle", "Capture Manager")) .TabRole(ETabRole::MajorTab) .OnCanCloseTab_Raw(this, &FCaptureManager::OnCanCloseCaptureTab) .OnTabClosed_Raw(this, &FCaptureManager::OnCaptureManagerTabClosed);
104 Вызывает DockTab->SetContent( SAssignNew(CaptureManagerWidget, SCaptureManagerWidget, Args.GetOwnerWindow(), DockTab) .CaptureManagerCommands(Commands) )
109 Возвращает DockTab
```

<a id="sym-480062"></a>

## FCaptureManager::OnCaptureManagerTabClosed

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManager.cpp, строка 119 · function

```
void FCaptureManager::OnCaptureManagerTabClosed(TSharedRef<SDockTab> ClosedTab)
```

AST · строки 119–125

```
121 Если (CaptureManagerWidget.IsValid())
123   Вызывает CaptureManagerWidget->OnClose()
```

<a id="sym-480063"></a>

## FCaptureManager::OnCanCloseCaptureTab

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManager.cpp, строка 127 · function

```
bool FCaptureManager::OnCanCloseCaptureTab()
```

AST · строки 127–135

```
129 Если (CaptureManagerWidget.IsValid())
131   Возвращает CaptureManagerWidget->CanClose()
134 Возвращает true
```

<a id="sym-480064"></a>

## FCaptureManager::UnregisterTabSpawner

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManager.cpp, строка 137 · function

```
void FCaptureManager::UnregisterTabSpawner()
```

AST · строки 137–140

```
139 Вызывает FGlobalTabmanager::Get()->UnregisterTabSpawner(TabName)
```

<a id="sym-480065"></a>

## FCaptureManager::OnMapOpened

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManager.cpp, строка 142 · function

```
void FCaptureManager::OnMapOpened(const FString & FileName,bool bAsTemplate)
```

AST · строки 142–148

```
144 Если (CaptureManagerWidget)
146   Вызывает CaptureManagerWidget->UpdateDefaultAssetCreationLocation()
```

<a id="sym-480066"></a>

## FCaptureManagerCommands::FCaptureManagerCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerCommands.cpp, строка 8 · function

```
FCaptureManagerCommands::FCaptureManagerCommands()
```

AST · строки 8–15

```
9 Инициализирует — : TCommands<FCaptureManagerCommands>(TEXT("CaptureManager"), LOCTEXT("CaptureManagerCommandsContext", "CaptureManager Toolkit Context"), NAME_None, PRAGMA_DISABLE_DEPRECATION_WARNINGS FMetaHumanFootageRetrievalWindowStyle::Get().GetStyleSetName())
15 Пустое тело функции.
```

<a id="sym-480067"></a>

## FCaptureManagerCommands::RegisterCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerCommands.cpp, строка 17 · function

```
void FCaptureManagerCommands::RegisterCommands()
```

AST · строки 17–25

```
19 Вызывает UI_COMMAND(Save, "Save", "Save imported assets for the currently selected source", EUserInterfaceActionType::Button, FInputChord{})
20 Вызывает UI_COMMAND(SaveAll, "Save All", "Save all imported assets", EUserInterfaceActionType::Button, FInputChord{})
22 Вызывает UI_COMMAND(Refresh, "Refresh", "Refresh Take View for this Capture Source", EUserInterfaceActionType::Button, FInputChord{})
24 Вызывает UI_COMMAND(StartStopCapture, "Start/Stop Capture", "Start/stop capturing on a remote device", EUserInterfaceActionType::ToggleButton, FInputChord{})
```

<a id="sym-480068"></a>

## DEFINE_LOG_CATEGORY

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogCaptureManager)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-480069"></a>

## UnregisterToolMenus

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 87 · function

```
void UnregisterToolMenus()
```

AST · строки 87–91

```
89 Вызывает UToolMenus::Get()->RemoveMenu(QuickSettingsMenuName)
90 Вызывает UToolMenus::Get()->RemoveMenu(MainMenuName)
```

<a id="sym-480070"></a>

## SCaptureManagerWidget::SCaptureManagerWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 93 · function

```
SCaptureManagerWidget::SCaptureManagerWidget()
```

AST · строки 93–97

```
94 Инициализирует — : ToolkitUICommandList(new FUICommandList())
96 Вызывает UpdateDefaultAssetCreationLocation()
```

<a id="sym-480071"></a>

## SCaptureManagerWidget::~SCaptureManagerWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 99 · function

```
SCaptureManagerWidget::~SCaptureManagerWidget()
```

AST · строки 99–103

```
101 Вызывает RemoveDynamicToolbarSection()
102 Вызывает UnregisterToolMenus()
```

<a id="sym-480072"></a>

## SCaptureManagerWidget::RegisterCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 105 · function

```
void SCaptureManagerWidget::RegisterCommands()
```

AST с фрагментами · строки 105–121

```
107 Записывает в StartCapture значение MakeUnique<FAutoConsoleCommand>(TEXT("CaptureManager.StartCapture"), TEXT("Start the capture on the currently selected source if it is supported.\n") TEXT("Usage: CaptureManager.StartCapture SlateName TakeNumber [Actor] [Scenario]\n") TEXT("Arguments:\n") TEXT(" * SlateName (String)\n") TEXT(" * TakeNumber (Number)\n") TEXT(" * Actor (String)\n") TEXT(" * Scenario (String)"), FConsoleCommandWithArgsDelegate::CreateRaw(this, &SCaptureManagerWidget::StartCaptureConsoleHandler))
117 Записывает в StopCapture значение MakeUnique<FAutoConsoleCommand>(TEXT("CaptureManager.StopCapture"), TEXT("Stop the capture on the currently selected source if it is supported.\n") TEXT("Usage: CaptureManager.StopCapture"), FConsoleCommandDelegate::CreateRaw(this, &SCaptureManagerWidget::StopCaptureConsoleHandler))
```

<a id="sym-480073"></a>

## SCaptureManagerWidget::Initialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 123 · function

```
void SCaptureManagerWidget::Initialize()
```

AST · строки 123–138

```
125 Если (bIsInitialized)
127   Завершает вызов без значения
130 Объявляет — TArray<TSharedPtr<FFootageCaptureSource>> CaptureSources = CaptureSourcesWidget->GetCaptureSources();
132 Вызывает FootageIngestWidget->OnCaptureSourcesChanged(CaptureSources)
133 Вызывает FootageIngestWidget->SetAutosaveAfterImport(bAutosaveAfterImport)
135 Вызывает CaptureSourcesWidget->StartCaptureSources()
137 Записывает в bIsInitialized значение true
```

<a id="sym-480074"></a>

## SCaptureManagerWidget::UpdateDefaultAssetCreationLocation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 140 · function

```
void SCaptureManagerWidget::UpdateDefaultAssetCreationLocation()
```

AST · строки 140–151

```
142 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
144 Записывает в DefaultAssetCreationPath значение ContentBrowserModule.Get().GetInitialPathToSaveAsset(FContentBrowserItemPath(SourceCreationPath, EContentBrowserPathType::Internal)).GetInternalPathString()
145 Записывает в SourceCreationPath значение DefaultAssetCreationPath
147 Если (FootageIngestWidget)
149   Вызывает FootageIngestWidget->SetDefaultAssetCreationPath(DefaultAssetCreationPath)
```

<a id="sym-480075"></a>

## SCaptureManagerWidget::ShowCMToolbar

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 153 · function

```
void SCaptureManagerWidget::ShowCMToolbar(IConsoleVariable * InVar)
```

AST · строки 153–156

```
155 Вызывает Toolbar->GetParentWidget()->Invalidate(EInvalidateWidgetReason::Visibility)
```

<a id="sym-480076"></a>

## SCaptureManagerWidget::Construct

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 158 · function

```
void SCaptureManagerWidget::Construct(const FArguments & InArgs,const TSharedPtr<SWindow> & OwningWindow,const TSharedRef<SDockTab> & OwningTab)
```

AST с фрагментами · строки 158–303

```
161 Записывает в Commands значение InArgs._CaptureManagerCommands
163 Вызывает CVarShowCMToolbar.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateSP(this, &SCaptureManagerWidget::ShowCMToolbar))
165 Записывает в TabManager значение FGlobalTabmanager::Get()->NewTabManager(OwningTab)
167 Объявляет — const auto& PersistLayout = [](const TSharedRef<FTabManager::FLayout>& LayoutToSave) { FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, LayoutToSave); };
171 Вызывает TabManager->SetOnPersistLayout(FTabManager::FOnPersistLayout::CreateLambda(PersistLayout))
173 Объявляет — FTabSpawnerEntry& CaptureSourcesTabSpawnerEntry = RegisterCaptureSourcesTabSpawner();
174 Объявляет — FTabSpawnerEntry& FootageIngestTabSpawnerEntry = RegisterFootageIngestTabSpawner();
176 Объявляет — const TSharedRef<FWorkspaceItem> TargetSetsWorkspaceMenuCategory = TabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("CaptureManagerWorkspaceMenuCategory", "Capture Manager"));
177 Вызывает TargetSetsWorkspaceMenuCategory->AddItem(CaptureSourcesTabSpawnerEntry.AsShared())
178 Вызывает TargetSetsWorkspaceMenuCategory->AddItem(FootageIngestTabSpawnerEntry.AsShared())
180 Объявляет — TSharedRef<FTabManager::FLayout> Layout = FTabManager::NewLayout("CaptureManager_v2") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.2f) //horizontal splitter position for the Capture Sources tab ->SetHideTabWell(false) ->AddTab(CaptureSourcesTabName, ETabState::OpenedTab) ) ->Split ( FTabManager::NewSplitter() ->SetSizeCoefficient(0.8f) //horizontal splitter position for the right side (Footage Ingest tab) ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewStack() #ifdef SHOW_MONITORING_TABS ->SetSizeCoefficient(0.7f) #else ->SetSizeCoefficient(1.0f) #endif //SHOW_MONITORING_TABS ->SetHideTabWell(false) ->AddTab(FootageIngestTabName, ETabState::OpenedTab) #ifdef SHOW_VIEWPORT_TABS //the additional tabs are for future reference //we put viewport tabs in the main area as they need a lot of space //the user can undock them ->AddTab(Viewport1TabName, ETabState::OpenedTab) ->AddTab(Viewport2TabName, ETabState::OpenedTab) #endif //SHOW_VIEWPORT_TABS ) #ifdef SHOW_MONITORING_TABS ->Split ( //the following tabs are for future reference //we group monitoring tabs under the main area as the user //will want to monitor disk space during the ingest too FTabManager::NewSplitter() ->SetSizeCoefficient(0.3f) ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) //horizontal splitter position ->SetHideTabWell(false) ->AddTab(Monitor1TabName, ETabState::OpenedTab) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) //horizontal splitter position ->SetHideTabWell(false) ->AddTab(Monitor2TabName, ETabState::OpenedTab) ) ) #endif //SHOW_MONITORING_TABS ) );
245 Записывает в Layout значение FLayoutSaveRestore::LoadFromConfig(GEditorLayoutIni, Layout)
247 Объявляет — FToolMenuContext ToolMenuContext;
248 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>("MainFrame");
250 Вызывает TabManager->SetAllowWindowMenuBar(true)
252 Вызывает GenerateToolbar()
254 Вызывает GenerateMessageWidget()
256 Объявляет — FText CaptureManagerWarningText = LOCTEXT("CaptureManagerMoved", "Capture Manager has moved to Live Link Hub and will be removed from Unreal Editor in 5.9");
258 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 8.0f) [ Toolbar.ToSharedRef() ] + SVerticalBox::Slot() .FillHeight(1.0f) [ TabManager->RestoreFrom(Layout, OwningWindow).ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 8.0f, 0.0f, 4.0f)) [ MessageWidget.ToSharedRef() ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 8.0f, 0.0f, 4.0f)) [ SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(CaptureManagerWarningText) [ SNew(SButton) .OnClicked(this, &SCaptureManagerWidget::OpenLiveLinkHub) .TextStyle(FAppStyle::Get(), "DialogButtonText") .Text(LOCTEXT("GoToLiveLinkHubButton", "Go To Live Link Hub")) .ToolTipText(LOCTEXT("GoToLiveLinkHub_Tooltip", "Open Live Link Hub or go to download page")) ] ] ]
295 Ветка препроцессора — #if !defined(HIDE_MAIN_MENU)
296   Вызывает UToolMenus::Get()->RegisterMenu(MainMenuName, "MainFrame.NomadMainMenu")
298   Вызывает MainFrameModule.MakeMainMenu(TabManager, MainMenuName, ToolMenuContext)
301 Вызывает RegisterCommands()
302 Вызывает BindCommands()
```

<a id="sym-480077"></a>

## SCaptureManagerWidget::Construct::__anona27a063b0202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 168 · function

```
SCaptureManagerWidget::Construct::__anona27a063b0202(const TSharedRef<FTabManager::FLayout>& LayoutToSave)
```

Лямбда AST · строки 168–170

```
167 Захват лямбды — []
169 Вызывает FLayoutSaveRestore::SaveToConfig(GEditorLayoutIni, LayoutToSave)
```

<a id="sym-480078"></a>

## SCaptureManagerWidget::GenerateTakeSlateWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 305 · function

```
TSharedRef<SWidget> SCaptureManagerWidget::GenerateTakeSlateWidget()
```

AST · строки 305–416

```
307 Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(TSharedPtr<const FUICommandList>(), FMultiBoxCustomization::None);
308 Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), "AssetEditorToolbar")
311 Объявляет — TSharedRef<SVerticalBox> VerticalBox = SNew(SVerticalBox);
313 Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
314 Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(10.0f, 5.0f, 0.0f, 5.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FMetaHumanFootageRetrievalWindowStyle::Get().GetBrush("CaptureManager.Toolbar.CaptureSlate")) ]
324 Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(10.0f, 5.0f, 0.0f, 5.0f) [ SNew(STextBlock) .Text(LOCTEXT("CaptureTakeTitleLabel", "Slate")) ]
333 Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoWidth() .Padding(5.0f, 5.0f, 0.0f, 5.0f) [ SNew(SBox) .WidthOverride(160.0f) [ SAssignNew(SlateNameTextBox, SEditableTextBox) .OnVerifyTextChanged(this, &SCaptureManagerWidget::VerifySlateName) .OnTextCommitted(this, &SCaptureManagerWidget::HandleSlateNameTextCommited) .IsEnabled(this, &SCaptureManagerWidget::IsCaptureSourceSelected) .Text(this, &SCaptureManagerWidget::GetSlateName) .ToolTipText(LOCTEXT("CaptureSlateNameTextBoxTooltip", "Enter Slate Name here")) ] ]
350 Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(10.0f, 5.0f, 0.0f, 5.0f) [ SNew(STextBlock) .Text(LOCTEXT("CaptureTakeNumberLabel", "Take No.")) ]
359 Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .AutoWidth() .Padding(5.0f, 5.0f, 0.0f, 5.0f) [ SNew(SBox) .WidthOverride(50.0f) [ SAssignNew(TakeNumberTextBox, SEditableTextBox) .Font(FAppStyle::Get().GetFontStyle(TEXT("MenuItem.Font"))) .OnVerifyTextChanged(this, &SCaptureManagerWidget::VerifyTakeNumber) .OnTextCommitted(this, &SCaptureManagerWidget::HandleTakeNumberCommited) .IsEnabled(this, &SCaptureManagerWidget::IsCaptureSourceSelected) .Text(this, &SCaptureManagerWidget::GetTakeNumber) .ToolTipText(LOCTEXT("CaptureManagerTakeNumber", "Enter Take Number here\nAutomatically increased on each Stop Capture,\nand reset to 1 on entering a new Slate Name")) ] ]
378 Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(1.0f) .Padding(5.0f, 5.0f, 0.0f, 5.0f) [ SNew(SBox) .HAlign(EHorizontalAlignment::HAlign_Fill) ]
388 Ветка препроцессора — #ifdef SHOW_NOTE
389   Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(10.0f, 5.0f, 0.0f, 5.0f) [ SNew(STextBlock) .Text(LOCTEXT("CaptureTakeNoteLabel", "Note")) ]
398   Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .FillWidth(10.0f) .Padding(5.0f, 5.0f, 10.0f, 5.0f) [ SNew(SEditableTextBox) .Text(TAttribute<FText>()) ]
409 Операция — VerticalBox->AddSlot() .VAlign(VAlign_Center) [ HorizontalBox ]
415 Возвращает HorizontalBox
```

<a id="sym-480079"></a>

## SCaptureManagerWidget::BindCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 418 · function

```
void SCaptureManagerWidget::BindCommands()
```

AST · строки 418–437

```
420 Ветка препроцессора — #ifdef SHOW_SAVE_BUTTON
421   Вызывает ToolkitUICommandList->MapAction(Commands->Save, FExecuteAction::CreateSP(this, &SCaptureManagerWidget::HandleSave), FCanExecuteAction::CreateSP(this, &SCaptureManagerWidget::CanSave))
426 Вызывает ToolkitUICommandList->MapAction(Commands->SaveAll, FExecuteAction::CreateSP(this, &SCaptureManagerWidget::HandleSaveAll), FCanExecuteAction::CreateSP(this, &SCaptureManagerWidget::CanSaveAll))
430 Вызывает ToolkitUICommandList->MapAction(Commands->Refresh, FExecuteAction::CreateSP(this, &SCaptureManagerWidget::HandleRefresh), FCanExecuteAction::CreateSP(this, &SCaptureManagerWidget::CanRefresh))
434 Вызывает ToolkitUICommandList->MapAction(Commands->StartStopCapture, FExecuteAction::CreateSP(this, &SCaptureManagerWidget::HandleStartStopCaptureToggle), FCanExecuteAction::CreateSP(this, &SCaptureManagerWidget::CanStartStopCapture))
```

<a id="sym-480080"></a>

## SCaptureManagerWidget::PopulateAddCaptureSourceComboBox

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 439 · function

```
TSharedRef<SWidget> SCaptureManagerWidget::PopulateAddCaptureSourceComboBox()
```

AST · строки 439–470

```
441 Объявляет — FName ToolBarName = "CaptureManager.CommonActions";
442 Объявляет — UToolMenu* Menu = UToolMenus::Get()->FindMenu(ToolBarName);
444 Объявляет — UCaptureManagerEditorContext* Context = Menu->FindContext<UCaptureManagerEditorContext>();
446 Объявляет — TSharedPtr<SCaptureManagerWidget> Widget = Context->CaptureManagerWidget.Pin();
447 Объявляет — UEnum* EnumPtr = FindFirstObjectSafe<UEnum>(TEXT("EMetaHumanCaptureSourceType"));
449 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
451 Вызывает MenuBuilder.BeginSection(FName(TEXT("Capture Sources")), FText::FromString(TEXT("Available Types")))
453 Цикл — for (int32 Option = 0; Option < EnumPtr->NumEnums() - 1; ++Option) // -1 is for omitting the last entry (end entry)
455   Объявляет — int64 Type = EnumPtr->GetValueByIndex(Option);
456   Если (static_cast<EMetaHumanCaptureSourceType>(Type) != EMetaHumanCaptureSourceType::Undefined)
458     Объявляет — FText CurString = EnumPtr->GetDisplayNameTextByIndex(Option);
460     Объявляет — FUIAction ItemAction(FExecuteAction::CreateSP(Widget.ToSharedRef(), &SCaptureManagerWidget::CreateSelectedCaptureSourceType, Type));
462     Объявляет — TAttribute<FText> Tooltip = TAttribute<FText>::CreateSP(Widget.Get(), &SCaptureManagerWidget::GetCreationTooltip, CurString);
463     Вызывает MenuBuilder.AddMenuEntry(CurString, MoveTemp(Tooltip), FSlateIcon(), MoveTemp(ItemAction))
467 Вызывает MenuBuilder.EndSection()
469 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-480081"></a>

## SCaptureManagerWidget::CreateSelectedCaptureSourceType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 472 · function

```
void SCaptureManagerWidget::CreateSelectedCaptureSourceType(int64 InType)
```

AST · строки 472–501

```
474 Объявляет — EMetaHumanCaptureSourceType Type = static_cast<EMetaHumanCaptureSourceType>(InType);
476 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>(TEXT("AssetTools")).Get();
477 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
479 Объявляет — UClass* Class = UMetaHumanCaptureSource::StaticClass();
481 Объявляет — TArray<FAssetData> AssetsData;
482 Вызывает AssetRegistry.GetAssetsByPath(*SourceCreationPath, AssetsData)
484 Объявляет — FString AssetName;
485 Если (AssetsData.Num() == 0)
487   Записывает в AssetName значение FString::Format(TEXT("New{0}"), { Class->GetName() })
489 Иначе
491   Записывает в AssetName значение FString::Format(TEXT("New{0}{1}"), { Class->GetName(), AssetsData.Num() })
494 Объявляет — UMetaHumanCaptureSource* CaptureSourceAsset = Cast<UMetaHumanCaptureSource>(AssetTools.CreateAsset(AssetName, SourceCreationPath, Class, nullptr));
495 Если (CaptureSourceAsset)
497   Записывает в CaptureSourceAsset->CaptureSourceType значение Type
499   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(CaptureSourceAsset)
```

<a id="sym-480082"></a>

## SCaptureManagerWidget::GetCreationTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 503 · function

```
FText SCaptureManagerWidget::GetCreationTooltip(FText InTypeName) const
```

AST · строки 503–506

```
505 Возвращает FText::Format(LOCTEXT("CaptureManagerWidget.CreationTooltip", "Capture Source of type {0} will be created in {1}"), InTypeName, FText::FromString(SourceCreationPath))
```

<a id="sym-480083"></a>

## SCaptureManagerWidget::CanSave

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 508 · function

```
bool SCaptureManagerWidget::CanSave()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 508–511

```
510 Возвращает true
```

<a id="sym-480084"></a>

## SCaptureManagerWidget::CanSaveAll

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 513 · function

```
bool SCaptureManagerWidget::CanSaveAll()
```

Возвращает результат применения оператора ! к bAutosaveAfterImport.

AST · строки 513–516

```
515 Возвращает !bAutosaveAfterImport
```

<a id="sym-480085"></a>

## SCaptureManagerWidget::CanRefresh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 518 · function

```
bool SCaptureManagerWidget::CanRefresh()
```

Возвращает результат IsCaptureSourceSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 518–521

```
520 Возвращает IsCaptureSourceSelected()
```

<a id="sym-480086"></a>

## SCaptureManagerWidget::CanStartStopCapture

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 523 · function

```
bool SCaptureManagerWidget::CanStartStopCapture() const
```

AST · строки 523–532

```
525 Объявляет — FFootageCaptureSource* CurrentSource = CaptureSourcesWidget.IsValid() ? CaptureSourcesWidget->GetCurrentCaptureSource() : nullptr;
529 Возвращает CurrentSource != nullptr && CurrentSource->GetIngester().GetCaptureSourceType() == EMetaHumanCaptureSourceType::LiveLinkFaceConnection && CurrentSource->Status == EFootageCaptureSourceStatus::Online
```

<a id="sym-480087"></a>

## SCaptureManagerWidget::IsCaptureSourceSelected

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 534 · function

```
bool SCaptureManagerWidget::IsCaptureSourceSelected() const
```

AST · строки 534–537

```
536 Возвращает CaptureSourcesWidget != nullptr && CaptureSourcesWidget->GetCurrentCaptureSource() != nullptr
```

<a id="sym-480088"></a>

## SCaptureManagerWidget::HandleSave

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 539 · function

```
void SCaptureManagerWidget::HandleSave()
```

AST · строки 539–541

```
540 Пустое тело функции.
```

<a id="sym-480089"></a>

## SCaptureManagerWidget::HandleSaveAll

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 543 · function

```
void SCaptureManagerWidget::HandleSaveAll()
```

Передаёт управление FootageIngestWidget->SaveImportedAssets без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 543–546

```
545 Вызывает FootageIngestWidget->SaveImportedAssets()
```

<a id="sym-480090"></a>

## SCaptureManagerWidget::HandleRefresh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 548 · function

```
void SCaptureManagerWidget::HandleRefresh()
```

Передаёт управление CaptureSourcesWidget->RefreshCurrentCaptureSource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 548–551

```
550 Вызывает CaptureSourcesWidget->RefreshCurrentCaptureSource()
```

<a id="sym-480091"></a>

## SCaptureManagerWidget::HandleStartStopCaptureToggle

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 553 · function

```
void SCaptureManagerWidget::HandleStartStopCaptureToggle()
```

AST · строки 553–608

```
555 Объявляет — FFootageCaptureSource* CurrentCaptureSource = CaptureSourcesWidget->GetCurrentCaptureSource();
556 Если (!CurrentCaptureSource)
558   Вызывает UE_LOGF(LogCaptureManager, Error, "Failed to start/stop capture: current capture source is invalid")
559   Завершает вызов без значения
562 Если (!CurrentCaptureSource->bIsRecording)
564   Объявляет — FText ErrorText;
566   Объявляет — bool IsSlateNameValid = VerifySlateName(FText::FromString(CurrentCaptureSource->SlateName), ErrorText);
567   Вызывает SlateNameTextBox->SetError(ErrorText)
569   Если (!IsSlateNameValid)
571     Завершает вызов без значения
574   Вызывает TakeNumberTextBox->SetError(TEXT(""))
577   Объявляет — TOptional<FString> Subject = TOptional<FString>();
578   Объявляет — TOptional<FString> Scenario = TOptional<FString>();
579   Объявляет — TSharedPtr<FStartCaptureCommandArgs> Command = MakeShared<FStartCaptureCommandArgs>(CurrentCaptureSource->SlateName, CurrentCaptureSource->TakeNumber, MoveTemp(Subject), MoveTemp(Scenario));
584   Объявляет — bool Result = CurrentCaptureSource->GetIngester().ExecuteCommand(MoveTemp(Command));
585   Если (!Result)
587     Вызывает UE_LOGF(LogCaptureManager, Error, "Failed to start capture")
588     Завершает вызов без значения
590   Записывает в CurrentCaptureSource->bIsRecording значение true
592 Иначе
594   Объявляет — TSharedPtr<FStopCaptureCommandArgs> Command = MakeShared<FStopCaptureCommandArgs>();
596   Объявляет — bool Result = CurrentCaptureSource->GetIngester().ExecuteCommand(MoveTemp(Command));
597   Если (!Result)
599     Вызывает UE_LOGF(LogCaptureManager, Error, "Failed to stop capture")
600     Завершает вызов без значения
603   Записывает в CurrentCaptureSource->bIsRecording значение false
604   Операция — CurrentCaptureSource->TakeNumber++
607 Вызывает RegenerateMenusAndToolbars()
```

<a id="sym-480092"></a>

## SCaptureManagerWidget::PresentTargetPicker

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 610 · function

```
void SCaptureManagerWidget::PresentTargetPicker()
```

AST · строки 610–701

```
612 Объявляет — FString NewSourceCreationPath = SourceCreationPath;
613 Объявляет — bool bIsNewPathSet = false;
615 Объявляет — FPathPickerConfig PathPickerConfig;
617 Записывает в PathPickerConfig.OnPathSelected значение FOnPathSelected::CreateLambda([&NewSourceCreationPath](const FString& InPath) { NewSourceCreationPath = InPath; })
622 Записывает в PathPickerConfig.DefaultPath значение NewSourceCreationPath
623 Записывает в PathPickerConfig.bAddDefaultPath значение false
624 Записывает в PathPickerConfig.bAllowContextMenu значение true
625 Записывает в PathPickerConfig.bAllowClassesFolder значение false
626 Записывает в PathPickerConfig.bOnPathSelectedPassesVirtualPaths значение false
627 Записывает в PathPickerConfig.bAllowReadOnlyFolders значение false
628 Записывает в PathPickerConfig.bFocusSearchBoxWhenOpened значение true
630 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
632 Объявляет — TSharedPtr<SWindow> Window = SNew(SWindow) .Title(LOCTEXT("CaptureManager.SelectCreationPath", "Select Source Creation Path")) .ClientSize(FVector2D(500.0, 300.0));
636 Вызывает Window->SetContent( SNew(SBox) .Padding(4) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) [ ContentBrowserModule.Get().CreatePathPicker(PathPickerConfig) ] + SVerticalBox::Slot() .AutoHeight() .VAlign(EVerticalAlignment::VAlign_Bottom) [ SNew(SBox) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(4) .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.FolderClosed")) ] + SHorizontalBox::Slot() .Padding(4) .VAlign(EVerticalAlignment::VAlign_Center) .FillWidth(1.f) [ SNew(STextBlock) .Text_Lambda([&NewSourceCreationPath]() { return FText::FromString(NewSourceCreationPath); }) ] + SHorizontalBox::Slot() .Padding(4) .HAlign(EHorizontalAlignment::HAlign_Right) .VAlign(EVerticalAlignment::VAlign_Center) .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("Confirm", "Confirm")) .OnClicked_Lambda([Window, &bIsNewPathSet]() { bIsNewPathSet = true; Window->RequestDestroyWindow(); return FReply::Handled(); }) ] ] ] ] )
695 Вызывает FSlateApplication::Get().AddModalWindow(Window.ToSharedRef(), FGlobalTabmanager::Get()->GetRootWindow())
697 Если (bIsNewPathSet)
699   Записывает в SourceCreationPath значение NewSourceCreationPath
```

<a id="sym-480093"></a>

## SCaptureManagerWidget::PresentTargetPicker::__anona27a063b0302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 618 · function

```
SCaptureManagerWidget::PresentTargetPicker::__anona27a063b0302(const FString& InPath)
```

Лямбда AST · строки 618–620

```
617 Захват лямбды — [&NewSourceCreationPath]
619 Записывает в NewSourceCreationPath значение InPath
```

<a id="sym-480094"></a>

## SCaptureManagerWidget::PresentTargetPicker::__anona27a063b0402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 669 · function

```
SCaptureManagerWidget::PresentTargetPicker::__anona27a063b0402()
```

Лямбда AST · строки 669–671

```
668 Захват лямбды — [&NewSourceCreationPath]
670 Возвращает FText::FromString(NewSourceCreationPath)
```

<a id="sym-480095"></a>

## SCaptureManagerWidget::PresentTargetPicker::__anona27a063b0502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 682 · function

```
SCaptureManagerWidget::PresentTargetPicker::__anona27a063b0502()
```

Лямбда AST · строки 682–688

```
681 Захват лямбды — [Window, &bIsNewPathSet]
683 Записывает в bIsNewPathSet значение true
685 Вызывает Window->RequestDestroyWindow()
687 Возвращает FReply::Handled()
```

<a id="sym-480096"></a>

## SCaptureManagerWidget::GetAutoSaveOnImportTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 703 · function

```
FText SCaptureManagerWidget::GetAutoSaveOnImportTooltip()
```

AST · строки 703–715

```
705 Объявляет — UToolMenu* FoundMenu = UToolMenus::Get()->FindMenu(QuickSettingsMenuName);
707 Объявляет — UCaptureManagerEditorContext* Context = FoundMenu->FindContext<UCaptureManagerEditorContext>();
709 Если (Context->CaptureManagerWidget.Pin()->bAutosaveAfterImport)
711   Возвращает LOCTEXT("CaptureManagerToolbarAutoSaveCheckboxEnabledTextToolTip", "Disable autosaving assets after Import")
714 Возвращает LOCTEXT("CaptureManagerToolbarAutoSaveCheckboxDisabledTextToolTip", "Enable autosaving assets after Import")
```

<a id="sym-480097"></a>

## SCaptureManagerWidget::ToggleAutoSaveOnImport

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 717 · function

```
void SCaptureManagerWidget::ToggleAutoSaveOnImport()
```

AST · строки 717–727

```
719 Объявляет — UToolMenu* FoundMenu = UToolMenus::Get()->FindMenu(QuickSettingsMenuName);
721 Объявляет — UCaptureManagerEditorContext* Context = FoundMenu->FindContext<UCaptureManagerEditorContext>();
723 Объявляет — TSharedPtr<SCaptureManagerWidget> Widget = Context->CaptureManagerWidget.Pin();
724 Записывает в Widget->bAutosaveAfterImport значение !Widget->bAutosaveAfterImport
726 Вызывает Widget->FootageIngestWidget->SetAutosaveAfterImport(Widget->bAutosaveAfterImport)
```

<a id="sym-480098"></a>

## SCaptureManagerWidget::IsAutoSaveOnImportToggled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 729 · function

```
bool SCaptureManagerWidget::IsAutoSaveOnImportToggled()
```

AST · строки 729–736

```
731 Объявляет — UToolMenu* FoundMenu = UToolMenus::Get()->FindMenu(QuickSettingsMenuName);
733 Объявляет — UCaptureManagerEditorContext* Context = FoundMenu->FindContext<UCaptureManagerEditorContext>();
735 Возвращает Context->CaptureManagerWidget.Pin()->bAutosaveAfterImport
```

<a id="sym-480099"></a>

## SCaptureManagerWidget::GenerateToolbar

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 738 · function

```
void SCaptureManagerWidget::GenerateToolbar()
```

AST с фрагментами · строки 738–860

```
740 Вызывает RegisterDefaultToolBar()
741 Вызывает ExtendToolBar()
742 Ветка препроцессора — #if !defined(HIDE_MAIN_MENU)
743   Вызывает ExtendMenu()
746 Объявляет — FName ParentToolbarName;
747 Объявляет — const FName ToolBarName = GetToolMenuToolbarName(ParentToolbarName);
748 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
749 Объявляет — UToolMenu* FoundMenu = ToolMenus->FindMenu(ToolBarName);
750 Если (!FoundMenu || !FoundMenu->IsRegistered())
752   Записывает в FoundMenu значение ToolMenus->RegisterMenu(ToolBarName, ParentToolbarName, EMultiBoxType::SlimHorizontalToolBar)
755 Объявляет — FToolMenuContext MenuContext(GetToolkitCommands());
756 Вызывает InitToolMenuContext(MenuContext)
758 Объявляет — UToolMenu* GeneratedToolbar = ToolMenus->GenerateMenu(ToolBarName, MenuContext);
759 Записывает в GeneratedToolbar->bToolBarIsFocusable значение false
760 Записывает в GeneratedToolbar->bToolBarForceSmallIcons значение false
762 Объявляет — UToolMenu* CommonActionsToolbar = GenerateCommonActionsToolbar(MenuContext);
763 Объявляет — TSharedRef< SWidget > CommonActionsToolbarWidget = ToolMenus->GenerateWidget(CommonActionsToolbar);
766 Объявляет — TSharedRef<SWidget > CaptureCommandButtonsWidget = ToolMenus->GenerateWidget(GeneratedToolbar);
768 Вызывает RegisterSettingsToolBar(MenuContext)
770 Объявляет — UToolMenu* SettingsToolbar = GenerateSettingsToolbar(MenuContext);
772 Объявляет — TSharedRef<SWidget> SettingsWidget = ToolMenus->GenerateWidget(SettingsToolbar);
774 Если (CVarShowCMToolbar.GetValueOnAnyThread())
776   Записывает в Toolbar значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ CommonActionsToolbarWidget ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBorder) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .BorderImage(FAppStyle::Get().GetBrush("AssetEditorToolbar.Background")) .Padding(FMargin(0.0f)) [ GenerateTakeSlateWidget() ] ] + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .FillWidth(1.0f) [ SNew(SBorder) .VAlign(VAlign_Center) .HAlign(HAlign_Left) .BorderImage(FAppStyle::Get().GetBrush("AssetEditorToolbar.Background")) .Padding(FMargin(0.0f)) [ CaptureCommandButtonsWidget ] ]
808   Ветка препроцессора — #ifdef SHOW_CAPTURE_SOURCE_FILTER
809     Операция — + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ SNew(SBorder) .VAlign(VAlign_Center) .BorderImage(FAppStyle::Get().GetBrush("AssetEditorToolbar.Background")) .Padding(5.f) [ SNew(SCheckBox) .Style(FAppStyle::Get(), "ToggleButtonCheckBox") .ToolTipText(this, &SCaptureManagerWidget::GetShowOtherDevelopersToolTip) .OnCheckStateChanged(this, &SCaptureManagerWidget::OnShowOtherDevelopersCheckStateChanged) .IsChecked(this, &SCaptureManagerWidget::GetShowOtherDevelopersCheckState) .Padding(4.f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("ContentBrowser.ColumnViewDeveloperFolderIcon")) ] ] ]
832   Операция — + SHorizontalBox::Slot() .HAlign(HAlign_Right) .AutoWidth() [ SNew(SBorder) .VAlign(VAlign_Center) .BorderImage(FAppStyle::Get().GetBrush("AssetEditorToolbar.Background")) .Padding(FMargin(5.0f)) [ SettingsWidget ] ]
846 Иначе
848   Записывает в Toolbar значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) ]
856 Если (ToolbarWidgetContent.IsValid())
858   Вызывает ToolbarWidgetContent->SetContent(Toolbar.ToSharedRef())
```

<a id="sym-480100"></a>

## SCaptureManagerWidget::InitToolMenuContext

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 862 · function

```
void SCaptureManagerWidget::InitToolMenuContext(struct FToolMenuContext & InMenuContext)
```

AST · строки 862–868

```
865 Объявляет — TStrongObjectPtr<UCaptureManagerEditorContext> Context(NewObject<UCaptureManagerEditorContext>());
866 Записывает в Context->CaptureManagerWidget значение SharedThis(this)
867 Вызывает InMenuContext.AddObject(Context.Get())
```

<a id="sym-480101"></a>

## SCaptureManagerWidget::GetToolkitFName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 870 · function

```
FName SCaptureManagerWidget::GetToolkitFName() const
```

Возвращает результат FName с аргументами "CaptureManager". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 870–873

```
872 Возвращает FName("CaptureManager")
```

<a id="sym-480102"></a>

## SCaptureManagerWidget::GetToolMenuAppName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 875 · function

```
FName SCaptureManagerWidget::GetToolMenuAppName() const
```

Возвращает результат GetToolkitFName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 875–878

```
877 Возвращает GetToolkitFName()
```

<a id="sym-480103"></a>

## SCaptureManagerWidget::GetToolMenuName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 880 · function

```
FName SCaptureManagerWidget::GetToolMenuName() const
```

AST · строки 880–883

```
882 Возвращает *(GetToolMenuAppName().ToString() + TEXT(".MainMenu"))
```

<a id="sym-480104"></a>

## SCaptureManagerWidget::GetToolMenuToolbarName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 885 · function

```
FName SCaptureManagerWidget::GetToolMenuToolbarName() const
```

AST · строки 885–889

```
887 Объявляет — FName ParentName;
888 Возвращает GetToolMenuToolbarName(ParentName)
```

<a id="sym-480105"></a>

## SCaptureManagerWidget::GetToolMenuToolbarName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 891 · function

```
FName SCaptureManagerWidget::GetToolMenuToolbarName(FName & OutParentName) const
```

AST · строки 891–896

```
893 Записывает в OutParentName значение DefaultToolbarName
895 Возвращает *(GetToolMenuAppName().ToString() + TEXT(".ToolBar"))
```

<a id="sym-480106"></a>

## SCaptureManagerWidget::RegisterDefaultToolBar

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 898 · function

```
void SCaptureManagerWidget::RegisterDefaultToolBar()
```

AST · строки 898–906

```
900 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
901 Если (!ToolMenus->IsMenuRegistered(ToolMenuToolbarName))
903   Объявляет — UToolMenu* ToolbarBuilder = ToolMenus->RegisterMenu(ToolMenuToolbarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar);
904   Объявляет — FToolMenuSection& Section = ToolbarBuilder->AddSection("Asset");
```

<a id="sym-480107"></a>

## SCaptureManagerWidget::RegisterSettingsToolBar

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 908 · function

```
void SCaptureManagerWidget::RegisterSettingsToolBar(const FToolMenuContext & InContext)
```

AST · строки 908–961

```
910 Если (UToolMenus::Get()->IsMenuRegistered(QuickSettingsMenuName))
912   Записывает в UToolMenus::Get()->FindMenu(QuickSettingsMenuName)->Context значение InContext
914   Завершает вызов без значения
917 Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(QuickSettingsMenuName);
918 Записывает в Menu->Context значение InContext
921 Объявляет — FToolMenuSection& Section = Menu->AddSection("CaptureSource", LOCTEXT("CaptureManager_CaptureSourceSettings", "Capture Source Settings"));
923 Вызывает Section.AddMenuEntry( "SelectSourceCreationPath", LOCTEXT("CaptureManager.SelectSourceCreationPath", "Select Source Creation Path"), LOCTEXT("CaptureManager.SelectSourceCreationPathTooltip", "Select the path where the Capture Source will be created"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.FolderClosed"), FUIAction( FExecuteAction::CreateStatic(&SCaptureManagerWidget::PresentTargetPicker)), EUserInterfaceActionType::Button)
932 Ветка препроцессора — #ifdef SHOW_CAPTURE_SOURCE_FILTER
933   Вызывает Section.AddMenuEntry( "ShowDevelopersContent", ShowDevelopersContentText, ShowDevelopersContentTooltipText, FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &SCaptureManagerWidget::ToggleShowDevelopersContent), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &SCaptureManagerWidget::IsShowingDevelopersContent) ), EUserInterfaceActionType::ToggleButton)
948 Объявляет — FToolMenuSection& Section = Menu->AddSection("Import", LOCTEXT("CaptureManager_ImportSettings", "Import Settings"));
950 Вызывает Section.AddMenuEntry( "AutoSaveOnImport", LOCTEXT("CaptureManager.AutoSaveOnImport", "Auto Save on Import"), TAttribute<FText>::Create(&SCaptureManagerWidget::GetAutoSaveOnImportTooltip), FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&SCaptureManagerWidget::ToggleAutoSaveOnImport), FCanExecuteAction(), FIsActionChecked::CreateStatic(&SCaptureManagerWidget::IsAutoSaveOnImportToggled)), EUserInterfaceActionType::ToggleButton)
```

<a id="sym-480108"></a>

## SCaptureManagerWidget::GenerateCommonActionsToolbar

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 963 · function

```
UToolMenu * SCaptureManagerWidget::GenerateCommonActionsToolbar(FToolMenuContext & MenuContext)
```

AST · строки 963–1022

```
965 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
966 Объявляет — FName ToolBarName = "CaptureManager.CommonActions";
968 Объявляет — UToolMenu* FoundMenu = ToolMenus->FindMenu(ToolBarName);
970 Если (!FoundMenu || !FoundMenu->IsRegistered())
972   Записывает в FoundMenu значение ToolMenus->RegisterMenu(ToolBarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar)
973   Записывает в FoundMenu->StyleName значение "AssetEditorToolbar"
975   Объявляет — FToolMenuSection& Section = FoundMenu->AddSection("CommonActions");
977   Ветка препроцессора — #ifdef SHOW_SAVE_BUTTON
979     Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton( Commands->Save, Commands->Save->GetLabel(), Commands->Save->GetDescription(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "AssetEditor.SaveAsset") ))
986   Вызывает Section.AddEntry(FToolMenuEntry::InitComboButton( NAME_None, FUIAction(), FOnGetContent::CreateStatic(&SCaptureManagerWidget::PopulateAddCaptureSourceComboBox), FText(), LOCTEXT("CaptureManagerWidget_AddCaptureSourceTooltip", "Adds the capture source to the specified location"), FSlateIcon(FMetaHumanFootageRetrievalWindowStyle::Get().GetStyleSetName(), "CaptureManager.Toolbar.AddSource") ))
995   Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton( Commands->SaveAll, Commands->SaveAll->GetLabel(), Commands->SaveAll->GetDescription(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "MainFrame.SaveAll") ))
1001   Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton( Commands->Refresh, Commands->Refresh->GetLabel(), Commands->Refresh->GetDescription(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Refresh") ))
1008   Ветка препроцессора — #ifdef SHOW_JUMP_TO_CONTENT_BROWSER
1009     Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton(FGlobalEditorCommonCommands::Get().FindInContentBrowser, LOCTEXT("FindInContentBrowserButton", "Browse")))
1013   Если (CVarShowCMToolbar.GetValueOnAnyThread())
1015     Вызывает Section.AddSeparator(NAME_None)
1019 Записывает в FoundMenu->Context значение MenuContext
1021 Возвращает FoundMenu
```

<a id="sym-480109"></a>

## SCaptureManagerWidget::GenerateSettingsToolbar

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1024 · function

```
UToolMenu * SCaptureManagerWidget::GenerateSettingsToolbar(FToolMenuContext & MenuContext)
```

AST · строки 1024–1057

```
1026 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1027 Объявляет — FName ToolBarName = "CaptureManager.Settings";
1029 Объявляет — UToolMenu* FoundMenu = ToolMenus->FindMenu(ToolBarName);
1031 Если (!FoundMenu || !FoundMenu->IsRegistered())
1033   Записывает в FoundMenu значение ToolMenus->RegisterMenu(ToolBarName, NAME_None, EMultiBoxType::SlimHorizontalToolBar)
1034   Записывает в FoundMenu->StyleName значение "AssetEditorToolbar"
1037   Объявляет — FToolMenuSection& SettingsSection = FoundMenu->AddSection("ProjectSettings");
1038   Объявляет — FToolMenuEntry SettingsEntry = FToolMenuEntry::InitComboButton( "CaptureManagerQuickSettings", FUIAction(), FOnGetContent::CreateStatic(&SCaptureManagerWidget::GenerateQuickSettingsMenu), LOCTEXT("CaptureManagerQuickSettingsCombo", "Settings"), LOCTEXT("CaptureManagerQuickSettingsCombo_ToolTip", "Capture Manager Settings"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.GameSettings"), false, "CaptureManagerQuickSettings");
1048   Записывает в SettingsEntry.StyleNameOverride значение "CalloutToolbar"
1050   Вызывает SettingsSection.AddEntry(SettingsEntry)
1054 Записывает в FoundMenu->Context значение MenuContext
1056 Возвращает FoundMenu
```

<a id="sym-480110"></a>

## SCaptureManagerWidget::GenerateQuickSettingsMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1059 · function

```
TSharedRef<SWidget> SCaptureManagerWidget::GenerateQuickSettingsMenu()
```

AST · строки 1059–1067

```
1061 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1062 Объявляет — FName ToolBarName = "CaptureManager.Settings";
1064 Объявляет — UToolMenu* FoundMenu = ToolMenus->FindMenu(ToolBarName);
1066 Возвращает UToolMenus::Get()->GenerateWidget(QuickSettingsMenuName, FoundMenu->Context)
```

<a id="sym-480111"></a>

## SCaptureManagerWidget::GenerateMessageWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1069 · function

```
void SCaptureManagerWidget::GenerateMessageWidget()
```

AST · строки 1069–1089

```
1071 Если (!IModularFeatures::Get().IsModularFeatureAvailable(IFaceTrackerNodeImplFactory::GetModularFeatureName()))
1073   Объявляет — FText DepthWarningMessage = LOCTEXT("DepthPluginNotEnabled", "Some MetaHuman Animator processes may not function as expected. Please make sure the Depth Processing plugin is enabled. (Available on Fab)");
1075   Записывает в MessageWidget значение SNew(SWarningOrErrorBox) .MessageStyle(EMessageStyle::Warning) .Message(DepthWarningMessage)
1080 Иначе
1082   Записывает в MessageWidget значение SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) ]
```

<a id="sym-480112"></a>

## SCaptureManagerWidget::RegisterCaptureSourcesTabSpawner

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1091 · function

```
FTabSpawnerEntry & SCaptureManagerWidget::RegisterCaptureSourcesTabSpawner()
```

Границы Ctags · строки 1091–1140

```
1093 Объявляет — const auto& CreateCaptureSourcesTab = [this](const FSpawnTabArgs& SpawnTabArgs) -> TSharedRef<SDockTab> { check(SpawnTabArgs.GetTabId() == CaptureSourcesTabName); const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("CaptureSourceTabLabel", "Capture Sources")) .CanEverClose(false) .OnCanCloseTab_Lambda([]() { return false; }); TSharedRef<SVerticalBox> VBox = SNew(SVerticalBox); DockTab->SetContent(VBox); VBox->AddSlot() .FillHeight(1.0f) [ //Capture Sources list SNew(SBox) .Padding(FMargin(4.f)) [ SNew(SBorder) .Padding(FMargin(0)) .BorderImage(FAppStyle::GetBrush("Brushes.Recessed")) [ SAssignNew(CaptureSourcesWidget, SCaptureSourcesWidget) .OwnerTab(DockTab) .OnCurrentCaptureSourceChanged(this, &SCaptureManagerWidget::OnCurrentCaptureSourceChanged) .OnCaptureSourcesChanged(this, &SCaptureManagerWidget::OnCaptureSourcesChanged) .OnCaptureSourceUpdated(this, &SCaptureManagerWidget::OnCaptureSourceUpdated) .OnCaptureSourceFinishedImportingTakes(this, &SCaptureManagerWidget::OnCaptureSourceFinishedImportingTakes) ] ] ]; if (FootageIngestWidget.IsValid()) { Initialize(); } return DockTab; };
1137 Возвращает TabManager->RegisterTabSpawner(CaptureSourcesTabName, FOnSpawnTab::CreateLambda(CreateCaptureSourcesTab)) .SetDisplayName(LOCTEXT("CaptureSourcesTabSpawner", "Capture Sources")) .SetIcon(FSlateIcon(FMetaHumanFootageRetrievalWindowStyle::Get().GetStyleSetName(), TEXT("CaptureManager.Tabs.CaptureSources")))
```

<a id="sym-480113"></a>

## SCaptureManagerWidget::RegisterCaptureSourcesTabSpawner::__anona27a063b0602

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1094 · function

```
TSharedRef<SDockTab> SCaptureManagerWidget::RegisterCaptureSourcesTabSpawner::__anona27a063b0602(const FSpawnTabArgs& SpawnTabArgs)
```

Лямбда AST · строки 1094–1135

```
1093 Захват лямбды — [this]
1095 Вызывает check(SpawnTabArgs.GetTabId() == CaptureSourcesTabName)
1097 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("CaptureSourceTabLabel", "Capture Sources")) .CanEverClose(false) .OnCanCloseTab_Lambda([]() { return false; });
1105 Объявляет — TSharedRef<SVerticalBox> VBox = SNew(SVerticalBox);
1106 Вызывает DockTab->SetContent(VBox)
1108 Операция — VBox->AddSlot() .FillHeight(1.0f) [ //Capture Sources list SNew(SBox) .Padding(FMargin(4.f)) [ SNew(SBorder) .Padding(FMargin(0)) .BorderImage(FAppStyle::GetBrush("Brushes.Recessed")) [ SAssignNew(CaptureSourcesWidget, SCaptureSourcesWidget) .OwnerTab(DockTab) .OnCurrentCaptureSourceChanged(this, &SCaptureManagerWidget::OnCurrentCaptureSourceChanged) .OnCaptureSourcesChanged(this, &SCaptureManagerWidget::OnCaptureSourcesChanged) .OnCaptureSourceUpdated(this, &SCaptureManagerWidget::OnCaptureSourceUpdated) .OnCaptureSourceFinishedImportingTakes(this, &SCaptureManagerWidget::OnCaptureSourceFinishedImportingTakes) ] ] ]
1129 Если (FootageIngestWidget.IsValid())
1131   Вызывает Initialize()
1134 Возвращает DockTab
```

<a id="sym-480114"></a>

## SCaptureManagerWidget::RegisterCaptureSourcesTabSpawner::__anona27a063b0602::__anona27a063b0702

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1101 · function

```
SCaptureManagerWidget::RegisterCaptureSourcesTabSpawner::__anona27a063b0602::__anona27a063b0702()
```

Лямбда AST · строки 1101–1103

```
1100 Захват лямбды — []
1102 Возвращает false
```

<a id="sym-480115"></a>

## SCaptureManagerWidget::RegisterFootageIngestTabSpawner

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1142 · function

```
FTabSpawnerEntry & SCaptureManagerWidget::RegisterFootageIngestTabSpawner()
```

Границы Ctags · строки 1142–1193

```
1144 Объявляет — const auto& CreateFootageIngestTab = [this](const FSpawnTabArgs& SpawnTabArgs) -> TSharedRef<SDockTab> { check(SpawnTabArgs.GetTabId() == FootageIngestTabName); const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("FootageIngestTabLabel", "Footage Ingest")) .CanEverClose(false) .OnCanCloseTab_Lambda([]() { return false; }); TSharedRef<SVerticalBox> VBox = SNew(SVerticalBox); DockTab->SetContent(VBox); VBox->AddSlot() .FillHeight(1.0f) [ //Capture Sources list SNew(SBox) .Padding(FMargin(4.f)) [ SNew(SBorder) .Padding(FMargin(0)) .BorderImage(FAppStyle::GetBrush("Brushes.Recessed")) [ SAssignNew(FootageIngestWidget, SFootageIngestWidget) .OwnerTab(DockTab) .OnTargetFolderAssetPathChanged(this, &SCaptureManagerWidget::OnTargetFolderAssetPathChanged) ] ] ]; if (CaptureSourcesWidget.IsValid()) { Initialize(); } if (FootageIngestWidget.IsValid()) { FootageIngestWidget->SetDefaultAssetCreationPath(DefaultAssetCreationPath); } return DockTab; };
1190 Возвращает TabManager->RegisterTabSpawner(FootageIngestTabName, FOnSpawnTab::CreateLambda(CreateFootageIngestTab)) .SetDisplayName(LOCTEXT("FootageIngestTabSpawner", "Footage Ingest")) .SetIcon(FSlateIcon(FMetaHumanFootageRetrievalWindowStyle::Get().GetStyleSetName(), TEXT("CaptureManager.Tabs.FootageIngest")))
```

<a id="sym-480116"></a>

## SCaptureManagerWidget::RegisterFootageIngestTabSpawner::__anona27a063b0802

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1145 · function

```
TSharedRef<SDockTab> SCaptureManagerWidget::RegisterFootageIngestTabSpawner::__anona27a063b0802(const FSpawnTabArgs& SpawnTabArgs)
```

Лямбда AST · строки 1145–1188

```
1144 Захват лямбды — [this]
1146 Вызывает check(SpawnTabArgs.GetTabId() == FootageIngestTabName)
1148 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .Label(LOCTEXT("FootageIngestTabLabel", "Footage Ingest")) .CanEverClose(false) .OnCanCloseTab_Lambda([]() { return false; });
1156 Объявляет — TSharedRef<SVerticalBox> VBox = SNew(SVerticalBox);
1157 Вызывает DockTab->SetContent(VBox)
1159 Операция — VBox->AddSlot() .FillHeight(1.0f) [ //Capture Sources list SNew(SBox) .Padding(FMargin(4.f)) [ SNew(SBorder) .Padding(FMargin(0)) .BorderImage(FAppStyle::GetBrush("Brushes.Recessed")) [ SAssignNew(FootageIngestWidget, SFootageIngestWidget) .OwnerTab(DockTab) .OnTargetFolderAssetPathChanged(this, &SCaptureManagerWidget::OnTargetFolderAssetPathChanged) ] ] ]
1177 Если (CaptureSourcesWidget.IsValid())
1179   Вызывает Initialize()
1182 Если (FootageIngestWidget.IsValid())
1184   Вызывает FootageIngestWidget->SetDefaultAssetCreationPath(DefaultAssetCreationPath)
1187 Возвращает DockTab
```

<a id="sym-480117"></a>

## SCaptureManagerWidget::RegisterFootageIngestTabSpawner::__anona27a063b0802::__anona27a063b0902

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1152 · function

```
SCaptureManagerWidget::RegisterFootageIngestTabSpawner::__anona27a063b0802::__anona27a063b0902()
```

Лямбда AST · строки 1152–1154

```
1151 Захват лямбды — []
1153 Возвращает false
```

<a id="sym-480118"></a>

## SCaptureManagerWidget::ShowMonitoringTab

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1196 · function

```
TWeakPtr<SDockTab> SCaptureManagerWidget::ShowMonitoringTab(UMetaHumanCaptureSource * const CaptureSource)
```

AST · строки 1196–1212

```
1199 Объявляет — TWeakPtr<SDockTab>& MonitoringDockTab = CaptureSourceToTabMap.FindOrAdd(MakeWeakObjectPtr(CaptureSource));
1201 Если (!MonitoringDockTab.IsValid())
1206 Иначе
1208   Объявляет — const TSharedPtr<SDockTab> OldMonitoringDockTab = MonitoringDockTab.Pin();
1209   Вызывает TabManager->DrawAttention(OldMonitoringDockTab.ToSharedRef())
1211 Возвращает MonitoringDockTab
```

<a id="sym-480119"></a>

## SCaptureManagerWidget::OnCurrentCaptureSourceChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1214 · function

```
void SCaptureManagerWidget::OnCurrentCaptureSourceChanged(TSharedPtr<FFootageCaptureSource> InCaptureSource,ESelectInfo::Type InSelectInfo)
```

AST · строки 1214–1220

```
1216 Если (FootageIngestWidget.IsValid())
1218   Вызывает FootageIngestWidget->OnCurrentCaptureSourceChanged(InCaptureSource, InSelectInfo)
```

<a id="sym-480120"></a>

## SCaptureManagerWidget::OnCaptureSourcesChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1222 · function

```
void SCaptureManagerWidget::OnCaptureSourcesChanged(TArray<TSharedPtr<FFootageCaptureSource>> InCaptureSources)
```

AST · строки 1222–1228

```
1224 Если (FootageIngestWidget.IsValid())
1226   Вызывает FootageIngestWidget->OnCaptureSourcesChanged(InCaptureSources)
```

<a id="sym-480121"></a>

## SCaptureManagerWidget::OnCaptureSourceUpdated

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1230 · function

```
void SCaptureManagerWidget::OnCaptureSourceUpdated(TSharedPtr<FFootageCaptureSource> InCaptureSource)
```

AST · строки 1230–1236

```
1232 Если (FootageIngestWidget.IsValid())
1234   Вызывает FootageIngestWidget->OnCaptureSourceUpdated(InCaptureSource)
```

<a id="sym-480122"></a>

## SCaptureManagerWidget::OnCaptureSourceFinishedImportingTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1238 · function

```
void SCaptureManagerWidget::OnCaptureSourceFinishedImportingTakes(const TArray<FMetaHumanTake> & InTakes,TSharedPtr<FFootageCaptureSource> InCaptureSource)
```

AST · строки 1238–1244

```
1240 Если (FootageIngestWidget.IsValid())
1242   Вызывает FootageIngestWidget->OnCaptureSourceFinishedImportingTakes(InTakes, InCaptureSource)
```

<a id="sym-480123"></a>

## SCaptureManagerWidget::OnTargetFolderAssetPathChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1246 · function

```
void SCaptureManagerWidget::OnTargetFolderAssetPathChanged(FText InTargetFolderAssetPath)
```

AST · строки 1246–1252

```
1248 Если (CaptureSourcesWidget.IsValid())
1250   Вызывает CaptureSourcesWidget->OnTargetFolderAssetPathChanged(InTargetFolderAssetPath)
```

<a id="sym-480124"></a>

## SCaptureManagerWidget::ExtendToolBar

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1254 · function

```
void SCaptureManagerWidget::ExtendToolBar(bool bRegenerateDynamicSection)
```

AST · строки 1254–1295

```
1256 Объявляет — const FName MainToolbarMenuName = GetToolMenuToolbarName();
1257 Объявляет — const FName SectionName = UToolMenus::JoinMenuPaths(MainToolbarMenuName, DynamicToolbarSectionName);
1259 Если (UToolMenu* ToolBarMenu = UToolMenus::Get()->ExtendMenu(MainToolbarMenuName))
1263   Если (!ToolBarMenu->FindSection(SectionName) || bRegenerateDynamicSection)
1265     Если (bRegenerateDynamicSection)
1267       Вызывает ToolBarMenu->RemoveSection(SectionName)
1269     Вызывает ToolBarMenu->AddDynamicSection( SectionName, FNewToolMenuDelegate::CreateLambda([this](UToolMenu* InMenu) { UCaptureManagerEditorContext* Context = InMenu->FindContext<UCaptureManagerEditorContext>(); if (Context && Context->CaptureManagerWidget.IsValid()) { SCaptureManagerWidget* CaptureManagerWidget = Context->CaptureManagerWidget.Pin().Get(); FToolMenuSection& CaptureSection = InMenu->AddSection(TEXT("Capture")); { CaptureSection.AddEntry( FToolMenuEntry::InitToolBarButton( Commands->StartStopCapture, TAttribute<FText>::CreateSP(CaptureManagerWidget, &SCaptureManagerWidget::GetStartStopCaptureButtonLabel), TAttribute<FText>::CreateSP(CaptureManagerWidget, &SCaptureManagerWidget::GetStartStopCaptureButtonTooltip), TAttribute<FSlateIcon>::CreateSP(CaptureManagerWidget, &SCaptureManagerWidget::GetStartStopCaptureButtonIcon) ) ); CaptureSection.AddSeparator(NAME_None); } } }) )
```

<a id="sym-480125"></a>

## SCaptureManagerWidget::ExtendToolBar::__anona27a063b0a02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1272 · function

```
SCaptureManagerWidget::ExtendToolBar::__anona27a063b0a02(UToolMenu* InMenu)
```

Лямбда AST · строки 1272–1291

```
1271 Захват лямбды — [this]
1273 Объявляет — UCaptureManagerEditorContext* Context = InMenu->FindContext<UCaptureManagerEditorContext>();
1274 Если (Context && Context->CaptureManagerWidget.IsValid())
1276   Объявляет — SCaptureManagerWidget* CaptureManagerWidget = Context->CaptureManagerWidget.Pin().Get();
1277   Объявляет — FToolMenuSection& CaptureSection = InMenu->AddSection(TEXT("Capture"));
1279   Вызывает CaptureSection.AddEntry( FToolMenuEntry::InitToolBarButton( Commands->StartStopCapture, TAttribute<FText>::CreateSP(CaptureManagerWidget, &SCaptureManagerWidget::GetStartStopCaptureButtonLabel), TAttribute<FText>::CreateSP(CaptureManagerWidget, &SCaptureManagerWidget::GetStartStopCaptureButtonTooltip), TAttribute<FSlateIcon>::CreateSP(CaptureManagerWidget, &SCaptureManagerWidget::GetStartStopCaptureButtonIcon) ) )
1288   Вызывает CaptureSection.AddSeparator(NAME_None)
```

<a id="sym-480126"></a>

## SCaptureManagerWidget::RemoveDynamicToolbarSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1297 · function

```
void SCaptureManagerWidget::RemoveDynamicToolbarSection() const
```

AST · строки 1297–1306

```
1299 Объявляет — const FName MainToolbarMenuName = GetToolMenuToolbarName();
1300 Объявляет — const FName SectionName = UToolMenus::JoinMenuPaths(MainToolbarMenuName, DynamicToolbarSectionName);
1302 Если (UToolMenu* ToolBarMenu = UToolMenus::Get()->FindMenu(MainToolbarMenuName))
1304   Вызывает ToolBarMenu->RemoveSection(SectionName)
```

<a id="sym-480127"></a>

## SCaptureManagerWidget::GetStartStopCaptureButtonLabel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1308 · function

```
FText SCaptureManagerWidget::GetStartStopCaptureButtonLabel() const
```

AST · строки 1308–1316

```
1310 Если (!IsCurrentSourceRecording())
1312   Возвращает LOCTEXT("StartStopCaptureButtonLabel_Start", "Start Capture")
1315 Возвращает LOCTEXT("StartStopCaptureButtonLabel_Stop", "Stop Capture")
```

<a id="sym-480128"></a>

## SCaptureManagerWidget::GetStartStopCaptureButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1318 · function

```
FText SCaptureManagerWidget::GetStartStopCaptureButtonTooltip() const
```

AST · строки 1318–1350

```
1320 Объявляет — FText TooltipText;
1322 Объявляет — FFootageCaptureSource* CurrentCaptureSource = CaptureSourcesWidget.IsValid() ? CaptureSourcesWidget->GetCurrentCaptureSource() : nullptr;
1324 Если (CurrentCaptureSource == nullptr || !CurrentCaptureSource->bIsRecording)
1326   Записывает в TooltipText значение LOCTEXT("StartStopCaptureButtonTooltip_Start", "Start capturing on a remote device")
1328 Иначе
1330   Записывает в TooltipText значение LOCTEXT("StartStopCaptureButtonTooltip_Stop", "Stop capturing on a remote device")
1333 Если (!CanStartStopCapture())
1335   Если (CurrentCaptureSource == nullptr)
1337     Записывает в TooltipText значение FText::Format(LOCTEXT("StartStopCaptureButtonTooltip_NotSelected", "{0}\n\nCapture Source is not selected"), TooltipText)
1339   Иначе
1339     Если (CurrentCaptureSource->GetIngester().GetCaptureSourceType() != EMetaHumanCaptureSourceType::LiveLinkFaceConnection)
1341       Записывает в TooltipText значение FText::Format(LOCTEXT("StartStopCaptureButtonTooltip_NotSupported", "{0}\n\nSelected Capture Source does not support remote capture"), TooltipText)
1343     Иначе
1345       Записывает в TooltipText значение FText::Format(LOCTEXT("StartStopCaptureButtonTooltip_NotConnected", "{0}\n\nCapture Source is not connected"), TooltipText)
1349 Возвращает TooltipText
```

<a id="sym-480129"></a>

## SCaptureManagerWidget::GetStartStopCaptureButtonIcon

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1352 · function

```
FSlateIcon SCaptureManagerWidget::GetStartStopCaptureButtonIcon() const
```

AST · строки 1352–1360

```
1354 Если (!IsCurrentSourceRecording())
1356   Возвращает FSlateIcon{ FMetaHumanFootageRetrievalWindowStyle::Get().GetStyleSetName(), TEXT("CaptureManager.Toolbar.StartCapture") }
1359 Возвращает FSlateIcon{ FMetaHumanFootageRetrievalWindowStyle::Get().GetStyleSetName(), TEXT("CaptureManager.Toolbar.StopCapture") }
```

<a id="sym-480130"></a>

## SCaptureManagerWidget::IsCurrentSourceRecording

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1362 · function

```
bool SCaptureManagerWidget::IsCurrentSourceRecording() const
```

AST · строки 1362–1376

```
1364 Если (!CaptureSourcesWidget)
1366   Возвращает false
1369 Объявляет — const FFootageCaptureSource* CurrentCaptureSource = CaptureSourcesWidget->GetCurrentCaptureSource();
1370 Если (!CurrentCaptureSource || !CurrentCaptureSource->bIsRecording)
1372   Возвращает false
1375 Возвращает true
```

<a id="sym-480131"></a>

## SCaptureManagerWidget::ExtendMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1378 · function

```
void SCaptureManagerWidget::ExtendMenu(bool bRegenerateMenu)
```

AST · строки 1378–1443

```
1380 Объявляет — const FName CaptureMenuName = UToolMenus::JoinMenuPaths(GetToolMenuAppName(), TEXT("Capture"));
1382 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
1384 Объявляет — bool bMenuRegistered = ToolMenus->IsMenuRegistered(CaptureMenuName);
1385 Если (!bMenuRegistered || bRegenerateMenu)
1387   Если (bRegenerateMenu)
1389     Вызывает ToolMenus->RemoveMenu(CaptureMenuName)
1392   Объявляет — UToolMenu* CaptureMenu = ToolMenus->RegisterMenu(CaptureMenuName);
1394   Если (CVarShowCMToolbar.GetValueOnAnyThread())
1397     Объявляет — FToolMenuSection& CaptureSection = CaptureMenu->AddSection(TEXT("Capture"), LOCTEXT("CaptureSection", "Capture"));
1399     Вызывает CaptureSection.AddMenuEntry( Commands->Refresh->GetCommandName(), Commands->Refresh->GetLabel(), Commands->Refresh->GetDescription(), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Refresh"), FUIAction( FExecuteAction::CreateSP(this, &SCaptureManagerWidget::HandleRefresh), FCanExecuteAction::CreateSP(this, &SCaptureManagerWidget::CanRefresh) ) )
1410     Вызывает CaptureSection.AddMenuEntry( Commands->StartStopCapture->GetCommandName(), TAttribute<FText>::CreateSP(this, &SCaptureManagerWidget::GetStartStopCaptureButtonLabel), TAttribute<FText>::CreateSP(this, &SCaptureManagerWidget::GetStartStopCaptureButtonTooltip), TAttribute<FSlateIcon>::CreateSP(this, &SCaptureManagerWidget::GetStartStopCaptureButtonIcon), FUIAction( FExecuteAction::CreateSP(this, &SCaptureManagerWidget::HandleStartStopCaptureToggle), FCanExecuteAction::CreateSP(this, &SCaptureManagerWidget::CanStartStopCapture) ) )
1424 Объявляет — const FName CaptureManagerMainMenuName = UToolMenus::JoinMenuPaths(GetToolMenuName(), TEXT("Capture"));
1426 Если (!ToolMenus->IsMenuRegistered(CaptureManagerMainMenuName))
1428   Вызывает ToolMenus->RegisterMenu(CaptureManagerMainMenuName, CaptureMenuName)
1431 Если (UToolMenu* MainMenu = ToolMenus->ExtendMenu(GetToolMenuName()))
1433   Объявляет — const FToolMenuInsert MenuInsert{ TEXT("Tools"), EToolMenuInsertType::After };
1435   Объявляет — FToolMenuSection& Section = MainMenu->FindOrAddSection(NAME_None);
1437   Объявляет — FToolMenuEntry& CaptureEntry = Section.AddSubMenu(TEXT("Capture"), LOCTEXT("CaptureManagerCaptureMenuLabel", "Capture"), LOCTEXT("CaptureManagerCaptureMenuTooltip", "Commands for capturing footage on a remote device"), FNewToolMenuChoice{});
1441   Записывает в CaptureEntry.InsertPosition значение MenuInsert
```

<a id="sym-480132"></a>

## SCaptureManagerWidget::VerifyTakeNumber

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1445 · function

```
bool SCaptureManagerWidget::VerifyTakeNumber(const FText & InNewNumber,FText & OutErrorText)
```

AST · строки 1445–1463

```
1447 Если (!InNewNumber.IsNumeric())
1449   Записывает в OutErrorText значение LOCTEXT("CaptureManagerTakeNumberNoneNumericError", "Value must be numeric")
1450   Возвращает false
1453 Объявляет — int32 DesiredTakeNumber = FCString::Atoi(*InNewNumber.ToString());
1455 Объявляет — const TRange<int32> TakeNumberRange = TRange<int32>::Inclusive(1, 999);
1456 Если (!TakeNumberRange.Contains(DesiredTakeNumber))
1458   Записывает в OutErrorText значение LOCTEXT("CaptureManagerTakeNumberRangeError", "Value must be in range [1-999]")
1459   Возвращает false
1462 Возвращает true
```

<a id="sym-480133"></a>

## SCaptureManagerWidget::HandleTakeNumberCommited

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1465 · function

```
void SCaptureManagerWidget::HandleTakeNumberCommited(const FText & InNewNumber,ETextCommit::Type InCommitType)
```

AST · строки 1465–1471

```
1467 Если (FFootageCaptureSource* CurrentCaptureSource = CaptureSourcesWidget->GetCurrentCaptureSource())
1469   Записывает в CurrentCaptureSource->TakeNumber значение FCString::Atoi(*InNewNumber.ToString())
```

<a id="sym-480134"></a>

## SCaptureManagerWidget::GetTakeNumber

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1473 · function

```
FText SCaptureManagerWidget::GetTakeNumber() const
```

AST · строки 1473–1490

```
1475 Объявляет — int32 TakeNumber = 1;
1477 Если (CaptureSourcesWidget != nullptr)
1479   Объявляет — const FFootageCaptureSource* CurrentCaptureSource = CaptureSourcesWidget->GetCurrentCaptureSource();
1480   Если (CurrentCaptureSource != nullptr)
1482     Записывает в TakeNumber значение CurrentCaptureSource->TakeNumber
1486 Объявляет — FNumberFormattingOptions Options;
1487 Вызывает Options.SetMaximumIntegralDigits(3)
1488 Вызывает Options.SetMaximumFractionalDigits(0)
1489 Возвращает FText::AsNumber(TakeNumber, &Options)
```

<a id="sym-480135"></a>

## SCaptureManagerWidget::VerifySlateName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1492 · function

```
bool SCaptureManagerWidget::VerifySlateName(const FText & InNewName,FText & OutErrorText)
```

AST · строки 1492–1501

```
1494 Если (InNewName.IsEmpty())
1496   Записывает в OutErrorText значение LOCTEXT("CaptureSlateNameTextBox", "Slate Name cannot be empty")
1497   Возвращает false
1500 Возвращает true
```

<a id="sym-480136"></a>

## SCaptureManagerWidget::HandleSlateNameTextCommited

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1503 · function

```
void SCaptureManagerWidget::HandleSlateNameTextCommited(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 1503–1514

```
1505 Если (FFootageCaptureSource* CurrentCaptureSource = CaptureSourcesWidget->GetCurrentCaptureSource())
1508   Если (CurrentCaptureSource->SlateName != InText.ToString())
1510     Записывает в CurrentCaptureSource->SlateName значение InText.ToString()
1511     Записывает в CurrentCaptureSource->TakeNumber значение 1
```

<a id="sym-480137"></a>

## SCaptureManagerWidget::GetSlateName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1516 · function

```
FText SCaptureManagerWidget::GetSlateName() const
```

AST · строки 1516–1530

```
1518 Если (CaptureSourcesWidget == nullptr)
1520   Возвращает FText()
1523 Объявляет — const FFootageCaptureSource* CurrentCaptureSource = CaptureSourcesWidget->GetCurrentCaptureSource();
1524 Если (CurrentCaptureSource == nullptr)
1526   Возвращает FText()
1529 Возвращает FText::FromString(CurrentCaptureSource->SlateName)
```

<a id="sym-480138"></a>

## SCaptureManagerWidget::StartCaptureConsoleHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1532 · function

```
void SCaptureManagerWidget::StartCaptureConsoleHandler(const TArray<FString> & InArguments)
```

AST · строки 1532–1567

```
1534 Если (InArguments.Num() < 2)
1536   Вызывает UE_LOGF(LogCaptureManager, Error, "Failed to start capture: Invalid number of arguments")
1537   Завершает вызов без значения
1540 Если (!InArguments[1].IsNumeric())
1542   Вызывает UE_LOGF(LogCaptureManager, Error, "Failed to start capture: TakeNumber argument must a number")
1543   Завершает вызов без значения
1546 Объявляет — FString Slate = InArguments[0];
1547 Объявляет — uint16 SlateTakeNumber = FCString::Atoi(*InArguments[1]);
1549 Объявляет — TOptional<FString> Subject = InArguments.Num() >= 3 ? InArguments[2] : TOptional<FString>();
1550 Объявляет — TOptional<FString> Scenario = InArguments.Num() >= 4 ? InArguments[3] : TOptional<FString>();
1552 Объявляет — FFootageCaptureSource* CurrentCaptureSource = CaptureSourcesWidget->GetCurrentCaptureSource();
1553 Если (CurrentCaptureSource)
1555   Объявляет — TSharedPtr<FStartCaptureCommandArgs> Command = MakeShared<FStartCaptureCommandArgs>(MoveTemp(Slate), SlateTakeNumber, MoveTemp(Subject), MoveTemp(Scenario));
1557   Объявляет — bool Result = CurrentCaptureSource->GetIngester().ExecuteCommand(MoveTemp(Command));
1558   Если (!Result)
1560     Вызывает UE_LOGF(LogCaptureManager, Error, "Failed to start capture")
1563 Иначе
1565   Вызывает UE_LOGF(LogCaptureManager, Error, "Failed to start capture: Capture Source is not selected")
```

<a id="sym-480139"></a>

## SCaptureManagerWidget::StopCaptureConsoleHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1569 · function

```
void SCaptureManagerWidget::StopCaptureConsoleHandler()
```

AST · строки 1569–1573

```
1571 Объявляет — FFootageCaptureSource* CurrentCaptureSource = CaptureSourcesWidget->GetCurrentCaptureSource();
1572 Вызывает StopCaptureHandler(CurrentCaptureSource, true)
```

<a id="sym-480140"></a>

## SCaptureManagerWidget::StopCaptureHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1575 · function

```
void SCaptureManagerWidget::StopCaptureHandler(FFootageCaptureSource * InSource,bool bInShouldFetchTake)
```

AST · строки 1575–1592

```
1577 Объявляет — const FFootageCaptureSource* CurrentCaptureSource = CaptureSourcesWidget->GetCurrentCaptureSource();
1578 Если (InSource)
1580   Объявляет — TSharedPtr<FStopCaptureCommandArgs> Command = MakeShared<FStopCaptureCommandArgs>(bInShouldFetchTake);
1582   Объявляет — bool Result = InSource->GetIngester().ExecuteCommand(MoveTemp(Command));
1583   Если (!Result)
1585     Вызывает UE_LOGF(LogCaptureManager, Error, "Failed to stop capture")
1588 Иначе
1590   Вызывает UE_LOGF(LogCaptureManager, Error, "Failed to stop capture: Capture Source doesn't exist")
```

<a id="sym-480141"></a>

## SCaptureManagerWidget::RegenerateMenusAndToolbars

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1594 · function

```
void SCaptureManagerWidget::RegenerateMenusAndToolbars()
```

AST · строки 1594–1602

```
1596 Объявляет — bool bRegenerate = true;
1597 Вызывает ExtendToolBar(bRegenerate)
1599 Ветка препроцессора — #if !defined(HIDE_MAIN_MENU)
1600   Вызывает ExtendMenu(bRegenerate)
```

<a id="sym-480142"></a>

## SCaptureManagerWidget::OpenLiveLinkHub

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1604 · function

```
FReply SCaptureManagerWidget::OpenLiveLinkHub()
```

AST · строки 1604–1608

```
1606 Вызывает UE::LiveLinkHubLauncherUtils::OpenLiveLinkHub()
1607 Возвращает FReply::Handled()
```

<a id="sym-480143"></a>

## SCaptureManagerWidget::CanClose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1610 · function

```
bool SCaptureManagerWidget::CanClose()
```

AST · строки 1610–1637

```
1612 Объявляет — bool bCanClose = true;
1614 Если (FootageIngestWidget)
1616   Обновляет bCanClose операцией &= с FootageIngestWidget->CanClose()
1619 Если (CaptureSourcesWidget && bCanClose)
1621   Обновляет bCanClose операцией &= с CaptureSourcesWidget->CanClose()
1623   Если (bCanClose)
1625     Объявляет — TArray<TSharedPtr<FFootageCaptureSource>> CaptureSources = CaptureSourcesWidget->GetCaptureSources();
1626     Перебор — for (const TSharedPtr<FFootageCaptureSource>& CaptureSource : CaptureSources)
1628       Если (CaptureSource->bIsRecording)
1630         Вызывает StopCaptureHandler(CaptureSource.Get(), false)
1636 Возвращает bCanClose
```

<a id="sym-480144"></a>

## SCaptureManagerWidget::OnClose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1639 · function

```
void SCaptureManagerWidget::OnClose()
```

AST · строки 1639–1652

```
1641 Если (CaptureSourcesWidget)
1643   Вызывает CaptureSourcesWidget->OnClose()
1646 Если (FootageIngestWidget)
1648   Вызывает FootageIngestWidget->OnClose()
1651 Записывает в bIsInitialized значение false
```

<a id="sym-480145"></a>

## SCaptureManagerWidget::ToggleShowDevelopersContent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1654 · function

```
void SCaptureManagerWidget::ToggleShowDevelopersContent()
```

AST · строки 1654–1662

```
1656 Вызывает ensureMsgf(CaptureSourcesWidget, TEXT("Capture sources widget is nullptr"))
1658 Если (CaptureSourcesWidget)
1660   Вызывает CaptureSourcesWidget->ToggleShowDevelopersContent()
```

<a id="sym-480146"></a>

## SCaptureManagerWidget::IsShowingDevelopersContent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1664 · function

```
bool SCaptureManagerWidget::IsShowingDevelopersContent()
```

AST · строки 1664–1674

```
1666 Вызывает ensureMsgf(CaptureSourcesWidget, TEXT("Capture sources widget is nullptr"))
1668 Если (CaptureSourcesWidget)
1670   Возвращает CaptureSourcesWidget->IsShowingDevelopersContent()
1673 Возвращает false
```

<a id="sym-480147"></a>

## SCaptureManagerWidget::GetShowOtherDevelopersToolTip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1677 · function

```
FText SCaptureManagerWidget::GetShowOtherDevelopersToolTip() const
```

AST · строки 1677–1690

```
1679 Объявляет — const ECheckBoxState CheckBoxState = GetShowOtherDevelopersCheckState();
1681 Выбор ветви — switch (CheckBoxState)
1683   Ветка ECheckBoxState::Unchecked
1684     Возвращает OtherDevelopersFilterTooltipHidingText
1685   Ветка ECheckBoxState::Checked
1686     Возвращает OtherDevelopersFilterTooltipShowingText
1687   Ветка default
1687     Вызывает checkNoEntry()
1688     Возвращает FText::GetEmpty()
```

<a id="sym-480148"></a>

## SCaptureManagerWidget::OnShowOtherDevelopersCheckStateChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1692 · function

```
void SCaptureManagerWidget::OnShowOtherDevelopersCheckStateChanged(const ECheckBoxState InCheckBoxState)
```

AST · строки 1692–1700

```
1694 Вызывает ensureMsgf(CaptureSourcesWidget, TEXT("Capture sources widget is nullptr"))
1696 Если (CaptureSourcesWidget)
1698   Вызывает CaptureSourcesWidget->ToggleShowOtherDevelopersContent()
```

<a id="sym-480149"></a>

## SCaptureManagerWidget::GetShowOtherDevelopersCheckState

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureManagerWidget.cpp, строка 1702 · function

```
ECheckBoxState SCaptureManagerWidget::GetShowOtherDevelopersCheckState() const
```

AST · строки 1702–1714

```
1704 Вызывает ensureMsgf(CaptureSourcesWidget, TEXT("Capture sources widget is nullptr"))
1706 Объявляет — ECheckBoxState CheckBoxState = ECheckBoxState::Undetermined;
1708 Если (CaptureSourcesWidget)
1710   Записывает в CheckBoxState значение CaptureSourcesWidget->IsShowingOtherDevelopersContent() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
1713 Возвращает CheckBoxState
```

<a id="sym-480150"></a>

## FFootageCaptureSource::FFootageCaptureSource

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 40 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FFootageCaptureSource::FFootageCaptureSource(UE::MetaHuman::FIngesterParams InIngesterParams)
```

AST · строки 40–44

```
40 Инициализирует — : Ingester(MakeUnique<UE::MetaHuman::FIngester>(MoveTemp(InIngesterParams)))
43 Вызывает ensureAlways(Ingester)
```

<a id="sym-480151"></a>

## FFootageCaptureSource::GetIngester

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 46 · function

```
UE::MetaHuman::FIngester & FFootageCaptureSource::GetIngester()
```

Границы Ctags · строки 46–49

```
48 Возвращает *Ingester
```

<a id="sym-480152"></a>

## SFootageCaptureSourceRow::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 54 · function

```
SFootageCaptureSourceRow::SLATE_BEGIN_ARGS(SFootageCaptureSourceRow)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-480153"></a>

## SFootageCaptureSourceRow::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 55 · function

```
SFootageCaptureSourceRow::SLATE_ARGUMENT(TSharedPtr<FFootageCaptureSource>,Item)
```

Границы Ctags · строки 55–66

```
60 Если (!ensure(InItem.IsValid()))
62   Возвращает SNew(STableRow<TSharedPtr<FFootageCaptureSource>>, InOwnerTable)
65 Возвращает SNew(SFootageCaptureSourceRow, InOwnerTable).Item(InItem)
```

<a id="sym-480154"></a>

## SFootageCaptureSourceRow::Construct

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 68 · function

```
void SFootageCaptureSourceRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 68–102

```
70 Вызывает check(InArgs._Item.IsValid())
72 Вызывает STableRow::Construct( STableRow::FArguments() .Padding(2) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(0.0, 2.0, 5.0, 2.0)) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(GetBrushBasedOnType(InArgs._Item)) ] + SHorizontalBox::Slot() [ SNew(STextBlock) .Text(InArgs._Item->Name) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0) [ SNew(SImage) .Image(this, &SFootageCaptureSourceRow::GetConnectedIndicatorBrush, InArgs._Item) .ToolTipText(this, &SFootageCaptureSourceRow::GetConnectedIndicatorTooltipText, InArgs._Item) ] ], InOwnerTable )
```

<a id="sym-480155"></a>

## SFootageCaptureSourceRow::GetBrushBasedOnType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 106 · function

```
const FSlateBrush * SFootageCaptureSourceRow::GetBrushBasedOnType(TSharedPtr<FFootageCaptureSource> InItem) const
```

AST · строки 106–124

```
108 Если (InItem.IsValid())
110   Выбор ветви — switch (InItem->GetIngester().GetCaptureSourceType())
112     Ветка EMetaHumanCaptureSourceType::LiveLinkFaceConnection
113       Возвращает FMetaHumanFootageRetrievalWindowStyle::Get().GetBrush("CaptureManager.DeviceTypeiPhone")
114     Ветка EMetaHumanCaptureSourceType::LiveLinkFaceArchives
115       Возвращает FMetaHumanFootageRetrievalWindowStyle::Get().GetBrush("CaptureManager.DeviceTypeiPhoneArchive")
116     Ветка EMetaHumanCaptureSourceType::HMCArchives
117       Возвращает FMetaHumanFootageRetrievalWindowStyle::Get().GetBrush("CaptureManager.DeviceTypeHMC")
118     Ветка default
119       Возвращает FMetaHumanFootageRetrievalWindowStyle::Get().GetBrush("CaptureManager.DeviceTypeUnknown")
123 Возвращает nullptr
```

<a id="sym-480156"></a>

## SFootageCaptureSourceRow::GetConnectedIndicatorBrush

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 126 · function

```
const FSlateBrush * SFootageCaptureSourceRow::GetConnectedIndicatorBrush(TSharedPtr<FFootageCaptureSource> InItem) const
```

AST · строки 126–143

```
128 Если (InItem.IsValid())
130   Если (InItem->Status == EFootageCaptureSourceStatus::Online)
132     Если (InItem->bIsRecording)
134       Возвращает FMetaHumanFootageRetrievalWindowStyle::Get().GetBrush("CaptureManager.StartCapture")
136     Иначе
138       Возвращает FMetaHumanFootageRetrievalWindowStyle::Get().GetBrush("CaptureManager.DeviceOnline")
142 Возвращает FMetaHumanFootageRetrievalWindowStyle::Get().GetBrush("CaptureManager.DeviceOffline")
```

<a id="sym-480157"></a>

## SFootageCaptureSourceRow::GetConnectedIndicatorTooltipText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 145 · function

```
FText SFootageCaptureSourceRow::GetConnectedIndicatorTooltipText(TSharedPtr<FFootageCaptureSource> InItem) const
```

AST · строки 145–155

```
147 Если (InItem.IsValid())
149   Если (InItem->Status == EFootageCaptureSourceStatus::Online)
151     Возвращает LOCTEXT("CaptureManagerDeviceOnlineTooltip", "This Capture Source is online")
154 Возвращает LOCTEXT("CaptureManagerDeviceOfflineTooltip", "This Capture Source is offline")
```

<a id="sym-480158"></a>

## SCaptureSourcesWidget::SCaptureSourcesWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 158 · function

```
SCaptureSourcesWidget::SCaptureSourcesWidget()
```

AST · строки 158–161

```
158 Инициализирует — : DevelopersContentFilter(UE::MetaHuman::EDevelopersContentVisibility::NotVisible, UE::MetaHuman::EOtherDevelopersContentVisibility::NotVisible)
160 Пустое тело функции.
```

<a id="sym-480159"></a>

## SCaptureSourcesWidget::~SCaptureSourcesWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 163 · prototype

```
SCaptureSourcesWidget::~SCaptureSourcesWidget()
```

Явное объявление · строки 163–163

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-480160"></a>

## SCaptureSourcesWidget::Construct

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 165 · function

```
void SCaptureSourcesWidget::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 165–287

```
167 Записывает в OwnerTab значение InArgs._OwnerTab
168 Записывает в OnCurrentCaptureSourceChangedDelegate значение InArgs._OnCurrentCaptureSourceChanged
169 Записывает в OnCaptureSourcesChangedDelegate значение InArgs._OnCaptureSourcesChanged
170 Записывает в OnCaptureSourceUpdatedDelegate значение InArgs._OnCaptureSourceUpdated
171 Записывает в OnCaptureSourceFinishedImportingTakesDelegate значение InArgs._OnCaptureSourceFinishedImportingTakes
176 Операция — ChildSlot [ SNew(SVerticalBox) // Main pane + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f) [ #ifdef INGEST_UNIMPLEMENTED_UI SNew(SSplitter) .PhysicalSplitterHandleSize(2.0f) + SSplitter::Slot() .Value(0.15f) [ SNew(SBox) .Padding(FMargin(4.f)) [ SNew(SBorder) .Padding(FMargin(0)) .BorderImage(FAppStyle::GetBrush("Brushes.Recessed")) [ SNew(SSplitter) .Clipping(EWidgetClipping::ClipToBounds) .PhysicalSplitterHandleSize(2.0f) .HitDetectionSplitterHandleSize(8.0f) .Orientation(EOrientation::Orient_Vertical) .MinimumSlotHeight(26.0f) + SSplitter::Slot() .SizeRule_Lambda([this]() { return CaptureSourcesArea->IsExpanded() ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent; }) .Value(0.5f) [ SAssignNew(CaptureSourcesArea, SExpandableArea) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header")) .BodyBorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .HeaderPadding(FMargin(4.0f, 2.0f)) .Padding(0) .AllowAnimatedTransition(false) .HeaderContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("CaptureSourcesHeader", "Capture Sources")) .TextStyle(FAppStyle::Get(), "ButtonText") .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] ] .BodyContent() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) [ #endif // INGEST_UNIMPLEMENTED_UI SAssignNew(SourceListView, SListView<TSharedPtr<FFootageCaptureSource>>) .ScrollbarVisibility( EVisibility::Visible) .ListItemsSource(&FilteredCaptureSources) .SelectionMode(ESelectionMode::SingleToggle) .ClearSelectionOnClick(true) .OnGenerateRow_Static(&SFootageCaptureSourceRow::BuildRow) .OnSelectionChanged(this, &SCaptureSourcesWidget::OnCurrentCaptureSourceChanged) #ifdef INGEST_UNIMPLEMENTED_UI ] ] ] + SSplitter::Slot() .SizeRule_Lambda([this]() { return DeviceContentsArea->IsExpanded() ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent; }) .Value(0.5f) [ SAssignNew(DeviceContentsArea, SExpandableArea) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Header")) .BodyBorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .HeaderPadding(FMargin(4.0f, 2.0f)) .Padding(0) .AllowAnimatedTransition(false) .HeaderContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("DeviceContentsHeader", "Device Contents")) .TextStyle(FAppStyle::Get(), "ButtonText") .Font(FAppStyle::Get().GetFontStyle("NormalFontBold")) ] ] .BodyContent() [ SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) [ SAssignNew(FolderTreeView, STreeView<TSharedPtr<FFootageFolderTreeItem>>) .TreeItemsSource(&FolderTreeItemList) ] ] ] ] ] ] #endif //INGEST_UNIMPLEMENTED_UI ] ]
285 Вызывает LoadCaptureSourceFilterFromSettings()
286 Вызывает InitCaptureSourceList()
```

<a id="sym-480161"></a>

## SCaptureSourcesWidget::Construct::__anon6c95c7c40102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 206 · function

```
SCaptureSourcesWidget::Construct::__anon6c95c7c40102()
```

Лямбда AST · строки 206–206

```
206 Захват лямбды — [this]
206 Возвращает CaptureSourcesArea->IsExpanded() ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent
```

<a id="sym-480162"></a>

## SCaptureSourcesWidget::Construct::__anon6c95c7c40202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 245 · function

```
SCaptureSourcesWidget::Construct::__anon6c95c7c40202()
```

Лямбда AST · строки 245–245

```
245 Захват лямбды — [this]
245 Возвращает DeviceContentsArea->IsExpanded() ? SSplitter::ESizeRule::FractionOfParent : SSplitter::ESizeRule::SizeToContent
```

<a id="sym-480163"></a>

## SCaptureSourcesWidget::InitCaptureSourceList

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 289 · function

```
void SCaptureSourcesWidget::InitCaptureSourceList()
```

AST · строки 289–312

```
291 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
292 Объявляет — TArray<FAssetData> AssetData;
293 Объявляет — const UClass* Class = UMetaHumanCaptureSource::StaticClass();
294 Вызывает AssetRegistryModule.Get().GetAssetsByClass(FTopLevelAssetPath(Class->GetPathName()), AssetData)
297 Вызывает AssetRegistryModule.Get().OnAssetAdded().AddSP(this, &SCaptureSourcesWidget::OnAssetAdded)
298 Вызывает AssetRegistryModule.Get().OnAssetRemoved().AddSP(this, &SCaptureSourcesWidget::OnAssetRemoved)
299 Вызывает AssetRegistryModule.Get().OnAssetRenamed().AddSP(this, &SCaptureSourcesWidget::OnAssetRenamed)
300 Вызывает AssetRegistryModule.Get().OnAssetUpdated().AddSP(this, &SCaptureSourcesWidget::OnAssetUpdated)
302 Вызывает FCoreUObjectDelegates::OnPackageReloaded.AddSP(this, &SCaptureSourcesWidget::OnAssetReload)
303 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddSP(this, &SCaptureSourcesWidget::OnCaptureSourcePropertyEvent)
305 Вызывает LoadCaptureSources(AssetData)
```

<a id="sym-480164"></a>

## SCaptureSourcesWidget::LoadCaptureSources

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 314 · function

```
void SCaptureSourcesWidget::LoadCaptureSources(const TArray<FAssetData> & InAssetDataCollection)
```

AST · строки 314–346

```
316 Объявляет — using namespace UE::MetaHuman;
318 Перебор — for (const FAssetData& AssetData : InAssetDataCollection)
320   Если (UMetaHumanCaptureSource* Asset = Cast<UMetaHumanCaptureSource>(AssetData.GetAsset()))
322     Объявляет — TSharedPtr<FFootageCaptureSource> Src = MakeShared<FFootageCaptureSource>( FIngesterParams( Asset->CaptureSourceType, Asset->StoragePath, Asset->DeviceIpAddress, Asset->DeviceControlPort, Asset->ShouldCompressDepthFiles, Asset->CopyImagesToProject, Asset->MinDistance, Asset->MaxDistance, Asset->DepthPrecision, Asset->DepthResolution ) );
337     Записывает в Src->Name значение FText::FromString(AssetData.GetAsset()->GetName())
338     Записывает в Src->Status значение EFootageCaptureSourceStatus::Closed
339     Записывает в Src->PackageName значение AssetData.PackageName
341     Вызывает CaptureSources.Emplace(Src)
345 Вызывает FilterCaptureSourceList()
```

<a id="sym-480165"></a>

## SCaptureSourcesWidget::OnAssetAdded

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 348 · function

```
void SCaptureSourcesWidget::OnAssetAdded(const FAssetData & InAssetData)
```

AST · строки 348–395

```
350 Объявляет — using namespace UE::MetaHuman;
352 Если (InAssetData.IsInstanceOf(UMetaHumanCaptureSource::StaticClass()))
355   Цикл — for (int32 SourceIndex = 0; SourceIndex < CaptureSources.Num(); ++SourceIndex)
357     Если (CaptureSources[SourceIndex]->PackageName == InAssetData.PackageName)
359       Завершает вызов без значения
363   Если (UMetaHumanCaptureSource* Asset = Cast<UMetaHumanCaptureSource>(InAssetData.GetAsset()))
365     Объявляет — TSharedPtr<FFootageCaptureSource> Src = MakeShared<FFootageCaptureSource>( FIngesterParams( Asset->CaptureSourceType, Asset->StoragePath, Asset->DeviceIpAddress, Asset->DeviceControlPort, Asset->ShouldCompressDepthFiles, Asset->CopyImagesToProject, Asset->MinDistance, Asset->MaxDistance, Asset->DepthPrecision, Asset->DepthResolution ) );
380     Записывает в Src->Name значение FText::FromString(InAssetData.GetAsset()->GetName())
381     Записывает в Src->Status значение EFootageCaptureSourceStatus::Closed
382     Записывает в Src->PackageName значение InAssetData.PackageName
384     Вызывает CaptureSources.Emplace(Src)
385     Вызывает OnCaptureSourcesChangedDelegate.ExecuteIfBound(CaptureSources)
389     Вызывает Src->GetIngester().Startup()
390     Вызывает Src->GetIngester().OnGetTakesFinishedDelegate.AddSP(this, &SCaptureSourcesWidget::OnCaptureSourceFinishedImportingTakes, Src)
392     Вызывает FilterCaptureSourceList()
```

<a id="sym-480166"></a>

## SCaptureSourcesWidget::OnAssetRemoved

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 397 · function

```
void SCaptureSourcesWidget::OnAssetRemoved(const FAssetData & InAssetData)
```

AST · строки 397–423

```
399 Если (InAssetData.IsInstanceOf(UMetaHumanCaptureSource::StaticClass()))
401   Цикл — for (int32 Index = 0; Index < CaptureSources.Num(); ++Index)
404     Если (InAssetData.PackageName == CaptureSources[Index]->PackageName)
406       Объявляет — TSharedPtr<FFootageCaptureSource> DeletedSrc = CaptureSources[Index];
407       Вызывает CaptureSources.RemoveAt(Index)
409       Если (DeletedSrc == CurrentCaptureSource)
411         Записывает в CurrentCaptureSource значение nullptr
414       Выходит из ближайшего цикла или switch — break;
420   Вызывает FilterCaptureSourceList()
421   Вызывает OnCaptureSourcesChangedDelegate.ExecuteIfBound(CaptureSources)
```

<a id="sym-480167"></a>

## SCaptureSourcesWidget::OnAssetRenamed

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 425 · function

```
void SCaptureSourcesWidget::OnAssetRenamed(const FAssetData & InAssetData,const FString & InOldObjectPath)
```

AST · строки 425–448

```
432 Если (InAssetData.IsInstanceOf(UMetaHumanCaptureSource::StaticClass()))
434   Цикл — for (int32 Index = 0; Index < CaptureSources.Num(); Index++)
436     Если (CaptureSources[Index]->PackageName == InAssetData.PackageName)
438       Записывает в CaptureSources[Index]->Name значение FText::FromString(InAssetData.GetAsset()->GetName())
442   Вызывает FilterCaptureSourceList()
446   Вызывает OnCaptureSourcesChangedDelegate.ExecuteIfBound(CaptureSources)
```

<a id="sym-480168"></a>

## SCaptureSourcesWidget::OnAssetUpdated

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 451 · function

```
void SCaptureSourcesWidget::OnAssetUpdated(const FAssetData & InAssetData)
```

AST · строки 451–490

```
453 Объявляет — using namespace UE::MetaHuman;
455 Если (InAssetData.IsInstanceOf(UMetaHumanCaptureSource::StaticClass()))
457   Перебор — for (const TSharedPtr<FFootageCaptureSource>& CaptureSource : CaptureSources)
459     Если (InAssetData.PackageName == CaptureSource->PackageName)
461       Если (UMetaHumanCaptureSource* Asset = Cast<UMetaHumanCaptureSource>(InAssetData.GetAsset()))
463         Вызывает CaptureSource->GetIngester().SetParams( FIngesterParams( Asset->CaptureSourceType, Asset->StoragePath, Asset->DeviceIpAddress, Asset->DeviceControlPort, Asset->ShouldCompressDepthFiles, Asset->CopyImagesToProject, Asset->MinDistance, Asset->MaxDistance, Asset->DepthPrecision, Asset->DepthResolution ) )
478         Вызывает OnCaptureSourcesChangedDelegate.ExecuteIfBound(CaptureSources)
482         Вызывает CaptureSource->GetIngester().Startup()
483         Выходит из ближайшего цикла или switch — break;
488   Вызывает FilterCaptureSourceList()
```

<a id="sym-480169"></a>

## SCaptureSourcesWidget::OnAssetReload

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 492 · function

```
void SCaptureSourcesWidget::OnAssetReload(EPackageReloadPhase InPhase,FPackageReloadedEvent * InPackageEvent)
```

AST · строки 492–563

```
494 Объявляет — using namespace UE::MetaHuman;
496 Если (InPhase == EPackageReloadPhase::PostPackageFixup)
498   Объявляет — const UPackage* OldPackage = InPackageEvent->GetOldPackage();
499   Если (!OldPackage)
501     Завершает вызов без значения
504   Объявляет — UObject* OldAsset = OldPackage->FindAssetInPackage();
506   Если (OldAsset && UMetaHumanCaptureSource::StaticClass()->IsChildOf(OldAsset->GetClass()))
509     Объявляет — bool bShouldUpdate = false;
511     Перебор — for (TSharedPtr<FFootageCaptureSource> Src : CaptureSources)
513       Если (Src->Name.ToString() == OldAsset->GetName())
515         Объявляет — const UPackage* NewPackage = InPackageEvent->GetNewPackage();
517         Если (UMetaHumanCaptureSource* Asset = Cast<UMetaHumanCaptureSource>(NewPackage->FindAssetInPackage()))
519           Вызывает Src->GetIngester().SetParams( FIngesterParams( Asset->CaptureSourceType, Asset->StoragePath, Asset->DeviceIpAddress, Asset->DeviceControlPort, Asset->ShouldCompressDepthFiles, Asset->CopyImagesToProject, Asset->MinDistance, Asset->MaxDistance, Asset->DepthPrecision, Asset->DepthResolution ) )
535         Записывает в Src->Status значение EFootageCaptureSourceStatus::Closed
536         Записывает в Src->bIsRecording значение false
538         Вызывает OnCaptureSourceUpdatedDelegate.ExecuteIfBound(Src)
540         Вызывает Src->GetIngester().Startup()
541         Вызывает Src->GetIngester().OnGetTakesFinishedDelegate.AddSP(this, &SCaptureSourcesWidget::OnCaptureSourceFinishedImportingTakes, Src)
543         Записывает в bShouldUpdate значение true
545         Если (CurrentCaptureSource == Src)
547           Записывает в CurrentCaptureSource значение nullptr
552     Если (bShouldUpdate)
554       Если (!CurrentCaptureSource)
556         Вызывает SourceListView->ClearSelection()
559       Вызывает FilterCaptureSourceList()
```

<a id="sym-480170"></a>

## SCaptureSourcesWidget::OnCaptureSourcePropertyEvent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 565 · function

```
void SCaptureSourcesWidget::OnCaptureSourcePropertyEvent(UObject * InObject,FPropertyChangedEvent & InEvent)
```

AST · строки 565–634

```
567 Объявляет — using namespace UE::MetaHuman;
569 Если (!UMetaHumanCaptureSource::StaticClass()->IsChildOf(InObject->GetClass()))
571   Завершает вызов без значения
574 Если (InEvent.ChangeType != EPropertyChangeType::ValueSet)
577   Завершает вызов без значения
580 Объявляет — TSharedPtr<FFootageCaptureSource> FoundSrc = nullptr;
581 Перебор — for (TSharedPtr<FFootageCaptureSource> Src : CaptureSources)
583   Если (Src->Name.ToString() == InObject->GetName())
585     Записывает в FoundSrc значение Src
586     Выходит из ближайшего цикла или switch — break;
590 Если (!FoundSrc.IsValid())
592   Завершает вызов без значения
595 Вызывает FoundSrc->GetIngester().Shutdown()
597 Записывает в FoundSrc->Status значение EFootageCaptureSourceStatus::Closed
598 Записывает в FoundSrc->bIsRecording значение false
600 Вызывает FoundSrc->GetIngester().UnsubscribeAll()
602 Если (UMetaHumanCaptureSource* MetaHumanCaptureSource = Cast<UMetaHumanCaptureSource>(InObject))
604   Вызывает FoundSrc->GetIngester().SetParams( FIngesterParams( MetaHumanCaptureSource->CaptureSourceType, MetaHumanCaptureSource->StoragePath, MetaHumanCaptureSource->DeviceIpAddress, MetaHumanCaptureSource->DeviceControlPort, MetaHumanCaptureSource->ShouldCompressDepthFiles, MetaHumanCaptureSource->CopyImagesToProject, MetaHumanCaptureSource->MinDistance, MetaHumanCaptureSource->MaxDistance, MetaHumanCaptureSource->DepthPrecision, MetaHumanCaptureSource->DepthResolution ) )
620 Вызывает OnCaptureSourceUpdatedDelegate.ExecuteIfBound(FoundSrc)
622 Вызывает FoundSrc->GetIngester().Startup()
623 Вызывает FoundSrc->GetIngester().OnGetTakesFinishedDelegate.AddSP(this, &SCaptureSourcesWidget::OnCaptureSourceFinishedImportingTakes, FoundSrc)
625 Если (CurrentCaptureSource == FoundSrc)
627   Вызывает SourceListView->ClearSelection()
630 Если (InEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(UMetaHumanCaptureSource, CaptureSourceType))
632   Вызывает SourceListView->RebuildList()
```

<a id="sym-480171"></a>

## SCaptureSourcesWidget::IsCurrentCaptureSourceAssetValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 636 · function

```
bool SCaptureSourcesWidget::IsCurrentCaptureSourceAssetValid() const
```

Возвращает результат CurrentCaptureSource.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 636–639

```
638 Возвращает CurrentCaptureSource.IsValid()
```

<a id="sym-480172"></a>

## SCaptureSourcesWidget::Tick

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 641 · function

```
void SCaptureSourcesWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление SCompoundWidget::Tick с аргументами AllottedGeometry, InCurrentTime, InDeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 641–644

```
643 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-480173"></a>

## SCaptureSourcesWidget::OnCurrentCaptureSourceChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 646 · function

```
void SCaptureSourcesWidget::OnCurrentCaptureSourceChanged(TSharedPtr<FFootageCaptureSource> InCaptureSource,ESelectInfo::Type InSelectInfo)
```

AST · строки 646–657

```
648 Записывает в CurrentCaptureSource значение InCaptureSource
650 Если (CurrentCaptureSource.IsValid() && CurrentCaptureSource->TakeItems.Num() == 0)
652   Вызывает RefreshCurrentCaptureSource()
656 Вызывает OnCurrentCaptureSourceChangedDelegate.ExecuteIfBound(InCaptureSource, InSelectInfo)
```

<a id="sym-480174"></a>

## SCaptureSourcesWidget::OnCaptureSourceFinishedImportingTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 659 · function

```
void SCaptureSourcesWidget::OnCaptureSourceFinishedImportingTakes(const TArray<FMetaHumanTake> & InTakes,TSharedPtr<FFootageCaptureSource> InCaptureSource)
```

Передаёт управление OnCaptureSourceFinishedImportingTakesDelegate.ExecuteIfBound с аргументами InTakes, InCaptureSource. Сам вызов записан как отдельная инструкция.

AST · строки 659–664

```
662 Вызывает OnCaptureSourceFinishedImportingTakesDelegate.ExecuteIfBound(InTakes, InCaptureSource)
```

<a id="sym-480175"></a>

## SCaptureSourcesWidget::GetOrCreateCaptureData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 666 · function

```
UFootageCaptureData * SCaptureSourcesWidget::GetOrCreateCaptureData(const FString & InTargetIngestPath,const FString & InAssetName) const
```

AST · строки 666–684

```
668 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>(TEXT("AssetTools")).Get();
669 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
671 Объявляет — const FString AssetPackagePath = InTargetIngestPath / InAssetName;
673 Объявляет — TArray<FAssetData> AssetData;
674 Вызывает AssetRegistry.GetAssetsByPackageName(FName{ *AssetPackagePath }, AssetData)
676 Если (!AssetData.IsEmpty())
678   Возвращает Cast<UFootageCaptureData>(AssetData[0].GetAsset())
680 Иначе
682   Возвращает Cast<UFootageCaptureData>(AssetTools.CreateAsset(InAssetName, InTargetIngestPath, UFootageCaptureData::StaticClass(), nullptr))
```

<a id="sym-480176"></a>

## SCaptureSourcesWidget::OnTargetFolderAssetPathChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 686 · function

```
void SCaptureSourcesWidget::OnTargetFolderAssetPathChanged(FText InTargetFolderAssetPath)
```

Выполняет присваивание this->TargetFolderAssetPath из InTargetFolderAssetPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 686–689

```
688 Записывает в this->TargetFolderAssetPath значение InTargetFolderAssetPath
```

<a id="sym-480177"></a>

## SCaptureSourcesWidget::StartCaptureSources

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 691 · function

```
void SCaptureSourcesWidget::StartCaptureSources()
```

AST · строки 691–698

```
693 Перебор — for (TSharedPtr<FFootageCaptureSource> Src : CaptureSources)
695   Вызывает Src->GetIngester().Startup()
696   Вызывает Src->GetIngester().OnGetTakesFinishedDelegate.AddSP(this, &SCaptureSourcesWidget::OnCaptureSourceFinishedImportingTakes, Src)
```

<a id="sym-480178"></a>

## SCaptureSourcesWidget::RefreshCurrentCaptureSource

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 700 · function

```
void SCaptureSourcesWidget::RefreshCurrentCaptureSource() const
```

AST · строки 700–715

```
702 Объявляет — using namespace UE::MetaHuman;
704 Если (CurrentCaptureSource.IsValid() && CurrentCaptureSource->Status == EFootageCaptureSourceStatus::Online)
706   Если (CurrentCaptureSource->GetIngester().CanStartup())
708     Вызывает CurrentCaptureSource->GetIngester().Refresh(FIngester::FRefreshCallback())
710   Иначе
712     Вызывает UE_LOGF(LogCaptureManager, Error, "Could not start up Capture Source '%ls'", *CurrentCaptureSource->Name.ToString())
```

<a id="sym-480179"></a>

## SCaptureSourcesWidget::GetCurrentCaptureSource

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 717 · function

```
const FFootageCaptureSource * SCaptureSourcesWidget::GetCurrentCaptureSource() const
```

Возвращает результат CurrentCaptureSource.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 717–720

```
719 Возвращает CurrentCaptureSource.Get()
```

<a id="sym-480180"></a>

## SCaptureSourcesWidget::GetCurrentCaptureSource

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 722 · function

```
FFootageCaptureSource * SCaptureSourcesWidget::GetCurrentCaptureSource()
```

AST · строки 722–725

```
724 Возвращает const_cast<FFootageCaptureSource*>(const_cast<const SCaptureSourcesWidget*>(this)->GetCurrentCaptureSource())
```

<a id="sym-480181"></a>

## SCaptureSourcesWidget::CanClose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 727 · function

```
bool SCaptureSourcesWidget::CanClose()
```

AST · строки 727–768

```
729 Объявляет — bool bIsRecording = false;
731 Объявляет — TArray<FString> CaptureSourceNames;
732 Перебор — for (TSharedPtr<FFootageCaptureSource>& CaptureSource : CaptureSources)
734   Если (CaptureSource->bIsRecording)
736     Вызывает CaptureSourceNames.Add(CaptureSource->Name.ToString())
739   Обновляет bIsRecording операцией |= с CaptureSource->bIsRecording
742 Если (bIsRecording)
744   Объявляет — FTextBuilder TextBuilder;
746   Вызывает TextBuilder.AppendLine(LOCTEXT("CaptureSourcesIsRecordingDialog_Text", "Some of the sources are still recording and will be stopped."))
747   Вызывает TextBuilder.AppendLine()
749   Вызывает TextBuilder.AppendLine(LOCTEXT("CaptureSourcesIsRecordingDialog_Takes", "Sources that are recording:"))
750   Вызывает TextBuilder.Indent()
752   Перебор — for (const FString& CaptureSourceName : CaptureSourceNames)
754     Вызывает TextBuilder.AppendLine(CaptureSourceName)
757   Вызывает TextBuilder.Unindent()
758   Вызывает TextBuilder.AppendLine()
759   Вызывает TextBuilder.AppendLine(LOCTEXT("CaptureSourcesIsRecordingDialog_Question", "Are you sure you want to continue?"))
761   Объявляет — EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgType::YesNo, TextBuilder.ToText());
764   Возвращает Response == EAppReturnType::Yes
767 Возвращает true
```

<a id="sym-480182"></a>

## SCaptureSourcesWidget::OnClose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 770 · function

```
void SCaptureSourcesWidget::OnClose()
```

AST · строки 770–789

```
772 Перебор — for (TSharedPtr<FFootageCaptureSource>& CaptureSource : CaptureSources)
774   Если (CaptureSource.IsValid())
776     Вызывает CaptureSource->GetIngester().Shutdown()
780 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
782 Вызывает AssetRegistryModule.Get().OnAssetAdded().RemoveAll(this)
783 Вызывает AssetRegistryModule.Get().OnAssetRemoved().RemoveAll(this)
784 Вызывает AssetRegistryModule.Get().OnAssetRenamed().RemoveAll(this)
785 Вызывает AssetRegistryModule.Get().OnAssetUpdated().RemoveAll(this)
787 Вызывает FCoreUObjectDelegates::OnPackageReloaded.RemoveAll(this)
788 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
```

<a id="sym-480183"></a>

## SCaptureSourcesWidget::IsShowingDevelopersContent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 791 · function

```
bool SCaptureSourcesWidget::IsShowingDevelopersContent() const
```

AST · строки 791–794

```
793 Возвращает DevelopersContentFilter.GetDevelopersContentVisibility() == UE::MetaHuman::EDevelopersContentVisibility::Visible
```

<a id="sym-480184"></a>

## SCaptureSourcesWidget::IsShowingOtherDevelopersContent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 796 · function

```
bool SCaptureSourcesWidget::IsShowingOtherDevelopersContent() const
```

AST · строки 796–799

```
798 Возвращает DevelopersContentFilter.GetOtherDevelopersContentVisibility() == UE::MetaHuman::EOtherDevelopersContentVisibility::Visible
```

<a id="sym-480185"></a>

## SCaptureSourcesWidget::ToggleShowDevelopersContent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 801 · function

```
void SCaptureSourcesWidget::ToggleShowDevelopersContent()
```

AST · строки 801–806

```
803 Вызывает ToggleCaptureSourceFilterDevelopersContent()
804 Вызывает UpdateCaptureSourceFilterSettings()
805 Вызывает FilterCaptureSourceList()
```

<a id="sym-480186"></a>

## SCaptureSourcesWidget::ToggleShowOtherDevelopersContent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 808 · function

```
void SCaptureSourcesWidget::ToggleShowOtherDevelopersContent()
```

AST · строки 808–813

```
810 Вызывает ToggleCaptureSourceFilterShowOtherDevelopersContent()
811 Вызывает UpdateCaptureSourceFilterSettings()
812 Вызывает FilterCaptureSourceList()
```

<a id="sym-480187"></a>

## SCaptureSourcesWidget::UpdateCaptureSourceFilterSettings

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 815 · function

```
void SCaptureSourcesWidget::UpdateCaptureSourceFilterSettings()
```

AST · строки 815–831

```
817 Объявляет — using namespace UE::MetaHuman;
819 Объявляет — TObjectPtr<UMetaHumanEditorSettings> MetaHumanEditorSettings = GetMutableDefault<UMetaHumanEditorSettings>();
821 Если (MetaHumanEditorSettings)
823   Записывает в MetaHumanEditorSettings->bShowDevelopersContent значение DevelopersContentFilter.GetDevelopersContentVisibility() == EDevelopersContentVisibility::Visible
824   Записывает в MetaHumanEditorSettings->bShowOtherDevelopersContent значение DevelopersContentFilter.GetOtherDevelopersContentVisibility() == EOtherDevelopersContentVisibility::Visible
825   Вызывает MetaHumanEditorSettings->SaveConfig()
827 Иначе
829   Вызывает ensureMsgf(false, TEXT("Could not find the metahuman editor settings, unable to save capture source filter settings"))
```

<a id="sym-480188"></a>

## SCaptureSourcesWidget::LoadCaptureSourceFilterFromSettings

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 833 · function

```
void SCaptureSourcesWidget::LoadCaptureSourceFilterFromSettings()
```

AST · строки 833–850

```
835 Объявляет — using namespace UE::MetaHuman;
837 Объявляет — TObjectPtr<UMetaHumanEditorSettings> MetaHumanEditorSettings = GetMutableDefault<UMetaHumanEditorSettings>();
839 Если (MetaHumanEditorSettings)
841   Объявляет — const EDevelopersContentVisibility DevelopersContentVisibility = MetaHumanEditorSettings->bShowDevelopersContent ? EDevelopersContentVisibility::Visible : EDevelopersContentVisibility::NotVisible;
842   Объявляет — const EOtherDevelopersContentVisibility OtherDevelopersContentVisibility = MetaHumanEditorSettings->bShowOtherDevelopersContent ? EOtherDevelopersContentVisibility::Visible : EOtherDevelopersContentVisibility::NotVisible;
843   Записывает в DevelopersContentFilter значение FDevelopersContentFilter(DevelopersContentVisibility, OtherDevelopersContentVisibility)
845 Иначе
847   Вызывает ensureMsgf(false, TEXT("Could not find the MetaHuman editor settings, default capture source filter settings will be used"))
848   Записывает в DevelopersContentFilter значение FDevelopersContentFilter(EDevelopersContentVisibility::NotVisible, EOtherDevelopersContentVisibility::NotVisible)
```

<a id="sym-480189"></a>

## SCaptureSourcesWidget::ToggleCaptureSourceFilterDevelopersContent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 852 · function

```
void SCaptureSourcesWidget::ToggleCaptureSourceFilterDevelopersContent()
```

AST · строки 852–866

```
854 Объявляет — using namespace UE::MetaHuman;
856 Объявляет — const EOtherDevelopersContentVisibility OtherDevelopersContentVisibility = DevelopersContentFilter.GetOtherDevelopersContentVisibility();
858 Если (DevelopersContentFilter.GetDevelopersContentVisibility() == EDevelopersContentVisibility::Visible)
860   Записывает в DevelopersContentFilter значение FDevelopersContentFilter(EDevelopersContentVisibility::NotVisible, OtherDevelopersContentVisibility)
862 Иначе
864   Записывает в DevelopersContentFilter значение FDevelopersContentFilter(EDevelopersContentVisibility::Visible, OtherDevelopersContentVisibility)
```

<a id="sym-480190"></a>

## SCaptureSourcesWidget::ToggleCaptureSourceFilterShowOtherDevelopersContent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 868 · function

```
void SCaptureSourcesWidget::ToggleCaptureSourceFilterShowOtherDevelopersContent()
```

AST · строки 868–882

```
870 Объявляет — using namespace UE::MetaHuman;
872 Объявляет — const EDevelopersContentVisibility DevelopersContentVisibility = DevelopersContentFilter.GetDevelopersContentVisibility();
874 Если (DevelopersContentFilter.GetOtherDevelopersContentVisibility() == EOtherDevelopersContentVisibility::Visible)
876   Записывает в DevelopersContentFilter значение FDevelopersContentFilter(DevelopersContentVisibility, EOtherDevelopersContentVisibility::NotVisible)
878 Иначе
880   Записывает в DevelopersContentFilter значение FDevelopersContentFilter(DevelopersContentVisibility, EOtherDevelopersContentVisibility::Visible)
```

<a id="sym-480191"></a>

## SCaptureSourcesWidget::FilterCaptureSourceList

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 884 · function

```
void SCaptureSourcesWidget::FilterCaptureSourceList()
```

AST · строки 884–916

```
886 Вызывает FilteredCaptureSources.Empty()
888 Перебор — for (const TSharedPtr<FFootageCaptureSource>& FootageCaptureSource : CaptureSources)
890   Если (FootageCaptureSource)
892     Если (DevelopersContentFilter.PassesFilter(*FootageCaptureSource->PackageName.ToString()))
894       Вызывает FilteredCaptureSources.Emplace(FootageCaptureSource)
900 Вызывает FilteredCaptureSources.Sort( [](const TSharedPtr<const FFootageCaptureSource>& Left, const TSharedPtr<const FFootageCaptureSource>& Right) { checkf(Left, TEXT("Filtered capture sources can not be sorted, 'Left' is nullptr")); checkf(Right, TEXT("Filtered capture sources can not be sorted, 'Right' is nullptr")); return Left->Name.CompareTo(Right->Name) < 0; } )
910 Вызывает ensureMsgf(SourceListView, TEXT("Capture source list view is nullptr"))
912 Если (SourceListView)
914   Вызывает SourceListView->RebuildList()
```

<a id="sym-480192"></a>

## SCaptureSourcesWidget::FilterCaptureSourceList::__anon6c95c7c40302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/CaptureSourcesWidget.cpp, строка 902 · function

```
SCaptureSourcesWidget::FilterCaptureSourceList::__anon6c95c7c40302(const TSharedPtr<const FFootageCaptureSource>& Left, const TSharedPtr<const FFootageCaptureSource>& Right)
```

Лямбда AST · строки 902–907

```
901 Захват лямбды — []
903 Вызывает checkf(Left, TEXT("Filtered capture sources can not be sorted, 'Left' is nullptr"))
904 Вызывает checkf(Right, TEXT("Filtered capture sources can not be sorted, 'Right' is nullptr"))
906 Возвращает Left->Name.CompareTo(Right->Name) < 0
```

<a id="sym-480193"></a>

## UE::MetaHuman::FDevelopersContentFilter::FDevelopersContentFilter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/DevelopersContentFilter.cpp, строка 11 · function

```
UE::MetaHuman::FDevelopersContentFilter::FDevelopersContentFilter(const EDevelopersContentVisibility InDevelopersContentVisibility,const EOtherDevelopersContentVisibility InOtherDevelopersContentVisibility)
```

AST · строки 11–23

```
11 Инициализирует — : // Trailing slash is important for filtering out content directly in the developers folder BaseDeveloperPath(TEXT("/Game/Developers/")), UserDeveloperPath(BaseDeveloperPath + FPaths::GameUserDeveloperFolderName()), DevelopersContentVisibility(InDevelopersContentVisibility), OtherDevelopersContentVisibility(InOtherDevelopersContentVisibility)
21 Вызывает TextFilterUtils::TryConvertWideToAnsi(BaseDeveloperPath, BaseDeveloperPathAnsi)
22 Вызывает TextFilterUtils::TryConvertWideToAnsi(UserDeveloperPath, UserDeveloperPathAnsi)
```

<a id="sym-480194"></a>

## UE::MetaHuman::FDevelopersContentFilter::PassesFilter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/DevelopersContentFilter.cpp, строка 25 · function

```
bool UE::MetaHuman::FDevelopersContentFilter::PassesFilter(const FString & InAssetPath) const
```

AST · строки 25–63

```
27 Объявляет — const bool bShowDevelopersContent = DevelopersContentVisibility == EDevelopersContentVisibility::Visible;
28 Объявляет — const bool bShowOtherDevelopersContent = OtherDevelopersContentVisibility == EOtherDevelopersContentVisibility::Visible;
30 Объявляет — bool bIsDeveloperContent = !TextFilterUtils::NameStrincmp( *InAssetPath, BaseDeveloperPath, BaseDeveloperPathAnsi, BaseDeveloperPath.Len() );
37 Если (bIsDeveloperContent)
41   Объявляет — FString ParentPath = FPaths::GetPath(InAssetPath);
42   Записывает в bIsDeveloperContent значение ParentPath.StartsWith(BaseDeveloperPath)
44   Если (bIsDeveloperContent)
46     Если (ParentPath.StartsWith(UserDeveloperPath))
49       Возвращает bShowDevelopersContent
51     Иначе
54       Возвращает bShowDevelopersContent && bShowOtherDevelopersContent
58   Возвращает bShowDevelopersContent
62 Возвращает true
```

<a id="sym-480195"></a>

## UE::MetaHuman::FDevelopersContentFilter::GetDevelopersContentVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/DevelopersContentFilter.cpp, строка 65 · function

```
EDevelopersContentVisibility UE::MetaHuman::FDevelopersContentFilter::GetDevelopersContentVisibility() const
```

AST · строки 65–68

```
67 Возвращает DevelopersContentVisibility
```

<a id="sym-480196"></a>

## UE::MetaHuman::FDevelopersContentFilter::GetOtherDevelopersContentVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/DevelopersContentFilter.cpp, строка 70 · function

```
EOtherDevelopersContentVisibility UE::MetaHuman::FDevelopersContentFilter::GetOtherDevelopersContentVisibility() const
```

AST · строки 70–73

```
72 Возвращает OtherDevelopersContentVisibility
```

<a id="sym-480197"></a>

## UE::MetaHuman::FDevelopersContentFilter::FDevelopersContentFilter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/DevelopersContentFilter.h, строка 25 · prototype

```
UE::MetaHuman::FDevelopersContentFilter::FDevelopersContentFilter(EDevelopersContentVisibility InDevelopersContentVisibility,EOtherDevelopersContentVisibility InOtherDevelopersContentVisibility)
```

[Разбор связанной реализации](symbols-0481.md#sym-480193)

<a id="sym-480198"></a>

## UE::MetaHuman::FDevelopersContentFilter::PassesFilter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/DevelopersContentFilter.h, строка 30 · prototype

```
bool UE::MetaHuman::FDevelopersContentFilter::PassesFilter(const FString & InAssetPath) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480194)

<a id="sym-480199"></a>

## UE::MetaHuman::FDevelopersContentFilter::GetDevelopersContentVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/DevelopersContentFilter.h, строка 31 · prototype

```
EDevelopersContentVisibility UE::MetaHuman::FDevelopersContentFilter::GetDevelopersContentVisibility() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480195)

<a id="sym-480200"></a>

## UE::MetaHuman::FDevelopersContentFilter::GetOtherDevelopersContentVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/DevelopersContentFilter.h, строка 32 · prototype

```
EOtherDevelopersContentVisibility UE::MetaHuman::FDevelopersContentFilter::GetOtherDevelopersContentVisibility() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480196)

<a id="sym-480201"></a>

## SFootageTakeTile::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 95 · function

```
SFootageTakeTile::SLATE_BEGIN_ARGS(SFootageTakeTile)
```

AST · строки 95–98

```
96 Инициализирует — : _ThumbnailPadding(0) , _ItemWidth(16)
98 Пустое тело функции.
```

<a id="sym-480202"></a>

## SFootageTakeTile::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 99 · function

```
SFootageTakeTile::SLATE_ARGUMENT(TSharedPtr<FFootageTakeItem>,Item)
```

Границы Ctags · строки 99–120

```
111 Если (!ensure(InItem.IsValid()))
113   Возвращает SNew(STableRow<TSharedPtr<FFootageTakeItem>>, InOwnerTable)
116 Возвращает SNew(SFootageTakeTile, InOwnerTable) .Item(InItem) .ThumbnailPadding(FootageIngestDialogDefs::ThumbnailPadding) .CurrentThumbnailSize(EThumbnailSize::Medium)
```

<a id="sym-480203"></a>

## SFootageTakeTile::Construct

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 122 · function

```
void SFootageTakeTile::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST · строки 122–255

```
124 Вызывает check(InArgs._Item.IsValid())
125 Записывает в Item значение InArgs._Item
126 Записывает в ThumbnailPadding значение InArgs._ThumbnailPadding
127 Записывает в CurrentThumbnailSize значение InArgs._CurrentThumbnailSize
129 Объявляет — static const IConsoleVariable* CVarEnableContentBrowserNewStyle = IConsoleManager::Get().FindConsoleVariable(TEXT("ContentBrowser.EnableNewStyle"));
130 Объявляет — const bool bEnableContentBrowserNewStyle = CVarEnableContentBrowserNewStyle && CVarEnableContentBrowserNewStyle->GetBool();
132 Если (bEnableContentBrowserNewStyle && CurrentThumbnailSize.IsSet() && CurrentThumbnailSize.Get() == EThumbnailSize::XLarge)
135   Записывает в CurrentThumbnailSize значение EThumbnailSize::Huge
138 Вызывает InitializeAssetNameHeights()
140 Вызывает STableRow::Construct( STableRow::FArguments() .Style(FAppStyle::Get(), "ProjectBrowser.TableRow") .Padding(2.0f) .Content() [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SBorder) .Padding(FMargin(0.0f, 0.0f, 5.0f, 5.0f)) .IsEnabled(this, &SFootageTakeTile::IsWidgetEnabled) .BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.DropShadow")) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SVerticalBox) // Thumbnail + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(FootageIngestDialogDefs::TakeTileWidth) .HeightOverride(FootageIngestDialogDefs::TakeTileWidth) // use width on purpose, this is a square [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SBorder) .Padding(FMargin(0)) .BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.ThumbnailAreaBackground")) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SImage) .Image_Lambda([this]() -> const FSlateBrush* { if (Item->PreviewSet) { return Item->PreviewImage.Get(); } return FAppStyle::Get().GetBrush("AppIcon.Small"); }) ] ] ] ] // Name and date + SVerticalBox::Slot() [ SNew(SBorder) .Padding(FMargin(2.0f, 3.0f)) .BorderImage(this, &SFootageTakeTile::GetNameAreaBackgroundBrush) [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(2.0f, 2.0f, 0.0f, 0.0f) .VAlign(VAlign_Top) [ SNew(SBox) .MaxDesiredHeight(this, &SFootageTakeTile::GetNameAreaMaxDesiredHeight) [ SNew(STextBlock) .Font(this, &SFootageTakeTile::GetThumbnailFont) .Text(InArgs._Item->Name) .WrapTextAt(FootageIngestDialogDefs::TakeTileWidth - 4.0f) .Justification(IsFolder() ? ETextJustify::Center : ETextJustify::Left) .LineBreakPolicy(FBreakIterator::CreateCamelCaseBreakIterator()) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .ColorAndOpacity(this, &SFootageTakeTile::GetNameAreaTextColor) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(FMargin(0.0f, 5.0f, 0.0f, 0.0f)) [ SNew(STextBlock) .Font(GetDateFontStyle()) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .WrapTextAt(FootageIngestDialogDefs::TakeTileWidth - 4.0f) .LineBreakPolicy(FBreakIterator::CreateLineBreakIterator()) .Text(GetDateTimeText(InArgs._Item->CaptureSource, InArgs._Item->TakeId)) .ColorAndOpacity(this, &SFootageTakeTile::GetDateAreaTextColor) ] ] ] ] + SOverlay::Slot() [ SNew(SImage) .Visibility(EVisibility::HitTestInvisible) .Image(this, &SFootageTakeTile::GetSelectionOutlineBrush) ] + SOverlay::Slot() [ SNew(SImage) .Visibility(this, &SFootageTakeTile::ShowWarningBox) .Image(FAppStyle::Get().GetBrush("RoundedWarning")) ] ] ] + SOverlay::Slot() .VAlign(EVerticalAlignment::VAlign_Top) .HAlign(EHorizontalAlignment::HAlign_Left) .Padding(4) [ SNew(SImage) .Visibility(this, &SFootageTakeTile::ShowWarningBox) .Image(FAppStyle::Get().GetBrush("Icons.WarningWithColor")) ] ], InOwnerTable )
```

<a id="sym-480204"></a>

## SFootageTakeTile::Construct::__anonddfcd81b0102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 178 · function

```
const FSlateBrush * SFootageTakeTile::Construct::__anonddfcd81b0102()
```

Лямбда AST · строки 178–184

```
178 Захват лямбды — [this]
179 Если (Item->PreviewSet)
181   Возвращает Item->PreviewImage.Get()
183 Возвращает FAppStyle::Get().GetBrush("AppIcon.Small")
```

<a id="sym-480205"></a>

## SFootageTakeTile::IsFolder

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 259 · function

```
bool SFootageTakeTile::IsFolder() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 259–262

```
261 Возвращает false
```

<a id="sym-480206"></a>

## SFootageTakeTile::GetSelectionOutlineBrush

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 264 · function

```
const FSlateBrush * SFootageTakeTile::GetSelectionOutlineBrush() const
```

AST · строки 264–286

```
266 Объявляет — const bool bIsSelected = IsSelected();
267 Объявляет — const bool bIsTileHovered = IsHovered();
269 Если (bIsSelected && bIsTileHovered)
271   Объявляет — static const FName SelectedHover("ProjectBrowser.ProjectTile.SelectedHoverBorder");
272   Возвращает FAppStyle::Get().GetBrush(SelectedHover)
274 Иначе
274   Если (bIsSelected)
276     Объявляет — static const FName Selected("ProjectBrowser.ProjectTile.SelectedBorder");
277     Возвращает FAppStyle::Get().GetBrush(Selected)
279   Иначе
279     Если (bIsTileHovered)
281       Объявляет — static const FName Hovered("ProjectBrowser.ProjectTile.HoverBorder");
282       Возвращает FAppStyle::Get().GetBrush(Hovered)
285 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-480207"></a>

## SFootageTakeTile::GetNameAreaBackgroundBrush

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 288 · function

```
const FSlateBrush * SFootageTakeTile::GetNameAreaBackgroundBrush() const
```

AST · строки 288–310

```
290 Объявляет — const bool bIsSelected = IsSelected();
291 Объявляет — const bool bIsRowHovered = IsHovered();
293 Если (bIsSelected && bIsRowHovered)
295   Объявляет — static const FName SelectedHover("ProjectBrowser.ProjectTile.NameAreaSelectedHoverBackground");
296   Возвращает FAppStyle::Get().GetBrush(SelectedHover)
298 Иначе
298   Если (bIsSelected)
300     Объявляет — static const FName Selected("ProjectBrowser.ProjectTile.NameAreaSelectedBackground");
301     Возвращает FAppStyle::Get().GetBrush(Selected)
303   Иначе
303     Если (bIsRowHovered)
305       Объявляет — static const FName Hovered("ProjectBrowser.ProjectTile.NameAreaHoverBackground");
306       Возвращает FAppStyle::Get().GetBrush(Hovered)
309 Возвращает FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.NameAreaBackground")
```

<a id="sym-480208"></a>

## SFootageTakeTile::GetNameAreaTextColor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 312 · function

```
FSlateColor SFootageTakeTile::GetNameAreaTextColor() const
```

AST · строки 312–323

```
314 Объявляет — const bool bIsSelected = IsSelected();
315 Объявляет — const bool bIsRowHovered = IsHovered();
317 Если (bIsSelected || bIsRowHovered)
319   Возвращает FStyleColors::White
322 Возвращает FSlateColor::UseForeground()
```

<a id="sym-480209"></a>

## SFootageTakeTile::GetDateAreaTextColor

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 325 · function

```
FSlateColor SFootageTakeTile::GetDateAreaTextColor() const
```

AST · строки 325–336

```
327 Объявляет — const bool bIsSelected = IsSelected();
328 Объявляет — const bool bIsRowHovered = IsHovered();
330 Если (bIsSelected || bIsRowHovered)
332   Возвращает FStyleColors::White
335 Возвращает FSlateColor::UseSubduedForeground()
```

<a id="sym-480210"></a>

## SFootageTakeTile::GetDateFontStyle

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 338 · function

```
FSlateFontInfo SFootageTakeTile::GetDateFontStyle() const
```

AST · строки 338–343

```
340 Объявляет — FSlateFontInfo FontInfo = FAppStyle::Get().GetFontStyle("ContentBrowser.ClassFont");
341 Записывает в FontInfo.Size значение 6
342 Возвращает FontInfo
```

<a id="sym-480211"></a>

## SFootageTakeTile::GetDateTimeText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 345 · function

```
FText SFootageTakeTile::GetDateTimeText(TSharedPtr<FFootageCaptureSource> InCaptureSource,TakeId InTakeId) const
```

AST · строки 345–350

```
347 Объявляет — FMetaHumanTakeInfo TakeInfo;
348 Вызывает InCaptureSource->GetIngester().GetTakeInfo(InTakeId, TakeInfo)
349 Возвращает FText::AsDateTime(TakeInfo.Date, EDateTimeStyle::Short, EDateTimeStyle::Default)
```

<a id="sym-480212"></a>

## SFootageTakeTile::PrepareTooltipWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 352 · function

```
TSharedPtr<IToolTip> SFootageTakeTile::PrepareTooltipWidget() const
```

AST · строки 352–362

```
354 Объявляет — TSharedPtr<SToolTip> ToolTip = SNew(SToolTip) .TextMargin(1.0f) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.ToolTipBorder"));
359 Вызывает ToolTip->SetContentWidget(CreateToolTipContent())
361 Возвращает ToolTip
```

<a id="sym-480213"></a>

## SFootageTakeTile::CreateToolTipContent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 364 · function

```
TSharedRef<SWidget> SFootageTakeTile::CreateToolTipContent() const
```

AST · строки 364–446

```
366 Объявляет — TSharedRef<SVerticalBox> InfoBox = SNew(SVerticalBox);
368 Вызывает FillTakeInfoInTooltip(InfoBox, Item->CaptureSource, Item->TakeId)
370 Объявляет — TSharedRef<SVerticalBox> ContentBox = SNew(SVerticalBox);
372 Операция — ContentBox->AddSlot() .AutoHeight() .Padding(0, 0, 0, 2) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SBorder) .Padding(4) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.ContentBorder")) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Text(FText::Format(NSLOCTEXT("FootageTakeTile", "FootageTakeTileTitle", "{0}"), Item->Name)) .Font(FAppStyle::GetFontStyle("ContentBrowser.TileViewTooltip.NameFont")) ] ] ]
393 Операция — ContentBox->AddSlot() .AutoHeight() .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SBorder) .Padding(4) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.ContentBorder")) [ InfoBox ] ]
405 Если (Item->Status == EFootageTakeItemStatus::Warning)
408   Операция — ContentBox->AddSlot() .AutoHeight() .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SBorder) .Padding(4) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.ContentBorder")) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.WarningWithColor")) ] ] + SHorizontalBox::Slot() .AutoWidth() .Padding(4, 0, 0, 0) [ SNew(STextBlock) .Text(this, &SFootageTakeTile::GetWarningText) ] ] ]
440 Возвращает SNew(SBorder) .Padding(6) .BorderImage(FAppStyle::GetBrush("ContentBrowser.TileViewTooltip.NonContentBorder")) [ ContentBox ]
```

<a id="sym-480214"></a>

## SFootageTakeTile::AddToInfoBox

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 448 · function

```
void SFootageTakeTile::AddToInfoBox(const TSharedRef<SVerticalBox> & InInfoBox,const FText & InKey,const FText & InValue) const
```

AST · строки 448–473

```
450 Операция — InInfoBox->AddSlot() .AutoHeight() .Padding(1) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) [ SNew(STextBlock) .Text(FText::Format(NSLOCTEXT("FootageTakeTile", "FootageTakeTileFormat", "{0}:"), InKey)) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text(InValue) .ColorAndOpacity(FSlateColor::UseForeground()) .WrapTextAt(700.0f) ] ]
```

<a id="sym-480215"></a>

## SFootageTakeTile::AddToInfoBox

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 476 · function

```
void SFootageTakeTile::AddToInfoBox(const TSharedRef<SVerticalBox> & InInfoBox,const FText & InKey,Function InLambda) const
```

AST · строки 476–501

```
478 Операция — InInfoBox->AddSlot() .AutoHeight() .Padding(1) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(0, 0, 4, 0) [ SNew(STextBlock) .Text(FText::Format(NSLOCTEXT("FootageTakeTile", "FootageTakeTileFormat", "{0}:"), InKey)) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .Text_Lambda(InLambda) .ColorAndOpacity(FSlateColor::UseForeground()) .WrapTextAt(700.0f) ] ]
```

<a id="sym-480216"></a>

## SFootageTakeTile::FillTakeInfoInTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 503 · function

```
void SFootageTakeTile::FillTakeInfoInTooltip(TSharedRef<SVerticalBox> InInfoBox,TSharedPtr<FFootageCaptureSource> InCaptureSource,TakeId InTakeId) const
```

AST · строки 503–526

```
505 Объявляет — FMetaHumanTakeInfo TakeInfo;
506 Вызывает InCaptureSource->GetIngester().GetTakeInfo(InTakeId, TakeInfo)
508 Объявляет — FText DateTime = FText::AsDateTime(TakeInfo.Date, EDateTimeStyle::Short, EDateTimeStyle::Default);
509 Вызывает AddToInfoBox(InInfoBox, NSLOCTEXT("FootageTakeTile", "FootageTakeTileDate", "Date"), DateTime)
511 Вызывает AddToInfoBox(InInfoBox, NSLOCTEXT("FootageTakeTile", "FootageTakeTileNumberFrames", "Number of Frames"), FText::AsNumber(TakeInfo.NumFrames))
512 Вызывает AddToInfoBox(InInfoBox, NSLOCTEXT("FootageTakeTile", "FootageTakeTileFrameRate", "Frame Rate"), FText::AsNumber(TakeInfo.FrameRate))
513 Вызывает AddToInfoBox(InInfoBox, NSLOCTEXT("FootageTakeTile", "FootageTakeTileResolution", "Resolution"), FText::FromString(TakeInfo.Resolution.ToString()))
516 Объявляет — const FString& DeviceModel = TakeInfo.DeviceModel;
517 Если (!DeviceModel.IsEmpty())
519   Объявляет — FString DisplayName = DeviceModel;
520   Если (FAppleDeviceList::DeviceMap.Contains(DeviceModel))
522     Записывает в DisplayName значение FAppleDeviceList::DeviceMap[DeviceModel]
524   Вызывает AddToInfoBox(InInfoBox, NSLOCTEXT("FootageTakeTile", "FootageTakeTileDeviceModel", "Device Model"), FText::FromString(DisplayName))
```

<a id="sym-480217"></a>

## SFootageTakeTile::OnMouseEnter

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 528 · function

```
void SFootageTakeTile::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 528–533

```
530 Вызывает SetToolTip(PrepareTooltipWidget())
532 Вызывает STableRow<TSharedPtr<FFootageTakeItem>>::OnMouseEnter(MyGeometry, MouseEvent)
```

<a id="sym-480218"></a>

## SFootageTakeTile::OnMouseLeave

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 535 · function

```
void SFootageTakeTile::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 535–541

```
537 Вызывает SetToolTip(nullptr)
538 Вызывает FSlateApplication::Get().CloseToolTip()
540 Вызывает STableRow<TSharedPtr<FFootageTakeItem>>::OnMouseLeave(MouseEvent)
```

<a id="sym-480219"></a>

## SFootageTakeTile::OnFocusLost

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 543 · function

```
void SFootageTakeTile::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 543–549

```
545 Вызывает SetToolTip(nullptr)
546 Вызывает FSlateApplication::Get().CloseToolTip()
548 Вызывает STableRow<TSharedPtr<FFootageTakeItem>>::OnFocusLost(InFocusEvent)
```

<a id="sym-480220"></a>

## SFootageTakeTile::GetThumbnailFont

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 551 · function

```
FSlateFontInfo SFootageTakeTile::GetThumbnailFont() const
```

AST · строки 551–575

```
573 Объявляет — const static FName RegularFont("ContentBrowser.AssetTileViewNameFont");
574 Возвращает FAppStyle::GetFontStyle(RegularFont)
```

<a id="sym-480221"></a>

## SFootageTakeTile::GetNameAreaMaxDesiredHeight

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 577 · function

```
FOptionalSize SFootageTakeTile::GetNameAreaMaxDesiredHeight() const
```

AST · строки 577–581

```
579 Объявляет — FOptionalSize Size = AssetNameHeights[(int32)CurrentThumbnailSize.Get()];
580 Возвращает Size
```

<a id="sym-480222"></a>

## SFootageTakeTile::InitializeAssetNameHeights

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 583 · function

```
void SFootageTakeTile::InitializeAssetNameHeights()
```

AST · строки 583–633

```
586 Объявляет — static bool bInitializedHeights = false;
588 Если (!bInitializedHeights)
590   Записывает в AssetNameHeights[(int32)EThumbnailSize::Tiny] значение 0
593   Объявляет — const static FName SmallFontName("ContentBrowser.AssetTileViewNameFontSmall");
594   Объявляет — FSlateFontInfo Font = FAppStyle::GetFontStyle(SmallFontName);
595   Объявляет — TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
596   Записывает в SmallFontHeight значение FontMeasureService->GetMaxCharacterHeight(Font)
598   Объявляет — constexpr float SmallSizeMultiplier = 2;
599   Записывает в AssetNameHeights[(int32)EThumbnailSize::Small] значение SmallFontHeight * SmallSizeMultiplier
604   Объявляет — const static FName SmallFontName("ContentBrowser.AssetTileViewNameFont");
605   Объявляет — FSlateFontInfo Font = FAppStyle::GetFontStyle(SmallFontName);
606   Объявляет — TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
607   Записывает в RegularFontHeight значение FontMeasureService->GetMaxCharacterHeight(Font)
609   Объявляет — constexpr float MediumSizeMultiplier = 3;
610   Объявляет — constexpr float LargeSizeMultiplier = 4;
611   Объявляет — constexpr float XLargeSizeMultiplier = 5;
612   Объявляет — constexpr float HugeSizeMultiplier = 6;
614   Записывает в AssetNameHeights[(int32)EThumbnailSize::Medium] значение RegularFontHeight * MediumSizeMultiplier
615   Записывает в AssetNameHeights[(int32)EThumbnailSize::Large] значение RegularFontHeight * LargeSizeMultiplier
617   Объявляет — static const IConsoleVariable* CVarEnableContentBrowserNewStyle = IConsoleManager::Get().FindConsoleVariable(TEXT("ContentBrowser.EnableNewStyle"));
618   Объявляет — const bool bEnableContentBrowserNewStyle = CVarEnableContentBrowserNewStyle && CVarEnableContentBrowserNewStyle->GetBool();
620   Если (bEnableContentBrowserNewStyle)
622     Записывает в AssetNameHeights[(int32)EThumbnailSize::XLarge] значение RegularFontHeight * XLargeSizeMultiplier
623     Записывает в AssetNameHeights[(int32)EThumbnailSize::Huge] значение RegularFontHeight * HugeSizeMultiplier
625   Иначе
627     Записывает в AssetNameHeights[(int32)EThumbnailSize::Huge] значение RegularFontHeight * XLargeSizeMultiplier
631   Записывает в bInitializedHeights значение true
```

<a id="sym-480223"></a>

## SFootageTakeTile::GetThumbnailBoxSize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 635 · function

```
FOptionalSize SFootageTakeTile::GetThumbnailBoxSize() const
```

AST · строки 635–638

```
637 Возвращает FOptionalSize(ItemWidth.Get() - ThumbnailPadding)
```

<a id="sym-480224"></a>

## SFootageTakeTile::IsWidgetEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 640 · function

```
bool SFootageTakeTile::IsWidgetEnabled() const
```

AST · строки 640–643

```
642 Возвращает !CheckForWarnings()
```

<a id="sym-480225"></a>

## SFootageTakeTile::CheckForWarnings

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 645 · function

```
bool SFootageTakeTile::CheckForWarnings() const
```

Результат определяет оператор == для левого операнда Item->Status и правого операнда EFootageTakeItemStatus::Warning.

AST · строки 645–648

```
647 Возвращает Item->Status == EFootageTakeItemStatus::Warning
```

<a id="sym-480226"></a>

## SFootageTakeTile::ShowWarningBox

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 650 · function

```
EVisibility SFootageTakeTile::ShowWarningBox() const
```

AST · строки 650–653

```
652 Возвращает CheckForWarnings() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-480227"></a>

## SFootageTakeTile::GetWarningText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 655 · function

```
FText SFootageTakeTile::GetWarningText() const
```

Возвращает результат FText::FromString с аргументами Item->StatusMessage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 655–658

```
657 Возвращает FText::FromString(Item->StatusMessage)
```

<a id="sym-480228"></a>

## SFootageQueuedTakeRow::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 690 · function

```
SFootageQueuedTakeRow::SLATE_BEGIN_ARGS(SFootageQueuedTakeRow)
```

AST · строки 690–690

```
690 Пустое тело функции.
```

<a id="sym-480229"></a>

## SFootageQueuedTakeRow::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 691 · function

```
SFootageQueuedTakeRow::SLATE_ARGUMENT(TSharedPtr<FFootageTakeItem>,Item)
```

Границы Ctags · строки 691–706

```
698 Если (!ensure(InItem.IsValid()))
700   Возвращает SNew(STableRow<TSharedPtr<FFootageTakeItem>>, InOwnerTable)
703 Возвращает SNew(SFootageQueuedTakeRow, InOwnerTable) .Item(InItem) .FootageIngestWidget(InOwner)
```

<a id="sym-480230"></a>

## SFootageQueuedTakeRow::Construct

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 708 · function

```
void SFootageQueuedTakeRow::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwnerTable)
```

AST с фрагментами · строки 708–959

```
710 Вызывает check(InArgs._Item.IsValid())
712 Объявляет — const FDockTabStyle* DockTabStyle = &FAppStyle::Get().GetWidgetStyle<FDockTabStyle>("Docking.Tab");
713 Объявляет — const FButtonStyle* const CloseButtonStyle = &GetDockTabStyle(DockTabStyle).CloseButtonStyle;
715 Вызывает STableRow::Construct( STableRow::FArguments() .Padding(2) .Content() [ SNew(SBorder) .Padding(FMargin(2)) .BorderImage(FAppStyle::GetBrush("Brushes.Header")) [ SNew(SOverlay) + SOverlay::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SVerticalBox) // Thumbnail + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(4) [ SNew(SOverlay) +SOverlay::Slot() [ SNew(SBorder) .Padding(FMargin(0)) .BorderImage(GetBlackBox()) .ColorAndOpacity(FLinearColor::Black) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) ] +SOverlay::Slot() [ SNew(SBox) .WidthOverride(FootageIngestDialogDefs::QueuedTakeThumbnailSize) .HeightOverride(FootageIngestDialogDefs::QueuedTakeThumbnailSize) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SBorder) .Padding(FMargin(0)) .BorderImage(FAppStyle::Get().GetBrush("ProjectBrowser.ProjectTile.ThumbnailAreaBackground")) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SImage) .Image_Lambda([Item = InArgs._Item]() -> const FSlateBrush* { if (Item->PreviewSet) { return Item->PreviewImage.Get(); } return FAppStyle::Get().GetBrush("AppIcon.Small"); }) ] ] ] ] ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.f) .Padding(2) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Margin(2) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Text(InArgs._Item->CaptureSource->Name) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(STextBlock) .Margin(2) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Text(InArgs._Item->Name) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) [ SNew(SImage) .Image(this, &SFootageQueuedTakeRow::GetStatusIcon, InArgs._Item) .ToolTipText(this, &SFootageQueuedTakeRow::GetStatusTooltipText, InArgs._Item) ] + SHorizontalBox::Slot() [ SNew(SBox) .Padding(2) [ SNew(SOverlay) // Downloading/ingesting caption + SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) [ SNew(STextBlock) .Justification(ETextJustify::Left) .ColorAndOpacity(FSlateColor::UseForeground()) .Text(this, &SFootageQueuedTakeRow::GetProgressBarText, InArgs._Item) .ToolTipText(this, &SFootageQueuedTakeRow::GetStatusTooltipText, InArgs._Item) .Visibility_Lambda([Item = InArgs._Item]() { return Item->Status == EFootageTakeItemStatus::Ingest_Active || Item->Status == EFootageTakeItemStatus::Queued ? EVisibility::Hidden : EVisibility::Visible; }) ] + SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(SProgressBar) .Percent_Lambda([Item = InArgs._Item]() { if (Item->CaptureSource) { if (Item->Status == EFootageTakeItemStatus::Ingest_Active || Item->Status == EFootageTakeItemStatus::Ingest_Failed) { return Item->CaptureSource->GetIngester().GetProcessingProgress(Item->TakeId).GetValue(); } else if (Item->Status == EFootageTakeItemStatus::Ingest_Succeeded || Item->Status == EFootageTakeItemStatus::Ingest_Succeeded_with_Warnings) { return 1.0f; } } return 0.f; }) .Visibility_Lambda([Item = InArgs._Item]() { return Item->Status == EFootageTakeItemStatus::Ingest_Active || Item->Status == EFootageTakeItemStatus::Queued ? EVisibility::Visible : EVisibility::Hidden; }) ] // Downloading/ingesting caption + SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) [ SNew(STextBlock) .Margin(FMargin(0, 0)) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .TextStyle(FAppStyle::Get(), "ButtonText") .Justification(ETextJustify::Center) .Font(FAppStyle::Get().GetFontStyle("SmallFont")) .ColorAndOpacity(FSlateColor(FLinearColor::White)) .Text(this, &SFootageQueuedTakeRow::GetProgressBarText, InArgs._Item) .Visibility_Lambda([Item = InArgs._Item]() { return Item->Status == EFootageTakeItemStatus::Ingest_Active || Item->Status == EFootageTakeItemStatus::Queued ? EVisibility::Visible : EVisibility::Hidden; }) ] ] ] ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .Padding(4,2) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.FolderClosed")) .ColorAndOpacity(FSlateColor::UseForeground()) .ToolTipText(InArgs._Item->DestinationFolder) //in case the path is clipped off ] ] + SHorizontalBox::Slot() .FillWidth(1.f) [ SNew(STextBlock) .Margin(2) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Text(InArgs._Item->DestinationFolder) .ToolTipText(InArgs._Item->DestinationFolder) //in case the path is clipped off ] ] ] //Close button + SOverlay::Slot() .Padding(TAttribute<FMargin>::Create(TAttribute<FMargin>::FGetter::CreateSP(this, &SFootageQueuedTakeRow::GetCloseButtonPadding))) .VAlign(VAlign_Top) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) .Visibility(EVisibility::Visible) + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(0.0f, 1.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) #ifdef CANCEL_BUTTON_FOR_INDIVIDUAL_TASKS + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle(CloseButtonStyle) .OnClicked(this, &SFootageQueuedTakeRow::OnCloseButtonClicked, InArgs._Item, InArgs._FootageIngestWidget) .ContentPadding(FMargin(0.0, 1.5, 0.0, 0.0)) .ToolTipText(this, &SFootageQueuedTakeRow::GetCloseButtonToolTipText, InArgs._Item) .Visibility(this, &SFootageQueuedTakeRow::HandleIsCloseButtonVisible) [ SNew(SSpacer) .Size(CloseButtonStyle->Normal.ImageSize) ] ] #endif //CANCEL_BUTTON_FOR_INDIVIDUAL_TASKS ] ] ], InOwnerTable )
```

<a id="sym-480231"></a>

## SFootageQueuedTakeRow::Construct::__anonddfcd81b0202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 771 · function

```
const FSlateBrush * SFootageQueuedTakeRow::Construct::__anonddfcd81b0202()
```

Лямбда AST · строки 771–777

```
771 Захват лямбды — [Item = InArgs._Item]
772 Если (Item->PreviewSet)
774   Возвращает Item->PreviewImage.Get()
776 Возвращает FAppStyle::Get().GetBrush("AppIcon.Small")
```

<a id="sym-480232"></a>

## SFootageQueuedTakeRow::Construct::__anonddfcd81b0302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 839 · function

```
SFootageQueuedTakeRow::Construct::__anonddfcd81b0302()
```

Лямбда AST · строки 839–841

```
838 Захват лямбды — [Item = InArgs._Item]
840 Возвращает Item->Status == EFootageTakeItemStatus::Ingest_Active || Item->Status == EFootageTakeItemStatus::Queued ? EVisibility::Hidden : EVisibility::Visible
```

<a id="sym-480233"></a>

## SFootageQueuedTakeRow::Construct::__anonddfcd81b0402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 849 · function

```
SFootageQueuedTakeRow::Construct::__anonddfcd81b0402()
```

Лямбда AST · строки 849–863

```
848 Захват лямбды — [Item = InArgs._Item]
850 Если (Item->CaptureSource)
852   Если (Item->Status == EFootageTakeItemStatus::Ingest_Active || Item->Status == EFootageTakeItemStatus::Ingest_Failed)
855     Возвращает Item->CaptureSource->GetIngester().GetProcessingProgress(Item->TakeId).GetValue()
857   Иначе
857     Если (Item->Status == EFootageTakeItemStatus::Ingest_Succeeded || Item->Status == EFootageTakeItemStatus::Ingest_Succeeded_with_Warnings)
859       Возвращает 1.0f
862 Возвращает 0.f
```

<a id="sym-480234"></a>

## SFootageQueuedTakeRow::Construct::__anonddfcd81b0502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 865 · function

```
SFootageQueuedTakeRow::Construct::__anonddfcd81b0502()
```

Лямбда AST · строки 865–867

```
864 Захват лямбды — [Item = InArgs._Item]
866 Возвращает Item->Status == EFootageTakeItemStatus::Ingest_Active || Item->Status == EFootageTakeItemStatus::Queued ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-480235"></a>

## SFootageQueuedTakeRow::Construct::__anonddfcd81b0602

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 883 · function

```
SFootageQueuedTakeRow::Construct::__anonddfcd81b0602()
```

Лямбда AST · строки 883–885

```
882 Захват лямбды — [Item = InArgs._Item]
884 Возвращает Item->Status == EFootageTakeItemStatus::Ingest_Active || Item->Status == EFootageTakeItemStatus::Queued ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-480236"></a>

## SFootageQueuedTakeRow::OnCloseButtonClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 965 · function

```
FReply SFootageQueuedTakeRow::OnCloseButtonClicked(TSharedPtr<FFootageTakeItem> InItem,TWeakPtr<SFootageIngestWidget> InFootageIngestWidget)
```

AST · строки 965–984

```
967 Если (InItem->Status == EFootageTakeItemStatus::Ingest_Active)
969   Объявляет — TSharedPtr<FFootageCaptureSource> FootageCaptureSource = InItem->CaptureSource;
970   Объявляет — TArray<int32> ItemsToClose;
971   Вызывает ItemsToClose.Add(InItem->TakeId)
972   Вызывает FootageCaptureSource->GetIngester().CancelProcessing(ItemsToClose)
973   Записывает в InItem->Status значение EFootageTakeItemStatus::Ingest_Canceled
975 Иначе
977   Если (TSharedPtr<SFootageIngestWidget> FootageIngestLocal = InFootageIngestWidget.Pin(); FootageIngestLocal)
979     Вызывает FootageIngestLocal->UnqueueTake(InItem, true)
983 Возвращает FReply::Handled()
```

<a id="sym-480237"></a>

## SFootageQueuedTakeRow::GetCloseButtonToolTipText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 986 · function

```
FText SFootageQueuedTakeRow::GetCloseButtonToolTipText(TSharedPtr<FFootageTakeItem> InItem) const
```

AST · строки 986–996

```
988 Если (InItem->Status == EFootageTakeItemStatus::Queued || InItem->Status == EFootageTakeItemStatus::Ingest_Active)
990   Возвращает FText(NSLOCTEXT("FootageIngestQueueItem", "CloseButtonActiveOrQueuedItemToolTip", "Cancel import of this item"))
992 Иначе
994   Возвращает FText(NSLOCTEXT("FootageIngestQueueItem", "CloseButtonFinishedItemToolTip", "Remove this item from queue"))
```

<a id="sym-480238"></a>

## SFootageQueuedTakeRow::GetStatusIcon

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 998 · function

```
const FSlateBrush * SFootageQueuedTakeRow::GetStatusIcon(TSharedPtr<FFootageTakeItem> InItem) const
```

AST · строки 998–1017

```
1000 Выбор ветви — switch (InItem->Status)
1002   Ветка EFootageTakeItemStatus::Queued
1003     Возвращает FAppStyle::Get().GetBrush("Icons.InfoWithColor")
1004   Ветка EFootageTakeItemStatus::Ingest_Active
1005     Возвращает FAppStyle::Get().GetBrush("Icons.InfoWithColor")
1006   Ветка EFootageTakeItemStatus::Ingest_Failed
1007     Возвращает FAppStyle::Get().GetBrush("Icons.ErrorWithColor")
1008   Ветка EFootageTakeItemStatus::Ingest_Succeeded
1009     Возвращает FAppStyle::Get().GetBrush("Icons.SuccessWithColor")
1010   Ветка EFootageTakeItemStatus::Ingest_Canceled
1011     Возвращает FAppStyle::Get().GetBrush("Icons.WarningWithColor")
1012   Ветка EFootageTakeItemStatus::Ingest_Succeeded_with_Warnings
1014     Возвращает FAppStyle::Get().GetBrush("Icons.WarningWithColor")
1016 Возвращает nullptr
```

<a id="sym-480239"></a>

## SFootageQueuedTakeRow::GetStatusTooltipText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1019 · function

```
FText SFootageQueuedTakeRow::GetStatusTooltipText(TSharedPtr<FFootageTakeItem> InItem) const
```

AST · строки 1019–1047

```
1021 Выбор ветви — switch (InItem->Status)
1023   Ветка EFootageTakeItemStatus::Queued
1024     Возвращает LOCTEXT("IngestStatusIconTooltipQueued", "The take is ready to import")
1025   Ветка EFootageTakeItemStatus::Ingest_Active
1026     Возвращает LOCTEXT("IngestStatusIconTooltipActive", "The take is currently being imported")
1027   Ветка EFootageTakeItemStatus::Ingest_Failed
1028     Если (InItem->StatusMessage.IsEmpty())
1030       Возвращает LOCTEXT("IngestStatusIconTooltipFailed", "The take failed to be imported")
1033     Возвращает FText::FromString(InItem->StatusMessage)
1034   Ветка EFootageTakeItemStatus::Ingest_Succeeded
1035     Возвращает LOCTEXT("IngestStatusIconTooltipSucceeded", "The take has been imported")
1036   Ветка EFootageTakeItemStatus::Ingest_Canceled
1037     Возвращает LOCTEXT("IngestStatusIconTooltipCancelled", "The take has been canceled")
1038   Ветка EFootageTakeItemStatus::Ingest_Succeeded_with_Warnings
1039     Если (InItem->StatusMessage.IsEmpty())
1041       Возвращает LOCTEXT("IngestStatusIconTooltipSucceededWithWarnings", "The take has been imported with warnings")
1044     Возвращает FText::FromString(InItem->StatusMessage)
1046 Возвращает FText()
```

<a id="sym-480240"></a>

## SFootageQueuedTakeRow::GetDockTabStyle

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1049 · function

```
const FDockTabStyle & SFootageQueuedTakeRow::GetDockTabStyle(const FDockTabStyle * DockTabStyle) const
```

Границы Ctags · строки 1049–1052

```
1051 Возвращает *DockTabStyle
```

<a id="sym-480241"></a>

## SFootageQueuedTakeRow::HandleIsCloseButtonVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1054 · function

```
EVisibility SFootageQueuedTakeRow::HandleIsCloseButtonVisible() const
```

AST · строки 1054–1057

```
1056 Возвращает EVisibility::Visible
```

<a id="sym-480242"></a>

## SFootageQueuedTakeRow::GetCloseButtonPadding

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1059 · function

```
FMargin SFootageQueuedTakeRow::GetCloseButtonPadding() const
```

AST · строки 1059–1062

```
1061 Возвращает FootageIngestDialogDefs::CloseButtonPadding
```

<a id="sym-480243"></a>

## SFootageQueuedTakeRow::GetProgressBarText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1064 · function

```
FText SFootageQueuedTakeRow::GetProgressBarText(TSharedPtr<FFootageTakeItem> InItem) const
```

AST · строки 1064–1094

```
1066 Если (InItem && InItem->CaptureSource)
1068   Если (InItem->Status == EFootageTakeItemStatus::Queued)
1070     Возвращает LOCTEXT("FootageIngestProgressBarIngestQueued", "Queued")
1072   Если (InItem->Status == EFootageTakeItemStatus::Ingest_Active)
1074     Возвращает InItem->CaptureSource->GetIngester().GetProcessName(InItem->TakeId)
1076   Иначе
1076     Если (InItem->Status == EFootageTakeItemStatus::Ingest_Failed)
1078       Возвращает LOCTEXT("FootageIngestProgressBarIngestFailed", "Failed")
1080     Иначе
1080       Если (InItem->Status == EFootageTakeItemStatus::Ingest_Succeeded)
1082         Возвращает LOCTEXT("FootageIngestProgressBarIngestSucceeded", "Succeeded")
1084       Иначе
1084         Если (InItem->Status == EFootageTakeItemStatus::Ingest_Canceled)
1086           Возвращает LOCTEXT("FootageIngestProgressBarIngestCanceled", "Canceled")
1088         Иначе
1088           Если (InItem->Status == EFootageTakeItemStatus::Ingest_Succeeded_with_Warnings)
1090             Возвращает LOCTEXT("FootageIngestProgressBarIngestSucceededWithWarnings", "Succeeded (with warnings)")
1093 Возвращает FText()
```

<a id="sym-480244"></a>

## SFootageQueuedTakeRow::GetBlackBox

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1096 · function

```
const FSlateBoxBrush * SFootageQueuedTakeRow::GetBlackBox()
```

Применяет унарный оператор & к BlackBox и возвращает результат.

AST · строки 1096–1096

```
1096 Возвращает &BlackBox
```

<a id="sym-480245"></a>

## SFootageIngestWidget::Construct

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1101 · function

```
void SFootageIngestWidget::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 1101–1536

```
1103 Записывает в OwnerTab значение InArgs._OwnerTab
1104 Записывает в OnTargetFolderAssetPathChangedDelegate значение InArgs._OnTargetFolderAssetPathChanged
1106 Записывает в TakeViewListSource значение &TakeItems_Null
1107 Записывает в bImportingTakes значение false
1111 Записывает в TargetFolderPickerAssetPath значение FText::FromString("")
1112 Записывает в TargetFolderPickerFullPathOnDisk значение FText::FromString("")
1114 Ветка препроцессора — #ifdef SHOW_CAPTURE_SOURCE_TOOLBAR
1116   Объявляет — FSlimHorizontalToolBarBuilder ToolbarBuilder(TSharedPtr<const FUICommandList>(), FMultiBoxCustomization::None);
1117   Вызывает ToolbarBuilder.SetStyle(&FAppStyle::Get(), "AssetEditorToolbar")
1120   Объявляет — TSharedRef<SHorizontalBox> HorizontalBox = SNew(SHorizontalBox);
1121   Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(5.0f, 5.0f, 0.0f, 5.0f) [ SNew(SBox) ]
1130   Вызывает ToolbarBuilder.BeginSection("General")
1132   Вызывает ToolbarBuilder.AddWidget(HorizontalBox)
1134   Вызывает ToolbarBuilder.EndSection()
1137 Операция — ChildSlot [ SNew(SVerticalBox) #ifdef INGEST_UNIMPLEMENTED_UI // Top bar with source and path selectors + SVerticalBox::Slot() .AutoHeight() .Padding(0) [ SNew(SHorizontalBox) // History Back Button + SHorizontalBox::Slot() .Padding(10, 0, 0, 0) .AutoWidth() [ SNew(SButton) .VAlign(EVerticalAlignment::VAlign_Center) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(1, 0)) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("FootageIngestSourceHistoryBack"))) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.CircleArrowLeft")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // History Forward Button + SHorizontalBox::Slot() .Padding(2, 0, 0, 0) .AutoWidth() [ SNew(SButton) .VAlign(EVerticalAlignment::VAlign_Center) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(1, 0)) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("FootageIngestSourceHistoryForward"))) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.CircleArrowRight")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // Path picker + SHorizontalBox::Slot() .Padding(2, 0, 0, 0) .AutoWidth() .VAlign(VAlign_Fill) [ SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("PathPickerTooltip", "Choose a path")) .HasDownArrow(false) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("FootageIngestSourcePathPicker"))) .ContentPadding(FMargin(1, 0)) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.FolderClosed")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] // Path + SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .FillWidth(1.0f) .Padding(2, 0, 0, 0) [ SNew(SBreadcrumbTrail<FString>) .ButtonContentPadding(FMargin(2, 2)) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .DelimiterImage(FAppStyle::Get().GetBrush("Icons.ChevronRight")) .TextStyle(FAppStyle::Get(), "NormalText") .ShowLeadingDelimiter(false) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("FootageIngestSourcePath"))) ] // View settings + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f, 0.0f, 0.0f, 0.0f) .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ SNew(SComboButton) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButton")) .HasDownArrow(false) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.0, 0.0f) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(4.0, 0.0f) [ SNew(STextBlock) .Text(LOCTEXT("Settings", "Settings")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Thickness(2.0f) ] #endif #ifdef SHOW_CAPTURE_SOURCE_TOOLBAR // Main pane + SVerticalBox::Slot() .AutoHeight() [ ToolbarBuilder.MakeWidget() ] #endif + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f) [ SNew(SSplitter) //horizontal splitter separating central part with take view and ingest queue .PhysicalSplitterHandleSize(2.0f) // Center pane with search, take view, and target browser + SSplitter::Slot() //horizontal splitter .SizeRule(SSplitter::ESizeRule::FractionOfParent) .Value(0.7f) [ SNew(SBorder) .Padding(FMargin(4, 4, 0, 0)) .BorderImage(FAppStyle::GetBrush("Brushes.Recessed")) [ SNew(SVerticalBox) // Top bar with take search and filters + SVerticalBox::Slot() .AutoHeight() .Padding(0) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(EHorizontalAlignment::HAlign_Fill) .FillWidth(1.0) [ SNew(SBox) [ SAssignNew(TakeSearchBar, SSearchBox) .HintText(LOCTEXT("TakeSearch", "Search...")) .ToolTipText(LOCTEXT("TakeSearchHint", "Type here to search")) .OnTextChanged(this, &SFootageIngestWidget::OnTakeFilterTextChanged) .OnTextCommitted(this, &SFootageIngestWidget::OnTakeFilterTextCommitted) ] ] #ifdef SHOW_FILTERS_FOR_SOURCE_PATH + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .VAlign(EVerticalAlignment::VAlign_Center) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(FMargin(1, 0)) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("FootageIngestSourceHistoryForward"))) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Filter")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] #endif //SHOW_FILTERS_FOR_SOURCE_PATH ] // Take view + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(FMargin(2, 0)) [ SAssignNew(TakeTileView, STileView<TSharedPtr<FFootageTakeItem>>) .ListItemsSource(&TakeItems_Null) .SelectionMode(ESelectionMode::Multi) .ClearSelectionOnClick(true) .OnSelectionChanged(this, &SFootageIngestWidget::OnTakeViewSelectionChanged) .ItemAlignment(EListItemAlignment::LeftAligned) .OnGenerateTile_Static(&SFootageTakeTile::BuildTile) .ItemHeight(FootageIngestDialogDefs::TakeTileHeight + 9) .ItemWidth(FootageIngestDialogDefs::TakeTileWidth + 9) ] // Lower bar with target selection + SVerticalBox::Slot() .AutoHeight() .Padding(0) [ SNew(SHorizontalBox) #ifdef TARGET_PATH_PICKER // Path picker + SHorizontalBox::Slot() .Padding(2, 2, 0, 2) .AutoWidth() .VAlign(VAlign_Fill) [ SAssignNew(PathPickerButton, SSimpleComboButton) .Visibility(EVisibility::Visible) .ToolTipText(LOCTEXT("PathPickerTooltip", "Choose a path")) .OnGetMenuContent(this, &SFootageIngestWidget::GetPathPickerContent) .IsEnabled(CurrentCaptureSource != nullptr) .HasDownArrow(false) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("FootageIngestTargetPathPicker"))) .Icon(FAppStyle::Get().GetBrush("Icons.FolderClosed")) ] #endif //TARGET_PATH_PICKER + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 6, 0, 0) [ SNew(STextBlock) .Text(LOCTEXT("TargetFolder", "Target Folder:")) ] #ifdef TARGET_PATH_PICKER + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(2, 2, 0, 2) [ SAssignNew(TargetFolderTextBox, SEditableTextBox) .Text(TargetFolderPickerAssetPath) .ToolTipText(this, &SFootageIngestWidget::GetTargetFolderPickerPathTooltip) .IsEnabled(false) ] #else + SHorizontalBox::Slot() .FillWidth(1.f) [ SAssignNew(TargetFolderTextBox, SEditableTextBox) .Text(LOCTEXT("TargetPlaceholder", "(CaptureSource Folder)")) .IsEnabled(false) ] #endif //TARGET_PATH_PICKER + SHorizontalBox::Slot() .AutoWidth() [ SAssignNew(AddToQueueButton, SPositiveActionButton) .Text(this, &SFootageIngestWidget::GetQueueButtonText) .Icon(this, &SFootageIngestWidget::GetQueueButtonIcon) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("FootageIngestAddToQueue"))) .ToolTipText(this, &SFootageIngestWidget::GetQueueButtonTooltip) .OnClicked(this, &SFootageIngestWidget::OnQueueButtonClicked) .IsEnabled(this, &SFootageIngestWidget::IsQueueButtonEnabled) ] ] // Status bar + SVerticalBox::Slot() .AutoHeight() .Padding(0) [ SNew(SBorder) .Padding(FMargin(2)) .BorderImage(FAppStyle::GetBrush("Brushes.Header")) [ SAssignNew(TakeStatusBarText, STextBlock) .Text(this, &SFootageIngestWidget::GetTakeCountText) ] ] ] ] // Right pane with queue + SSplitter::Slot() .SizeRule(SSplitter::ESizeRule::FractionOfParent) .Value(0.3f) [ SNew(SVerticalBox) // Button bar with start/stop controls + SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(0.5f) [ SNew(SButton) .OnClicked(this, &SFootageIngestWidget::OnImportTakesClicked) .IsEnabled(this, &SFootageIngestWidget::IsImportTakesEnabled) .ToolTipText(LOCTEXT("FootageIngestImportAllButtonTooltip", "Import all the takes from the queue")) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Import")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(4.0f, 0.0f) [ SNew(STextBlock) .Clipping(EWidgetClipping::ClipToBoundsAlways) .Text(LOCTEXT("FootageIngestImportAllButtonLabel", "Import All")) .Justification(ETextJustify::Left) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] ] ] + SHorizontalBox::Slot() .FillWidth(0.5f) [ //The button for canceling all the takes currently being imported //The cancelled takes should automatically be deleted from the import list SNew(SButton) .OnClicked(this, &SFootageIngestWidget::OnCancelAllImportClicked) .IsEnabled(this, &SFootageIngestWidget::IsCancelAllImportEnabled) .ToolTipText(LOCTEXT("FootageIngestCancelAllButtonTooltip", "Cancel all the takes that are currently importing\nand remove them from the queue")) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("GenericStop")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(4.0f, 0.0f) [ SNew(STextBlock) .Clipping(EWidgetClipping::ClipToBoundsAlways) .Text(LOCTEXT("FootageIngestStopAllButtonLabel", "Stop All")) .Justification(ETextJustify::Left) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] ] ] + SHorizontalBox::Slot() .FillWidth(0.5f) [ //The button for clearing the already imported takes (that now stay in the list) SNew(SButton) .OnClicked(this, &SFootageIngestWidget::OnClearAllImportClicked) .IsEnabled(this, &SFootageIngestWidget::IsClearAllImportEnabled) .ToolTipText(LOCTEXT("FootageIngestClearAllButtonTooltip","Clear from the queue all the takes that are not currently in progress")) .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.XCircle")) ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(4.0f, 0.0f) [ SNew(STextBlock) .Clipping(EWidgetClipping::ClipToBoundsAlways) .Text(LOCTEXT("FootageIngestClearAllButtonLabel", "Clear All")) .Justification(ETextJustify::Left) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ] ] ] ] // Queue view + SVerticalBox::Slot() .FillHeight(1.f) [ SAssignNew(QueueListView, SListView<TSharedPtr<FFootageTakeItem>>) .ListItemsSource(&QueuedTakes) .SelectionMode(ESelectionMode::Multi) .OnSelectionChanged(this, &SFootageIngestWidget::OnQueueListSelectionChanged) .ClearSelectionOnClick(true) .OnGenerateRow_Static(&SFootageQueuedTakeRow::BuildRow, StaticCastWeakPtr<SFootageIngestWidget>(AsWeak())) ] ] ] ]
```

<a id="sym-480246"></a>

## SFootageIngestWidget::Tick

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1538 · function

```
void SFootageIngestWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление SCompoundWidget::Tick с аргументами AllottedGeometry, InCurrentTime, InDeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 1538–1541

```
1540 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-480247"></a>

## SFootageIngestWidget::OnCurrentCaptureSourceChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1543 · function

```
void SFootageIngestWidget::OnCurrentCaptureSourceChanged(TSharedPtr<FFootageCaptureSource> InCaptureSource,ESelectInfo::Type InSelectInfo)
```

AST · строки 1543–1581

```
1549 Записывает в CurrentCaptureSource значение InCaptureSource
1551 Если (!CurrentCaptureSource.IsValid())
1553   Записывает в TargetFolderPickerAssetPath значение FText::FromString("")
1554   Записывает в TargetFolderPickerFullPathOnDisk значение FText::FromString("")
1556 Иначе
1559   Объявляет — FString AssetPath;
1560   Если (!CurrentCaptureSource->AssetPath.IsEmpty())
1562     Записывает в AssetPath значение CurrentCaptureSource->AssetPath
1564   Иначе
1566     Записывает в AssetPath значение GetDefaultAssetPath(InCaptureSource->PackageName)
1569   Записывает в TargetFolderPickerAssetPath значение FText::FromString(AssetPath)
1570   Записывает в TargetFolderPickerFullPathOnDisk значение FText::FromString(PathOnDiskFromAssetPath(AssetPath))
1573 Вызывает TargetFolderTextBox->SetText(TargetFolderPickerAssetPath)
1575 Вызывает PathPickerButton->SetEnabled(CurrentCaptureSource.IsValid())
1577 Вызывает TakeSearchBar->SetText(FText::GetEmpty())
1578 Вызывает SetTakeViewListSource(&GetCurrentTakeList())
1580 Вызывает LoadAlreadyIngestedTakes(CurrentCaptureSource)
```

<a id="sym-480248"></a>

## SFootageIngestWidget::PathOnDiskFromAssetPath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1583 · function

```
FString SFootageIngestWidget::PathOnDiskFromAssetPath(const FString & InAssetPath)
```

AST · строки 1583–1595

```
1585 Объявляет — FPackagePath PackagePath;
1586 Вызывает FPackagePath::TryFromPackageName(InAssetPath, PackagePath)
1587 Вызывает PackagePath.SetHeaderExtension(EPackageExtension::Asset)
1589 Объявляет — FString PackageFullPath = FPaths::ConvertRelativePathToFull(PackagePath.GetLocalFullPath());
1591 Объявляет — FString ParentPath, FileName, FileExtension;
1592 Вызывает FPaths::Split(PackageFullPath, ParentPath, FileName, FileExtension)
1594 Возвращает ParentPath / FileName
```

<a id="sym-480249"></a>

## SFootageIngestWidget::GetDefaultAssetPath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1597 · function

```
FString SFootageIngestWidget::GetDefaultAssetPath(const FName & InCaptureSourcePackageName)
```

AST · строки 1597–1606

```
1599 Объявляет — FString ParentPath, FileName, FileExtension;
1600 Вызывает FPaths::Split(InCaptureSourcePackageName.ToString(), ParentPath, FileName, FileExtension)
1603 Объявляет — FString TargetDir = FString::Format(TEXT("{0}/{1}_Ingested"), { ParentPath, FileName });
1605 Возвращает TargetDir
```

<a id="sym-480250"></a>

## SFootageIngestWidget::SubscribeToCaptureSourceEvents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1608 · function

```
void SFootageIngestWidget::SubscribeToCaptureSourceEvents(TSharedPtr<FFootageCaptureSource> & CaptureSource)
```

AST · строки 1608–1711

```
1610 Вызывает CaptureSource->GetIngester().SubscribeToEvent(FTakeListResetEvent::Name, [Instance = AsWeak(), EventSource = CaptureSource.ToWeakPtr()](TSharedPtr<const FCaptureEvent>) { TSharedPtr<SFootageIngestWidget> SharedInstance = StaticCastSharedPtr<SFootageIngestWidget>(Instance.Pin()); TSharedPtr<FFootageCaptureSource> SharedSource = EventSource.Pin(); if (SharedInstance == nullptr || SharedSource == nullptr) { return; } SharedSource->TakeItems.Empty(); if (SharedSource == SharedInstance->CurrentCaptureSource) { SharedInstance->TakeTileView->RebuildList(); } SharedInstance->IngestedTakesCache.Empty(); })
1629 Вызывает CaptureSource->GetIngester().SubscribeToEvent(FNewTakesAddedEvent::Name, [Instance = AsWeak(), EventSource = CaptureSource.ToWeakPtr()](TSharedPtr<const FCaptureEvent> InEvent) { TSharedPtr<SFootageIngestWidget> SharedInstance = StaticCastSharedPtr<SFootageIngestWidget>(Instance.Pin()); TSharedPtr<FFootageCaptureSource> SharedSource = EventSource.Pin(); if (SharedInstance == nullptr || SharedSource == nullptr) { return; } const FNewTakesAddedEvent* NewTakesAddedEvent = static_cast<const FNewTakesAddedEvent*>(InEvent.Get()); SharedInstance->UpdateTakeList(SharedSource, NewTakesAddedEvent->NewTakes); })
1643 Вызывает CaptureSource->GetIngester().SubscribeToEvent(FThumbnailChangedEvent::Name, [Instance = AsWeak(), EventSource = CaptureSource.ToWeakPtr()](TSharedPtr<const FCaptureEvent> InEvent) { TSharedPtr<SFootageIngestWidget> SharedInstance = StaticCastSharedPtr<SFootageIngestWidget>(Instance.Pin()); TSharedPtr<FFootageCaptureSource> SharedSource = EventSource.Pin(); if (SharedInstance == nullptr || SharedSource == nullptr) { return; } const FThumbnailChangedEvent* ThumbnailChangedEvent = static_cast<const FThumbnailChangedEvent*>(InEvent.Get()); SharedInstance->UpdateThumbnail(*SharedSource, ThumbnailChangedEvent->ChangedTake); })
1657 Вызывает CaptureSource->GetIngester().SubscribeToEvent(FConnectionChangedEvent::Name, [Instance = AsWeak(), EventSource = CaptureSource.ToWeakPtr()](TSharedPtr<const FCaptureEvent> InEvent) { TSharedPtr<SFootageIngestWidget> SharedInstance = StaticCastSharedPtr<SFootageIngestWidget>(Instance.Pin()); TSharedPtr<FFootageCaptureSource> SharedSource = EventSource.Pin(); if (SharedInstance == nullptr || SharedSource == nullptr) { return; } const FConnectionChangedEvent* ConnectionChangedEvent = static_cast<const FConnectionChangedEvent*>(InEvent.Get()); switch (ConnectionChangedEvent->ConnectionState) { case FConnectionChangedEvent::EState::Disconnected: SharedSource->Status = EFootageCaptureSourceStatus::Offline; break; case FConnectionChangedEvent::EState::Connected: SharedSource->Status = EFootageCaptureSourceStatus::Online; break; case FConnectionChangedEvent::EState::Unknown: default: SharedSource->Status = EFootageCaptureSourceStatus::Closed; break; } })
1684 Вызывает CaptureSource->GetIngester().SubscribeToEvent(FRecordingStatusChangedEvent::Name, [Instance = AsWeak(), EventSource = CaptureSource.ToWeakPtr()](TSharedPtr<const FCaptureEvent> InEvent) { TSharedPtr<SFootageIngestWidget> SharedInstance = StaticCastSharedPtr<SFootageIngestWidget>(Instance.Pin()); TSharedPtr<FFootageCaptureSource> SharedSource = EventSource.Pin(); if (SharedInstance == nullptr || SharedSource == nullptr) { return; } const FRecordingStatusChangedEvent* RecordingStatusChangedEvent = static_cast<const FRecordingStatusChangedEvent*>(InEvent.Get()); SharedSource->bIsRecording = RecordingStatusChangedEvent->bIsRecording; })
1698 Вызывает CaptureSource->GetIngester().SubscribeToEvent(FTakesRemovedEvent::Name, [Instance = AsWeak(), EventSource = CaptureSource.ToWeakPtr()](TSharedPtr<const FCaptureEvent> InEvent) { TSharedPtr<SFootageIngestWidget> SharedInstance = StaticCastSharedPtr<SFootageIngestWidget>(Instance.Pin()); TSharedPtr<FFootageCaptureSource> SharedSource = EventSource.Pin(); if (SharedInstance == nullptr || SharedSource == nullptr) { return; } const FTakesRemovedEvent* TakesRemovedEvent = static_cast<const FTakesRemovedEvent*>(InEvent.Get()); SharedInstance->RemoveFromTakeList(SharedSource, TakesRemovedEvent->TakesRemoved); })
```

<a id="sym-480251"></a>

## SFootageIngestWidget::SubscribeToCaptureSourceEvents::__anonddfcd81b0702

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1612 · function

```
SFootageIngestWidget::SubscribeToCaptureSourceEvents::__anonddfcd81b0702(TSharedPtr<const FCaptureEvent>)
```

Лямбда AST · строки 1612–1627

```
1611 Захват лямбды — [Instance = AsWeak(), EventSource = CaptureSource.ToWeakPtr()]
1613 Объявляет — TSharedPtr<SFootageIngestWidget> SharedInstance = StaticCastSharedPtr<SFootageIngestWidget>(Instance.Pin());
1614 Объявляет — TSharedPtr<FFootageCaptureSource> SharedSource = EventSource.Pin();
1615 Если (SharedInstance == nullptr || SharedSource == nullptr)
1617   Завершает вызов без значения
1620 Вызывает SharedSource->TakeItems.Empty()
1621 Если (SharedSource == SharedInstance->CurrentCaptureSource)
1623   Вызывает SharedInstance->TakeTileView->RebuildList()
1626 Вызывает SharedInstance->IngestedTakesCache.Empty()
```

<a id="sym-480252"></a>

## SFootageIngestWidget::SubscribeToCaptureSourceEvents::__anonddfcd81b0802

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1631 · function

```
SFootageIngestWidget::SubscribeToCaptureSourceEvents::__anonddfcd81b0802(TSharedPtr<const FCaptureEvent> InEvent)
```

Лямбда AST · строки 1631–1641

```
1630 Захват лямбды — [Instance = AsWeak(), EventSource = CaptureSource.ToWeakPtr()]
1632 Объявляет — TSharedPtr<SFootageIngestWidget> SharedInstance = StaticCastSharedPtr<SFootageIngestWidget>(Instance.Pin());
1633 Объявляет — TSharedPtr<FFootageCaptureSource> SharedSource = EventSource.Pin();
1634 Если (SharedInstance == nullptr || SharedSource == nullptr)
1636   Завершает вызов без значения
1639 Объявляет — const FNewTakesAddedEvent* NewTakesAddedEvent = static_cast<const FNewTakesAddedEvent*>(InEvent.Get());
1640 Вызывает SharedInstance->UpdateTakeList(SharedSource, NewTakesAddedEvent->NewTakes)
```

<a id="sym-480253"></a>

## SFootageIngestWidget::SubscribeToCaptureSourceEvents::__anonddfcd81b0902

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1645 · function

```
SFootageIngestWidget::SubscribeToCaptureSourceEvents::__anonddfcd81b0902(TSharedPtr<const FCaptureEvent> InEvent)
```

Лямбда AST · строки 1645–1655

```
1644 Захват лямбды — [Instance = AsWeak(), EventSource = CaptureSource.ToWeakPtr()]
1646 Объявляет — TSharedPtr<SFootageIngestWidget> SharedInstance = StaticCastSharedPtr<SFootageIngestWidget>(Instance.Pin());
1647 Объявляет — TSharedPtr<FFootageCaptureSource> SharedSource = EventSource.Pin();
1648 Если (SharedInstance == nullptr || SharedSource == nullptr)
1650   Завершает вызов без значения
1653 Объявляет — const FThumbnailChangedEvent* ThumbnailChangedEvent = static_cast<const FThumbnailChangedEvent*>(InEvent.Get());
1654 Вызывает SharedInstance->UpdateThumbnail(*SharedSource, ThumbnailChangedEvent->ChangedTake)
```

<a id="sym-480254"></a>

## SFootageIngestWidget::SubscribeToCaptureSourceEvents::__anonddfcd81b0a02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1659 · function

```
SFootageIngestWidget::SubscribeToCaptureSourceEvents::__anonddfcd81b0a02(TSharedPtr<const FCaptureEvent> InEvent)
```

Лямбда AST · строки 1659–1682

```
1658 Захват лямбды — [Instance = AsWeak(), EventSource = CaptureSource.ToWeakPtr()]
1660 Объявляет — TSharedPtr<SFootageIngestWidget> SharedInstance = StaticCastSharedPtr<SFootageIngestWidget>(Instance.Pin());
1661 Объявляет — TSharedPtr<FFootageCaptureSource> SharedSource = EventSource.Pin();
1662 Если (SharedInstance == nullptr || SharedSource == nullptr)
1664   Завершает вызов без значения
1667 Объявляет — const FConnectionChangedEvent* ConnectionChangedEvent = static_cast<const FConnectionChangedEvent*>(InEvent.Get());
1669 Выбор ветви — switch (ConnectionChangedEvent->ConnectionState)
1671   Ветка FConnectionChangedEvent::EState::Disconnected
1672     Записывает в SharedSource->Status значение EFootageCaptureSourceStatus::Offline
1673     Выходит из ближайшего цикла или switch — break;
1674   Ветка FConnectionChangedEvent::EState::Connected
1675     Записывает в SharedSource->Status значение EFootageCaptureSourceStatus::Online
1676     Выходит из ближайшего цикла или switch — break;
1677   Ветка FConnectionChangedEvent::EState::Unknown
1678   Ветка default
1679     Записывает в SharedSource->Status значение EFootageCaptureSourceStatus::Closed
1680     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-480255"></a>

## SFootageIngestWidget::SubscribeToCaptureSourceEvents::__anonddfcd81b0b02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1686 · function

```
SFootageIngestWidget::SubscribeToCaptureSourceEvents::__anonddfcd81b0b02(TSharedPtr<const FCaptureEvent> InEvent)
```

Лямбда AST · строки 1686–1696

```
1685 Захват лямбды — [Instance = AsWeak(), EventSource = CaptureSource.ToWeakPtr()]
1687 Объявляет — TSharedPtr<SFootageIngestWidget> SharedInstance = StaticCastSharedPtr<SFootageIngestWidget>(Instance.Pin());
1688 Объявляет — TSharedPtr<FFootageCaptureSource> SharedSource = EventSource.Pin();
1689 Если (SharedInstance == nullptr || SharedSource == nullptr)
1691   Завершает вызов без значения
1694 Объявляет — const FRecordingStatusChangedEvent* RecordingStatusChangedEvent = static_cast<const FRecordingStatusChangedEvent*>(InEvent.Get());
1695 Записывает в SharedSource->bIsRecording значение RecordingStatusChangedEvent->bIsRecording
```

<a id="sym-480256"></a>

## SFootageIngestWidget::SubscribeToCaptureSourceEvents::__anonddfcd81b0c02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1700 · function

```
SFootageIngestWidget::SubscribeToCaptureSourceEvents::__anonddfcd81b0c02(TSharedPtr<const FCaptureEvent> InEvent)
```

Лямбда AST · строки 1700–1710

```
1699 Захват лямбды — [Instance = AsWeak(), EventSource = CaptureSource.ToWeakPtr()]
1701 Объявляет — TSharedPtr<SFootageIngestWidget> SharedInstance = StaticCastSharedPtr<SFootageIngestWidget>(Instance.Pin());
1702 Объявляет — TSharedPtr<FFootageCaptureSource> SharedSource = EventSource.Pin();
1703 Если (SharedInstance == nullptr || SharedSource == nullptr)
1705   Завершает вызов без значения
1708 Объявляет — const FTakesRemovedEvent* TakesRemovedEvent = static_cast<const FTakesRemovedEvent*>(InEvent.Get());
1709 Вызывает SharedInstance->RemoveFromTakeList(SharedSource, TakesRemovedEvent->TakesRemoved)
```

<a id="sym-480257"></a>

## SFootageIngestWidget::CanClose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1713 · function

```
bool SFootageIngestWidget::CanClose()
```

AST · строки 1713–1750

```
1715 Объявляет — bool bIsImporting = false;
1717 Перебор — for (TSharedPtr<FFootageCaptureSource>& CaptureSource : CaptureSources)
1719   Обновляет bIsImporting операцией |= с CaptureSource->bImporting
1722 Если (bIsImporting)
1724   Объявляет — FTextBuilder TextBuilder;
1725   Вызывает TextBuilder.AppendLine(LOCTEXT("FootageIngestIsImportingDialog_Text", "Some of the takes are being imported and will be canceled."))
1726   Вызывает TextBuilder.AppendLine()
1728   Вызывает TextBuilder.AppendLine(LOCTEXT("FootageIngestIsImportingDialog_Takes", "Takes being imported:"))
1729   Вызывает TextBuilder.Indent()
1731   Перебор — for (TSharedPtr<FFootageTakeItem> QueuedTake : QueuedTakes)
1733     Если (QueuedTake->Status == EFootageTakeItemStatus::Ingest_Active)
1735       Вызывает TextBuilder.AppendLine(QueuedTake->Name)
1739   Вызывает TextBuilder.Unindent()
1740   Вызывает TextBuilder.AppendLine()
1741   Вызывает TextBuilder.AppendLine(LOCTEXT("FootageIngestIsImportingDialog_Question", "Are you sure you want to continue?"))
1743   Объявляет — EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgType::YesNo, TextBuilder.ToText());
1746   Возвращает Response == EAppReturnType::Yes
1749 Возвращает true
```

<a id="sym-480258"></a>

## SFootageIngestWidget::OnClose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1752 · function

```
void SFootageIngestWidget::OnClose()
```

AST · строки 1752–1763

```
1755 Перебор — for (TSharedPtr<FFootageCaptureSource>& CaptureSource : CaptureSources)
1757   Вызывает ensureMsgf(CaptureSource, TEXT("Capture source is nullptr"))
1758   Если (CaptureSource)
1760     Вызывает CaptureSource->GetIngester().UnsubscribeAll()
```

<a id="sym-480259"></a>

## SFootageIngestWidget::OnCaptureSourcesChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1765 · function

```
void SFootageIngestWidget::OnCaptureSourcesChanged(TArray<TSharedPtr<FFootageCaptureSource>> InCaptureSources)
```

AST · строки 1765–1810

```
1767 Объявляет — TArray<FFootageCaptureSource*> SourcesRemoved;
1768 Перебор — for (TSharedPtr<FFootageCaptureSource>& CaptureSource : CaptureSources)
1770   Если (!InCaptureSources.Contains(CaptureSource))
1772     Вызывает SourcesRemoved.Add(CaptureSource.Get())
1776 Если (!SourcesRemoved.IsEmpty())
1778   Объявляет — TArray<TSharedPtr<FFootageTakeItem>> TakesToUnqueue;
1779   Перебор — for (TSharedPtr<FFootageTakeItem> QueuedItem : QueuedTakes)
1781     Если (SourcesRemoved.Contains(QueuedItem->CaptureSource.Get()))
1783       Вызывает TakesToUnqueue.Add(QueuedItem)
1787   Если (!TakesToUnqueue.IsEmpty())
1789     Вызывает UnqueueTakes(MoveTemp(TakesToUnqueue))
1791     Если (QueuedTakes.IsEmpty())
1793       Записывает в bImportingTakes значение false
1799 Перебор — for (TSharedPtr<FFootageCaptureSource>& CaptureSource : InCaptureSources)
1801   Если (!CaptureSources.Contains(CaptureSource))
1803     Вызывает SubscribeToCaptureSourceEvents(CaptureSource)
1807 Записывает в CaptureSources значение MoveTemp(InCaptureSources)
```

<a id="sym-480260"></a>

## SFootageIngestWidget::OnCaptureSourceUpdated

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1812 · function

```
void SFootageIngestWidget::OnCaptureSourceUpdated(TSharedPtr<FFootageCaptureSource> InCaptureSource)
```

AST · строки 1812–1832

```
1814 Если (CaptureSources.Contains(InCaptureSource))
1816   Вызывает SubscribeToCaptureSourceEvents(InCaptureSource)
1818   Вызывает UnqueueTakes(InCaptureSource->TakeItems)
1820   Если (QueuedTakes.IsEmpty())
1822     Записывает в bImportingTakes значение false
1825   Вызывает InCaptureSource->TakeItems.Empty()
1827   Если (CurrentCaptureSource == InCaptureSource)
1829     Вызывает TakeTileView->RebuildList()
```

<a id="sym-480261"></a>

## SFootageIngestWidget::OnTakeViewSelectionChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1834 · function

```
void SFootageIngestWidget::OnTakeViewSelectionChanged(TSharedPtr<FFootageTakeItem> InTakeItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 1834–1840

```
1836 Если (InSelectInfo != ESelectInfo::Type::Direct && QueueListView.IsValid())
1838   Вызывает QueueListView->ClearSelection()
```

<a id="sym-480262"></a>

## SFootageIngestWidget::OnQueueListSelectionChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1842 · function

```
void SFootageIngestWidget::OnQueueListSelectionChanged(TSharedPtr<FFootageTakeItem> InTakeItem,ESelectInfo::Type InSelectInfo)
```

AST · строки 1842–1848

```
1844 Если (InSelectInfo != ESelectInfo::Type::Direct && TakeTileView.IsValid())
1846   Вызывает TakeTileView->ClearSelection()
```

<a id="sym-480263"></a>

## SFootageIngestWidget::OnTakeFilterTextCommitted

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1850 · function

```
void SFootageIngestWidget::OnTakeFilterTextCommitted(const FText & InSearchText,ETextCommit::Type InCommitType)
```

Передаёт управление OnTakeFilterTextChanged с аргументами InSearchText. Сам вызов записан как отдельная инструкция.

AST · строки 1850–1853

```
1852 Вызывает OnTakeFilterTextChanged(InSearchText)
```

<a id="sym-480264"></a>

## SFootageIngestWidget::OnTakeFilterTextChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1855 · function

```
void SFootageIngestWidget::OnTakeFilterTextChanged(const FText & InSearchText)
```

AST · строки 1855–1885

```
1857 Записывает в TakeFilterText значение InSearchText
1859 Если (TakeFilterText.IsEmpty())
1861   Вызывает SetTakeViewListSource(&GetCurrentTakeList())
1863 Иначе
1865   Вызывает TakeItems_Filtered.Empty()
1867   Объявляет — TArray<FString> ItemsToSearch;
1868   Вызывает TakeFilterText.ToString().ParseIntoArray(ItemsToSearch, TEXT(" "))
1870   Перебор — for (const FString& ItemToSearch : ItemsToSearch)
1872     Перебор — for (const TSharedPtr<FFootageTakeItem>& Item : GetCurrentTakeList())
1874       Если (Item->Name.ToString().Contains(ItemToSearch))
1876         Вызывает TakeItems_Filtered.AddUnique(Item)
1881   Вызывает SetTakeViewListSource(&TakeItems_Filtered)
1884 Вызывает TakeTileView->RebuildList()
```

<a id="sym-480265"></a>

## SFootageIngestWidget::GetTakeCountText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1887 · function

```
FText SFootageIngestWidget::GetTakeCountText() const
```

AST · строки 1887–1918

```
1889 Объявляет — const int32 NumTakes = TakeViewListSource->Num();
1890 Объявляет — const int32 NumSelectedTakes = TakeTileView.IsValid() ? TakeTileView->GetNumItemsSelected() : 0;
1892 Объявляет — FText Result = FText::GetEmpty();
1894 Если (NumSelectedTakes == 0)
1896   Если (NumTakes == 1)
1898     Записывает в Result значение LOCTEXT("TakeCountLabelSingular", "1 Footage Item")
1900   Иначе
1902     Записывает в Result значение FText::Format(LOCTEXT("TakeCountLabelPlural", "{0} Footage Items"), FText::AsNumber(NumTakes))
1905 Иначе
1907   Если (NumTakes == 1)
1909     Записывает в Result значение FText::Format(LOCTEXT("TakeCountLabelSingularPlusSelection", "1 Footage Item ({0} selected)"), FText::AsNumber(NumSelectedTakes))
1911   Иначе
1913     Записывает в Result значение FText::Format(LOCTEXT("TakeCountLabelPluralPlusSelection", "{0} Footage Items ({1} selected)"), FText::AsNumber(NumTakes), FText::AsNumber(NumSelectedTakes))
1917 Возвращает Result
```

<a id="sym-480266"></a>

## SFootageIngestWidget::OnImportTakesClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1920 · function

```
FReply SFootageIngestWidget::OnImportTakesClicked()
```

AST · строки 1920–1971

```
1922 Перебор — for (TSharedPtr<FFootageCaptureSource> Src : CaptureSources)
1924   Если (Src->GetIngester().CanIngestTakes())
1926     Объявляет — TArray<TakeId> TakeIdsToImport = TArray<TakeId>();
1927     Объявляет — TArray<TSharedPtr<FFootageTakeItem>> TakesAlreadyImported;
1928     Перебор — for (TSharedPtr<FFootageTakeItem> TakeItem : Src->TakeItems)
1931       Если (TakeItem->Status == EFootageTakeItemStatus::Queued || TakeItem->Status == EFootageTakeItemStatus::Ingest_Failed || TakeItem->Status == EFootageTakeItemStatus::Ingest_Canceled || TakeItem->Status == EFootageTakeItemStatus::Ingest_Succeeded || TakeItem->Status == EFootageTakeItemStatus::Ingest_Succeeded_with_Warnings)
1937         Если (CheckIfTakeShouldBeIngested(Src->Name.ToString(), TakeItem->TakeId))
1939           Вызывает TakesAlreadyImported.Add(TakeItem)
1941         Иначе
1943           Вызывает TakeIdsToImport.Emplace(TakeItem->TakeId)
1944           Записывает в TakeItem->Status значение EFootageTakeItemStatus::Ingest_Active
1949     Если (PresentDialogForIngestedTakes(TakesAlreadyImported))
1951       Перебор — for (TSharedPtr<FFootageTakeItem> TakeItem : TakesAlreadyImported)
1953         Вызывает TakeIdsToImport.Emplace(TakeItem->TakeId)
1954         Записывает в TakeItem->Status значение EFootageTakeItemStatus::Ingest_Active
1958     Если (!TakeIdsToImport.IsEmpty())
1960       Объявляет — using namespace UE::MetaHuman;
1961       Объявляет — FIngester::FGetTakesCallbackPerTake DelegatePerTake = FIngester::FGetTakesCallbackPerTake::Type::CreateSP(this, &SFootageIngestWidget::OnGetTakeImported);
1962       Объявляет — bool GetTakesStarted = Src->GetIngester().GetTakes(TakeIdsToImport, MoveTemp(DelegatePerTake));
1964       Записывает в Src->bImporting значение GetTakesStarted
1965       Записывает в bImportingTakes значение GetTakesStarted
1970 Возвращает FReply::Handled()
```

<a id="sym-480267"></a>

## SFootageIngestWidget::OnGetTakeImported

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 1973 · function

```
void SFootageIngestWidget::OnGetTakeImported(FMetaHumanCapturePerTakeVoidResult InResult)
```

AST · строки 1973–2019

```
1975 Объявляет — const TakeId ImportedTakeId = InResult.TakeId;
1977 Объявляет — EFootageTakeItemStatus Status = EFootageTakeItemStatus::Ingest_Succeeded;
1978 Объявляет — FString StatusMessage;
1980 Если (!InResult.Result.bIsValid)
1982   Если (InResult.Result.Code == EMetaHumanCaptureError::AbortedByUser)
1984     Записывает в Status значение EFootageTakeItemStatus::Ingest_Canceled
1986   Иначе
1986     Если (InResult.Result.Code == EMetaHumanCaptureError::Warning)
1988       Записывает в Status значение EFootageTakeItemStatus::Ingest_Succeeded_with_Warnings
1989       Записывает в StatusMessage значение MoveTemp(InResult.Result.Message)
1991     Иначе
1993       Записывает в Status значение EFootageTakeItemStatus::Ingest_Failed
1994       Записывает в StatusMessage значение MoveTemp(InResult.Result.Message)
1998 Перебор — for (TSharedPtr<FFootageTakeItem>& Item : QueuedTakes)
2000   Если (Item->TakeId == ImportedTakeId && Status != EFootageTakeItemStatus::Ingest_Succeeded)
2003     Если (Status == EFootageTakeItemStatus::Ingest_Canceled)
2005       Вызывает UE_LOGF(LogCaptureManager, Log, "Ingest for take %ls was aborted by user", *Item->Name.ToString())
2007     Иначе
2007       Если (Status == EFootageTakeItemStatus::Ingest_Succeeded_with_Warnings)
2009         Вызывает UE_LOGF(LogCaptureManager, Warning, "Ingest for take %ls produced warnings: '%ls'", *Item->Name.ToString(), *StatusMessage)
2011       Иначе
2013         Вызывает UE_LOGF(LogCaptureManager, Error, "Ingest for take %ls failed: '%ls'", *Item->Name.ToString(), *StatusMessage)
2015     Записывает в Item->Status значение Status
2016     Записывает в Item->StatusMessage значение MoveTemp(StatusMessage)
```

<a id="sym-480268"></a>

## SFootageIngestWidget::IsImportTakesEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2021 · function

```
bool SFootageIngestWidget::IsImportTakesEnabled() const
```

AST · строки 2021–2024

```
2023 Возвращает !bImportingTakes && !QueuedTakes.IsEmpty()
```

<a id="sym-480269"></a>

## SFootageIngestWidget::OnCancelAllImportClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2026 · function

```
FReply SFootageIngestWidget::OnCancelAllImportClicked()
```

AST · строки 2026–2038

```
2028 Перебор — for (TSharedPtr<FFootageCaptureSource> Src : CaptureSources)
2030   Если (Src->bImporting && Src->GetIngester().CanCancel())
2032     Объявляет — TArray<int32> EmptyList;
2033     Вызывает Src->GetIngester().CancelProcessing(EmptyList)
2037 Возвращает FReply::Handled()
```

<a id="sym-480270"></a>

## SFootageIngestWidget::OnClearAllImportClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2040 · function

```
FReply SFootageIngestWidget::OnClearAllImportClicked()
```

AST · строки 2040–2085

```
2042 Объявляет — bool bRefreshQueueView = false;
2044 Если (QueueListView.IsValid())
2047   Объявляет — TArrayView<const TSharedPtr<FFootageTakeItem>> Takes = QueueListView->GetItems();
2049   Объявляет — bool bSomeFailed = false;
2050   Перебор — for (TSharedPtr<FFootageTakeItem> Take : Takes)
2052     Если (Take->Status == EFootageTakeItemStatus::Ingest_Failed)
2054       Записывает в bSomeFailed значение true
2055       Выходит из ближайшего цикла или switch — break;
2059   Если (bSomeFailed)
2061     Если (EAppReturnType::Ok != FMessageDialog::Open(EAppMsgType::OkCancel, LOCTEXT("FootageIngestClearAllDialog", "Some of the takes failed to import.\nAre you sure you want to clear the list?")))
2064       Возвращает FReply::Handled()
2068   Объявляет — TArray<TSharedPtr<FFootageTakeItem>> TakesToUnqueue;
2069   Перебор — for (TSharedPtr<FFootageTakeItem> Take : Takes)
2071     Если (Take->Status == EFootageTakeItemStatus::Queued || Take->Status == EFootageTakeItemStatus::Ingest_Succeeded || Take->Status == EFootageTakeItemStatus::Ingest_Succeeded_with_Warnings || Take->Status == EFootageTakeItemStatus::Ingest_Canceled || Take->Status == EFootageTakeItemStatus::Ingest_Failed)
2077       Вызывает TakesToUnqueue.Add(Take)
2081   Вызывает UnqueueTakes(MoveTemp(TakesToUnqueue))
2084 Возвращает FReply::Handled()
```

<a id="sym-480271"></a>

## SFootageIngestWidget::IsCancelAllImportEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2087 · function

```
bool SFootageIngestWidget::IsCancelAllImportEnabled() const
```

AST · строки 2087–2090

```
2089 Возвращает bImportingTakes
```

<a id="sym-480272"></a>

## SFootageIngestWidget::IsClearAllImportEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2092 · function

```
bool SFootageIngestWidget::IsClearAllImportEnabled() const
```

AST · строки 2092–2095

```
2094 Возвращает !bImportingTakes && !QueuedTakes.IsEmpty()
```

<a id="sym-480273"></a>

## SFootageIngestWidget::SetDefaultAssetCreationPath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2097 · function

```
void SFootageIngestWidget::SetDefaultAssetCreationPath(const FString & InDefaultAssetCreationPath)
```

AST · строки 2097–2101

```
2100 Записывает в DefaultAssetCreationPath значение InDefaultAssetCreationPath / FString()
```

<a id="sym-480274"></a>

## SFootageIngestWidget::OnQueueButtonClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2103 · function

```
FReply SFootageIngestWidget::OnQueueButtonClicked()
```

AST · строки 2103–2179

```
2105 Если (CurrentCaptureSource.IsValid())
2112   Объявляет — const FString TargetPath = FPaths::GetPath(TargetFolderPickerAssetPath.ToString()) / FString();
2115   Если (!TargetPath.StartsWith(DefaultAssetCreationPath))
2117     Объявляет — const FText Message = LOCTEXT("IngestLocationOutsideProject", "Cannot ingest to read-only location outside of the current project.\nCurrent target is {0} when {1} is expected");
2120     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(Message, FText::FromString(TargetPath), FText::FromString(DefaultAssetCreationPath)))
2121     Возвращает FReply::Handled()
2124   Вызывает CurrentCaptureSource->GetIngester().SetTargetPath(TargetFolderPickerFullPathOnDisk.ToString(), TargetFolderPickerAssetPath.ToString())
2125   Записывает в CurrentCaptureSource->AssetPath значение TargetFolderPickerAssetPath.ToString()
2128 Объявляет — bool bRefreshQueueView = false;
2130 Если (TakeTileView.IsValid() && TakeTileView->GetNumItemsSelected() > 0)
2132   Объявляет — TArray<TSharedPtr<FFootageTakeItem>> SelectedTakes = TakeTileView->GetSelectedItems();
2134   Перебор — for (TSharedPtr<FFootageTakeItem> Take : SelectedTakes)
2136     Если (Take->Status == EFootageTakeItemStatus::Unqueued)
2138       Записывает в Take->Status значение EFootageTakeItemStatus::Queued
2139       Записывает в Take->DestinationFolder значение TargetFolderPickerAssetPath
2140       Вызывает QueuedTakes.Emplace(Take)
2141       Записывает в bRefreshQueueView значение true
2143     Иначе
2143       Если (Take->Status == EFootageTakeItemStatus::Queued)
2146         Записывает в Take->DestinationFolder значение TargetFolderPickerAssetPath
2147         Записывает в bRefreshQueueView значение true
2151 Иначе
2151   Если (QueueListView.IsValid() && QueueListView->GetNumItemsSelected() > 0)
2153     Объявляет — TArray<TSharedPtr<FFootageTakeItem>> SelectedTakes = QueueListView->GetSelectedItems();
2155     Перебор — for (TSharedPtr<FFootageTakeItem> Take : SelectedTakes)
2159       Если (Take->Status == EFootageTakeItemStatus::Queued || Take->Status == EFootageTakeItemStatus::Ingest_Succeeded || Take->Status == EFootageTakeItemStatus::Ingest_Failed || Take->Status == EFootageTakeItemStatus::Ingest_Canceled || Take->Status == EFootageTakeItemStatus::Ingest_Succeeded_with_Warnings)
2165         Записывает в Take->Status значение EFootageTakeItemStatus::Unqueued
2166         Записывает в Take->DestinationFolder значение FText::GetEmpty()
2167         Вызывает QueuedTakes.Remove(Take)
2168         Записывает в bRefreshQueueView значение true
2173 Если (bRefreshQueueView)
2175   Вызывает QueueListView->RebuildList()
2178 Возвращает FReply::Handled()
```

<a id="sym-480275"></a>

## SFootageIngestWidget::IsQueueButtonEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2181 · function

```
bool SFootageIngestWidget::IsQueueButtonEnabled() const
```

AST · строки 2181–2186

```
2183 Объявляет — bool bTakesSelected = (TakeTileView.IsValid() && TakeTileView->GetNumItemsSelected() > 0) || (QueueListView.IsValid() && QueueListView->GetNumItemsSelected() > 0);
2185 Возвращает bTakesSelected && !bImportingTakes
```

<a id="sym-480276"></a>

## SFootageIngestWidget::GetQueueButtonIcon

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2188 · function

```
const FSlateBrush * SFootageIngestWidget::GetQueueButtonIcon() const
```

AST · строки 2188–2196

```
2190 Если (QueueListView.IsValid() && QueueListView->GetNumItemsSelected() > 0)
2192   Возвращает FAppStyle::Get().GetBrush("Icons.Minus")
2195 Возвращает FAppStyle::Get().GetBrush("Icons.Plus")
```

<a id="sym-480277"></a>

## SFootageIngestWidget::GetQueueButtonText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2198 · function

```
FText SFootageIngestWidget::GetQueueButtonText() const
```

AST · строки 2198–2206

```
2200 Если (QueueListView.IsValid() && QueueListView->GetNumItemsSelected() > 0)
2202   Возвращает LOCTEXT("FootageIngestRemoveFromQueue", "Remove From Queue")
2205 Возвращает LOCTEXT("FootageIngestAddToQueue", "Add To Queue")
```

<a id="sym-480278"></a>

## SFootageIngestWidget::GetQueueButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2208 · function

```
FText SFootageIngestWidget::GetQueueButtonTooltip() const
```

AST · строки 2208–2238

```
2210 Объявляет — FText AddToQueueTooltip = LOCTEXT("AddToQueueToolTip", "Add selected take(s) to import queue.");
2211 Если (IsCurrentCaptureSourceAssetValid())
2213   Если (QueueListView.IsValid() && QueueListView->GetNumItemsSelected() > 0)
2215     Возвращает LOCTEXT("RemoveFromQueueToolTip", "Remove selected take(s) from import queue.")
2218   Если (TakeTileView.IsValid())
2220     Если (TakeTileView->GetNumItemsSelected() == 0)
2222       Возвращает FText::Format(LOCTEXT("AddToQueueSelectTakesToolTip", "{0}\n\nTo enable this option, select some takes."), AddToQueueTooltip)
2224     Иначе
2226       Возвращает AddToQueueTooltip
2229   Иначе
2231     Возвращает FText()
2234 Иначе
2236   Возвращает FText::Format(LOCTEXT("AddToQueueSelectSourceToolTip", "{0}\n\nTo enable this option, please select a Capture Source."), AddToQueueTooltip)
```

<a id="sym-480279"></a>

## SFootageIngestWidget::GetTargetFolderPickerPathTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2240 · function

```
FText SFootageIngestWidget::GetTargetFolderPickerPathTooltip() const
```

AST · строки 2240–2252

```
2242 Объявляет — FText FolderPickerPathTooltip = LOCTEXT("TargetFolderPickerToolTip", "This is the path takes added to the queue will be imported to.");
2243 Если (IsCurrentCaptureSourceAssetValid())
2245   Возвращает FolderPickerPathTooltip
2247 Иначе
2249   Возвращает FText::Format(LOCTEXT("TargetFolderPickerSelectSourceToolTip", "{0}\n\nTo enable this option, please select a Capture Source"), FolderPickerPathTooltip)
```

<a id="sym-480280"></a>

## SFootageIngestWidget::IsCurrentCaptureSourceAssetValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2254 · function

```
bool SFootageIngestWidget::IsCurrentCaptureSourceAssetValid() const
```

Возвращает результат CurrentCaptureSource.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2254–2257

```
2256 Возвращает CurrentCaptureSource.IsValid()
```

<a id="sym-480281"></a>

## SFootageIngestWidget::UpdateTakeList

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2259 · function

```
void SFootageIngestWidget::UpdateTakeList(TSharedPtr<FFootageCaptureSource> InCaptureSource,const TArray<TakeId> & NewTakes)
```

AST · строки 2259–2326

```
2261 Объявляет — bool bRefreshTakeView = false;
2262 Объявляет — FMetaHumanTakeInfo TakeInfo;
2264 Если (InCaptureSource)
2267   Перебор — for (TakeId NewTake : NewTakes)
2269     Если (InCaptureSource->GetIngester().GetTakeInfo(NewTake, TakeInfo))
2271       Объявляет — TSharedPtr<FFootageTakeItem> TakeItem = MakeShared<FFootageTakeItem>();
2272       Записывает в TakeItem->Name значение FText::FromString(TakeInfo.Name)
2273       Записывает в TakeItem->TakeId значение TakeInfo.Id
2274       Записывает в TakeItem->NumFrames значение TakeInfo.NumFrames
2275       Если (!TakeInfo.RawThumbnailData.IsEmpty())
2277         Вызывает LoadThumbnail(TakeInfo.RawThumbnailData, TakeItem)
2280       Записывает в TakeItem->Status значение TakeInfo.Issues.IsEmpty() ? EFootageTakeItemStatus::Unqueued : EFootageTakeItemStatus::Warning
2281       Записывает в TakeItem->StatusMessage значение !TakeInfo.Issues.IsEmpty() ? FText::Join(FText::FromString(TEXT("\n")), TakeInfo.Issues).ToString() : TEXT("")
2283       Записывает в TakeItem->CaptureSource значение InCaptureSource
2285       Вызывает InCaptureSource->TakeItems.Emplace(TakeItem)
2287       Вызывает CheckIfTakeIsAlreadyIngested(TakeItem)
2289       Записывает в bRefreshTakeView значение true
2293   Вызывает InCaptureSource->TakeItems.Sort([CaptureSource = InCaptureSource.Get()](const TSharedPtr<FFootageTakeItem>& InLeft, const TSharedPtr<FFootageTakeItem>& InRight) { FMetaHumanTakeInfo LeftTakeInfo; CaptureSource->GetIngester().GetTakeInfo(InLeft->TakeId, LeftTakeInfo); FMetaHumanTakeInfo RightTakeInfo; CaptureSource->GetIngester().GetTakeInfo(InRight->TakeId, RightTakeInfo); if (LeftTakeInfo.Date.GetTicks() == RightTakeInfo.Date.GetTicks()) { return InLeft->Name.ToString() < InRight->Name.ToString(); } return LeftTakeInfo.Date.GetTicks() > RightTakeInfo.Date.GetTicks(); })
2309   Если (InCaptureSource == CurrentCaptureSource && bRefreshTakeView)
2311     Перебор — for (const TSharedPtr<FFootageTakeItem>& TakeItem : CurrentCaptureSource->TakeItems)
2313       Если (!TakeFilterText.IsEmpty())
2315         Если (TakeItem->Name.ToString().Contains(TakeFilterText.ToString()))
2317           Вызывает TakeItems_Filtered.Emplace(TakeItem)
2323     Вызывает TakeTileView->RebuildList()
```

<a id="sym-480282"></a>

## SFootageIngestWidget::UpdateTakeList::__anonddfcd81b0d02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2294 · function

```
SFootageIngestWidget::UpdateTakeList::__anonddfcd81b0d02(const TSharedPtr<FFootageTakeItem>& InLeft, const TSharedPtr<FFootageTakeItem>& InRight)
```

Лямбда AST · строки 2294–2307

```
2293 Захват лямбды — [CaptureSource = InCaptureSource.Get()]
2295 Объявляет — FMetaHumanTakeInfo LeftTakeInfo;
2296 Вызывает CaptureSource->GetIngester().GetTakeInfo(InLeft->TakeId, LeftTakeInfo)
2298 Объявляет — FMetaHumanTakeInfo RightTakeInfo;
2299 Вызывает CaptureSource->GetIngester().GetTakeInfo(InRight->TakeId, RightTakeInfo)
2301 Если (LeftTakeInfo.Date.GetTicks() == RightTakeInfo.Date.GetTicks())
2303   Возвращает InLeft->Name.ToString() < InRight->Name.ToString()
2306 Возвращает LeftTakeInfo.Date.GetTicks() > RightTakeInfo.Date.GetTicks()
```

<a id="sym-480283"></a>

## SFootageIngestWidget::RemoveFromTakeList

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2328 · function

```
void SFootageIngestWidget::RemoveFromTakeList(TSharedPtr<FFootageCaptureSource> InCaptureSource,const TArray<TakeId> & RemovedTakes)
```

AST · строки 2328–2389

```
2330 Если (InCaptureSource)
2332   Объявляет — bool bRefreshTakeView = false;
2334   Перебор — for (TakeId RemovedTakeId : RemovedTakes)
2336     Объявляет — int32 Index = InCaptureSource->TakeItems.IndexOfByPredicate([RemovedTakeId](const TSharedPtr<FFootageTakeItem>& InElem) { return InElem->TakeId == RemovedTakeId; });
2341     Если (Index == INDEX_NONE)
2343       Завершает вызов без значения
2347     Вызывает UnqueueTake(InCaptureSource->TakeItems[Index], true)
2350     Объявляет — FString Name = InCaptureSource->Name.ToString();
2351     Если (IngestedTakesCache.Contains(Name))
2353       Вызывает IngestedTakesCache[Name].Remove(Index)
2357     Вызывает InCaptureSource->TakeItems.RemoveAt(Index)
2359     Записывает в bRefreshTakeView значение true
2362   Вызывает InCaptureSource->TakeItems.Sort([CaptureSource = InCaptureSource.Get()](const TSharedPtr<FFootageTakeItem>& InLeft, const TSharedPtr<FFootageTakeItem>& InRight) { FMetaHumanTakeInfo LeftTakeInfo; CaptureSource->GetIngester().GetTakeInfo(InLeft->TakeId, LeftTakeInfo); FMetaHumanTakeInfo RightTakeInfo; CaptureSource->GetIngester().GetTakeInfo(InRight->TakeId, RightTakeInfo); return LeftTakeInfo.Date.GetTicks() > RightTakeInfo.Date.GetTicks(); })
2372   Если (InCaptureSource == CurrentCaptureSource && bRefreshTakeView)
2374     Перебор — for (const TSharedPtr<FFootageTakeItem>& TakeItem : CurrentCaptureSource->TakeItems)
2376       Если (!TakeFilterText.IsEmpty())
2378         Если (TakeItem->Name.ToString().Contains(TakeFilterText.ToString()))
2380           Вызывает TakeItems_Filtered.Emplace(TakeItem)
2386     Вызывает TakeTileView->RebuildList()
```

<a id="sym-480284"></a>

## SFootageIngestWidget::RemoveFromTakeList::__anonddfcd81b0e02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2337 · function

```
SFootageIngestWidget::RemoveFromTakeList::__anonddfcd81b0e02(const TSharedPtr<FFootageTakeItem>& InElem)
```

Лямбда AST · строки 2337–2339

```
2336 Захват лямбды — [RemovedTakeId]
2338 Возвращает InElem->TakeId == RemovedTakeId
```

<a id="sym-480285"></a>

## SFootageIngestWidget::RemoveFromTakeList::__anonddfcd81b0f02

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2363 · function

```
SFootageIngestWidget::RemoveFromTakeList::__anonddfcd81b0f02(const TSharedPtr<FFootageTakeItem>& InLeft, const TSharedPtr<FFootageTakeItem>& InRight)
```

Лямбда AST · строки 2363–2370

```
2362 Захват лямбды — [CaptureSource = InCaptureSource.Get()]
2364 Объявляет — FMetaHumanTakeInfo LeftTakeInfo;
2365 Вызывает CaptureSource->GetIngester().GetTakeInfo(InLeft->TakeId, LeftTakeInfo)
2367 Объявляет — FMetaHumanTakeInfo RightTakeInfo;
2368 Вызывает CaptureSource->GetIngester().GetTakeInfo(InRight->TakeId, RightTakeInfo)
2369 Возвращает LeftTakeInfo.Date.GetTicks() > RightTakeInfo.Date.GetTicks()
```

<a id="sym-480286"></a>

## SFootageIngestWidget::GetCurrentTakeList

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2391 · function

```
TArray<TSharedPtr<FFootageTakeItem>> & SFootageIngestWidget::GetCurrentTakeList()
```

Границы Ctags · строки 2391–2394

```
2393 Возвращает CurrentCaptureSource.IsValid() ? CurrentCaptureSource->TakeItems : TakeItems_Null
```

<a id="sym-480287"></a>

## SFootageIngestWidget::SetTakeViewListSource

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2396 · function

```
void SFootageIngestWidget::SetTakeViewListSource(TArray<TSharedPtr<FFootageTakeItem>> * InListSource)
```

AST · строки 2396–2400

```
2398 Записывает в TakeViewListSource значение InListSource
2399 Вызывает TakeTileView->SetItemsSource(TakeViewListSource)
```

<a id="sym-480288"></a>

## SFootageIngestWidget::OnCaptureSourceFinishedImportingTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2402 · function

```
void SFootageIngestWidget::OnCaptureSourceFinishedImportingTakes(const TArray<FMetaHumanTake> & InTakes,TSharedPtr<FFootageCaptureSource> InCaptureSource)
```

AST · строки 2402–2499

```
2407 Объявляет — TMap<int32, FString> CaptureDataFailedTakes;
2408 Перебор — for (const FMetaHumanTake& Take : InTakes)
2410   Объявляет — FMetaHumanTakeInfo TakeInfo;
2411   Если (InCaptureSource->GetIngester().GetTakeInfo(Take.TakeId, TakeInfo))
2413     Если (UFootageCaptureData* CaptureData = GetOrCreateCaptureData(InCaptureSource->AssetPath, TakeInfo.Name))
2415       Вызывает CaptureData->ImageSequences.Reset()
2416       Вызывает CaptureData->DepthSequences.Reset()
2417       Ветка препроцессора — #if WITH_EDITOR
2418         Перебор — for (const FMetaHumanTakeView& TakeView : Take.Views)
2420           Если (TakeView.bVideoTimecodePresent)
2422             Вызывает UImageSequenceTimecodeUtils::SetTimecodeInfo(TakeView.VideoTimecode, TakeView.VideoTimecodeRate, TakeView.Video.Get())
2424           Вызывает CaptureData->ImageSequences.Add(TakeView.Video)
2426           Если (TakeView.bDepthTimecodePresent)
2428             Вызывает UImageSequenceTimecodeUtils::SetTimecodeInfo(TakeView.DepthTimecode, TakeView.DepthTimecodeRate, TakeView.Depth.Get())
2430           Вызывает CaptureData->DepthSequences.Add(TakeView.Depth)
2433       Вызывает CaptureData->CameraCalibrations.Reset()
2434       Вызывает CaptureData->CameraCalibrations.Add(Take.CameraCalibration)
2436       Если (Take.Audio)
2438         Вызывает CaptureData->AudioTracks.Reset()
2439         Вызывает CaptureData->AudioTracks.Add(Take.Audio)
2442       Записывает в CaptureData->Metadata.FrameRate значение TakeInfo.FrameRate
2443       Записывает в CaptureData->Metadata.DeviceModelName значение TakeInfo.DeviceModel
2444       Вызывает CaptureData->Metadata.SetDeviceClass(TakeInfo.DeviceModel)
2445       Записывает в CaptureData->CaptureExcludedFrames значение Take.CaptureExcludedFrames
2447       Объявляет — TArray<FAssetData> AssetsInPath = GetAssetsInPath(InCaptureSource->AssetPath / TakeInfo.OutputDirectory);
2449       Вызывает AssetsToSave.Append(AssetsInPath)
2450       Вызывает AssetsToSave.Add(CaptureData)
2452     Иначе
2454       Объявляет — FText Message = LOCTEXT("IngestError_CaptureDataCreation", "Failed to create Capture Data (Footage)");
2455       Вызывает CaptureDataFailedTakes.Add(TakeInfo.Id, Message.ToString())
2460 Записывает в InCaptureSource->bImporting значение false
2463 Перебор — for (TSharedPtr<FFootageTakeItem> Take : InCaptureSource->TakeItems)
2465   Если (CaptureDataFailedTakes.Contains(Take->TakeId))
2467     Записывает в Take->Status значение EFootageTakeItemStatus::Ingest_Failed
2468     Записывает в Take->StatusMessage значение CaptureDataFailedTakes[Take->TakeId]
2470   Иначе
2472     Если (Take->Status == EFootageTakeItemStatus::Ingest_Active)
2474       Записывает в Take->Status значение EFootageTakeItemStatus::Ingest_Succeeded
2476       Объявляет — FString Name = InCaptureSource->Name.ToString();
2477       Если (!IngestedTakesCache.Contains(Name))
2479         Вызывает IngestedTakesCache.Emplace(Name)
2481       Вызывает IngestedTakesCache[Name].AddUnique(Take->TakeId)
2486 Вызывает QueueListView->RebuildList()
2489 Записывает в bImportingTakes значение false
2490 Перебор — for (TSharedPtr<FFootageCaptureSource> Src : CaptureSources)
2492   Обновляет bImportingTakes операцией |= с Src->bImporting
2495 Если (bSaveAfterIngest)
2497   Вызывает SaveImportedAssets()
```

<a id="sym-480289"></a>

## SFootageIngestWidget::GetOrCreateCaptureData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2501 · function

```
UFootageCaptureData * SFootageIngestWidget::GetOrCreateCaptureData(const FString & InTargetIngestPath,const FString & InAssetName) const
```

AST · строки 2501–2512

```
2503 Объявляет — UFootageCaptureData* FoundAsset = GetCaptureData(InTargetIngestPath, InAssetName);
2505 Если (FoundAsset == nullptr)
2507   Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>(TEXT("AssetTools")).Get();
2508   Записывает в FoundAsset значение Cast<UFootageCaptureData>(AssetTools.CreateAsset(InAssetName, InTargetIngestPath, UFootageCaptureData::StaticClass(), nullptr))
2511 Возвращает FoundAsset
```

<a id="sym-480290"></a>

## SFootageIngestWidget::GetCaptureData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2514 · function

```
UFootageCaptureData * SFootageIngestWidget::GetCaptureData(const FString & InTargetIngestPath,const FString & InAssetName) const
```

AST · строки 2514–2530

```
2516 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>(TEXT("AssetTools")).Get();
2517 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
2519 Объявляет — const FString AssetPackagePath = InTargetIngestPath / InAssetName;
2521 Объявляет — TArray<FAssetData> AssetData;
2522 Вызывает AssetRegistry.GetAssetsByPackageName(FName{ *AssetPackagePath }, AssetData)
2524 Если (AssetData.IsEmpty())
2526   Возвращает nullptr
2529 Возвращает Cast<UFootageCaptureData>(AssetData[0].GetAsset())
```

<a id="sym-480291"></a>

## SFootageIngestWidget::GetAssetsInPath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2532 · function

```
TArray<FAssetData> SFootageIngestWidget::GetAssetsInPath(const FString & InTargetIngestPath)
```

AST · строки 2532–2541

```
2534 Объявляет — IAssetTools& AssetTools = FModuleManager::GetModuleChecked<FAssetToolsModule>(TEXT("AssetTools")).Get();
2535 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
2537 Объявляет — TArray<FAssetData> AssetsData;
2538 Вызывает AssetRegistry.GetAssetsByPath(FName{ *InTargetIngestPath }, AssetsData, true, false)
2540 Возвращает AssetsData
```

<a id="sym-480292"></a>

## SFootageIngestWidget::SaveImportedAssets

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2543 · function

```
void SFootageIngestWidget::SaveImportedAssets()
```

AST · строки 2543–2563

```
2545 Если (AssetsToSave.IsEmpty())
2547   Завершает вызов без значения
2550 Объявляет — TArray<UPackage*> Packages;
2551 Перебор — for (const FAssetData& AssetData : AssetsToSave)
2553   Объявляет — UPackage* Package = AssetData.GetAsset()->GetPackage();
2554   Если (!Packages.Contains(Package))
2556     Вызывает Packages.Add(Package)
2560 Вызывает UEditorLoadingAndSavingUtils::SavePackages(Packages, true)
2562 Вызывает AssetsToSave.Empty()
```

<a id="sym-480293"></a>

## SFootageIngestWidget::UnqueueTake

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2565 · function

```
bool SFootageIngestWidget::UnqueueTake(TSharedPtr<FFootageTakeItem> Take,bool bCancelingSingleItem)
```

AST · строки 2565–2583

```
2567 Объявляет — bool bRefreshQueueView = false;
2569 Если (Take->Status != EFootageTakeItemStatus::Unqueued)
2571   Записывает в Take->Status значение EFootageTakeItemStatus::Unqueued
2572   Записывает в Take->DestinationFolder значение FText::GetEmpty()
2573   Вызывает QueuedTakes.Remove(Take)
2574   Записывает в bRefreshQueueView значение true
2577 Если (bCancelingSingleItem && bRefreshQueueView)
2579   Вызывает QueueListView->RebuildList()
2582 Возвращает bRefreshQueueView
```

<a id="sym-480294"></a>

## SFootageIngestWidget::UnqueueTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2585 · function

```
void SFootageIngestWidget::UnqueueTakes(TArray<TSharedPtr<FFootageTakeItem>> Takes)
```

AST · строки 2585–2599

```
2587 Объявляет — bool bRefreshQueueView = false;
2590 Перебор — for (TSharedPtr<FFootageTakeItem> Take : Takes)
2592   Записывает в bRefreshQueueView значение UnqueueTake(Take, false) || bRefreshQueueView
2595 Если (bRefreshQueueView)
2597   Вызывает QueueListView->RebuildList()
```

<a id="sym-480295"></a>

## SFootageIngestWidget::GetPathPickerContent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2603 · function

```
TSharedRef<SWidget> SFootageIngestWidget::GetPathPickerContent()
```

AST · строки 2603–2639

```
2605 Объявляет — FPathPickerConfig PathPickerConfig;
2606 Объявляет — FString PathWithoutIngestedSufix = TargetFolderPickerAssetPath.ToString();
2611 Вызывает PathWithoutIngestedSufix.RemoveFromEnd(FString::Format(TEXT("{0}_Ingested"), { CurrentCaptureSource->Name.ToString() }))
2614 Записывает в PathPickerConfig.OnPathSelected значение FOnPathSelected::CreateSP(this, &SFootageIngestWidget::OnTargetPathChange)
2615 Записывает в PathPickerConfig.DefaultPath значение PathWithoutIngestedSufix
2616 Записывает в PathPickerConfig.bAddDefaultPath значение false
2617 Записывает в PathPickerConfig.bAllowContextMenu значение true
2618 Записывает в PathPickerConfig.bAllowClassesFolder значение false
2619 Записывает в PathPickerConfig.bOnPathSelectedPassesVirtualPaths значение false
2620 Записывает в PathPickerConfig.bAllowReadOnlyFolders значение false
2621 Записывает в PathPickerConfig.bFocusSearchBoxWhenOpened значение true
2623 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
2625 Возвращает SNew(SBox) .WidthOverride(300) .HeightOverride(500) .Padding(4) [ SNew(SVerticalBox) // Path Picker + SVerticalBox::Slot() .FillHeight(1.f) [ ContentBrowserModule.Get().CreatePathPicker(PathPickerConfig) ] ]
```

<a id="sym-480296"></a>

## SFootageIngestWidget::OnTargetPathChange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2641 · function

```
void SFootageIngestWidget::OnTargetPathChange(const FString & NewPath)
```

AST · строки 2641–2663

```
2649 Объявляет — const FString IngestPackagePath = FString::Format(TEXT("{0}/{1}_Ingested"), { NewPath, CurrentCaptureSource->Name.ToString() });
2651 Записывает в TargetFolderPickerAssetPath значение FText::FromString(IngestPackagePath)
2652 Записывает в TargetFolderPickerFullPathOnDisk значение FText::FromString(PathOnDiskFromAssetPath(IngestPackagePath))
2654 Если (CurrentCaptureSource)
2656   Записывает в CurrentCaptureSource->AssetPath значение IngestPackagePath
2660 Вызывает TargetFolderTextBox->SetText(TargetFolderPickerAssetPath)
2662 Вызывает OnTargetFolderAssetPathChangedDelegate.ExecuteIfBound(TargetFolderPickerAssetPath)
```

<a id="sym-480297"></a>

## SFootageIngestWidget::AddAutoReimportExemption

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2669 · function

```
void SFootageIngestWidget::AddAutoReimportExemption(UEditorLoadingSavingSettings * Settings,FString DirectoryPath)
```

AST · строки 2669–2698

```
2673 Объявляет — FAutoReimportDirectoryConfig DirectoryConfig;
2674 Записывает в DirectoryConfig.SourceDirectory значение DirectoryPath.Left(DirectoryPath.Find(TEXT("/"), ESearchCase::CaseSensitive, ESearchDir::FromStart, 1) + 1)
2675 Объявляет — FAutoReimportWildcard Wildcard;
2676 Вызывает DirectoryPath.RemoveFromStart(DirectoryConfig.SourceDirectory)
2679 Записывает в Wildcard.Wildcard значение "*_Ingested/*"
2680 Записывает в Wildcard.bInclude значение false
2681 Вызывает DirectoryConfig.Wildcards.Add(Wildcard)
2682 Объявляет — bool bSettingPresent = false;
2683 Цикл — for (int32 ConfigIndex = 0; ConfigIndex < Settings->AutoReimportDirectorySettings.Num() && !bSettingPresent; ++ConfigIndex)
2685   Объявляет — const FAutoReimportDirectoryConfig& Config = Settings->AutoReimportDirectorySettings[ConfigIndex];
2686   Записывает в bSettingPresent значение (Config.SourceDirectory == DirectoryConfig.SourceDirectory && Config.MountPoint == DirectoryConfig.MountPoint && Config.Wildcards.Num() == DirectoryConfig.Wildcards.Num() && Config.Wildcards[0].Wildcard == DirectoryConfig.Wildcards[0].Wildcard && Config.Wildcards[0].bInclude == DirectoryConfig.Wildcards[0].bInclude)
2692 Если (!bSettingPresent)
2694   Вызывает Settings->AutoReimportDirectorySettings.Add(DirectoryConfig)
2695   Вызывает Settings->SaveConfig()
2696   Вызывает Settings->OnSettingChanged().Broadcast(GET_MEMBER_NAME_CHECKED(UEditorLoadingSavingSettings, AutoReimportDirectorySettings))
```

<a id="sym-480298"></a>

## SFootageIngestWidget::UpdateThumbnail

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2700 · function

```
void SFootageIngestWidget::UpdateThumbnail(FFootageCaptureSource & InCaptureSource,TakeId InTakeId)
```

AST · строки 2700–2723

```
2702 Объявляет — TSharedPtr<FFootageTakeItem> TakeItem = GetTakeItemById(InCaptureSource, InTakeId);
2703 Если (TakeItem == nullptr)
2706   Завершает вызов без значения
2709 Объявляет — FMetaHumanTakeInfo TakeInfo;
2710 Если (InCaptureSource.GetIngester().GetTakeInfo(TakeItem->TakeId, TakeInfo))
2712   Если (!TakeInfo.RawThumbnailData.IsEmpty())
2714     Если (LoadThumbnail(TakeInfo.RawThumbnailData, TakeItem))
2716       Если (&InCaptureSource == CurrentCaptureSource.Get())
2718         Вызывает TakeTileView->RebuildList()
```

<a id="sym-480299"></a>

## SFootageIngestWidget::GetTakeItemById

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2725 · function

```
TSharedPtr<FFootageTakeItem> SFootageIngestWidget::GetTakeItemById(FFootageCaptureSource & InCaptureSource,TakeId InTakeId)
```

AST · строки 2725–2735

```
2727 Цикл — for (int32 i = 0; i < InCaptureSource.TakeItems.Num(); i++)
2729   Если (InCaptureSource.TakeItems[i]->TakeId == InTakeId)
2731     Возвращает InCaptureSource.TakeItems[i]
2734 Возвращает nullptr
```

<a id="sym-480300"></a>

## SFootageIngestWidget::LoadThumbnail

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2737 · function

```
bool SFootageIngestWidget::LoadThumbnail(const TArray<uint8> & InThumbnailRawData,TSharedPtr<FFootageTakeItem> InTakeItem)
```

AST · строки 2737–2751

```
2739 Объявляет — UTexture2D* PreviewImageTexture = FImageUtils::ImportBufferAsTexture2D(InThumbnailRawData);
2740 Если (PreviewImageTexture)
2742   Записывает в InTakeItem->PreviewImage значение MakeShared<FSlateImageBrush>((UObject*)PreviewImageTexture, FVector2D(PreviewImageTexture->GetSizeX(), PreviewImageTexture->GetSizeY()))
2743   Записывает в InTakeItem->PreviewSet значение true
2745   Записывает в InTakeItem->PreviewImageTexture значение PreviewImageTexture
2747   Возвращает true
2750 Возвращает false
```

<a id="sym-480301"></a>

## SFootageIngestWidget::CheckIfTakeShouldBeIngested

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2753 · function

```
bool SFootageIngestWidget::CheckIfTakeShouldBeIngested(const FString & InSourceName,const TakeId InTakeId) const
```

AST · строки 2753–2763

```
2755 Если (IngestedTakesCache.Contains(InSourceName))
2757   Объявляет — const TArray<TakeId> IngestedTakesForSource = IngestedTakesCache[InSourceName];
2759   Возвращает IngestedTakesForSource.Contains(InTakeId)
2762 Возвращает false
```

<a id="sym-480302"></a>

## SFootageIngestWidget::PresentDialogForIngestedTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2765 · function

```
bool SFootageIngestWidget::PresentDialogForIngestedTakes(const TArray<TSharedPtr<FFootageTakeItem>> & InAlreadyIngestedTakes) const
```

AST · строки 2765–2792

```
2767 Если (InAlreadyIngestedTakes.IsEmpty())
2769   Возвращает false
2772 Объявляет — FTextBuilder TextBuilder;
2773 Вызывает TextBuilder.AppendLine(LOCTEXT("FootageIngestAlreadyIngestedDialog_Text", "Some of the takes selected for import are already imported and will be overwritten."))
2774 Вызывает TextBuilder.AppendLine()
2776 Вызывает TextBuilder.AppendLine(LOCTEXT("FootageIngestAlreadyIngestedDialog_Takes", "Already imported takes:"))
2777 Вызывает TextBuilder.Indent()
2779 Перебор — for (const TSharedPtr<FFootageTakeItem>& AlreadyIngestedTake : InAlreadyIngestedTakes)
2781   Вызывает TextBuilder.AppendLine(AlreadyIngestedTake->Name)
2784 Вызывает TextBuilder.Unindent()
2785 Вызывает TextBuilder.AppendLine()
2786 Вызывает TextBuilder.AppendLine(LOCTEXT("FootageIngestAlreadyIngestedDialog_Question", "Are you sure you want to continue?"))
2788 Объявляет — EAppReturnType::Type Response = FMessageDialog::Open(EAppMsgType::YesNo, TextBuilder.ToText());
2791 Возвращает Response == EAppReturnType::Yes
```

<a id="sym-480303"></a>

## SFootageIngestWidget::LoadAlreadyIngestedTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2794 · function

```
void SFootageIngestWidget::LoadAlreadyIngestedTakes(const TSharedPtr<FFootageCaptureSource> InCaptureSource)
```

AST · строки 2794–2803

```
2796 Если (InCaptureSource.IsValid())
2798   Перебор — for (const TSharedPtr<FFootageTakeItem>& Take : InCaptureSource->TakeItems)
2800     Вызывает CheckIfTakeIsAlreadyIngested(Take)
```

<a id="sym-480304"></a>

## SFootageIngestWidget::CheckIfTakeIsAlreadyIngested

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/FootageIngestWidget.cpp, строка 2805 · function

```
void SFootageIngestWidget::CheckIfTakeIsAlreadyIngested(const TSharedPtr<FFootageTakeItem> InTake)
```

AST · строки 2805–2822

```
2807 Если (InTake.IsValid())
2809   Если (GetCaptureData(InTake->CaptureSource->AssetPath, InTake->Name.ToString()) == nullptr)
2811     Завершает вызов без значения
2814   Объявляет — FString Name = InTake->CaptureSource->Name.ToString();
2815   Если (!IngestedTakesCache.Contains(Name))
2817     Вызывает IngestedTakesCache.Add(Name)
2820   Вызывает IngestedTakesCache[Name].AddUnique(InTake->TakeId)
```

<a id="sym-480305"></a>

## FMetaHumanFootageIngestModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/MetaHumanFootageIngestModule.cpp, строка 19 · function

```
void FMetaHumanFootageIngestModule::StartupModule()
```

AST · строки 19–38

```
22 Вызывает FMetaHumanFootageRetrievalWindowStyle::Get()
23 Вызывает FMetaHumanFootageRetrievalWindowStyle::Register()
24 Вызывает FMetaHumanFootageRetrievalWindowStyle::ReloadTextures()
28 Ветка препроцессора — #if PLATFORM_WINDOWS
29   Вызывает FCaptureManager::Initialize()
30   Записывает в CaptureManager значение FCaptureManager::Get()
34   Вызывает FCoreDelegates::OnPreExit.AddLambda([this]() { FCaptureManager::Terminate(); })
```

<a id="sym-480306"></a>

## FMetaHumanFootageIngestModule::StartupModule::__anon7351afdd0102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/MetaHumanFootageIngestModule.cpp, строка 34 · function

```
FMetaHumanFootageIngestModule::StartupModule::__anon7351afdd0102()
```

Лямбда AST · строки 34–36

```
34 Захват лямбды — [this]
35 Вызывает FCaptureManager::Terminate()
```

<a id="sym-480307"></a>

## FMetaHumanFootageIngestModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/MetaHumanFootageIngestModule.cpp, строка 40 · function

```
void FMetaHumanFootageIngestModule::ShutdownModule()
```

AST · строки 40–46

```
42 Вызывает UToolMenus::UnregisterOwner(this)
45 Вызывает FMetaHumanFootageRetrievalWindowStyle::Unregister()
```

<a id="sym-480308"></a>

## FMetaHumanFootageIngestModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/MetaHumanFootageIngestModule.h, строка 13 · prototype

```
void FMetaHumanFootageIngestModule::StartupModule()
```

[Разбор связанной реализации](symbols-0481.md#sym-480305)

Комментарий исходника

```
~ IModuleInterface interface
```

<a id="sym-480309"></a>

## FMetaHumanFootageIngestModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/MetaHumanFootageIngestModule.h, строка 14 · prototype

```
void FMetaHumanFootageIngestModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0481.md#sym-480307)

<a id="sym-480310"></a>

## FMetaHumanFootageRetrievalWindowStyle::FMetaHumanFootageRetrievalWindowStyle

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/MetaHumanFootageRetrievalWindowStyle.cpp, строка 12 · function

```
FMetaHumanFootageRetrievalWindowStyle::FMetaHumanFootageRetrievalWindowStyle()
```

AST · строки 12–49

```
13 Инициализирует — : FSlateStyleSet(FMetaHumanFootageRetrievalWindowStyle::StyleName)
15 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
16 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
17 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
18 Объявляет — const FVector2D Thumb64x64(64.0f, 64.0f);
20 Вызывает SetContentRoot(IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME)->GetBaseDir() / TEXT("Resources"))
22 Вызывает SetContentRoot(IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME)->GetContentDir())
24 Вызывает Set("CaptureManager.Tabs.CaptureSources", new IMAGE_BRUSH_SVG("Icons/CaptureManagerTabCaptureSources_16", Icon16x16))
25 Вызывает Set("CaptureManager.Tabs.FootageIngest", new IMAGE_BRUSH_SVG("Icons/CaptureManagerTabFootageIngest_16", Icon16x16))
26 Вызывает Set("CaptureManager.Tabs.CaptureManager", new IMAGE_BRUSH_SVG("Icons/CaptureManager_16", Icon16x16))
28 Вызывает Set("CaptureManager.DeviceTypeiPhone", new IMAGE_BRUSH_SVG("Icons/CaptureManagerDeviceTypeiPhone_16", Icon16x16))
29 Вызывает Set("CaptureManager.DeviceTypeiPhoneArchive", new IMAGE_BRUSH_SVG("Icons/CaptureManagerDeviceTypeiPhoneArchive_16", Icon16x16))
30 Вызывает Set("CaptureManager.DeviceTypeiPhoneArchiveRGB", new IMAGE_BRUSH_SVG("Icons/CaptureManagerDeviceTypeiPhoneArchiveRGB_16", Icon16x16))
31 Вызывает Set("CaptureManager.DeviceTypeMonoArchive", new IMAGE_BRUSH_SVG("Icons/CaptureManagerDeviceTypeMonoArchive_16", Icon16x16))
32 Вызывает Set("CaptureManager.DeviceTypeHMC", new IMAGE_BRUSH_SVG("Icons/CaptureManagerDeviceTypeHMC_16", Icon16x16))
33 Вызывает Set("CaptureManager.DeviceTypeUnknown", new IMAGE_BRUSH_SVG("Icons/CaptureManagerDeviceTypeUnknown_16", Icon16x16))
35 Вызывает Set("CaptureManager.DeviceOnline", new IMAGE_BRUSH_SVG("Icons/CaptureSourceStateOnline_16", Icon16x16))
36 Вызывает Set("CaptureManager.DeviceOffline", new IMAGE_BRUSH_SVG("Icons/CaptureSourceStateOffline_16", Icon16x16))
38 Вызывает Set("CaptureManager.Toolbar.AddSource", new IMAGE_BRUSH_SVG("Icons/CaptureManagerToolbarAdd_20", Icon20x20))
39 Вызывает Set("CaptureManager.Toolbar.StartCapture", new IMAGE_BRUSH_SVG("Icons/CaptureManagerToolbarCaptureStart_20", Icon20x20))
40 Вызывает Set("CaptureManager.Toolbar.StopCapture", new IMAGE_BRUSH_SVG("Icons/CaptureManagerToolbarCaptureStop_20", Icon20x20))
41 Вызывает Set("CaptureManager.Toolbar.CaptureSlate", new IMAGE_BRUSH_SVG("Icons/CaptureManagerToolbarCaptureSlate_20", Icon20x20))
43 Вызывает Set("CaptureManager.StartCapture", new IMAGE_BRUSH_SVG("Icons/CaptureManagerCaptureStart_16", Icon16x16))
44 Вызывает Set("CaptureManager.StopCapture", new IMAGE_BRUSH_SVG("Icons/CaptureManagerCaptureStop_16", Icon16x16))
45 Вызывает Set("CaptureManager.CaptureSlate", new IMAGE_BRUSH_SVG("Icons/CaptureManagerToolbarCaptureSlate_16", Icon16x16))
47 Вызывает Set("ClassThumbnail.MetaHumanCaptureSource", new IMAGE_BRUSH_SVG("Icons/AssetCaptureSource_64", Thumb64x64))
48 Вызывает Set("ClassIcon.MetaHumanCaptureSource", new IMAGE_BRUSH_SVG("Icons/AssetCaptureSource_16", Icon16x16))
```

<a id="sym-480311"></a>

## FMetaHumanFootageRetrievalWindowStyle::GetStyleSetName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/MetaHumanFootageRetrievalWindowStyle.cpp, строка 52 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS const FName & FMetaHumanFootageRetrievalWindowStyle::GetStyleSetName() const
```

Границы Ctags · строки 52–55

```
54 Возвращает StyleName
```

<a id="sym-480312"></a>

## FMetaHumanFootageRetrievalWindowStyle::Get

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/MetaHumanFootageRetrievalWindowStyle.cpp, строка 57 · function

```
const FMetaHumanFootageRetrievalWindowStyle & FMetaHumanFootageRetrievalWindowStyle::Get()
```

Границы Ctags · строки 57–62

```
59 Объявляет — static FMetaHumanFootageRetrievalWindowStyle StyleInstance;
61 Возвращает StyleInstance
```

<a id="sym-480313"></a>

## FMetaHumanFootageRetrievalWindowStyle::ReloadTextures

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/MetaHumanFootageRetrievalWindowStyle.cpp, строка 65 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FMetaHumanFootageRetrievalWindowStyle::ReloadTextures()
```

AST · строки 65–71

```
67 Если (FSlateApplication::IsInitialized())
69   Вызывает FSlateApplication::Get().GetRenderer()->ReloadTextureResources()
```

<a id="sym-480314"></a>

## FMetaHumanFootageRetrievalWindowStyle::Register

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/MetaHumanFootageRetrievalWindowStyle.cpp, строка 73 · function

```
void FMetaHumanFootageRetrievalWindowStyle::Register()
```

AST · строки 73–76

```
75 Вызывает FSlateStyleRegistry::RegisterSlateStyle(Get())
```

<a id="sym-480315"></a>

## FMetaHumanFootageRetrievalWindowStyle::Unregister

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/MetaHumanFootageRetrievalWindowStyle.cpp, строка 78 · function

```
void FMetaHumanFootageRetrievalWindowStyle::Unregister()
```

AST · строки 78–81

```
80 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
```

<a id="sym-480316"></a>

## CreateAssetName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/Tests/DevelopersContentFilterTests.cpp, строка 24 · function

```
FString CreateAssetName(const EPathKind InPathKind)
```

AST · строки 24–27

```
26 Возвращает InPathKind == EPathKind::Wide ? TEXT("ᎷӇĆ𝕊_ꓔ𝕣𝜶ո𝑠íȅ𝚗𝞽") : TEXT("MHCS_Transient")
```

<a id="sym-480317"></a>

## FTestFixture::FTestFixture

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/Tests/DevelopersContentFilterTests.cpp, строка 33 · prototype

```
FTestFixture::FTestFixture(UE::MetaHuman::EDevelopersContentVisibility InDevelopersContentVisibility,UE::MetaHuman::EOtherDevelopersContentVisibility InOtherDevelopersContentVisibility)
```

[Разбор связанной реализации](symbols-0481.md#sym-480322)

<a id="sym-480318"></a>

## FTestFixture::UserDeveloperVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/Tests/DevelopersContentFilterTests.cpp, строка 38 · prototype

```
bool FTestFixture::UserDeveloperVisible(EPathKind InPathKind) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480323)

<a id="sym-480319"></a>

## FTestFixture::OtherDeveloperVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/Tests/DevelopersContentFilterTests.cpp, строка 39 · prototype

```
bool FTestFixture::OtherDeveloperVisible(EPathKind InPathKind) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480324)

<a id="sym-480320"></a>

## FTestFixture::NonDeveloperVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/Tests/DevelopersContentFilterTests.cpp, строка 40 · prototype

```
bool FTestFixture::NonDeveloperVisible(EPathKind InPathKind) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480325)

<a id="sym-480321"></a>

## FTestFixture::RootDeveloperVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/Tests/DevelopersContentFilterTests.cpp, строка 41 · prototype

```
bool FTestFixture::RootDeveloperVisible(EPathKind InPathKind) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480326)

<a id="sym-480322"></a>

## FTestFixture::FTestFixture

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/Tests/DevelopersContentFilterTests.cpp, строка 51 · function

```
FTestFixture::FTestFixture(const UE::MetaHuman::EDevelopersContentVisibility InDevelopersContentVisibility,const UE::MetaHuman::EOtherDevelopersContentVisibility InOtherDevelopersContentVisibility)
```

AST · строки 51–61

```
54 Инициализирует — : BaseDeveloperPath(TEXT("/Game/Developers")), OtherDeveloperPath(BaseDeveloperPath + TEXT("/someotheruser/")), UserDeveloperPath(BaseDeveloperPath + TEXT("/") + *FPaths::GameUserDeveloperFolderName() + TEXT("/")), NonDeveloperPath(TEXT("/Game/SomePlace")), DevelopersContentFilter(InDevelopersContentVisibility, InOtherDevelopersContentVisibility)
60 Пустое тело функции.
```

<a id="sym-480323"></a>

## FTestFixture::UserDeveloperVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/Tests/DevelopersContentFilterTests.cpp, строка 63 · function

```
bool FTestFixture::UserDeveloperVisible(const EPathKind InPathKind) const
```

AST · строки 63–66

```
65 Возвращает DevelopersContentFilter.PassesFilter(UserDeveloperPath / CreateAssetName(InPathKind))
```

<a id="sym-480324"></a>

## FTestFixture::OtherDeveloperVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/Tests/DevelopersContentFilterTests.cpp, строка 68 · function

```
bool FTestFixture::OtherDeveloperVisible(const EPathKind InPathKind) const
```

AST · строки 68–71

```
70 Возвращает DevelopersContentFilter.PassesFilter(OtherDeveloperPath / CreateAssetName(InPathKind))
```

<a id="sym-480325"></a>

## FTestFixture::NonDeveloperVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/Tests/DevelopersContentFilterTests.cpp, строка 73 · function

```
bool FTestFixture::NonDeveloperVisible(const EPathKind InPathKind) const
```

AST · строки 73–76

```
75 Возвращает DevelopersContentFilter.PassesFilter(NonDeveloperPath / CreateAssetName(InPathKind))
```

<a id="sym-480326"></a>

## FTestFixture::RootDeveloperVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/Tests/DevelopersContentFilterTests.cpp, строка 78 · function

```
bool FTestFixture::RootDeveloperVisible(const EPathKind InPathKind) const
```

AST · строки 78–81

```
80 Возвращает DevelopersContentFilter.PassesFilter(BaseDeveloperPath / CreateAssetName(InPathKind))
```

<a id="sym-480327"></a>

## FDevelopersContentFilterTest_Wide_NoDevelopers::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/Tests/DevelopersContentFilterTests.cpp, строка 83 · function

```
bool FDevelopersContentFilterTest_Wide_NoDevelopers::RunTest(const FString & InParameters)
```

AST · строки 83–97

```
85 Объявляет — using namespace UE::MetaHuman;
87 Объявляет — const FTestFixture TestFixture(EDevelopersContentVisibility::NotVisible, EOtherDevelopersContentVisibility::NotVisible);
88 Объявляет — const EPathKind PathKind = EPathKind::Wide;
90 Вызывает UTEST_TRUE(TEXT("Non-developer check"), TestFixture.NonDeveloperVisible(PathKind))
92 Вызывает UTEST_FALSE(TEXT("User developer check"), TestFixture.UserDeveloperVisible(PathKind))
93 Вызывает UTEST_FALSE(TEXT("Other developer check"), TestFixture.OtherDeveloperVisible(PathKind))
94 Вызывает UTEST_FALSE(TEXT("Root developer check"), TestFixture.RootDeveloperVisible(PathKind))
96 Возвращает true
```

<a id="sym-480328"></a>

## FDevelopersContentFilterTest_Wide_Developers::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/Tests/DevelopersContentFilterTests.cpp, строка 99 · function

```
bool FDevelopersContentFilterTest_Wide_Developers::RunTest(const FString & InParameters)
```

AST · строки 99–113

```
101 Объявляет — using namespace UE::MetaHuman;
103 Объявляет — const FTestFixture TestFixture(EDevelopersContentVisibility::Visible, EOtherDevelopersContentVisibility::NotVisible);
104 Объявляет — const EPathKind PathKind = EPathKind::Wide;
106 Вызывает UTEST_TRUE(TEXT("Non-developer check"), TestFixture.NonDeveloperVisible(PathKind))
107 Вызывает UTEST_TRUE(TEXT("User developer check"), TestFixture.UserDeveloperVisible(PathKind))
108 Вызывает UTEST_TRUE(TEXT("Root developer check"), TestFixture.RootDeveloperVisible(PathKind))
110 Вызывает UTEST_FALSE(TEXT("Other developer check"), TestFixture.OtherDeveloperVisible(PathKind))
112 Возвращает true
```

<a id="sym-480329"></a>

## FDevelopersContentFilterTest_Wide_OtherDevelopers::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/Tests/DevelopersContentFilterTests.cpp, строка 115 · function

```
bool FDevelopersContentFilterTest_Wide_OtherDevelopers::RunTest(const FString & InParameters)
```

AST · строки 115–129

```
117 Объявляет — using namespace UE::MetaHuman;
119 Объявляет — const FTestFixture TestFixture(EDevelopersContentVisibility::NotVisible, EOtherDevelopersContentVisibility::Visible);
120 Объявляет — const EPathKind PathKind = EPathKind::Wide;
122 Вызывает UTEST_TRUE(TEXT("Non-developer check"), TestFixture.NonDeveloperVisible(PathKind))
124 Вызывает UTEST_FALSE(TEXT("User developer check"), TestFixture.UserDeveloperVisible(PathKind))
125 Вызывает UTEST_FALSE(TEXT("Other developer check"), TestFixture.OtherDeveloperVisible(PathKind))
126 Вызывает UTEST_FALSE(TEXT("Root developer check"), TestFixture.RootDeveloperVisible(PathKind))
128 Возвращает true
```

<a id="sym-480330"></a>

## FDevelopersContentFilterTest_Wide_AllDevelopers::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/Tests/DevelopersContentFilterTests.cpp, строка 131 · function

```
bool FDevelopersContentFilterTest_Wide_AllDevelopers::RunTest(const FString & InParameters)
```

AST · строки 131–144

```
133 Объявляет — using namespace UE::MetaHuman;
135 Объявляет — const FTestFixture TestFixture(EDevelopersContentVisibility::Visible, EOtherDevelopersContentVisibility::Visible);
136 Объявляет — const EPathKind PathKind = EPathKind::Wide;
138 Вызывает UTEST_TRUE(TEXT("Non-developer check"), TestFixture.NonDeveloperVisible(PathKind))
139 Вызывает UTEST_TRUE(TEXT("User developer check"), TestFixture.UserDeveloperVisible(PathKind))
140 Вызывает UTEST_TRUE(TEXT("Other developer check"), TestFixture.OtherDeveloperVisible(PathKind))
141 Вызывает UTEST_TRUE(TEXT("Root developer check"), TestFixture.RootDeveloperVisible(PathKind))
143 Возвращает true
```

<a id="sym-480331"></a>

## FDevelopersContentFilterTest_NotWide_NoDevelopers::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/Tests/DevelopersContentFilterTests.cpp, строка 146 · function

```
bool FDevelopersContentFilterTest_NotWide_NoDevelopers::RunTest(const FString & InParameters)
```

AST · строки 146–160

```
148 Объявляет — using namespace UE::MetaHuman;
150 Объявляет — const FTestFixture TestFixture(EDevelopersContentVisibility::NotVisible, EOtherDevelopersContentVisibility::NotVisible);
151 Объявляет — const EPathKind PathKind = EPathKind::NotWide;
153 Вызывает UTEST_TRUE(TEXT("Non-developer check"), TestFixture.NonDeveloperVisible(PathKind))
155 Вызывает UTEST_FALSE(TEXT("User developer check"), TestFixture.UserDeveloperVisible(PathKind))
156 Вызывает UTEST_FALSE(TEXT("Other developer check"), TestFixture.OtherDeveloperVisible(PathKind))
157 Вызывает UTEST_FALSE(TEXT("Root developer check"), TestFixture.RootDeveloperVisible(PathKind))
159 Возвращает true
```

<a id="sym-480332"></a>

## FDevelopersContentFilterTest_NotWide_Developers::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/Tests/DevelopersContentFilterTests.cpp, строка 162 · function

```
bool FDevelopersContentFilterTest_NotWide_Developers::RunTest(const FString & InParameters)
```

AST · строки 162–176

```
164 Объявляет — using namespace UE::MetaHuman;
166 Объявляет — const FTestFixture TestFixture(EDevelopersContentVisibility::Visible, EOtherDevelopersContentVisibility::NotVisible);
167 Объявляет — const EPathKind PathKind = EPathKind::NotWide;
169 Вызывает UTEST_TRUE(TEXT("Non-developer check"), TestFixture.NonDeveloperVisible(PathKind))
170 Вызывает UTEST_TRUE(TEXT("User developer check"), TestFixture.UserDeveloperVisible(PathKind))
171 Вызывает UTEST_TRUE(TEXT("Root developer check"), TestFixture.RootDeveloperVisible(PathKind))
173 Вызывает UTEST_FALSE(TEXT("Other developer check"), TestFixture.OtherDeveloperVisible(PathKind))
175 Возвращает true
```

<a id="sym-480333"></a>

## FDevelopersContentFilterTest_NotWide_OtherDevelopers::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/Tests/DevelopersContentFilterTests.cpp, строка 178 · function

```
bool FDevelopersContentFilterTest_NotWide_OtherDevelopers::RunTest(const FString & InParameters)
```

AST · строки 178–192

```
180 Объявляет — using namespace UE::MetaHuman;
182 Объявляет — const FTestFixture TestFixture(EDevelopersContentVisibility::NotVisible, EOtherDevelopersContentVisibility::Visible);
183 Объявляет — const EPathKind PathKind = EPathKind::NotWide;
185 Вызывает UTEST_TRUE(TEXT("Non-developer check"), TestFixture.NonDeveloperVisible(PathKind))
187 Вызывает UTEST_FALSE(TEXT("User developer check"), TestFixture.UserDeveloperVisible(PathKind))
188 Вызывает UTEST_FALSE(TEXT("Other developer check"), TestFixture.OtherDeveloperVisible(PathKind))
189 Вызывает UTEST_FALSE(TEXT("Root developer check"), TestFixture.RootDeveloperVisible(PathKind))
191 Возвращает true
```

<a id="sym-480334"></a>

## FDevelopersContentFilterTest_NotWide_AllDevelopers::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Private/Tests/DevelopersContentFilterTests.cpp, строка 194 · function

```
bool FDevelopersContentFilterTest_NotWide_AllDevelopers::RunTest(const FString & InParameters)
```

AST · строки 194–207

```
196 Объявляет — using namespace UE::MetaHuman;
198 Объявляет — const FTestFixture TestFixture(EDevelopersContentVisibility::Visible, EOtherDevelopersContentVisibility::Visible);
199 Объявляет — const EPathKind PathKind = EPathKind::NotWide;
201 Вызывает UTEST_TRUE(TEXT("Non-developer check"), TestFixture.NonDeveloperVisible(PathKind))
202 Вызывает UTEST_TRUE(TEXT("User developer check"), TestFixture.UserDeveloperVisible(PathKind))
203 Вызывает UTEST_TRUE(TEXT("Other developer check"), TestFixture.OtherDeveloperVisible(PathKind))
204 Вызывает UTEST_TRUE(TEXT("Root developer check"), TestFixture.RootDeveloperVisible(PathKind))
206 Возвращает true
```

<a id="sym-480335"></a>

## FCaptureManager::Get

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManager.h, строка 16 · prototype

```
FCaptureManager * FCaptureManager::Get()
```

[Разбор связанной реализации](symbols-0481.md#sym-480053)

<a id="sym-480336"></a>

## FCaptureManager::Initialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManager.h, строка 17 · prototype

```
void FCaptureManager::Initialize()
```

[Разбор связанной реализации](symbols-0481.md#sym-480054)

<a id="sym-480337"></a>

## FCaptureManager::Terminate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManager.h, строка 18 · prototype

```
void FCaptureManager::Terminate()
```

[Разбор связанной реализации](symbols-0481.md#sym-480055)

<a id="sym-480338"></a>

## FCaptureManager::Show

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManager.h, строка 19 · prototype

```
void FCaptureManager::Show()
```

[Разбор связанной реализации](symbols-0481.md#sym-480056)

<a id="sym-480339"></a>

## FCaptureManager::ShowMonitoringTab

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManager.h, строка 21 · prototype

```
TWeakPtr<SDockTab> FCaptureManager::ShowMonitoringTab(UMetaHumanCaptureSource * CaptureSource)
```

Реализация для этой записи пока не установлена.

<a id="sym-480340"></a>

## FCaptureManager::OnCaptureManagerTabClosed

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManager.h, строка 25 · prototype

```
void FCaptureManager::OnCaptureManagerTabClosed(TSharedRef<class SDockTab> ClosedTab)
```

[Разбор связанной реализации](symbols-0481.md#sym-480062)

<a id="sym-480341"></a>

## FCaptureManager::OnCanCloseCaptureTab

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManager.h, строка 26 · prototype

```
bool FCaptureManager::OnCanCloseCaptureTab()
```

[Разбор связанной реализации](symbols-0481.md#sym-480063)

<a id="sym-480342"></a>

## FCaptureManager::OnMapOpened

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManager.h, строка 27 · prototype

```
void FCaptureManager::OnMapOpened(const FString & FileName,bool bAsTemplate)
```

[Разбор связанной реализации](symbols-0481.md#sym-480065)

<a id="sym-480343"></a>

## FCaptureManager::FCaptureManager

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManager.h, строка 29 · prototype

```
FCaptureManager::FCaptureManager()
```

[Разбор связанной реализации](symbols-0481.md#sym-480058)

<a id="sym-480344"></a>

## FCaptureManager::~FCaptureManager

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManager.h, строка 30 · prototype

```
FCaptureManager::~FCaptureManager()
```

[Разбор связанной реализации](symbols-0481.md#sym-480059)

<a id="sym-480345"></a>

## FCaptureManager::RegisterTabSpawner

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManager.h, строка 31 · prototype

```
void FCaptureManager::RegisterTabSpawner()
```

[Разбор связанной реализации](symbols-0481.md#sym-480060)

<a id="sym-480346"></a>

## FCaptureManager::UnregisterTabSpawner

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManager.h, строка 32 · prototype

```
void FCaptureManager::UnregisterTabSpawner()
```

[Разбор связанной реализации](symbols-0481.md#sym-480064)

<a id="sym-480347"></a>

## FCaptureManagerCommands::FCaptureManagerCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerCommands.h, строка 13 · prototype

```
FCaptureManagerCommands::FCaptureManagerCommands()
```

[Разбор связанной реализации](symbols-0481.md#sym-480066)

<a id="sym-480348"></a>

## FCaptureManagerCommands::RegisterCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerCommands.h, строка 16 · prototype

```
void FCaptureManagerCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0481.md#sym-480067)

Комментарий исходника

```
TCommands<> interface
```

<a id="sym-480349"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCaptureManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-480350"></a>

## SCaptureManagerWidget::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 37 · function

```
SCaptureManagerWidget::SLATE_BEGIN_ARGS(SCaptureManagerWidget)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-480351"></a>

## SCaptureManagerWidget::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 39 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS SCaptureManagerWidget::SLATE_ARGUMENT(TSharedPtr<FCaptureManagerCommands>,CaptureManagerCommands)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-480352"></a>

## SCaptureManagerWidget::~SCaptureManagerWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 44 · prototype

```
SCaptureManagerWidget::~SCaptureManagerWidget()
```

[Разбор связанной реализации](symbols-0481.md#sym-480071)

<a id="sym-480353"></a>

## SCaptureManagerWidget::Construct

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 46 · prototype

```
void SCaptureManagerWidget::Construct(const FArguments & InArgs,const TSharedPtr<SWindow> & OwningWindow,const TSharedRef<class SDockTab> & OwningTab)
```

[Разбор связанной реализации](symbols-0481.md#sym-480076)

<a id="sym-480354"></a>

## SCaptureManagerWidget::RegisterCaptureSourcesTabSpawner

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 48 · prototype

```
struct:FTabSpawnerEntry & SCaptureManagerWidget::RegisterCaptureSourcesTabSpawner()
```

[Разбор связанной реализации](symbols-0481.md#sym-480112)

<a id="sym-480355"></a>

## SCaptureManagerWidget::RegisterFootageIngestTabSpawner

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 49 · prototype

```
struct:FTabSpawnerEntry & SCaptureManagerWidget::RegisterFootageIngestTabSpawner()
```

[Разбор связанной реализации](symbols-0481.md#sym-480115)

<a id="sym-480356"></a>

## SCaptureManagerWidget::ShowMonitoringTab

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 51 · prototype

```
TWeakPtr<class SDockTab> SCaptureManagerWidget::ShowMonitoringTab(UMetaHumanCaptureSource * CaptureSource)
```

Реализация для этой записи пока не установлена.

<a id="sym-480357"></a>

## SCaptureManagerWidget::CanClose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 53 · prototype

```
bool SCaptureManagerWidget::CanClose()
```

[Разбор связанной реализации](symbols-0481.md#sym-480143)

<a id="sym-480358"></a>

## SCaptureManagerWidget::OnClose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 54 · prototype

```
void SCaptureManagerWidget::OnClose()
```

[Разбор связанной реализации](symbols-0481.md#sym-480144)

<a id="sym-480359"></a>

## SCaptureManagerWidget::UpdateDefaultAssetCreationLocation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 55 · prototype

```
void SCaptureManagerWidget::UpdateDefaultAssetCreationLocation()
```

[Разбор связанной реализации](symbols-0481.md#sym-480074)

<a id="sym-480360"></a>

## SCaptureManagerWidget::RegisterCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 59 · prototype

```
void SCaptureManagerWidget::RegisterCommands()
```

[Разбор связанной реализации](symbols-0481.md#sym-480072)

<a id="sym-480361"></a>

## SCaptureManagerWidget::Initialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 60 · prototype

```
void SCaptureManagerWidget::Initialize()
```

[Разбор связанной реализации](symbols-0481.md#sym-480073)

<a id="sym-480362"></a>

## SCaptureManagerWidget::RemoveDynamicToolbarSection

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 61 · prototype

```
void SCaptureManagerWidget::RemoveDynamicToolbarSection() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480126)

<a id="sym-480363"></a>

## SCaptureManagerWidget::ShowCMToolbar

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 63 · prototype

```
void SCaptureManagerWidget::ShowCMToolbar(IConsoleVariable * InVar)
```

[Разбор связанной реализации](symbols-0481.md#sym-480075)

<a id="sym-480364"></a>

## SCaptureManagerWidget::OnCurrentCaptureSourceChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 80 · prototype

```
void SCaptureManagerWidget::OnCurrentCaptureSourceChanged(TSharedPtr<FFootageCaptureSource> InCaptureSource,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0481.md#sym-480119)

Комментарий исходника

```
invoked by CaptureSourcesWidget after it has processed the event
```

<a id="sym-480365"></a>

## SCaptureManagerWidget::OnCaptureSourcesChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 83 · prototype

```
void SCaptureManagerWidget::OnCaptureSourcesChanged(TArray<TSharedPtr<FFootageCaptureSource>> InCaptureSources)
```

[Разбор связанной реализации](symbols-0481.md#sym-480120)

Комментарий исходника

```
invoked by CaptureSourcesWidget after it has processed the event
```

<a id="sym-480366"></a>

## SCaptureManagerWidget::OnCaptureSourceUpdated

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 86 · prototype

```
void SCaptureManagerWidget::OnCaptureSourceUpdated(TSharedPtr<FFootageCaptureSource> InCaptureSource)
```

[Разбор связанной реализации](symbols-0481.md#sym-480121)

Комментарий исходника

```
invoked by CaptureSourcesWidget after it has processed the event
```

<a id="sym-480367"></a>

## SCaptureManagerWidget::OnCaptureSourceFinishedImportingTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 89 · prototype

```
void SCaptureManagerWidget::OnCaptureSourceFinishedImportingTakes(const TArray<struct FMetaHumanTake> & InTakes,TSharedPtr<FFootageCaptureSource> InCaptureSource)
```

[Разбор связанной реализации](symbols-0481.md#sym-480122)

Комментарий исходника

```
invoked by CaptureSourcesWidget after it has processed the event
```

<a id="sym-480368"></a>

## SCaptureManagerWidget::OnTargetFolderAssetPathChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 92 · prototype

```
void SCaptureManagerWidget::OnTargetFolderAssetPathChanged(FText InTargetFolderAssetPath)
```

[Разбор связанной реализации](symbols-0481.md#sym-480123)

Комментарий исходника

```
invoked by FootageIngestWidget after it has processed the event
```

<a id="sym-480369"></a>

## SCaptureManagerWidget::GetStartStopCaptureButtonLabel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 94 · prototype

```
FText SCaptureManagerWidget::GetStartStopCaptureButtonLabel() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480127)

<a id="sym-480370"></a>

## SCaptureManagerWidget::GetStartStopCaptureButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 95 · prototype

```
FText SCaptureManagerWidget::GetStartStopCaptureButtonTooltip() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480128)

<a id="sym-480371"></a>

## SCaptureManagerWidget::GetStartStopCaptureButtonIcon

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 96 · prototype

```
FSlateIcon SCaptureManagerWidget::GetStartStopCaptureButtonIcon() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480129)

<a id="sym-480372"></a>

## SCaptureManagerWidget::IsCurrentSourceRecording

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 98 · prototype

```
bool SCaptureManagerWidget::IsCurrentSourceRecording() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480130)

<a id="sym-480373"></a>

## SCaptureManagerWidget::BindCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 100 · prototype

```
void SCaptureManagerWidget::BindCommands()
```

[Разбор связанной реализации](symbols-0481.md#sym-480079)

<a id="sym-480374"></a>

## SCaptureManagerWidget::InitToolMenuContext

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 106 · prototype

```
void SCaptureManagerWidget::InitToolMenuContext(struct FToolMenuContext & InMenuContext)
```

[Разбор связанной реализации](symbols-0481.md#sym-480100)

<a id="sym-480375"></a>

## SCaptureManagerWidget::GetToolkitFName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 108 · prototype

```
FName SCaptureManagerWidget::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480101)

<a id="sym-480376"></a>

## SCaptureManagerWidget::GetToolMenuAppName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 109 · prototype

```
FName SCaptureManagerWidget::GetToolMenuAppName() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480102)

<a id="sym-480377"></a>

## SCaptureManagerWidget::GetToolMenuName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 110 · prototype

```
FName SCaptureManagerWidget::GetToolMenuName() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480103)

<a id="sym-480378"></a>

## SCaptureManagerWidget::GetToolMenuToolbarName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 111 · prototype

```
FName SCaptureManagerWidget::GetToolMenuToolbarName() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480104)

<a id="sym-480379"></a>

## SCaptureManagerWidget::GetToolMenuToolbarName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 112 · prototype

```
FName SCaptureManagerWidget::GetToolMenuToolbarName(FName & OutParentName) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480105)

<a id="sym-480380"></a>

## SCaptureManagerWidget::GetToolkitCommands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 114 · function

```
const TSharedRef<FUICommandList> SCaptureManagerWidget::GetToolkitCommands() const
```

AST · строки 114–117

```
116 Возвращает ToolkitUICommandList
```

<a id="sym-480381"></a>

## SCaptureManagerWidget::GenerateToolbar

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 120 · prototype

```
void SCaptureManagerWidget::GenerateToolbar()
```

[Разбор связанной реализации](symbols-0481.md#sym-480099)

Комментарий исходника

```
generates the entire toolbar, with common actions, toolbar command buttons and misc widget on the right
```

<a id="sym-480382"></a>

## SCaptureManagerWidget::RegisterDefaultToolBar

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 121 · prototype

```
void SCaptureManagerWidget::RegisterDefaultToolBar()
```

[Разбор связанной реализации](symbols-0481.md#sym-480106)

<a id="sym-480383"></a>

## SCaptureManagerWidget::RegisterSettingsToolBar

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 122 · prototype

```
void SCaptureManagerWidget::RegisterSettingsToolBar(const struct FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0481.md#sym-480107)

<a id="sym-480384"></a>

## SCaptureManagerWidget::GetToolMenuToolbarName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 126 · function

```
FName SCaptureManagerWidget::GetToolMenuToolbarName()
```

AST · строки 126–126

```
126 Возвращает ToolMenuToolbarName
```

<a id="sym-480385"></a>

## SCaptureManagerWidget::GenerateCommonActionsToolbar

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 128 · prototype

```
class:UToolMenu * SCaptureManagerWidget::GenerateCommonActionsToolbar(struct FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0481.md#sym-480108)

<a id="sym-480386"></a>

## SCaptureManagerWidget::GenerateSettingsToolbar

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 129 · prototype

```
class:UToolMenu * SCaptureManagerWidget::GenerateSettingsToolbar(struct FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0481.md#sym-480109)

<a id="sym-480387"></a>

## SCaptureManagerWidget::GenerateQuickSettingsMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 130 · prototype

```
TSharedRef<SWidget> SCaptureManagerWidget::GenerateQuickSettingsMenu()
```

[Разбор связанной реализации](symbols-0481.md#sym-480110)

<a id="sym-480388"></a>

## SCaptureManagerWidget::GenerateMessageWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 132 · prototype

```
void SCaptureManagerWidget::GenerateMessageWidget()
```

[Разбор связанной реализации](symbols-0481.md#sym-480111)

<a id="sym-480389"></a>

## SCaptureManagerWidget::ExtendToolBar

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 162 · prototype

```
void SCaptureManagerWidget::ExtendToolBar(bool bRegenerateDynamicSection=false)
```

[Разбор связанной реализации](symbols-0481.md#sym-480124)

<a id="sym-480390"></a>

## SCaptureManagerWidget::ExtendMenu

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 163 · prototype

```
void SCaptureManagerWidget::ExtendMenu(bool bRegenerateMenu=false)
```

[Разбор связанной реализации](symbols-0481.md#sym-480131)

<a id="sym-480391"></a>

## SCaptureManagerWidget::GenerateTakeSlateWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 165 · prototype

```
TSharedRef<SWidget> SCaptureManagerWidget::GenerateTakeSlateWidget()
```

[Разбор связанной реализации](symbols-0481.md#sym-480078)

<a id="sym-480392"></a>

## SCaptureManagerWidget::PopulateAddCaptureSourceComboBox

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 167 · prototype

```
TSharedRef<SWidget> SCaptureManagerWidget::PopulateAddCaptureSourceComboBox()
```

[Разбор связанной реализации](symbols-0481.md#sym-480080)

<a id="sym-480393"></a>

## SCaptureManagerWidget::CreateSelectedCaptureSourceType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 169 · prototype

```
void SCaptureManagerWidget::CreateSelectedCaptureSourceType(int64 InType)
```

[Разбор связанной реализации](symbols-0481.md#sym-480081)

<a id="sym-480394"></a>

## SCaptureManagerWidget::GetCreationTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 170 · prototype

```
FText SCaptureManagerWidget::GetCreationTooltip(FText InTypeName) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480082)

<a id="sym-480395"></a>

## SCaptureManagerWidget::CanSave

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 172 · prototype

```
bool SCaptureManagerWidget::CanSave()
```

[Разбор связанной реализации](symbols-0481.md#sym-480083)

<a id="sym-480396"></a>

## SCaptureManagerWidget::CanSaveAll

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 173 · prototype

```
bool SCaptureManagerWidget::CanSaveAll()
```

[Разбор связанной реализации](symbols-0481.md#sym-480084)

<a id="sym-480397"></a>

## SCaptureManagerWidget::CanRefresh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 174 · prototype

```
bool SCaptureManagerWidget::CanRefresh()
```

[Разбор связанной реализации](symbols-0481.md#sym-480085)

<a id="sym-480398"></a>

## SCaptureManagerWidget::CanStartStopCapture

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 175 · prototype

```
bool SCaptureManagerWidget::CanStartStopCapture() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480086)

<a id="sym-480399"></a>

## SCaptureManagerWidget::IsCaptureSourceSelected

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 176 · prototype

```
bool SCaptureManagerWidget::IsCaptureSourceSelected() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480087)

<a id="sym-480400"></a>

## SCaptureManagerWidget::HandleSave

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 178 · prototype

```
void SCaptureManagerWidget::HandleSave()
```

[Разбор связанной реализации](symbols-0481.md#sym-480088)

<a id="sym-480401"></a>

## SCaptureManagerWidget::HandleSaveAll

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 179 · prototype

```
void SCaptureManagerWidget::HandleSaveAll()
```

[Разбор связанной реализации](symbols-0481.md#sym-480089)

<a id="sym-480402"></a>

## SCaptureManagerWidget::HandleRefresh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 180 · prototype

```
void SCaptureManagerWidget::HandleRefresh()
```

[Разбор связанной реализации](symbols-0481.md#sym-480090)

<a id="sym-480403"></a>

## SCaptureManagerWidget::HandleStartStopCaptureToggle

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 181 · prototype

```
void SCaptureManagerWidget::HandleStartStopCaptureToggle()
```

[Разбор связанной реализации](symbols-0481.md#sym-480091)

<a id="sym-480404"></a>

## SCaptureManagerWidget::PresentTargetPicker

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 183 · prototype

```
void SCaptureManagerWidget::PresentTargetPicker()
```

[Разбор связанной реализации](symbols-0481.md#sym-480092)

<a id="sym-480405"></a>

## SCaptureManagerWidget::GetAutoSaveOnImportTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 185 · prototype

```
FText SCaptureManagerWidget::GetAutoSaveOnImportTooltip()
```

[Разбор связанной реализации](symbols-0481.md#sym-480096)

<a id="sym-480406"></a>

## SCaptureManagerWidget::ToggleAutoSaveOnImport

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 186 · prototype

```
void SCaptureManagerWidget::ToggleAutoSaveOnImport()
```

[Разбор связанной реализации](symbols-0481.md#sym-480097)

<a id="sym-480407"></a>

## SCaptureManagerWidget::IsAutoSaveOnImportToggled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 187 · prototype

```
bool SCaptureManagerWidget::IsAutoSaveOnImportToggled()
```

[Разбор связанной реализации](symbols-0481.md#sym-480098)

<a id="sym-480408"></a>

## SCaptureManagerWidget::StartCaptureConsoleHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 189 · prototype

```
void SCaptureManagerWidget::StartCaptureConsoleHandler(const TArray<FString> & InArguments)
```

[Разбор связанной реализации](symbols-0481.md#sym-480138)

<a id="sym-480409"></a>

## SCaptureManagerWidget::StopCaptureConsoleHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 190 · prototype

```
void SCaptureManagerWidget::StopCaptureConsoleHandler()
```

[Разбор связанной реализации](symbols-0481.md#sym-480139)

<a id="sym-480410"></a>

## SCaptureManagerWidget::StopCaptureHandler

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 191 · prototype

```
void SCaptureManagerWidget::StopCaptureHandler(FFootageCaptureSource * InSource,bool bInShouldFetchTake)
```

[Разбор связанной реализации](symbols-0481.md#sym-480140)

<a id="sym-480411"></a>

## SCaptureManagerWidget::VerifyTakeNumber

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 193 · prototype

```
bool SCaptureManagerWidget::VerifyTakeNumber(const FText & InNewNumber,FText & OutErrorText)
```

[Разбор связанной реализации](symbols-0481.md#sym-480132)

<a id="sym-480412"></a>

## SCaptureManagerWidget::HandleTakeNumberCommited

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 194 · prototype

```
void SCaptureManagerWidget::HandleTakeNumberCommited(const FText & InNewNumber,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0481.md#sym-480133)

<a id="sym-480413"></a>

## SCaptureManagerWidget::GetTakeNumber

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 195 · prototype

```
FText SCaptureManagerWidget::GetTakeNumber() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480134)

<a id="sym-480414"></a>

## SCaptureManagerWidget::VerifySlateName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 197 · prototype

```
bool SCaptureManagerWidget::VerifySlateName(const FText & InNewName,FText & OutErrorText)
```

[Разбор связанной реализации](symbols-0481.md#sym-480135)

<a id="sym-480415"></a>

## SCaptureManagerWidget::HandleSlateNameTextCommited

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 198 · prototype

```
void SCaptureManagerWidget::HandleSlateNameTextCommited(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0481.md#sym-480136)

<a id="sym-480416"></a>

## SCaptureManagerWidget::GetSlateName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 199 · prototype

```
FText SCaptureManagerWidget::GetSlateName() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480137)

<a id="sym-480417"></a>

## SCaptureManagerWidget::ToggleShowDevelopersContent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 201 · prototype

```
void SCaptureManagerWidget::ToggleShowDevelopersContent()
```

[Разбор связанной реализации](symbols-0481.md#sym-480145)

<a id="sym-480418"></a>

## SCaptureManagerWidget::IsShowingDevelopersContent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 202 · prototype

```
bool SCaptureManagerWidget::IsShowingDevelopersContent()
```

[Разбор связанной реализации](symbols-0481.md#sym-480146)

<a id="sym-480419"></a>

## SCaptureManagerWidget::GetShowOtherDevelopersToolTip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 203 · prototype

```
FText SCaptureManagerWidget::GetShowOtherDevelopersToolTip() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480147)

<a id="sym-480420"></a>

## SCaptureManagerWidget::OnShowOtherDevelopersCheckStateChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 204 · prototype

```
void SCaptureManagerWidget::OnShowOtherDevelopersCheckStateChanged(ECheckBoxState InCheckboxState)
```

[Разбор связанной реализации](symbols-0481.md#sym-480148)

<a id="sym-480421"></a>

## SCaptureManagerWidget::GetShowOtherDevelopersCheckState

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 205 · prototype

```
ECheckBoxState SCaptureManagerWidget::GetShowOtherDevelopersCheckState() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480149)

<a id="sym-480422"></a>

## SCaptureManagerWidget::RegenerateMenusAndToolbars

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 213 · prototype

```
void SCaptureManagerWidget::RegenerateMenusAndToolbars()
```

[Разбор связанной реализации](symbols-0481.md#sym-480141)

<a id="sym-480423"></a>

## SCaptureManagerWidget::OpenLiveLinkHub

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureManagerWidget.h, строка 215 · prototype

```
FReply SCaptureManagerWidget::OpenLiveLinkHub()
```

[Разбор связанной реализации](symbols-0481.md#sym-480142)

<a id="sym-480424"></a>

## FFootageTakeItem::~FFootageTakeItem

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 59 · function

```
FFootageTakeItem::~FFootageTakeItem()
```

AST · строки 59–63

```
61 Записывает в PreviewImage значение nullptr
62 Записывает в PreviewImageTexture значение nullptr
```

<a id="sym-480425"></a>

## FFootageTakeItem::AddReferencedObjects

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 65 · function

```
void FFootageTakeItem::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObject с аргументами PreviewImageTexture. Сам вызов записан как отдельная инструкция.

AST · строки 65–68

```
67 Вызывает Collector.AddReferencedObject(PreviewImageTexture)
```

<a id="sym-480426"></a>

## FFootageTakeItem::GetReferencerName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 70 · function

```
FString FFootageTakeItem::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FFootageTakeItem". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает TEXT("FFootageTakeItem")
```

<a id="sym-480427"></a>

## FFootageCaptureSource::FFootageCaptureSource

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 87 · prototype

```
FFootageCaptureSource::FFootageCaptureSource(UE::MetaHuman::FIngesterParams InIngesterParams)
```

[Разбор связанной реализации](symbols-0481.md#sym-480150)

<a id="sym-480428"></a>

## FFootageCaptureSource::GetIngester

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 88 · prototype

```
UE::MetaHuman::FIngester & FFootageCaptureSource::GetIngester()
```

[Разбор связанной реализации](symbols-0481.md#sym-480151)

<a id="sym-480429"></a>

## SCaptureSourcesWidget::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 136 · function

```
SCaptureSourcesWidget::SLATE_BEGIN_ARGS(SCaptureSourcesWidget)
```

AST · строки 136–138

```
136 Инициализирует — : _OwnerTab()
138 Пустое тело функции.
```

<a id="sym-480430"></a>

## SCaptureSourcesWidget::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 139 · prototype

```
SCaptureSourcesWidget::SLATE_ARGUMENT(TWeakPtr<SDockTab>,OwnerTab)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-480431"></a>

## SCaptureSourcesWidget::~SCaptureSourcesWidget

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 148 · prototype

```
SCaptureSourcesWidget::~SCaptureSourcesWidget()
```

[Разбор связанной реализации](symbols-0481.md#sym-480159)

<a id="sym-480432"></a>

## SCaptureSourcesWidget::Construct

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 150 · prototype

```
void SCaptureSourcesWidget::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0481.md#sym-480160)

<a id="sym-480433"></a>

## SCaptureSourcesWidget::Tick

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 152 · prototype

```
void SCaptureSourcesWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0481.md#sym-480172)

<a id="sym-480434"></a>

## SCaptureSourcesWidget::OnTargetFolderAssetPathChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 154 · prototype

```
void SCaptureSourcesWidget::OnTargetFolderAssetPathChanged(FText InTargetFolderAssetPath)
```

[Разбор связанной реализации](symbols-0481.md#sym-480176)

<a id="sym-480435"></a>

## SCaptureSourcesWidget::GetCaptureSources

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 156 · function

```
TArray<TSharedPtr<FFootageCaptureSource>> SCaptureSourcesWidget::GetCaptureSources()
```

AST · строки 156–156

```
156 Возвращает CaptureSources
```

<a id="sym-480436"></a>

## SCaptureSourcesWidget::StartCaptureSources

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 158 · prototype

```
void SCaptureSourcesWidget::StartCaptureSources()
```

[Разбор связанной реализации](symbols-0481.md#sym-480177)

<a id="sym-480437"></a>

## SCaptureSourcesWidget::RefreshCurrentCaptureSource

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 159 · prototype

```
void SCaptureSourcesWidget::RefreshCurrentCaptureSource() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480178)

<a id="sym-480438"></a>

## SCaptureSourcesWidget::GetCurrentCaptureSource

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 161 · prototype

```
const FFootageCaptureSource * SCaptureSourcesWidget::GetCurrentCaptureSource() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480179)

<a id="sym-480439"></a>

## SCaptureSourcesWidget::GetCurrentCaptureSource

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 162 · prototype

```
FFootageCaptureSource * SCaptureSourcesWidget::GetCurrentCaptureSource()
```

[Разбор связанной реализации](symbols-0481.md#sym-480180)

<a id="sym-480440"></a>

## SCaptureSourcesWidget::CanClose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 164 · prototype

```
bool SCaptureSourcesWidget::CanClose()
```

[Разбор связанной реализации](symbols-0481.md#sym-480181)

<a id="sym-480441"></a>

## SCaptureSourcesWidget::OnClose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 165 · prototype

```
void SCaptureSourcesWidget::OnClose()
```

[Разбор связанной реализации](symbols-0481.md#sym-480182)

<a id="sym-480442"></a>

## SCaptureSourcesWidget::IsShowingDevelopersContent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 167 · prototype

```
bool SCaptureSourcesWidget::IsShowingDevelopersContent() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480183)

<a id="sym-480443"></a>

## SCaptureSourcesWidget::IsShowingOtherDevelopersContent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 168 · prototype

```
bool SCaptureSourcesWidget::IsShowingOtherDevelopersContent() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480184)

<a id="sym-480444"></a>

## SCaptureSourcesWidget::ToggleShowDevelopersContent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 169 · prototype

```
void SCaptureSourcesWidget::ToggleShowDevelopersContent()
```

[Разбор связанной реализации](symbols-0481.md#sym-480185)

<a id="sym-480445"></a>

## SCaptureSourcesWidget::ToggleShowOtherDevelopersContent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 170 · prototype

```
void SCaptureSourcesWidget::ToggleShowOtherDevelopersContent()
```

[Разбор связанной реализации](symbols-0481.md#sym-480186)

<a id="sym-480446"></a>

## SCaptureSourcesWidget::OnCurrentCaptureSourceChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 174 · prototype

```
void SCaptureSourcesWidget::OnCurrentCaptureSourceChanged(TSharedPtr<FFootageCaptureSource> InCaptureSource,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0481.md#sym-480173)

<a id="sym-480447"></a>

## SCaptureSourcesWidget::OnCaptureSourceFinishedImportingTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 177 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void SCaptureSourcesWidget::OnCaptureSourceFinishedImportingTakes(const TArray<FMetaHumanTake> & InTakes,TSharedPtr<FFootageCaptureSource> InCaptureSource)
```

[Разбор связанной реализации](symbols-0481.md#sym-480174)

<a id="sym-480448"></a>

## SCaptureSourcesWidget::OnCaptureSourcePropertyEvent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 180 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void SCaptureSourcesWidget::OnCaptureSourcePropertyEvent(UObject * InObject,FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0481.md#sym-480170)

<a id="sym-480449"></a>

## SCaptureSourcesWidget::GetOrCreateCaptureData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 182 · prototype

```
UFootageCaptureData * SCaptureSourcesWidget::GetOrCreateCaptureData(const FString & InTargetIngestPath,const FString & InAssetName) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480175)

<a id="sym-480450"></a>

## SCaptureSourcesWidget::InitCaptureSourceList

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 186 · prototype

```
void SCaptureSourcesWidget::InitCaptureSourceList()
```

[Разбор связанной реализации](symbols-0481.md#sym-480163)

<a id="sym-480451"></a>

## SCaptureSourcesWidget::LoadCaptureSources

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 187 · prototype

```
void SCaptureSourcesWidget::LoadCaptureSources(const TArray<FAssetData> & InAssetDataCollection)
```

[Разбор связанной реализации](symbols-0481.md#sym-480164)

<a id="sym-480452"></a>

## SCaptureSourcesWidget::OnAssetAdded

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 188 · prototype

```
void SCaptureSourcesWidget::OnAssetAdded(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0481.md#sym-480165)

<a id="sym-480453"></a>

## SCaptureSourcesWidget::OnAssetRemoved

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 189 · prototype

```
void SCaptureSourcesWidget::OnAssetRemoved(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0481.md#sym-480166)

<a id="sym-480454"></a>

## SCaptureSourcesWidget::OnAssetRenamed

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 190 · prototype

```
void SCaptureSourcesWidget::OnAssetRenamed(const FAssetData & InAssetData,const FString & InOldObjectPath)
```

[Разбор связанной реализации](symbols-0481.md#sym-480167)

<a id="sym-480455"></a>

## SCaptureSourcesWidget::OnAssetUpdated

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 191 · prototype

```
void SCaptureSourcesWidget::OnAssetUpdated(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0481.md#sym-480168)

<a id="sym-480456"></a>

## SCaptureSourcesWidget::OnAssetReload

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 192 · prototype

```
void SCaptureSourcesWidget::OnAssetReload(EPackageReloadPhase InPhase,FPackageReloadedEvent * InPackageEvent)
```

[Разбор связанной реализации](symbols-0481.md#sym-480169)

<a id="sym-480457"></a>

## SCaptureSourcesWidget::IsCurrentCaptureSourceAssetValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 193 · prototype

```
bool SCaptureSourcesWidget::IsCurrentCaptureSourceAssetValid() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480171)

<a id="sym-480458"></a>

## SCaptureSourcesWidget::UpdateCaptureSourceFilterSettings

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 195 · prototype

```
void SCaptureSourcesWidget::UpdateCaptureSourceFilterSettings()
```

[Разбор связанной реализации](symbols-0481.md#sym-480187)

<a id="sym-480459"></a>

## SCaptureSourcesWidget::LoadCaptureSourceFilterFromSettings

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 196 · prototype

```
void SCaptureSourcesWidget::LoadCaptureSourceFilterFromSettings()
```

[Разбор связанной реализации](symbols-0481.md#sym-480188)

<a id="sym-480460"></a>

## SCaptureSourcesWidget::ToggleCaptureSourceFilterDevelopersContent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 197 · prototype

```
void SCaptureSourcesWidget::ToggleCaptureSourceFilterDevelopersContent()
```

[Разбор связанной реализации](symbols-0481.md#sym-480189)

<a id="sym-480461"></a>

## SCaptureSourcesWidget::ToggleCaptureSourceFilterShowOtherDevelopersContent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 198 · prototype

```
void SCaptureSourcesWidget::ToggleCaptureSourceFilterShowOtherDevelopersContent()
```

[Разбор связанной реализации](symbols-0481.md#sym-480190)

<a id="sym-480462"></a>

## SCaptureSourcesWidget::FilterCaptureSourceList

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/CaptureSourcesWidget.h, строка 199 · prototype

```
void SCaptureSourcesWidget::FilterCaptureSourceList()
```

[Разбор связанной реализации](symbols-0481.md#sym-480191)

<a id="sym-480463"></a>

## SFootageIngestWidget::SLATE_BEGIN_ARGS

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 51 · function

```
SFootageIngestWidget::SLATE_BEGIN_ARGS(SFootageIngestWidget)
```

AST · строки 51–53

```
51 Инициализирует — : _OwnerTab()
53 Пустое тело функции.
```

<a id="sym-480464"></a>

## SFootageIngestWidget::SLATE_ARGUMENT

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 54 · prototype

```
SFootageIngestWidget::SLATE_ARGUMENT(TWeakPtr<SDockTab>,OwnerTab)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-480465"></a>

## SFootageIngestWidget::Tick

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 60 · prototype

```
void SFootageIngestWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0481.md#sym-480246)

<a id="sym-480466"></a>

## SFootageIngestWidget::UnqueueTake

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 63 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool SFootageIngestWidget::UnqueueTake(TSharedPtr<FFootageTakeItem> Take,bool bCancelingSingleItem)
```

[Разбор связанной реализации](symbols-0481.md#sym-480293)

<a id="sym-480467"></a>

## SFootageIngestWidget::UnqueueTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 64 · prototype

```
void SFootageIngestWidget::UnqueueTakes(TArray<TSharedPtr<FFootageTakeItem>> Takes)
```

[Разбор связанной реализации](symbols-0481.md#sym-480294)

<a id="sym-480468"></a>

## SFootageIngestWidget::OnCurrentCaptureSourceChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 68 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void SFootageIngestWidget::OnCurrentCaptureSourceChanged(TSharedPtr<FFootageCaptureSource> InCaptureSource,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0481.md#sym-480247)

Комментарий исходника

```
called by CaptureManagerWidget after CaptureSourcesWidget has processed the event
```

<a id="sym-480469"></a>

## SFootageIngestWidget::OnCaptureSourcesChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 71 · prototype

```
void SFootageIngestWidget::OnCaptureSourcesChanged(TArray<TSharedPtr<FFootageCaptureSource>> InCaptureSources)
```

[Разбор связанной реализации](symbols-0481.md#sym-480259)

Комментарий исходника

```
called by CaptureManagerWidget after CaptureSourcesWidget has processed the event
```

<a id="sym-480470"></a>

## SFootageIngestWidget::OnCaptureSourceUpdated

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 74 · prototype

```
void SFootageIngestWidget::OnCaptureSourceUpdated(TSharedPtr<FFootageCaptureSource> InCaptureSource)
```

[Разбор связанной реализации](symbols-0481.md#sym-480260)

Комментарий исходника

```
called by CaptureManagerWidget after CaptureSourcesWidget has processed the event
```

<a id="sym-480471"></a>

## SFootageIngestWidget::OnCaptureSourceFinishedImportingTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 78 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void SFootageIngestWidget::OnCaptureSourceFinishedImportingTakes(const TArray<FMetaHumanTake> & InTakes,TSharedPtr<FFootageCaptureSource> InCaptureSource)
```

[Разбор связанной реализации](symbols-0481.md#sym-480288)

<a id="sym-480472"></a>

## SFootageIngestWidget::CanClose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 82 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool SFootageIngestWidget::CanClose()
```

[Разбор связанной реализации](symbols-0481.md#sym-480257)

Комментарий исходника

```
called by CaptureManagerWidget when capture manager is closed
```

<a id="sym-480473"></a>

## SFootageIngestWidget::OnClose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 83 · prototype

```
void SFootageIngestWidget::OnClose()
```

[Разбор связанной реализации](symbols-0481.md#sym-480258)

<a id="sym-480474"></a>

## SFootageIngestWidget::SetAutosaveAfterImport

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 86 · function

```
void SFootageIngestWidget::SetAutosaveAfterImport(bool bInAutosave)
```

Выполняет присваивание bSaveAfterIngest из bInAutosave. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–86

```
86 Записывает в bSaveAfterIngest значение bInAutosave
```

<a id="sym-480475"></a>

## SFootageIngestWidget::SaveImportedAssets

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 89 · prototype

```
void SFootageIngestWidget::SaveImportedAssets()
```

[Разбор связанной реализации](symbols-0481.md#sym-480292)

Комментарий исходника

```
called right after import if bSaveAfterIngest is on, or from clicking on CaptureManager's Save All button
```

<a id="sym-480476"></a>

## SFootageIngestWidget::SetDefaultAssetCreationPath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 90 · prototype

```
void SFootageIngestWidget::SetDefaultAssetCreationPath(const FString & InDefaultAssetCreationPath)
```

[Разбор связанной реализации](symbols-0481.md#sym-480273)

<a id="sym-480477"></a>

## SFootageIngestWidget::OnTakeViewSelectionChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 94 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void SFootageIngestWidget::OnTakeViewSelectionChanged(TSharedPtr<FFootageTakeItem> InTakeItem,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0481.md#sym-480261)

<a id="sym-480478"></a>

## SFootageIngestWidget::OnQueueListSelectionChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 95 · prototype

```
void SFootageIngestWidget::OnQueueListSelectionChanged(TSharedPtr<FFootageTakeItem> InTakeItem,ESelectInfo::Type InSelectInfo)
```

[Разбор связанной реализации](symbols-0481.md#sym-480262)

<a id="sym-480479"></a>

## SFootageIngestWidget::OnTakeFilterTextCommitted

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 98 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void SFootageIngestWidget::OnTakeFilterTextCommitted(const FText & InSearchText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0481.md#sym-480263)

<a id="sym-480480"></a>

## SFootageIngestWidget::OnTakeFilterTextChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 99 · prototype

```
void SFootageIngestWidget::OnTakeFilterTextChanged(const FText & InSearchText)
```

[Разбор связанной реализации](symbols-0481.md#sym-480264)

<a id="sym-480481"></a>

## SFootageIngestWidget::GetTakeCountText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 101 · prototype

```
FText SFootageIngestWidget::GetTakeCountText() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480265)

<a id="sym-480482"></a>

## SFootageIngestWidget::OnImportTakesClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 103 · prototype

```
FReply SFootageIngestWidget::OnImportTakesClicked()
```

[Разбор связанной реализации](symbols-0481.md#sym-480266)

<a id="sym-480483"></a>

## SFootageIngestWidget::IsImportTakesEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 104 · prototype

```
bool SFootageIngestWidget::IsImportTakesEnabled() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480268)

<a id="sym-480484"></a>

## SFootageIngestWidget::OnCancelAllImportClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 105 · prototype

```
FReply SFootageIngestWidget::OnCancelAllImportClicked()
```

[Разбор связанной реализации](symbols-0481.md#sym-480269)

<a id="sym-480485"></a>

## SFootageIngestWidget::IsCancelAllImportEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 106 · prototype

```
bool SFootageIngestWidget::IsCancelAllImportEnabled() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480271)

<a id="sym-480486"></a>

## SFootageIngestWidget::OnClearAllImportClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 107 · prototype

```
FReply SFootageIngestWidget::OnClearAllImportClicked()
```

[Разбор связанной реализации](symbols-0481.md#sym-480270)

<a id="sym-480487"></a>

## SFootageIngestWidget::IsClearAllImportEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 108 · prototype

```
bool SFootageIngestWidget::IsClearAllImportEnabled() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480272)

<a id="sym-480488"></a>

## SFootageIngestWidget::OnQueueButtonClicked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 110 · prototype

```
FReply SFootageIngestWidget::OnQueueButtonClicked()
```

[Разбор связанной реализации](symbols-0481.md#sym-480274)

<a id="sym-480489"></a>

## SFootageIngestWidget::IsQueueButtonEnabled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 111 · prototype

```
bool SFootageIngestWidget::IsQueueButtonEnabled() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480275)

<a id="sym-480490"></a>

## SFootageIngestWidget::GetQueueButtonIcon

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 112 · prototype

```
const FSlateBrush * SFootageIngestWidget::GetQueueButtonIcon() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480276)

<a id="sym-480491"></a>

## SFootageIngestWidget::GetQueueButtonText

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 113 · prototype

```
FText SFootageIngestWidget::GetQueueButtonText() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480277)

<a id="sym-480492"></a>

## SFootageIngestWidget::GetQueueButtonTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 114 · prototype

```
FText SFootageIngestWidget::GetQueueButtonTooltip() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480278)

<a id="sym-480493"></a>

## SFootageIngestWidget::GetTargetFolderPickerPathTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 115 · prototype

```
FText SFootageIngestWidget::GetTargetFolderPickerPathTooltip() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480279)

<a id="sym-480494"></a>

## SFootageIngestWidget::SubscribeToCaptureSourceEvents

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 117 · prototype

```
void SFootageIngestWidget::SubscribeToCaptureSourceEvents(TSharedPtr<FFootageCaptureSource> & CaptureSource)
```

[Разбор связанной реализации](symbols-0481.md#sym-480250)

<a id="sym-480495"></a>

## SFootageIngestWidget::OnGetTakeImported

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 120 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void SFootageIngestWidget::OnGetTakeImported(struct FMetaHumanCapturePerTakeVoidResult InResult)
```

[Разбор связанной реализации](symbols-0481.md#sym-480267)

<a id="sym-480496"></a>

## SFootageIngestWidget::IsCurrentCaptureSourceAssetValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 130 · prototype

```
bool SFootageIngestWidget::IsCurrentCaptureSourceAssetValid() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480280)

<a id="sym-480497"></a>

## SFootageIngestWidget::GetTakeItemById

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 132 · prototype

```
TSharedPtr<FFootageTakeItem> SFootageIngestWidget::GetTakeItemById(FFootageCaptureSource & InCaptureSource,TakeId InTakeId)
```

[Разбор связанной реализации](symbols-0481.md#sym-480299)

<a id="sym-480498"></a>

## SFootageIngestWidget::UpdateTakeList

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 133 · prototype

```
void SFootageIngestWidget::UpdateTakeList(TSharedPtr<FFootageCaptureSource> InCaptureSource,const TArray<int32> & NewTakes)
```

Реализация для этой записи пока не установлена.

<a id="sym-480499"></a>

## SFootageIngestWidget::RemoveFromTakeList

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 134 · prototype

```
void SFootageIngestWidget::RemoveFromTakeList(TSharedPtr<FFootageCaptureSource> InCaptureSource,const TArray<TakeId> & RemovedTakes)
```

[Разбор связанной реализации](symbols-0481.md#sym-480283)

<a id="sym-480500"></a>

## SFootageIngestWidget::UpdateThumbnail

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 135 · prototype

```
void SFootageIngestWidget::UpdateThumbnail(FFootageCaptureSource & InCaptureSource,TakeId InTakeId)
```

[Разбор связанной реализации](symbols-0481.md#sym-480298)

<a id="sym-480501"></a>

## SFootageIngestWidget::LoadThumbnail

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 136 · prototype

```
bool SFootageIngestWidget::LoadThumbnail(const TArray<uint8> & InThumbnailRawData,TSharedPtr<FFootageTakeItem> InTakeItem)
```

[Разбор связанной реализации](symbols-0481.md#sym-480300)

<a id="sym-480502"></a>

## SFootageIngestWidget::GetCurrentTakeList

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 137 · prototype

```
TArray<TSharedPtr<FFootageTakeItem>> & SFootageIngestWidget::GetCurrentTakeList()
```

[Разбор связанной реализации](symbols-0481.md#sym-480286)

<a id="sym-480503"></a>

## SFootageIngestWidget::SetTakeViewListSource

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 138 · prototype

```
void SFootageIngestWidget::SetTakeViewListSource(TArray<TSharedPtr<FFootageTakeItem>> * InListSource)
```

[Разбор связанной реализации](symbols-0481.md#sym-480287)

<a id="sym-480504"></a>

## SFootageIngestWidget::GetOrCreateCaptureData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 140 · prototype

```
UFootageCaptureData * SFootageIngestWidget::GetOrCreateCaptureData(const FString & InTargetIngestPath,const FString & InAssetName) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480289)

<a id="sym-480505"></a>

## SFootageIngestWidget::GetCaptureData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 141 · prototype

```
UFootageCaptureData * SFootageIngestWidget::GetCaptureData(const FString & InTargetIngestPath,const FString & InAssetName) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480290)

<a id="sym-480506"></a>

## SFootageIngestWidget::GetAssetsInPath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 142 · prototype

```
TArray<FAssetData> SFootageIngestWidget::GetAssetsInPath(const FString & InTargetIngestPath)
```

[Разбор связанной реализации](symbols-0481.md#sym-480291)

<a id="sym-480507"></a>

## SFootageIngestWidget::CheckIfTakeShouldBeIngested

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 144 · prototype

```
bool SFootageIngestWidget::CheckIfTakeShouldBeIngested(const FString & InSourceName,const TakeId InTakeId) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480301)

<a id="sym-480508"></a>

## SFootageIngestWidget::PresentDialogForIngestedTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 145 · prototype

```
bool SFootageIngestWidget::PresentDialogForIngestedTakes(const TArray<TSharedPtr<FFootageTakeItem>> & InAlreadyIngestedTakes) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480302)

<a id="sym-480509"></a>

## SFootageIngestWidget::LoadAlreadyIngestedTakes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 147 · prototype

```
void SFootageIngestWidget::LoadAlreadyIngestedTakes(const TSharedPtr<FFootageCaptureSource> InCaptureSource)
```

[Разбор связанной реализации](symbols-0481.md#sym-480303)

<a id="sym-480510"></a>

## SFootageIngestWidget::CheckIfTakeIsAlreadyIngested

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 148 · prototype

```
void SFootageIngestWidget::CheckIfTakeIsAlreadyIngested(const TSharedPtr<FFootageTakeItem> InTake)
```

[Разбор связанной реализации](symbols-0481.md#sym-480304)

<a id="sym-480511"></a>

## SFootageIngestWidget::CreatePathPicker

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 151 · prototype

```
TSharedRef<SWidget> SFootageIngestWidget::CreatePathPicker(const FPathPickerConfig & PathPickerConfig)
```

Реализация для этой записи пока не установлена.

<a id="sym-480512"></a>

## SFootageIngestWidget::OnTargetPathChange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 152 · prototype

```
void SFootageIngestWidget::OnTargetPathChange(const FString & NewPath)
```

[Разбор связанной реализации](symbols-0481.md#sym-480296)

<a id="sym-480513"></a>

## SFootageIngestWidget::GetPathPickerContent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 153 · prototype

```
TSharedRef<SWidget> SFootageIngestWidget::GetPathPickerContent()
```

[Разбор связанной реализации](symbols-0481.md#sym-480295)

<a id="sym-480514"></a>

## SFootageIngestWidget::AddAutoReimportExemption

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 205 · prototype

```
void SFootageIngestWidget::AddAutoReimportExemption(UEditorLoadingSavingSettings * Settings,FString DirectoryPath)
```

[Разбор связанной реализации](symbols-0481.md#sym-480297)

<a id="sym-480515"></a>

## SFootageIngestWidget::PathOnDiskFromAssetPath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 206 · prototype

```
FString SFootageIngestWidget::PathOnDiskFromAssetPath(const FString & InAssetPath)
```

[Разбор связанной реализации](symbols-0481.md#sym-480248)

<a id="sym-480516"></a>

## SFootageIngestWidget::GetDefaultAssetPath

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/FootageIngestWidget.h, строка 207 · prototype

```
FString SFootageIngestWidget::GetDefaultAssetPath(const FName & InCaptureSourcePackageName)
```

[Разбор связанной реализации](symbols-0481.md#sym-480249)

<a id="sym-480517"></a>

## FMetaHumanFootageRetrievalWindowStyle::GetStyleSetName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/MetaHumanFootageRetrievalWindowStyle.h, строка 14 · prototype

```
const FName & FMetaHumanFootageRetrievalWindowStyle::GetStyleSetName() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480311)

<a id="sym-480518"></a>

## FMetaHumanFootageRetrievalWindowStyle::Get

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/MetaHumanFootageRetrievalWindowStyle.h, строка 15 · prototype

```
const FMetaHumanFootageRetrievalWindowStyle & FMetaHumanFootageRetrievalWindowStyle::Get()
```

[Разбор связанной реализации](symbols-0481.md#sym-480312)

<a id="sym-480519"></a>

## FMetaHumanFootageRetrievalWindowStyle::ReloadTextures

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/MetaHumanFootageRetrievalWindowStyle.h, строка 17 · prototype

```
void FMetaHumanFootageRetrievalWindowStyle::ReloadTextures()
```

[Разбор связанной реализации](symbols-0481.md#sym-480313)

<a id="sym-480520"></a>

## FMetaHumanFootageRetrievalWindowStyle::Register

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/MetaHumanFootageRetrievalWindowStyle.h, строка 19 · prototype

```
void FMetaHumanFootageRetrievalWindowStyle::Register()
```

[Разбор связанной реализации](symbols-0481.md#sym-480314)

<a id="sym-480521"></a>

## FMetaHumanFootageRetrievalWindowStyle::Unregister

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/MetaHumanFootageRetrievalWindowStyle.h, строка 20 · prototype

```
void FMetaHumanFootageRetrievalWindowStyle::Unregister()
```

[Разбор связанной реализации](symbols-0481.md#sym-480315)

<a id="sym-480522"></a>

## FMetaHumanFootageRetrievalWindowStyle::FMetaHumanFootageRetrievalWindowStyle

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanFootageIngest/Public/MetaHumanFootageRetrievalWindowStyle.h, строка 24 · prototype

```
FMetaHumanFootageRetrievalWindowStyle::FMetaHumanFootageRetrievalWindowStyle()
```

[Разбор связанной реализации](symbols-0481.md#sym-480310)

<a id="sym-480523"></a>

## FLandmarkConfigIdentityHelper::FLandmarkConfigIdentityHelper

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/LandmarkConfigIdentityHelper.cpp, строка 20 · function

```
FLandmarkConfigIdentityHelper::FLandmarkConfigIdentityHelper()
```

AST · строки 20–47

```
22 Записывает в NeutralPoseCurveExclusionList значение {"pt_tooth_lower", "pt_tooth_upper", "pt_tooth_lower_2", "pt_tooth_upper_2", "pt_frankfurt_fl", "pt_frankfurt_fr", "pt_frankfurt_rl", "pt_frankfurt_rr"}
23 Записывает в NeutralPoseGroupExclusionList значение {"teeth", "cheeks_l", "cheeks_r"}
25 Записывает в TeethPoseCurveExclusionList значение {"brow_middle_line_l", "brow_middle_line_r", "crv_ear_outer_helix_l", "ear_outer_helix_r", "crv_ear_inner_helix_l", "crv_ear_inner_helix_r", "crv_ear_central_lower_l", "crv_ear_central_lower_r", "crv_ear_central_upper_l", "crv_ear_central_upper_r", "pt_frankfurt_fl", "pt_frankfurt_fr", "pt_frankfurt_rl", "pt_frankfurt_rr"}
28 Записывает в TeethPoseGroupExclusionList значение {"cheeks_l", "cheeks_r", "ear_l", "ear_r"}
31 Записывает в PerformanceCurveGroups значение { "teeth", "brow_l", "brow_r", "eye_l", "eye_r", "lip_upper", "lip_lower" }
32 Записывает в PerformanceCurveList значение { "crv_eyelid_lower_l", "crv_eyelid_lower_r", "crv_eyelid_upper_l", "crv_eyelid_upper_r", "crv_iris_l", "crv_iris_r", "crv_lip_upper_outer_l", "crv_lip_upper_outer_r", "crv_lip_lower_outer_l", "crv_lip_lower_outer_r", "crv_lip_lower_inner_l", "crv_lip_lower_inner_r", "crv_lip_upper_inner_l", "crv_lip_upper_inner_r", "crv_lip_philtrum_l", "crv_lip_philtrum_r", "pt_tooth_lower", "crv_brow_upper_l", "crv_brow_lower_l", "crv_brow_intermediate_l", "crv_brow_upper_r", "crv_brow_lower_r", "crv_brow_intermediate_r", "crv_eyefold_l", "crv_eyefold_r", "pt_left_contact", "pt_right_contact" }
38 Записывает в NeutralNoBrowsIrisPoseCurveExclusionList значение NeutralPoseCurveExclusionList
39 Вызывает NeutralNoBrowsIrisPoseCurveExclusionList.Append({"crv_brow_upper_l", "crv_brow_lower_l", "crv_brow_intermediate_l", "crv_brow_upper_r", "crv_brow_lower_r", "crv_brow_intermediate_r", "crv_iris_l", "crv_iris_r",})
40 Записывает в NeutralNoBrowsPoseGroupExclusionList значение NeutralPoseGroupExclusionList
40 Операция — ;
41 Вызывает NeutralNoBrowsPoseGroupExclusionList.Append({"brow_l", "brow_r"})
43 Если (!LoadCurvesAndLandmarksFromJson(TEXT("curves_config.json")) || !LoadGroupsFromJson(TEXT("curve_groups.json")))
45   Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Failed to load curve data for the outliner")
```

<a id="sym-480524"></a>

## FLandmarkConfigIdentityHelper::~FLandmarkConfigIdentityHelper

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/LandmarkConfigIdentityHelper.cpp, строка 49 · function

```
FLandmarkConfigIdentityHelper::~FLandmarkConfigIdentityHelper()
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-480525"></a>

## FLandmarkConfigIdentityHelper::GetMarkerDefs

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/LandmarkConfigIdentityHelper.cpp, строка 53 · function

```
TSharedPtr<FMarkerDefs> FLandmarkConfigIdentityHelper::GetMarkerDefs() const
```

AST · строки 53–56

```
55 Возвращает MarkerDefs
```

<a id="sym-480526"></a>

## FLandmarkConfigIdentityHelper::LoadCurvesAndLandmarksFromJson

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/LandmarkConfigIdentityHelper.cpp, строка 58 · function

```
bool FLandmarkConfigIdentityHelper::LoadCurvesAndLandmarksFromJson(const FString & InFileName)
```

AST · строки 58–88

```
60 Объявляет — const FString JsonFilePath = IPluginManager::Get().FindPlugin(TEXT(UE_PLUGIN_NAME))->GetContentDir() + "/MeshFitting/Template/" + InFileName;
62 Объявляет — FString JsonString;
64 Вызывает FFileHelper::LoadFileToString(JsonString, *JsonFilePath)
66 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShareable(new FJsonObject());
67 Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(JsonString);
69 Если (FJsonSerializer::Deserialize(JsonReader, JsonObject) && JsonObject.IsValid())
71   Если (const TSharedPtr<FJsonValue> ConfigDataEntry = JsonObject->GetFieldUntyped(TEXT("data")); ConfigDataEntry.IsValid())
73     Объявляет — const TMap<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& ConfigCurveDataMap = ConfigDataEntry->AsObject()->Values;
74     Вызывает PopulateMarkerDataFromConfig(ConfigCurveDataMap)
76   Иначе
78     Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Unable to parse curves_config.json. The config does not contain data field")
81 Иначе
83   Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "%ls", *JsonReader->GetErrorMessage())
84   Возвращает false
87 Возвращает true
```

<a id="sym-480527"></a>

## FLandmarkConfigIdentityHelper::LoadGroupsFromJson

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/LandmarkConfigIdentityHelper.cpp, строка 90 · function

```
bool FLandmarkConfigIdentityHelper::LoadGroupsFromJson(const FString & InFileName) const
```

AST · строки 90–138

```
92 Объявляет — const FString JsonFilePath = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME)->GetContentDir() + "/MeshFitting/Template/" + InFileName;
94 Объявляет — FString JsonString;
96 Вызывает FFileHelper::LoadFileToString(JsonString, *JsonFilePath)
98 Объявляет — TSharedPtr<FJsonObject> RootJsonObject = MakeShareable(new FJsonObject());
99 Объявляет — TSharedRef<TJsonReader<>> JsonReader = TJsonReaderFactory<>::Create(JsonString);
101 Если (FJsonSerializer::Deserialize(JsonReader, RootJsonObject) && RootJsonObject.IsValid())
103   Объявляет — const TMap<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Values = RootJsonObject->Values;
104   Вызывает MarkerDefs->GroupNames.Empty()
105   Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Pair : Values)
107     Объявляет — const FString GroupName(Pair.Key);
108     Вызывает MarkerDefs->GroupNames.Add(GroupName)
110     Объявляет — const TSharedPtr<FJsonValue> JsonValue = Pair.Value;
111     Объявляет — const TArray<TSharedPtr<FJsonValue>> CurvesArray = JsonValue->AsArray();
113     Цикл — for (int32 Index = 0; Index < CurvesArray.Num(); ++Index)
115       Объявляет — FString CurveName = CurvesArray[Index]->AsString();
117       Объявляет — int32 FoundIndex = MarkerDefs->CurveDefs.IndexOfByPredicate ( [&CurveName](const FMarkerCurveDef& Curve) { return CurveName == Curve.Name; } );
125       Если (FoundIndex >= 0)
127         Вызывает MarkerDefs->CurveDefs[FoundIndex].GroupTagIDs.Add(GroupName)
132 Иначе
134   Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "%ls", *JsonReader->GetErrorMessage())
135   Возвращает false
137 Возвращает true
```

<a id="sym-480528"></a>

## FLandmarkConfigIdentityHelper::LoadGroupsFromJson::__anon0fed79ad0102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/LandmarkConfigIdentityHelper.cpp, строка 120 · function

```
FLandmarkConfigIdentityHelper::LoadGroupsFromJson::__anon0fed79ad0102(const FMarkerCurveDef& Curve)
```

Лямбда AST · строки 120–122

```
119 Захват лямбды — [&CurveName]
121 Возвращает CurveName == Curve.Name
```

<a id="sym-480529"></a>

## FLandmarkConfigIdentityHelper::PopulateMarkerDataFromConfig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/LandmarkConfigIdentityHelper.cpp, строка 140 · function

```
void FLandmarkConfigIdentityHelper::PopulateMarkerDataFromConfig(const TMap<FJsonObject::FStringType,TSharedPtr<class FJsonValue>> & InConfigContourData)
```

AST · строки 140–227

```
142 Записывает в MarkerDefs значение MakeShared<FMarkerDefs>()
143 Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Pair : InConfigContourData)
145   Объявляет — FString Name(Pair.Key);
146   Объявляет — TSharedPtr<FJsonValue> JsonValue = Pair.Value;
147   Объявляет — TSharedPtr<FJsonObject> SubObject = JsonValue->AsObject();
148   Объявляет — FString SubObjectType = SubObject->GetStringField(TEXT("type"));
149   Если (SubObjectType == TEXT("curve"))
151     Объявляет — FMarkerCurveDef MarkerCurveDef;
152     Записывает в MarkerCurveDef.Name значение Name
155     Вызывает SubObject->TryGetStringField(TEXT("start"), MarkerCurveDef.StartPointName)
156     Вызывает SubObject->TryGetStringField(TEXT("end"), MarkerCurveDef.EndPointName)
158     Объявляет — const TArray<TSharedPtr<FJsonValue>>* VertexIDs;
159     Вызывает SubObject->TryGetArrayField(TEXT("vIDs"), VertexIDs)
160     Перебор — for (TSharedPtr<FJsonValue> ID : *VertexIDs)
162       Вызывает MarkerCurveDef.VertexIDs.Add(ID->AsNumber())
165     Если (!SubObject->TryGetStringField(TEXT("Mesh"), MarkerCurveDef.CurveMeshFromConfig))
167       Записывает в MarkerCurveDef.CurveMeshFromConfig значение "head"
171     Объявляет — const TArray<TSharedPtr<FJsonValue>>* ScreenPositions;
172     Вызывает SubObject->TryGetArrayField(TEXT("screen_default"), ScreenPositions)
173     Объявляет — TArray<FVector2D> Positions;
174     Вызывает Positions.Init(FVector2D(UE_SMALL_NUMBER, UE_SMALL_NUMBER), ScreenPositions->Num() / 2)
176     Объявляет — int32 ScreenPositionCtr = 0;
177     Перебор — for (TSharedPtr<FJsonValue> Pos : *ScreenPositions)
179       Если (Positions[ScreenPositionCtr].X == UE_SMALL_NUMBER)
181         Записывает в Positions[ScreenPositionCtr].X значение Pos->AsNumber()
183       Иначе
185         Записывает в Positions[ScreenPositionCtr].Y значение Pos->AsNumber()
186         Операция — ++ScreenPositionCtr
190     Записывает в MarkerCurveDef.DefaultScreenPoints значение Positions
192     Вызывает MarkerDefs->CurveDefs.Add(MarkerCurveDef)
194   Иначе
194     Если (SubObjectType == TEXT("landmark"))
196       Объявляет — FString VIDString = SubObject->GetStringField(TEXT("vID"));
197       Объявляет — int32 VertexID = FCString::Atoi(*VIDString);
199       Объявляет — const TArray<TSharedPtr<FJsonValue>>* ScreenPositions;
200       Вызывает SubObject->TryGetArrayField(TEXT("screen_default"), ScreenPositions)
201       Объявляет — TArray<FVector2D> Positions = { FVector2D((*ScreenPositions)[0]->AsNumber(), ScreenPositions->Last()->AsNumber()) };
203       Если (SubObject->HasField(TEXT("point_curve")))
205         Объявляет — FMarkerCurveDef MarkerCurveDef;
206         Записывает в MarkerCurveDef.Name значение Name
207         Вызывает MarkerCurveDef.VertexIDs.Add(VertexID)
209         Записывает в MarkerCurveDef.DefaultScreenPoints значение Positions
210         Вызывает MarkerDefs->CurveDefs.Add(MarkerCurveDef)
212       Иначе
214         Вызывает MarkerDefs->Landmarks.Add(Name, VertexID)
215         Вызывает MarkerDefs->DefaultScreenPoints.Add(Name, Positions.Last())
217         Объявляет — FString VertexMesh;
218         Если (!SubObject->TryGetStringField(TEXT("mesh"), VertexMesh))
220           Записывает в VertexMesh значение "head"
223         Вызывает MarkerDefs->CurveMeshesForMarkers.Add(Name, VertexMesh)
```

<a id="sym-480530"></a>

## FLandmarkConfigIdentityHelper::GetCurvesForPreset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/LandmarkConfigIdentityHelper.cpp, строка 229 · function

```
TArray<FMarkerCurveDef> FLandmarkConfigIdentityHelper::GetCurvesForPreset(const ECurvePresetType & InCurvePreset) const
```

AST · строки 229–269

```
231 Объявляет — TArray<FMarkerCurveDef> PresetCurves = MarkerDefs->CurveDefs;
233 Если (InCurvePreset == ECurvePresetType::Identity_NeutralPose)
235   Вызывает PresetCurves.RemoveAll([this](const FMarkerCurveDef& CurveDef) { return NeutralPoseCurveExclusionList.Contains(CurveDef.Name); })
240 Иначе
240   Если (InCurvePreset == ECurvePresetType::Identity_TeethPose)
242     Вызывает PresetCurves.RemoveAll([this](const FMarkerCurveDef& CurveDef) { return TeethPoseCurveExclusionList.Contains(CurveDef.Name); })
247   Иначе
247     Если (InCurvePreset == ECurvePresetType::Performance)
249       Объявляет — TArray<FMarkerCurveDef> PerformanceCurves;
250       Перебор — for (const FMarkerCurveDef& Curve : PresetCurves)
252         Если (PerformanceCurveList.Contains(Curve.Name))
254           Вызывает PerformanceCurves.Add(Curve)
258       Записывает в PresetCurves значение PerformanceCurves
260     Иначе
260       Если (InCurvePreset == ECurvePresetType::NeutralPose_NoBrowsNoIris)
262         Вызывает PresetCurves.RemoveAll([this](const FMarkerCurveDef& CurveDef) { return NeutralNoBrowsIrisPoseCurveExclusionList.Contains(CurveDef.Name); })
268 Возвращает PresetCurves
```

<a id="sym-480531"></a>

## FLandmarkConfigIdentityHelper::GetCurvesForPreset::__anon0fed79ad0202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/LandmarkConfigIdentityHelper.cpp, строка 236 · function

```
FLandmarkConfigIdentityHelper::GetCurvesForPreset::__anon0fed79ad0202(const FMarkerCurveDef& CurveDef)
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — [this]
237 Возвращает NeutralPoseCurveExclusionList.Contains(CurveDef.Name)
```

<a id="sym-480532"></a>

## FLandmarkConfigIdentityHelper::GetCurvesForPreset::__anon0fed79ad0302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/LandmarkConfigIdentityHelper.cpp, строка 243 · function

```
FLandmarkConfigIdentityHelper::GetCurvesForPreset::__anon0fed79ad0302(const FMarkerCurveDef& CurveDef)
```

Лямбда AST · строки 243–245

```
242 Захват лямбды — [this]
244 Возвращает TeethPoseCurveExclusionList.Contains(CurveDef.Name)
```

<a id="sym-480533"></a>

## FLandmarkConfigIdentityHelper::GetCurvesForPreset::__anon0fed79ad0402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/LandmarkConfigIdentityHelper.cpp, строка 263 · function

```
FLandmarkConfigIdentityHelper::GetCurvesForPreset::__anon0fed79ad0402(const FMarkerCurveDef& CurveDef)
```

Лямбда AST · строки 263–265

```
262 Захват лямбды — [this]
264 Возвращает NeutralNoBrowsIrisPoseCurveExclusionList.Contains(CurveDef.Name)
```

<a id="sym-480534"></a>

## FLandmarkConfigIdentityHelper::GetMeshPartFromConfigName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/LandmarkConfigIdentityHelper.cpp, строка 271 · function

```
EIdentityPartMeshes FLandmarkConfigIdentityHelper::GetMeshPartFromConfigName(const FString & InMeshName) const
```

AST · строки 271–289

```
273 Объявляет — EIdentityPartMeshes MeshPart = EIdentityPartMeshes::Invalid;
275 Если (InMeshName == "head")
277   Записывает в MeshPart значение EIdentityPartMeshes::Head
279 Иначе
279   Если (InMeshName == "eye_right")
281     Записывает в MeshPart значение EIdentityPartMeshes::RightEye
283   Иначе
283     Если (InMeshName == "eye_left")
285       Записывает в MeshPart значение EIdentityPartMeshes::LeftEye
288 Возвращает MeshPart
```

<a id="sym-480535"></a>

## FLandmarkConfigIdentityHelper::GetGroupListForSelectedPreset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/LandmarkConfigIdentityHelper.cpp, строка 291 · function

```
TArray<FString> FLandmarkConfigIdentityHelper::GetGroupListForSelectedPreset(const ECurvePresetType & InSelectedPreset) const
```

AST · строки 291–327

```
293 Объявляет — TArray<FString> GroupsForPose = MarkerDefs->GroupNames;
295 Если (InSelectedPreset == ECurvePresetType::Identity_NeutralPose)
297   Перебор — for (const FString& Curve : NeutralPoseGroupExclusionList)
299     Если (GroupsForPose.Contains(Curve))
301       Вызывает GroupsForPose.Remove(Curve)
305 Иначе
305   Если (InSelectedPreset == ECurvePresetType::Identity_TeethPose)
307     Перебор — for (const FString& Curve : TeethPoseGroupExclusionList)
309       Если (GroupsForPose.Contains(Curve))
311         Вызывает GroupsForPose.Remove(Curve)
315   Иначе
315     Если (InSelectedPreset == ECurvePresetType::NeutralPose_NoBrowsNoIris)
317       Перебор — for (const FString& Curve : NeutralNoBrowsPoseGroupExclusionList)
319         Если (GroupsForPose.Contains(Curve))
321           Вызывает GroupsForPose.Remove(Curve)
326 Возвращает GroupsForPose
```

<a id="sym-480536"></a>

## FLandmarkConfigIdentityHelper::GetCurvePresetFromIdentityPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/LandmarkConfigIdentityHelper.cpp, строка 329 · function

```
ECurvePresetType FLandmarkConfigIdentityHelper::GetCurvePresetFromIdentityPose(const EIdentityPoseType & InIdentityPoseType) const
```

AST · строки 329–343

```
331 Объявляет — ECurvePresetType Preset = ECurvePresetType::Invalid;
333 Если (InIdentityPoseType == EIdentityPoseType::Neutral)
335   Записывает в Preset значение ECurvePresetType::Identity_NeutralPose
337 Иначе
337   Если (InIdentityPoseType == EIdentityPoseType::Teeth)
339     Записывает в Preset значение ECurvePresetType::Identity_TeethPose
342 Возвращает Preset
```

<a id="sym-480537"></a>

## FLandmarkConfigIdentityHelper::GetProjectedScreenCoordinates

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/LandmarkConfigIdentityHelper.cpp, строка 345 · function

```
void FLandmarkConfigIdentityHelper::GetProjectedScreenCoordinates(const TArray<FVector> & InWorldPositions,const FMinimalViewInfo & InViewInfo,TArray<FVector2d> & OutScreenPositions,const FIntRect & InViewRect) const
```

AST · строки 345–366

```
348 Объявляет — TArray<bool> ValidFlags;
349 Объявляет — TOptional<FMatrix> CustomProjectionMatrix;
351 Объявляет — FMatrix CaptureViewMatrix, CaptureProjectionMatrix, CaptureViewProjectionMatrix;
352 Вызывает UGameplayStatics::CalculateViewProjectionMatricesFromMinimalView(InViewInfo, CustomProjectionMatrix, CaptureViewMatrix, CaptureProjectionMatrix, CaptureViewProjectionMatrix)
355 Объявляет — FVector2d OutScreenPosition;
356 Вызывает OutScreenPositions.Init(FVector2D::ZeroVector, InWorldPositions.Num())
359 Цикл — for (int32 i = 0; i < InWorldPositions.Num(); i++)
361   Если (FSceneView::ProjectWorldToScreen(InWorldPositions[i], InViewRect, CaptureViewProjectionMatrix, OutScreenPosition))
363     Записывает в OutScreenPositions[i] значение OutScreenPosition
```

<a id="sym-480538"></a>

## FLandmarkConfigIdentityHelper::ProjectPromotedFrameCurvesOnTemplateMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/LandmarkConfigIdentityHelper.cpp, строка 368 · function

```
FFrameTrackingContourData FLandmarkConfigIdentityHelper::ProjectPromotedFrameCurvesOnTemplateMesh(const FMinimalViewInfo & InViewInfo,const TMap<EIdentityPartMeshes,TArray<FVector>> & InTemplateMeshVertices,const ECurvePresetType & InSelectedPreset,const FIntRect & InViewRect) const
```

AST · строки 368–414

```
371 Объявляет — FFrameTrackingContourData Contours;
372 Объявляет — TArray<FMarkerCurveDef> CurvesForPose = GetCurvesForPreset(InSelectedPreset);
374 Перебор — for (const FMarkerCurveDef& Curve : CurvesForPose)
376   Объявляет — TArray<FVector> FeatureVerts;
378   Если (const TArray<FVector>* MeshVertices = InTemplateMeshVertices.Find(GetMeshPartFromConfigName(Curve.CurveMeshFromConfig)))
380     Перебор — for (const int32 ID : Curve.VertexIDs)
382       Вызывает FeatureVerts.Add((*MeshVertices)[ID])
386   Объявляет — TArray<FVector2d> ScreenCoordinates;
387   Вызывает GetProjectedScreenCoordinates(FeatureVerts, InViewInfo, ScreenCoordinates, InViewRect)
389   Объявляет — FTrackingContour TrackingContour;
390   Записывает в TrackingContour.DensePoints значение ScreenCoordinates
391   Записывает в TrackingContour.StartPointName значение Curve.StartPointName
392   Записывает в TrackingContour.EndPointName значение Curve.EndPointName
393   Вызывает Contours.TrackingContours.Add(Curve.Name, TrackingContour)
396 Перебор — for (const TPair<FString, int32>& Landmark : MarkerDefs->Landmarks)
398   Объявляет — TArray<FVector2d> ScreenCoordinates;
399   Если (FString* CurveMeshForMarker = MarkerDefs->CurveMeshesForMarkers.Find(Landmark.Key))
401     Если (const TArray<FVector>* MeshVertices = InTemplateMeshVertices.Find(GetMeshPartFromConfigName(*CurveMeshForMarker)))
403       Объявляет — FVector Vert = (*MeshVertices)[Landmark.Value];
404       Вызывает GetProjectedScreenCoordinates({ Vert }, InViewInfo, ScreenCoordinates, InViewRect)
408   Объявляет — FTrackingContour TrackingContour;
409   Записывает в TrackingContour.DensePoints значение ScreenCoordinates
410   Вызывает Contours.TrackingContours.Add(Landmark.Key, TrackingContour)
413 Возвращает Contours
```

<a id="sym-480539"></a>

## FLandmarkConfigIdentityHelper::GetDefaultContourDataFromConfig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/LandmarkConfigIdentityHelper.cpp, строка 416 · function

```
FFrameTrackingContourData FLandmarkConfigIdentityHelper::GetDefaultContourDataFromConfig(const FVector2D & InTexResolution,const ECurvePresetType & InSelectedPreset) const
```

AST · строки 416–458

```
418 Объявляет — FFrameTrackingContourData Contours;
419 Объявляет — FVector2D ConfigProjectedTex = FVector2D(2048, 2048);
422 Объявляет — FVector2D ScreenOffset = (FVector2D(1, 1) - InTexResolution / ConfigProjectedTex) * InTexResolution;
423 Объявляет — TArray<FMarkerCurveDef> CurvesForPose = GetCurvesForPreset(InSelectedPreset);
425 Перебор — for (const FMarkerCurveDef& Curve : CurvesForPose)
427   Объявляет — FTrackingContour TrackingContour;
428   Объявляет — TArray<FVector2D> OffsetPoints;
430   Перебор — for (const FVector2D& Point : Curve.DefaultScreenPoints)
432     Вызывает OffsetPoints.Add(Point * ConfigProjectedTex - ScreenOffset)
435   Записывает в TrackingContour.DensePoints значение OffsetPoints
436   Записывает в TrackingContour.StartPointName значение Curve.StartPointName
437   Записывает в TrackingContour.EndPointName значение Curve.EndPointName
438   Вызывает Contours.TrackingContours.Add(Curve.Name, TrackingContour)
441   Если (!Curve.StartPointName.IsEmpty() && MarkerDefs->DefaultScreenPoints.Contains(Curve.StartPointName))
443     Объявляет — FTrackingContour TrackingContourKeyPoint;
444     Объявляет — FVector2D KeyPoint = MarkerDefs->DefaultScreenPoints[Curve.StartPointName];
445     Вызывает TrackingContourKeyPoint.DensePoints.Add(KeyPoint * ConfigProjectedTex - ScreenOffset)
446     Вызывает Contours.TrackingContours.Add(Curve.StartPointName, TrackingContourKeyPoint)
448   Если (!Curve.EndPointName.IsEmpty() && MarkerDefs->DefaultScreenPoints.Contains(Curve.EndPointName))
450     Объявляет — FTrackingContour TrackingContourKeyPoint;
451     Объявляет — FVector2D KeyPoint = MarkerDefs->DefaultScreenPoints[Curve.EndPointName];
452     Вызывает TrackingContourKeyPoint.DensePoints.Add(KeyPoint * ConfigProjectedTex - ScreenOffset)
453     Вызывает Contours.TrackingContours.Add(Curve.EndPointName, TrackingContourKeyPoint)
457 Возвращает Contours
```

<a id="sym-480540"></a>

## UMetaHumanIdentityThumbnailInfo::UMetaHumanIdentityThumbnailInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 55 · function

```
UMetaHumanIdentityThumbnailInfo::UMetaHumanIdentityThumbnailInfo()
```

Выполняет присваивание OverridePromotedFrame из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в OverridePromotedFrame значение 0
```

<a id="sym-480541"></a>

## UMetaHumanIdentity::UMetaHumanIdentity

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 63 · function

```
UMetaHumanIdentity::UMetaHumanIdentity()
```

AST · строки 63–68

```
65 Записывает в ViewportSettings значение CreateDefaultSubobject<UMetaHumanIdentityViewportSettings>(TEXT("MetaHuman Identity Viewport Settings"))
67 Записывает в bMetaHumanAuthoringObjectsPresent значение FMetaHumanAuthoringObjects::ArePresent()
```

<a id="sym-480542"></a>

## UMetaHumanIdentity::PostInitProperties

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 70 · function

```
void UMetaHumanIdentity::PostInitProperties()
```

AST · строки 70–75

```
72 Вызывает Super::PostInitProperties()
74 Записывает в TrackPipeline значение MakeUnique<UE::MetaHuman::Pipeline::FPipeline>()
```

<a id="sym-480543"></a>

## UMetaHumanIdentity::PostLoad

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 77 · function

```
void UMetaHumanIdentity::PostLoad()
```

AST · строки 77–93

```
79 Вызывает Super::PostLoad()
81 Если (UMetaHumanIdentityFace* Face = FindPartOfClass<UMetaHumanIdentityFace>())
83   Если (!Face->IsConformalRigValid())
85     Вызывает Parts.Remove(Face)
89 Если (UMetaHumanIdentityBody* Body = FindPartOfClass<UMetaHumanIdentityBody>())
91   Вызывает Parts.Remove(Body)
```

<a id="sym-480544"></a>

## UMetaHumanIdentity::GetOrCreatePartOfClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 95 · function

```
UMetaHumanIdentityPart * UMetaHumanIdentity::GetOrCreatePartOfClass(TSubclassOf<UMetaHumanIdentityPart> InPartClass)
```

AST · строки 95–114

```
97 Если (UMetaHumanIdentityPart* Part = FindPartOfClass(InPartClass))
99   Возвращает Part
101 Иначе
103   Если (UMetaHumanIdentityPart* NewPart = NewObject<UMetaHumanIdentityPart>(this, InPartClass, NAME_None, RF_Transactional))
105     Вызывает NewPart->Initialize()
107     Вызывает Parts.Add(NewPart)
109     Возвращает NewPart
113 Возвращает nullptr
```

<a id="sym-480545"></a>

## UMetaHumanIdentity::FindPartOfClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 116 · function

```
UMetaHumanIdentityPart * UMetaHumanIdentity::FindPartOfClass(TSubclassOf<UMetaHumanIdentityPart> InPartClass) const
```

AST · строки 116–129

```
118 Объявляет — const TObjectPtr<UMetaHumanIdentityPart>* FoundPart = Parts.FindByPredicate([InPartClass](UMetaHumanIdentityPart* Part) { return Part && Part->IsA(InPartClass); });
123 Если (FoundPart != nullptr)
125   Возвращает *FoundPart
128 Возвращает nullptr
```

<a id="sym-480546"></a>

## UMetaHumanIdentity::FindPartOfClass::__anonad810a8d0102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 119 · function

```
UMetaHumanIdentity::FindPartOfClass::__anonad810a8d0102(UMetaHumanIdentityPart* Part)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [InPartClass]
120 Возвращает Part && Part->IsA(InPartClass)
```

<a id="sym-480547"></a>

## UMetaHumanIdentity::CanAddPartOfClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 131 · function

```
bool UMetaHumanIdentity::CanAddPartOfClass(TSubclassOf<UMetaHumanIdentityPart> InPartClass) const
```

AST · строки 131–135

```
134 Возвращает FindPartOfClass(InPartClass) == nullptr
```

<a id="sym-480548"></a>

## UMetaHumanIdentity::CanAddPoseOfClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 137 · function

```
bool UMetaHumanIdentity::CanAddPoseOfClass(TSubclassOf<UMetaHumanIdentityPose> InPoseClass,EIdentityPoseType InPoseType) const
```

AST · строки 137–152

```
139 Если (UMetaHumanIdentityFace* FacePart = FindPartOfClass<UMetaHumanIdentityFace>())
141   Если (InPoseType == EIdentityPoseType::Custom)
144     Возвращает true
148   Возвращает FacePart->FindPoseByType(InPoseType) == nullptr
151 Возвращает false
```

<a id="sym-480549"></a>

## UMetaHumanIdentity::GetPrimaryAssetId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 154 · function

```
FPrimaryAssetId UMetaHumanIdentity::GetPrimaryAssetId() const
```

AST · строки 154–167

```
158 Если (FCoreUObjectDelegates::GetPrimaryAssetIdForObject.IsBound() && (IsAsset() || (HasAnyFlags(RF_ClassDefaultObject) && !GetClass()->HasAnyClassFlags(CLASS_Native))) )
163   Возвращает FCoreUObjectDelegates::GetPrimaryAssetIdForObject.Execute(this)
166 Возвращает FPrimaryAssetId(GetClass()->GetFName(), GetFName())
```

<a id="sym-480550"></a>

## UMetaHumanIdentity::ImportDNA

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 171 · function

```
EIdentityErrorCode UMetaHumanIdentity::ImportDNA(TSharedPtr<IDNAReader> InDNAReader,const TArray<uint8> & InBrowsBuffer)
```

AST · строки 171–200

```
173 Если (UMetaHumanIdentityFace* Face = FindPartOfClass<UMetaHumanIdentityFace>())
175   Объявляет — FString CompatibilityMsg;
176   Если (!Face->CheckDNACompatible(InDNAReader.Get(), CompatibilityMsg))
178     Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Provided DNA is incompatible with the Face archetype:\n%ls", *CompatibilityMsg)
180     Возвращает EIdentityErrorCode::InCompatibleDNA
183   Объявляет — const EIdentityErrorCode AppliedDNA = Face->ApplyDNAToRig(InDNAReader);
184   Если (AppliedDNA != EIdentityErrorCode::None && !IsIdentityErrorCodeWarningOnly(AppliedDNA))
186     Возвращает AppliedDNA
189   Вызывает Face->SetBrowsBuffer(InBrowsBuffer)
191   Если (InDNAReader->GetMLControlCount() > 0)
193     Возвращает EIdentityErrorCode::MLRig
196   Возвращает EIdentityErrorCode::None
199 Возвращает EIdentityErrorCode::NoPart
```

<a id="sym-480551"></a>

## UMetaHumanIdentity::ImportDNAFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 202 · function

```
EIdentityErrorCode UMetaHumanIdentity::ImportDNAFile(const FString & InDNAFilePath,EDNADataLayer InDnaDataLayer,const FString & InBrowsFilePath)
```

AST · строки 202–216

```
204 Если (TSharedPtr<IDNAReader> DNAReader = ReadDNAFromFile(*InDNAFilePath, InDnaDataLayer))
206   Объявляет — TArray<uint8> BrowsFileContents;
208   Если (FFileHelper::LoadFileToArray(BrowsFileContents, *InBrowsFilePath))
210     Вызывает UE_LOGF(LogMetaHumanIdentity, Display, "Applying DNA from files '%ls' '%ls'", *InDNAFilePath, *InBrowsFilePath)
211     Возвращает ImportDNA(DNAReader, BrowsFileContents)
215 Возвращает EIdentityErrorCode::NoDNA
```

<a id="sym-480552"></a>

## UMetaHumanIdentity::ExportDNADataToFiles

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 218 · function

```
bool UMetaHumanIdentity::ExportDNADataToFiles(const FString & InDnaPathWithName,const FString & InBrowsPathWithName)
```

AST · строки 218–225

```
220 Если (UMetaHumanIdentityFace* Face = FindPartOfClass<UMetaHumanIdentityFace>())
222   Возвращает Face->ExportDNADataToFiles(InDnaPathWithName, InBrowsPathWithName)
224 Возвращает false
```

<a id="sym-480553"></a>

## UMetaHumanIdentity::SendTelemetryForIdentityAutorigRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 227 · function

```
void UMetaHumanIdentity::SendTelemetryForIdentityAutorigRequest(bool bIsFootageData)
```

AST · строки 227–249

```
239 Объявляет — TArray< FAnalyticsEventAttribute > EventAttributes;
242 Объявляет — FString FootageOrMesh = bIsFootageData ? "footage" : "mesh";
243 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("CaptureDataType"), FootageOrMesh))
246 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("IdentityID"), GetHashedIdentityAssetID()))
248 Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Editor.MetaHumanPlugin.AutoRig"), EventAttributes)
```

<a id="sym-480554"></a>

## UMetaHumanIdentity::GetHashedIdentityAssetID

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 251 · function

```
FString UMetaHumanIdentity::GetHashedIdentityAssetID()
```

AST · строки 251–265

```
259 Объявляет — FPrimaryAssetId IdentityAssetID = GetPrimaryAssetId();
260 Объявляет — FString IdentityAssetIDStr = IdentityAssetID.PrimaryAssetType.GetName().ToString() / IdentityAssetID.PrimaryAssetName.ToString();
261 Объявляет — FSHA1 IdentityIDSha1;
262 Вызывает IdentityIDSha1.UpdateWithString(*IdentityAssetIDStr, IdentityAssetIDStr.Len())
263 Объявляет — FSHAHash IdentityIDHash = IdentityIDSha1.Finalize();
264 Возвращает IdentityIDHash.ToString()
```

<a id="sym-480555"></a>

## UMetaHumanIdentity::GetPoseCaptureData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 269 · function

```
UCaptureData * UMetaHumanIdentity::GetPoseCaptureData(EIdentityPoseType InPoseType) const
```

AST · строки 269–283

```
271 Если (UMetaHumanIdentityFace* Face = FindPartOfClass<UMetaHumanIdentityFace>())
273   Перебор — for (UMetaHumanIdentityPose* Pose : Face->GetPoses())
275     Если (Pose->PoseType == InPoseType)
277       Объявляет — UCaptureData* CaptureData = Pose->GetCaptureData();
278       Возвращает CaptureData
282 Возвращает nullptr
```

<a id="sym-480556"></a>

## UMetaHumanIdentity::StartFrameTrackingPipeline

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 285 · function

```
void UMetaHumanIdentity::StartFrameTrackingPipeline(const TArray<FColor> & InImageData,int32 InWidth,int32 InHeight,const FString & InDepthFramePath,UMetaHumanIdentityPose * InPose,UMetaHumanIdentityPromotedFrame * InPromotedFrame,bool bInShowProgress)
```

AST · строки 285–329

```
288 Объявляет — UMetaHumanIdentityFace* Face = FindPartOfClass<UMetaHumanIdentityFace>();
289 Вызывает verify(Face)
291 Объявляет — UMetaHumanFaceContourTrackerAsset* FaceContourTracker = InPromotedFrame->ContourTracker;
294 Объявляет — const bool bSkipDiagnostics = Face->bSkipDiagnostics || !IModularFeatures::Get().IsModularFeatureAvailable(IFaceTrackerNodeImplFactory::GetModularFeatureName());
297 Объявляет — TArray<FCameraCalibration> Calibrations = Face->GetCalibrationsForPoseAndFrame(InPose, InPromotedFrame);
300 Объявляет — FString FullCameraName = FString{};
301 Если (UMetaHumanIdentityFootageFrame* FootageFrame = Cast<UMetaHumanIdentityFootageFrame>(InPromotedFrame))
303   Записывает в FullCameraName значение Face->GetFullCameraName(InPose, InPromotedFrame, InPose->Camera)
306 Если (bBlockingProcessing)
308   Объявляет — bool bTrackersLoaded = FaceContourTracker->LoadTrackersSynchronous();
310   Если (!bTrackersLoaded)
312     Вызывает UE_LOGF(LogMetaHumanIdentity, Warning, "Failed to load trackers")
315   Вызывает StartPipeline(InImageData, InWidth, InHeight, InDepthFramePath, Calibrations, FullCameraName, InPromotedFrame, bInShowProgress, bSkipDiagnostics)
317 Иначе
319   Вызывает FaceContourTracker->LoadTrackers(true, [this, InImageData, InWidth, InHeight, InDepthFramePath, Calibrations, FullCameraName, InPromotedFrame, bInShowProgress, bSkipDiagnostics](bool bTrackersLoaded) { if (!bTrackersLoaded) { UE_LOGF(LogMetaHumanIdentity, Warning, "Failed to load trackers"); } StartPipeline(InImageData, InWidth, InHeight, InDepthFramePath, Calibrations, FullCameraName, InPromotedFrame, bInShowProgress, bSkipDiagnostics); })
```

<a id="sym-480557"></a>

## UMetaHumanIdentity::StartFrameTrackingPipeline::__anonad810a8d0202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 320 · function

```
UMetaHumanIdentity::StartFrameTrackingPipeline::__anonad810a8d0202(bool bTrackersLoaded)
```

Лямбда AST · строки 320–327

```
319 Захват лямбды — [this, InImageData, InWidth, InHeight, InDepthFramePath, Calibrations, FullCameraName, InPromotedFrame, bInShowProgress, bSkipDiagnostics]
321 Если (!bTrackersLoaded)
323   Вызывает UE_LOGF(LogMetaHumanIdentity, Warning, "Failed to load trackers")
326 Вызывает StartPipeline(InImageData, InWidth, InHeight, InDepthFramePath, Calibrations, FullCameraName, InPromotedFrame, bInShowProgress, bSkipDiagnostics)
```

<a id="sym-480558"></a>

## UMetaHumanIdentity::StartPipeline

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 331 · function

```
void UMetaHumanIdentity::StartPipeline(const TArray<FColor> & InImageData,int32 InWidth,int32 InHeight,const FString & InDepthFramePath,const TArray<FCameraCalibration> & InCalibrations,const FString & InCamera,UMetaHumanIdentityPromotedFrame * InPromotedFrame,bool bInShowProgress,bool bInSkipDiagnostics)
```

AST с фрагментами · строки 331–475

```
335 Объявляет — const TSharedPtr<UE::MetaHuman::Pipeline::FFColorToUEImageNode> UEImage = TrackPipeline->MakeNode<UE::MetaHuman::Pipeline::FFColorToUEImageNode>("RenderTarget");
336 Объявляет — const TSharedPtr<UE::MetaHuman::Pipeline::FHyprsenseNode> GenericTracker = TrackPipeline->MakeNode<UE::MetaHuman::Pipeline::FHyprsenseNode>("GenericTracker");
338 Записывает в UEImage->Samples значение InImageData
339 Записывает в UEImage->Width значение InWidth
340 Записывает в UEImage->Height значение InHeight
342 Объявляет — UMetaHumanFaceContourTrackerAsset* FaceContourTracker = InPromotedFrame->ContourTracker;
348 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
349 Операция — #define EFFECTIVE_TRACKER(TRACKER) TSharedPtr<UE::NNE::IModelInstanceRunSync> TRACKER = FaceContourTracker->TRACKER.IsValid() ? FaceContourTracker->TRACKER : FaceContourTracker->TRACKER##Model;
350 Вызывает EFFECTIVE_TRACKER(FullFaceTracker)
351 Вызывает EFFECTIVE_TRACKER(FaceDetector)
352 Вызывает EFFECTIVE_TRACKER(BrowsDenseTracker)
353 Вызывает EFFECTIVE_TRACKER(EyesDenseTracker)
354 Вызывает EFFECTIVE_TRACKER(MouthDenseTracker)
355 Вызывает EFFECTIVE_TRACKER(LipzipDenseTracker)
356 Вызывает EFFECTIVE_TRACKER(NasioLabialsDenseTracker)
357 Вызывает EFFECTIVE_TRACKER(ChinDenseTracker)
358 Вызывает EFFECTIVE_TRACKER(TeethDenseTracker)
359 Вызывает EFFECTIVE_TRACKER(TeethConfidenceTracker)
360 Операция — #undef EFFECTIVE_TRACKER
361 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bool bSetTrackersSuccessfully = GenericTracker->SetTrackers(FullFaceTracker, FaceDetector, BrowsDenseTracker, EyesDenseTracker, MouthDenseTracker, LipzipDenseTracker, NasioLabialsDenseTracker, ChinDenseTracker, TeethDenseTracker, TeethConfidenceTracker);
374 Если (!bSetTrackersSuccessfully)
378   Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "%ls", *GenericTracker->GetErrorMessage())
381 Объявляет — const FString TrackingResultsPinName = GenericTracker->Name + ".Contours Out";
382 Объявляет — FString DepthMapDiagnosticsResultsPinName;
384 Вызывает TrackPipeline->MakeConnection(UEImage, GenericTracker)
388 Если (!bInSkipDiagnostics && !InDepthFramePath.IsEmpty())
390   Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FDepthLoadNode> Depth = TrackPipeline->MakeNode<UE::MetaHuman::Pipeline::FDepthLoadNode>("LoadDepth");
391   Записывает в Depth->FramePathResolver значение MakeUnique<UE::MetaHuman::FFramePathResolverSingleFile>(InDepthFramePath)
393   Объявляет — TSharedPtr<UE::MetaHuman::Pipeline::FDepthMapDiagnosticsNode> DepthMapDiagnostics = TrackPipeline->MakeNode<UE::MetaHuman::Pipeline::FDepthMapDiagnosticsNode>("DepthMapDiagnostics");
394   Записывает в DepthMapDiagnostics->Calibrations значение InCalibrations
395   Записывает в DepthMapDiagnostics->Camera значение InCamera
396   Записывает в DepthMapDiagnosticsResultsPinName значение DepthMapDiagnostics->Name + ".DepthMap Diagnostics Out"
397   Вызывает TrackPipeline->MakeConnection(GenericTracker, DepthMapDiagnostics)
398   Вызывает TrackPipeline->MakeConnection(Depth, DepthMapDiagnostics)
401 Объявляет — UE::MetaHuman::Pipeline::FFrameComplete OnFrameComplete;
402 Объявляет — UE::MetaHuman::Pipeline::FProcessComplete OnProcessComplete;
404 Объявляет — TSharedPtr<bool> bDepthDiagnosticsPopulated = MakeShared<bool>(false);
406 Вызывает OnFrameComplete.AddLambda([this, InPromotedFrame, TrackingResultsPinName, bInSkipDiagnostics, InDepthFramePath, DepthMapDiagnosticsResultsPinName, bDepthDiagnosticsPopulated](const TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData) { const FFrameTrackingContourData& TrackedData = InPipelineData->GetData<FFrameTrackingContourData>(TrackingResultsPinName); InPromotedFrame->UpdateContourDataFromFrameTrackingContours(TrackedData, true); if (!bInSkipDiagnostics && !InDepthFramePath.IsEmpty()) { if (InPipelineData->HasData<TMap<FString, FDepthMapDiagnosticsResult>>(DepthMapDiagnosticsResultsPinName)) { TMap<FString, FDepthMapDiagnosticsResult> CurDepthMapDiagnosticsResult(InPipelineData->MoveData<TMap<FString, FDepthMapDiagnosticsResult>>(DepthMapDiagnosticsResultsPinName)); check(CurDepthMapDiagnosticsResult.Num() == 1); // currently only supporting a single depthmap so should only be one result per frame InPromotedFrame->DepthMapDiagnostics = CurDepthMapDiagnosticsResult.begin()->Value; *bDepthDiagnosticsPopulated = true; } else { UE_LOGF(LogMetaHumanIdentity, Warning, "Depth diagnostics data missing — depth calibration may be absent from capture data"); } } })
427 Вызывает OnProcessComplete.AddLambda([this, bInSkipDiagnostics, InDepthFramePath, InPromotedFrame, bDepthDiagnosticsPopulated](TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData) { if (InPipelineData->GetExitStatus() != UE::MetaHuman::Pipeline::EPipelineExitStatus::Ok) { const FString& ErrorNodeMessage = InPipelineData->GetErrorNodeMessage(); UE_LOGF(LogMetaHumanIdentity, Warning, "Tracking process failed: %ls", *ErrorNodeMessage); FText DialogMessage = ErrorNodeMessage.IsEmpty() ? LOCTEXT("PromotedFrameProcessingFailed", "The promoted frame processing failed.") : FText::Format(LOCTEXT("PromotedFrameProcessingFailedDetailed", "The promoted frame processing failed.\n\n{0}"), FText::FromString(ErrorNodeMessage)); FMessageDialog::Open(EAppMsgType::Ok, DialogMessage, LOCTEXT("PromotedFrameProcessingFailedTitle", "Promoted frame processing failed")); } else if (!bInSkipDiagnostics && !InDepthFramePath.IsEmpty()) { if (*bDepthDiagnosticsPopulated) { UMetaHumanIdentityFace* Face = FindPartOfClass<UMetaHumanIdentityFace>(); FText DiagnosticsWarningMessage; if (Face && InPromotedFrame->DiagnosticsIndicatesProcessingIssue(Face->MinimumDepthMapFaceCoverage, Face->MinimumDepthMapFaceWidth, DiagnosticsWarningMessage)) { FMessageDialog::Open(EAppMsgType::Ok, DiagnosticsWarningMessage, LOCTEXT("IdentityContourTrackingDiagnosticsWarningTitle", "Frame Contour Tracking Diagnostics Warning")); UE_LOGF(LogMetaHumanIdentity, Warning, "The frame contour tracking diagnostics check found a potential issue with the data: %ls", *DiagnosticsWarningMessage.ToString()); } } else { UE_LOGF(LogMetaHumanIdentity, Warning, "Depth diagnostics did not produce results. The camera calibration may be missing a depth calibration entry."); FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("DepthCalibrationMissing", "Depth footage is present but depth diagnostics could not be performed.\n\nThe camera calibration asset may be missing the depth calibration entry. Depth-related quality checks have been skipped."), LOCTEXT("DepthCalibrationMissingTitle", "Depth Diagnostics Unavailable")); } } TrackPipeline->Reset(); })
463 Объявляет — UE::MetaHuman::Pipeline::FPipelineRunParameters PipelineRunParameters;
464 Вызывает PipelineRunParameters.SetStartFrame(0)
465 Вызывает PipelineRunParameters.SetEndFrame(1)
466 Вызывает PipelineRunParameters.SetOnFrameComplete(OnFrameComplete)
467 Вызывает PipelineRunParameters.SetOnProcessComplete(OnProcessComplete)
468 Вызывает PipelineRunParameters.SetGpuToUse(UE::MetaHuman::Pipeline::FPipeline::PickPhysicalDevice())
469 Если (bBlockingProcessing)
471   Вызывает PipelineRunParameters.SetMode(UE::MetaHuman::Pipeline::EPipelineMode::PushSyncNodes)
474 Вызывает TrackPipeline->Run(PipelineRunParameters)
```

<a id="sym-480559"></a>

## UMetaHumanIdentity::StartPipeline::__anonad810a8d0302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 407 · function

```
UMetaHumanIdentity::StartPipeline::__anonad810a8d0302(const TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

Лямбда AST · строки 407–425

```
406 Захват лямбды — [this, InPromotedFrame, TrackingResultsPinName, bInSkipDiagnostics, InDepthFramePath, DepthMapDiagnosticsResultsPinName, bDepthDiagnosticsPopulated]
408 Объявляет — const FFrameTrackingContourData& TrackedData = InPipelineData->GetData<FFrameTrackingContourData>(TrackingResultsPinName);
409 Вызывает InPromotedFrame->UpdateContourDataFromFrameTrackingContours(TrackedData, true)
411 Если (!bInSkipDiagnostics && !InDepthFramePath.IsEmpty())
413   Если (InPipelineData->HasData<TMap<FString, FDepthMapDiagnosticsResult>>(DepthMapDiagnosticsResultsPinName))
415     Объявляет — TMap<FString, FDepthMapDiagnosticsResult> CurDepthMapDiagnosticsResult(InPipelineData->MoveData<TMap<FString, FDepthMapDiagnosticsResult>>(DepthMapDiagnosticsResultsPinName));
416     Вызывает check(CurDepthMapDiagnosticsResult.Num() == 1)
417     Записывает в InPromotedFrame->DepthMapDiagnostics значение CurDepthMapDiagnosticsResult.begin()->Value
418     Записывает в *bDepthDiagnosticsPopulated значение true
420   Иначе
422     Вызывает UE_LOGF(LogMetaHumanIdentity, Warning, "Depth diagnostics data missing — depth calibration may be absent from capture data")
```

<a id="sym-480560"></a>

## UMetaHumanIdentity::StartPipeline::__anonad810a8d0402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 428 · function

```
UMetaHumanIdentity::StartPipeline::__anonad810a8d0402(TSharedPtr<UE::MetaHuman::Pipeline::FPipelineData> InPipelineData)
```

Лямбда AST · строки 428–461

```
427 Захват лямбды — [this, bInSkipDiagnostics, InDepthFramePath, InPromotedFrame, bDepthDiagnosticsPopulated]
430 Если (InPipelineData->GetExitStatus() != UE::MetaHuman::Pipeline::EPipelineExitStatus::Ok)
432   Объявляет — const FString& ErrorNodeMessage = InPipelineData->GetErrorNodeMessage();
433   Вызывает UE_LOGF(LogMetaHumanIdentity, Warning, "Tracking process failed: %ls", *ErrorNodeMessage)
434   Объявляет — FText DialogMessage = ErrorNodeMessage.IsEmpty() ? LOCTEXT("PromotedFrameProcessingFailed", "The promoted frame processing failed.") : FText::Format(LOCTEXT("PromotedFrameProcessingFailedDetailed", "The promoted frame processing failed.\n\n{0}"), FText::FromString(ErrorNodeMessage));
437   Вызывает FMessageDialog::Open(EAppMsgType::Ok, DialogMessage, LOCTEXT("PromotedFrameProcessingFailedTitle", "Promoted frame processing failed"))
439 Иначе
439   Если (!bInSkipDiagnostics && !InDepthFramePath.IsEmpty())
441     Если (*bDepthDiagnosticsPopulated)
443       Объявляет — UMetaHumanIdentityFace* Face = FindPartOfClass<UMetaHumanIdentityFace>();
444       Объявляет — FText DiagnosticsWarningMessage;
445       Если (Face && InPromotedFrame->DiagnosticsIndicatesProcessingIssue(Face->MinimumDepthMapFaceCoverage, Face->MinimumDepthMapFaceWidth, DiagnosticsWarningMessage))
447         Вызывает FMessageDialog::Open(EAppMsgType::Ok, DiagnosticsWarningMessage, LOCTEXT("IdentityContourTrackingDiagnosticsWarningTitle", "Frame Contour Tracking Diagnostics Warning"))
448         Вызывает UE_LOGF(LogMetaHumanIdentity, Warning, "The frame contour tracking diagnostics check found a potential issue with the data: %ls", *DiagnosticsWarningMessage.ToString())
451     Иначе
453       Вызывает UE_LOGF(LogMetaHumanIdentity, Warning, "Depth diagnostics did not produce results. The camera calibration may be missing a depth calibration entry.")
454       Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("DepthCalibrationMissing", "Depth footage is present but depth diagnostics could not be performed.\n\nThe camera calibration asset may be missing the depth calibration entry. Depth-related quality checks have been skipped."), LOCTEXT("DepthCalibrationMissingTitle", "Depth Diagnostics Unavailable"))
460 Вызывает TrackPipeline->Reset()
```

<a id="sym-480561"></a>

## UMetaHumanIdentity::SetBlockingProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 477 · function

```
void UMetaHumanIdentity::SetBlockingProcessing(bool bInBlockingProcessing)
```

Выполняет присваивание bBlockingProcessing из bInBlockingProcessing. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 477–480

```
479 Записывает в bBlockingProcessing значение bInBlockingProcessing
```

<a id="sym-480562"></a>

## UMetaHumanIdentity::IsFrameTrackingPipelineProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 482 · function

```
bool UMetaHumanIdentity::IsFrameTrackingPipelineProcessing() const
```

Возвращает результат TrackPipeline->IsRunning без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает TrackPipeline->IsRunning()
```

<a id="sym-480563"></a>

## UMetaHumanIdentity::LogInToAutoRigService

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 487 · function

```
void UMetaHumanIdentity::LogInToAutoRigService()
```

AST · строки 487–489

```
488 Пустое тело функции.
```

<a id="sym-480564"></a>

## UMetaHumanIdentity::IsLoggedInToService

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 491 · function

```
bool UMetaHumanIdentity::IsLoggedInToService()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 491–494

```
493 Возвращает true
```

<a id="sym-480565"></a>

## UMetaHumanIdentity::IsAutoRiggingInProgress

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 496 · function

```
bool UMetaHumanIdentity::IsAutoRiggingInProgress()
```

AST · строки 496–499

```
498 Возвращает bIsAutorigging
```

<a id="sym-480566"></a>

## UMetaHumanIdentity::CreateDNAForIdentity

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 501 · function

```
void UMetaHumanIdentity::CreateDNAForIdentity(bool bInLogOnly)
```

AST · строки 501–589

```
503 Ветка препроцессора — #if WITH_EDITOR
504   Объявляет — UE::MetaHuman::FTargetSolveParameters Params;
506   Если (IdentityIsReadyForAutoRig(Params.ConformedFaceVertices, Params.ConformedLeftEyeVertices, Params.ConformedRightEyeVertices, bInLogOnly))
511     Записывает в bIsAutorigging значение true
515     Если (GEngine->AreEditorAnalyticsEnabled() && FEngineAnalytics::IsAvailable())
517       Объявляет — UMetaHumanIdentityFace* Face = FindPartOfClass<UMetaHumanIdentityFace>();
518       Объявляет — UCaptureData* CaptureData = Face->FindPoseByType(EIdentityPoseType::Neutral)->GetCaptureData();
519       Объявляет — bool bIsFootageData = CaptureData->IsA<UFootageCaptureData>();
520       Вызывает SendTelemetryForIdentityAutorigRequest(bIsFootageData)
523     Записывает в Params.ModelIdentifier значение GetName()
524     Записывает в Params.ExportLayers значение UE::MetaHuman::EExportLayers::Rbf
525     Записывает в Params.HighFrequency значение -1
531     Объявляет — TSharedRef<UE::MetaHuman::FAutoRigServiceRequest> Request = UE::MetaHuman::FAutoRigServiceRequest::CreateRequest(Params);
534     Вызывает Request->OnMetaHumanServiceRequestBeginDelegate.BindLambda([this]() { // Notify the user the Mesh To MetaHuman task has started FNotificationInfo Info(LOCTEXT("AutoRigProgressText", "Waiting for MetaHuman backend...")); Info.bFireAndForget = false; AutoRigProgressNotification = FSlateNotificationManager::Get().AddNotification(Info); if (AutoRigProgressNotification.IsValid()) { AutoRigProgressNotification.Pin()->SetCompletionState(SNotificationItem::CS_Pending); } })
547     Вызывает Request->OnMetaHumanServiceRequestFailedDelegate.BindLambda([this, bInLogOnly](EMetaHumanServiceRequestResult InRequestResult) { HandleAutoRigServiceError(InRequestResult, bInLogOnly); bIsAutorigging = false; AutoRigProgressEnd(false); OnAutoRigServiceFinishedDynamicDelegate.Broadcast(false); OnAutoRigServiceFinishedDelegate.Broadcast(false); })
557     Вызывает Request->AutorigRequestCompleteDelegate.BindLambda([this, bInLogOnly](const UE::MetaHuman::FAutorigResponse& InResponse) { if (!InResponse.IsValid()) { return; } UE_LOGF(LogMetaHumanIdentity, Display, "Autorigging service executed"); // The DNA cannot be applied after we get the result from the AR service on non-editor builds because // it depends on USkelMeshDNAUtils which are only available in the editor bool bServiceSuccess = false; if (InResponse.Dna != nullptr) { UMetaHumanIdentityFace* Face = FindPartOfClass<UMetaHumanIdentityFace>(); const EIdentityErrorCode AppliedDNA = Face->ApplyCombinedDNAToRig(InResponse.Dna); UMetaHumanIdentity::HandleError(AppliedDNA); bServiceSuccess = AppliedDNA == EIdentityErrorCode::None; } AutoRigSolveFinished(bServiceSuccess, bInLogOnly); bIsAutorigging = false; AutoRigProgressEnd(true); OnAutoRigServiceFinishedDynamicDelegate.Broadcast(bServiceSuccess); OnAutoRigServiceFinishedDelegate.Broadcast(bServiceSuccess); })
586     Вызывает Request->RequestSolveAsync()
```

<a id="sym-480567"></a>

## UMetaHumanIdentity::CreateDNAForIdentity::__anonad810a8d0502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 535 · function

```
UMetaHumanIdentity::CreateDNAForIdentity::__anonad810a8d0502()
```

Лямбда AST · строки 535–545

```
534 Захват лямбды — [this]
537 Объявляет — FNotificationInfo Info(LOCTEXT("AutoRigProgressText", "Waiting for MetaHuman backend..."));
538 Записывает в Info.bFireAndForget значение false
540 Записывает в AutoRigProgressNotification значение FSlateNotificationManager::Get().AddNotification(Info)
541 Если (AutoRigProgressNotification.IsValid())
543   Вызывает AutoRigProgressNotification.Pin()->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-480568"></a>

## UMetaHumanIdentity::CreateDNAForIdentity::__anonad810a8d0602

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 548 · function

```
UMetaHumanIdentity::CreateDNAForIdentity::__anonad810a8d0602(EMetaHumanServiceRequestResult InRequestResult)
```

Лямбда AST · строки 548–555

```
547 Захват лямбды — [this, bInLogOnly]
549 Вызывает HandleAutoRigServiceError(InRequestResult, bInLogOnly)
551 Записывает в bIsAutorigging значение false
552 Вызывает AutoRigProgressEnd(false)
553 Вызывает OnAutoRigServiceFinishedDynamicDelegate.Broadcast(false)
554 Вызывает OnAutoRigServiceFinishedDelegate.Broadcast(false)
```

<a id="sym-480569"></a>

## UMetaHumanIdentity::CreateDNAForIdentity::__anonad810a8d0702

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 558 · function

```
UMetaHumanIdentity::CreateDNAForIdentity::__anonad810a8d0702(const UE::MetaHuman::FAutorigResponse& InResponse)
```

Лямбда AST · строки 558–584

```
557 Захват лямбды — [this, bInLogOnly]
559 Если (!InResponse.IsValid())
561   Завершает вызов без значения
564 Вызывает UE_LOGF(LogMetaHumanIdentity, Display, "Autorigging service executed")
568 Объявляет — bool bServiceSuccess = false;
569 Если (InResponse.Dna != nullptr)
571   Объявляет — UMetaHumanIdentityFace* Face = FindPartOfClass<UMetaHumanIdentityFace>();
572   Объявляет — const EIdentityErrorCode AppliedDNA = Face->ApplyCombinedDNAToRig(InResponse.Dna);
573   Вызывает UMetaHumanIdentity::HandleError(AppliedDNA)
574   Записывает в bServiceSuccess значение AppliedDNA == EIdentityErrorCode::None
577 Вызывает AutoRigSolveFinished(bServiceSuccess, bInLogOnly)
579 Записывает в bIsAutorigging значение false
580 Вызывает AutoRigProgressEnd(true)
582 Вызывает OnAutoRigServiceFinishedDynamicDelegate.Broadcast(bServiceSuccess)
583 Вызывает OnAutoRigServiceFinishedDelegate.Broadcast(bServiceSuccess)
```

<a id="sym-480570"></a>

## UMetaHumanIdentity::AutoRigProgressEnd

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 591 · function

```
void UMetaHumanIdentity::AutoRigProgressEnd(bool bSuccess) const
```

AST · строки 591–608

```
593 Ветка препроцессора — #if WITH_EDITOR
594   Если (AutoRigProgressNotification.IsValid())
596     Если (bSuccess)
598       Вызывает AutoRigProgressNotification.Pin()->SetText(LOCTEXT("AutoRigProgressComplete", "Mesh to MetaHuman complete!"))
600     Иначе
602       Вызывает AutoRigProgressNotification.Pin()->SetText(LOCTEXT("AutoRigProgressFailed", "Mesh to MetaHuman failed!"))
604     Вызывает AutoRigProgressNotification.Pin()->SetCompletionState(SNotificationItem::CS_None)
605     Вызывает AutoRigProgressNotification.Pin()->ExpireAndFadeout()
```

<a id="sym-480571"></a>

## UMetaHumanIdentity::DiagnosticsIndicatesProcessingIssue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 610 · function

```
bool UMetaHumanIdentity::DiagnosticsIndicatesProcessingIssue(FText & OutDiagnosticsWarningMessage) const
```

AST · строки 610–624

```
612 Объявляет — bool bDiagnosticsIndicatesProcessingIssue = false;
613 Цикл — for (int32 Index = 0; Index < Parts.Num(); ++Index)
615   Объявляет — FText CurDiagnosticsWarningMessage;
616   Объявляет — bool bCurDiagnosticsIndicatesProcessingIssue = Parts[Index]->DiagnosticsIndicatesProcessingIssue(CurDiagnosticsWarningMessage);
617   Если (bCurDiagnosticsIndicatesProcessingIssue)
619     Записывает в bDiagnosticsIndicatesProcessingIssue значение true
620     Записывает в OutDiagnosticsWarningMessage значение FText::FromString(OutDiagnosticsWarningMessage.ToString() + TEXT("\n\n") + CurDiagnosticsWarningMessage.ToString())
623 Возвращает bDiagnosticsIndicatesProcessingIssue
```

<a id="sym-480572"></a>

## UMetaHumanIdentity::AutoRigSolveFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 626 · function

```
void UMetaHumanIdentity::AutoRigSolveFinished(bool bSuccess,bool bInLogOnly)
```

AST · строки 626–660

```
628 Объявляет — FText DiagnosticsWarningMessage;
629 Объявляет — bool bDiagnosticsWarning = false;
630 Если (bSuccess)
632   Записывает в bDiagnosticsWarning значение DiagnosticsIndicatesProcessingIssue(DiagnosticsWarningMessage)
633   Если (bDiagnosticsWarning)
635     Вызывает UE_LOGF(LogMetaHumanIdentity, Warning, "The Identity creation diagnostics check found a potential issue with the data: %ls", *DiagnosticsWarningMessage.ToString())
639 Если (bSuccess && !bInLogOnly)
641   Объявляет — FText AutoRigResponse = LOCTEXT("SkeletalMeshAvailableNotification", "Skeletal Mesh with an embedded MetaHuman DNA is now available in your Content Browser.");
643   Если (bDiagnosticsWarning)
645     Записывает в AutoRigResponse значение FText::FromString(AutoRigResponse.ToString() + TEXT("\n\n") + DiagnosticsWarningMessage.ToString())
648   Вызывает FMessageDialog::Open(EAppMsgType::Ok, AutoRigResponse, UMetaHumanIdentity::AutoRigServiceTitleSuccess)
650 Иначе
650   Если (!bSuccess)
652     Объявляет — FText ErrorText = LOCTEXT("ARSInvalidInputData", "Error while trying to process data obtained from MetaHuman service");
653     Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Autorigging service parse bytes error: '%ls'", *ErrorText.ToString())
655     Если (bInLogOnly)
657       Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorText, UMetaHumanIdentity::AutoRigServiceTitleError)
```

<a id="sym-480573"></a>

## UMetaHumanIdentity::IdentityIsReadyForAutoRig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 662 · function

```
bool UMetaHumanIdentity::IdentityIsReadyForAutoRig(TArray<FVector> & OutConformedFaceVertices,TArray<FVector> & OutConformedLeftEyeVertices,TArray<FVector> & OutConformedRightEyeVertices,bool bInLogOnly)
```

AST · строки 662–692

```
667 Объявляет — EAutoRigIdentityValidationError ErrorCode = EAutoRigIdentityValidationError::None;
669 Если (UMetaHumanIdentityFace* Face = FindPartOfClass<UMetaHumanIdentityFace>())
671   Если (Face->bIsConformed)
673     Вызывает Face->GetConformalVerticesForAutoRigging(OutConformedFaceVertices, OutConformedLeftEyeVertices, OutConformedRightEyeVertices)
675     Если (OutConformedFaceVertices.IsEmpty())
677       Записывает в ErrorCode значение EAutoRigIdentityValidationError::EmptyConformalMesh
680   Иначе
682     Записывает в ErrorCode значение EAutoRigIdentityValidationError::MeshNotConformed
685 Иначе
687   Записывает в ErrorCode значение EAutoRigIdentityValidationError::NoFacePart
690 Вызывает HandleIdentityForAutoRigValidation(ErrorCode, bInLogOnly)
691 Возвращает ErrorCode == EAutoRigIdentityValidationError::None
```

<a id="sym-480574"></a>

## UMetaHumanIdentity::HandleError

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 694 · function

```
bool UMetaHumanIdentity::HandleError(EIdentityErrorCode InErrorCode,bool bInLogOnly)
```

AST · строки 694–855

```
696 Объявляет — FText Message;
698 Выбор ветви — switch (InErrorCode)
700   Ветка EIdentityErrorCode::None
701     Выходит из ближайшего цикла или switch — break;
703   Ветка EIdentityErrorCode::CreateRigFromDNA
704     Записывает в Message значение LOCTEXT("DuplicateError", "Failed to create a template skeletal mesh")
705     Выходит из ближайшего цикла или switch — break;
707   Ветка EIdentityErrorCode::LoadBrows
708     Записывает в Message значение LOCTEXT("LoadBrowsError", "Failed to load the brows data")
709     Выходит из ближайшего цикла или switch — break;
711   Ветка EIdentityErrorCode::NoDNA
712     Записывает в Message значение LOCTEXT("NoDNAError", "MetaHuman Identity rig has no DNA asset!")
713     Выходит из ближайшего цикла или switch — break;
715   Ветка EIdentityErrorCode::NoTemplate
716     Записывает в Message значение LOCTEXT("NoTemplateError", "Failed to load template rig")
717     Выходит из ближайшего цикла или switch — break;
719   Ветка EIdentityErrorCode::CreateDebugFolder
720     Записывает в Message значение LOCTEXT("CreateDebugFolderError", "Failed to create folder to save debugging data during mesh fitting")
721     Возвращает false
723   Ветка EIdentityErrorCode::CalculatePCAModel
724     Записывает в Message значение LOCTEXT("PcaModelFromDnaRigError", "Failed to calculate solver model")
725     Выходит из ближайшего цикла или switch — break;
727   Ветка EIdentityErrorCode::Initialization
728     Записывает в Message значение LOCTEXT("InitializationError", "Initialization error")
729     Выходит из ближайшего цикла или switch — break;
731   Ветка EIdentityErrorCode::CameraParameters
732     Записывает в Message значение LOCTEXT("CameraParametersError", "Failed to set camera parameters")
733     Выходит из ближайшего цикла или switch — break;
735   Ветка EIdentityErrorCode::ScanInput
736     Записывает в Message значение LOCTEXT("ScanInputError", "Failed to set scan input data")
737     Выходит из ближайшего цикла или switch — break;
739   Ветка EIdentityErrorCode::DepthInput
740     Записывает в Message значение LOCTEXT("DepthInputError", "Failed to set depth input data")
741     Выходит из ближайшего цикла или switch — break;
743   Ветка EIdentityErrorCode::TeethSource
744     Записывает в Message значение LOCTEXT("TeethSourceError", "Failed to update teeth source")
745     Выходит из ближайшего цикла или switch — break;
747   Ветка EIdentityErrorCode::FitRigid
748     Записывает в Message значение LOCTEXT("FitRigidError", "Rigid MetaHuman Identity fit failed")
749     Выходит из ближайшего цикла или switch — break;
751   Ветка EIdentityErrorCode::FitPCA
752     Записывает в Message значение LOCTEXT("FitPCAError", "Non-rigid MetaHuman Identity fit failed")
753     Выходит из ближайшего цикла или switch — break;
755   Ветка EIdentityErrorCode::FitTeethFailed
756     Записывает в Message значение LOCTEXT("FitTeethError", "Teeth fitting failed: please check that depth map data is complete in the teeth region and MetaHuman Identity teeth marker curves are correct")
757     Выходит из ближайшего цикла или switch — break;
759   Ветка EIdentityErrorCode::TeethDepthDelta
760     Записывает в Message значение LOCTEXT("TeethDepthDeltaError", "Failed to calculate teeth depth delta")
761     Выходит из ближайшего цикла или switch — break;
763   Ветка EIdentityErrorCode::UpdateRigWithTeeth
764     Записывает в Message значение LOCTEXT("UpdateRigWithTeethMeshVerticesError", "Failed to update rig with teeth mesh")
765     Выходит из ближайшего цикла или switch — break;
767   Ветка EIdentityErrorCode::InvalidDNA
768     Записывает в Message значение LOCTEXT("InvalidDNAError", "Cannot apply invalid DNA and delta DNA to MetaHuman Identity rig!")
769     Выходит из ближайшего цикла или switch — break;
771   Ветка EIdentityErrorCode::ApplyDeltaDNA
772     Записывает в Message значение LOCTEXT("ApplyDeltaDNAError", "Cannot apply delta DNA")
773     Выходит из ближайшего цикла или switch — break;
775   Ветка EIdentityErrorCode::RefineTeeth
776     Записывает в Message значение LOCTEXT("RefineTeethError", "Failed to refine teeth position")
777     Выходит из ближайшего цикла или switch — break;
779   Ветка EIdentityErrorCode::ApplyScaleToDNA
780     Записывает в Message значение LOCTEXT("ApplyScaleToDNAError", "Cannot apply scale to DNA")
781     Выходит из ближайшего цикла или switch — break;
783   Ветка EIdentityErrorCode::NoPart
784     Записывает в Message значение LOCTEXT("NoPartError", "No part")
785     Выходит из ближайшего цикла или switch — break;
787   Ветка EIdentityErrorCode::InCompatibleDNA
788     Записывает в Message значение LOCTEXT("IncompatibleDNAError", "Incompatible DNA")
789     Выходит из ближайшего цикла или switch — break;
791   Ветка EIdentityErrorCode::CaptureDataInvalid
792     Записывает в Message значение LOCTEXT("CaptureDataInvalidError", "CaptureData for Pose is not valid")
793     Выходит из ближайшего цикла или switch — break;
795   Ветка EIdentityErrorCode::SolveFailed
796     Записывает в Message значение LOCTEXT("SolveIdentityError", "Failed to solve MetaHuman Identity: please check the depth map data is complete and the MetaHuman Identity marker curves are correct")
797     Выходит из ближайшего цикла или switch — break;
799   Ветка EIdentityErrorCode::FitEyesFailed
800     Записывает в Message значение LOCTEXT("FitEyesError", "Eye fitting failed: please check that depth map data is complete in the eye region and MetaHuman Identity eye marker curves are correct")
801     Выходит из ближайшего цикла или switch — break;
803   Ветка EIdentityErrorCode::BrowsFailed
804     Записывает в Message значение LOCTEXT("BrowsError", "Failed to generate brow location information for the neutral frame marked as frontal")
805     Выходит из ближайшего цикла или switch — break;
807   Ветка EIdentityErrorCode::NoPose
808     Записывает в Message значение LOCTEXT("NeutralError", "Neutral Pose was not found for MetaHuman Identity Face")
809     Выходит из ближайшего цикла или switch — break;
811   Ветка EIdentityErrorCode::BadInputMeshTopology
812     Записывает в Message значение LOCTEXT("BadInputMeshTopology", "Failed to conform input mesh to MetaHuman topology." "\nPlease make sure the input mesh has common vertices for adjacent triangles merged.")
814     Выходит из ближайшего цикла или switch — break;
816   Ветка EIdentityErrorCode::BrowsProjectionWarning
817     Записывает в Message значение LOCTEXT("BrowsProjectionWarning", "Some brow annotations project to outside the brows region on the conformed mesh." "\nWe recommend that you edit the brow landmarks and re-solve to correct this.")
819     Выходит из ближайшего цикла или switch — break;
821   Ветка default
822     Записывает в Message значение LOCTEXT("UnknownError", "Unknown error")
823     Выходит из ближайшего цикла или switch — break;
824 Операция — ;
826 Если (InErrorCode != EIdentityErrorCode::None)
828   Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "%ls", *Message.ToString())
830   Если (!bInLogOnly)
832     Если (!IsIdentityErrorCodeWarningOnly(InErrorCode))
834       Объявляет — const FText ErrorDialogTitle = LOCTEXT("IdentityError", "MetaHuman Identity Error");
835       Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message, ErrorDialogTitle)
837     Иначе
839       Объявляет — const FText ErrorDialogTitle = LOCTEXT("IdentityWarning", "MetaHuman Identity Warning");
840       Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message, ErrorDialogTitle)
844   Если (IsIdentityErrorCodeWarningOnly(InErrorCode))
846     Возвращает true
848   Иначе
850     Возвращает false
854 Возвращает true
```

<a id="sym-480575"></a>

## UMetaHumanIdentity::HandleIdentityForAutoRigValidation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 857 · function

```
void UMetaHumanIdentity::HandleIdentityForAutoRigValidation(EAutoRigIdentityValidationError InErrorCode,bool bInLogOnly)
```

AST · строки 857–900

```
859 Объявляет — FText Message;
861 Выбор ветви — switch (InErrorCode)
863   Ветка EAutoRigIdentityValidationError::None
864     Выходит из ближайшего цикла или switch — break;
866   Ветка EAutoRigIdentityValidationError::BodyNotSelected
867     Записывает в Message значение LOCTEXT("ARNoBody", "Mesh to MetaHuman requires the addition of a Body Part, and a Body Type Preset selection.")
868     Выходит из ближайшего цикла или switch — break;
870   Ветка EAutoRigIdentityValidationError::BodyIndexInvalid
871     Записывает в Message значение LOCTEXT("ARNoBodyType", "No Body Type Preset is selected in the Body Part. Please select a Body Type Preset to continue.")
872     Выходит из ближайшего цикла или switch — break;
874   Ветка EAutoRigIdentityValidationError::MeshNotConformed
875     Записывает в Message значение FText::Format(LOCTEXT("MeshNotConformed", "Error submitting to autorig. Face mesh was not conformed in the MetaHuman Identity {0}"), FText::FromString(GetName()))
876     Выходит из ближайшего цикла или switch — break;
878   Ветка EAutoRigIdentityValidationError::EmptyConformalMesh
879     Записывает в Message значение FText::Format(LOCTEXT("EmptyConformalMesh", "Error submitting to autorig. ConformalMesh has no vertices to submit in the MetaHuman Identity %s"), FText::FromString(GetName()))
880     Выходит из ближайшего цикла или switch — break;
882   Ветка EAutoRigIdentityValidationError::NoFacePart
883     Записывает в Message значение FText::Format(LOCTEXT("NoFacePart", "Error submitting to autorig. Face Part not found in the MetaHuman Identity %s"), FText::FromString(GetName()))
884     Выходит из ближайшего цикла или switch — break;
886   Ветка default
887     Записывает в Message значение LOCTEXT("UnknownError", "Unknown error")
888     Выходит из ближайшего цикла или switch — break;
891 Если (InErrorCode != EAutoRigIdentityValidationError::None)
893   Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "%ls", *Message.ToString())
895   Если (!bInLogOnly)
897     Вызывает FMessageDialog::Open(EAppMsgType::Ok, Message, UMetaHumanIdentity::AutoRigServiceTitleError)
```

<a id="sym-480576"></a>

## UMetaHumanIdentity::HandleAutoRigServiceError

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 903 · function

```
void UMetaHumanIdentity::HandleAutoRigServiceError(EMetaHumanServiceRequestResult InServiceError,bool bInLogOnly)
```

AST · строки 903–941

```
905 Объявляет — FText ErrorText;
906 Выбор ветви — switch (InServiceError)
908   Ветка EMetaHumanServiceRequestResult::Busy
909     Записывает в ErrorText значение LOCTEXT("ARSBusy", "The MetaHuman Service is busy, try again later")
910     Выходит из ближайшего цикла или switch — break;
911   Ветка EMetaHumanServiceRequestResult::Unauthorized
912     Записывает в ErrorText значение LOCTEXT("ARSUnauthorized", "You are not authorized to use the Mesh to MetaHuman Service")
913     Выходит из ближайшего цикла или switch — break;
914   Ветка EMetaHumanServiceRequestResult::EulaNotAccepted
915     Записывает в ErrorText значение LOCTEXT("ARSEulaNotAccepted", "MetaHuman EULA was not accepted")
916     Выходит из ближайшего цикла или switch — break;
917   Ветка EMetaHumanServiceRequestResult::InvalidArguments
918     Записывает в ErrorText значение LOCTEXT("ARSInvalidArguments", "MetaHuman Service invoked with invalid arguments")
919     Выходит из ближайшего цикла или switch — break;
920   Ветка EMetaHumanServiceRequestResult::ServerError
921     Записывает в ErrorText значение LOCTEXT("ARSServerError", "Error while interacting with the MetaHuman Service")
922     Выходит из ближайшего цикла или switch — break;
923   Ветка EMetaHumanServiceRequestResult::LoginFailed
924     Записывает в ErrorText значение LOCTEXT("ARSServerLoginError", "Unable to log in successfully")
925     Выходит из ближайшего цикла или switch — break;
926   Ветка EMetaHumanServiceRequestResult::Timeout
927     Записывает в ErrorText значение LOCTEXT("ARSServerTimeoutError", "Timeout on the Request to the MetaHuman Service")
928     Выходит из ближайшего цикла или switch — break;
929   Ветка EMetaHumanServiceRequestResult::GatewayError
930     Записывает в ErrorText значение LOCTEXT("ARSServerGatewayError", "Gateway error when interacting with MetaHuman service")
931     Выходит из ближайшего цикла или switch — break;
932   Ветка default
933     Записывает в ErrorText значение LOCTEXT("ARSUnknownError", "Unknown error while interacting with the MetaHuman Service")
934     Выходит из ближайшего цикла или switch — break;
936 Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Autorigging service returned an error: '%ls'", *ErrorText.ToString())
937 Если (!bInLogOnly)
939   Вызывает FMessageDialog::Open(EAppMsgType::Ok, ErrorText, UMetaHumanIdentity::AutoRigServiceTitleError)
```

<a id="sym-480577"></a>

## UMetaHumanIdentity::GetMetaHumanAuthoringObjectsPresent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentity.cpp, строка 944 · function

```
bool UMetaHumanIdentity::GetMetaHumanAuthoringObjectsPresent() const
```

AST · строки 944–947

```
946 Возвращает bMetaHumanAuthoringObjectsPresent
```

<a id="sym-480578"></a>

## DEFINE_LOG_CATEGORY

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogMetaHumanIdentity)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-480579"></a>

## FMetaHumanIdentityModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityModule.cpp, строка 7 · function

```
void FMetaHumanIdentityModule::StartupModule()
```

Передаёт управление FMetaHumanIdentityStyle::Register без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 7–11

```
10 Вызывает FMetaHumanIdentityStyle::Register()
```

<a id="sym-480580"></a>

## FMetaHumanIdentityModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityModule.cpp, строка 13 · function

```
void FMetaHumanIdentityModule::ShutdownModule()
```

Передаёт управление FMetaHumanIdentityStyle::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–17

```
16 Вызывает FMetaHumanIdentityStyle::Unregister()
```

<a id="sym-480581"></a>

## FMetaHumanIdentityModule::StartupModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityModule.h, строка 13 · prototype

```
void FMetaHumanIdentityModule::StartupModule()
```

[Разбор связанной реализации](symbols-0481.md#sym-480579)

Комментарий исходника

```
~ IModuleInterface interface
```

<a id="sym-480582"></a>

## FMetaHumanIdentityModule::ShutdownModule

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityModule.h, строка 14 · prototype

```
void FMetaHumanIdentityModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0481.md#sym-480580)

<a id="sym-480583"></a>

## __anon2e270e770111::UpdateJoints

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 108 · function

```
void __anon2e270e770111::UpdateJoints(USkeletalMesh * InSkelMesh,IDNAReader * InDNAReader,FDNAToSkelMeshMap * InDNAToSkelMeshMap)
```

AST · строки 108–179

```
111 Объявляет — FReferenceSkeletonModifier RefSkelModifier(InSkelMesh->GetRefSkeleton(), InSkelMesh->GetSkeleton());
114 Объявляет — TArray<FTransform> RawBonePose = InSkelMesh->GetRefSkeleton().GetRawRefBonePose();
117 Объявляет — TArray<FTransform> ComponentTransforms;
118 Вызывает FAnimationRuntime::FillUpComponentSpaceTransforms(InSkelMesh->GetRefSkeleton(), RawBonePose, ComponentTransforms)
120 Объявляет — const TArray<FMeshBoneInfo>& RawBoneInfo = InSkelMesh->GetRefSkeleton().GetRawRefBoneInfo();
123 Цикл — for (uint16 JointIndex = 0; JointIndex < InDNAReader->GetJointCount(); JointIndex++)
125   Объявляет — int32 BoneIndex = InDNAToSkelMeshMap->GetUEBoneIndex(JointIndex);
127   Объявляет — FTransform DNATransform = FTransform::Identity;
130   Объявляет — FVector Translate = InDNAReader->GetNeutralJointTranslation(JointIndex);
131   Объявляет — FVector RotationVector = InDNAReader->GetNeutralJointRotation(JointIndex);
132   Объявляет — FRotator Rotation(RotationVector.X, RotationVector.Y, RotationVector.Z);
134   Если (InDNAReader->GetJointParentIndex(JointIndex) == JointIndex)
136     Объявляет — FQuat YUpToZUpRotation = FQuat(FRotator(0, 0, 90));
137     Объявляет — FQuat ComponentRotation = YUpToZUpRotation * FQuat(Rotation);
139     Вызывает DNATransform.SetTranslation(FVector(Translate.X, Translate.Z, -Translate.Y))
140     Вызывает DNATransform.SetRotation(ComponentRotation)
142     Записывает в ComponentTransforms[BoneIndex] значение DNATransform
144   Иначе
146     Вызывает DNATransform.SetTranslation(Translate)
147     Вызывает DNATransform.SetRotation(Rotation.Quaternion())
149     Если (ensure(RawBoneInfo[BoneIndex].ParentIndex != INDEX_NONE))
151       Записывает в ComponentTransforms[BoneIndex] значение DNATransform * ComponentTransforms[RawBoneInfo[BoneIndex].ParentIndex]
155   Вызывает ComponentTransforms[BoneIndex].NormalizeRotation()
158 Цикл — for (uint16 BoneIndex = 0; BoneIndex < RawBoneInfo.Num(); BoneIndex++)
160   Объявляет — FTransform LocalTransform;
162   Если (BoneIndex == 0)
164     Записывает в LocalTransform значение ComponentTransforms[BoneIndex]
166   Иначе
168     Записывает в LocalTransform значение ComponentTransforms[BoneIndex].GetRelativeTransform(ComponentTransforms[RawBoneInfo[BoneIndex].ParentIndex])
171   Вызывает LocalTransform.NormalizeRotation()
173   Вызывает RefSkelModifier.UpdateRefPoseTransform(BoneIndex, LocalTransform)
177 Вызывает InSkelMesh->GetRefBasesInvMatrix().Reset()
178 Вызывает InSkelMesh->CalculateInvRefMatrices()
```

<a id="sym-480584"></a>

## UMetaHumanIdentityFace::UMetaHumanIdentityFace

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 196 · function

```
UMetaHumanIdentityFace::UMetaHumanIdentityFace()
```

AST · строки 196–214

```
197 Инициализирует — : Super{} , bIsConformed{ false } , bHasFittedEyes{ false }
203 Записывает в ConformalMeshComponent_DEPRECATED значение CreateDefaultSubobject<UMetaHumanTemplateMesh>(TEXT("Conformal Mesh Component"))
205 Записывает в TemplateMeshComponent значение CreateDefaultSubobject<UMetaHumanTemplateMeshComponent>(TEXT("Template Mesh Component"))
206 Вызывает SetTemplateMeshTransform(GetTemplateMeshInitialTransform())
208 Записывает в RigComponent значение CreateDefaultSubobject<USkeletalMeshComponent>(TEXT("Rig Component"))
210 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
212   Вызывает LoadDefaultFaceFittingSolvers()
```

<a id="sym-480585"></a>

## UMetaHumanIdentityFace::GetPartName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 216 · function

```
FText UMetaHumanIdentityFace::GetPartName() const
```

Возвращает результат LOCTEXT с аргументами "IdentityFacePartName", "Face". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает LOCTEXT("IdentityFacePartName", "Face")
```

<a id="sym-480586"></a>

## UMetaHumanIdentityFace::GetPartDescription

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 221 · function

```
FText UMetaHumanIdentityFace::GetPartDescription() const
```

Возвращает результат LOCTEXT с аргументами "IdentityFacePartDescription", "The Face Part of the MetaHuman Identity. This creates a new static mesh asset representing the Template Mesh". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает LOCTEXT("IdentityFacePartDescription", "The Face Part of the MetaHuman Identity. This creates a new static mesh asset representing the Template Mesh")
```

<a id="sym-480587"></a>

## UMetaHumanIdentityFace::GetPartIcon

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 226 · function

```
FSlateIcon UMetaHumanIdentityFace::GetPartIcon(const FName & InPropertyName) const
```

AST · строки 226–244

```
228 Объявляет — FMetaHumanIdentityStyle& Style = FMetaHumanIdentityStyle::Get();
229 Объявляет — const FName& StyleSetName = Style.GetStyleSetName();
231 Если (!InPropertyName.IsNone())
233   Если (InPropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityFace, TemplateMeshComponent))
235     Возвращает FSlateIcon{ StyleSetName, "Identity.Face.ConformalMesh" }
237   Иначе
237     Если (InPropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityFace, RigComponent))
239       Возвращает FSlateIcon{ StyleSetName, "Identity.Face.Rig" }
243 Возвращает FSlateIcon{ StyleSetName, "Identity.Face.Part" }
```

<a id="sym-480588"></a>

## UMetaHumanIdentityFace::GetPartTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 246 · function

```
FText UMetaHumanIdentityFace::GetPartTooltip(const FName & InPropertyName) const
```

AST · строки 246–261

```
248 Если (!InPropertyName.IsNone())
250   Если (InPropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityFace, TemplateMeshComponent))
252     Возвращает LOCTEXT( "IdentityTreeTemplateMeshTooltip", "Template Mesh Component of Face Part\nA head mesh template, on MetaHuman topology.\nConformed to the Capture Data from Neutral Pose\nusing MetaHuman Identity Solve command.")
254   Иначе
254     Если (InPropertyName == GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityFace, RigComponent))
256       Возвращает LOCTEXT("IdentityTreeSkeletalMeshTooltip", "Skeletal Mesh Component of Face Part\nA Skeletal Mesh of the head, on MetaHuman topology.\nFitted to the Template Mesh through MetaHuman Service using Mesh to MetaHuman command.\nCan be used to solve animation in Performance asset.\nIt can also be further edited in MetaHuman Creator and downloaded as a full MetaHuman\nNOTE: Downloaded MetaHuman should not be used for solving animation.")
260 Возвращает LOCTEXT("IdentityTreePartTooltip", "Face Part of Identity\nClick on sub-nodes to inspect different components\nand select them in the Viewport")
```

<a id="sym-480589"></a>

## UMetaHumanIdentityFace::DiagnosticsIndicatesProcessingIssue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 263 · function

```
bool UMetaHumanIdentityFace::DiagnosticsIndicatesProcessingIssue(FText & OutDiagnosticsWarningMessage) const
```

AST · строки 263–302

```
265 Объявляет — bool bDiagnosticsIndicatesProcessingIssue = false;
266 Если (!bSkipDiagnostics)
268   Если (DNAScale_DEPRECATED > (1.0f + MaximumScaleDifferenceFromAverage / 100.0f) || DNAScale_DEPRECATED < (1.0f - MaximumScaleDifferenceFromAverage / 100.0f))
270     Записывает в OutDiagnosticsWarningMessage значение FText::Format(LOCTEXT("IdentityFaceProcessingDiagnosticsWarning1", "Identity face scale is {0}x that of an average MetaHuman, which may indicate an issue with the input data."), DNAScale_DEPRECATED)
272     Если (IPluginManager::Get().FindEnabledPlugin("MetaHumanDepthProcessing").IsValid())
274       Объявляет — bool bUsesFootage = false;
275       Цикл — for (int32 PoseIndex = 0; PoseIndex < Poses.Num(); ++PoseIndex)
277         Если (Poses[PoseIndex]->GetCaptureData()->IsA<UFootageCaptureData>())
279           Записывает в bUsesFootage значение true
280           Выходит из ближайшего цикла или switch — break;
283       Если (bUsesFootage)
285         Записывает в OutDiagnosticsWarningMessage значение FText::FromString(OutDiagnosticsWarningMessage.ToString() + TEXT("\n") + LOCTEXT("IdentityFaceProcessingDiagnosticsWarning2", "Please check your footage camera calibrations are correct and that calibration distances are expressed in cm.").ToString())
289       Иначе
291         Записывает в OutDiagnosticsWarningMessage значение FText::FromString(OutDiagnosticsWarningMessage.ToString() + TEXT("\n") + FText::Format(LOCTEXT("IdentityFaceProcessingDiagnosticsWarning3", "Please check that the input face mesh uses units of cm and is less than {0}% away from the scale of an average MetaHuman face."), MaximumScaleDifferenceFromAverage).ToString())
298     Записывает в bDiagnosticsIndicatesProcessingIssue значение true
301 Возвращает bDiagnosticsIndicatesProcessingIssue
```

<a id="sym-480590"></a>

## UMetaHumanIdentityFace::PostLoad

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 304 · function

```
void UMetaHumanIdentityFace::PostLoad()
```

AST · строки 304–415

```
306 Вызывает Super::PostLoad()
308 Ветка препроцессора — #if WITH_EDITOR
310   Если (TemplateMeshComponent != nullptr && TemplateMeshComponent->HeadMeshComponent->GetDynamicMesh()->IsEmpty())
312     Вызывает TemplateMeshComponent->LoadMeshAssets()
315   Если (ConformalMeshComponent_DEPRECATED != nullptr && ConformalMeshComponent_DEPRECATED->GetDynamicMesh() != nullptr && !ConformalMeshComponent_DEPRECATED->GetDynamicMesh()->IsEmpty())
322     Если (bIsConformed)
325       Вызывает TemplateMeshComponent->PoseHeadMeshes[EIdentityPoseType::Neutral]->SetMesh(ConformalMeshComponent_DEPRECATED->GetDynamicMesh()->GetMeshRef())
326       Вызывает TemplateMeshComponent->PoseHeadMeshes[EIdentityPoseType::Teeth]->SetMesh(ConformalMeshComponent_DEPRECATED->GetDynamicMesh()->GetMeshRef())
327       Вызывает TemplateMeshComponent->HeadMeshComponent->GetDynamicMesh()->SetMesh(TemplateMeshComponent->GetPoseHeadMesh(EIdentityPoseType::Neutral)->GetMeshRef())
330       Объявляет — auto ConvertToFVector3f = [](const FVector& InVector) { return FVector3f(InVector); };
335       Объявляет — TArray<FVector3f> LeftEyeMesh;
336       Объявляет — TArray<FVector3f> RightEyeMesh;
337       Вызывает LeftEyeMesh.Reserve(ConformalVertsLeftEyeRigSpace_DEPRECATED.Num())
338       Вызывает RightEyeMesh.Reset(ConformalVertsRightEyeRigSpace_DEPRECATED.Num())
339       Вызывает Algo::Transform(ConformalVertsLeftEyeRigSpace_DEPRECATED, LeftEyeMesh, ConvertToFVector3f)
340       Вызывает Algo::Transform(ConformalVertsRightEyeRigSpace_DEPRECATED, RightEyeMesh, ConvertToFVector3f)
342       Вызывает TemplateMeshComponent->SetEyeMeshesVertices(LeftEyeMesh, RightEyeMesh, ETemplateVertexConversion::None)
344       Если (CanFitTeeth())
349         Вызывает TemplateMeshComponent->BakeTeethMeshTransform(UMetaHumanTemplateMeshComponent::UEToRigSpaceTransform)
352         Объявляет — const EIdentityErrorCode FittedTeeth = FitTeeth();
353         Если (FittedTeeth != EIdentityErrorCode::None)
355           Вызывает UMetaHumanIdentity::HandleError(FittedTeeth)
356           Завершает вызов без значения
361       Вызывает TemplateMeshComponent->ShowHeadMeshForPose(EIdentityPoseType::Neutral)
364       Вызывает ConformalVertsLeftEyeRigSpace_DEPRECATED.Empty()
365       Вызывает ConformalVertsRightEyeRigSpace_DEPRECATED.Empty()
369     Вызывает ConformalMeshComponent_DEPRECATED->UpdateComponentToWorld()
370     Вызывает TemplateMeshComponent->SetWorldTransform(ConformalMeshComponent_DEPRECATED->GetComponentTransform())
373     Вызывает ConformalMeshComponent_DEPRECATED->GetDynamicMesh()->Reset()
374     Вызывает ConformalMeshComponent_DEPRECATED->MarkAsGarbage()
375     Записывает в ConformalMeshComponent_DEPRECATED значение nullptr
378   Если (bIsAutoRigged && !CheckRigCompatible())
384     Записывает в bIsAutoRigged значение false
388 Если (TemplateMeshComponent != nullptr)
390   Вызывает TemplateMeshComponent->UpdateComponentToWorld()
393 Вызывает RawDNABuffer_DEPRECATED.Empty()
394 Вызывает RawDeltaDNABuffer_DEPRECATED.Empty()
395 Вызывает RawCombinedDNABuffer_DEPRECATED.Empty()
396 Вызывает DNABuffer_DEPRECATED.Empty()
397 Вызывает PCARig_DEPRECATED.Empty()
398 Вызывает BrowsBuffer_DEPRECATED.Empty()
399 Вызывает PredictiveSolvers_DEPRECATED.Empty()
400 Вызывает PredictiveWithoutTeethSolver_DEPRECATED.Empty()
402 Вызывает UpdateCaptureDataConfigName()
404 Если (DefaultSolver)
406   Вызывает DefaultSolver->OnInternalsChanged().AddUObject(this, &UMetaHumanIdentityFace::UpdateCaptureDataConfigName)
409 Если (IsConformalRigValid())
412   Вызывает RigComponent->GetSkeletalMeshAsset()->SetPhysicsAsset(nullptr)
413   Вызывает RigComponent->UpdateBounds()
```

<a id="sym-480591"></a>

## UMetaHumanIdentityFace::PostLoad::__anon2e270e770202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 331 · function

```
UMetaHumanIdentityFace::PostLoad::__anon2e270e770202(const FVector& InVector)
```

Лямбда AST · строки 331–333

```
330 Захват лямбды — []
332 Возвращает FVector3f(InVector)
```

<a id="sym-480592"></a>

## UMetaHumanIdentityFace::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 419 · function

```
void UMetaHumanIdentityFace::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 419–442

```
421 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
423 Если (FProperty* Property = InPropertyChangedEvent.Property)
425   Объявляет — const FName PropertyName = *Property->GetName();
427   Объявляет — const bool bDefaultSolverChanged = PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, DefaultSolver);
429   Если (bDefaultSolverChanged)
431     Вызывает UpdateCaptureDataConfigName()
433     Если (DefaultSolver)
435       Вызывает DefaultSolver->OnInternalsChanged().AddUObject(this, &UMetaHumanIdentityFace::UpdateCaptureDataConfigName)
438       Вызывает LoadDefaultFaceFittingSolvers()
```

<a id="sym-480593"></a>

## UMetaHumanIdentityBody::PostTransacted

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 444 · function

```
void UMetaHumanIdentityBody::PostTransacted(const FTransactionObjectEvent & InTransactionEvent)
```

AST · строки 444–452

```
446 Вызывает Super::PostTransacted(InTransactionEvent)
448 Если (InTransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
450   Вызывает OnMetaHumanIdentityBodyChangedDelegate.Broadcast()
```

<a id="sym-480594"></a>

## UMetaHumanIdentityFace::Serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 456 · function

```
void UMetaHumanIdentityFace::Serialize(FArchive & Ar)
```

AST · строки 456–489

```
458 Вызывает Super::Serialize(Ar)
460 Вызывает Ar.UsingCustomVersion(FMetaHumanIdentityCustomVersion::GUID)
462 Объявляет — const int32 IdentityVersion = Ar.CustomVer(FMetaHumanIdentityCustomVersion::GUID);
464 Если (Ar.IsLoading() && IdentityVersion < FMetaHumanIdentityCustomVersion::EditorBulkDataUpdate)
469   Вызывает SetRawDNABuffer(RawDeltaDNABuffer_DEPRECATED)
470   Вызывает SetRawDeltaDNABuffer(RawDeltaDNABuffer_DEPRECATED)
471   Вызывает SetCombinedDNABuffer(RawCombinedDNABuffer_DEPRECATED)
472   Вызывает SetDNABuffer(DNABuffer_DEPRECATED)
473   Вызывает SetPCARig(PCARig_DEPRECATED)
474   Вызывает SetBrowsBuffer(BrowsBuffer_DEPRECATED)
475   Вызывает SetPredictiveSolvers(PredictiveSolvers_DEPRECATED)
476   Вызывает SetPredictiveWithoutTeethSolver(PredictiveWithoutTeethSolver_DEPRECATED)
478 Иначе
480   Вызывает RawDNABufferBulkData.Serialize(Ar, this)
481   Вызывает RawDeltaDNABufferBulkData.Serialize(Ar, this)
482   Вызывает RawCombinedDNABufferBulkData.Serialize(Ar, this)
483   Вызывает DNABufferBulkData.Serialize(Ar, this)
484   Вызывает PCARigBulkData.Serialize(Ar, this)
485   Вызывает BrowsBufferBulkData.Serialize(Ar, this)
486   Вызывает PredictiveSolversBulkData.Serialize(Ar, this)
487   Вызывает PredictiveWithoutTeethSolverBulkData.Serialize(Ar, this)
```

<a id="sym-480595"></a>

## UMetaHumanIdentityFace::CanConform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 491 · function

```
bool UMetaHumanIdentityFace::CanConform() const
```

AST · строки 491–541

```
493 Если (!TemplateMeshComponent->GetPoseHeadMesh(EIdentityPoseType::Neutral))
495   Возвращает false
498 Если (UMetaHumanIdentityPose* NeutralPose = FindPoseByType(EIdentityPoseType::Neutral))
500   Объявляет — const TArray<UMetaHumanIdentityPromotedFrame*> ValidPromotedFrames = NeutralPose->GetValidContourDataFramesFrontFirst();
501   Если (ValidPromotedFrames.IsEmpty())
503     Возвращает false
506   Если (!NeutralPose->IsCaptureDataValid())
508     Возвращает false
511   Если (DefaultSolver == nullptr || !DefaultSolver->CanProcess())
513     Возвращает false
516   Если (NeutralPose->bFitEyes)
518     Объявляет — const UMetaHumanIdentityPromotedFrame* FrontalFrame = ValidPromotedFrames[0];
521     Объявляет — const bool bAllEyeCurvesActive = Algo::AllOf(CurveNamesForEyeFitting, [FrontalFrame](const FString& InCurveName) { if (const FTrackingContour* Contour = FrontalFrame->GetFrameTrackingContourData()->TrackingContours.Find(InCurveName)) { return Contour->State.bActive; } return false; });
531     Возвращает bAllEyeCurvesActive
533   Иначе
536     Возвращает true
540 Возвращает false
```

<a id="sym-480596"></a>

## UMetaHumanIdentityFace::CanConform::__anon2e270e770302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 522 · function

```
UMetaHumanIdentityFace::CanConform::__anon2e270e770302(const FString& InCurveName)
```

Лямбда AST · строки 522–529

```
521 Захват лямбды — [FrontalFrame]
523 Если (const FTrackingContour* Contour = FrontalFrame->GetFrameTrackingContourData()->TrackingContours.Find(InCurveName))
525   Возвращает Contour->State.bActive
528 Возвращает false
```

<a id="sym-480597"></a>

## UMetaHumanIdentityFace::CanSubmitToAutorigging

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 543 · function

```
bool UMetaHumanIdentityFace::CanSubmitToAutorigging() const
```

AST · строки 543–551

```
545 Если (UMetaHumanIdentityPose* NeutralPose = FindPoseByType(EIdentityPoseType::Neutral))
547   Возвращает NeutralPose->IsCaptureDataValid() && bIsConformed
550 Возвращает false
```

<a id="sym-480598"></a>

## UMetaHumanIdentityFace::IsConformalRigValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 553 · function

```
bool UMetaHumanIdentityFace::IsConformalRigValid() const
```

AST · строки 553–556

```
555 Возвращает RigComponent != nullptr && RigComponent->GetSkeletalMeshAsset() != nullptr
```

<a id="sym-480599"></a>

## UMetaHumanIdentityFace::ExportTemplateMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 558 · function

```
void UMetaHumanIdentityFace::ExportTemplateMesh(const FString & InPackageName,const FString & InAssetName)
```

AST · строки 558–577

```
560 Объявляет — UDynamicMesh* Head = TemplateMeshComponent->GetPoseHeadMesh(EIdentityPoseType::Neutral);
561 Объявляет — UE::Geometry::FDynamicMesh3 DynMesh = Head->GetMeshRef();
563 Объявляет — constexpr bool bReverseOrientationIfNeeded = true;
564 Объявляет — const UE::Geometry::FTransformSRT3d TemplateMeshTransform = TemplateMeshComponent->GetRelativeTransform();
565 Вызывает MeshTransforms::ApplyTransform(DynMesh, TemplateMeshTransform, bReverseOrientationIfNeeded)
567 Объявляет — FMeshDescription MeshDescription;
568 Объявляет — FStaticMeshAttributes Attributes(MeshDescription);
569 Вызывает Attributes.Register()
571 Объявляет — FDynamicMeshToMeshDescription Converter;
572 Вызывает Converter.Convert(&DynMesh, MeshDescription, true)
574 Объявляет — UStaticMesh* StaticMesh = NewObject<UStaticMesh>(CreatePackage(*InPackageName), *InAssetName, RF_Public | RF_Standalone);
575 Вызывает StaticMesh->InitResources()
576 Вызывает StaticMesh->BuildFromMeshDescriptions({ &MeshDescription })
```

<a id="sym-480600"></a>

## UMetaHumanIdentityFace::GetDeviceDNAToPCAConfig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 579 · function

```
FString UMetaHumanIdentityFace::GetDeviceDNAToPCAConfig(UCaptureData * InCaptureData) const
```

Возвращает результат DefaultSolver->FaceAnimationSolver->GetSolverPCAFromDNAData с аргументами InCaptureData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 579–582

```
581 Возвращает DefaultSolver->FaceAnimationSolver->GetSolverPCAFromDNAData(InCaptureData)
```

<a id="sym-480601"></a>

## UMetaHumanIdentityFace::Conform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 584 · function

```
EIdentityErrorCode UMetaHumanIdentityFace::Conform(EConformType InConformType)
```

AST · строки 584–734

```
586 Объявляет — const int32 NumTasksForProgressBar = 3;
588 Объявляет — FScopedSlowTask ConformTask(NumTasksForProgressBar, LOCTEXT("ConformProgressText", "Running MetaHuman Identity Solve..."));
589 Вызывает ConformTask.MakeDialog()
591 Вызывает ConformTask.EnterProgressFrame()
593 Объявляет — UE::Wrappers::FMetaHumanConformer Conformer;
595 Если (UMetaHumanIdentityPose* NeutralPose = FindPoseByType(EIdentityPoseType::Neutral))
597   Объявляет — FString TemplateDescriptionJson = DefaultSolver->GetFittingTemplateData(NeutralPose->GetCaptureData());
598   Объявляет — FString FittingConfigurationJson = DefaultSolver->GetFittingConfigData(NeutralPose->GetCaptureData());
599   Объявляет — FString IdentityModelJson = DefaultSolver->GetFittingIdentityModelData(NeutralPose->GetCaptureData());
601   Если (!Conformer.Init(TemplateDescriptionJson, IdentityModelJson, FittingConfigurationJson))
603     Возвращает EIdentityErrorCode::Initialization
606   Если (!NeutralPose->IsCaptureDataValid())
608     Возвращает EIdentityErrorCode::CaptureDataInvalid
611   Объявляет — UCaptureData* CaptureData = NeutralPose->GetCaptureData();
613   Объявляет — double ConformDuration = 0.0f;
615   Объявляет — EIdentityErrorCode ConformerResult = EIdentityErrorCode::None;
617   Если (CaptureData->IsA<UMeshCaptureData>())
619     Объявляет — const FScopedDurationTimer Timer{ ConformDuration };
621     Если (InConformType == EConformType::Solve)
625       Вызывает ConformTask.EnterProgressFrame()
627       Если (!SetConformerCameraParameters(NeutralPose, Conformer))
629         Возвращает EIdentityErrorCode::CameraParameters
632       Объявляет — bool bInvalidMeshTopology = true;
633       Если (!SetConformerScanInputData(NeutralPose, Conformer, bInvalidMeshTopology))
635         Возвращает EIdentityErrorCode::ScanInput
637       Если (bInvalidMeshTopology)
639         Возвращает EIdentityErrorCode::BadInputMeshTopology
642       Вызывает ConformTask.EnterProgressFrame()
644       Записывает в ConformerResult значение RunMeshConformer(NeutralPose, Conformer)
646     Иначе
646       Если (InConformType == EConformType::Copy)
648         Ветка препроцессора — #if WITH_EDITOR
649           Вызывает CopyMeshVerticesFromExistingMesh(CaptureData)
653   Иначе
653     Если (CaptureData->IsA<UFootageCaptureData>())
655       Объявляет — const FScopedDurationTimer Timer{ ConformDuration };
659       Вызывает ConformTask.EnterProgressFrame()
661       Если (!SetConformerCameraParameters(NeutralPose, Conformer))
663         Возвращает EIdentityErrorCode::CameraParameters
666       Если (!SetConformerDepthInputData(NeutralPose, Conformer))
668         Возвращает EIdentityErrorCode::DepthInput
671       Вызывает ConformTask.EnterProgressFrame()
673       Записывает в ConformerResult значение RunMeshConformer(NeutralPose, Conformer)
676   Если (!bIsConformed)
678     Возвращает ConformerResult
681   Если (InConformType != EConformType::Copy)
683     Объявляет — const FScopedDurationTimer Timer{ ConformDuration };
685     Записывает в bIsConformed значение false
686     Объявляет — float FractionLandmarksInBrowRegion = 0;
688     Объявляет — const TArray<UMetaHumanIdentityPromotedFrame*> PromotedFrames = NeutralPose->GetValidContourDataFramesFrontFirst();
690     Цикл — for (int32 FrameIndex = 0; FrameIndex < PromotedFrames.Num(); ++FrameIndex)
692       Объявляет — UMetaHumanIdentityPromotedFrame* PromotedFrame = PromotedFrames[FrameIndex];
694       Если (PromotedFrame->bIsFrontView)
696         Объявляет — TArray<uint8> BrowsBuffer;
697         Записывает в bIsConformed значение Conformer.GenerateBrowMeshLandmarks(CombineFrameNameAndCameraViewName(GetFrameNameForConforming(PromotedFrame, FrameIndex), NeutralPose->Camera), BrowsBuffer, FractionLandmarksInBrowRegion)
702         Обновляет bIsConformed операцией &= с BrowsBuffer.Num() > 1000
704         Если (bIsConformed)
706           Вызывает SetBrowsBuffer(BrowsBuffer)
709         Выходит из ближайшего цикла или switch — break;
713     Если (!bIsConformed)
715       Возвращает EIdentityErrorCode::BrowsFailed
718     Если (FractionLandmarksInBrowRegion < (1.0f - MaximumInvalidBrowAnnotations / 100.0f) && ! bSkipDiagnostics)
720       Вызывает UE_LOGF(LogMetaHumanIdentity, Warning, "%f%% of tracked brow landmarks were not projected onto the face mesh, which is above the allowed threshold of %f%%; please consider editing the brow landmarks to correct this.", 100.0f - FractionLandmarksInBrowRegion * 100.0f, MaximumInvalidBrowAnnotations)
722       Возвращает EIdentityErrorCode::BrowsProjectionWarning
726   Вызывает UE_LOGF(LogMetaHumanIdentity, Display, "Conforming took %lf seconds", ConformDuration)
728   Возвращает EIdentityErrorCode::None
730 Иначе
732   Возвращает EIdentityErrorCode::NoPose
```

<a id="sym-480602"></a>

## UMetaHumanIdentityFace::ResetRigComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 738 · function

```
void UMetaHumanIdentityFace::ResetRigComponent(bool bInCreateNewRigComponent)
```

AST · строки 738–767

```
740 Записывает в bIsConformed значение false
741 Записывает в bIsAutoRigged значение false
742 Записывает в bHasFittedEyes значение false
744 Вызывает ClearDNABuffer()
745 Вызывает ClearRawDeltaDNABuffer()
746 Вызывает ClearCombinedDNABuffer()
748 Вызывает ClearPCARig()
749 Вызывает ClearPredictiveSolvers()
750 Вызывает ClearPredictiveWithoutTeethSolver()
752 Вызывает ClearBrowsBuffer()
754 Вызывает ResetTemplateMesh()
756 Если (bInCreateNewRigComponent && RigComponent != nullptr)
758   Вызывает RigComponent->SetSkeletalMeshAsset(nullptr)
760   Объявляет — const EIdentityErrorCode Initialized = InitializeRig();
761   Если (Initialized != EIdentityErrorCode::None)
763     Вызывает UMetaHumanIdentity::HandleError(Initialized)
764     Завершает вызов без значения
```

<a id="sym-480603"></a>

## UMetaHumanIdentityFace::ResetTemplateMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 769 · function

```
void UMetaHumanIdentityFace::ResetTemplateMesh()
```

AST · строки 769–777

```
771 Если (TemplateMeshComponent != nullptr)
773   Вызывает TemplateMeshComponent->ResetMeshes()
776 Вызывает ResetTemplateMeshTransform()
```

<a id="sym-480604"></a>

## UMetaHumanIdentityFace::ApplyCombinedDNAToRig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 779 · function

```
EIdentityErrorCode UMetaHumanIdentityFace::ApplyCombinedDNAToRig(TSharedPtr<class IDNAReader> InDNAReader)
```

AST · строки 779–800

```
781 Если (InDNAReader == nullptr)
783   Возвращает EIdentityErrorCode::InvalidDNA
786 Объявляет — TArray<uint8> RawDNABuffer;
787 Вызывает SaveDNAToBuffer(InDNAReader.Get(), EDNADataLayer::All, RawDNABuffer)
789 Вызывает SetRawDNABuffer(RawDNABuffer)
791 Вызывает SetCombinedDNABuffer(RawDNABuffer)
793 Записывает в bShouldUpdateRigComponent значение true
795 Объявляет — const EIdentityErrorCode FittedTeeth = FitTeeth();
797 Записывает в bIsAutoRigged значение (FittedTeeth == EIdentityErrorCode::None)
799 Возвращает FittedTeeth
```

<a id="sym-480605"></a>

## UMetaHumanIdentityFace::CheckDNACompatible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 802 · function

```
bool UMetaHumanIdentityFace::CheckDNACompatible(class IDNAReader * InDNAReader) const
```

AST · строки 802–807

```
804 Объявляет — FString CompatibilityMsg;
806 Возвращает CheckDNACompatible(InDNAReader, CompatibilityMsg)
```

<a id="sym-480606"></a>

## UMetaHumanIdentityFace::CheckDNACompatible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 809 · function

```
bool UMetaHumanIdentityFace::CheckDNACompatible(class IDNAReader * InDNAReader,FString & OutCompatibilityMsg) const
```

AST · строки 809–822

```
811 Если (InDNAReader != nullptr)
813   Если (TSharedPtr<IDNAReader> ArchetypeDnaReader = UMetaHumanIdentityFace::GetPluginArchetypeDNAReader())
817     Возвращает FDNAUtilities::CheckCompatibility(ArchetypeDnaReader.Get(), InDNAReader, EDNARigCompatiblityFlags::All, OutCompatibilityMsg)
821 Возвращает false
```

<a id="sym-480607"></a>

## UMetaHumanIdentityFace::CheckRigCompatible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 824 · function

```
bool UMetaHumanIdentityFace::CheckRigCompatible() const
```

AST · строки 824–829

```
826 Объявляет — FString CompatibilityMsg;
828 Возвращает CheckRigCompatible(CompatibilityMsg)
```

<a id="sym-480608"></a>

## UMetaHumanIdentityFace::CheckRigCompatible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 831 · function

```
bool UMetaHumanIdentityFace::CheckRigCompatible(FString & OutCompatibilityMsg) const
```

AST · строки 831–843

```
833 Если (RigComponent != nullptr && RigComponent->GetSkeletalMeshAsset() != nullptr)
835   Если (TSharedPtr<IDNAReader> DNAReader = USkelMeshDNAUtils::GetDNAReader(RigComponent->GetSkeletalMeshAsset()))
837     Возвращает CheckDNACompatible(DNAReader.Get(), OutCompatibilityMsg)
842 Возвращает true
```

<a id="sym-480609"></a>

## UMetaHumanIdentityFace::CanFitTeeth

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 845 · function

```
bool UMetaHumanIdentityFace::CanFitTeeth() const
```

AST · строки 845–857

```
847 Если (HasCombinedDNABuffer() && DefaultSolver && DefaultSolver->CanProcess())
849   Если (UMetaHumanIdentityPose* TeethPose = FindPoseByType(EIdentityPoseType::Teeth))
851     Объявляет — const TArray<UMetaHumanIdentityPromotedFrame*> ValidPromotedFrames = TeethPose->GetValidContourDataFramesFrontFirst();
852     Возвращает !ValidPromotedFrames.IsEmpty()
856 Возвращает false
```

<a id="sym-480610"></a>

## UMetaHumanIdentityFace::HasValidPromotedFramesForPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 859 · function

```
bool UMetaHumanIdentityFace::HasValidPromotedFramesForPose(EIdentityPoseType InPoseType) const
```

AST · строки 859–867

```
861 Если (UMetaHumanIdentityPose* Pose = FindPoseByType(InPoseType))
863   Объявляет — const TArray<UMetaHumanIdentityPromotedFrame*> ValidPromotedFrames = Pose->GetValidContourDataFramesFrontFirst();
864   Возвращает !ValidPromotedFrames.IsEmpty()
866 Возвращает false
```

<a id="sym-480611"></a>

## UMetaHumanIdentityFace::FitTeeth

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 869 · function

```
EIdentityErrorCode UMetaHumanIdentityFace::FitTeeth()
```

AST · строки 869–1040

```
871 Объявляет — bool bCanFitTeeth = false;
872 Если (UMetaHumanIdentityPose* TeethPose = FindPoseByType(EIdentityPoseType::Teeth))
874   Если (!TeethPose->GetValidContourDataFramesFrontFirst().IsEmpty())
876     Записывает в bCanFitTeeth значение true
878     Вызывает ClearDNABuffer()
880     Объявляет — FScopedSlowTask FitTeethProgress(100, LOCTEXT("FitTeeth", "Fitting teeth position..."));
881     Вызывает FitTeethProgress.MakeDialog()
883     Объявляет — UE::Wrappers::FMetaHumanConformer Conformer;
885     Вызывает FitTeethProgress.EnterProgressFrame(10)
887     Объявляет — FString TemplateDescriptionJson = DefaultSolver->GetFittingTemplateData(TeethPose->GetCaptureData());
888     Объявляет — FString FittingConfigurationJson = DefaultSolver->GetFittingConfigTeethData(TeethPose->GetCaptureData());
889     Объявляет — FString IdentityModelJson = DefaultSolver->GetFittingIdentityModelData(TeethPose->GetCaptureData());
891     Если (!Conformer.Init(TemplateDescriptionJson, IdentityModelJson, FittingConfigurationJson))
893       Возвращает EIdentityErrorCode::Initialization
896     Вызывает FitTeethProgress.EnterProgressFrame(10)
898     Если (!SetConformerCameraParameters(TeethPose, Conformer))
900       Возвращает EIdentityErrorCode::CameraParameters
903     Объявляет — UCaptureData* CaptureData = TeethPose->GetCaptureData();
905     Если (CaptureData)
907       Если (CaptureData->IsA<UMeshCaptureData>())
909         Объявляет — bool bInvalidMeshTopology = true;
910         Если (!SetConformerScanInputData(TeethPose, Conformer, bInvalidMeshTopology))
912           Возвращает EIdentityErrorCode::ScanInput
915         Если (bInvalidMeshTopology)
917           Возвращает EIdentityErrorCode::BadInputMeshTopology
920       Иначе
920         Если (CaptureData->IsA<UFootageCaptureData>())
922           Если (!SetConformerDepthInputData(TeethPose, Conformer))
924             Возвращает EIdentityErrorCode::DepthInput
929     Вызывает FitTeethProgress.EnterProgressFrame(10)
931     Объявляет — TArray<uint8> IntermediatePCARig;
932     Если (!UE::Wrappers::FMetaHumanConformer::CalculatePcaModelFromDnaRig(GetDeviceDNAToPCAConfig(TeethPose->GetCaptureData()), GetCombinedDNABuffer(), IntermediatePCARig))
934       Возвращает EIdentityErrorCode::CalculatePCAModel
937     Вызывает FitTeethProgress.EnterProgressFrame(30)
939     Объявляет — FString DebuggingFolder = "";
940     Если (CVarEnableExportMeshes.GetValueOnAnyThread())
942       Объявляет — FString DebuggingFolderBase = FPaths::ProjectSavedDir() / FPaths::GetCleanFilename(GetOuter()->GetName());
943       Записывает в DebuggingFolder значение DebuggingFolderBase / TeethPose->GetName()
946       Вызывает SaveDebuggingData(TeethPose, Conformer, DebuggingFolderBase)
950     Если (!Conformer.UpdateTeethSource(GetCombinedDNABuffer()))
952       Возвращает EIdentityErrorCode::TeethSource
956     Объявляет — TArray<float> FaceVertices, StackedToScanTransforms, StackedToScanScales;
957     Если (!Conformer.FitRigid(FaceVertices, StackedToScanTransforms, StackedToScanScales, 10))
959       Возвращает EIdentityErrorCode::FitRigid
962     Вызывает FitTeethProgress.EnterProgressFrame(20)
965     Если (!Conformer.FitPcaRig(IntermediatePCARig, GetCombinedDNABuffer(), FaceVertices, StackedToScanTransforms, StackedToScanScales, DebuggingFolder))
967       Возвращает EIdentityErrorCode::FitPCA
970     Объявляет — const TConstArrayView<FVector3f> ConformalVertsFaceView((FVector3f*)FaceVertices.GetData(), FaceVertices.Num() / 3);
971     Вызывает TemplateMeshComponent->SetPoseHeadMeshVertices(EIdentityPoseType::Teeth, ConformalVertsFaceView, ETemplateVertexConversion::ConformerToUE)
973     Вызывает FitTeethProgress.EnterProgressFrame(10)
975     Объявляет — TArray<float> TeethVertices;
976     Если (!Conformer.FitTeeth(TeethVertices, DebuggingFolder))
978       Возвращает EIdentityErrorCode::FitTeethFailed
981     Объявляет — const TConstArrayView<FMatrix44f> StackedTransformsView((FMatrix44f*)StackedToScanTransforms.GetData(), StackedToScanTransforms.Num() / 16);
984     Объявляет — float Dx, Dy, Dz;
985     Если (!Conformer.CalcTeethDepthDelta(TeethPose->ManualTeethDepthOffset, Dx, Dy, Dz))
987       Возвращает EIdentityErrorCode::TeethDepthDelta
993     Цикл — for (int32 TeethVert = 0; TeethVert < TeethVertices.Num(); TeethVert += 3)
995       Обновляет TeethVertices[TeethVert] операцией += с Dx
996       Обновляет TeethVertices[TeethVert + 1] операцией += с Dy
997       Обновляет TeethVertices[TeethVert + 2] операцией += с Dz
1001     Объявляет — const TConstArrayView<FVector3f> TeethVertsView((FVector3f*)TeethVertices.GetData(), TeethVertices.Num() / 3);
1002     Вызывает TemplateMeshComponent->SetTeethMeshVertices(TeethVertsView, ETemplateVertexConversion::ConformerToUE)
1004     Вызывает FitTeethProgress.EnterProgressFrame(10)
1006     Объявляет — TArray<uint8> DNABuffer;
1007     Если (!Conformer.UpdateRigWithTeethMeshVertices(GetCombinedDNABuffer(), TeethVertices, DNABuffer))
1009       Возвращает EIdentityErrorCode::UpdateRigWithTeeth
1012     Вызывает SetDNABuffer(DNABuffer)
1014     Вызывает SetHeadAlignmentForPose(TeethPose, StackedTransformsView, StackedToScanScales)
1018 Если (!bCanFitTeeth)
1020   Вызывает SetDNABuffer(GetCombinedDNABuffer())
1023 Если (CVarEnableExportMeshes.GetValueOnAnyThread())
1025   Объявляет — FString PathToDNAFile;
1026   Если (bCanFitTeeth)
1028     Записывает в PathToDNAFile значение FPaths::ProjectSavedDir() / FPaths::GetCleanFilename(GetOuter()->GetName()) / FString::Format(TEXT("{0}_Teeth_DNA.dna"), { GetOuter()->GetName() })
1030   Иначе
1032     Записывает в PathToDNAFile значение FPaths::ProjectSavedDir() / FPaths::GetCleanFilename(GetOuter()->GetName()) / FString::Format(TEXT("{0}_Neutral_DNA.dna"), { GetOuter()->GetName() })
1034   Объявляет — TArray<uint8> DNABuffer = GetDNABuffer();
1035   Объявляет — TSharedPtr<IDNAReader> DNAReader = ReadDNAFromBuffer(&DNABuffer);
1036   Вызывает WriteDNAToFile(DNAReader.Get(), EDNADataLayer::All, PathToDNAFile)
1039 Возвращает Finalize()
```

<a id="sym-480612"></a>

## UMetaHumanIdentityFace::Finalize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1042 · function

```
EIdentityErrorCode UMetaHumanIdentityFace::Finalize()
```

AST · строки 1042–1094

```
1044 Вызывает ClearPCARig()
1045 Вызывает ClearPredictiveSolvers()
1046 Вызывает ClearPredictiveWithoutTeethSolver()
1048 Объявляет — FScopedSlowTask FinalizingProgress(2, LOCTEXT("FinalizingIdentity", "Finalizing current operation..."));
1049 Вызывает FinalizingProgress.MakeDialog()
1051 Вызывает FinalizingProgress.EnterProgressFrame()
1053 Объявляет — TArray<uint8> DNABuffer = GetDNABuffer();
1054 Объявляет — TArray<uint8> PCARig;
1058 Объявляет — FString DebuggingFolder = "";
1059 Если (CVarEnableExportMeshes.GetValueOnAnyThread())
1061   Записывает в DebuggingFolder значение FPaths::ProjectSavedDir() / FPaths::GetCleanFilename(GetOuter()->GetName())
1062   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
1063   Если (!PlatformFile.DirectoryExists(*DebuggingFolder))
1065     Объявляет — bool bCreatedFolder = PlatformFile.CreateDirectory(*DebuggingFolder);
1066     Если (!bCreatedFolder)
1068       Возвращает EIdentityErrorCode::CreateDebugFolder
1072 Если (UMetaHumanIdentityPose* NeutralPose = FindPoseByType(EIdentityPoseType::Neutral))
1074   Если (!UE::Wrappers::FMetaHumanConformer::CalculatePcaModelFromDnaRig(GetDeviceDNAToPCAConfig(NeutralPose->GetCaptureData()), DNABuffer, PCARig, DebuggingFolder))
1076     Возвращает EIdentityErrorCode::CalculatePCAModel
1079 Иначе
1081   Если (!UE::Wrappers::FMetaHumanConformer::CalculatePcaModelFromDnaRig(GetDeviceDNAToPCAConfig(nullptr), DNABuffer, PCARig, DebuggingFolder))
1083     Возвращает EIdentityErrorCode::CalculatePCAModel
1087 Вызывает SetPCARig(PCARig)
1089 Вызывает FinalizingProgress.EnterProgressFrame()
1091 Вызывает ApplyDNAToRigComponent(ReadDNAFromBuffer(&DNABuffer))
1093 Возвращает EIdentityErrorCode::None
```

<a id="sym-480613"></a>

## UMetaHumanIdentityFace::ExportDNADataToFiles

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1096 · function

```
bool UMetaHumanIdentityFace::ExportDNADataToFiles(const FString & InDnaPathWithName,const FString & InBrowsPathWithName)
```

AST · строки 1096–1109

```
1098 Объявляет — bool bSuccess = false;
1099 Если (FFileHelper::SaveArrayToFile(GetBrowsBuffer(), *InBrowsPathWithName))
1101   Объявляет — TArray<uint8> DNABuffer = GetDNABuffer();
1102   Объявляет — TSharedPtr<IDNAReader> DNAReader = ReadDNAFromBuffer(&DNABuffer);
1103   Вызывает WriteDNAToFile(DNAReader.Get(), EDNADataLayer::All, InDnaPathWithName)
1105   Записывает в bSuccess значение FPaths::FileExists(*InDnaPathWithName)
1108 Возвращает bSuccess
```

<a id="sym-480614"></a>

## GetBulkDataPayload

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1113 · function

```
TArray<uint8> GetBulkDataPayload(const UE::Serialization::FEditorBulkData & InBulkData)
```

AST · строки 1113–1131

```
1115 Объявляет — TArray<uint8> PayloadData;
1117 Если (InBulkData.HasPayloadData())
1119   Объявляет — TFuture<FSharedBuffer> PayloadFuture = InBulkData.GetPayload();
1121   Если (PayloadFuture.Get().GetSize() > TNumericLimits<int32>::Max())
1123     Вызывает UE_LOGF(LogMetaHumanIdentity, Fatal, "Payload size too large")
1124     Возвращает PayloadData
1127   Вызывает PayloadData.Append((const uint8*)PayloadFuture.Get().GetData(), PayloadFuture.Get().GetSize())
1130 Возвращает PayloadData
```

<a id="sym-480615"></a>

## SetBulkDataPayload

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1133 · function

```
void SetBulkDataPayload(UE::Serialization::FEditorBulkData & InBulkData,TConstArrayView<uint8> InBuffer)
```

AST · строки 1133–1136

```
1135 Вызывает InBulkData.UpdatePayload(FSharedBuffer::Clone(InBuffer.GetData(), InBuffer.Num()))
```

<a id="sym-480616"></a>

## UMetaHumanIdentityFace::SetRawDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1138 · function

```
void UMetaHumanIdentityFace::SetRawDNABuffer(TConstArrayView<uint8> InRawDNABuffer)
```

Передаёт управление SetBulkDataPayload с аргументами RawDNABufferBulkData, InRawDNABuffer. Сам вызов записан как отдельная инструкция.

AST · строки 1138–1141

```
1140 Вызывает SetBulkDataPayload(RawDNABufferBulkData, InRawDNABuffer)
```

<a id="sym-480617"></a>

## UMetaHumanIdentityFace::GetRawDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1143 · function

```
TArray<uint8> UMetaHumanIdentityFace::GetRawDNABuffer() const
```

Возвращает результат GetBulkDataPayload с аргументами RawDNABufferBulkData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1143–1146

```
1145 Возвращает GetBulkDataPayload(RawDNABufferBulkData)
```

<a id="sym-480618"></a>

## UMetaHumanIdentityFace::HasRawDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1148 · function

```
bool UMetaHumanIdentityFace::HasRawDNABuffer() const
```

Возвращает результат RawDNABufferBulkData.HasPayloadData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1148–1151

```
1150 Возвращает RawDNABufferBulkData.HasPayloadData()
```

<a id="sym-480619"></a>

## UMetaHumanIdentityFace::ClearRawDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1153 · function

```
void UMetaHumanIdentityFace::ClearRawDNABuffer()
```

Передаёт управление RawDNABufferBulkData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1153–1156

```
1155 Вызывает RawDNABufferBulkData.Reset()
```

<a id="sym-480620"></a>

## UMetaHumanIdentityFace::SetRawDeltaDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1158 · function

```
void UMetaHumanIdentityFace::SetRawDeltaDNABuffer(TConstArrayView<uint8> InRawDeltaDNABuffer)
```

Передаёт управление SetBulkDataPayload с аргументами RawDeltaDNABufferBulkData, InRawDeltaDNABuffer. Сам вызов записан как отдельная инструкция.

AST · строки 1158–1161

```
1160 Вызывает SetBulkDataPayload(RawDeltaDNABufferBulkData, InRawDeltaDNABuffer)
```

<a id="sym-480621"></a>

## UMetaHumanIdentityFace::GetRawDeltaDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1163 · function

```
TArray<uint8> UMetaHumanIdentityFace::GetRawDeltaDNABuffer() const
```

Возвращает результат GetBulkDataPayload с аргументами RawDeltaDNABufferBulkData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1163–1166

```
1165 Возвращает GetBulkDataPayload(RawDeltaDNABufferBulkData)
```

<a id="sym-480622"></a>

## UMetaHumanIdentityFace::HasRawDeltaDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1168 · function

```
bool UMetaHumanIdentityFace::HasRawDeltaDNABuffer() const
```

Возвращает результат RawDeltaDNABufferBulkData.HasPayloadData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1168–1171

```
1170 Возвращает RawDeltaDNABufferBulkData.HasPayloadData()
```

<a id="sym-480623"></a>

## UMetaHumanIdentityFace::ClearRawDeltaDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1173 · function

```
void UMetaHumanIdentityFace::ClearRawDeltaDNABuffer()
```

Передаёт управление RawDeltaDNABufferBulkData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1173–1176

```
1175 Вызывает RawDeltaDNABufferBulkData.Reset()
```

<a id="sym-480624"></a>

## UMetaHumanIdentityFace::SetCombinedDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1178 · function

```
void UMetaHumanIdentityFace::SetCombinedDNABuffer(TConstArrayView<uint8> InRawCombinedDNABuffer)
```

Передаёт управление SetBulkDataPayload с аргументами RawCombinedDNABufferBulkData, InRawCombinedDNABuffer. Сам вызов записан как отдельная инструкция.

AST · строки 1178–1181

```
1180 Вызывает SetBulkDataPayload(RawCombinedDNABufferBulkData, InRawCombinedDNABuffer)
```

<a id="sym-480625"></a>

## UMetaHumanIdentityFace::GetCombinedDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1183 · function

```
TArray<uint8> UMetaHumanIdentityFace::GetCombinedDNABuffer() const
```

Возвращает результат GetBulkDataPayload с аргументами RawCombinedDNABufferBulkData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1183–1186

```
1185 Возвращает GetBulkDataPayload(RawCombinedDNABufferBulkData)
```

<a id="sym-480626"></a>

## UMetaHumanIdentityFace::HasCombinedDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1188 · function

```
bool UMetaHumanIdentityFace::HasCombinedDNABuffer() const
```

Возвращает результат RawCombinedDNABufferBulkData.HasPayloadData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1188–1191

```
1190 Возвращает RawCombinedDNABufferBulkData.HasPayloadData()
```

<a id="sym-480627"></a>

## UMetaHumanIdentityFace::ClearCombinedDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1193 · function

```
void UMetaHumanIdentityFace::ClearCombinedDNABuffer()
```

Возвращает результат RawCombinedDNABufferBulkData.Reset без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1193–1196

```
1195 Возвращает RawCombinedDNABufferBulkData.Reset()
```

<a id="sym-480628"></a>

## UMetaHumanIdentityFace::SetDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1198 · function

```
void UMetaHumanIdentityFace::SetDNABuffer(TConstArrayView<uint8> InDNABuffer)
```

Передаёт управление SetBulkDataPayload с аргументами DNABufferBulkData, InDNABuffer. Сам вызов записан как отдельная инструкция.

AST · строки 1198–1201

```
1200 Вызывает SetBulkDataPayload(DNABufferBulkData, InDNABuffer)
```

<a id="sym-480629"></a>

## UMetaHumanIdentityFace::GetDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1203 · function

```
TArray<uint8> UMetaHumanIdentityFace::GetDNABuffer() const
```

Возвращает результат GetBulkDataPayload с аргументами DNABufferBulkData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1203–1206

```
1205 Возвращает GetBulkDataPayload(DNABufferBulkData)
```

<a id="sym-480630"></a>

## UMetaHumanIdentityFace::HasDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1208 · function

```
bool UMetaHumanIdentityFace::HasDNABuffer() const
```

Возвращает результат DNABufferBulkData.HasPayloadData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1208–1211

```
1210 Возвращает DNABufferBulkData.HasPayloadData()
```

<a id="sym-480631"></a>

## UMetaHumanIdentityFace::ClearDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1213 · function

```
void UMetaHumanIdentityFace::ClearDNABuffer()
```

Передаёт управление DNABufferBulkData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1213–1216

```
1215 Вызывает DNABufferBulkData.Reset()
```

<a id="sym-480632"></a>

## UMetaHumanIdentityFace::SetPCARig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1218 · function

```
void UMetaHumanIdentityFace::SetPCARig(TConstArrayView<uint8> InPCARig)
```

Передаёт управление SetBulkDataPayload с аргументами PCARigBulkData, InPCARig. Сам вызов записан как отдельная инструкция.

AST · строки 1218–1221

```
1220 Вызывает SetBulkDataPayload(PCARigBulkData, InPCARig)
```

<a id="sym-480633"></a>

## UMetaHumanIdentityFace::GetPCARig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1223 · function

```
TArray<uint8> UMetaHumanIdentityFace::GetPCARig() const
```

Возвращает результат GetBulkDataPayload с аргументами PCARigBulkData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1223–1226

```
1225 Возвращает GetBulkDataPayload(PCARigBulkData)
```

<a id="sym-480634"></a>

## UMetaHumanIdentityFace::HasPCARig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1228 · function

```
bool UMetaHumanIdentityFace::HasPCARig() const
```

Возвращает результат PCARigBulkData.HasPayloadData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1228–1231

```
1230 Возвращает PCARigBulkData.HasPayloadData()
```

<a id="sym-480635"></a>

## UMetaHumanIdentityFace::ClearPCARig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1233 · function

```
void UMetaHumanIdentityFace::ClearPCARig()
```

Передаёт управление PCARigBulkData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1233–1236

```
1235 Вызывает PCARigBulkData.Reset()
```

<a id="sym-480636"></a>

## UMetaHumanIdentityFace::SetBrowsBuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1238 · function

```
void UMetaHumanIdentityFace::SetBrowsBuffer(TConstArrayView<uint8> InBrowsBuffer)
```

Передаёт управление SetBulkDataPayload с аргументами BrowsBufferBulkData, InBrowsBuffer. Сам вызов записан как отдельная инструкция.

AST · строки 1238–1241

```
1240 Вызывает SetBulkDataPayload(BrowsBufferBulkData, InBrowsBuffer)
```

<a id="sym-480637"></a>

## UMetaHumanIdentityFace::GetBrowsBuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1243 · function

```
TArray<uint8> UMetaHumanIdentityFace::GetBrowsBuffer() const
```

Возвращает результат GetBulkDataPayload с аргументами BrowsBufferBulkData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1243–1246

```
1245 Возвращает GetBulkDataPayload(BrowsBufferBulkData)
```

<a id="sym-480638"></a>

## UMetaHumanIdentityFace::HasBrowsBuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1248 · function

```
bool UMetaHumanIdentityFace::HasBrowsBuffer() const
```

Возвращает результат BrowsBufferBulkData.HasPayloadData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1248–1251

```
1250 Возвращает BrowsBufferBulkData.HasPayloadData()
```

<a id="sym-480639"></a>

## UMetaHumanIdentityFace::ClearBrowsBuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1253 · function

```
void UMetaHumanIdentityFace::ClearBrowsBuffer()
```

Передаёт управление BrowsBufferBulkData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1253–1256

```
1255 Вызывает BrowsBufferBulkData.Reset()
```

<a id="sym-480640"></a>

## UMetaHumanIdentityFace::SetPredictiveSolvers

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1258 · function

```
void UMetaHumanIdentityFace::SetPredictiveSolvers(TConstArrayView<uint8> InPredictiveSolvers)
```

Передаёт управление SetBulkDataPayload с аргументами PredictiveSolversBulkData, InPredictiveSolvers. Сам вызов записан как отдельная инструкция.

AST · строки 1258–1261

```
1260 Вызывает SetBulkDataPayload(PredictiveSolversBulkData, InPredictiveSolvers)
```

<a id="sym-480641"></a>

## UMetaHumanIdentityFace::GetPredictiveSolvers

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1263 · function

```
TArray<uint8> UMetaHumanIdentityFace::GetPredictiveSolvers() const
```

Возвращает результат GetBulkDataPayload с аргументами PredictiveSolversBulkData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1263–1266

```
1265 Возвращает GetBulkDataPayload(PredictiveSolversBulkData)
```

<a id="sym-480642"></a>

## UMetaHumanIdentityFace::HasPredictiveSolvers

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1268 · function

```
bool UMetaHumanIdentityFace::HasPredictiveSolvers() const
```

Возвращает результат PredictiveSolversBulkData.HasPayloadData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1268–1271

```
1270 Возвращает PredictiveSolversBulkData.HasPayloadData()
```

<a id="sym-480643"></a>

## UMetaHumanIdentityFace::ClearPredictiveSolvers

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1273 · function

```
void UMetaHumanIdentityFace::ClearPredictiveSolvers()
```

Передаёт управление PredictiveSolversBulkData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1273–1276

```
1275 Вызывает PredictiveSolversBulkData.Reset()
```

<a id="sym-480644"></a>

## UMetaHumanIdentityFace::SetPredictiveWithoutTeethSolver

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1278 · function

```
void UMetaHumanIdentityFace::SetPredictiveWithoutTeethSolver(TConstArrayView<uint8> InPredictiveWithoutTeethSolver)
```

Передаёт управление SetBulkDataPayload с аргументами PredictiveWithoutTeethSolverBulkData, InPredictiveWithoutTeethSolver. Сам вызов записан как отдельная инструкция.

AST · строки 1278–1281

```
1280 Вызывает SetBulkDataPayload(PredictiveWithoutTeethSolverBulkData, InPredictiveWithoutTeethSolver)
```

<a id="sym-480645"></a>

## UMetaHumanIdentityFace::GetPredictiveWithoutTeethSolver

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1283 · function

```
TArray<uint8> UMetaHumanIdentityFace::GetPredictiveWithoutTeethSolver() const
```

Возвращает результат GetBulkDataPayload с аргументами PredictiveWithoutTeethSolverBulkData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1283–1286

```
1285 Возвращает GetBulkDataPayload(PredictiveWithoutTeethSolverBulkData)
```

<a id="sym-480646"></a>

## UMetaHumanIdentityFace::HasPredictiveWithoutTeethSolver

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1288 · function

```
bool UMetaHumanIdentityFace::HasPredictiveWithoutTeethSolver() const
```

Возвращает результат PredictiveWithoutTeethSolverBulkData.HasPayloadData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1288–1291

```
1290 Возвращает PredictiveWithoutTeethSolverBulkData.HasPayloadData()
```

<a id="sym-480647"></a>

## UMetaHumanIdentityFace::ClearPredictiveWithoutTeethSolver

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1293 · function

```
void UMetaHumanIdentityFace::ClearPredictiveWithoutTeethSolver()
```

Передаёт управление PredictiveWithoutTeethSolverBulkData.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1293–1296

```
1295 Вызывает PredictiveWithoutTeethSolverBulkData.Reset()
```

<a id="sym-480648"></a>

## UMetaHumanIdentityFace::UpdateSourceData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1301 · function

```
void UMetaHumanIdentityFace::UpdateSourceData(USkeletalMesh * SkelMesh,IDNAReader * DNAReader,FDNAToSkelMeshMap * DNAToSkelMeshMap)
```

AST · строки 1301–1419

```
1303 Объявляет — FSkeletalMeshModel* ImportedModel = SkelMesh->GetImportedModel();
1304 Объявляет — const int32 LODCount = ImportedModel->LODModels.Num();
1305 Объявляет — const TArray<FTransform>& RawBonePose = SkelMesh->GetRefSkeleton().GetRawRefBonePose();
1306 Цикл — for (int32 LODIndex = 0; LODIndex < LODCount; LODIndex++)
1309   Объявляет — FString PointsBefore;
1310   Объявляет — FString PointsAfter;
1311   Объявляет — const FSkeletalMeshLODModel& LODModel = ImportedModel->LODModels[LODIndex];
1313   Объявляет — FMeshDescription* MeshDescription = SkelMesh->GetMeshDescription(LODIndex);
1314   Объявляет — FSkeletalMeshImportData ImportData = FSkeletalMeshImportData::CreateFromMeshDescription(*MeshDescription);
1316   Объявляет — const int32 LODMeshVtxCount = LODModel.MeshToImportVertexMap.Num();
1317   Объявляет — TArray<FSoftSkinVertex> LODVertices;
1318   Вызывает LODModel.GetVertices(LODVertices)
1320   Объявляет — TArray<SkeletalMeshImportData::FRawBoneInfluence> NewInfluences;
1321   Объявляет — TArray<bool> HasOverlappingVertices;
1322   Вызывает HasOverlappingVertices.AddZeroed(LODMeshVtxCount)
1323   Цикл — for (int32 LODMeshVtxIndex = 0; LODMeshVtxIndex < LODMeshVtxCount; LODMeshVtxIndex++)
1326     Объявляет — int32 FbxVertexIndex = LODModel.MeshToImportVertexMap[LODMeshVtxIndex];
1327     Если (!HasOverlappingVertices[FbxVertexIndex])
1329       Записывает в HasOverlappingVertices[FbxVertexIndex] значение true
1330       Если (FbxVertexIndex <= LODModel.MaxImportVertex)
1332         Записывает в ImportData.Points[FbxVertexIndex] значение LODVertices[LODMeshVtxIndex].Position
1336       Объявляет — int32 SectionIdx;
1337       Объявляет — int32 VertexIdx;
1338       Вызывает LODModel.GetSectionFromVertexIndex(LODMeshVtxIndex, SectionIdx, VertexIdx)
1339       Если (LODModel.Sections[SectionIdx].SoftVertices[VertexIdx].Color.B != 0)
1341         Объявляет — int32 DNAMeshIndex = DNAToSkelMeshMap->ImportVtxToDNAMeshIndex[LODIndex][LODMeshVtxIndex];
1342         Объявляет — int32 DNAVertexIndex = DNAToSkelMeshMap->ImportVtxToDNAVtxIndex[LODIndex][LODMeshVtxIndex];
1344         Если (DNAVertexIndex >= 0)
1346           Объявляет — TArrayView<const float> DNASkinWeights = DNAReader->GetSkinWeightsValues(DNAMeshIndex, DNAVertexIndex);
1347           Объявляет — TArrayView<const uint16> DNASkinJoints = DNAReader->GetSkinWeightsJointIndices(DNAMeshIndex, DNAVertexIndex);
1348           Объявляет — uint16 SkinJointNum = DNASkinJoints.Num();
1349           Цикл — for (uint16 InfluenceIndex = 0; InfluenceIndex < SkinJointNum; ++InfluenceIndex)
1351             Объявляет — float InfluenceWeight = DNASkinWeights[InfluenceIndex];
1352             Объявляет — int32 UpdatedBoneId = DNAToSkelMeshMap->GetUEBoneIndex(DNASkinJoints[InfluenceIndex]);
1354             Объявляет — SkeletalMeshImportData::FRawBoneInfluence Influence;
1355             Записывает в Influence.VertexIndex значение FbxVertexIndex
1356             Записывает в Influence.BoneIndex значение UpdatedBoneId
1357             Записывает в Influence.Weight значение InfluenceWeight
1358             Вызывает NewInfluences.Add(Influence)
1360           Вызывает ImportData.Influences.RemoveAll([FbxVertexIndex](const SkeletalMeshImportData::FRawBoneInfluence& BoneInfluence) { return FbxVertexIndex == BoneInfluence.VertexIndex; })
1365   Вызывает ImportData.Influences.Append(NewInfluences)
1367   Вызывает FLODUtilities::ProcessImportMeshInfluences(ImportData.Wedges.Num(), ImportData.Influences, SkelMesh->GetPathName())
1370   Объявляет — const int32 JointCount = LODModel.RequiredBones.Num();
1371   Если (ImportData.RefBonesBinary.Num() == JointCount)
1373     Цикл — for (int32 JointIndex = 0; JointIndex < JointCount; JointIndex++)
1375       Объявляет — const int32 OriginalBoneIndex = LODModel.RequiredBones[JointIndex];
1376       Объявляет — const FTransform& UpdatedTransform = FTransform(RawBonePose[OriginalBoneIndex]);
1377       Записывает в ImportData.RefBonesBinary[OriginalBoneIndex].BonePos.Transform значение FTransform3f(UpdatedTransform)
1382   Объявляет — const int32 MorphTargetCount = SkelMesh->GetMorphTargets().Num();
1383   Вызывает ImportData.MorphTargetModifiedPoints.Empty(MorphTargetCount)
1384   Вызывает ImportData.MorphTargetNames.Empty(MorphTargetCount)
1385   Вызывает ImportData.MorphTargets.Empty(MorphTargetCount)
1386   Если (LODIndex == 0)
1389     Цикл — for (int32 MorphIndex = 0; MorphIndex < MorphTargetCount; MorphIndex++)
1391       Объявляет — UMorphTarget* MorphTarget = SkelMesh->GetMorphTargets()[MorphIndex];
1393       Вызывает ImportData.MorphTargetNames.Add(MorphTarget->GetName())
1394       Объявляет — FSkeletalMeshImportData MorphTargetImportDeltas;
1395       Объявляет — FMorphTargetLODModel& MorphLODModel = MorphTarget->GetMorphLODModels()[LODIndex];
1398       Объявляет — int32 NumDeltas = MorphLODModel.Vertices.Num();
1399       Вызывает MorphTargetImportDeltas.Points.Reserve(NumDeltas)
1400       Объявляет — TSet<uint32> MorphTargetImportVertices;
1401       Вызывает MorphTargetImportVertices.Reserve(NumDeltas)
1403       Объявляет — FMorphTargetDelta* Deltas = MorphLODModel.Vertices.GetData();
1404       Цикл — for (int32 DeltaIndex = 0; DeltaIndex < NumDeltas; DeltaIndex++)
1406         Объявляет — const uint32 SourceIndex = LODModel.MeshToImportVertexMap[Deltas[DeltaIndex].SourceIdx];
1407         Вызывает MorphTargetImportDeltas.Points.Add(ImportData.Points[SourceIndex] + Deltas[DeltaIndex].PositionDelta)
1408         Вызывает MorphTargetImportVertices.Add(SourceIndex)
1410       Вызывает ImportData.MorphTargetModifiedPoints.Add(MorphTargetImportVertices)
1411       Вызывает ImportData.MorphTargets.Add(MorphTargetImportDeltas)
1416   Вызывает ImportData.GetMeshDescription(SkelMesh, &SkelMesh->GetLODInfo(LODIndex)->BuildSettings, *MeshDescription)
1417   Вызывает SkelMesh->CommitMeshDescription(LODIndex)
```

<a id="sym-480649"></a>

## UMetaHumanIdentityFace::UpdateSourceData::__anon2e270e770402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1360 · function

```
UMetaHumanIdentityFace::UpdateSourceData::__anon2e270e770402(const SkeletalMeshImportData::FRawBoneInfluence& BoneInfluence)
```

Лямбда AST · строки 1360–1360

```
1360 Захват лямбды — [FbxVertexIndex]
1360 Возвращает FbxVertexIndex == BoneInfluence.VertexIndex
```

<a id="sym-480650"></a>

## UMetaHumanIdentityFace::SetHeadAlignmentForPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1423 · function

```
void UMetaHumanIdentityFace::SetHeadAlignmentForPose(UMetaHumanIdentityPose * InPose,TConstArrayView<FMatrix44f> InStackedTransforms,TConstArrayView<float> InStackedScales)
```

AST · строки 1423–1450

```
1425 Вызывает check(InStackedTransforms.Num() == InStackedScales.Num())
1427 Если (InPose != nullptr)
1429   Цикл — for (int32 TransformIndex = 0; TransformIndex < InStackedTransforms.Num(); ++TransformIndex)
1431     Объявляет — FMatrix44f TransformMatrix = InStackedTransforms[TransformIndex];
1432     Объявляет — FTransform HeadTransform{ FMatrix{ TransformMatrix } };
1433     Вызывает FOpenCVHelperLocal::ConvertOpenCVToUnreal(HeadTransform)
1435     Вызывает HeadTransform.SetScale3D(FVector(InStackedScales[TransformIndex]))
1436     Вызывает HeadTransform.SetTranslation(HeadTransform.GetTranslation() * HeadTransform.GetScale3D())
1438     Если (InPose->GetCaptureData()->IsA<UFootageCaptureData>())
1441       Вызывает InPose->SetHeadAlignment(HeadTransform, TransformIndex)
1443     Иначе
1446       Вызывает InPose->SetHeadAlignment(HeadTransform)
```

<a id="sym-480651"></a>

## UMetaHumanIdentityFace::UpdateCaptureDataConfigName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1452 · function

```
void UMetaHumanIdentityFace::UpdateCaptureDataConfigName()
```

AST · строки 1452–1458

```
1454 Перебор — for (TObjectPtr<UMetaHumanIdentityPose> Pose : Poses)
1456   Вызывает Pose->UpdateCaptureDataConfigName()
```

<a id="sym-480652"></a>

## UMetaHumanIdentityFace::ApplyDNAToRigComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1462 · function

```
void UMetaHumanIdentityFace::ApplyDNAToRigComponent(TSharedPtr<class IDNAReader> InDNAReader,bool bInUpdateBlendShapes,bool bInUpdateSkinWeights)
```

AST · строки 1462–1535

```
1464 Если (RigComponent != nullptr && RigComponent->GetSkeletalMeshAsset() != nullptr && RigComponent->GetSkeletalMeshAsset()->GetSkeleton() != nullptr)
1466   Объявляет — double ApplyDNADuration = 0.0;
1467   Объявляет — FDurationTimer Timer{ ApplyDNADuration };
1469   Вызывает RigComponent->Modify()
1474   Объявляет — FDNAToSkelMeshMap* DNAToSkelMeshMap = USkelMeshDNAUtils::CreateMapForUpdatingNeutralMesh(InDNAReader.Get(), RigComponent->GetSkeletalMeshAsset());
1481   Вызывает DNAToSkelMeshMap->MapJoints(InDNAReader.Get())
1482   Вызывает DNAToSkelMeshMap->MapMorphTargets(InDNAReader.Get())
1485   Вызывает FInterchangeDnaModule::GetModule().CreateAndAttachDNAToSkeletalMesh( RigComponent->GetSkeletalMeshAsset(), InDNAReader)
1489   Вызывает UpdateJoints(RigComponent->GetSkeletalMeshAsset(), InDNAReader.Get(), DNAToSkelMeshMap)
1490   Вызывает USkelMeshDNAUtils::UpdateBaseMesh(RigComponent->GetSkeletalMeshAsset(), InDNAReader.Get(), DNAToSkelMeshMap, ELodUpdateOption::All)
1492   Если (!bInUpdateBlendShapes)
1494     Вызывает USkelMeshDNAUtils::RebuildRenderData_VertexPosition(RigComponent->GetSkeletalMeshAsset())
1497   Если (bInUpdateSkinWeights)
1499     Вызывает USkelMeshDNAUtils::UpdateSkinWeights(RigComponent->GetSkeletalMeshAsset(), InDNAReader.Get(), DNAToSkelMeshMap, ELodUpdateOption::All)
1502   Если (bInUpdateBlendShapes)
1505     Вызывает USkelMeshDNAUtils::UpdateMorphTargets(RigComponent->GetSkeletalMeshAsset(), InDNAReader.Get(), DNAToSkelMeshMap, ELodUpdateOption::All)
1506     Вызывает USkelMeshDNAUtils::RebuildRenderData(RigComponent->GetSkeletalMeshAsset())
1509   Вызывает UMetaHumanIdentityFace::UpdateSourceData(RigComponent->GetSkeletalMeshAsset(), InDNAReader.Get(), DNAToSkelMeshMap)
1512   Вызывает RigComponent->GetSkeletalMeshAsset()->Modify()
1515   Объявляет — FSkeletalMeshModel* SkelMeshModel = RigComponent->GetSkeletalMeshAsset()->GetImportedModel();
1516   Объявляет — TArray<FSoftSkinVertex> SkelMeshVertices;
1517   Вызывает SkelMeshModel->LODModels[0].GetVertices(SkelMeshVertices)
1518   Объявляет — TArray<FVector> Points;
1519   Вызывает Algo::Transform(SkelMeshVertices, Points, [](const FSoftSkinVertex& SkelMeshVertex) { return FVector(SkelMeshVertex.Position.X, SkelMeshVertex.Position.Y, SkelMeshVertex.Position.Z); })
1523   Вызывает RigComponent->GetSkeletalMeshAsset()->SetImportedBounds(FBoxSphereBounds{ FBox{ Points } })
1524   Вызывает RigComponent->GetSkeletalMeshAsset()->ValidateBoundsExtension()
1525   Вызывает RigComponent->UpdateBounds()
1527   Вызывает UpdateRigTransform()
1529   Вызывает RigComponent->GetSkeletalMeshAsset()->MarkPackageDirty()
1530   Вызывает RigComponent->GetSkeletalMeshAsset()->PostEditChange()
1532   Вызывает Timer.Stop()
1533   Вызывает UE_LOGF(LogMetaHumanIdentity, Display, "Apply DNA To Rig took %lf seconds", ApplyDNADuration)
```

<a id="sym-480653"></a>

## UMetaHumanIdentityFace::ApplyDNAToRigComponent::__anon2e270e770502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1520 · function

```
UMetaHumanIdentityFace::ApplyDNAToRigComponent::__anon2e270e770502(const FSoftSkinVertex& SkelMeshVertex)
```

Лямбда AST · строки 1520–1522

```
1519 Захват лямбды — []
1521 Возвращает FVector(SkelMeshVertex.Position.X, SkelMeshVertex.Position.Y, SkelMeshVertex.Position.Z)
```

<a id="sym-480654"></a>

## UMetaHumanIdentityFace::ApplyDNAToRig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1537 · function

```
EIdentityErrorCode UMetaHumanIdentityFace::ApplyDNAToRig(TSharedPtr<class IDNAReader> InDNAReader,bool bInUpdateBlendShapes,bool bInUpdateSkinWeights)
```

AST · строки 1537–1557

```
1539 Если (InDNAReader == nullptr)
1541   Возвращает EIdentityErrorCode::InvalidDNA
1545 Вызывает ClearDNABuffer()
1546 Вызывает ClearRawDeltaDNABuffer()
1547 Вызывает ClearCombinedDNABuffer()
1550 Записывает в bIsAutoRigged значение true
1552 Объявляет — TArray<uint8> RawDNABuffer;
1553 Вызывает SaveDNAToBuffer(InDNAReader.Get(), EDNADataLayer::All, RawDNABuffer)
1554 Вызывает SetDNABuffer(MoveTemp(RawDNABuffer))
1556 Возвращает Finalize()
```

<a id="sym-480655"></a>

## UMetaHumanIdentityFace::GetPredictiveSolversTaskConfig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1559 · function

```
bool UMetaHumanIdentityFace::GetPredictiveSolversTaskConfig(FPredictiveSolversTaskConfig & OutConfig) const
```

AST · строки 1559–1598

```
1561 Объявляет — UCaptureData* CaptureData = nullptr;
1563 Объявляет — UMetaHumanIdentityPose* NeutralPose = FindPoseByType(EIdentityPoseType::Neutral);
1564 Если (NeutralPose)
1566   Записывает в CaptureData значение NeutralPose->GetCaptureData()
1569 Объявляет — FString ConfigurationJson = DefaultSolver->FaceAnimationSolver->GetSolverConfigData(CaptureData);
1570 Объявляет — FString TemplateDescriptionJson = DefaultSolver->FaceAnimationSolver->GetSolverTemplateData(CaptureData);
1572 Объявляет — TSharedPtr<IDNAReader> DNAReader = USkelMeshDNAUtils::GetDNAReader(RigComponent->GetSkeletalMeshAsset());
1574 Если (!DNAReader.IsValid())
1576   Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Face Skeletal Mesh doesn't have DNA asset attached.")
1577   Возвращает false
1580 Записывает в OutConfig значение {}
1581 Записывает в OutConfig.TemplateDescriptionJson значение TemplateDescriptionJson
1582 Записывает в OutConfig.ConfigurationJson значение ConfigurationJson
1583 Записывает в OutConfig.DNAReader значение DNAReader
1584 Записывает в OutConfig.bTrainPreviewSolvers значение CVarTrainPreviewSolvers.GetValueOnAnyThread()
1586 Если (DefaultSolver->PredictiveSolver)
1588   Записывает в OutConfig.PredictiveSolverTrainingData значение DefaultSolver->PredictiveSolver->GetPredictiveTrainingData()
1589   Записывает в OutConfig.PredictiveSolverGlobalTeethTrainingData значение DefaultSolver->PredictiveSolver->GetPredictiveGlobalTeethTrainingData()
1591 Иначе
1593   Вызывает UE_LOG(LogMetaHumanIdentity, Warning, TEXT("PredictiveSolver not available. Skipping predictive solver training data."))
1594   Возвращает false
1597 Возвращает true
```

<a id="sym-480656"></a>

## UMetaHumanIdentityFace::RunPredictiveSolverTraining

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1600 · function

```
bool UMetaHumanIdentityFace::RunPredictiveSolverTraining()
```

AST · строки 1600–1625

```
1602 Если (!IModularFeatures::Get().IsModularFeatureAvailable(IPredictiveSolverInterface::GetModularFeatureName()))
1604   Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Unable to prepare Identity for Performance. Please make sure Depth Processing plugin is enabled. (Available on Fab)")
1605   Возвращает false
1608 Объявляет — FPredictiveSolversTaskConfig Config;
1610 Если (GetPredictiveSolversTaskConfig(Config))
1612   Объявляет — TUniquePtr<FPredictiveSolversTask> Task = MakeUnique<FPredictiveSolversTask>(Config);
1613   Объявляет — FPredictiveSolversResult Result = Task->StartSync();
1615   Если (Result.bSuccess)
1617     Вызывает SetPredictiveSolvers(Result.PredictiveSolvers)
1618     Вызывает SetPredictiveWithoutTeethSolver(Result.PredictiveWithoutTeethSolver)
1620     Возвращает true
1624 Возвращает false
```

<a id="sym-480657"></a>

## UMetaHumanIdentityFace::RunAsyncPredictiveSolverTraining

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1627 · function

```
bool UMetaHumanIdentityFace::RunAsyncPredictiveSolverTraining(FOnPredictiveSolversProgress InOnProgressCallback,FOnPredictiveSolversCompleted InOnCompletedCallback)
```

AST · строки 1627–1656

```
1629 Объявляет — FPredictiveSolversTaskConfig Config;
1631 Если (CurrentPredictiveSolversTask == nullptr && GetPredictiveSolversTaskConfig(Config))
1633   Записывает в CurrentPredictiveSolversTask значение FPredictiveSolversTaskManager::Get().New(Config)
1635   Если (CurrentPredictiveSolversTask)
1637     Объявляет — FOnPredictiveSolversCompleted OnCompletedWrapper;
1638     Вызывает OnCompletedWrapper.BindLambda([this, InOnCompletedCallback](FPredictiveSolversResult Result) { InOnCompletedCallback.ExecuteIfBound(MoveTemp(Result)); // Be sure to dequeue and nullify solver task FPredictiveSolversTaskManager::Get().Remove(CurrentPredictiveSolversTask); })
1646     Записывает в CurrentPredictiveSolversTask->OnCompletedCallback() значение OnCompletedWrapper
1647     Записывает в CurrentPredictiveSolversTask->OnProgressCallback() значение InOnProgressCallback
1649     Вызывает CurrentPredictiveSolversTask->StartAsync()
1651     Возвращает true
1655 Возвращает false
```

<a id="sym-480658"></a>

## UMetaHumanIdentityFace::RunAsyncPredictiveSolverTraining::__anon2e270e770602

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1639 · function

```
UMetaHumanIdentityFace::RunAsyncPredictiveSolverTraining::__anon2e270e770602(FPredictiveSolversResult Result)
```

Лямбда AST · строки 1639–1644

```
1638 Захват лямбды — [this, InOnCompletedCallback]
1640 Вызывает InOnCompletedCallback.ExecuteIfBound(MoveTemp(Result))
1643 Вызывает FPredictiveSolversTaskManager::Get().Remove(CurrentPredictiveSolversTask)
```

<a id="sym-480659"></a>

## UMetaHumanIdentityFace::IsAsyncPredictiveSolverTrainingActive

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1658 · function

```
bool UMetaHumanIdentityFace::IsAsyncPredictiveSolverTrainingActive() const
```

AST · строки 1658–1661

```
1660 Возвращает CurrentPredictiveSolversTask && !CurrentPredictiveSolversTask->IsDone() && !CurrentPredictiveSolversTask->WasCancelled()
```

<a id="sym-480660"></a>

## UMetaHumanIdentityFace::IsAsyncPredictiveSolverTrainingCancelling

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1663 · function

```
bool UMetaHumanIdentityFace::IsAsyncPredictiveSolverTrainingCancelling() const
```

AST · строки 1663–1666

```
1665 Возвращает CurrentPredictiveSolversTask && CurrentPredictiveSolversTask->WasCancelled()
```

<a id="sym-480661"></a>

## UMetaHumanIdentityFace::CancelAsyncPredictiveSolverTraining

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1668 · function

```
void UMetaHumanIdentityFace::CancelAsyncPredictiveSolverTraining()
```

AST · строки 1668–1674

```
1670 Если (IsAsyncPredictiveSolverTrainingActive())
1672   Вызывает CurrentPredictiveSolversTask->Cancel()
```

<a id="sym-480662"></a>

## UMetaHumanIdentityFace::PollAsyncPredictiveSolverTrainingProgress

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1676 · function

```
bool UMetaHumanIdentityFace::PollAsyncPredictiveSolverTrainingProgress(float & OutProgress)
```

AST · строки 1676–1684

```
1678 Если (IsAsyncPredictiveSolverTrainingActive())
1680   Возвращает CurrentPredictiveSolversTask->PollProgress(OutProgress)
1683 Возвращает false
```

<a id="sym-480663"></a>

## UMetaHumanIdentityFace::LoadDefaultFaceFittingSolvers

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1688 · function

```
void UMetaHumanIdentityFace::LoadDefaultFaceFittingSolvers()
```

AST с фрагментами · строки 1688–1721

```
1690 Если (DefaultSolver == nullptr)
1692   Объявляет — static constexpr const TCHAR* GenericSolverPath = TEXT("/" UE_PLUGIN_NAME "/MeshFitting/GenericFaceFittingSolver.GenericFaceFittingSolver");
1693   Если (UMetaHumanFaceFittingSolver* Solver = LoadObject<UMetaHumanFaceFittingSolver>(GetTransientPackage(), GenericSolverPath))
1695     Записывает в DefaultSolver значение Solver
1699 Если (DefaultSolver != nullptr && !DefaultSolver->FaceAnimationSolver)
1701   Вызывает DefaultSolver->LoadFaceFittingSolvers()
1704 Если (IModularFeatures::Get().IsModularFeatureAvailable(IPredictiveSolverInterface::GetModularFeatureName()))
1706   Если (DefaultSolver != nullptr && !DefaultSolver->PredictiveSolver)
1708     Вызывает DefaultSolver->LoadPredictiveSolver()
1714   Если (!DefaultSolver->PredictiveSolver)
1716     Вызывает UE_LOG(LogMetaHumanIdentity, Warning, TEXT("PredictiveSolver not available. Predictive solver training will be unavailable."))
1720 Вызывает check(DefaultSolver->FaceAnimationSolver)
```

<a id="sym-480664"></a>

## UMetaHumanIdentityFace::Initialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1723 · function

```
void UMetaHumanIdentityFace::Initialize()
```

AST · строки 1723–1739

```
1725 Ветка препроцессора — #if WITH_EDITOR
1727   Если (TemplateMeshComponent != nullptr && TemplateMeshComponent->HeadMeshComponent->GetDynamicMesh()->IsEmpty())
1729     Вызывает TemplateMeshComponent->LoadMeshAssets()
1732   Объявляет — const EIdentityErrorCode Initialized = InitializeRig();
1733   Если (Initialized != EIdentityErrorCode::None)
1735     Вызывает UMetaHumanIdentity::HandleError(Initialized)
1736     Завершает вызов без значения
```

<a id="sym-480665"></a>

## UMetaHumanIdentityFace::GetTemplateMeshInitialTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1741 · function

```
FTransform UMetaHumanIdentityFace::GetTemplateMeshInitialTransform() const
```

AST · строки 1741–1758

```
1752 Возвращает FTransform ( FRotator(0.0, 90.0, 0.0), FVector(85.0, 0.0, -141.922768), FVector::OneVector )
```

<a id="sym-480666"></a>

## UMetaHumanIdentityFace::CopyMeshVerticesFromExistingMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1765 · function

```
void UMetaHumanIdentityFace::CopyMeshVerticesFromExistingMesh(UCaptureData * CaptureData)
```

AST · строки 1765–1831

```
1767 Если (UMeshCaptureData* MeshCaptureData = Cast<UMeshCaptureData>(CaptureData))
1769   Объявляет — FMeshDescription* MeshDescriptionX = nullptr;
1770   Объявляет — UDynamicMesh* ConformalMesh = TemplateMeshComponent->GetPoseHeadMesh(EIdentityPoseType::Neutral);
1771   Объявляет — UE::Geometry::FDynamicMesh3& ConformalMeshRef = ConformalMesh->GetMeshRef();
1772   Объявляет — TArray<FVector3f> TemplateVertices;
1774   Если (USkeletalMesh* SkelMesh = Cast<USkeletalMesh>(MeshCaptureData->TargetMesh))
1776     Если (TSharedPtr<IDNAReader> ArchetypeDnaReader = UMetaHumanIdentityFace::GetPluginArchetypeDNAReader())
1778       Объявляет — FDNAToSkelMeshMap* DNAToSkelMeshMap = USkelMeshDNAUtils::CreateMapForUpdatingNeutralMesh(ArchetypeDnaReader.Get(), SkelMesh);
1779       Вызывает TemplateVertices.AddUninitialized(DNAToSkelMeshMap->ImportDNAVtxToUEVtxIndex[Template2MHLODIndex][Template2MHHeadMeshIndex].Num())
1780       Объявляет — const FSkeletalMeshLODModel& LODModel = SkelMesh->GetImportedModel()->LODModels[Template2MHLODIndex];
1782       Перебор — for (const FSkelMeshSection& Section : LODModel.Sections)
1784         Объявляет — const int32& DNAMeshIndex = DNAToSkelMeshMap->ImportVtxToDNAMeshIndex[Template2MHLODIndex][Section.GetVertexBufferIndex()];
1785         Если (DNAMeshIndex == Template2MHHeadMeshIndex)
1787           Объявляет — const int32 NumSoftVertices = Section.GetNumVertices();
1788           Объявляет — int32 VertexBufferIndex = Section.GetVertexBufferIndex();
1789           Цикл — for (int32 VertexIndex = 0; VertexIndex < NumSoftVertices; VertexIndex++)
1791             Объявляет — const int32& DNAVertexIndex = DNAToSkelMeshMap->ImportVtxToDNAVtxIndex[Template2MHLODIndex][VertexBufferIndex++];
1793             Если (DNAVertexIndex >= 0)
1795               Объявляет — const FSoftSkinVertex& Vertex = Section.SoftVertices[VertexIndex];
1796               Записывает в TemplateVertices[DNAVertexIndex] значение Vertex.Position
1802       Вызывает TemplateMeshComponent->SetPoseHeadMeshVertices(EIdentityPoseType::Neutral, TemplateVertices, ETemplateVertexConversion::None)
1803       Вызывает TemplateMeshComponent->SetTeethMeshVisibility(false)
1804       Вызывает TemplateMeshComponent->SetEyeMeshesVisibility(false)
1805       Вызывает SetTemplateMeshTransform(GetTemplateMeshInitialTransform())
1806       Записывает в bIsConformed значение true
1809   Иначе
1809     Если (UStaticMesh* StaticMesh = Cast<UStaticMesh>(MeshCaptureData->TargetMesh))
1811       Объявляет — FDynamicMesh3 NewMesh;
1812       Объявляет — FMeshDescriptionToDynamicMesh DynamicMeshConverter;
1813       Вызывает DynamicMeshConverter.Convert(StaticMesh->GetMeshDescription(Template2MHHeadMeshIndex), NewMesh)
1814       Если (ConformalMeshRef.VertexCount() == NewMesh.VertexCount())
1816         Перебор — for (FVector3d Vert : NewMesh.VerticesItr())
1818           Вызывает TemplateVertices.Add((FVector3f)Vert)
1821         Вызывает TemplateMeshComponent->SetPoseHeadMeshVertices(EIdentityPoseType::Neutral, TemplateVertices, ETemplateVertexConversion::None)
1822         Вызывает ResetTemplateMeshTransform()
1823         Записывает в bIsConformed значение true
1825       Иначе
1827         Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Mismatch in number of vertices when setting mesh for neutral pose. %d vertices provided but %d are expected", NewMesh.VertexCount(), ConformalMeshRef.VertexCount())
```

<a id="sym-480667"></a>

## UMetaHumanIdentityFace::TargetTemplateCompatibilityAsString

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1833 · function

```
FString UMetaHumanIdentityFace::TargetTemplateCompatibilityAsString(ETargetTemplateCompatibility InCompatibility)
```

AST · строки 1833–1836

```
1835 Возвращает StaticEnum<ETargetTemplateCompatibility>()->GetDisplayNameTextByValue(static_cast<int64>(InCompatibility)).ToString()
```

<a id="sym-480668"></a>

## UMetaHumanIdentityFace::CheckTargetTemplateMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1838 · function

```
ETargetTemplateCompatibility UMetaHumanIdentityFace::CheckTargetTemplateMesh(const UObject * InAsset)
```

AST · строки 1838–1952

```
1840 Если (!InAsset->IsA<USkeletalMesh>() && !InAsset->IsA<UStaticMesh>())
1842   Возвращает ETargetTemplateCompatibility::InvalidInputMesh
1845 Объявляет — TSharedPtr<IDNAReader> ArchetypeDnaReader = UMetaHumanIdentityFace::GetPluginArchetypeDNAReader();
1846 Если (!ArchetypeDnaReader.IsValid())
1848   Возвращает ETargetTemplateCompatibility::InvalidArchetype
1851 Объявляет — int32 ExpectedVertexCount = ArchetypeDnaReader->GetVertexPositionCount(Template2MHLODIndex);
1853 Объявляет — auto HasDegenerateTriangles = [](const FMeshDescription* InMeshDescription) -> bool { if (!InMeshDescription) { return false; } const FStaticMeshConstAttributes Attributes(*InMeshDescription); TVertexAttributesConstRef<FVector3f> VertexPositions = Attributes.GetVertexPositions(); for (const FTriangleID TriangleID : InMeshDescription->Triangles().GetElementIDs()) { TConstArrayView<FVertexID> TriVerts = InMeshDescription->GetTriangleVertices(TriangleID); const float Area = UE::Geometry::VectorUtil::Area<float>( VertexPositions[TriVerts[0]], VertexPositions[TriVerts[1]], VertexPositions[TriVerts[2]]); if (FMath::IsNearlyZero(Area, FMathf::ZeroTolerance)) { return true; } } return false; };
1876 Объявляет — bool bHasDegenerateTriangles = false;
1879 Если (const USkeletalMesh* SkelMesh = Cast<const USkeletalMesh>(InAsset))
1881   Если (!SkelMesh->HasMeshDescription(Template2MHLODIndex))
1883     Возвращает ETargetTemplateCompatibility::MissingLOD
1886   Объявляет — const FMeshDescription* MeshDescription = SkelMesh->GetMeshDescription(Template2MHLODIndex);
1887   Объявляет — const FSkeletalMeshConstAttributes MeshAttributes(*MeshDescription);
1889   Если (MeshAttributes.HasSourceGeometryParts())
1891     Если (Template2MHHeadMeshIndex >= MeshAttributes.GetNumSourceGeometryParts())
1893       Возвращает ETargetTemplateCompatibility::MissingMeshInfo
1896     Объявляет — const TArrayView<const int32> GeometryPartInfo = MeshAttributes.GetSourceGeometryPartVertexOffsetAndCounts().Get(Template2MHHeadMeshIndex);
1897     Объявляет — const int32 VertexOffset = GeometryPartInfo[0];
1898     Объявляет — const int32 VertexCount = GeometryPartInfo[1];
1900     Если (VertexCount != ExpectedVertexCount)
1902       Возвращает ETargetTemplateCompatibility::MismatchNumVertices
1905     Если (VertexOffset != 0)
1907       Возвращает ETargetTemplateCompatibility::MismatchStartImportedVertex
1910   Иначе
1913     Объявляет — TArrayView<const unsigned short> MeshIndices = ArchetypeDnaReader->GetMeshIndicesForLOD(Template2MHLODIndex);
1914     Объявляет — int32 LODVertCount = 0;
1915     Записывает в ExpectedVertexCount значение MeshDescription->Vertices().Num()
1917     Перебор — for (const unsigned short& Index : MeshIndices)
1919       Обновляет LODVertCount операцией += с ArchetypeDnaReader->GetVertexPositionCount(Index)
1922     Если (ExpectedVertexCount != LODVertCount)
1924       Возвращает ETargetTemplateCompatibility::MismatchNumVertices
1928   Записывает в bHasDegenerateTriangles значение HasDegenerateTriangles(MeshDescription)
1930 Иначе
1930   Если (const UStaticMesh* StaticMesh = Cast<const UStaticMesh>(InAsset))
1932     Объявляет — const FMeshDescription* MeshDescription = StaticMesh->GetMeshDescription(Template2MHHeadMeshIndex);
1934     Объявляет — FDynamicMesh3 ImportedMesh;
1935     Объявляет — FMeshDescriptionToDynamicMesh DynamicMeshConverter;
1936     Вызывает DynamicMeshConverter.Convert(MeshDescription, ImportedMesh)
1938     Если (ExpectedVertexCount != ImportedMesh.VertexCount())
1940       Возвращает ETargetTemplateCompatibility::MismatchNumVertices
1943     Записывает в bHasDegenerateTriangles значение HasDegenerateTriangles(MeshDescription)
1946 Если (bHasDegenerateTriangles)
1948   Возвращает ETargetTemplateCompatibility::PotentialDegenerateTriangles
1951 Возвращает ETargetTemplateCompatibility::Valid
```

<a id="sym-480669"></a>

## UMetaHumanIdentityFace::CheckTargetTemplateMesh::__anon2e270e770702

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1854 · function

```
bool UMetaHumanIdentityFace::CheckTargetTemplateMesh::__anon2e270e770702(const FMeshDescription* InMeshDescription)
```

Лямбда AST · строки 1854–1874

```
1853 Захват лямбды — []
1855 Если (!InMeshDescription)
1857   Возвращает false
1859 Объявляет — const FStaticMeshConstAttributes Attributes(*InMeshDescription);
1860 Объявляет — TVertexAttributesConstRef<FVector3f> VertexPositions = Attributes.GetVertexPositions();
1861 Перебор — for (const FTriangleID TriangleID : InMeshDescription->Triangles().GetElementIDs())
1863   Объявляет — TConstArrayView<FVertexID> TriVerts = InMeshDescription->GetTriangleVertices(TriangleID);
1864   Объявляет — const float Area = UE::Geometry::VectorUtil::Area<float>( VertexPositions[TriVerts[0]], VertexPositions[TriVerts[1]], VertexPositions[TriVerts[2]]);
1868   Если (FMath::IsNearlyZero(Area, FMathf::ZeroTolerance))
1870     Возвращает true
1873 Возвращает false
```

<a id="sym-480670"></a>

## UMetaHumanIdentityFace::GetPluginArchetypeDNAReader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1954 · function

```
TSharedPtr<IDNAReader> UMetaHumanIdentityFace::GetPluginArchetypeDNAReader()
```

AST · строки 1954–1965

```
1956 Объявляет — TSharedPtr<IDNAReader> ArchetypeDnaReader = nullptr;
1957 Объявляет — const FString PathToDNA = FMetaHumanCommonDataUtils::GetFaceDNAFilesystemPath();
1958 Объявляет — TArray<uint8> DNADataAsBuffer;
1959 Если (FFileHelper::LoadFileToArray(DNADataAsBuffer, *PathToDNA))
1961   Записывает в ArchetypeDnaReader значение ReadDNAFromBuffer(&DNADataAsBuffer, EDNADataLayer::All)
1964 Возвращает ArchetypeDnaReader
```

<a id="sym-480671"></a>

## UMetaHumanIdentityFace::SetSkeletalMeshMaterials

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1967 · function

```
void UMetaHumanIdentityFace::SetSkeletalMeshMaterials(const TNotNull<USkeletalMesh * > InSkelMesh) const
```

AST · строки 1967–1994

```
1969 Объявляет — TArray<FSkeletalMaterial>& MeshMaterials = InSkelMesh->GetMaterials();
1970 Перебор — for (FSkeletalMaterial& Material : MeshMaterials)
1972   Объявляет — const FString Name = Material.MaterialSlotName.ToString();
1973   Если (Name.Contains("head"))
1975     Объявляет — UMaterialInterface* HeadMaterial = LoadObject<UMaterialInterface>(nullptr, TEXT("/MetaHuman/IdentityTemplate/M_MetaHumanIdentity_Head.M_MetaHumanIdentity_Head"));
1976     Записывает в Material.MaterialInterface значение HeadMaterial
1978   Иначе
1978     Если (Name.Contains("teeth"))
1980       Объявляет — UMaterialInterface* TeethMaterial = LoadObject<UMaterialInterface>(nullptr, TEXT("/MetaHuman/IdentityTemplate/M_MetaHumanIdentity_Teeth.M_MetaHumanIdentity_Teeth"));
1981       Записывает в Material.MaterialInterface значение TeethMaterial
1983     Иначе
1983       Если (Name.Contains("eyeLeft") || Name.Contains("eyeRight"))
1985         Объявляет — UMaterialInterface* EyeMaterial = LoadObject<UMaterialInterface>(nullptr, TEXT("/MetaHuman/IdentityTemplate/M_MetaHumanIdentity_Eye.M_MetaHumanIdentity_Eye"));
1986         Записывает в Material.MaterialInterface значение EyeMaterial
1988       Иначе
1990         Объявляет — UMaterialInterface* EmptyMaterial = LoadObject<UMaterialInterface>(nullptr, TEXT("/MetaHuman/IdentityTemplate/M_MetaHumanIdentity_Empty.M_MetaHumanIdentity_Empty"));
1991         Записывает в Material.MaterialInterface значение EmptyMaterial
```

<a id="sym-480672"></a>

## UMetaHumanIdentityFace::CreateFaceArchetypeSkelmesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 1996 · function

```
USkeletalMesh * UMetaHumanIdentityFace::CreateFaceArchetypeSkelmesh(const FString & InNewRigAssetName,const FString & InNewRigPath)
```

AST · строки 1996–2021

```
1998 Ветка препроцессора — #if WITH_EDITOR
1999   Объявляет — FInterchangeDnaModule& DNAImportModule = FInterchangeDnaModule::GetModule();
2000   Объявляет — FString FaceDNAPath = FMetaHumanCommonDataUtils::GetArchetypeDNAPath(EMetaHumanImportDNAType::Face);
2002   Объявляет — TArray<uint8> DNADataAsBuffer;
2003   Если (FFileHelper::LoadFileToArray(DNADataAsBuffer, *FaceDNAPath))
2005     Объявляет — TSharedPtr<IDNAReader> FaceDnaReader = ReadDNAFromBuffer(&DNADataAsBuffer, EDNADataLayer::All);
2006     Объявляет — USkeleton* FaceSkel = LoadObject<USkeleton>(nullptr, FMetaHumanCommonDataUtils::GetAnimatorPluginFaceSkeletonPath());
2007     Объявляет — FDNAConfig DNAConfig = FDNAConfig::Legacy(ECoordinateSystemTransformPolicy::Transform);
2009     Если (USkeletalMesh* SkelMeshAsset = DNAImportModule.ImportSync(InNewRigAssetName, InNewRigPath, FaceDnaReader, FaceSkel, DNAConfig))
2011       Вызывает DNAImportModule.CreateAndAttachDNAToSkeletalMesh(SkelMeshAsset, FaceDnaReader)
2012       Вызывает FMetaHumanCommonDataUtils::SetPostProcessAnimBP(SkelMeshAsset, FMetaHumanCommonDataUtils::GetAnimatorPluginFacePostProcessABPPath())
2013       Вызывает SetSkeletalMeshMaterials(SkelMeshAsset)
2014       Возвращает SkelMeshAsset
2020 Возвращает nullptr
```

<a id="sym-480673"></a>

## UMetaHumanIdentityFace::InitializeRig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2023 · function

```
EIdentityErrorCode UMetaHumanIdentityFace::InitializeRig()
```

AST с фрагментами · строки 2023–2103

```
2026 Если (!IsConformalRigValid())
2028   Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
2029   Объявляет — FString NewRigAssetName, NewRigPath;
2031   Объявляет — const FString SanitizedBasePackageName = UPackageTools::SanitizePackageName(GetOutermost()->GetName());
2032   Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(SanitizedBasePackageName);
2033   Объявляет — const FString BaseAssetNameWithPrefix = TEXT("SK_") + FPackageName::GetLongPackageAssetName(SanitizedBasePackageName);
2034   Объявляет — const FString SanitizedBaseAssetNameWithPrefix = ObjectTools::SanitizeObjectName(BaseAssetNameWithPrefix);
2036   Вызывает AssetTools.CreateUniqueAssetName(PackagePath / SanitizedBaseAssetNameWithPrefix, TEXT(""), NewRigPath, NewRigAssetName)
2037   Записывает в NewRigPath значение FPackageName::GetLongPackagePath(NewRigPath)
2039   Объявляет — USkeletalMesh* RigSkeletalMesh = CreateFaceArchetypeSkelmesh(NewRigAssetName, NewRigPath);
2040   Если (RigSkeletalMesh == nullptr || RigSkeletalMesh->GetSkeleton() == nullptr)
2042     Возвращает EIdentityErrorCode::CreateRigFromDNA
2047   Объявляет — TSoftObjectPtr<UObject> FaceboardControlRigAsset = FMetaHumanCommonDataUtils::GetDefaultControlRigFromRegistry(FMetaHumanCommonDataUtils::GetAnimatorPluginFaceControlRigPath());
2048   Если (!FaceboardControlRigAsset.IsNull())
2050     Вызывает RigSkeletalMesh->SetDefaultAnimatingRig(FaceboardControlRigAsset)
2052   Иначе
2054     Вызывает UE_LOGFMT(LogMetaHumanIdentity, Warning, "Invalid Face_ControlBoard_CtrlRig asset")
2059   Вызывает RigSkeletalMesh->SetPhysicsAsset(nullptr)
2061   Если (UDNA* DNAAsset = USkelMeshDNAUtils::GetMeshDNAAsset(RigSkeletalMesh))
2063     Вызывает DNAAsset->RestoreLegacyUEMHCCompatibility()
2065   Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
2070   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS RigComponent->SetSkeletalMesh(RigSkeletalMesh);
2072   Вызывает RigComponent->UpdateBounds()
2075   Вызывает RigComponent->SetWorldTransform(GetTemplateMeshInitialTransform())
2077   Объявляет — const FString TemplateBrowsPath = GetPluginContentDir() / TEXT("/IdentityTemplate/Face_Archetype_Brows.json");
2078   Объявляет — TArray<uint8> BrowsBuffer;
2079   Если (!FFileHelper::LoadFileToArray(BrowsBuffer, *TemplateBrowsPath))
2081     Возвращает EIdentityErrorCode::LoadBrows
2084   Вызывает SetBrowsBuffer(BrowsBuffer)
2086   Объявляет — TSharedPtr<IDNAReader> DNAReader = USkelMeshDNAUtils::GetDNAReader(RigComponent->GetSkeletalMeshAsset());
2087   Если (DNAReader)
2089     Вызывает SetDNABuffer(UE::Wrappers::FMetaHumanConformer::DNAToBuffer(DNAReader))
2091     Вызывает RigSkeletalMesh->MarkPackageDirty()
2092     Вызывает RigSkeletalMesh->PostEditChange()
2094     Возвращает Finalize()
2096   Иначе
2098     Возвращает EIdentityErrorCode::NoDNA
2102 Возвращает EIdentityErrorCode::None
```

<a id="sym-480674"></a>

## UMetaHumanIdentityFace::UpdateRigTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2107 · function

```
void UMetaHumanIdentityFace::UpdateRigTransform()
```

AST · строки 2107–2123

```
2109 Если (RigComponent != nullptr && TemplateMeshComponent != nullptr && bShouldUpdateRigComponent)
2111   Объявляет — const FTransform TemplateMeshTransform = TemplateMeshComponent->GetComponentTransform();
2112   Объявляет — FTransform Transform = FTransform::Identity;
2113   Вызывает FOpenCVHelperLocal::ConvertOpenCVToUnreal(Transform)
2114   Записывает в Transform значение FTransform(FRotator(0.0, 90.0, 180.0)) * Transform
2116   Объявляет — const FTransform RigTransform = Transform * TemplateMeshTransform;
2118   Вызывает RigComponent->SetWorldTransform(RigTransform)
2119   Вызывает RigComponent->UpdateComponentToWorld()
2120   Вызывает RigComponent->UpdateBounds()
2121   Вызывает RigComponent->TransformUpdated.Broadcast(RigComponent, EUpdateTransformFlags::None, ETeleportType::None)
```

<a id="sym-480675"></a>

## UMetaHumanIdentityFace::FindPoseByType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2125 · function

```
UMetaHumanIdentityPose * UMetaHumanIdentityFace::FindPoseByType(EIdentityPoseType InPoseType) const
```

AST · строки 2125–2138

```
2127 Объявляет — const TObjectPtr<UMetaHumanIdentityPose>* PoseFound = Poses.FindByPredicate([InPoseType](UMetaHumanIdentityPose* Pose) { return Pose && Pose->PoseType == InPoseType; });
2132 Если (PoseFound != nullptr)
2134   Возвращает *PoseFound
2137 Возвращает nullptr
```

<a id="sym-480676"></a>

## UMetaHumanIdentityFace::FindPoseByType::__anon2e270e770802

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2128 · function

```
UMetaHumanIdentityFace::FindPoseByType::__anon2e270e770802(UMetaHumanIdentityPose* Pose)
```

Лямбда AST · строки 2128–2130

```
2127 Захват лямбды — [InPoseType]
2129 Возвращает Pose && Pose->PoseType == InPoseType
```

<a id="sym-480677"></a>

## UMetaHumanIdentityFace::AddPoseOfType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2140 · function

```
void UMetaHumanIdentityFace::AddPoseOfType(EIdentityPoseType InPoseType,UMetaHumanIdentityPose * InPose)
```

AST · строки 2140–2149

```
2142 Если (InPose != nullptr && FindPoseByType(InPoseType) == nullptr)
2144   Записывает в InPose->PoseName значение FText::FromString(FString::Format(TEXT("{0} Pose"), { UMetaHumanIdentityPose::PoseTypeAsString(InPoseType) }))
2145   Записывает в InPose->PoseType значение InPoseType
2147   Вызывает Poses.Add(InPose)
```

<a id="sym-480678"></a>

## UMetaHumanIdentityFace::RemovePose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2151 · function

```
bool UMetaHumanIdentityFace::RemovePose(UMetaHumanIdentityPose * InPose)
```

AST · строки 2151–2154

```
2153 Возвращает Poses.Remove(InPose) == 1
```

<a id="sym-480679"></a>

## UMetaHumanIdentityFace::GetPoses

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2156 · function

```
const TArray<UMetaHumanIdentityPose * > & UMetaHumanIdentityFace::GetPoses() const
```

Границы Ctags · строки 2156–2159

```
2158 Возвращает Poses
```

<a id="sym-480680"></a>

## UMetaHumanIdentityFace::ShowHeadMeshForPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2161 · function

```
void UMetaHumanIdentityFace::ShowHeadMeshForPose(EIdentityPoseType InPoseType)
```

AST · строки 2161–2167

```
2163 Если (TemplateMeshComponent != nullptr)
2165   Вызывает TemplateMeshComponent->ShowHeadMeshForPose(InPoseType)
```

<a id="sym-480681"></a>

## UMetaHumanIdentityFace::GetFrontalViewFrameTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2169 · function

```
FTransform UMetaHumanIdentityFace::GetFrontalViewFrameTransform() const
```

AST · строки 2169–2182

```
2171 Объявляет — FTransform Transform;
2173 Если (UMetaHumanIdentityPose* NeutralPose = FindPoseByType(EIdentityPoseType::Neutral))
2175   Если (UMetaHumanIdentityPromotedFrame* FrontalViewFrame = NeutralPose->GetFrontalViewPromotedFrame())
2177     Записывает в Transform значение FrontalViewFrame->HeadAlignment
2181 Возвращает Transform
```

<a id="sym-480682"></a>

## UMetaHumanIdentityFace::SetTemplateMeshTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2184 · function

```
void UMetaHumanIdentityFace::SetTemplateMeshTransform(const FTransform & InTransform,bool bInUpdateRigTransform)
```

AST · строки 2184–2198

```
2186 Если (TemplateMeshComponent != nullptr)
2188   Вызывает TemplateMeshComponent->SetWorldTransform(InTransform)
2189   Вызывает TemplateMeshComponent->UpdateComponentToWorld()
2190   Вызывает TemplateMeshComponent->TransformUpdated.Broadcast(TemplateMeshComponent, EUpdateTransformFlags::None, ETeleportType::None)
2191   Вызывает TemplateMeshComponent->UpdateBounds()
2194 Если (bInUpdateRigTransform)
2196   Вызывает UpdateRigTransform()
```

<a id="sym-480683"></a>

## UMetaHumanIdentityFace::ResetTemplateMeshTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2200 · function

```
void UMetaHumanIdentityFace::ResetTemplateMeshTransform()
```

AST · строки 2200–2212

```
2202 Объявляет — constexpr bool bUpdateRigTransform = true;
2204 Объявляет — FTransform NewTransform = GetTemplateMeshInitialTransform();
2205 Если (bIsConformed)
2208   Записывает в NewTransform значение UMetaHumanTemplateMeshComponent::UEToRigSpaceTransform * NewTransform
2211 Вызывает SetTemplateMeshTransform(NewTransform, bUpdateRigTransform)
```

<a id="sym-480684"></a>

## UMetaHumanIdentityFace::GetConformalVerticesForAutoRigging

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2214 · function

```
void UMetaHumanIdentityFace::GetConformalVerticesForAutoRigging(TArray<FVector> & OutConformedFaceVertices,TArray<FVector> & OutConformedLeftEyeVertices,TArray<FVector> & OutConformedRightEyeVertices) const
```

AST · строки 2214–2229

```
2218 Если (TemplateMeshComponent != nullptr)
2221   Объявляет — const FTransform Transform = FTransform::Identity;
2222   Вызывает TemplateMeshComponent->GetPoseHeadMeshVertices(EIdentityPoseType::Neutral, Transform, ETemplateVertexConversion::UEToConformer, OutConformedFaceVertices)
2224   Если (bHasFittedEyes)
2226     Вызывает TemplateMeshComponent->GetEyeMeshesVertices(Transform, ETemplateVertexConversion::UEToConformer, OutConformedLeftEyeVertices, OutConformedRightEyeVertices)
```

<a id="sym-480685"></a>

## UMetaHumanIdentityFace::GetConformalVerticesWorldPos

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2231 · function

```
TMap<EIdentityPartMeshes,TArray<FVector>> UMetaHumanIdentityFace::GetConformalVerticesWorldPos(EIdentityPoseType InPoseType) const
```

AST · строки 2231–2234

```
2233 Возвращает GetConformalVerticesForTransform(TemplateMeshComponent->GetComponentTransform(), InPoseType)
```

<a id="sym-480686"></a>

## UMetaHumanIdentityFace::GetConformalVerticesForTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2236 · function

```
TMap<EIdentityPartMeshes,TArray<FVector>> UMetaHumanIdentityFace::GetConformalVerticesForTransform(const FTransform & InMeshTransform,EIdentityPoseType InPoseType) const
```

AST · строки 2236–2250

```
2238 Объявляет — TMap<EIdentityPartMeshes, TArray<FVector>> Vertices;
2239 Объявляет — TArray<FVector> HeadVerts, LeftEyeVerts, RightEyeVerts, TeethVerts;
2240 Вызывает TemplateMeshComponent->GetPoseHeadMeshVertices(InPoseType, InMeshTransform, ETemplateVertexConversion::None, HeadVerts)
2241 Вызывает TemplateMeshComponent->GetEyeMeshesVertices(InMeshTransform, ETemplateVertexConversion::None, LeftEyeVerts, RightEyeVerts)
2242 Вызывает TemplateMeshComponent->GetTeethMeshVertices(InMeshTransform, ETemplateVertexConversion::None, TeethVerts)
2244 Вызывает Vertices.Add(EIdentityPartMeshes::Head, HeadVerts)
2245 Вызывает Vertices.Add(EIdentityPartMeshes::LeftEye, LeftEyeVerts)
2246 Вызывает Vertices.Add(EIdentityPartMeshes::RightEye, RightEyeVerts)
2247 Вызывает Vertices.Add(EIdentityPartMeshes::Teeth, TeethVerts)
2249 Возвращает Vertices
```

<a id="sym-480687"></a>

## UMetaHumanIdentityFace::GetCalibrationsForPoseAndFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2252 · function

```
TArray<FCameraCalibration> UMetaHumanIdentityFace::GetCalibrationsForPoseAndFrame(UMetaHumanIdentityPose * InPose,class UMetaHumanIdentityPromotedFrame * InPromotedFrame) const
```

AST · строки 2252–2268

```
2254 Объявляет — TArray<FCameraCalibration> CalibrationList;
2256 Цикл — for (int32 FrameIndex = 0; FrameIndex < InPose->PromotedFrames.Num(); ++FrameIndex)
2258   Объявляет — UMetaHumanIdentityPromotedFrame* PromotedFrame = InPose->PromotedFrames[FrameIndex];
2260   Если (PromotedFrame == InPromotedFrame)
2262     Объявляет — TArray<FCameraCalibration> FrameCalibrations = GetCalibrations(InPose, PromotedFrame, FrameIndex);
2263     Вызывает CalibrationList.Append(FrameCalibrations)
2267 Возвращает CalibrationList
```

<a id="sym-480688"></a>

## UMetaHumanIdentityFace::GetCalibrations

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2270 · function

```
TArray<FCameraCalibration> UMetaHumanIdentityFace::GetCalibrations(UMetaHumanIdentityPose * InPose,class UMetaHumanIdentityPromotedFrame * InPromotedFrame,int32 InFrameIndex) const
```

AST · строки 2270–2322

```
2272 Объявляет — TArray<FCameraCalibration> CalibrationList;
2274 Объявляет — const FString FrameName = GetFrameNameForConforming(InPromotedFrame, InFrameIndex);
2276 Если (UMetaHumanIdentityCameraFrame* CameraFrame = Cast<UMetaHumanIdentityCameraFrame>(InPromotedFrame))
2278   Объявляет — const int32 SyntheticWidth = UMetaHumanIdentityPromotedFrame::DefaultTrackerImageSize.X;
2279   Объявляет — const int32 SyntheticHeight = UMetaHumanIdentityPromotedFrame::DefaultTrackerImageSize.Y;
2281   Объявляет — FCameraCalibration Calibration;
2282   Записывает в Calibration.CameraId значение CombineFrameNameAndCameraViewName(FrameName, FString())
2283   Записывает в Calibration.ImageSize.X значение SyntheticWidth
2284   Записывает в Calibration.ImageSize.Y значение SyntheticHeight
2285   Записывает в Calibration.PrincipalPoint.X значение SyntheticWidth * 0.5
2286   Записывает в Calibration.PrincipalPoint.Y значение SyntheticHeight * 0.5
2291   Объявляет — const double ViewFOV = CameraFrame->CameraViewFOV;
2292   Записывает в Calibration.FocalLength.X значение SyntheticWidth * 0.5 / FMath::Tan(ViewFOV * TMathUtilConstants<float>::Pi / 360.0)
2293   Записывает в Calibration.FocalLength.Y значение SyntheticHeight * 0.5 / FMath::Tan(ViewFOV * TMathUtilConstants<float>::Pi / 360.0)
2295   Объявляет — FTransform CameraTransform = CameraFrame->GetCameraTransform();
2296   Вызывает FOpenCVHelperLocal::ConvertUnrealToOpenCV(CameraTransform)
2299   Записывает в Calibration.Transform значение CameraTransform.Inverse().ToMatrixWithScale()
2301   Вызывает CalibrationList.Add(Calibration)
2303 Иначе
2303   Если (UFootageCaptureData* CaptureData = Cast<UFootageCaptureData>(InPose->GetCaptureData()))
2305     Если (!CaptureData->CameraCalibrations.IsEmpty())
2307       Объявляет — TArray<FCameraCalibration> FrameCalibrationList;
2308       Объявляет — TArray<TPair<FString, FString>> StereoReconstructionPairs;
2309       Вызывает CaptureData->CameraCalibrations[0]->ConvertToTrackerNodeCameraModels(FrameCalibrationList, StereoReconstructionPairs)
2311       Цикл — for (int32 CalibIndex = 0; CalibIndex < CaptureData->CameraCalibrations[0]->CameraCalibrations.Num(); ++CalibIndex)
2314         Записывает в FrameCalibrationList[CalibIndex].CameraId значение CombineFrameNameAndCameraViewName(FrameName, CaptureData->CameraCalibrations[0]->CameraCalibrations[CalibIndex].Name)
2317       Вызывает CalibrationList.Append(FrameCalibrationList)
2321 Возвращает CalibrationList
```

<a id="sym-480689"></a>

## UMetaHumanIdentityFace::GetFullCameraName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2325 · function

```
FString UMetaHumanIdentityFace::GetFullCameraName(UMetaHumanIdentityPose * InPose,class UMetaHumanIdentityPromotedFrame * InPromotedFrame,const FString & InBaseCameraName) const
```

AST · строки 2325–2341

```
2327 Объявляет — int32 PromotedFrameIndex = -1;
2328 Цикл — for (int32 Frame = 0; Frame < InPose->PromotedFrames.Num(); ++Frame)
2330   Если (InPose->PromotedFrames[Frame] == InPromotedFrame)
2332     Записывает в PromotedFrameIndex значение Frame
2333     Выходит из ближайшего цикла или switch — break;
2337 Вызывает verify(PromotedFrameIndex >= 0)
2339 Объявляет — const FString FrameName = GetFrameNameForConforming(InPromotedFrame, PromotedFrameIndex);
2340 Возвращает CombineFrameNameAndCameraViewName(FrameName, InBaseCameraName)
```

<a id="sym-480690"></a>

## UMetaHumanIdentityFace::GetCalibrations

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2344 · function

```
TArray<FCameraCalibration> UMetaHumanIdentityFace::GetCalibrations(UMetaHumanIdentityPose * InPose) const
```

AST · строки 2344–2358

```
2346 Объявляет — TArray<UMetaHumanIdentityPromotedFrame*> PromotedFrames = InPose->GetValidContourDataFramesFrontFirst();
2347 Объявляет — TArray<FCameraCalibration> CalibrationList;
2349 Цикл — for (int32 FrameIndex = 0; FrameIndex < PromotedFrames.Num(); ++FrameIndex)
2351   Объявляет — UMetaHumanIdentityPromotedFrame* PromotedFrame = PromotedFrames[FrameIndex];
2353   Объявляет — TArray<FCameraCalibration> FrameCalibrationList = GetCalibrations(InPose, PromotedFrame, FrameIndex);
2354   Вызывает CalibrationList.Append(FrameCalibrationList)
2357 Возвращает CalibrationList
```

<a id="sym-480691"></a>

## UMetaHumanIdentityFace::SetConformerCameraParameters

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2360 · function

```
bool UMetaHumanIdentityFace::SetConformerCameraParameters(UMetaHumanIdentityPose * InPose,UE::Wrappers::FMetaHumanConformer & OutConformer) const
```

AST · строки 2360–2363

```
2362 Возвращает OutConformer.SetCameras(GetCalibrations(InPose))
```

<a id="sym-480692"></a>

## UMetaHumanIdentityFace::SetConformerScanInputData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2365 · function

```
bool UMetaHumanIdentityFace::SetConformerScanInputData(const UMetaHumanIdentityPose * InPose,UE::Wrappers::FMetaHumanConformer & OutConformer,bool & bOutInvalidMeshTopology) const
```

AST · строки 2365–2395

```
2367 Если (UMeshCaptureData* CaptureData = Cast<UMeshCaptureData>(InPose->GetCaptureData()))
2369   Объявляет — TSortedMap<FString, const FFrameTrackingContourData*> ActiveFrameWithData;
2371   Объявляет — const TArray<UMetaHumanIdentityPromotedFrame*> PromotedFrames = InPose->GetValidContourDataFramesFrontFirst();
2373   Цикл — for (int32 FrameIndex = 0; FrameIndex < PromotedFrames.Num(); ++FrameIndex)
2375     Объявляет — UMetaHumanIdentityPromotedFrame* PromotedFrame = PromotedFrames[FrameIndex];
2376     Вызывает ActiveFrameWithData.Add(CombineFrameNameAndCameraViewName(GetFrameNameForConforming(PromotedFrame, FrameIndex), InPose->Camera), &PromotedFrame->ContourData->FrameTrackingContourData)
2379   Если (CVarEnableExportMeshes.GetValueOnAnyThread())
2381     Если (UStaticMesh* TargetStaticMesh = Cast<UStaticMesh>(CaptureData->TargetMesh))
2383       Вызывает WriteTargetMeshToFile(TargetStaticMesh)
2387   Объявляет — TArray<float> Vertices;
2388   Объявляет — TArray<int32> Triangles;
2389   Вызывает CaptureData->GetDataForConforming(InPose->PoseTransform, Vertices, Triangles)
2391   Возвращает OutConformer.SetScanInputData(ActiveFrameWithData, {}, Triangles, Vertices, bOutInvalidMeshTopology)
2394 Возвращает false
```

<a id="sym-480693"></a>

## UMetaHumanIdentityFace::SetConformerDepthInputData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2397 · function

```
bool UMetaHumanIdentityFace::SetConformerDepthInputData(const UMetaHumanIdentityPose * InPose,UE::Wrappers::FMetaHumanConformer & OutConformer) const
```

AST · строки 2397–2517

```
2399 Объявляет — bool bSetDepth = false;
2401 Если (UFootageCaptureData* FootageCaptureData = Cast<UFootageCaptureData>(InPose->GetCaptureData()))
2405   Вызывает verify(!FootageCaptureData->DepthSequences.IsEmpty())
2407   Объявляет — int32 ViewIndex = FootageCaptureData->GetViewIndexByCameraName(InPose->Camera);
2409   Вызывает verify(ViewIndex >= 0 && ViewIndex < FootageCaptureData->DepthSequences.Num())
2412   Вызывает verify(ViewIndex >= 0 && ViewIndex < FootageCaptureData->ImageSequences.Num())
2413   Объявляет — FFrameRate TargetFrameRate;
2415   Объявляет — TObjectPtr<class UImgMediaSource> ColorSequence = FootageCaptureData->ImageSequences[ViewIndex];
2416   Записывает в TargetFrameRate значение ColorSequence->FrameRateOverride
2418   Объявляет — TObjectPtr<class UImgMediaSource> DepthSequence = FootageCaptureData->DepthSequences[ViewIndex];
2420   Вызывает verify(DepthSequence != nullptr)
2422   Объявляет — TArray<FString> DepthImageNames;
2423   Объявляет — const FString DepthImagesPath = DepthSequence->GetFullPath();
2424   Вызывает IFileManager::Get().FindFiles(DepthImageNames, *DepthImagesPath)
2425   Объявляет — TArray<UMetaHumanIdentityPromotedFrame*> ContourDataFramesFrontFirst = InPose->GetValidContourDataFramesFrontFirst();
2427   Объявляет — FString FirstPromotedFrameName;
2431   Если (ContourDataFramesFrontFirst.Num() > 0)
2433     Записывает в FirstPromotedFrameName значение CombineFrameNameAndCameraViewName(GetFrameNameForConforming(ContourDataFramesFrontFirst[0], 0), InPose->Camera)
2436   Перебор — for (UMetaHumanIdentityPromotedFrame* PromotedFrame : ContourDataFramesFrontFirst)
2438     Если (UMetaHumanIdentityFootageFrame* FootageFrame = Cast<UMetaHumanIdentityFootageFrame>(PromotedFrame))
2440       Объявляет — TMap<TWeakObjectPtr<UObject>, TRange<FFrameNumber>> MediaFrameRanges;
2441       Объявляет — TRange<FFrameNumber> ProcessingLimitFrameRange, MaxFrameRange;
2443       Вызывает FootageCaptureData->GetFrameRanges(DepthSequence->FrameRateOverride, InPose->TimecodeAlignment, false, MediaFrameRanges, ProcessingLimitFrameRange, MaxFrameRange)
2445       Объявляет — FString DepthFilePath;
2446       Объявляет — int32 DepthFrameOffset = 0;
2447       Объявляет — int32 DepthNumFrames = 0;
2449       Объявляет — TUniquePtr<UE::MetaHuman::FFramePathResolver> FramePathResolver;
2450       Если (FTrackingPathUtils::GetTrackingFilePathAndInfo(DepthSequence, DepthFilePath, DepthFrameOffset, DepthNumFrames))
2452         Объявляет — const int32 FrameNumberOffset = DepthFrameOffset - MediaFrameRanges[DepthSequence].GetLowerBoundValue().Value;
2454         Объявляет — UE::MetaHuman::FFrameNumberTransformer FrameNumberTransformer(DepthSequence->FrameRateOverride, TargetFrameRate, FrameNumberOffset);
2455         Записывает в FramePathResolver значение MakeUnique<UE::MetaHuman::FFramePathResolver>(DepthFilePath, MoveTemp(FrameNumberTransformer))
2458       Объявляет — TMap<FString, const FFrameTrackingContourData*> ActiveFrameWithData = { { FirstPromotedFrameName, &PromotedFrame->ContourData->FrameTrackingContourData } };
2462       Если (FramePathResolver)
2464         Объявляет — const FString DepthImagePath = FramePathResolver->ResolvePath(FootageFrame->FrameNumber);
2466         Вызывает UE_LOGF(LogMetaHumanIdentity, Log, "Resolved promoted frame (%d) to depth path %ls", FootageFrame->FrameNumber, *DepthImagePath)
2468         Объявляет — TArray<uint8> ImageData;
2470         Если (FFileHelper::LoadFileToArray(ImageData, *DepthImagePath))
2472           Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
2473           Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(EImageFormat::EXR);
2475           Если (ImageWrapper.IsValid() && ImageWrapper->SetCompressed(ImageData.GetData(), ImageData.Num()))
2477             Если (ImageWrapper->GetFormat() == ERGBFormat::GrayF)
2479               Объявляет — int32 Width = ImageWrapper->GetWidth();
2480               Объявляет — int32 Height = ImageWrapper->GetHeight();
2481               Объявляет — TArray<uint8> IntData;
2483               Если (ImageWrapper->GetRaw(ERGBFormat::GrayF, 32, IntData))
2485                 Объявляет — const float* FloatData = static_cast<const float*>((void*)IntData.GetData());
2487                 Объявляет — TMap<FString, const float*> DepthMaps = { { CombineFrameNameAndCameraViewName(GetFrameNameForConforming(ContourDataFramesFrontFirst[0], 0), DepthSuffix), FloatData } };
2492                 Если (!OutConformer.SetDepthInputData(ActiveFrameWithData, DepthMaps))
2494                   Возвращает false
2497                 Записывает в bSetDepth значение true
2502         Иначе
2504           Вызывает UE_LOGF(LogMetaHumanIdentity, Warning, "Could not resolve depth frame path for promoted frame (%ls) during MetaHuman Identity Solve", *DepthImagePath)
2507       Иначе
2509         Вызывает UE_LOGF(LogMetaHumanIdentity, Warning, "Could not resolve depth frame path for promoted frame number (%d) during MetaHuman Identity Solve", FootageFrame->FrameNumber)
2516 Возвращает bSetDepth
```

<a id="sym-480694"></a>

## UMetaHumanIdentityFace::SaveDebuggingData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2519 · function

```
bool UMetaHumanIdentityFace::SaveDebuggingData(UMetaHumanIdentityPose * InPose,UE::Wrappers::FMetaHumanConformer & OutConformer,const FString & InAssetSavedFolder) const
```

AST · строки 2519–2657

```
2521 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
2523 Объявляет — const FString DebuggingFolderBase = FPaths::ProjectSavedDir() / FPaths::GetCleanFilename(GetOuter()->GetName());
2524 Объявляет — const FString DebuggingFolder = DebuggingFolderBase / InPose->GetName();
2525 Если (!PlatformFile.DirectoryExists(*DebuggingFolderBase))
2527   Объявляет — bool bCreatedFolder = PlatformFile.CreateDirectory(*DebuggingFolderBase);
2528   Если (!bCreatedFolder)
2530     Вызывает UE_LOGF(LogMetaHumanIdentity, Warning, "Failed to create folder to save debugging data during mesh fitting")
2531     Возвращает false
2535 Если (!PlatformFile.DirectoryExists(*DebuggingFolder))
2537   Объявляет — bool bCreatedFolder = PlatformFile.CreateDirectory(*DebuggingFolder);
2538   Если (!bCreatedFolder)
2540     Вызывает UE_LOGF(LogMetaHumanIdentity, Warning, "Failed to create folder to save debugging data during mesh fitting")
2541     Возвращает false
2546 Если (UFootageCaptureData* FootageCaptureData = Cast<UFootageCaptureData>(InPose->GetCaptureData()))
2548   Объявляет — const FString ImageFolder = DebuggingFolder / FString("color");
2549   Если (!PlatformFile.DirectoryExists(*ImageFolder))
2551     Объявляет — bool bCreatedFolder = PlatformFile.CreateDirectory(*ImageFolder);
2552     Если (!bCreatedFolder)
2554       Вызывает UE_LOGF(LogMetaHumanIdentity, Warning, "Failed to save debugging data (images) during mesh fitting")
2555       Возвращает false
2561   Вызывает verify(!FootageCaptureData->ImageSequences.IsEmpty())
2562   Вызывает verify(!FootageCaptureData->DepthSequences.IsEmpty())
2564   Объявляет — int32 ViewIndex = FootageCaptureData->GetViewIndexByCameraName(InPose->Camera);
2566   Вызывает verify(ViewIndex >= 0 && ViewIndex < FootageCaptureData->ImageSequences.Num() && ViewIndex < FootageCaptureData->DepthSequences.Num())
2568   Объявляет — TObjectPtr<class UImgMediaSource> ImageSequence = FootageCaptureData->ImageSequences[ViewIndex];
2570   Если (ImageSequence)
2572     Объявляет — TArray<FString> ImageNames;
2573     Объявляет — FString ImagesPath;
2574     Объявляет — bool bGetImageNames = FImageSequenceUtils::GetImageSequencePathAndFilesFromAsset(ImageSequence, ImagesPath, ImageNames);
2575     Если (!bGetImageNames)
2577       Вызывает UE_LOGF(LogMetaHumanIdentity, Warning, "Failed to save debugging data (images) during mesh fitting")
2578       Возвращает false
2580     Объявляет — int32 FrameNumber = 0;
2582     Перебор — for (UMetaHumanIdentityPromotedFrame* PromotedFrame : InPose->GetValidContourDataFramesFrontFirst())
2584       Если (UMetaHumanIdentityFootageFrame* FootageFrame = Cast<UMetaHumanIdentityFootageFrame>(PromotedFrame))
2586         Объявляет — int32 FrameIndex = FootageFrame->FrameNumber;
2589         Объявляет — const FString Filename = FString::Printf(TEXT("%06d"), FrameNumber) + FPaths::GetExtension(ImageNames[FrameIndex], true);
2590         Операция — FrameNumber++
2591         Объявляет — FString ImageFileDest = ImageFolder / Filename;
2592         Объявляет — FString ImageFileSrc = ImagesPath / ImageNames[FrameIndex];
2593         Объявляет — bool bCopied = PlatformFile.CopyFile(*ImageFileDest, *ImageFileSrc);
2594         Если (!bCopied)
2596           Вызывает UE_LOGF(LogMetaHumanIdentity, Warning, "Failed to save debugging data (images) during mesh fitting")
2597           Возвращает false
2604   Объявляет — const FString DepthMapFolder = DebuggingFolder / FString("depth");
2605   Если (!PlatformFile.DirectoryExists(*DepthMapFolder))
2607     Объявляет — bool bCreatedFolder = PlatformFile.CreateDirectory(*DepthMapFolder);
2608     Если (!bCreatedFolder)
2610       Вызывает UE_LOGF(LogMetaHumanIdentity, Warning, "Failed to save debugging data (depth-maps) during mesh fitting")
2611       Возвращает false
2617   Объявляет — TObjectPtr<class UImgMediaSource> DepthSequence = FootageCaptureData->DepthSequences[ViewIndex];
2619   Если (DepthSequence)
2621     Объявляет — TArray<FString> DepthMapNames;
2622     Объявляет — FString DepthMapPath;
2623     Объявляет — bool bGetDepthNames = FImageSequenceUtils::GetImageSequencePathAndFilesFromAsset(DepthSequence, DepthMapPath, DepthMapNames);
2624     Если (!bGetDepthNames)
2626       Вызывает UE_LOGF(LogMetaHumanIdentity, Warning, "Failed to save debugging data (depth maps) during mesh fitting")
2627       Возвращает false
2631     Объявляет — int32 FrameNumber = 0;
2633     Перебор — for (UMetaHumanIdentityPromotedFrame* PromotedFrame : InPose->GetValidContourDataFramesFrontFirst())
2635       Если (UMetaHumanIdentityFootageFrame* FootageFrame = Cast<UMetaHumanIdentityFootageFrame>(PromotedFrame))
2637         Объявляет — int32 FrameIndex = FootageFrame->FrameNumber;
2640         Объявляет — const FString Filename = FString::Printf(TEXT("%06d"), FrameNumber) + FPaths::GetExtension(DepthMapNames[FrameIndex], true);
2641         Операция — FrameNumber++
2642         Объявляет — FString DepthMapFileDest = DepthMapFolder / Filename;
2643         Объявляет — FString DepthMapFileSrc = DepthMapPath / DepthMapNames[FrameIndex];
2644         Объявляет — bool bCopied = PlatformFile.CopyFile(*DepthMapFileDest, *DepthMapFileSrc);
2645         Если (!bCopied)
2647           Вызывает UE_LOGF(LogMetaHumanIdentity, Warning, "Failed to save debugging data (depth-maps) during mesh fitting")
2648           Возвращает false
2656 Возвращает true
```

<a id="sym-480695"></a>

## UMetaHumanIdentityFace::RunMeshConformer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2659 · function

```
EIdentityErrorCode UMetaHumanIdentityFace::RunMeshConformer(UMetaHumanIdentityPose * InPose,UE::Wrappers::FMetaHumanConformer & OutConformer)
```

AST · строки 2659–2734

```
2661 Объявляет — TArray<float> ConformalVertsFace, ConformalVertsLeftEye, ConformalVertsRightEye;
2662 Объявляет — TArray<float> StackedToScanTransforms;
2663 Объявляет — TArray<float> StackedScales;
2664 Объявляет — EIdentityErrorCode ConformerReturnCode = EIdentityErrorCode::None;
2666 Объявляет — FString DebuggingFolder = "";
2667 Если (CVarEnableExportMeshes.GetValueOnAnyThread())
2669   Объявляет — FString DebuggingFolderBase = FPaths::ProjectSavedDir() / FPaths::GetCleanFilename(GetOuter()->GetName());
2670   Записывает в DebuggingFolder значение DebuggingFolderBase / InPose->GetName()
2673   Вызывает SaveDebuggingData(InPose, OutConformer, DebuggingFolderBase)
2676 Если (UMetaHumanIdentityPose* NeutralPose = FindPoseByType(EIdentityPoseType::Neutral))
2678   Записывает в bHasFittedEyes значение NeutralPose->bFitEyes
2681 Записывает в ConformerReturnCode значение OutConformer.FitIdentity(ConformalVertsFace, ConformalVertsLeftEye, ConformalVertsRightEye, StackedToScanTransforms, StackedScales, bHasFittedEyes, DebuggingFolder)
2682 Если (ConformerReturnCode == EIdentityErrorCode::None)
2684   Вызывает TemplateMeshComponent->ResetMeshes()
2686   Объявляет — const TConstArrayView<FVector3f> ConformalVertsFaceView((FVector3f*)ConformalVertsFace.GetData(), ConformalVertsFace.Num() / 3);
2689   Вызывает TemplateMeshComponent->SetPoseHeadMeshVertices(EIdentityPoseType::Neutral, ConformalVertsFaceView, ETemplateVertexConversion::ConformerToUE)
2690   Вызывает TemplateMeshComponent->SetPoseHeadMeshVertices(EIdentityPoseType::Teeth, ConformalVertsFaceView, ETemplateVertexConversion::ConformerToUE)
2692   Вызывает TemplateMeshComponent->ShowHeadMeshForPose(EIdentityPoseType::Neutral)
2697   Вызывает TemplateMeshComponent->BakeTeethMeshTransform(UMetaHumanTemplateMeshComponent::UEToRigSpaceTransform)
2699   Объявляет — const TConstArrayView<FMatrix44f> StackedTransformsView((FMatrix44f*)StackedToScanTransforms.GetData(), StackedToScanTransforms.Num() / 16);
2700   Вызывает SetHeadAlignmentForPose(InPose, StackedTransformsView, StackedScales)
2702   Если (bHasFittedEyes && !ConformalVertsLeftEye.IsEmpty() && !ConformalVertsRightEye.IsEmpty())
2705     Объявляет — const TConstArrayView<FVector3f> ConformalVertsLeftEyeView((FVector3f*)ConformalVertsLeftEye.GetData(), ConformalVertsLeftEye.Num() / 3);
2706     Объявляет — const TConstArrayView<FVector3f> ConformalVertsRightEyeView((FVector3f*)ConformalVertsRightEye.GetData(), ConformalVertsRightEye.Num() / 3);
2707     Вызывает TemplateMeshComponent->SetEyeMeshesVertices(ConformalVertsLeftEyeView, ConformalVertsRightEyeView, ETemplateVertexConversion::ConformerToUE)
2709   Иначе
2714     Вызывает TemplateMeshComponent->BakeEyeMeshesTransform(UMetaHumanTemplateMeshComponent::UEToRigSpaceTransform)
2718   Вызывает TemplateMeshComponent->SetEyeMeshesVisibility(bHasFittedEyes)
2720   Если (CVarEnableExportMeshes.GetValueOnAnyThread())
2722     Вызывает WriteConformalVerticesToFile(InPose->GetName())
2725   Записывает в bIsConformed значение true
2727 Иначе
2729   Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Unable to fit the mesh")
2730   Записывает в bIsConformed значение false
2733 Возвращает ConformerReturnCode
```

<a id="sym-480696"></a>

## UMetaHumanIdentityFace::WriteConformalVerticesToFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2736 · function

```
void UMetaHumanIdentityFace::WriteConformalVerticesToFile(const FString & InNameSuffix) const
```

AST · строки 2736–2772

```
2738 Объявляет — TArray<FString> Data;
2740 Вызывает Data.Add("# This file uses centimeters as units for non-parametric coordinates.")
2741 Вызывает Data.Add("")
2742 Вызывает Data.Add("mtllib mean.mtl")
2743 Вызывает Data.Add("g default")
2745 Объявляет — TArray<FVector> ConformedFaceVertices, ConformedLeftEyeVertices, ConformedRightEyeVertices;
2746 Вызывает GetConformalVerticesForAutoRigging(ConformedFaceVertices, ConformedLeftEyeVertices, ConformedRightEyeVertices)
2748 Перебор — for (FVector Vertex : ConformedFaceVertices)
2751   Записывает в Vertex значение FVector(Vertex.Z, Vertex.X, -Vertex.Y)
2754   Вызывает Data.Add(FString::Format(TEXT("v {0} {1} {2}"), { Vertex.X, Vertex.Z, Vertex.Y }))
2757 Объявляет — const FString PathToMeanObj = GetPluginContentDir() / TEXT("MeshFitting/Template/mean.obj");
2759 Объявляет — TArray<FString> Faces;
2760 Вызывает FFileHelper::LoadFileToStringArrayWithPredicate(Faces, *PathToMeanObj, [](const FString& Line) { return Line.StartsWith("f ") || Line.StartsWith("vt ") || Line.StartsWith("vn "); })
2765 Перебор — for (const FString& FaceString : Faces)
2767   Вызывает Data.Add(FaceString)
2770 Объявляет — const FString PathToConformalObject = FPaths::ProjectSavedDir() / FPaths::GetCleanFilename(GetOuter()->GetName()) / FString::Format(TEXT("ConformalFaceMesh_{0}.obj"), { InNameSuffix });
2771 Вызывает FFileHelper::SaveStringArrayToFile(Data, *PathToConformalObject)
```

<a id="sym-480697"></a>

## UMetaHumanIdentityFace::WriteConformalVerticesToFile::__anon2e270e770902

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2761 · function

```
UMetaHumanIdentityFace::WriteConformalVerticesToFile::__anon2e270e770902(const FString& Line)
```

Лямбда AST · строки 2761–2763

```
2760 Захват лямбды — []
2762 Возвращает Line.StartsWith("f ") || Line.StartsWith("vt ") || Line.StartsWith("vn ")
```

<a id="sym-480698"></a>

## UMetaHumanIdentityFace::WriteTargetMeshToFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2774 · function

```
void UMetaHumanIdentityFace::WriteTargetMeshToFile(UStaticMesh * InTargetMesh,const FString & InNameSuffix) const
```

AST · строки 2774–2810

```
2776 Ветка препроцессора — #if WITH_EDITOR
2777   Если (InTargetMesh != nullptr)
2779     Объявляет — TArray<UExporter*> Exporters;
2780     Вызывает ObjectTools::AssembleListOfExporters(Exporters)
2782     Объявляет — UExporter* ObjExporter = nullptr;
2783     Цикл — for (int32 ExporterIndex = Exporters.Num() - 1; ExporterIndex >= 0; --ExporterIndex)
2785       Объявляет — UExporter* Exporter = Exporters[ExporterIndex];
2786       Если (Exporter->SupportedClass == UStaticMesh::StaticClass() && Exporter->FormatExtension.Contains(TEXT("OBJ")))
2789         Записывает в ObjExporter значение Exporter
2790         Выходит из ближайшего цикла или switch — break;
2794     Если (ObjExporter != nullptr)
2796       Объявляет — UAssetExportTask* ExportTask = NewObject<UAssetExportTask>();
2797       Объявляет — FGCObjectScopeGuard ExportTaskGuard(ExportTask);
2798       Записывает в ExportTask->Object значение InTargetMesh
2799       Записывает в ExportTask->Exporter значение ObjExporter
2800       Записывает в ExportTask->Filename значение FPaths::ProjectSavedDir() / FString::Format(TEXT("{0}_ScannedMesh{1}.obj"), { GetOuter()->GetName(), InNameSuffix })
2801       Записывает в ExportTask->bSelected значение false
2802       Записывает в ExportTask->bReplaceIdentical значение true
2803       Записывает в ExportTask->bPrompt значение false
2804       Записывает в ExportTask->bUseFileArchive значение true
2805       Записывает в ExportTask->bWriteEmptyFiles значение false
2806       Вызывает UExporter::RunAssetExportTask(ExportTask)
```

<a id="sym-480699"></a>

## UMetaHumanIdentityFace::GetPluginContentDir

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2812 · function

```
FString UMetaHumanIdentityFace::GetPluginContentDir() const
```

AST · строки 2812–2815

```
2814 Возвращает IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME)->GetContentDir()
```

<a id="sym-480700"></a>

## UMetaHumanIdentityFace::GetFrameNameForConforming

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2817 · function

```
FString UMetaHumanIdentityFace::GetFrameNameForConforming(UMetaHumanIdentityPromotedFrame * InPromotedFrame,int32 InFrameIndex) const
```

AST · строки 2817–2835

```
2819 Объявляет — FString FrameName = FString::Format(TEXT("Frame_{0}_{1}"), { InFrameIndex, FText::TrimPrecedingAndTrailing(InPromotedFrame->FrameName).ToString() });
2821 Если (InPromotedFrame->bIsFrontView)
2826   Записывает в FrameName значение FString::Format(TEXT("Frontal_{0}"), { FrameName })
2828 Иначе
2831   Записывает в FrameName значение FString::Format(TEXT("NonFrontal_{0}"), { FrameName })
2834 Возвращает FrameName
```

<a id="sym-480701"></a>

## UMetaHumanIdentityBody::UMetaHumanIdentityBody

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2840 · function

```
UMetaHumanIdentityBody::UMetaHumanIdentityBody()
```

AST · строки 2840–2845

```
2841 Инициализирует — : Super{} , Height(1) , BodyTypeIndex(INDEX_NONE)
2844 Пустое тело функции.
```

<a id="sym-480702"></a>

## UMetaHumanIdentityBody::GetPartName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2847 · function

```
FText UMetaHumanIdentityBody::GetPartName() const
```

Возвращает результат LOCTEXT с аргументами "IdentityBodyComponentName", "Body". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2847–2850

```
2849 Возвращает LOCTEXT("IdentityBodyComponentName", "Body")
```

<a id="sym-480703"></a>

## UMetaHumanIdentityBody::GetPartDescription

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2852 · function

```
FText UMetaHumanIdentityBody::GetPartDescription() const
```

Возвращает результат LOCTEXT с аргументами "IdentityBodyComponentDescription", "The Body of the MetaHuman Identity". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2852–2855

```
2854 Возвращает LOCTEXT("IdentityBodyComponentDescription", "The Body of the MetaHuman Identity")
```

<a id="sym-480704"></a>

## UMetaHumanIdentityBody::GetPartIcon

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2857 · function

```
FSlateIcon UMetaHumanIdentityBody::GetPartIcon(const FName & InPropertyName) const
```

AST · строки 2857–2860

```
2859 Возвращает FSlateIcon{ FMetaHumanIdentityStyle::Get().GetStyleSetName(), TEXT("Identity.Body.Part") }
```

<a id="sym-480705"></a>

## UMetaHumanIdentityBody::GetPartTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2862 · function

```
FText UMetaHumanIdentityBody::GetPartTooltip(const FName & InPropertyName) const
```

Возвращает результат LOCTEXT с аргументами "IdentityPartBody", "Body Part of MetaHuman Identity\nUse Details panel to set the body type before using Mesh to MetaHuman button". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2862–2865

```
2864 Возвращает LOCTEXT("IdentityPartBody", "Body Part of MetaHuman Identity\nUse Details panel to set the body type before using Mesh to MetaHuman button")
```

<a id="sym-480706"></a>

## UMetaHumanIdentityBody::DiagnosticsIndicatesProcessingIssue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2867 · function

```
bool UMetaHumanIdentityBody::DiagnosticsIndicatesProcessingIssue(FText & OutDiagnosticsWarningMessage) const
```

AST · строки 2867–2871

```
2869 Записывает в OutDiagnosticsWarningMessage значение {}
2870 Возвращает false
```

<a id="sym-480707"></a>

## UMetaHumanIdentityHands::UMetaHumanIdentityHands

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2877 · function

```
UMetaHumanIdentityHands::UMetaHumanIdentityHands()
```

AST · строки 2877–2880

```
2878 Инициализирует — : Super{}
2879 Пустое тело функции.
```

<a id="sym-480708"></a>

## UMetaHumanIdentityHands::GetPartName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2882 · function

```
FText UMetaHumanIdentityHands::GetPartName() const
```

Возвращает результат LOCTEXT с аргументами "IdentityHandComponentName", "Hands". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2882–2885

```
2884 Возвращает LOCTEXT("IdentityHandComponentName", "Hands")
```

<a id="sym-480709"></a>

## UMetaHumanIdentityHands::GetPartDescription

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2887 · function

```
FText UMetaHumanIdentityHands::GetPartDescription() const
```

Возвращает результат LOCTEXT с аргументами "IdentityHandComponentDescription", "The Hands of the MetaHuman Identity". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2887–2890

```
2889 Возвращает LOCTEXT("IdentityHandComponentDescription", "The Hands of the MetaHuman Identity")
```

<a id="sym-480710"></a>

## UMetaHumanIdentityHands::GetPartIcon

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2892 · function

```
FSlateIcon UMetaHumanIdentityHands::GetPartIcon(const FName & InPropertyName) const
```

AST · строки 2892–2895

```
2894 Возвращает FSlateIcon{}
```

<a id="sym-480711"></a>

## UMetaHumanIdentityHands::GetPartTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2897 · function

```
FText UMetaHumanIdentityHands::GetPartTooltip(const FName & InPropertyName) const
```

Возвращает результат LOCTEXT с аргументами "IdentityPartHands", "Identity Hands Part". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2897–2900

```
2899 Возвращает LOCTEXT("IdentityPartHands", "Identity Hands Part")
```

<a id="sym-480712"></a>

## UMetaHumanIdentityHands::DiagnosticsIndicatesProcessingIssue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2902 · function

```
bool UMetaHumanIdentityHands::DiagnosticsIndicatesProcessingIssue(FText & OutDiagnosticsWarningMessage) const
```

AST · строки 2902–2906

```
2904 Записывает в OutDiagnosticsWarningMessage значение {}
2905 Возвращает false
```

<a id="sym-480713"></a>

## UMetaHumanIdentityOutfit::UMetaHumanIdentityOutfit

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2911 · function

```
UMetaHumanIdentityOutfit::UMetaHumanIdentityOutfit()
```

AST · строки 2911–2914

```
2912 Инициализирует — : Super{}
2913 Пустое тело функции.
```

<a id="sym-480714"></a>

## UMetaHumanIdentityOutfit::GetPartName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2916 · function

```
FText UMetaHumanIdentityOutfit::GetPartName() const
```

Возвращает результат LOCTEXT с аргументами "IdentityOutfitComponentName", "Outfit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2916–2919

```
2918 Возвращает LOCTEXT("IdentityOutfitComponentName", "Outfit")
```

<a id="sym-480715"></a>

## UMetaHumanIdentityOutfit::GetPartDescription

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2921 · function

```
FText UMetaHumanIdentityOutfit::GetPartDescription() const
```

Возвращает результат LOCTEXT с аргументами "IdentityOutfitComponentDescription", "The Outfit of the MetaHuman Identity". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2921–2924

```
2923 Возвращает LOCTEXT("IdentityOutfitComponentDescription", "The Outfit of the MetaHuman Identity")
```

<a id="sym-480716"></a>

## UMetaHumanIdentityOutfit::GetPartIcon

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2926 · function

```
FSlateIcon UMetaHumanIdentityOutfit::GetPartIcon(const FName & InPropertyName) const
```

AST · строки 2926–2929

```
2928 Возвращает FSlateIcon{}
```

<a id="sym-480717"></a>

## UMetaHumanIdentityOutfit::GetPartTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2931 · function

```
FText UMetaHumanIdentityOutfit::GetPartTooltip(const FName & InPropertyName) const
```

Возвращает результат LOCTEXT с аргументами "IdentityPartOutfit", "Identity Prop Part". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2931–2934

```
2933 Возвращает LOCTEXT("IdentityPartOutfit", "Identity Prop Part")
```

<a id="sym-480718"></a>

## UMetaHumanIdentityOutfit::DiagnosticsIndicatesProcessingIssue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2936 · function

```
bool UMetaHumanIdentityOutfit::DiagnosticsIndicatesProcessingIssue(FText & OutDiagnosticsWarningMessage) const
```

AST · строки 2936–2940

```
2938 Записывает в OutDiagnosticsWarningMessage значение {}
2939 Возвращает false
```

<a id="sym-480719"></a>

## UMetaHumanIdentityProp::UMetaHumanIdentityProp

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2945 · function

```
UMetaHumanIdentityProp::UMetaHumanIdentityProp()
```

AST · строки 2945–2948

```
2946 Инициализирует — : Super{}
2947 Пустое тело функции.
```

<a id="sym-480720"></a>

## UMetaHumanIdentityProp::GetPartName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2950 · function

```
FText UMetaHumanIdentityProp::GetPartName() const
```

Возвращает результат LOCTEXT с аргументами "IdentityPropComponentName", "Prop". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2950–2953

```
2952 Возвращает LOCTEXT("IdentityPropComponentName", "Prop")
```

<a id="sym-480721"></a>

## UMetaHumanIdentityProp::GetPartDescription

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2955 · function

```
FText UMetaHumanIdentityProp::GetPartDescription() const
```

Возвращает результат LOCTEXT с аргументами "IdentityPropComponentDescription", "A Prop for the MetaHuman Identity". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2955–2958

```
2957 Возвращает LOCTEXT("IdentityPropComponentDescription", "A Prop for the MetaHuman Identity")
```

<a id="sym-480722"></a>

## UMetaHumanIdentityProp::GetPartIcon

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2960 · function

```
FSlateIcon UMetaHumanIdentityProp::GetPartIcon(const FName & InPropertyName) const
```

AST · строки 2960–2963

```
2962 Возвращает FSlateIcon{}
```

<a id="sym-480723"></a>

## UMetaHumanIdentityProp::GetPartTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2965 · function

```
FText UMetaHumanIdentityProp::GetPartTooltip(const FName & InPropertyName) const
```

Возвращает результат LOCTEXT с аргументами "IdentityPartProp", "Identity Prop Part". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2965–2968

```
2967 Возвращает LOCTEXT("IdentityPartProp", "Identity Prop Part")
```

<a id="sym-480724"></a>

## UMetaHumanIdentityProp::DiagnosticsIndicatesProcessingIssue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityParts.cpp, строка 2970 · function

```
bool UMetaHumanIdentityProp::DiagnosticsIndicatesProcessingIssue(FText & OutDiagnosticsWarningMessage) const
```

AST · строки 2970–2974

```
2972 Записывает в OutDiagnosticsWarningMessage значение {}
2973 Возвращает false
```

<a id="sym-480725"></a>

## UE::MetaHuman::Private::CreateSequencedImageTrackInfos

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 33 · function

```
TArray<UE::MetaHuman::FSequencedImageTrackInfo> UE::MetaHuman::Private::CreateSequencedImageTrackInfos(const UFootageCaptureData * InFootageCaptureData,const FFrameRate InTargetFrameRate,const ETimecodeAlignment InTimecodeAlignment)
```

AST · строки 33–69

```
39 Если (!IsValid(InFootageCaptureData))
41   Возвращает {}
44 Объявляет — TRange<FFrameNumber> ProcessingFrameRange(0, 0);
45 Объявляет — TMap<TWeakObjectPtr<UObject>, TRange<FFrameNumber>> MediaFrameRanges;
46 Объявляет — TRange<FFrameNumber> MaxFrameRange(0, 0);
47 Объявляет — constexpr bool bIncludeAudio = true;
48 Вызывает InFootageCaptureData->GetFrameRanges(InTargetFrameRate, InTimecodeAlignment, bIncludeAudio, MediaFrameRanges, ProcessingFrameRange, MaxFrameRange)
50 Объявляет — TArray<const UImgMediaSource*> ImageMediaSources;
51 Вызывает ImageMediaSources.Append(InFootageCaptureData->ImageSequences)
52 Вызывает ImageMediaSources.Append(InFootageCaptureData->DepthSequences)
54 Объявляет — TArray<FSequencedImageTrackInfo> SequencedImageTrackInfos;
55 Вызывает SequencedImageTrackInfos.Reserve(ImageMediaSources.Num())
57 Перебор — for (const UImgMediaSource* ImageMediaSource : ImageMediaSources)
59   Если (IsValid(ImageMediaSource))
61     Если (const TRange<FFrameNumber>* MediaRange = MediaFrameRanges.Find(ImageMediaSource))
63       Вызывает SequencedImageTrackInfos.Emplace(ImageMediaSource->FrameRateOverride, *MediaRange)
68 Возвращает SequencedImageTrackInfos
```

<a id="sym-480726"></a>

## UMetaHumanIdentityPose::PoseTypeAsString

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 76 · function

```
FString UMetaHumanIdentityPose::PoseTypeAsString(EIdentityPoseType InPoseType)
```

AST · строки 76–79

```
78 Возвращает StaticEnum<EIdentityPoseType>()->GetDisplayNameTextByValue(static_cast<int64>(InPoseType)).ToString()
```

<a id="sym-480727"></a>

## UMetaHumanIdentityPose::UMetaHumanIdentityPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 81 · function

```
UMetaHumanIdentityPose::UMetaHumanIdentityPose()
```

AST · строки 81–87

```
82 Инициализирует — : Super{} , bFitEyes{ false } , PoseTransform{ FTransform::Identity } , ManualTeethDepthOffset{ 0 }
86 Пустое тело функции.
```

<a id="sym-480728"></a>

## UMetaHumanIdentityPose::PostInitProperties

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 89 · function

```
void UMetaHumanIdentityPose::PostInitProperties()
```

AST · строки 89–94

```
91 Вызывает Super::PostInitProperties()
93 Вызывает LoadDefaultTracker()
```

<a id="sym-480729"></a>

## UMetaHumanIdentityPose::GetPoseIcon

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 96 · function

```
FSlateIcon UMetaHumanIdentityPose::GetPoseIcon() const
```

AST · строки 96–108

```
98 Объявляет — const FString PoseTypeName = PoseTypeAsString(PoseType);
99 Объявляет — const auto PoseTypeNameAnsiChar = StringCast<ANSICHAR>(*PoseTypeName);
102 Объявляет — const FName PoseIconName = FAppStyle::Get().Join("Identity.Pose.", PoseTypeNameAnsiChar.Get());
104 Объявляет — FMetaHumanIdentityStyle& Style = FMetaHumanIdentityStyle::Get();
105 Объявляет — const FName& StyleSetName = Style.GetStyleSetName();
107 Возвращает FSlateIcon{ StyleSetName, PoseIconName }
```

<a id="sym-480730"></a>

## UMetaHumanIdentityPose::GetPoseTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 110 · function

```
FText UMetaHumanIdentityPose::GetPoseTooltip() const
```

AST · строки 110–121

```
112 Если (PoseType == EIdentityPoseType::Neutral)
114   Возвращает LOCTEXT("IdentityTreePoseNeutralTooltip", "Neutral Pose\nHolds Capture Data representing a head with the neutral facial expression\nProvides tools for Tracking to produce Marker Curves, which are then used\nby MetaHuman Identity Solve command to conform the Template Mesh\nto the given Capture Data.")
116 Иначе
116   Если (PoseType == EIdentityPoseType::Teeth)
118     Возвращает LOCTEXT("IdentityTreePoseBaseTooltip", "Teeth Pose\nHolds Capture Data used for teeth registration and provides tools for tracking the Markers for teeth.\nThe results are used by the Fit Teeth command to adjust the teeth of Skeletal Mesh.\nThe facial expression should show teeth with the jaw closed.\nNOTE: Before using Fit Teeth command, first use Mesh to MetaHuman command to obtain Skeletal Mesh.\nIf teeth are tracked before Mesh to MetaHuman command is used, Fit Teeth will be done automatically")
120 Возвращает LOCTEXT("IdentityTreePoseCustomTooltip", "Custom Pose for the Face")
```

<a id="sym-480731"></a>

## UMetaHumanIdentityPose::SetCaptureData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 123 · function

```
void UMetaHumanIdentityPose::SetCaptureData(UCaptureData * InCaptureData)
```

AST · строки 123–138

```
125 Если (CaptureData != InCaptureData)
127   Записывает в CaptureData значение InCaptureData
129   Записывает в bIsCaptureDataValid значение ((CaptureData != nullptr) && CaptureData->IsInitialized(ECaptureDataInitializedCheck::Full))
131   Вызывает Camera.Reset()
132   Вызывает UFootageCaptureData::PopulateCameraNames(Cast<UFootageCaptureData>(CaptureData), Camera, CameraNames)
134   Вызывает RegisterCaptureDataInternalsChangedDelegate()
135   Объявляет — const bool bResetRanges = true;
136   Вызывает HandleCaptureDataChanged(bResetRanges)
```

<a id="sym-480732"></a>

## UMetaHumanIdentityPose::GetCaptureData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 140 · function

```
UCaptureData * UMetaHumanIdentityPose::GetCaptureData() const
```

AST · строки 140–143

```
142 Возвращает CaptureData
```

<a id="sym-480733"></a>

## UMetaHumanIdentityPose::IsCaptureDataValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 145 · function

```
bool UMetaHumanIdentityPose::IsCaptureDataValid() const
```

AST · строки 145–148

```
147 Возвращает bIsCaptureDataValid
```

<a id="sym-480734"></a>

## UMetaHumanIdentityPose::AddNewPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 150 · function

```
UMetaHumanIdentityPromotedFrame * UMetaHumanIdentityPose::AddNewPromotedFrame(int32 & OutPromotedFrameIndex)
```

AST · строки 150–169

```
152 Если (PromotedFrameClass != nullptr)
154   Если (UMetaHumanIdentityPromotedFrame* PromotedFrame = NewObject<UMetaHumanIdentityPromotedFrame>(this, PromotedFrameClass, NAME_None, RF_Transactional))
156     Если (IsDefaultTrackerValid())
159       Записывает в PromotedFrame->ContourTracker значение DefaultTracker
162     Записывает в OutPromotedFrameIndex значение PromotedFrames.Add(PromotedFrame)
164     Возвращает PromotedFrame
168 Возвращает nullptr
```

<a id="sym-480735"></a>

## UMetaHumanIdentityPose::RemovePromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 171 · function

```
void UMetaHumanIdentityPose::RemovePromotedFrame(UMetaHumanIdentityPromotedFrame * InPromotedFrame)
```

AST · строки 171–177

```
173 Если (InPromotedFrame != nullptr)
175   Вызывает PromotedFrames.RemoveSingle(InPromotedFrame)
```

<a id="sym-480736"></a>

## UMetaHumanIdentityPose::IsDefaultTrackerValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 179 · function

```
bool UMetaHumanIdentityPose::IsDefaultTrackerValid() const
```

AST · строки 179–182

```
181 Возвращает (DefaultTracker != nullptr) && DefaultTracker->CanProcess()
```

<a id="sym-480737"></a>

## UMetaHumanIdentityPose::GetAllPromotedFramesWithValidContourData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 184 · function

```
TArray<UMetaHumanIdentityPromotedFrame * > UMetaHumanIdentityPose::GetAllPromotedFramesWithValidContourData() const
```

AST · строки 184–196

```
186 Объявляет — TArray<UMetaHumanIdentityPromotedFrame*> ValidPromotedFrames;
187 Перебор — for (UMetaHumanIdentityPromotedFrame* PromotedFrame : PromotedFrames)
189   Если (PromotedFrame->bUseToSolve && PromotedFrame->FrameContoursContainActiveData())
191     Вызывает ValidPromotedFrames.Add(PromotedFrame)
195 Возвращает ValidPromotedFrames
```

<a id="sym-480738"></a>

## UMetaHumanIdentityPose::GetValidContourDataFramesFrontFirst

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 198 · function

```
TArray<UMetaHumanIdentityPromotedFrame * > UMetaHumanIdentityPose::GetValidContourDataFramesFrontFirst() const
```

AST · строки 198–228

```
200 Объявляет — bool bValidFramesFound = false;
201 Объявляет — TArray<UMetaHumanIdentityPromotedFrame*> ValidPromotedFrames;
204 Если (PromotedFrames.Num() == 1 && PromotedFrames.Last()->bUseToSolve && PromotedFrames.Last()->bIsFrontView && PromotedFrames.Last()->FrameContoursContainActiveData())
206   Вызывает ValidPromotedFrames.Add(PromotedFrames.Last())
207   Записывает в bValidFramesFound значение true
209 Иначе
209   Если (PromotedFrames.Num() > 0)
211     Перебор — for (UMetaHumanIdentityPromotedFrame* PromotedFrame : PromotedFrames)
213       Если (PromotedFrame->bUseToSolve && PromotedFrame->FrameContoursContainActiveData() && PromotedFrame->bIsFrontView)
215         Вызывает ValidPromotedFrames.EmplaceAt(0, PromotedFrame)
216         Записывает в bValidFramesFound значение true
217         Переходит к следующей итерации — continue;
220       Если (PromotedFrame->bUseToSolve && PromotedFrame->FrameContoursContainActiveData())
222         Вызывает ValidPromotedFrames.Add(PromotedFrame)
227 Возвращает bValidFramesFound ? ValidPromotedFrames : TArray<UMetaHumanIdentityPromotedFrame*>()
```

<a id="sym-480739"></a>

## UMetaHumanIdentityPose::GetFrontalViewPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 230 · function

```
UMetaHumanIdentityPromotedFrame * UMetaHumanIdentityPose::GetFrontalViewPromotedFrame() const
```

AST · строки 230–241

```
232 Перебор — for (UMetaHumanIdentityPromotedFrame* PromotedFrame : PromotedFrames)
234   Если (PromotedFrame->bIsFrontView)
236     Возвращает PromotedFrame
240 Возвращает nullptr
```

<a id="sym-480740"></a>

## UMetaHumanIdentityPose::GetHeadAlignment

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 243 · function

```
const FTransform & UMetaHumanIdentityPose::GetHeadAlignment(int32 InFrameIndex)
```

Границы Ctags · строки 243–247

```
245 Вызывает check(InFrameIndex < PromotedFrames.Num())
246 Возвращает PromotedFrames[InFrameIndex]->HeadAlignment
```

<a id="sym-480741"></a>

## UMetaHumanIdentityPose::SetHeadAlignment

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 249 · function

```
void UMetaHumanIdentityPose::SetHeadAlignment(const FTransform & InTransform,int32 InFrameIndex)
```

AST · строки 249–267

```
251 Если (InFrameIndex == INDEX_NONE)
253   Перебор — for (UMetaHumanIdentityPromotedFrame* PromotedFrame : PromotedFrames)
255     Записывает в PromotedFrame->bIsHeadAlignmentSet значение true
256     Записывает в PromotedFrame->HeadAlignment значение InTransform
259 Иначе
261   Если (InFrameIndex < PromotedFrames.Num())
263     Записывает в PromotedFrames[InFrameIndex]->bIsHeadAlignmentSet значение true
264     Записывает в PromotedFrames[InFrameIndex]->HeadAlignment значение InTransform
```

<a id="sym-480742"></a>

## UMetaHumanIdentityPose::LoadDefaultTracker

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 269 · function

```
void UMetaHumanIdentityPose::LoadDefaultTracker()
```

AST · строки 269–275

```
271 Если (DefaultTracker == nullptr)
273   Записывает в DefaultTracker значение UMetaHumanFaceContourTrackerAsset::LoadDefaultTracker()
```

<a id="sym-480743"></a>

## UMetaHumanIdentityPose::UpdateCaptureDataSceneComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 277 · function

```
void UMetaHumanIdentityPose::UpdateCaptureDataSceneComponent()
```

AST · строки 277–306

```
279 Если (CaptureData != nullptr && CaptureData->IsInitialized(ECaptureDataInitializedCheck::Full))
281   Ветка препроцессора — #if WITH_EDITOR
282     Записывает в CaptureDataSceneComponent значение MetaHumanCaptureDataUtils::CreatePreviewComponent(CaptureData, this)
283     Ветка препроцессора — #else
284       Записывает в CaptureDataSceneComponent значение nullptr
287   Если (CaptureData->IsA<UMeshCaptureData>())
291     Вызывает CaptureDataSceneComponent->SetWorldTransform(PoseTransform)
295   Вызывает HandleCaptureDataSceneComponentTransformChanged()
298   Вызывает RegisterCaptureDataSceneComponentTransformChanged()
300 Иначе
300   Если (CaptureDataSceneComponent != nullptr)
303     Вызывает CaptureDataSceneComponent->DestroyComponent()
304     Записывает в CaptureDataSceneComponent значение nullptr
```

<a id="sym-480744"></a>

## UMetaHumanIdentityPose::PostLoad

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 308 · function

```
void UMetaHumanIdentityPose::PostLoad()
```

AST · строки 308–328

```
310 Вызывает Super::PostLoad()
312 Записывает в bIsCaptureDataValid значение ((CaptureData != nullptr) && CaptureData->IsInitialized(ECaptureDataInitializedCheck::Full))
314 Вызывает RegisterCaptureDataInternalsChangedDelegate()
315 Вызывает RegisterCaptureDataSceneComponentTransformChanged()
318 Вызывает UpdateCaptureDataSceneComponent()
321 Вызывает NotifyPoseTransformChanged()
324 Вызывает UpdateCaptureDataConfigName()
326 Вызывает UFootageCaptureData::PopulateCameraNames(Cast<UFootageCaptureData>(CaptureData), Camera, CameraNames)
327 Вызывает UpdateRateMatchingDropFrames()
```

<a id="sym-480745"></a>

## UMetaHumanIdentityPose::PreEditChange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 332 · function

```
void UMetaHumanIdentityPose::PreEditChange(FEditPropertyChain & InPropertyAboutToChange)
```

AST · строки 332–338

```
334 Вызывает Super::PreEditChange(InPropertyAboutToChange)
336 Записывает в PreviousTimecodeAlignment значение TimecodeAlignment
337 Записывает в PreviousCamera значение Camera
```

<a id="sym-480746"></a>

## UMetaHumanIdentityPose::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 340 · function

```
void UMetaHumanIdentityPose::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 340–426

```
342 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
344 Если (FProperty* Property = InPropertyChangedEvent.Property)
346   Объявляет — const FName PropertyName = *Property->GetName();
348   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, CaptureData))
350     Записывает в bIsCaptureDataValid значение ((CaptureData != nullptr) && CaptureData->IsInitialized(ECaptureDataInitializedCheck::Full))
352     Вызывает Camera.Reset()
353     Вызывает UFootageCaptureData::PopulateCameraNames(Cast<UFootageCaptureData>(CaptureData), Camera, CameraNames)
355     Вызывает RegisterCaptureDataInternalsChangedDelegate()
356     Объявляет — const bool bResetRanges = true;
357     Вызывает HandleCaptureDataChanged(bResetRanges)
359   Иначе
359     Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, Camera))
361       Вызывает UFootageCaptureData::PopulateCameraNames(Cast<UFootageCaptureData>(CaptureData), Camera, CameraNames)
363       Объявляет — bool bCameraChanged = Camera != PreviousCamera;
365       Если (bCameraChanged && !PromotedFrames.IsEmpty())
367         Объявляет — FSuppressableWarningDialog::FSetupInfo Info( LOCTEXT("ChangeIdentityCamera", "Changing the camera will delete promoted frames"), LOCTEXT("ChangeIdentityCameraTitle", "Change camera"), TEXT("ChangeIdentityCameraAlignment"));
372         Записывает в Info.ConfirmText значение LOCTEXT("ChangeIdentityCamera_ConfirmText", "Ok")
373         Записывает в Info.CancelText значение LOCTEXT("ChangeIdentityCamera_CancelText", "Cancel")
375         Объявляет — FSuppressableWarningDialog ShouldChangeCameraDialog(Info);
376         Объявляет — FSuppressableWarningDialog::EResult UserInput = ShouldChangeCameraDialog.ShowModal();
378         Если (UserInput == FSuppressableWarningDialog::EResult::Cancel)
380           Записывает в Camera значение PreviousCamera
381           Записывает в bCameraChanged значение false
385       Если (bCameraChanged)
387         Объявляет — const bool bResetRanges = false;
388         Вызывает HandleCaptureDataChanged(bResetRanges)
391     Иначе
391       Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, PoseTransform))
393         Вызывает NotifyPoseTransformChanged()
395       Иначе
395         Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, TimecodeAlignment))
397           Объявляет — bool bTimecodeAlignmentChanged = true;
399           Если (!PromotedFrames.IsEmpty())
401             Объявляет — FSuppressableWarningDialog::FSetupInfo Info( LOCTEXT("ChangeIdentityTimecodeAlignment", "Changing the timecode alignment will delete promoted frames\n"), LOCTEXT("ChangeIdentityTimecodeAlignmentTitle", "Change timecode alignment"), TEXT("ChangeIdentityTimecodeAlignment"));
406             Записывает в Info.ConfirmText значение LOCTEXT("ChangeIdentityTimecode_ConfirmText", "OK")
407             Записывает в Info.CancelText значение LOCTEXT("ChangeIdentityTimecode_CancelText", "Cancel")
409             Объявляет — FSuppressableWarningDialog ShouldChangeTimecodeAlignmentDialog(Info);
410             Объявляет — FSuppressableWarningDialog::EResult UserInput = ShouldChangeTimecodeAlignmentDialog.ShowModal();
412             Если (UserInput == FSuppressableWarningDialog::EResult::Cancel)
414               Записывает в TimecodeAlignment значение PreviousTimecodeAlignment
415               Записывает в bTimecodeAlignmentChanged значение false
419           Если (bTimecodeAlignmentChanged)
421             Объявляет — const bool bResetRanges = true;
422             Вызывает HandleCaptureDataChanged(bResetRanges)
```

<a id="sym-480747"></a>

## UMetaHumanIdentityPose::PostTransacted

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 428 · function

```
void UMetaHumanIdentityPose::PostTransacted(const FTransactionObjectEvent & InTransactionEvent)
```

AST · строки 428–463

```
430 Вызывает Super::PostTransacted(InTransactionEvent)
432 Если (InTransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
434   Объявляет — const FPermissionListOwners& ChangedProperties = InTransactionEvent.GetChangedProperties();
436   Если (ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(ThisClass, CaptureData)))
438     Записывает в bIsCaptureDataValid значение ((CaptureData != nullptr) && CaptureData->IsInitialized(ECaptureDataInitializedCheck::Full))
440     Вызывает UFootageCaptureData::PopulateCameraNames(Cast<UFootageCaptureData>(CaptureData), Camera, CameraNames)
442     Вызывает RegisterCaptureDataInternalsChangedDelegate()
443     Объявляет — const bool bResetRanges = true;
444     Вызывает HandleCaptureDataChanged(bResetRanges)
446   Иначе
446     Если (ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(ThisClass, Camera)))
448       Вызывает UFootageCaptureData::PopulateCameraNames(Cast<UFootageCaptureData>(CaptureData), Camera, CameraNames)
450       Объявляет — const bool bResetRanges = false;
451       Вызывает HandleCaptureDataChanged(bResetRanges)
453     Иначе
453       Если (ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(ThisClass, TimecodeAlignment)))
455         Объявляет — const bool bResetRanges = true;
456         Вызывает HandleCaptureDataChanged(bResetRanges)
458       Иначе
458         Если (ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(ThisClass, PoseTransform)))
460           Вызывает NotifyPoseTransformChanged()
```

<a id="sym-480748"></a>

## UMetaHumanIdentityPose::NotifyCaptureDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 467 · function

```
void UMetaHumanIdentityPose::NotifyCaptureDataChanged(bool bInResetRanges)
```

AST · строки 467–497

```
469 Если (CaptureData != nullptr)
471   Объявляет — TSubclassOf<UMetaHumanIdentityPromotedFrame> NewPromotedFrameClass = nullptr;
473   Если (CaptureData->IsA<UMeshCaptureData>())
475     Записывает в NewPromotedFrameClass значение UMetaHumanIdentityCameraFrame::StaticClass()
477   Иначе
477     Если (CaptureData->IsA<UFootageCaptureData>())
479       Записывает в NewPromotedFrameClass значение UMetaHumanIdentityFootageFrame::StaticClass()
482   Если (PromotedFrameClass != NewPromotedFrameClass)
484     Записывает в PromotedFrameClass значение NewPromotedFrameClass
487 Иначе
490   Записывает в PromotedFrameClass значение nullptr
494 Вызывает PromotedFrames.Empty()
496 Вызывает OnCaptureDataChangedDelegate.Broadcast(bInResetRanges)
```

<a id="sym-480749"></a>

## UMetaHumanIdentityPose::NotifyPoseTransformChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 499 · function

```
void UMetaHumanIdentityPose::NotifyPoseTransformChanged()
```

AST · строки 499–507

```
501 Если (CaptureDataSceneComponent != nullptr)
503   Вызывает CaptureDataSceneComponent->SetWorldTransform(PoseTransform)
504   Вызывает CaptureDataSceneComponent->UpdateComponentToWorld()
505   Вызывает CaptureDataSceneComponent->TransformUpdated.Broadcast(CaptureDataSceneComponent, EUpdateTransformFlags::None, ETeleportType::None)
```

<a id="sym-480750"></a>

## UMetaHumanIdentityPose::HandleCaptureDataChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 509 · function

```
void UMetaHumanIdentityPose::HandleCaptureDataChanged(bool bInResetRanges)
```

AST · строки 509–517

```
511 Вызывает UpdateCaptureDataSceneComponent()
513 Вызывает NotifyCaptureDataChanged(bInResetRanges)
515 Вызывает UpdateCaptureDataConfigName()
516 Вызывает UpdateRateMatchingDropFrames()
```

<a id="sym-480751"></a>

## UMetaHumanIdentityPose::HandleCaptureDataSceneComponentTransformChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 519 · function

```
void UMetaHumanIdentityPose::HandleCaptureDataSceneComponentTransformChanged()
```

AST · строки 519–525

```
521 Если (CaptureDataSceneComponent != nullptr)
523   Записывает в PoseTransform значение CaptureDataSceneComponent->GetComponentTransform()
```

<a id="sym-480752"></a>

## UMetaHumanIdentityPose::RegisterCaptureDataInternalsChangedDelegate

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 527 · function

```
void UMetaHumanIdentityPose::RegisterCaptureDataInternalsChangedDelegate()
```

AST · строки 527–537

```
529 Если (CaptureData != nullptr)
531   Если (!CaptureData->OnCaptureDataInternalsChanged().IsBoundToObject(this))
533     Объявляет — const bool bResetRanges = true;
534     Вызывает CaptureData->OnCaptureDataInternalsChanged().AddUObject(this, &UMetaHumanIdentityPose::HandleCaptureDataChanged, bResetRanges)
```

<a id="sym-480753"></a>

## UMetaHumanIdentityPose::RegisterCaptureDataSceneComponentTransformChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 539 · function

```
void UMetaHumanIdentityPose::RegisterCaptureDataSceneComponentTransformChanged()
```

AST · строки 539–551

```
541 Если (CaptureDataSceneComponent != nullptr)
543   Вызывает CaptureDataSceneComponent->TransformUpdated.AddWeakLambda(this, [this](class USceneComponent* InRootComponent, EUpdateTransformFlags, ETeleportType) { if (InRootComponent == CaptureDataSceneComponent) { HandleCaptureDataSceneComponentTransformChanged(); } })
```

<a id="sym-480754"></a>

## UMetaHumanIdentityPose::RegisterCaptureDataSceneComponentTransformChanged::__anon47ba01c40102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 544 · function

```
UMetaHumanIdentityPose::RegisterCaptureDataSceneComponentTransformChanged::__anon47ba01c40102(class USceneComponent* InRootComponent, EUpdateTransformFlags, ETeleportType)
```

Лямбда AST · строки 544–549

```
543 Захват лямбды — [this]
545 Если (InRootComponent == CaptureDataSceneComponent)
547   Вызывает HandleCaptureDataSceneComponentTransformChanged()
```

<a id="sym-480755"></a>

## UMetaHumanIdentityPose::UpdateCaptureDataConfigName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 553 · function

```
void UMetaHumanIdentityPose::UpdateCaptureDataConfigName()
```

AST · строки 553–567

```
555 Вызывает check(GetOuter()->IsA(UMetaHumanIdentityFace::StaticClass()))
557 Объявляет — UMetaHumanIdentityFace* Face = Cast<UMetaHumanIdentityFace>(GetOuter());
559 Если (Face && Face->DefaultSolver)
561   Вызывает Face->DefaultSolver->GetConfigDisplayName(CaptureData, CaptureDataConfig)
563 Иначе
565   Записывает в CaptureDataConfig значение TEXT("")
```

<a id="sym-480756"></a>

## UMetaHumanIdentityPose::UpdateRateMatchingDropFrames

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 569 · function

```
void UMetaHumanIdentityPose::UpdateRateMatchingDropFrames()
```

AST · строки 569–608

```
571 Объявляет — using namespace UE::MetaHuman;
572 Объявляет — using namespace UE::MetaHuman::Private;
574 Записывает в RateMatchingDropFrameRanges значение {}
576 Объявляет — const UFootageCaptureData* FootageCaptureData = Cast<UFootageCaptureData>(CaptureData);
578 Если (!IsValid(FootageCaptureData) || FootageCaptureData->ImageSequences.IsEmpty() || !FootageCaptureData->ImageSequences[0])
580   Завершает вызов без значения
583 Объявляет — const FFrameRate TargetFrameRate = FootageCaptureData->ImageSequences[0]->FrameRateOverride;
585 Объявляет — TArray<FSequencedImageTrackInfo> SequencedImageTrackInfos = CreateSequencedImageTrackInfos(FootageCaptureData, TargetFrameRate, TimecodeAlignment);
587 Если (SequencedImageTrackInfos.IsEmpty())
589   Завершает вызов без значения
592 Объявляет — const bool bTracksHaveDifferentFrameRates = TracksHaveDifferentFrameRates(SequencedImageTrackInfos);
593 Объявляет — const bool bTracksHaveCompatibleFrameRates = TracksHaveCompatibleFrameRates(SequencedImageTrackInfos);
595 Если (bTracksHaveDifferentFrameRates && bTracksHaveCompatibleFrameRates)
597   Объявляет — const TArray<FFrameNumber> RateMatchingDropFrames = CalculateRateMatchingDropFrames(TargetFrameRate, MoveTemp(SequencedImageTrackInfos));
598   Записывает в RateMatchingDropFrameRanges значение PackIntoFrameRanges(RateMatchingDropFrames)
600   Вызывает UE_LOGF( LogMetaHumanIdentity, Warning, "Detected mismatch in image media frame rates. We need to exclude some frames to make sure everything is paired up correctly, " "you will not be able to promote these frames in the identity (%ls)", *GetPathName() )
```

<a id="sym-480757"></a>

## UMetaHumanIdentityPose::GetIsFrameValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 610 · function

```
UMetaHumanIdentityPose::ECurrentFrameValid UMetaHumanIdentityPose::GetIsFrameValid(int32 InFrameNumber,const TRange<FFrameNumber> & InProcessingFrameRange,const TMap<TWeakObjectPtr<UObject>,TRange<FFrameNumber>> & InMediaFrameRanges) const
```

AST · строки 610–648

```
612 Объявляет — using namespace UE::MetaHuman;
614 Если (UFootageCaptureData* FootageData = Cast<UFootageCaptureData>(CaptureData))
616   Если (!FootageData->ImageSequences.IsEmpty() && FootageData->ImageSequences[0] && !InMediaFrameRanges.IsEmpty())
618     Если (InFrameNumber >= InProcessingFrameRange.GetLowerBoundValue().Value && InFrameNumber < InProcessingFrameRange.GetUpperBoundValue().Value)
620       Объявляет — TArray<FFrameRange> ExcludedFrames = FootageData->CaptureExcludedFrames;
621       Обновляет ExcludedFrames операцией += с RateMatchingDropFrameRanges
623       Если (!FFrameRange::ContainsFrame(InFrameNumber, ExcludedFrames))
625         Возвращает ECurrentFrameValid::Valid
627       Иначе
629         Возвращает ECurrentFrameValid::Invalid_Excluded
632     Иначе
634       Возвращает ECurrentFrameValid::Invalid_NoRGBOrDepth
637   Иначе
639     Возвращает ECurrentFrameValid::Invalid_NoFootage
642 Иначе
642   Если (UMeshCaptureData* MeshData = Cast<UMeshCaptureData>(CaptureData))
644     Возвращает ECurrentFrameValid::Valid
647 Возвращает ECurrentFrameValid::Invalid_NoCaptureData
```

<a id="sym-480758"></a>

## UMetaHumanIdentityPose::GetRateMatchingExcludedFrameRanges

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 650 · function

```
TArray<FFrameRange> UMetaHumanIdentityPose::GetRateMatchingExcludedFrameRanges() const
```

AST · строки 650–653

```
652 Возвращает RateMatchingDropFrameRanges
```

<a id="sym-480759"></a>

## UMetaHumanIdentityPose::GetIsFrameValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPose.cpp, строка 655 · function

```
UMetaHumanIdentityPose::ECurrentFrameValid UMetaHumanIdentityPose::GetIsFrameValid(int32 InFrameNumber) const
```

AST · строки 655–674

```
657 Если (UFootageCaptureData* FootageData = Cast<UFootageCaptureData>(CaptureData))
659   Объявляет — const FFrameRate FrameRate = FootageData->ImageSequences[0]->FrameRateOverride;
661   Объявляет — TRange<FFrameNumber> ProcessingFrameRange = TRange<FFrameNumber>(0, 0);
662   Объявляет — TMap<TWeakObjectPtr<UObject>, TRange<FFrameNumber>> MediaFrameRanges;
663   Объявляет — TRange<FFrameNumber> MaxFrameRange;
664   Вызывает FootageData->GetFrameRanges(FrameRate, TimecodeAlignment, false, MediaFrameRanges, ProcessingFrameRange, MaxFrameRange)
666   Возвращает GetIsFrameValid(InFrameNumber, ProcessingFrameRange, MediaFrameRanges)
668 Иначе
668   Если (UMeshCaptureData* MeshData = Cast<UMeshCaptureData>(CaptureData))
670     Возвращает ECurrentFrameValid::Valid
673 Возвращает ECurrentFrameValid::Invalid_NoCaptureData
```

<a id="sym-480760"></a>

## UMetaHumanIdentityPromotedFrame::UMetaHumanIdentityPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPromotedFrames.cpp, строка 19 · function

```
UMetaHumanIdentityPromotedFrame::UMetaHumanIdentityPromotedFrame()
```

AST · строки 19–29

```
20 Инициализирует — : Super{} , bIsHeadAlignmentSet{ false } , bUseToSolve{ true } , bIsNavigationLocked{ false } , bTrackOnChange{ false } , bIsFrontView{false}
27 Записывает в ContourData значение CreateDefaultSubobject<UMetaHumanContourData>(TEXT("ContourData"))
28 Записывает в CurveDataController значение MakeShared<FMetaHumanCurveDataController>(ContourData)
```

<a id="sym-480761"></a>

## UMetaHumanIdentityPromotedFrame::PostLoad

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPromotedFrames.cpp, строка 31 · function

```
void UMetaHumanIdentityPromotedFrame::PostLoad()
```

AST · строки 31–36

```
33 Вызывает Super::PostLoad()
34 Вызывает CurveDataController->GenerateDrawDataForDensePoints()
35 Вызывает CurveDataController->GenerateCurvesFromControlVertices()
```

<a id="sym-480762"></a>

## UMetaHumanIdentityPromotedFrame::InitializeMarkersFromParsedConfig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPromotedFrames.cpp, строка 38 · function

```
void UMetaHumanIdentityPromotedFrame::InitializeMarkersFromParsedConfig(const FFrameTrackingContourData & InContourData,const FString & InConfigVersion)
```

Передаёт управление CurveDataController->InitializeContoursFromConfig с аргументами InContourData, InConfigVersion. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает CurveDataController->InitializeContoursFromConfig(InContourData, InConfigVersion)
```

<a id="sym-480763"></a>

## UMetaHumanIdentityPromotedFrame::UpdateContourDataFromFrameTrackingContours

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPromotedFrames.cpp, строка 43 · function

```
void UMetaHumanIdentityPromotedFrame::UpdateContourDataFromFrameTrackingContours(const FFrameTrackingContourData & InContourData,bool bUpdateCurveStates) const
```

Передаёт управление CurveDataController->UpdateFromContourData с аргументами InContourData, bUpdateCurveStates. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает CurveDataController->UpdateFromContourData(InContourData, bUpdateCurveStates)
```

<a id="sym-480764"></a>

## UMetaHumanIdentityPromotedFrame::UpdateContourDataForIndividualCurves

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPromotedFrames.cpp, строка 48 · function

```
void UMetaHumanIdentityPromotedFrame::UpdateContourDataForIndividualCurves(const FFrameTrackingContourData & InContourData) const
```

Передаёт управление CurveDataController->UpdateIndividualCurves с аргументами InContourData. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает CurveDataController->UpdateIndividualCurves(InContourData)
```

<a id="sym-480765"></a>

## UMetaHumanIdentityPromotedFrame::FrameContoursContainActiveData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPromotedFrames.cpp, строка 53 · function

```
bool UMetaHumanIdentityPromotedFrame::FrameContoursContainActiveData() const
```

AST · строки 53–56

```
55 Возвращает ContourData && ContourData->FrameTrackingContourData.ContainsActiveData()
```

<a id="sym-480766"></a>

## UMetaHumanIdentityPromotedFrame::AreActiveCurvesValidForConforming

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPromotedFrames.cpp, строка 58 · function

```
bool UMetaHumanIdentityPromotedFrame::AreActiveCurvesValidForConforming(const FBox2D & InTexCanvas) const
```

AST · строки 58–75

```
60 Перебор — for (const TPair<FString, FTrackingContour>& Contour : ContourData->FrameTrackingContourData.TrackingContours)
62   Если (Contour.Value.State.bActive)
64     Перебор — for (const FVector2D& Point : Contour.Value.DensePoints)
66       Если (!InTexCanvas.IsInside(Point))
68         Возвращает false
74 Возвращает true
```

<a id="sym-480767"></a>

## UMetaHumanIdentityPromotedFrame::DiagnosticsIndicatesProcessingIssue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPromotedFrames.cpp, строка 78 · function

```
bool UMetaHumanIdentityPromotedFrame::DiagnosticsIndicatesProcessingIssue(float InMinimumDepthMapFaceCoverage,float InMinimumDepthMapFaceWidth,FText & OutDiagnosticsWarningMessage) const
```

AST · строки 78–120

```
80 Объявляет — bool bDiagnosticsIndicatesIssue = false;
83 Если (GetFrameTrackingContourData() == nullptr || !GetFrameTrackingContourData()->ContainsActiveData())
85   Записывает в OutDiagnosticsWarningMessage значение FText::Format(LOCTEXT("PromotedFrameFaceTrackingWarning", "Failed to track facial contours in the promoted frame."), InMinimumDepthMapFaceCoverage)
87   Записывает в bDiagnosticsIndicatesIssue значение true
89 Иначе
93   Если (DepthMapDiagnostics.NumFacePixels == 0 || static_cast<float>(DepthMapDiagnostics.NumFaceValidDepthMapPixels) / DepthMapDiagnostics.NumFacePixels * 100 < InMinimumDepthMapFaceCoverage)
96     Записывает в OutDiagnosticsWarningMessage значение FText::Format(LOCTEXT("PromotedFrameFaceDepthMapDiagnosticsWarning1", "The promoted frame contained less than {0}% valid depth-map pixels in the region of the face.\nPlease check the depth-map and ensure that there is adequate coverage in the region of the face; you may need to re-ingest your capture data with better Min Distance and/or Max Distance properties set in the CaptureSource asset in order to fix this."), InMinimumDepthMapFaceCoverage)
98     Записывает в bDiagnosticsIndicatesIssue значение true
102   Если (DepthMapDiagnostics.FaceWidthInPixels < InMinimumDepthMapFaceWidth)
104     Записывает в bDiagnosticsIndicatesIssue значение true
105     Объявляет — FText FaceWidthDiagnosticsWarningMessage = FText::Format(LOCTEXT("PromotedFrameFaceWidthDiagnosticsWarningMessage", "The promoted frame contained a face of width less than {0} pixels in the depth-map.\nPlease ensure that the face covers a larger area of the image in order to obtain good animation results."), InMinimumDepthMapFaceWidth);
108     Если (OutDiagnosticsWarningMessage.ToString().Len() > 0)
110       Записывает в OutDiagnosticsWarningMessage значение FText::FromString(OutDiagnosticsWarningMessage.ToString() + TEXT("\n\n") + FaceWidthDiagnosticsWarningMessage.ToString())
112     Иначе
114       Записывает в OutDiagnosticsWarningMessage значение FaceWidthDiagnosticsWarningMessage
119 Возвращает bDiagnosticsIndicatesIssue
```

<a id="sym-480768"></a>

## UMetaHumanIdentityPromotedFrame::GetFrameTrackingContourData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPromotedFrames.cpp, строка 123 · function

```
const FFrameTrackingContourData * UMetaHumanIdentityPromotedFrame::GetFrameTrackingContourData() const
```

Применяет унарный оператор & к ContourData->FrameTrackingContourData и возвращает результат.

AST · строки 123–126

```
125 Возвращает &ContourData->FrameTrackingContourData
```

<a id="sym-480769"></a>

## UMetaHumanIdentityPromotedFrame::GetCurveDataController

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPromotedFrames.cpp, строка 128 · function

```
TSharedPtr<FMetaHumanCurveDataController> UMetaHumanIdentityPromotedFrame::GetCurveDataController() const
```

AST · строки 128–131

```
130 Возвращает CurveDataController
```

<a id="sym-480770"></a>

## UMetaHumanIdentityPromotedFrame::CanTrack

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPromotedFrames.cpp, строка 133 · function

```
bool UMetaHumanIdentityPromotedFrame::CanTrack() const
```

AST · строки 133–136

```
135 Возвращает ContourTracker != nullptr && ContourTracker->CanProcess()
```

<a id="sym-480771"></a>

## UMetaHumanIdentityPromotedFrame::IsTrackingOnChange

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPromotedFrames.cpp, строка 138 · function

```
bool UMetaHumanIdentityPromotedFrame::IsTrackingOnChange() const
```

AST · строки 138–141

```
140 Возвращает bTrackOnChange
```

<a id="sym-480772"></a>

## UMetaHumanIdentityPromotedFrame::IsTrackingManually

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPromotedFrames.cpp, строка 143 · function

```
bool UMetaHumanIdentityPromotedFrame::IsTrackingManually() const
```

Возвращает результат применения оператора ! к bTrackOnChange.

AST · строки 143–146

```
145 Возвращает !bTrackOnChange
```

<a id="sym-480773"></a>

## UMetaHumanIdentityPromotedFrame::IsNavigationLocked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPromotedFrames.cpp, строка 148 · function

```
bool UMetaHumanIdentityPromotedFrame::IsNavigationLocked() const
```

AST · строки 148–151

```
150 Возвращает bIsNavigationLocked
```

<a id="sym-480774"></a>

## UMetaHumanIdentityPromotedFrame::SetNavigationLocked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPromotedFrames.cpp, строка 153 · function

```
void UMetaHumanIdentityPromotedFrame::SetNavigationLocked(bool bIsLocked)
```

AST · строки 153–161

```
155 Записывает в bIsNavigationLocked значение bIsLocked
157 Если (IsNavigationLocked())
159   Записывает в bTrackOnChange значение false
```

<a id="sym-480775"></a>

## UMetaHumanIdentityPromotedFrame::ToggleNavigationLocked

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPromotedFrames.cpp, строка 163 · function

```
void UMetaHumanIdentityPromotedFrame::ToggleNavigationLocked()
```

Передаёт управление SetNavigationLocked с аргументами !bIsNavigationLocked. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает SetNavigationLocked(!bIsNavigationLocked)
```

<a id="sym-480776"></a>

## UMetaHumanIdentityCameraFrame::UMetaHumanIdentityCameraFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPromotedFrames.cpp, строка 171 · function

```
UMetaHumanIdentityCameraFrame::UMetaHumanIdentityCameraFrame()
```

AST · строки 171–198

```
172 Инициализирует — : Super{} , ViewLocation{ 0.0, 1024.0, 512.0 } , ViewRotation{ -15.0, 90.0, 0.0 } , LookAtLocation{ FVector::ZeroVector } , CameraViewFOV{ 90.0f } , ViewMode{ EViewModeIndex::VMI_Lit }
181 Ветка препроцессора — #if WITH_EDITOR
182   Если (FProperty* ViewModeProperty = StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UMetaHumanIdentityCameraFrame, ViewMode)))
184     Объявляет — static const FName ValidEnumValuesName(TEXT("ValidEnumValues"));
185     Если (!ViewModeProperty->HasMetaData(ValidEnumValuesName))
189       Объявляет — FString ValidEnumValuesStr;
190       Перебор — for (const EViewModeIndex AllowViewMode : { EViewModeIndex::VMI_Lit, EViewModeIndex::VMI_Unlit, EViewModeIndex::VMI_LightingOnly })
192         Обновляет ValidEnumValuesStr операцией += с StaticEnum<EViewModeIndex>()->GetNameStringByValue(AllowViewMode) + TEXT(",")
194       Вызывает ViewModeProperty->SetMetaData(ValidEnumValuesName, *ValidEnumValuesStr)
```

<a id="sym-480777"></a>

## UMetaHumanIdentityCameraFrame::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPromotedFrames.cpp, строка 202 · function

```
void UMetaHumanIdentityCameraFrame::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 202–220

```
204 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
206 Если (FProperty* Property = InPropertyChangedEvent.MemberProperty)
208   Объявляет — const FName PropertyName = *Property->GetName();
210   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, ViewLocation) || PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, ViewRotation) || PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, LookAtLocation) || PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, CameraViewFOV) || PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, ViewMode) || PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, FixedEV100))
217     Вызывает OnCameraTransformChangedDelegate.ExecuteIfBound()
```

<a id="sym-480778"></a>

## UMetaHumanIdentityCameraFrame::GetCameraTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPromotedFrames.cpp, строка 224 · function

```
FTransform UMetaHumanIdentityCameraFrame::GetCameraTransform() const
```

AST · строки 224–227

```
226 Возвращает FTransform{ ViewRotation, ViewLocation }
```

<a id="sym-480779"></a>

## UMetaHumanIdentityCameraFrame::GetMinimalViewInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityPromotedFrames.cpp, строка 229 · function

```
FMinimalViewInfo UMetaHumanIdentityCameraFrame::GetMinimalViewInfo() const
```

AST · строки 229–239

```
231 Объявляет — FMinimalViewInfo ViewInfo;
232 Записывает в ViewInfo.Location значение ViewLocation
233 Записывает в ViewInfo.Rotation значение ViewRotation
234 Записывает в ViewInfo.FOV значение CameraViewFOV
235 Записывает в ViewInfo.AspectRatio значение UMetaHumanIdentityPromotedFrame::DefaultTrackerImageSize.X / UMetaHumanIdentityPromotedFrame::DefaultTrackerImageSize.Y
236 Записывает в ViewInfo.ProjectionMode значение ECameraProjectionMode::Perspective
238 Возвращает ViewInfo
```

<a id="sym-480780"></a>

## FMetaHumanIdentityStyle::FMetaHumanIdentityStyle

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityStyle.cpp, строка 64 · function

```
FMetaHumanIdentityStyle::FMetaHumanIdentityStyle()
```

AST · строки 64–200

```
65 Инициализирует — : FSlateStyleSet{ TEXT("MetaHumanIdentityStyle") }
67 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
68 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
69 Объявляет — const FVector2D Icon32x16(32.0f, 16.0f);
70 Объявляет — const FVector2D Thumb64x64(64.0f, 64.0f);
71 Объявляет — const FVector2D Thumb128x128(128.0f, 128.0f);
72 Объявляет — const FVector2D Thumb256x256(256.0f, 256.0f);
74 Вызывает SetContentRoot(IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME)->GetContentDir())
77 Вызывает Set("Identity.Tab.Parts", new IMAGE_BRUSH_SVG("Icons/IdentityPartsTab_16", Icon16x16))
78 Вызывает Set("Identity.Root", new IMAGE_BRUSH_SVG("Icons/IdentityRoot_16", Icon16x16))
79 Вызывает Set("Identity.Face.Part", new IMAGE_BRUSH_SVG("Icons/IdentityFacePart_16", Icon16x16))
80 Вызывает Set("Identity.Face.SkeletalMesh", new IMAGE_BRUSH_SVG("Icons/IdentityFaceSkeletalMesh_16", Icon16x16))
81 Вызывает Set("Identity.Face.ConformalMesh", new IMAGE_BRUSH_SVG("Icons/IdentityFaceConformalMesh_16", Icon16x16))
82 Вызывает Set("Identity.Face.Rig", new IMAGE_BRUSH_SVG("Icons/IdentityFaceSkeletalMesh_16", Icon16x16))
83 Вызывает Set("Identity.Face.Poses", new IMAGE_BRUSH_SVG("Icons/IdentityFacePoses_16", Icon16x16))
84 Вызывает Set("Identity.Body.Part", new IMAGE_BRUSH_SVG("Icons/IdentityBodyPart_16", Icon16x16))
85 Вызывает Set("Identity.Pose.Neutral", new IMAGE_BRUSH_SVG("Icons/IdentityFacePoseNeutral_16", Icon16x16))
86 Вызывает Set("Identity.Pose.Teeth", new IMAGE_BRUSH_SVG("Icons/IdentityFacePoseTeeth_16", Icon16x16))
87 Вызывает Set("Identity.Pose.Custom", new IMAGE_BRUSH_SVG("Icons/IdentityFacePoseCustom_16", Icon16x16))
88 Вызывает Set("Identity.Tools.CreateComponents", new IMAGE_BRUSH_SVG("Icons/IdentityComponentsFromAsset_16", Icon16x16))
89 Вызывает Set("Identity.Tools.ComponentsFromMesh", new IMAGE_BRUSH_SVG("Icons/IdentityComponentsFromMesh_16", Icon16x16))
90 Вызывает Set("Identity.Tools.ComponentsFromFootage", new IMAGE_BRUSH_SVG("Icons/IdentityComponentsFromFootage_16", Icon16x16))
91 Вызывает Set("Identity.Tools.ComponentsFromConformed", new IMAGE_BRUSH_SVG("Icons/IdentityComponentsFromConformed_16", Icon16x16))
94 Вызывает Set("Identity.PromotedFrames.PromoteFrameOnTimeline", new IMAGE_BRUSH_SVG("Icons/IdentityPromotedFramesPromoteFrame_20", Icon20x20))
95 Вызывает Set("Identity.PromotedFrames.DemoteFrameOnTimeline", new IMAGE_BRUSH_SVG("Icons/IdentityPromotedFramesDemoteFrame_20", Icon20x20))
96 Вызывает Set("Identity.PromotedFrames.Autotracked", new IMAGE_BRUSH_SVG("Icons/IdentityPromotedFramesAutotracked_16", Icon16x16))
97 Вызывает Set("Identity.PromotedFrames.Tracked", new IMAGE_BRUSH_SVG("Icons/IdentityPromotedFramesTracked_16", Icon16x16))
98 Вызывает Set("Identity.PromotedFrames.Modified", new IMAGE_BRUSH_SVG("Icons/IdentityPromotedFramesModified_16", Icon16x16))
99 Вызывает Set("Identity.PromotedFrames.Front", new IMAGE_BRUSH_SVG("Icons/IdentityPromotedFramesFrontFrame_16", Icon16x16))
100 Вызывает Set("Identity.PromotedFrames.Camera", new IMAGE_BRUSH_SVG("Icons/IdentityPromotedFramesCamera_16", Icon16x16))
101 Вызывает Set("Identity.PromotedFrames.CameraLocked", new IMAGE_BRUSH_SVG("Icons/IdentityPromotedFramesCameraLocked_16", Icon16x16))
102 Вызывает Set("Identity.PromotedFrames.FrameLocked", new IMAGE_BRUSH_SVG("Icons/IdentityPromotedFramesFrameLocked_16", Icon16x16))
103 Вызывает Set("Identity.PromotedFrames.CameraFreeRoam", new IMAGE_BRUSH_SVG("Icons/IdentityPromotedFramesCameraFreeRoam_32x16", Icon32x16))
106 Вызывает Set("Identity.Outliner.Modified", new IMAGE_BRUSH_SVG("Icons/IdentityOutlinerModified_16", Icon16x16))
107 Вызывает Set("Identity.Outliner.Autotracked", new IMAGE_BRUSH_SVG("Icons/IdentityOutlinerAutotracked_16", Icon16x16))
108 Вызывает Set("Identity.Outliner.UsedToSolveFull", new IMAGE_BRUSH_SVG("Icons/IdentityOutlinerUsedToSolveFull_16", Icon16x16))
109 Вызывает Set("Identity.Outliner.UsedToSolveEmpty", new IMAGE_BRUSH_SVG("Icons/IdentityOutlinerUsedToSolveEmpty_16", Icon16x16))
110 Вызывает Set("Identity.Outliner.Visible", new IMAGE_BRUSH_SVG("Icons/IdentityOutlinerVisible_16", Icon16x16))
111 Вызывает Set("Identity.Outliner.Hidden", new IMAGE_BRUSH_SVG("Icons/IdentityOutlinerHidden_16", Icon16x16))
112 Вызывает Set("Identity.Outliner.Mixed", new IMAGE_BRUSH_SVG("Icons/IdentityOutlinerMixed_16", Icon16x16))
113 Вызывает Set("Identity.Outliner.MarkerCurve", new IMAGE_BRUSH_SVG("Icons/IdentityOutlinerMarkerCurve_16", Icon16x16))
114 Вызывает Set("Identity.Outliner.MarkerGroup", new IMAGE_BRUSH_SVG("Icons/IdentityOutlinerMarkerGroup_16", Icon16x16))
115 Вызывает Set("Identity.Outliner.Frame", new IMAGE_BRUSH_SVG("Icons/IdentityOutlinerFrame_16", Icon16x16))
119 Вызывает Set("MetaHuman Identity.Toolbar.CreateComponents", new IMAGE_BRUSH_SVG("Icons/IdentityToolbarComponentsFromAsset_20", Icon20x20))
120 Вызывает Set("MetaHuman Identity.Toolbar.MeshToMetaHuman", new IMAGE_BRUSH_SVG("Icons/IdentityToolbarMeshToMetaHuman_20", Icon20x20))
121 Вызывает Set("MetaHuman Identity.Toolbar.ImportDNA", new IMAGE_BRUSH_SVG("Icons/IdentityToolbarImportDNA_20", Icon20x20))
122 Вызывает Set("MetaHuman Identity.Toolbar.ExportDNA", new IMAGE_BRUSH_SVG("Icons/IdentityToolbarExportDNA_20", Icon20x20))
123 Вызывает Set("MetaHuman Identity.Toolbar.FitTeeth", new IMAGE_BRUSH_SVG("Icons/IdentityToolbarFitTeeth_20", Icon20x20))
124 Вызывает Set("MetaHuman Identity.Toolbar.IdentitySolve", new IMAGE_BRUSH_SVG("Icons/IdentityToolbarSolve_20", Icon20x20))
125 Вызывает Set("MetaHuman Identity.Toolbar.PromoteFrame", new IMAGE_BRUSH_SVG("Icons/IdentityToolbarAddPromotedFrame_20", Icon20x20))
126 Вызывает Set("MetaHuman Identity.Toolbar.DemoteFrame", new IMAGE_BRUSH_SVG("Icons/IdentityToolbarRemovePromotedFrame_20", Icon20x20))
127 Вызывает Set("MetaHuman Identity.Toolbar.TrackCurrent", new IMAGE_BRUSH_SVG("Icons/IdentityToolbarTrackCurrentFrame_20", Icon20x20))
128 Вызывает Set("MetaHuman Identity.Toolbar.PrepareForPerformance", new IMAGE_BRUSH_SVG("Icons/IdentityToolbarPrepareForPerformance_20", Icon20x20))
131 Вызывает Set("MetaHuman Identity.ImportDNA", new IMAGE_BRUSH_SVG("Icons/IdentityImportDNA_16", Icon16x16))
132 Вызывает Set("MetaHuman Identity.ExportDNA", new IMAGE_BRUSH_SVG("Icons/IdentityExportDNA_16", Icon16x16))
133 Вызывает Set("MetaHuman Identity.FitTeeth", new IMAGE_BRUSH_SVG("Icons/IdentityFitTeeth_16", Icon16x16))
134 Вызывает Set("MetaHuman Identity.IdentitySolve", new IMAGE_BRUSH_SVG("Icons/IdentitySolve_16", Icon16x16))
135 Вызывает Set("MetaHuman Identity.MeshToMetaHumanDNAOnly", new IMAGE_BRUSH_SVG("Icons/IdentityMeshToMetaHumanDNAOnly_16", Icon16x16))
136 Вызывает Set("MetaHuman Identity.PromoteFrame", new IMAGE_BRUSH_SVG("Icons/IdentityAddPromotedFrame_16", Icon16x16))
137 Вызывает Set("MetaHuman Identity.DemoteFrame", new IMAGE_BRUSH_SVG("Icons/IdentityRemovePromotedFrame_16", Icon16x16))
138 Вызывает Set("MetaHuman Identity.TrackCurrent", new IMAGE_BRUSH_SVG("Icons/IdentityTrackCurrentFrame_16", Icon16x16))
139 Вызывает Set("MetaHuman Identity.PrepareForPerformance", new IMAGE_BRUSH_SVG("Icons/IdentityPrepareForPerformance_16", Icon16x16))
145 Вызывает Set("Identity.Body.000", new IMAGE_BRUSH("Icons/IdentityBody_000", Thumb128x128))
146 Вызывает Set("Identity.Body.001", new IMAGE_BRUSH("Icons/IdentityBody_001", Thumb128x128))
147 Вызывает Set("Identity.Body.010", new IMAGE_BRUSH("Icons/IdentityBody_010", Thumb128x128))
148 Вызывает Set("Identity.Body.011", new IMAGE_BRUSH("Icons/IdentityBody_011", Thumb128x128))
149 Вызывает Set("Identity.Body.020", new IMAGE_BRUSH("Icons/IdentityBody_020", Thumb128x128))
150 Вызывает Set("Identity.Body.021", new IMAGE_BRUSH("Icons/IdentityBody_021", Thumb128x128))
153 Вызывает Set("Identity.Body.100", new IMAGE_BRUSH("Icons/IdentityBody_100", Thumb128x128))
154 Вызывает Set("Identity.Body.101", new IMAGE_BRUSH("Icons/IdentityBody_101", Thumb128x128))
155 Вызывает Set("Identity.Body.110", new IMAGE_BRUSH("Icons/IdentityBody_110", Thumb128x128))
156 Вызывает Set("Identity.Body.111", new IMAGE_BRUSH("Icons/IdentityBody_111", Thumb128x128))
157 Вызывает Set("Identity.Body.120", new IMAGE_BRUSH("Icons/IdentityBody_120", Thumb128x128))
158 Вызывает Set("Identity.Body.121", new IMAGE_BRUSH("Icons/IdentityBody_121", Thumb128x128))
161 Вызывает Set("Identity.Body.200", new IMAGE_BRUSH("Icons/IdentityBody_200", Thumb128x128))
162 Вызывает Set("Identity.Body.201", new IMAGE_BRUSH("Icons/IdentityBody_201", Thumb128x128))
163 Вызывает Set("Identity.Body.210", new IMAGE_BRUSH("Icons/IdentityBody_210", Thumb128x128))
164 Вызывает Set("Identity.Body.211", new IMAGE_BRUSH("Icons/IdentityBody_211", Thumb128x128))
165 Вызывает Set("Identity.Body.220", new IMAGE_BRUSH("Icons/IdentityBody_220", Thumb128x128))
166 Вызывает Set("Identity.Body.221", new IMAGE_BRUSH("Icons/IdentityBody_221", Thumb128x128))
168 Вызывает Set("Identity.ABSplit.A.Small", new IMAGE_BRUSH_SVG("Icons/IdentityABSplit_A_Small_16", Icon16x16))
169 Вызывает Set("Identity.ABSplit.A.Large", new IMAGE_BRUSH_SVG("Icons/IdentityABSplit_A_Large_16", Icon16x16))
170 Вызывает Set("Identity.ABSplit.B.Small", new IMAGE_BRUSH_SVG("Icons/IdentityABSplit_B_Small_16", Icon16x16))
171 Вызывает Set("Identity.ABSplit.B.Large", new IMAGE_BRUSH_SVG("Icons/IdentityABSplit_B_Large_16", Icon16x16))
174 Вызывает Set("Identity.Mask.0", new IMAGE_BRUSH("Icons/IdentityMask_0", Thumb128x128))
175 Вызывает Set("Identity.Mask.1", new IMAGE_BRUSH("Icons/IdentityMask_1", Thumb128x128))
176 Вызывает Set("Identity.Mask.2", new IMAGE_BRUSH("Icons/IdentityMask_2", Thumb128x128))
177 Вызывает Set("Identity.Mask.3", new IMAGE_BRUSH("Icons/IdentityMask_3", Thumb128x128))
180 Вызывает Set("Identity.Outliner.Help", new IMAGE_BRUSH_SVG("Icons/IdentityOutliner_Help_16", Icon16x16))
183 Перебор — for (const FString& CurveName : OutlinerTooltipCurveImages)
185   Объявляет — FSlateImageBrush* SlateBrush = new IMAGE_BRUSH(FString::Printf(TEXT("Icons/IdentityOutliner_%s"), *CurveName), Thumb256x256);
186   Вызывает Set(*FString::Printf(TEXT("Identity.Outliner.%s"), *CurveName), SlateBrush)
190 Вызывает Set("ClassThumbnail.MetaHumanIdentity", new IMAGE_BRUSH_SVG("Icons/AssetMetaHumanIdentity_64", Thumb64x64))
191 Вызывает Set("ClassThumbnail.FootageCaptureData", new IMAGE_BRUSH_SVG("Icons/AssetCaptureDataFootage_64", Thumb64x64))
192 Вызывает Set("ClassThumbnail.MeshCaptureData", new IMAGE_BRUSH_SVG("Icons/AssetCaptureDataMesh_64", Thumb64x64))
193 Вызывает Set("ClassThumbnail.FaceContourTracker", new IMAGE_BRUSH_SVG("Icons/AssetFaceContourTracker_64", Thumb64x64))
196 Вызывает Set("ClassIcon.MetaHumanIdentity", new IMAGE_BRUSH_SVG("Icons/AssetMetaHumanIdentity_16", Icon16x16))
197 Вызывает Set("ClassIcon.MeshCaptureData", new IMAGE_BRUSH_SVG("Icons/AssetCaptureDataMesh_16", Icon16x16))
198 Вызывает Set("ClassIcon.FootageCaptureData", new IMAGE_BRUSH_SVG("Icons/AssetCaptureDataFootage_16", Icon16x16))
199 Вызывает Set("ClassIcon.FaceContourTracker", new IMAGE_BRUSH_SVG("Icons/AssetFaceContourTracker_16", Icon16x16))
```

<a id="sym-480781"></a>

## FMetaHumanIdentityStyle::Register

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityStyle.cpp, строка 202 · function

```
void FMetaHumanIdentityStyle::Register()
```

AST · строки 202–205

```
204 Вызывает FSlateStyleRegistry::RegisterSlateStyle(Get())
```

<a id="sym-480782"></a>

## FMetaHumanIdentityStyle::Unregister

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityStyle.cpp, строка 207 · function

```
void FMetaHumanIdentityStyle::Unregister()
```

AST · строки 207–210

```
209 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
```

<a id="sym-480783"></a>

## FMetaHumanIdentityStyle::Get

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityStyle.cpp, строка 212 · function

```
FMetaHumanIdentityStyle & FMetaHumanIdentityStyle::Get()
```

Границы Ctags · строки 212–216

```
214 Объявляет — static FMetaHumanIdentityStyle Inst;
215 Возвращает Inst
```

<a id="sym-480784"></a>

## UMetaHumanIdentityViewportSettings::UMetaHumanIdentityViewportSettings

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityViewportSettings.cpp, строка 10 · function

```
UMetaHumanIdentityViewportSettings::UMetaHumanIdentityViewportSettings()
```

AST · строки 10–25

```
12 Объявляет — FMetaHumanIdentityABViewportState ViewAState;
13 Записывает в ViewAState.bShowCurrentPose значение true
14 Записывает в ViewAState.bShowTemplateMesh значение false
16 Объявляет — FMetaHumanIdentityABViewportState ViewBState;
17 Записывает в ViewBState.bShowCurrentPose значение false
18 Записывает в ViewBState.bShowTemplateMesh значение true
20 Записывает в IdentityViewportState значение { { EABImageViewMode::A, MoveTemp(ViewAState) }, { EABImageViewMode::B, MoveTemp(ViewBState) } }
```

<a id="sym-480785"></a>

## UMetaHumanIdentityViewportSettings::ToggleCurrentPoseVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityViewportSettings.cpp, строка 27 · function

```
void UMetaHumanIdentityViewportSettings::ToggleCurrentPoseVisibility(EABImageViewMode InView)
```

AST · строки 27–34

```
29 Вызывает check(IdentityViewportState.Contains(InView))
31 Записывает в IdentityViewportState[InView].bShowCurrentPose значение ~IdentityViewportState[InView].bShowCurrentPose
33 Вызывает NotifySettingsChanged()
```

<a id="sym-480786"></a>

## UMetaHumanIdentityViewportSettings::IsCurrentPoseVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityViewportSettings.cpp, строка 36 · function

```
bool UMetaHumanIdentityViewportSettings::IsCurrentPoseVisible(EABImageViewMode InView) const
```

AST · строки 36–53

```
38 Если (InView == EABImageViewMode::Current)
40   Если (IsShowingSingleView())
42     Возвращает IsCurrentPoseVisible(CurrentViewMode)
44   Иначе
46     Возвращает IsCurrentPoseVisible(EABImageViewMode::A) || IsCurrentPoseVisible(EABImageViewMode::B)
49 Иначе
51   Возвращает IdentityViewportState[InView].bShowCurrentPose
```

<a id="sym-480787"></a>

## UMetaHumanIdentityViewportSettings::ToggleTemplateMeshVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityViewportSettings.cpp, строка 55 · function

```
void UMetaHumanIdentityViewportSettings::ToggleTemplateMeshVisibility(EABImageViewMode InView)
```

AST · строки 55–62

```
57 Вызывает check(IdentityViewportState.Contains(InView))
59 Записывает в IdentityViewportState[InView].bShowTemplateMesh значение ~IdentityViewportState[InView].bShowTemplateMesh
61 Вызывает NotifySettingsChanged()
```

<a id="sym-480788"></a>

## UMetaHumanIdentityViewportSettings::IsTemplateMeshVisible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityViewportSettings.cpp, строка 64 · function

```
bool UMetaHumanIdentityViewportSettings::IsTemplateMeshVisible(EABImageViewMode InView) const
```

AST · строки 64–81

```
66 Если (InView == EABImageViewMode::Current)
68   Если (IsShowingSingleView())
70     Возвращает IsTemplateMeshVisible(CurrentViewMode)
72   Иначе
74     Возвращает IsTemplateMeshVisible(EABImageViewMode::A) || IsTemplateMeshVisible(EABImageViewMode::B)
77 Иначе
79   Возвращает IdentityViewportState[InView].bShowTemplateMesh
```

<a id="sym-480789"></a>

## UMetaHumanIdentityViewportSettings::SetSelectedPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityViewportSettings.cpp, строка 83 · function

```
void UMetaHumanIdentityViewportSettings::SetSelectedPromotedFrame(EIdentityPoseType InPoseType,int32 InPromotedFrameIndex)
```

AST · строки 83–88

```
85 Записывает в IdentityPosesState.FindOrAdd(InPoseType).SelectedFrame значение InPromotedFrameIndex
87 Вызывает NotifySettingsChanged()
```

<a id="sym-480790"></a>

## UMetaHumanIdentityViewportSettings::GetSelectedPromotedFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityViewportSettings.cpp, строка 90 · function

```
int32 UMetaHumanIdentityViewportSettings::GetSelectedPromotedFrame(EIdentityPoseType InPoseType) const
```

AST · строки 90–98

```
92 Если (IdentityPosesState.Contains(InPoseType))
94   Возвращает IdentityPosesState[InPoseType].SelectedFrame
97 Возвращает INDEX_NONE
```

<a id="sym-480791"></a>

## UMetaHumanIdentityViewportSettings::SetFrameTimeForPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityViewportSettings.cpp, строка 100 · function

```
void UMetaHumanIdentityViewportSettings::SetFrameTimeForPose(EIdentityPoseType InPoseType,const FFrameTime & InFrameTime)
```

AST · строки 100–105

```
102 Записывает в IdentityPosesState.FindOrAdd(InPoseType).CurrentFrameTime значение InFrameTime
104 Вызывает NotifySettingsChanged()
```

<a id="sym-480792"></a>

## UMetaHumanIdentityViewportSettings::GetFrameTimeForPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanIdentityViewportSettings.cpp, строка 107 · function

```
FFrameTime UMetaHumanIdentityViewportSettings::GetFrameTimeForPose(EIdentityPoseType InPoseType) const
```

AST · строки 107–115

```
109 Если (IdentityPosesState.Contains(InPoseType))
111   Возвращает IdentityPosesState[InPoseType].CurrentFrameTime
114 Возвращает FFrameTime{}
```

<a id="sym-480793"></a>

## FPredictiveSolversWorker::FPredictiveSolversWorker

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanPredictiveSolversTask.cpp, строка 14 · function

```
FPredictiveSolversWorker::FPredictiveSolversWorker(bool bInIsAsync,const FPredictiveSolversTaskConfig & InConfig,SolverProgressFunc InOnProgress,SolverCompletedFunc InOnCompleted,std::atomic<bool> & bInIsCancelled,std::atomic<float> & InProgress)
```

AST · строки 14–25

```
15 Инициализирует — : bIsAsync(bInIsAsync) , Config(InConfig) , OnProgress(InOnProgress) , OnCompleted(InOnCompleted) , bIsCancelled(bInIsCancelled) , Progress(InProgress) , LastProgress(0.0f) , bIsDone(false) , Result({})
24 Пустое тело функции.
```

<a id="sym-480794"></a>

## FPredictiveSolversWorker::DoWork

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanPredictiveSolversTask.cpp, строка 27 · function

```
void FPredictiveSolversWorker::DoWork()
```

AST · строки 27–37

```
29 Вызывает RunTraining()
31 Записывает в bIsDone значение true
33 Если (bIsAsync)
35   Вызывает OnCompleted()
```

<a id="sym-480795"></a>

## FPredictiveSolversWorker::RunTraining

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanPredictiveSolversTask.cpp, строка 39 · function

```
void FPredictiveSolversWorker::RunTraining()
```

AST · строки 39–49

```
41 Записывает в Result.bSuccess значение false
43 Объявляет — const FName& FeatureName = IPredictiveSolverInterface::GetModularFeatureName();
44 Если (IModularFeatures::Get().IsModularFeatureAvailable(FeatureName))
46   Объявляет — IPredictiveSolverInterface& PredSolverAPI = IModularFeatures::Get().GetModularFeature<IPredictiveSolverInterface>(FeatureName);
47   Вызывает PredSolverAPI.TrainPredictiveSolver(bIsDone, Progress, OnProgress, bIsCancelled, Config, Result)
```

<a id="sym-480796"></a>

## FPredictiveSolversTask::FPredictiveSolversTask

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanPredictiveSolversTask.cpp, строка 54 · function

```
FPredictiveSolversTask::FPredictiveSolversTask(const FPredictiveSolversTaskConfig & InConfig)
```

AST · строки 54–57

```
55 Инициализирует — : Config(InConfig)
56 Пустое тело функции.
```

<a id="sym-480797"></a>

## FPredictiveSolversTask::StartSync

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanPredictiveSolversTask.cpp, строка 59 · function

```
FPredictiveSolversResult FPredictiveSolversTask::StartSync()
```

AST · строки 59–70

```
61 Объявляет — FPredictiveSolversWorker::SolverProgressFunc InOnProgress = [this](float InProgress) { OnProgress_Thread(InProgress); };
66 Записывает в Task значение MakeUnique<FAsyncTask<FPredictiveSolversWorker>>(false, Config, InOnProgress, nullptr, bCancelled, Progress)
67 Вызывает Task->StartSynchronousTask()
69 Возвращает MoveTemp(Task->GetTask().Result)
```

<a id="sym-480798"></a>

## FPredictiveSolversTask::StartSync::__anon9abe58f30102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanPredictiveSolversTask.cpp, строка 62 · function

```
FPredictiveSolversTask::StartSync::__anon9abe58f30102(float InProgress)
```

Лямбда AST · строки 62–64

```
61 Захват лямбды — [this]
63 Вызывает OnProgress_Thread(InProgress)
```

<a id="sym-480799"></a>

## FPredictiveSolversTask::StartAsync

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanPredictiveSolversTask.cpp, строка 72 · function

```
void FPredictiveSolversTask::StartAsync()
```

AST · строки 72–89

```
74 Вызывает check(Task == nullptr)
75 Вызывает check(IsInGameThread())
76 Вызывает check(FPlatformProcess::SupportsMultithreading())
78 Объявляет — FPredictiveSolversWorker::SolverProgressFunc InOnProgress = [this](float InProgress) { OnProgress_Thread(InProgress); };
82 Объявляет — FPredictiveSolversWorker::SolverCompletedFunc InOnCompleted = [this]() { OnCompleted_Thread(); };
87 Записывает в Task значение MakeUnique<FAsyncTask<FPredictiveSolversWorker>>(true, Config, InOnProgress, InOnCompleted, bCancelled, Progress)
88 Вызывает Task->StartBackgroundTask()
```

<a id="sym-480800"></a>

## FPredictiveSolversTask::StartAsync::__anon9abe58f30202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanPredictiveSolversTask.cpp, строка 79 · function

```
FPredictiveSolversTask::StartAsync::__anon9abe58f30202(float InProgress)
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — [this]
80 Вызывает OnProgress_Thread(InProgress)
```

<a id="sym-480801"></a>

## FPredictiveSolversTask::StartAsync::__anon9abe58f30302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanPredictiveSolversTask.cpp, строка 83 · function

```
FPredictiveSolversTask::StartAsync::__anon9abe58f30302()
```

Лямбда AST · строки 83–85

```
82 Захват лямбды — [this]
84 Вызывает OnCompleted_Thread()
```

<a id="sym-480802"></a>

## FPredictiveSolversTask::OnCompletedCallback

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanPredictiveSolversTask.cpp, строка 91 · function

```
FOnPredictiveSolversCompleted & FPredictiveSolversTask::OnCompletedCallback()
```

Границы Ctags · строки 91–94

```
93 Возвращает OnCompletedDelegate
```

<a id="sym-480803"></a>

## FPredictiveSolversTask::OnProgressCallback

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanPredictiveSolversTask.cpp, строка 96 · function

```
FOnPredictiveSolversProgress & FPredictiveSolversTask::OnProgressCallback()
```

Границы Ctags · строки 96–99

```
98 Возвращает OnProgressDelegate
```

<a id="sym-480804"></a>

## FPredictiveSolversTask::IsDone

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanPredictiveSolversTask.cpp, строка 101 · function

```
bool FPredictiveSolversTask::IsDone() const
```

AST · строки 101–104

```
103 Возвращает Task.IsValid() && Task->IsDone()
```

<a id="sym-480805"></a>

## FPredictiveSolversTask::WasCancelled

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanPredictiveSolversTask.cpp, строка 106 · function

```
bool FPredictiveSolversTask::WasCancelled() const
```

AST · строки 106–109

```
108 Возвращает bCancelled
```

<a id="sym-480806"></a>

## FPredictiveSolversTask::Cancel

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanPredictiveSolversTask.cpp, строка 111 · function

```
void FPredictiveSolversTask::Cancel()
```

AST · строки 111–117

```
113 Если (!IsDone() && !bCancelled)
115   Записывает в bCancelled значение true
```

<a id="sym-480807"></a>

## FPredictiveSolversTask::Stop

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanPredictiveSolversTask.cpp, строка 119 · function

```
void FPredictiveSolversTask::Stop()
```

AST · строки 119–130

```
124 Если (!IsDone())
126   Записывает в bCancelled значение true
127   Записывает в bSkipCallback значение true
128   Вызывает Task->EnsureCompletion()
```

<a id="sym-480808"></a>

## FPredictiveSolversTask::PollProgress

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanPredictiveSolversTask.cpp, строка 132 · function

```
bool FPredictiveSolversTask::PollProgress(float & OutProgress) const
```

AST · строки 132–141

```
134 Если (!IsDone())
136   Записывает в OutProgress значение Progress
137   Возвращает true
140 Возвращает false
```

<a id="sym-480809"></a>

## FPredictiveSolversTask::OnProgress_Thread

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanPredictiveSolversTask.cpp, строка 143 · function

```
void FPredictiveSolversTask::OnProgress_Thread(float InProgress)
```

AST · строки 143–152

```
145 Если (OnProgressDelegate.IsBound())
147   Вызывает AsyncTask(ENamedThreads::GameThread, [this, InProgress] { OnProgressDelegate.ExecuteIfBound(InProgress); })
```

<a id="sym-480810"></a>

## FPredictiveSolversTask::OnProgress_Thread::__anon9abe58f30402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanPredictiveSolversTask.cpp, строка 148 · function

```
FPredictiveSolversTask::OnProgress_Thread::__anon9abe58f30402
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [this, InProgress]
149 Вызывает OnProgressDelegate.ExecuteIfBound(InProgress)
```

<a id="sym-480811"></a>

## FPredictiveSolversTask::OnCompleted_Thread

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanPredictiveSolversTask.cpp, строка 154 · function

```
void FPredictiveSolversTask::OnCompleted_Thread()
```

AST · строки 154–170

```
156 Если (bSkipCallback)
158   Завершает вызов без значения
161 Вызывает AsyncTask(ENamedThreads::GameThread, [this] { if (Task.IsValid()) { Task->EnsureCompletion(); OnCompletedDelegate.ExecuteIfBound(MoveTemp(Task->GetTask().Result)); } })
```

<a id="sym-480812"></a>

## FPredictiveSolversTask::OnCompleted_Thread::__anon9abe58f30502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanPredictiveSolversTask.cpp, строка 162 · function

```
FPredictiveSolversTask::OnCompleted_Thread::__anon9abe58f30502
```

Лямбда AST · строки 162–169

```
161 Захват лямбды — [this]
163 Если (Task.IsValid())
165   Вызывает Task->EnsureCompletion()
167   Вызывает OnCompletedDelegate.ExecuteIfBound(MoveTemp(Task->GetTask().Result))
```

<a id="sym-480813"></a>

## FPredictiveSolversTaskManager::Get

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanPredictiveSolversTask.cpp, строка 175 · function

```
FPredictiveSolversTaskManager & FPredictiveSolversTaskManager::Get()
```

Границы Ctags · строки 175–180

```
177 Объявляет — static FPredictiveSolversTaskManager Instance;
179 Возвращает Instance
```

<a id="sym-480814"></a>

## FPredictiveSolversTaskManager::New

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanPredictiveSolversTask.cpp, строка 182 · function

```
FPredictiveSolversTask * FPredictiveSolversTaskManager::New(const FPredictiveSolversTaskConfig & InConfig)
```

AST · строки 182–187

```
184 Вызывает Tasks.Emplace(MakeUnique<FPredictiveSolversTask>(InConfig))
186 Возвращает Tasks.Last().Get()
```

<a id="sym-480815"></a>

## FPredictiveSolversTaskManager::StopAll

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanPredictiveSolversTask.cpp, строка 189 · function

```
void FPredictiveSolversTaskManager::StopAll()
```

AST · строки 189–205

```
191 Если (Tasks.IsEmpty())
193   Завершает вызов без значения
196 Цикл — for (int32 i = 0; i < Tasks.Num(); i++)
198   Если (Tasks[i].IsValid() && !Tasks[i]->IsDone())
200     Вызывает Tasks[i]->Stop()
204 Вызывает Tasks.Empty()
```

<a id="sym-480816"></a>

## FPredictiveSolversTaskManager::Remove

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanPredictiveSolversTask.cpp, строка 207 · function

```
bool FPredictiveSolversTaskManager::Remove(FPredictiveSolversTask * & InOutTask)
```

AST · строки 207–224

```
209 Если (InOutTask && InOutTask->IsDone())
211   Цикл — for (int32 i = 0; i < Tasks.Num(); i++)
213     Если (Tasks[i].IsValid() && Tasks[i].Get() == InOutTask)
215       Вызывает Tasks.RemoveAt(i)
216       Записывает в InOutTask значение nullptr
218       Возвращает true
223 Возвращает false
```

<a id="sym-480817"></a>

## GetObjToUEVertexMapping

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 24 · function

```
TSet<int32> GetObjToUEVertexMapping(const FString & InObjFileName)
```

AST · строки 24–56

```
26 Объявляет — const FString PluginContentDir = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME)->GetContentDir();
27 Объявляет — const FString ObjFilePath = FString::Format(TEXT("{0}/MeshFitting/Template/{1}.obj"), { PluginContentDir, InObjFileName });
29 Объявляет — TSet<int32> Indices;
30 Объявляет — FFileHelper ObjParser;
31 Вызывает ObjParser.LoadFileToStringWithLineVisitor(*ObjFilePath, [&Indices](FStringView InView) { if (InView.Left(2).Equals("f ")) { InView.RightChopInline(2); int32 IndexDash = INDEX_NONE; int32 IndexWhitespace = INDEX_NONE; int32 Itr = 0; while (Itr < 4) { InView.FindChar(TCHAR('/'), IndexDash); InView.FindChar(TCHAR(' '), IndexWhitespace); auto NumStrin = FString(InView.Left(IndexDash)); int32 Ind = FCString::Atoi(*NumStrin); Indices.Add(Ind - 1); InView.RightChopInline(IndexWhitespace + 1); ++Itr; } } })
55 Возвращает Indices
```

<a id="sym-480818"></a>

## GetObjToUEVertexMapping::__anonbe5c619f0102

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 32 · function

```
GetObjToUEVertexMapping::__anonbe5c619f0102(FStringView InView)
```

Лямбда AST · строки 32–53

```
31 Захват лямбды — [&Indices]
33 Если (InView.Left(2).Equals("f "))
35   Вызывает InView.RightChopInline(2)
36   Объявляет — int32 IndexDash = INDEX_NONE;
37   Объявляет — int32 IndexWhitespace = INDEX_NONE;
38   Объявляет — int32 Itr = 0;
40   Цикл с условием — while (Itr < 4)
42     Вызывает InView.FindChar(TCHAR('/'), IndexDash)
43     Вызывает InView.FindChar(TCHAR(' '), IndexWhitespace)
45     Объявляет — auto NumStrin = FString(InView.Left(IndexDash));
46     Объявляет — int32 Ind = FCString::Atoi(*NumStrin);
47     Вызывает Indices.Add(Ind - 1)
49     Вызывает InView.RightChopInline(IndexWhitespace + 1)
50     Операция — ++Itr
```

<a id="sym-480819"></a>

## UMetaHumanTemplateMeshComponent::ConvertVertex

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 58 · function

```
FVector UMetaHumanTemplateMeshComponent::ConvertVertex(const FVector & InVertex,ETemplateVertexConversion InConversionType)
```

AST · строки 58–74

```
60 Выбор ветви — switch (InConversionType)
62   Ветка ETemplateVertexConversion::ConformerToUE
63     Возвращает FVector{ InVertex.Z, InVertex.X, -InVertex.Y }
65   Ветка ETemplateVertexConversion::UEToConformer
66     Возвращает FVector{ InVertex.Y, -InVertex.Z, InVertex.X }
68   Ветка ETemplateVertexConversion::None
69   Ветка default
70     Выходит из ближайшего цикла или switch — break;
73 Возвращает InVertex
```

<a id="sym-480820"></a>

## UMetaHumanTemplateMeshComponent::UMetaHumanTemplateMeshComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 78 · function

```
UMetaHumanTemplateMeshComponent::UMetaHumanTemplateMeshComponent()
```

AST · строки 78–100

```
79 Инициализирует — : bShowFittedTeeth{ true } , bShowEyes{ true } , bShowTeethMesh { true }
83 Записывает в HeadMeshComponent значение CreateDefaultSubobject<UDynamicMeshComponent>(TEXT("Template Head Mesh Component"))
84 Записывает в TeethMeshComponent значение CreateDefaultSubobject<UDynamicMeshComponent>(TEXT("Template Teeth Mesh Component"))
85 Записывает в LeftEyeComponent значение CreateDefaultSubobject<UDynamicMeshComponent>(TEXT("Template Left Eye Mesh Component"))
86 Записывает в RightEyeComponent значение CreateDefaultSubobject<UDynamicMeshComponent>(TEXT("Template Left Right Mesh Component"))
87 Записывает в OriginalTeethMesh значение CreateDefaultSubobject<UDynamicMesh>(TEXT("Original Teeth Mesh"))
88 Записывает в FittedTeethMesh значение CreateDefaultSubobject<UDynamicMesh>(TEXT("Fitted Teeth Mesh"))
90 Записывает в PoseHeadMeshes значение { { EIdentityPoseType::Neutral, CreateDefaultSubobject<UDynamicMesh>(TEXT("Neutral Head Mesh")) }, { EIdentityPoseType::Teeth, CreateDefaultSubobject<UDynamicMesh>(TEXT("Teeth Head Mesh")) } }
96 Вызывает HeadMeshComponent->SetupAttachment(this)
97 Вызывает TeethMeshComponent->SetupAttachment(this)
98 Вызывает LeftEyeComponent->SetupAttachment(this)
99 Вызывает RightEyeComponent->SetupAttachment(this)
```

<a id="sym-480821"></a>

## UMetaHumanTemplateMeshComponent::OnRegister

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 102 · function

```
void UMetaHumanTemplateMeshComponent::OnRegister()
```

AST · строки 102–110

```
104 Вызывает Super::OnRegister()
106 Вызывает HeadMeshComponent->RegisterComponent()
107 Вызывает TeethMeshComponent->RegisterComponent()
108 Вызывает LeftEyeComponent->RegisterComponent()
109 Вызывает RightEyeComponent->RegisterComponent()
```

<a id="sym-480822"></a>

## UMetaHumanTemplateMeshComponent::OnUnregister

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 112 · function

```
void UMetaHumanTemplateMeshComponent::OnUnregister()
```

AST · строки 112–120

```
114 Вызывает Super::OnUnregister()
116 Вызывает HeadMeshComponent->UnregisterComponent()
117 Вызывает TeethMeshComponent->UnregisterComponent()
118 Вызывает LeftEyeComponent->UnregisterComponent()
119 Вызывает RightEyeComponent->UnregisterComponent()
```

<a id="sym-480823"></a>

## UMetaHumanTemplateMeshComponent::OnVisibilityChanged

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 122 · function

```
void UMetaHumanTemplateMeshComponent::OnVisibilityChanged()
```

AST · строки 122–129

```
124 Вызывает Super::OnVisibilityChanged()
126 Вызывает LeftEyeComponent->SetVisibility(bShowEyes)
127 Вызывает RightEyeComponent->SetVisibility(bShowEyes)
128 Вызывает TeethMeshComponent->SetVisibility(bShowTeethMesh)
```

<a id="sym-480824"></a>

## UMetaHumanTemplateMeshComponent::LoadMaterialsForMeshes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 131 · function

```
void UMetaHumanTemplateMeshComponent::LoadMaterialsForMeshes()
```

AST с фрагментами · строки 131–141

```
133 Объявляет — static UMaterial* TemplateHeadMaterial = LoadObject<UMaterial>(nullptr, TEXT("/" UE_PLUGIN_NAME "/IdentityTemplate/M_MetaHumanIdentity_Head.M_MetaHumanIdentity_Head"));
134 Объявляет — static UMaterial* TemplateTeethMaterial = LoadObject<UMaterial>(nullptr, TEXT("/" UE_PLUGIN_NAME "/IdentityTemplate/M_MetaHumanIdentity_Teeth.M_MetaHumanIdentity_Teeth"));
135 Объявляет — static UMaterial* TemplateEyeMaterial = LoadObject<UMaterial>(nullptr, TEXT("/" UE_PLUGIN_NAME "/IdentityTemplate/M_MetaHumanIdentity_Eye.M_MetaHumanIdentity_Eye"));
137 Вызывает HeadMeshComponent->SetOverrideRenderMaterial(TemplateHeadMaterial)
138 Вызывает TeethMeshComponent->SetOverrideRenderMaterial(TemplateTeethMaterial)
139 Вызывает LeftEyeComponent->SetOverrideRenderMaterial(TemplateEyeMaterial)
140 Вызывает RightEyeComponent->SetOverrideRenderMaterial(TemplateEyeMaterial)
```

<a id="sym-480825"></a>

## UMetaHumanTemplateMeshComponent::LoadMeshAssets

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 143 · function

```
void UMetaHumanTemplateMeshComponent::LoadMeshAssets()
```

AST · строки 143–210

```
145 Вызывает LoadMaterialsForMeshes()
147 Вызывает HeadMeshComponent->GetDynamicMesh()->InitializeMesh()
148 Вызывает TeethMeshComponent->GetDynamicMesh()->InitializeMesh()
149 Вызывает LeftEyeComponent->GetDynamicMesh()->InitializeMesh()
150 Вызывает RightEyeComponent->GetDynamicMesh()->InitializeMesh()
151 Вызывает OriginalTeethMesh->InitializeMesh()
152 Вызывает FittedTeethMesh->InitializeMesh()
154 Объявляет — bool bLoadedTemplateMeshFromDNA = false;
155 Объявляет — const FString PathToDNA = FMetaHumanCommonDataUtils::GetFaceDNAFilesystemPath();
158 Объявляет — TArray<uint8> DNADataAsBuffer;
159 Если (FFileHelper::LoadFileToArray(DNADataAsBuffer, *PathToDNA))
161   Если (TSharedPtr<IDNAReader> DNAReader = ReadDNAFromBuffer(&DNADataAsBuffer, EDNADataLayer::All))
163     Объявляет — FMeshDescription HeadMeshDescription;
164     Объявляет — FMeshDescription TeethMeshDescription;
165     Объявляет — FMeshDescription EyeLeftMeshDescription;
166     Объявляет — FMeshDescription EyeRightMeshDescription;
169     Вызывает FDnaMeshPayloadContext::PopulateStaticMeshDescription(HeadMeshDescription, *DNAReader.Get(), 0)
170     Вызывает FDnaMeshPayloadContext::PopulateStaticMeshDescription(TeethMeshDescription, *DNAReader.Get(), 1)
171     Вызывает FDnaMeshPayloadContext::PopulateStaticMeshDescription(EyeLeftMeshDescription, *DNAReader.Get(), 3)
172     Вызывает FDnaMeshPayloadContext::PopulateStaticMeshDescription(EyeRightMeshDescription, *DNAReader.Get(), 4)
174     Объявляет — FDynamicMesh3 HeadMesh;
175     Объявляет — FDynamicMesh3 TeethMesh;
176     Объявляет — FMeshDescriptionToDynamicMesh DynamicMeshConverter;
178     Вызывает DynamicMeshConverter.Convert(&HeadMeshDescription, HeadMesh)
179     Вызывает DynamicMeshConverter.Convert(&TeethMeshDescription, TeethMesh)
180     Вызывает DynamicMeshConverter.Convert(&EyeLeftMeshDescription, *LeftEyeComponent->GetMesh())
181     Вызывает DynamicMeshConverter.Convert(&EyeRightMeshDescription, *RightEyeComponent->GetMesh())
183     Вызывает UE::Geometry::FMeshNormals::QuickRecomputeOverlayNormals(HeadMesh)
184     Вызывает UE::Geometry::FMeshNormals::QuickRecomputeOverlayNormals(TeethMesh)
185     Вызывает UE::Geometry::FMeshNormals::QuickRecomputeOverlayNormals(*LeftEyeComponent->GetMesh())
186     Вызывает UE::Geometry::FMeshNormals::QuickRecomputeOverlayNormals(*RightEyeComponent->GetMesh())
189     Перебор — for (TPair<EIdentityPoseType, TObjectPtr<UDynamicMesh>>& PoseHeadMeshPair : PoseHeadMeshes)
191       Вызывает PoseHeadMeshPair.Value->SetMesh(HeadMesh)
195     Вызывает OriginalTeethMesh->SetMesh(TeethMesh)
196     Вызывает FittedTeethMesh->SetMesh(TeethMesh)
199     Вызывает HeadMeshComponent->GetDynamicMesh()->SetMesh(PoseHeadMeshes[EIdentityPoseType::Neutral]->GetMeshRef())
200     Вызывает TeethMeshComponent->GetDynamicMesh()->SetMesh(OriginalTeethMesh->GetMeshRef())
202     Записывает в bLoadedTemplateMeshFromDNA значение true
206 Если (!bLoadedTemplateMeshFromDNA)
208   Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Failed to create a template mesh from the dna file:  %ls", *PathToDNA)
```

<a id="sym-480826"></a>

## UMetaHumanTemplateMeshComponent::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 214 · function

```
void UMetaHumanTemplateMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 214–242

```
216 Вызывает Super::PostEditChangeProperty(InPropertyChangedEvent)
218 Если (FProperty* Property = InPropertyChangedEvent.Property)
220   Объявляет — const FName PropertyName = *Property->GetName();
222   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bShowFittedTeeth))
224     Вызывает TeethMeshComponent->GetDynamicMesh()->SetMesh(bShowFittedTeeth ? FittedTeethMesh->GetMeshRef() : OriginalTeethMesh->GetMeshRef())
226     Вызывает OnTemplateMeshChanged.Broadcast()
228   Иначе
228     Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bShowEyes))
231       Вызывает RightEyeComponent->SetVisibility(bShowEyes && IsVisible())
232       Вызывает LeftEyeComponent->SetVisibility(bShowEyes && IsVisible())
234       Вызывает OnTemplateMeshChanged.Broadcast()
236     Иначе
236       Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bShowTeethMesh))
238         Вызывает TeethMeshComponent->SetVisibility(bShowTeethMesh && IsVisible())
239         Вызывает OnTemplateMeshChanged.Broadcast()
```

<a id="sym-480827"></a>

## UMetaHumanTemplateMeshComponent::CalcBounds

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 246 · function

```
FBoxSphereBounds UMetaHumanTemplateMeshComponent::CalcBounds(const FTransform & InLocalToWorld) const
```

Возвращает результат HeadMeshComponent->Bounds.TransformBy с аргументами InLocalToWorld. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает HeadMeshComponent->Bounds.TransformBy(InLocalToWorld)
```

<a id="sym-480828"></a>

## UMetaHumanTemplateMeshComponent::GetPoseHeadMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 251 · function

```
UDynamicMesh * UMetaHumanTemplateMeshComponent::GetPoseHeadMesh(EIdentityPoseType InPoseType) const
```

AST · строки 251–255

```
253 Вызывает check(PoseHeadMeshes.Contains(InPoseType))
254 Возвращает PoseHeadMeshes[InPoseType]
```

<a id="sym-480829"></a>

## UMetaHumanTemplateMeshComponent::ShowHeadMeshForPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 257 · function

```
void UMetaHumanTemplateMeshComponent::ShowHeadMeshForPose(EIdentityPoseType InPoseType) const
```

AST · строки 257–263

```
259 Вызывает check(PoseHeadMeshes.Contains(InPoseType))
260 Вызывает HeadMeshComponent->GetDynamicMesh()->SetMesh(PoseHeadMeshes[InPoseType]->GetMeshRef())
262 Вызывает OnTemplateMeshChanged.Broadcast()
```

<a id="sym-480830"></a>

## UMetaHumanTemplateMeshComponent::SetPoseHeadMeshVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 265 · function

```
void UMetaHumanTemplateMeshComponent::SetPoseHeadMeshVertices(EIdentityPoseType InPoseType,TConstArrayView<FVector3f> InNewVertices,ETemplateVertexConversion InConversionType) const
```

AST · строки 265–291

```
267 Объявляет — UDynamicMesh* PoseHeadMesh = GetPoseHeadMesh(InPoseType);
269 Если (InNewVertices.Num() == PoseHeadMesh->GetMeshRef().VertexCount())
271   Вызывает PoseHeadMesh->EditMesh([this, InNewVertices, InConversionType](FDynamicMesh3& InMesh3D) { for (int32 VertId = 0; VertId < InMesh3D.VertexCount(); VertId++) { const FVector3f& InputVertex = InNewVertices[VertId]; const FVector Vertex = ConvertVertex(FVector(InputVertex), InConversionType); InMesh3D.SetVertex(VertId, Vertex); } // Need to recompute the overlay normals so it renders the mesh correctly UE::Geometry::FMeshNormals::QuickRecomputeOverlayNormals(InMesh3D); }, EDynamicMeshChangeType::MeshVertexChange, EDynamicMeshAttributeChangeFlags::VertexPositions | EDynamicMeshAttributeChangeFlags::NormalsTangents)
285   Вызывает OnTemplateMeshChanged.Broadcast()
287 Иначе
289   Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Mismatch in number of vertices when setting mesh for %ls pose. %d vertices provided but %d are expected", *UMetaHumanIdentityPose::PoseTypeAsString(InPoseType), InNewVertices.Num(), PoseHeadMesh->GetMeshRef().VertexCount())
```

<a id="sym-480831"></a>

## UMetaHumanTemplateMeshComponent::SetPoseHeadMeshVertices::__anonbe5c619f0202

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 272 · function

```
UMetaHumanTemplateMeshComponent::SetPoseHeadMeshVertices::__anonbe5c619f0202(FDynamicMesh3& InMesh3D)
```

Лямбда AST · строки 272–283

```
271 Захват лямбды — [this, InNewVertices, InConversionType]
273 Цикл — for (int32 VertId = 0; VertId < InMesh3D.VertexCount(); VertId++)
275   Объявляет — const FVector3f& InputVertex = InNewVertices[VertId];
276   Объявляет — const FVector Vertex = ConvertVertex(FVector(InputVertex), InConversionType);
277   Вызывает InMesh3D.SetVertex(VertId, Vertex)
281 Вызывает UE::Geometry::FMeshNormals::QuickRecomputeOverlayNormals(InMesh3D)
```

<a id="sym-480832"></a>

## UMetaHumanTemplateMeshComponent::GetPoseHeadMeshVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 293 · function

```
void UMetaHumanTemplateMeshComponent::GetPoseHeadMeshVertices(EIdentityPoseType InPoseType,const FTransform & InTransform,ETemplateVertexConversion InConvertionType,TArray<FVector> & OutPoseHeadVertices) const
```

AST · строки 293–306

```
295 Объявляет — UDynamicMesh* HeadMesh = GetPoseHeadMesh(InPoseType);
296 Объявляет — const UE::Geometry::FDynamicMesh3& Mesh = HeadMesh->GetMeshRef();
298 Вызывает OutPoseHeadVertices.SetNumUninitialized(Mesh.VertexCount())
300 Цикл — for (int32 VertexId = 0; VertexId < Mesh.VertexCount(); ++VertexId)
302   Объявляет — FVector Vertex = Mesh.GetVertex(VertexId);
303   Записывает в Vertex значение InTransform.TransformPosition(Vertex)
304   Записывает в OutPoseHeadVertices[VertexId] значение ConvertVertex(Vertex, InConvertionType)
```

<a id="sym-480833"></a>

## UMetaHumanTemplateMeshComponent::GetEyeMeshesVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 308 · function

```
void UMetaHumanTemplateMeshComponent::GetEyeMeshesVertices(const FTransform & InTransform,ETemplateVertexConversion InConversionType,TArray<FVector> & OutLeftEyeVertices,TArray<FVector> & OutRightEyeVertices) const
```

AST · строки 308–327

```
310 Вызывает check(LeftEyeComponent->GetMesh()->VertexCount() == RightEyeComponent->GetMesh()->VertexCount())
311 Объявляет — const int32 NumVerts = LeftEyeComponent->GetMesh()->VertexCount();
312 Вызывает OutLeftEyeVertices.SetNumUninitialized(NumVerts)
313 Вызывает OutRightEyeVertices.SetNumUninitialized(NumVerts)
315 Цикл — for (int32 VertexId = 0; VertexId < NumVerts; ++VertexId)
317   Объявляет — FVector LeftEyeVertex = LeftEyeComponent->GetMesh()->GetVertex(VertexId);
318   Объявляет — FVector RightEyeVertex = RightEyeComponent->GetMesh()->GetVertex(VertexId);
321   Записывает в LeftEyeVertex значение InTransform.TransformPosition(LeftEyeVertex)
322   Записывает в RightEyeVertex значение InTransform.TransformPosition(RightEyeVertex)
324   Записывает в OutLeftEyeVertices[VertexId] значение ConvertVertex(LeftEyeVertex, InConversionType)
325   Записывает в OutRightEyeVertices[VertexId] значение ConvertVertex(RightEyeVertex, InConversionType)
```

<a id="sym-480834"></a>

## UMetaHumanTemplateMeshComponent::GetTeethMeshVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 329 · function

```
void UMetaHumanTemplateMeshComponent::GetTeethMeshVertices(const FTransform & InTransform,ETemplateVertexConversion InConversionType,TArray<FVector> & OutTeethVertices) const
```

AST · строки 329–343

```
331 Объявляет — const int32 NumVerts = TeethMeshComponent->GetMesh()->VertexCount();
332 Вызывает OutTeethVertices.SetNumUninitialized(NumVerts)
334 Цикл — for (int32 VertexId = 0; VertexId < NumVerts; ++VertexId)
336   Объявляет — FVector TeethVertex = TeethMeshComponent->GetMesh()->GetVertex(VertexId);
339   Записывает в TeethVertex значение InTransform.TransformPosition(TeethVertex)
341   Записывает в OutTeethVertices[VertexId] значение ConvertVertex(TeethVertex, InConversionType)
```

<a id="sym-480835"></a>

## UMetaHumanTemplateMeshComponent::SetEyeMeshesVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 346 · function

```
void UMetaHumanTemplateMeshComponent::SetEyeMeshesVertices(TConstArrayView<FVector3f> InLeftEyeVertices,TConstArrayView<FVector3f> InRightEyeVertices,ETemplateVertexConversion InConversionType)
```

AST · строки 346–393

```
348 Вызывает check(LeftEyeComponent->GetDynamicMesh())
349 Вызывает check(RightEyeComponent->GetDynamicMesh())
351 Если (InLeftEyeVertices.Num() == LeftEyeComponent->GetMesh()->VertexCount() && InRightEyeVertices.Num() == RightEyeComponent->GetMesh()->VertexCount())
353   Объявляет — constexpr EDynamicMeshAttributeChangeFlags ChangeFlags = EDynamicMeshAttributeChangeFlags::VertexPositions | EDynamicMeshAttributeChangeFlags::NormalsTangents;
355   Вызывает LeftEyeComponent->GetDynamicMesh()->EditMesh([InLeftEyeVertices, InConversionType](FDynamicMesh3& InMesh3D) { int32 Ctr = 0; for (const FVector3f& Vertex : InLeftEyeVertices) { InMesh3D.SetVertex(Ctr++, ConvertVertex(FVector(Vertex), InConversionType)); } // Need to recompute the overlay normals so it renders the mesh correctly UE::Geometry::FMeshNormals::QuickRecomputeOverlayNormals(InMesh3D); }, EDynamicMeshChangeType::MeshVertexChange, ChangeFlags)
368   Вызывает RightEyeComponent->GetDynamicMesh()->EditMesh([InRightEyeVertices, InConversionType](FDynamicMesh3& InMesh3D) { int32 Ctr = 0; for (const FVector3f& Vertex : InRightEyeVertices) { InMesh3D.SetVertex(Ctr++, ConvertVertex(FVector(Vertex), InConversionType)); } // Need to recompute the overlay normals so it renders the mesh correctly UE::Geometry::FMeshNormals::QuickRecomputeOverlayNormals(InMesh3D); }, EDynamicMeshChangeType::MeshVertexChange, ChangeFlags)
381   Вызывает OnTemplateMeshChanged.Broadcast()
383 Иначе
385   Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Mismatch in number of vertices when setting mesh for eyes. Expected %d for left eye but %d provided. Expected %d for right eye but %d provided", LeftEyeComponent->GetMesh()->VertexCount(), InLeftEyeVertices.Num(), RightEyeComponent->GetMesh()->VertexCount(), InRightEyeVertices.Num())
```

<a id="sym-480836"></a>

## UMetaHumanTemplateMeshComponent::SetEyeMeshesVertices::__anonbe5c619f0302

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 356 · function

```
UMetaHumanTemplateMeshComponent::SetEyeMeshesVertices::__anonbe5c619f0302(FDynamicMesh3& InMesh3D)
```

Лямбда AST · строки 356–366

```
355 Захват лямбды — [InLeftEyeVertices, InConversionType]
357 Объявляет — int32 Ctr = 0;
358 Перебор — for (const FVector3f& Vertex : InLeftEyeVertices)
360   Вызывает InMesh3D.SetVertex(Ctr++, ConvertVertex(FVector(Vertex), InConversionType))
364 Вызывает UE::Geometry::FMeshNormals::QuickRecomputeOverlayNormals(InMesh3D)
```

<a id="sym-480837"></a>

## UMetaHumanTemplateMeshComponent::SetEyeMeshesVertices::__anonbe5c619f0402

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 369 · function

```
UMetaHumanTemplateMeshComponent::SetEyeMeshesVertices::__anonbe5c619f0402(FDynamicMesh3& InMesh3D)
```

Лямбда AST · строки 369–379

```
368 Захват лямбды — [InRightEyeVertices, InConversionType]
370 Объявляет — int32 Ctr = 0;
371 Перебор — for (const FVector3f& Vertex : InRightEyeVertices)
373   Вызывает InMesh3D.SetVertex(Ctr++, ConvertVertex(FVector(Vertex), InConversionType))
377 Вызывает UE::Geometry::FMeshNormals::QuickRecomputeOverlayNormals(InMesh3D)
```

<a id="sym-480838"></a>

## UMetaHumanTemplateMeshComponent::SetEyeMeshesVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 395 · function

```
void UMetaHumanTemplateMeshComponent::SetEyeMeshesVisibility(bool bInVisible)
```

AST · строки 395–403

```
397 Записывает в bShowEyes значение bInVisible
399 Вызывает RightEyeComponent->SetVisibility(IsVisible() && bShowEyes)
400 Вызывает LeftEyeComponent->SetVisibility(IsVisible() && bShowEyes)
402 Вызывает OnTemplateMeshChanged.Broadcast()
```

<a id="sym-480839"></a>

## UMetaHumanTemplateMeshComponent::SetTeethMeshVisibility

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 405 · function

```
void UMetaHumanTemplateMeshComponent::SetTeethMeshVisibility(bool bInVisible)
```

AST · строки 405–411

```
407 Записывает в bShowTeethMesh значение bInVisible
409 Вызывает TeethMeshComponent->SetVisibility(IsVisible() && bShowTeethMesh)
410 Вызывает OnTemplateMeshChanged.Broadcast()
```

<a id="sym-480840"></a>

## UMetaHumanTemplateMeshComponent::BakeEyeMeshesTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 413 · function

```
void UMetaHumanTemplateMeshComponent::BakeEyeMeshesTransform(const FTransform & InTransform)
```

AST · строки 413–436

```
415 Вызывает check(LeftEyeComponent->GetDynamicMesh())
416 Вызывает check(RightEyeComponent->GetDynamicMesh())
418 Объявляет — constexpr EDynamicMeshAttributeChangeFlags ChangeFlags = EDynamicMeshAttributeChangeFlags::VertexPositions | EDynamicMeshAttributeChangeFlags::NormalsTangents;
420 Объявляет — auto BakeTransform = [&InTransform](FDynamicMesh3& InMesh3D) { for (int32 VertexId = 0; VertexId < InMesh3D.VertexCount(); ++VertexId) { const FVector Vertex = InMesh3D.GetVertex(VertexId); InMesh3D.SetVertex(VertexId, InTransform.TransformPosition(Vertex)); } // Need to recompute the overlay normals so it renders the mesh correctly UE::Geometry::FMeshNormals::QuickRecomputeOverlayNormals(InMesh3D); };
432 Вызывает LeftEyeComponent->GetDynamicMesh()->EditMesh(BakeTransform, EDynamicMeshChangeType::MeshVertexChange, ChangeFlags)
433 Вызывает RightEyeComponent->GetDynamicMesh()->EditMesh(BakeTransform, EDynamicMeshChangeType::MeshVertexChange, ChangeFlags)
435 Вызывает OnTemplateMeshChanged.Broadcast()
```

<a id="sym-480841"></a>

## UMetaHumanTemplateMeshComponent::BakeEyeMeshesTransform::__anonbe5c619f0502

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 421 · function

```
UMetaHumanTemplateMeshComponent::BakeEyeMeshesTransform::__anonbe5c619f0502(FDynamicMesh3& InMesh3D)
```

Лямбда AST · строки 421–430

```
420 Захват лямбды — [&InTransform]
422 Цикл — for (int32 VertexId = 0; VertexId < InMesh3D.VertexCount(); ++VertexId)
424   Объявляет — const FVector Vertex = InMesh3D.GetVertex(VertexId);
425   Вызывает InMesh3D.SetVertex(VertexId, InTransform.TransformPosition(Vertex))
429 Вызывает UE::Geometry::FMeshNormals::QuickRecomputeOverlayNormals(InMesh3D)
```

<a id="sym-480842"></a>

## UMetaHumanTemplateMeshComponent::SetTeethMeshVertices

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 438 · function

```
void UMetaHumanTemplateMeshComponent::SetTeethMeshVertices(TConstArrayView<FVector3f> InNewVertices,ETemplateVertexConversion InConversionType) const
```

AST · строки 438–465

```
440 Вызывает check(FittedTeethMesh)
442 Если (FittedTeethMesh->GetMeshRef().VertexCount() == InNewVertices.Num())
444   Вызывает FittedTeethMesh->EditMesh([InNewVertices, InConversionType](FDynamicMesh3& InMesh3D) { int32 Ctr = 0; for (const FVector3f& Vertex : InNewVertices) { InMesh3D.SetVertex(Ctr++, ConvertVertex(FVector(Vertex), InConversionType)); } // Need to recompute the overlay normals so it renders the mesh correctly UE::Geometry::FMeshNormals::QuickRecomputeOverlayNormals(InMesh3D); }, EDynamicMeshChangeType::MeshVertexChange, EDynamicMeshAttributeChangeFlags::VertexPositions | EDynamicMeshAttributeChangeFlags::NormalsTangents)
457   Вызывает TeethMeshComponent->GetDynamicMesh()->SetMesh(FittedTeethMesh->GetMeshRef())
459   Вызывает OnTemplateMeshChanged.Broadcast()
461 Иначе
463   Вызывает UE_LOGF(LogMetaHumanIdentity, Error, "Mismatch in number of vertices when setting mesh for teeth. %d vertices provided but %d are expected", InNewVertices.Num(), FittedTeethMesh->GetMeshRef().VertexCount())
```

<a id="sym-480843"></a>

## UMetaHumanTemplateMeshComponent::SetTeethMeshVertices::__anonbe5c619f0602

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 445 · function

```
UMetaHumanTemplateMeshComponent::SetTeethMeshVertices::__anonbe5c619f0602(FDynamicMesh3& InMesh3D)
```

Лямбда AST · строки 445–455

```
444 Захват лямбды — [InNewVertices, InConversionType]
446 Объявляет — int32 Ctr = 0;
447 Перебор — for (const FVector3f& Vertex : InNewVertices)
449   Вызывает InMesh3D.SetVertex(Ctr++, ConvertVertex(FVector(Vertex), InConversionType))
453 Вызывает UE::Geometry::FMeshNormals::QuickRecomputeOverlayNormals(InMesh3D)
```

<a id="sym-480844"></a>

## UMetaHumanTemplateMeshComponent::BakeTeethMeshTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 467 · function

```
void UMetaHumanTemplateMeshComponent::BakeTeethMeshTransform(const FTransform & InTransform)
```

AST · строки 467–502

```
470 Объявляет — UMetaHumanTemplateMeshComponent* TemplateMeshComponentCDO = GetMutableDefault<UMetaHumanTemplateMeshComponent>();
471 Если (TemplateMeshComponentCDO->OriginalTeethMesh->IsEmpty() || TemplateMeshComponentCDO->FittedTeethMesh->IsEmpty())
473   Вызывает TemplateMeshComponentCDO->LoadMeshAssets()
476 Вызывает OriginalTeethMesh->SetMesh(TemplateMeshComponentCDO->OriginalTeethMesh->GetMeshRef())
477 Вызывает FittedTeethMesh->SetMesh(TemplateMeshComponentCDO->FittedTeethMesh->GetMeshRef())
479 Если (!InTransform.Identical(&FTransform::Identity, 0))
481   Объявляет — auto BakeTransform = [&InTransform](FDynamicMesh3& InMesh3D) { for (int32 VertexId = 0; VertexId < InMesh3D.VertexCount(); ++VertexId) { const FVector Vertex = InMesh3D.GetVertex(VertexId); InMesh3D.SetVertex(VertexId, InTransform.TransformPosition(Vertex)); } // Need to recompute the overlay normals so it renders the mesh correctly UE::Geometry::FMeshNormals::QuickRecomputeOverlayNormals(InMesh3D); };
493   Объявляет — constexpr EDynamicMeshAttributeChangeFlags ChangeFlags = EDynamicMeshAttributeChangeFlags::VertexPositions | EDynamicMeshAttributeChangeFlags::NormalsTangents;
494   Вызывает OriginalTeethMesh->EditMesh(BakeTransform, EDynamicMeshChangeType::MeshVertexChange, ChangeFlags)
495   Вызывает FittedTeethMesh->EditMesh(BakeTransform, EDynamicMeshChangeType::MeshVertexChange, ChangeFlags)
499 Вызывает TeethMeshComponent->GetDynamicMesh()->SetMesh(bShowFittedTeeth ? FittedTeethMesh->GetMeshRef() : OriginalTeethMesh->GetMeshRef())
501 Вызывает OnTemplateMeshChanged.Broadcast()
```

<a id="sym-480845"></a>

## UMetaHumanTemplateMeshComponent::BakeTeethMeshTransform::__anonbe5c619f0702

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 482 · function

```
UMetaHumanTemplateMeshComponent::BakeTeethMeshTransform::__anonbe5c619f0702(FDynamicMesh3& InMesh3D)
```

Лямбда AST · строки 482–491

```
481 Захват лямбды — [&InTransform]
483 Цикл — for (int32 VertexId = 0; VertexId < InMesh3D.VertexCount(); ++VertexId)
485   Объявляет — const FVector Vertex = InMesh3D.GetVertex(VertexId);
486   Вызывает InMesh3D.SetVertex(VertexId, InTransform.TransformPosition(Vertex))
490 Вызывает UE::Geometry::FMeshNormals::QuickRecomputeOverlayNormals(InMesh3D)
```

<a id="sym-480846"></a>

## UMetaHumanTemplateMeshComponent::ResetMeshes

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/MetaHumanTemplateMeshComponent.cpp, строка 504 · function

```
void UMetaHumanTemplateMeshComponent::ResetMeshes()
```

AST · строки 504–527

```
506 Объявляет — UMetaHumanTemplateMeshComponent* TemplateMeshComponentCDO = GetMutableDefault<UMetaHumanTemplateMeshComponent>();
507 Если (TemplateMeshComponentCDO->HeadMeshComponent->GetDynamicMesh()->IsEmpty())
509   Вызывает TemplateMeshComponentCDO->LoadMeshAssets()
512 Вызывает OriginalTeethMesh->SetMesh(TemplateMeshComponentCDO->OriginalTeethMesh->GetMeshRef())
513 Вызывает FittedTeethMesh->SetMesh(TemplateMeshComponentCDO->FittedTeethMesh->GetMeshRef())
514 Вызывает LeftEyeComponent->GetDynamicMesh()->SetMesh(TemplateMeshComponentCDO->LeftEyeComponent->GetDynamicMesh()->GetMeshRef())
515 Вызывает RightEyeComponent->GetDynamicMesh()->SetMesh(TemplateMeshComponentCDO->RightEyeComponent->GetDynamicMesh()->GetMeshRef())
517 Перебор — for (const TPair<EIdentityPoseType, TObjectPtr<UDynamicMesh>>& PoseHeadMeshPair : TemplateMeshComponentCDO->PoseHeadMeshes)
519   Вызывает PoseHeadMeshes[PoseHeadMeshPair.Key]->SetMesh(PoseHeadMeshPair.Value->GetMeshRef())
523 Вызывает HeadMeshComponent->GetDynamicMesh()->SetMesh(PoseHeadMeshes[EIdentityPoseType::Neutral]->GetMeshRef())
524 Вызывает TeethMeshComponent->GetDynamicMesh()->SetMesh(bShowFittedTeeth ? FittedTeethMesh->GetMeshRef() : OriginalTeethMesh->GetMeshRef())
526 Вызывает OnTemplateMeshChanged.Broadcast()
```

<a id="sym-480847"></a>

## UPromotedFrameUtils::InitializeContourDataForFootageFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/PromotedFrameUtils.cpp, строка 28 · function

```
bool UPromotedFrameUtils::InitializeContourDataForFootageFrame(UMetaHumanIdentityPose * InPose,UMetaHumanIdentityFootageFrame * InFootageFrame)
```

AST · строки 28–51

```
30 Объявляет — bool bInitalized = false;
31 Если (UFootageCaptureData* FootageCaptureData = Cast<UFootageCaptureData>(InPose->GetCaptureData()))
33   Если (InPose->GetIsFrameValid(InFootageFrame->FrameNumber) == UMetaHumanIdentityPose::ECurrentFrameValid::Valid)
35     Объявляет — EIdentityPoseType PoseType = InPose->PoseType;
36     Объявляет — FLandmarkConfigIdentityHelper ConfigHelper;
37     Объявляет — ECurvePresetType CurvePreset = ConfigHelper.GetCurvePresetFromIdentityPose(PoseType);
39     Объявляет — const FIntPoint TextureResolution = FootageCaptureData->GetFootageColorResolution();
40     Объявляет — FFrameTrackingContourData ContourData = ConfigHelper.GetDefaultContourDataFromConfig(FVector2D(TextureResolution.X, TextureResolution.Y), CurvePreset);
42     Если (!ContourData.TrackingContours.IsEmpty())
44       Объявляет — const FString ConfigVersion = FMetaHumanContourDataVersion::GetContourDataVersionString();
45       Вызывает InFootageFrame->InitializeMarkersFromParsedConfig(ContourData, ConfigVersion)
46       Записывает в bInitalized значение true
50 Возвращает bInitalized
```

<a id="sym-480848"></a>

## UPromotedFrameUtils::GetPromotedFrameAsPixelArrayFromDisk

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/PromotedFrameUtils.cpp, строка 53 · function

```
bool UPromotedFrameUtils::GetPromotedFrameAsPixelArrayFromDisk(const FString & InImagePath,FIntPoint & OutImageSize,TArray<FColor> & OutLocalSamples)
```

AST · строки 53–73

```
55 Если (UTexture2D* LoadedTex = GetBGRATextureFromFile(InImagePath))
57   Объявляет — FTexture2DMipMap& Mip0 = LoadedTex->GetPlatformData()->Mips[0];
58   Если (FColor* TextureData = (FColor*)Mip0.BulkData.Lock(LOCK_READ_ONLY))
60     Цикл — for (int32 Index = 0; Index < LoadedTex->GetSizeX() * LoadedTex->GetSizeY(); ++Index)
62       Вызывает OutLocalSamples.Add(TextureData[Index])
65     Вызывает Mip0.BulkData.Unlock()
66     Записывает в OutImageSize значение FIntPoint{ LoadedTex->GetSizeX(), LoadedTex->GetSizeY() }
67     Возвращает true
71 Возвращает false
```

<a id="sym-480849"></a>

## UPromotedFrameUtils::GetBGRATextureFromFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/PromotedFrameUtils.cpp, строка 75 · function

```
UTexture2D * UPromotedFrameUtils::GetBGRATextureFromFile(const FString & InFilePath)
```

AST · строки 75–106

```
77 Объявляет — TArray<uint8> FileRawData;
78 Если (FFileHelper::LoadFileToArray(FileRawData, *InFilePath))
80   Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
81   Перебор — for (EImageFormat ImageFormat : {EImageFormat::PNG, EImageFormat::JPEG})
83     Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(ImageFormat);
84     Если (ImageWrapper.IsValid() && ImageWrapper->SetCompressed(FileRawData.GetData(), FileRawData.Num()))
86       Объявляет — TArray<uint8> ImageWrapperData;
88       Если (ImageWrapper->GetRaw(ERGBFormat::BGRA, 8, ImageWrapperData))
90         Объявляет — UTexture2D* TransientTex = UTexture2D::CreateTransient(ImageWrapper->GetWidth(), ImageWrapper->GetHeight());
91         Объявляет — FTexture2DMipMap& Mip0 = TransientTex->GetPlatformData()->Mips[0];
92         Если (FColor* TextureData = (FColor*)Mip0.BulkData.Lock(LOCK_READ_WRITE))
94           Вызывает FMemory::Memcpy(TextureData, ImageWrapperData.GetData(), ImageWrapperData.Num())
95           Вызывает Mip0.BulkData.Unlock()
97           Вызывает TransientTex->UpdateResource()
98           Возвращает TransientTex
105 Возвращает nullptr
```

<a id="sym-480850"></a>

## UPromotedFrameUtils::GetDepthTextureFromFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/PromotedFrameUtils.cpp, строка 108 · function

```
UTexture2D * UPromotedFrameUtils::GetDepthTextureFromFile(const FString & InFilePath)
```

AST · строки 108–144

```
110 Объявляет — TArray<uint8> RawFileData;
111 Если (FFileHelper::LoadFileToArray(RawFileData, *InFilePath))
113   Объявляет — IImageWrapperModule& ImageWrapperModule = FModuleManager::LoadModuleChecked<IImageWrapperModule>(FName("ImageWrapper"));
114   Объявляет — TSharedPtr<IImageWrapper> ImageWrapper = ImageWrapperModule.CreateImageWrapper(EImageFormat::EXR);
115   Если (ImageWrapper.IsValid() && ImageWrapper->SetCompressed(RawFileData.GetData(), RawFileData.Num()))
117     Если (ImageWrapper->GetFormat() == ERGBFormat::GrayF)
119       Объявляет — TArray<uint8> IntData;
120       Если (ImageWrapper->GetRaw(ERGBFormat::GrayF, 32, IntData))
122         Объявляет — TArray<float> DepthData;
123         Вызывает DepthData.SetNumUninitialized(ImageWrapper->GetWidth() * ImageWrapper->GetHeight())
124         Объявляет — const float* FloatData = static_cast<const float*>((void*)IntData.GetData());
126         Вызывает FMemory::Memcpy(&DepthData[0], FloatData, ImageWrapper->GetWidth() * ImageWrapper->GetHeight() * sizeof(float))
128         Объявляет — UTexture2D* Texture = UTexture2D::CreateTransient(ImageWrapper->GetWidth(), ImageWrapper->GetHeight(), EPixelFormat::PF_R32_FLOAT);
129         Объявляет — FTexture2DMipMap& DepthMip0 = Texture->GetPlatformData()->Mips[0];
130         Если (float* DepthTextureData = (float*)DepthMip0.BulkData.Lock(LOCK_READ_WRITE))
132           Вызывает FMemory::Memcpy(DepthTextureData, DepthData.GetData(), DepthData.Num() * sizeof(float))
133           Вызывает DepthMip0.BulkData.Unlock()
135           Вызывает Texture->UpdateResource()
136           Возвращает Texture
143 Возвращает nullptr
```

<a id="sym-480851"></a>

## UPromotedFrameUtils::GetImagePathForFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/PromotedFrameUtils.cpp, строка 146 · function

```
FString UPromotedFrameUtils::GetImagePathForFrame(const UFootageCaptureData * InFootageCaptureData,const FString & InCamera,const int32 InFrameId,bool bInIsImageSequence,ETimecodeAlignment InAlignment)
```

AST · строки 146–172

```
148 Вызывает check(InFootageCaptureData && InFootageCaptureData->IsInitialized(ECaptureDataInitializedCheck::Full))
150 Объявляет — int32 ViewIndex = -1;
152 Если (InFootageCaptureData)
154   Записывает в ViewIndex значение InFootageCaptureData->GetViewIndexByCameraName(InCamera)
157 Вызывает check(ViewIndex >= 0 && ViewIndex < InFootageCaptureData->ImageSequences.Num() && ViewIndex < InFootageCaptureData->DepthSequences.Num())
159 Объявляет — FString CurrentImagePath;
160 Объявляет — UImgMediaSource* MediaSequence = bInIsImageSequence ? InFootageCaptureData->ImageSequences[ViewIndex] : InFootageCaptureData->DepthSequences[ViewIndex];
161 Объявляет — TArray<FString> FrameImageNames;
162 Вызывает FImageSequenceUtils::GetImageSequenceFilesFromPath(MediaSequence->GetFullPath(), FrameImageNames)
164 Объявляет — const int32 FrameNumber = IdentityFrameNumberToImageSequenceFrameNumber(InFootageCaptureData, InCamera, InFrameId, bInIsImageSequence, InAlignment);
166 Если (FrameImageNames.IsValidIndex(FrameNumber))
168   Записывает в CurrentImagePath значение MediaSequence->GetFullPath() / FrameImageNames[FrameNumber]
171 Возвращает CurrentImagePath
```

<a id="sym-480852"></a>

## UPromotedFrameUtils::IdentityFrameNumberToImageSequenceFrameNumber

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/PromotedFrameUtils.cpp, строка 174 · function

```
int32 UPromotedFrameUtils::IdentityFrameNumberToImageSequenceFrameNumber(const UFootageCaptureData * InFootageCaptureData,const FString & InCamera,const int32 InFrameId,bool bInIsImageSequence,ETimecodeAlignment InAlignment)
```

AST · строки 174–203

```
176 Вызывает check(InFootageCaptureData && InFootageCaptureData->IsInitialized(ECaptureDataInitializedCheck::Full))
178 Объявляет — int32 ViewIndex = -1;
180 Если (InFootageCaptureData)
182   Записывает в ViewIndex значение InFootageCaptureData->GetViewIndexByCameraName(InCamera)
185 Вызывает check(ViewIndex >= 0 && ViewIndex < InFootageCaptureData->ImageSequences.Num() && ViewIndex < InFootageCaptureData->DepthSequences.Num())
187 Объявляет — UImgMediaSource* ImageSequence = InFootageCaptureData->ImageSequences[ViewIndex].Get();
188 Объявляет — UImgMediaSource* ResolvedSequence = bInIsImageSequence ? ImageSequence : InFootageCaptureData->DepthSequences[ViewIndex].Get();
191 Объявляет — const FFrameRate ImageRate = ImageSequence->FrameRateOverride;
192 Объявляет — const FFrameRate ResolvedRate = ResolvedSequence->FrameRateOverride;
194 Объявляет — TMap<TWeakObjectPtr<UObject>, TRange<FFrameNumber>> MediaFrameRanges;
195 Объявляет — TRange<FFrameNumber> ProcessingLimitFrameRange, MaxFrameRange;
196 Вызывает InFootageCaptureData->GetFrameRanges(ImageRate, InAlignment, false, MediaFrameRanges, ProcessingLimitFrameRange, MaxFrameRange)
198 Объявляет — const int32 ImageRateOffset = InFrameId - MediaFrameRanges[ResolvedSequence].GetLowerBoundValue().Value;
201 Объявляет — const UE::MetaHuman::FFrameNumberTransformer FrameNumberTransformer(ResolvedRate, ImageRate);
202 Возвращает FrameNumberTransformer.Transform(ImageRateOffset)
```

<a id="sym-480853"></a>

## FMetaHumanIdentityTest::GetTests

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/Tests/MetaHumanIdentityTests.cpp, строка 32 · function

```
FMetaHumanIdentityTest::GetTests(TArray<FString> & OutBeautifiedNames,TArray<FString> & OutTestCommands) const
```

AST · строки 32–44

```
34 Объявляет — TArray<FString> Tests;
36 Вызывает Tests.Add("Pose")
37 Вызывает Tests.Add("Face")
39 Перебор — for (const FString& Test : Tests)
41   Вызывает OutBeautifiedNames.Add(Test)
42   Вызывает OutTestCommands.Add(Test)
```

<a id="sym-480854"></a>

## FMetaHumanIdentityTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/Tests/MetaHumanIdentityTests.cpp, строка 46 · function

```
bool FMetaHumanIdentityTest::RunTest(const FString & InTestCommand)
```

AST · строки 46–125

```
48 Объявляет — bool bIsOK = true;
49 Если (InTestCommand == "Pose")
51   Объявляет — TStrongObjectPtr<UMetaHumanIdentityPose> Pose(NewObject<UMetaHumanIdentityPose>());
52   Вызывает UTEST_NULL("Newly created pose doesn't have capture data set", Pose->GetCaptureData())
53   Вызывает UTEST_FALSE("Newly created pose doesn't have capture data set", Pose->IsCaptureDataValid())
54   Вызывает UTEST_TRUE("Newly created pose doesn't have valid frames", Pose->PromotedFrames.IsEmpty())
55   Вызывает UTEST_NULL("Newly created pose doesn't have valid promoted frame class", Pose->PromotedFrameClass)
56   Вызывает UTEST_TRUE("Newly created pose doesn't have valid frames", Pose->GetAllPromotedFramesWithValidContourData().IsEmpty())
57   Вызывает UTEST_TRUE("Newly created pose doesn't have valid frames", Pose->GetValidContourDataFramesFrontFirst().IsEmpty())
58   Вызывает UTEST_NULL("Newly created pose doesn't have frontal view frame", Pose->GetFrontalViewPromotedFrame())
59   Вызывает UTEST_EQUAL("Newly created pose doesn't have its type set", Pose->PoseType, EIdentityPoseType::Invalid)
60   Вызывает UTEST_TRUE("Newly created pose doesn't have name set", Pose->PoseName.IsEmptyOrWhitespace())
61   Вызывает UTEST_NULL("Newly created pose doesn't have a capture data scene component", Pose->CaptureDataSceneComponent)
62   Вызывает UTEST_FALSE("Newly created pose has eye fitting disabled", Pose->bFitEyes)
63   Вызывает UTEST_EQUAL("Newly create pose has identity pose transform", Pose->PoseTransform, FTransform::Identity)
65   Объявляет — UMetaHumanFaceContourTrackerAsset* DefaultTracker = UMetaHumanFaceContourTrackerAsset::LoadDefaultTracker();
66   Вызывает UTEST_NOT_NULL("Default tracker is valid", DefaultTracker)
68   Вызывает UTEST_TRUE("Newly created pose should load the default tracker", Pose->DefaultTracker == DefaultTracker)
70 Иначе
70   Если (InTestCommand == "Face")
72     Объявляет — TStrongObjectPtr<UMetaHumanIdentityFace> Face(NewObject<UMetaHumanIdentityFace>());
73     Вызывает UTEST_FALSE("Cannot conform newly created faces", Face->CanConform())
74     Вызывает UTEST_TRUE("Face should not have poses when newly created", Face->GetPoses().IsEmpty())
75     Вызывает UTEST_EQUAL("Face should be named 'Face'", Face->GetPartName().ToString(), NSLOCTEXT("FaceTest", "FacePartName", "Face").ToString())
76     Вызывает UTEST_FALSE("Newly created face can't conform", Face->CanConform())
78     Объявляет — TStrongObjectPtr<UMetaHumanIdentityPose> NeutralPose(NewObject<UMetaHumanIdentityPose>(Face.Get()));
79     Вызывает UTEST_NOT_NULL("Neutral pose should be valid", NeutralPose.Get())
81     Вызывает Face->AddPoseOfType(EIdentityPoseType::Neutral, NeutralPose.Get())
82     Вызывает UTEST_TRUE("Face has neutral pose", Face->FindPoseByType(EIdentityPoseType::Neutral) == NeutralPose.Get())
84     Вызывает UTEST_FALSE("Face cannot conform without an initialized captured data", Face->CanConform())
87     Объявляет — TStrongObjectPtr<UMeshCaptureData> CaptureData(NewObject<UMeshCaptureData>());
88     Вызывает UTEST_NOT_NULL("CaptureData should be valid", CaptureData.Get())
89     Вызывает UTEST_FALSE("CaptureData is not initialized by default", CaptureData->IsInitialized(ECaptureDataInitializedCheck::Full))
92     Записывает в CaptureData->TargetMesh значение LoadObject<UStaticMesh>(nullptr, TEXT("/Script/Engine.StaticMesh'/Engine/BasicShapes/Cube.Cube'"))
94     Вызывает UTEST_TRUE("CaptureData should be valid with a TargetMesh set", CaptureData->IsInitialized(ECaptureDataInitializedCheck::Full))
96     Вызывает NeutralPose->SetCaptureData(CaptureData.Get())
98     Объявляет — int32 FrameIndex = 0;
99     Объявляет — UMetaHumanIdentityPromotedFrame* PromotedFrame = NeutralPose->AddNewPromotedFrame(FrameIndex);
100     Вызывает UTEST_NOT_NULL("PromotedFrame should be valid", PromotedFrame)
101     Вызывает UTEST_TRUE("PromotedFrame should be a camera frame", PromotedFrame->IsA<UMetaHumanIdentityCameraFrame>())
102     Вызывает UTEST_FALSE("Frame shouldn't be set a front frame", PromotedFrame->bIsFrontView)
103     Вызывает UTEST_TRUE("Frame should be created as used to solve", PromotedFrame->bUseToSolve)
105     Вызывает UTEST_FALSE("Cannot conform without valid promoted frames", Face->CanConform())
108     Объявляет — FTrackingContour TrackingContour;
109     Вызывает TrackingContour.DensePoints.Add(FVector2D::ZeroVector)
110     Записывает в TrackingContour.State.bActive значение true
111     Вызывает PromotedFrame->ContourData->FrameTrackingContourData.TrackingContours.Add(TEXT("Some Curve"), TrackingContour)
113     Вызывает UTEST_FALSE("Cannot conform without the front frame set", Face->CanConform())
115     Записывает в PromotedFrame->bIsFrontView значение true
117     Вызывает UTEST_TRUE("Should be able to conform with a frame set as the front view", Face->CanConform())
119   Иначе
121     Обновляет bIsOK операцией &= с TestTrue(TEXT("Known test"), false)
124 Возвращает bIsOK
```

<a id="sym-480855"></a>

## FMetaHumanIdentityTemplate2MHTest::RunTest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Private/Tests/MetaHumanIdentityTests.cpp, строка 131 · function

```
bool FMetaHumanIdentityTemplate2MHTest::RunTest(const FString & Parameters)
```

AST · строки 131–162

```
133 Ветка препроцессора — #if WITH_EDITOR
134   Объявляет — FInterchangeDnaModule& DNAImportModule = FInterchangeDnaModule::GetModule();
135   Объявляет — const FString OutputDir = FPaths::ProjectIntermediateDir() / "IdentityTest";
137   Объявляет — FString FaceDNAPath = FMetaHumanCommonDataUtils::GetArchetypeDNAPath(EMetaHumanImportDNAType::Face);
138   Объявляет — TSharedPtr<IDNAReader> FaceDnaReader = ReadDNAFromFile(FaceDNAPath);
140   Объявляет — USkeleton* FaceSkel = LoadObject<USkeleton>(nullptr, FMetaHumanCommonDataUtils::GetAnimatorPluginFaceSkeletonPath());
142   Объявляет — USkeletalMesh* PluginSkelMesh = DNAImportModule.ImportSync("Template_2MHMesh", "/Game/TestData/", FaceDnaReader, FaceSkel);
143   Объявляет — bool bIsOK = TestNotNull(TEXT("Valid Archetype"), PluginSkelMesh);
146   Объявляет — FString LoadedObjectType = TEXT("EditorCylinder");
147   Объявляет — UObject* EditorCylinder = (UStaticMesh*)StaticLoadObject(UStaticMesh::StaticClass(), NULL, *FString::Printf(TEXT("/Engine/EditorMeshes/%s.%s"), *LoadedObjectType, *LoadedObjectType), NULL, LOAD_None, NULL);
156   Записывает в bIsOK значение TestEqual(TEXT("Incompatible Static Mesh"), UMetaHumanIdentityFace::CheckTargetTemplateMesh(EditorCylinder), ETargetTemplateCompatibility::MismatchNumVertices)
158   Записывает в bIsOK значение TestEqual(TEXT("Compatible Skeletal Mesh"), UMetaHumanIdentityFace::CheckTargetTemplateMesh(PluginSkelMesh), ETargetTemplateCompatibility::Valid)
161 Возвращает bIsOK
```

<a id="sym-480856"></a>

## FLandmarkConfigIdentityHelper::FLandmarkConfigIdentityHelper

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/LandmarkConfigIdentityHelper.h, строка 49 · prototype

```
UE_API FLandmarkConfigIdentityHelper::FLandmarkConfigIdentityHelper()
```

[Разбор связанной реализации](symbols-0481.md#sym-480523)

<a id="sym-480857"></a>

## FLandmarkConfigIdentityHelper::~FLandmarkConfigIdentityHelper

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/LandmarkConfigIdentityHelper.h, строка 50 · prototype

```
UE_API FLandmarkConfigIdentityHelper::~FLandmarkConfigIdentityHelper()
```

[Разбор связанной реализации](symbols-0481.md#sym-480524)

<a id="sym-480858"></a>

## FLandmarkConfigIdentityHelper::GetMarkerDefs

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/LandmarkConfigIdentityHelper.h, строка 53 · prototype

```
UE_API TSharedPtr<struct FMarkerDefs> FLandmarkConfigIdentityHelper::GetMarkerDefs() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480525)

Комментарий исходника

```
Returns all the marker definitions as per config
```

<a id="sym-480859"></a>

## FLandmarkConfigIdentityHelper::GetGroupListForSelectedPreset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/LandmarkConfigIdentityHelper.h, строка 55 · prototype

```
UE_API TArray<FString> FLandmarkConfigIdentityHelper::GetGroupListForSelectedPreset(const ECurvePresetType & InSelectedPose) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480535)

<a id="sym-480860"></a>

## FLandmarkConfigIdentityHelper::ProjectPromotedFrameCurvesOnTemplateMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/LandmarkConfigIdentityHelper.h, строка 58 · prototype

```
UE_API FFrameTrackingContourData FLandmarkConfigIdentityHelper::ProjectPromotedFrameCurvesOnTemplateMesh(const struct FMinimalViewInfo & InViewInfo,const TMap<EIdentityPartMeshes,TArray<FVector>> & InTemplateMeshVertices,const ECurvePresetType & InSelectedPreset,const FIntRect & InViewRect) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480538)

Комментарий исходника

```
Projects the 2D points based on 3D position of vertex IDs of the archetype mesh
```

<a id="sym-480861"></a>

## FLandmarkConfigIdentityHelper::GetDefaultContourDataFromConfig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/LandmarkConfigIdentityHelper.h, строка 62 · prototype

```
UE_API FFrameTrackingContourData FLandmarkConfigIdentityHelper::GetDefaultContourDataFromConfig(const FVector2D & InTexResolution,const ECurvePresetType & InSelectedPreset) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480539)

Комментарий исходника

```
Uses preset values for curves in the config
```

<a id="sym-480862"></a>

## FLandmarkConfigIdentityHelper::GetCurvePresetFromIdentityPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/LandmarkConfigIdentityHelper.h, строка 65 · prototype

```
UE_API ECurvePresetType FLandmarkConfigIdentityHelper::GetCurvePresetFromIdentityPose(const EIdentityPoseType & InIdentityPoseType) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480536)

Комментарий исходника

```
Convert Identity Pose Type enum into a curve preset type
```

<a id="sym-480863"></a>

## FLandmarkConfigIdentityHelper::GetProjectedScreenCoordinates

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/LandmarkConfigIdentityHelper.h, строка 69 · prototype

```
UE_API void FLandmarkConfigIdentityHelper::GetProjectedScreenCoordinates(const TArray<FVector> & InWorldPositions,const struct FMinimalViewInfo & InViewInfo,TArray<FVector2d> & OutScreenPositions,const FIntRect & InViewRect) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480537)

<a id="sym-480864"></a>

## FLandmarkConfigIdentityHelper::PopulateMarkerDataFromConfig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/LandmarkConfigIdentityHelper.h, строка 72 · prototype

```
UE_API void FLandmarkConfigIdentityHelper::PopulateMarkerDataFromConfig(const TMap<FJsonObject::FStringType,TSharedPtr<class FJsonValue>> & InConfigContourData)
```

[Разбор связанной реализации](symbols-0481.md#sym-480529)

<a id="sym-480865"></a>

## FLandmarkConfigIdentityHelper::LoadCurvesAndLandmarksFromJson

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/LandmarkConfigIdentityHelper.h, строка 74 · prototype

```
UE_API bool FLandmarkConfigIdentityHelper::LoadCurvesAndLandmarksFromJson(const FString & InFileName)
```

[Разбор связанной реализации](symbols-0481.md#sym-480526)

<a id="sym-480866"></a>

## FLandmarkConfigIdentityHelper::LoadGroupsFromJson

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/LandmarkConfigIdentityHelper.h, строка 75 · prototype

```
UE_API bool FLandmarkConfigIdentityHelper::LoadGroupsFromJson(const FString & InFileName) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480527)

<a id="sym-480867"></a>

## FLandmarkConfigIdentityHelper::GetCurvesForPreset

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/LandmarkConfigIdentityHelper.h, строка 77 · prototype

```
UE_API TArray<struct FMarkerCurveDef> FLandmarkConfigIdentityHelper::GetCurvesForPreset(const ECurvePresetType & InSelectedPose) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480530)

<a id="sym-480868"></a>

## FLandmarkConfigIdentityHelper::GetMeshPartFromConfigName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/LandmarkConfigIdentityHelper.h, строка 79 · prototype

```
UE_API EIdentityPartMeshes FLandmarkConfigIdentityHelper::GetMeshPartFromConfigName(const FString & InMeshName) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480534)

<a id="sym-480869"></a>

## UMetaHumanIdentityThumbnailInfo::UMetaHumanIdentityThumbnailInfo

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 40 · prototype

```
UMetaHumanIdentityThumbnailInfo::UMetaHumanIdentityThumbnailInfo()
```

[Разбор связанной реализации](symbols-0481.md#sym-480540)

<a id="sym-480870"></a>

## UMetaHumanIdentity::UMetaHumanIdentity

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 73 · prototype

```
UMetaHumanIdentity::UMetaHumanIdentity()
```

[Разбор связанной реализации](symbols-0481.md#sym-480541)

<a id="sym-480871"></a>

## UMetaHumanIdentity::PostLoad

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 76 · prototype

```
void UMetaHumanIdentity::PostLoad()
```

[Разбор связанной реализации](symbols-0481.md#sym-480543)

Комментарий исходника

```
~Begin UObject interface
```

<a id="sym-480872"></a>

## UMetaHumanIdentity::PostInitProperties

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 77 · prototype

```
void UMetaHumanIdentity::PostInitProperties()
```

[Разбор связанной реализации](symbols-0481.md#sym-480542)

<a id="sym-480873"></a>

## UMetaHumanIdentity::GetPrimaryAssetId

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 78 · prototype

```
FPrimaryAssetId UMetaHumanIdentity::GetPrimaryAssetId() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480549)

<a id="sym-480874"></a>

## UMetaHumanIdentity::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 81 · prototype

```
UMetaHumanIdentity::DECLARE_MULTICAST_DELEGATE_OneParam(FOnAutoRigServiceFinishedDelegate,bool)
```

Явное объявление · строки 81–81

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAutoRigServiceFinishedDelegate,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-480875"></a>

## UMetaHumanIdentity::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 82 · prototype

```
UMetaHumanIdentity::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnAutoRigServiceFinishedDynamicDelegate,bool,bInSuccess)
```

Явное объявление · строки 82–82

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAutoRigServiceFinishedDynamicDelegate,bool,bInSuccess). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-480876"></a>

## UMetaHumanIdentity::FindPartOfClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 94 · prototype

```
class:UMetaHumanIdentityPart * UMetaHumanIdentity::FindPartOfClass(TSubclassOf<class UMetaHumanIdentityPart> InPartClass) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480545)

Комментарий исходника

```
Looks for a Part of the given class in the array of parts. Returns nullptr if no Part was found
```

<a id="sym-480877"></a>

## UMetaHumanIdentity::GetOrCreatePartOfClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 98 · prototype

```
class:UMetaHumanIdentityPart * UMetaHumanIdentity::GetOrCreatePartOfClass(TSubclassOf<class UMetaHumanIdentityPart> InPartClass)
```

[Разбор связанной реализации](symbols-0481.md#sym-480544)

Комментарий исходника

```
Looks for a Part of the given class in the array of parts. Creates and return a new one if not found
```

<a id="sym-480878"></a>

## UMetaHumanIdentity::FindPartOfClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 105 · function

```
SearchType * UMetaHumanIdentity::FindPartOfClass() const
```

AST · строки 105–109

```
107 Вызывает ensure(SearchType::StaticClass()->IsChildOf(UMetaHumanIdentityPart::StaticClass()))
108 Возвращает Cast<SearchType>(FindPartOfClass(SearchType::StaticClass()))
```

<a id="sym-480879"></a>

## UMetaHumanIdentity::CanAddPartOfClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 113 · prototype

```
bool UMetaHumanIdentity::CanAddPartOfClass(TSubclassOf<class UMetaHumanIdentityPart> InPartClass) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480547)

Комментарий исходника

```
Returns true if the given Part class can be added to the MetaHuman Identity being edited
```

<a id="sym-480880"></a>

## UMetaHumanIdentity::CanAddPoseOfClass

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 117 · prototype

```
bool UMetaHumanIdentity::CanAddPoseOfClass(TSubclassOf<class UMetaHumanIdentityPose> InPoseClass,EIdentityPoseType InPoseType) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480548)

Комментарий исходника

```
Returns true if the given Pose class can be added to the MetaHuman Identity being edited
```

<a id="sym-480881"></a>

## UMetaHumanIdentity::ImportDNAFile

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 123 · prototype

```
EIdentityErrorCode UMetaHumanIdentity::ImportDNAFile(const FString & InDNAFilePath,EDNADataLayer InDnaDataLayer,const FString & InBrowsFilePath)
```

[Разбор связанной реализации](symbols-0481.md#sym-480551)

Комментарий исходника

```
Initialize the MetaHuman Identity from a DNA file. The MetaHuman Identity must already have a face for this to succeeded
```

<a id="sym-480882"></a>

## UMetaHumanIdentity::ExportDNADataToFiles

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 127 · prototype

```
bool UMetaHumanIdentity::ExportDNADataToFiles(const FString & InDnaPathWithName,const FString & InBrowsPathWithName)
```

[Разбор связанной реализации](symbols-0481.md#sym-480552)

Комментарий исходника

```
Export DNA and brows data to files at selected location
```

<a id="sym-480883"></a>

## UMetaHumanIdentity::ImportDNA

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 130 · prototype

```
EIdentityErrorCode UMetaHumanIdentity::ImportDNA(TSharedPtr<class IDNAReader> InDNAReader,const TArray<uint8> & InBrowsBuffer)
```

[Разбор связанной реализации](symbols-0481.md#sym-480550)

Комментарий исходника

```
Initialize the MetaHuman Identity from a DNA. The MetaHuman Identity must already have a face for this to succeeded
```

<a id="sym-480884"></a>

## UMetaHumanIdentity::StartFrameTrackingPipeline

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 135 · prototype

```
void UMetaHumanIdentity::StartFrameTrackingPipeline(const TArray<FColor> & InImageData,int32 InWidth,int32 InHeight,const FString & InDepthFramePath,UMetaHumanIdentityPose * InPose,UMetaHumanIdentityPromotedFrame * InPromotedFrame,bool bInShowProgress)
```

[Разбор связанной реализации](symbols-0481.md#sym-480556)

<a id="sym-480885"></a>

## UMetaHumanIdentity::SetBlockingProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 139 · prototype

```
void UMetaHumanIdentity::SetBlockingProcessing(bool bInBlockingProcessing)
```

[Разбор связанной реализации](symbols-0481.md#sym-480561)

<a id="sym-480886"></a>

## UMetaHumanIdentity::IsFrameTrackingPipelineProcessing

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 142 · prototype

```
bool UMetaHumanIdentity::IsFrameTrackingPipelineProcessing() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480562)

<a id="sym-480887"></a>

## UMetaHumanIdentity::LogInToAutoRigService

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 145 · prototype

```
void UMetaHumanIdentity::LogInToAutoRigService()
```

[Разбор связанной реализации](symbols-0481.md#sym-480563)

<a id="sym-480888"></a>

## UMetaHumanIdentity::IsLoggedInToService

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 149 · prototype

```
bool UMetaHumanIdentity::IsLoggedInToService()
```

[Разбор связанной реализации](symbols-0481.md#sym-480564)

Комментарий исходника

```
This function checks if there's a session stored. There is NO request sent to check if the token is actually valid
```

<a id="sym-480889"></a>

## UMetaHumanIdentity::IsAutoRiggingInProgress

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 152 · prototype

```
bool UMetaHumanIdentity::IsAutoRiggingInProgress()
```

[Разбор связанной реализации](symbols-0481.md#sym-480565)

<a id="sym-480890"></a>

## UMetaHumanIdentity::CreateDNAForIdentity

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 155 · prototype

```
void UMetaHumanIdentity::CreateDNAForIdentity(bool bInLogOnly)
```

[Разбор связанной реализации](symbols-0481.md#sym-480566)

<a id="sym-480891"></a>

## UMetaHumanIdentity::DiagnosticsIndicatesProcessingIssue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 158 · prototype

```
bool UMetaHumanIdentity::DiagnosticsIndicatesProcessingIssue(FText & OutDiagnosticsWarningMessage) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480571)

<a id="sym-480892"></a>

## UMetaHumanIdentity::HandleError

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 188 · prototype

```
bool UMetaHumanIdentity::HandleError(EIdentityErrorCode InErrorCode,bool bInLogOnly=false)
```

[Разбор связанной реализации](symbols-0481.md#sym-480574)

Комментарий исходника

```
Deals with error produced by the MetaHuman Identity process - logs message and optionally show user dialog; returns false if an Error and true if no errors, or just a Warning
```

<a id="sym-480893"></a>

## UMetaHumanIdentity::GetPoseCaptureData

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 193 · prototype

```
UCaptureData * UMetaHumanIdentity::GetPoseCaptureData(EIdentityPoseType InPoseType) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480555)

<a id="sym-480894"></a>

## UMetaHumanIdentity::GetHashedIdentityAssetID

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 196 · prototype

```
FString UMetaHumanIdentity::GetHashedIdentityAssetID()
```

[Разбор связанной реализации](symbols-0481.md#sym-480554)

Комментарий исходника

```
Returns a hashed PrimaryAssetType/PrimaryAssetName identifier. Used for telemetry
```

<a id="sym-480895"></a>

## UMetaHumanIdentity::GetMetaHumanAuthoringObjectsPresent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 198 · prototype

```
bool UMetaHumanIdentity::GetMetaHumanAuthoringObjectsPresent() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480577)

<a id="sym-480896"></a>

## UMetaHumanIdentity::StartPipeline

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 202 · prototype

```
void UMetaHumanIdentity::StartPipeline(const TArray<FColor> & InImageData,int32 InWidth,int32 InHeight,const FString & InDepthFramePath,const TArray<FCameraCalibration> & InCalibrations,const FString & InCamera,UMetaHumanIdentityPromotedFrame * InPromotedFrame,bool bInShowProgress,bool bInSkipDiagnostics)
```

[Разбор связанной реализации](symbols-0481.md#sym-480558)

<a id="sym-480897"></a>

## UMetaHumanIdentity::AutoRigProgressEnd

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 206 · prototype

```
void UMetaHumanIdentity::AutoRigProgressEnd(bool bSuccess) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480570)

<a id="sym-480898"></a>

## UMetaHumanIdentity::AutoRigSolveFinished

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 208 · prototype

```
void UMetaHumanIdentity::AutoRigSolveFinished(bool bSuccess,bool bInLogOnly)
```

[Разбор связанной реализации](symbols-0481.md#sym-480572)

<a id="sym-480899"></a>

## UMetaHumanIdentity::HandleIdentityForAutoRigValidation

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 210 · prototype

```
void UMetaHumanIdentity::HandleIdentityForAutoRigValidation(EAutoRigIdentityValidationError InErrorCode,bool bInLogOnly=false)
```

[Разбор связанной реализации](symbols-0481.md#sym-480575)

<a id="sym-480900"></a>

## UMetaHumanIdentity::HandleAutoRigServiceError

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 213 · prototype

```
void UMetaHumanIdentity::HandleAutoRigServiceError(EMetaHumanServiceRequestResult InServiceError,bool bInLogOnly)
```

[Разбор связанной реализации](symbols-0481.md#sym-480576)

<a id="sym-480901"></a>

## UMetaHumanIdentity::IdentityIsReadyForAutoRig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 216 · prototype

```
bool UMetaHumanIdentity::IdentityIsReadyForAutoRig(TArray<FVector> & OutConformedFaceVertices,TArray<FVector> & OutConformedLeftEyeVertices,TArray<FVector> & OutConformedRightEyeVertices,bool bInLogOnly)
```

[Разбор связанной реализации](symbols-0481.md#sym-480573)

<a id="sym-480902"></a>

## UMetaHumanIdentity::SendTelemetryForIdentityAutorigRequest

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentity.h, строка 231 · prototype

```
void UMetaHumanIdentity::SendTelemetryForIdentityAutorigRequest(bool bIsFootageData)
```

[Разбор связанной реализации](symbols-0481.md#sym-480553)

Комментарий исходника

```
Sends a telemetry event when the user invokes MeshToMetaHuman command
```

<a id="sym-480903"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMetaHumanIdentity,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-480904"></a>

## ENUM_RANGE_BY_COUNT

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 47 · prototype

```
ENUM_RANGE_BY_COUNT(ETargetTemplateCompatibility,ETargetTemplateCompatibility::Count)
```

[Одноимённые определения макроса](macros.md#macro-511)

<a id="sym-480905"></a>

## UMetaHumanIdentityPart::Initialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 64 · prototype

```
void UMetaHumanIdentityPart::Initialize()
```

Явное объявление · строки 64–64

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-480906"></a>

## UMetaHumanIdentityPart::GetPartName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 67 · prototype

```
FText UMetaHumanIdentityPart::GetPartName() const
```

Явное объявление · строки 67–67

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-480907"></a>

## UMetaHumanIdentityPart::GetPartDescription

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 70 · prototype

```
FText UMetaHumanIdentityPart::GetPartDescription() const
```

Явное объявление · строки 70–70

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-480908"></a>

## UMetaHumanIdentityPart::GetPartIcon

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 73 · prototype

```
FSlateIcon UMetaHumanIdentityPart::GetPartIcon(const FName & InPropertyName=NAME_None) const
```

Явное объявление · строки 73–73

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-480909"></a>

## UMetaHumanIdentityPart::GetPartTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 76 · prototype

```
FText UMetaHumanIdentityPart::GetPartTooltip(const FName & InPropertyName=NAME_None) const
```

Явное объявление · строки 76–76

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-480910"></a>

## UMetaHumanIdentityPart::DiagnosticsIndicatesProcessingIssue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 80 · prototype

```
bool UMetaHumanIdentityPart::DiagnosticsIndicatesProcessingIssue(FText & OutDiagnosticsWarningMessage) const
```

Явное объявление · строки 80–80

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-480911"></a>

## UMetaHumanIdentityFace::UMetaHumanIdentityFace

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 112 · prototype

```
UE_API UMetaHumanIdentityFace::UMetaHumanIdentityFace()
```

[Разбор связанной реализации](symbols-0481.md#sym-480584)

<a id="sym-480912"></a>

## UMetaHumanIdentityFace::Initialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 115 · prototype

```
UE_API void UMetaHumanIdentityFace::Initialize()
```

[Разбор связанной реализации](symbols-0481.md#sym-480664)

Комментарий исходника

```
~UMetaHumanIdentityFace Interface
```

<a id="sym-480913"></a>

## UMetaHumanIdentityFace::GetPartName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 116 · prototype

```
UE_API FText UMetaHumanIdentityFace::GetPartName() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480585)

<a id="sym-480914"></a>

## UMetaHumanIdentityFace::GetPartDescription

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 117 · prototype

```
UE_API FText UMetaHumanIdentityFace::GetPartDescription() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480586)

<a id="sym-480915"></a>

## UMetaHumanIdentityFace::GetPartIcon

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 118 · prototype

```
UE_API FSlateIcon UMetaHumanIdentityFace::GetPartIcon(const FName & InPropertyName=NAME_None) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480587)

<a id="sym-480916"></a>

## UMetaHumanIdentityFace::GetPartTooltip

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 119 · prototype

```
UE_API FText UMetaHumanIdentityFace::GetPartTooltip(const FName & InPropertyName=NAME_None) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480588)

<a id="sym-480917"></a>

## UMetaHumanIdentityFace::DiagnosticsIndicatesProcessingIssue

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 120 · prototype

```
UE_API bool UMetaHumanIdentityFace::DiagnosticsIndicatesProcessingIssue(FText & OutDiagnosticsWarningMessage) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480589)

<a id="sym-480918"></a>

## UMetaHumanIdentityFace::PostLoad

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 123 · prototype

```
UE_API void UMetaHumanIdentityFace::PostLoad()
```

[Разбор связанной реализации](symbols-0481.md#sym-480590)

Комментарий исходника

```
~UObject Interface
```

<a id="sym-480919"></a>

## UMetaHumanIdentityFace::Serialize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 124 · prototype

```
UE_API void UMetaHumanIdentityFace::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0481.md#sym-480594)

<a id="sym-480920"></a>

## UMetaHumanIdentityFace::PostEditChangeProperty

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 127 · prototype

```
UE_API void UMetaHumanIdentityFace::PostEditChangeProperty(struct FPropertyChangedEvent & InPropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0481.md#sym-480592)

<a id="sym-480921"></a>

## UMetaHumanIdentityFace::CanConform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 131 · prototype

```
UE_API bool UMetaHumanIdentityFace::CanConform() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480595)

Комментарий исходника

```
Return true if the face has all the required information to run the MetaHuman Identity solve (conforming)
```

<a id="sym-480922"></a>

## UMetaHumanIdentityFace::CanSubmitToAutorigging

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 134 · prototype

```
UE_API bool UMetaHumanIdentityFace::CanSubmitToAutorigging() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480597)

Комментарий исходника

```
Return true if the face can be submitted to the AutoRigging service, which means is already conformed and the Neutral Pose has a valid Capture Data
```

<a id="sym-480923"></a>

## UMetaHumanIdentityFace::Conform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 138 · prototype

```
UE_API EIdentityErrorCode UMetaHumanIdentityFace::Conform(EConformType InConformType=EConformType::Solve)
```

[Разбор связанной реализации](symbols-0481.md#sym-480601)

Комментарий исходника

```
MetaHuman Identity solve
```

<a id="sym-480924"></a>

## UMetaHumanIdentityFace::IsConformalRigValid

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 142 · prototype

```
UE_API bool UMetaHumanIdentityFace::IsConformalRigValid() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480598)

Комментарий исходника

```
Returns true if the conformal rig component is valid and points to a valid skeletal mesh
```

<a id="sym-480925"></a>

## UMetaHumanIdentityFace::ExportTemplateMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 145 · prototype

```
UE_API void UMetaHumanIdentityFace::ExportTemplateMesh(const FString & InPath,const FString & InAssetName)
```

[Разбор связанной реализации](symbols-0481.md#sym-480599)

<a id="sym-480926"></a>

## UMetaHumanIdentityFace::ResetRigComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 150 · prototype

```
UE_API void UMetaHumanIdentityFace::ResetRigComponent(bool bInCreateNewRigComponent=true)
```

[Разбор связанной реализации](symbols-0481.md#sym-480602)

Комментарий исходника

```
Resets face part to its initial state and optionally creates new rig component.
```

<a id="sym-480927"></a>

## UMetaHumanIdentityFace::ResetTemplateMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 153 · prototype

```
UE_API void UMetaHumanIdentityFace::ResetTemplateMesh()
```

[Разбор связанной реализации](symbols-0481.md#sym-480603)

Комментарий исходника

```
Reset the template mesh
```

<a id="sym-480928"></a>

## UMetaHumanIdentityFace::CopyMeshVerticesFromExistingMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 156 · prototype

```
UE_API void UMetaHumanIdentityFace::CopyMeshVerticesFromExistingMesh(class UCaptureData * CaptureData)
```

[Разбор связанной реализации](symbols-0481.md#sym-480666)

Комментарий исходника

```
TODO: Come up with good explanation
```

<a id="sym-480929"></a>

## UMetaHumanIdentityFace::TargetTemplateCompatibilityAsString

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 159 · prototype

```
UE_API FString UMetaHumanIdentityFace::TargetTemplateCompatibilityAsString(ETargetTemplateCompatibility InCompatibility)
```

[Разбор связанной реализации](symbols-0481.md#sym-480667)

Комментарий исходника

```
Converts ETargetTemplateCompatibility to a string
```

<a id="sym-480930"></a>

## UMetaHumanIdentityFace::CheckTargetTemplateMesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 162 · prototype

```
UE_API ETargetTemplateCompatibility UMetaHumanIdentityFace::CheckTargetTemplateMesh(const UObject * InAsset)
```

[Разбор связанной реализации](symbols-0481.md#sym-480668)

Комментарий исходника

```
Helper function to evaluate the compatibility of a given mesh to be used as template
```

<a id="sym-480931"></a>

## UMetaHumanIdentityFace::GetPluginArchetypeDNAReader

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 165 · prototype

```
UE_API TSharedPtr<class IDNAReader> UMetaHumanIdentityFace::GetPluginArchetypeDNAReader()
```

[Разбор связанной реализации](symbols-0481.md#sym-480670)

Комментарий исходника

```
Returns the DNA Reader for the plugin archetype DNA
```

<a id="sym-480932"></a>

## UMetaHumanIdentityFace::ApplyDNAToRig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 171 · prototype

```
UE_API EIdentityErrorCode UMetaHumanIdentityFace::ApplyDNAToRig(TSharedPtr<class IDNAReader> InDNAReader,bool bInUpdateBlendShapes=true,bool bInUpdateSkinWeights=true)
```

[Разбор связанной реализации](symbols-0481.md#sym-480654)

Комментарий исходника

```
Apply a DNA to the Rig
Depending on the level of detail and usage (e.g.only LOD0 has blend shapes), these options can be turned off to save time/memory
```

<a id="sym-480933"></a>

## UMetaHumanIdentityFace::GetPredictiveSolversTaskConfig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 177 · prototype

```
UE_API bool UMetaHumanIdentityFace::GetPredictiveSolversTaskConfig(FPredictiveSolversTaskConfig & OutConfig) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480655)

Комментарий исходника

```
Populates predictive solver task config.
Returns true if it was populated successfully, false otherwise.
```

<a id="sym-480934"></a>

## UMetaHumanIdentityFace::RunPredictiveSolverTraining

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 184 · prototype

```
UE_API bool UMetaHumanIdentityFace::RunPredictiveSolverTraining()
```

[Разбор связанной реализации](symbols-0481.md#sym-480656)

Комментарий исходника

```
Runs predictive solvers training externally (through python script or UE editor).
Returns true if the process was successful, false otherwise.
```

<a id="sym-480935"></a>

## UMetaHumanIdentityFace::RunAsyncPredictiveSolverTraining

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 190 · prototype

```
UE_API bool UMetaHumanIdentityFace::RunAsyncPredictiveSolverTraining(FOnPredictiveSolversProgress InOnProgressCallback,FOnPredictiveSolversCompleted InOnCompletedCallback)
```

[Разбор связанной реализации](symbols-0481.md#sym-480657)

Комментарий исходника

```
Runs predictive solvers training asynchronously.
Returns true if task was successfully scheduled, false otherwise.
```

<a id="sym-480936"></a>

## UMetaHumanIdentityFace::IsAsyncPredictiveSolverTrainingActive

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 195 · prototype

```
UE_API bool UMetaHumanIdentityFace::IsAsyncPredictiveSolverTrainingActive() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480659)

Комментарий исходника

```
Returns true if predictive solver training is in progress, false otherwise.
```

<a id="sym-480937"></a>

## UMetaHumanIdentityFace::IsAsyncPredictiveSolverTrainingCancelling

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 200 · prototype

```
UE_API bool UMetaHumanIdentityFace::IsAsyncPredictiveSolverTrainingCancelling() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480660)

Комментарий исходника

```
Returns true if predictive solver training is in cancelling phase, false otherwise.
```

<a id="sym-480938"></a>

## UMetaHumanIdentityFace::CancelAsyncPredictiveSolverTraining

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 205 · prototype

```
UE_API void UMetaHumanIdentityFace::CancelAsyncPredictiveSolverTraining()
```

[Разбор связанной реализации](symbols-0481.md#sym-480661)

Комментарий исходника

```
Cancels active solver training, if any.
```

<a id="sym-480939"></a>

## UMetaHumanIdentityFace::PollAsyncPredictiveSolverTrainingProgress

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 211 · prototype

```
UE_API bool UMetaHumanIdentityFace::PollAsyncPredictiveSolverTrainingProgress(float & OutProgress)
```

[Разбор связанной реализации](symbols-0481.md#sym-480662)

Комментарий исходника

```
Poll active solver training progress. Output progress range is [0..1].
Returns true if successful (task is active), false otherwise.
```

<a id="sym-480940"></a>

## UMetaHumanIdentityFace::ApplyCombinedDNAToRig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 216 · prototype

```
UE_API EIdentityErrorCode UMetaHumanIdentityFace::ApplyCombinedDNAToRig(TSharedPtr<class IDNAReader> InDNAReader)
```

[Разбор связанной реализации](symbols-0481.md#sym-480604)

Комментарий исходника

```
Apply a combined DNA. If debugging is turned on, the DNA is saved;
```

<a id="sym-480941"></a>

## UMetaHumanIdentityFace::CheckDNACompatible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 219 · prototype

```
UE_API bool UMetaHumanIdentityFace::CheckDNACompatible(class IDNAReader * InDNAReader) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480605)

Комментарий исходника

```
Returns true if provided DNA is compatible with the Face archetype, false otherwise
```

<a id="sym-480942"></a>

## UMetaHumanIdentityFace::CheckDNACompatible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 222 · prototype

```
UE_API bool UMetaHumanIdentityFace::CheckDNACompatible(class IDNAReader * InDNAReader,FString & OutCompatibilityMsg) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480606)

Комментарий исходника

```
Returns true if provided DNA is compatible with the Face archetype, false otherwise. It also outputs message listing differences between DNAs
```

<a id="sym-480943"></a>

## UMetaHumanIdentityFace::CheckRigCompatible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 225 · prototype

```
UE_API bool UMetaHumanIdentityFace::CheckRigCompatible() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480607)

Комментарий исходника

```
Returns true if the face rig component is compatible with the Face archetype, false otherwise
```

<a id="sym-480944"></a>

## UMetaHumanIdentityFace::CheckRigCompatible

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 228 · prototype

```
UE_API bool UMetaHumanIdentityFace::CheckRigCompatible(FString & OutCompatibilityMsg) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480608)

Комментарий исходника

```
Returns true if the face rig component is compatible with the Face archetype, false otherwise. It also outputs message listing differences between DNAs
```

<a id="sym-480945"></a>

## UMetaHumanIdentityFace::FindPoseByType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 234 · prototype

```
UE_API UMetaHumanIdentityPose * UMetaHumanIdentityFace::FindPoseByType(EIdentityPoseType InPoseType) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480675)

Комментарий исходника

```
Finds a Pose of given type. Returns nullptr if one is not found.
```

<a id="sym-480946"></a>

## UMetaHumanIdentityFace::AddPoseOfType

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 238 · prototype

```
UE_API void UMetaHumanIdentityFace::AddPoseOfType(EIdentityPoseType InPoseType,UMetaHumanIdentityPose * InPose)
```

[Разбор связанной реализации](symbols-0481.md#sym-480677)

Комментарий исходника

```
Adds the given pose to this face. Does nothing if a pose of the same type already exists
```

<a id="sym-480947"></a>

## UMetaHumanIdentityFace::RemovePose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 241 · prototype

```
UE_API bool UMetaHumanIdentityFace::RemovePose(UMetaHumanIdentityPose * InPose)
```

[Разбор связанной реализации](symbols-0481.md#sym-480678)

<a id="sym-480948"></a>

## UMetaHumanIdentityFace::GetPoses

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 244 · prototype

```
UE_API const TArray<UMetaHumanIdentityPose * > & UMetaHumanIdentityFace::GetPoses() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480679)

<a id="sym-480949"></a>

## UMetaHumanIdentityFace::HasDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 247 · prototype

```
UE_API bool UMetaHumanIdentityFace::HasDNABuffer() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480630)

<a id="sym-480950"></a>

## UMetaHumanIdentityFace::HasPredictiveSolvers

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 250 · prototype

```
UE_API bool UMetaHumanIdentityFace::HasPredictiveSolvers() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480642)

<a id="sym-480951"></a>

## UMetaHumanIdentityFace::ShowHeadMeshForPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 253 · prototype

```
UE_API void UMetaHumanIdentityFace::ShowHeadMeshForPose(EIdentityPoseType InPoseType)
```

[Разбор связанной реализации](symbols-0481.md#sym-480680)

Комментарий исходника

```
Set the head mesh for the given pose type to be the active head mesh in the template mesh component
```

<a id="sym-480952"></a>

## UMetaHumanIdentityFace::GetFrontalViewFrameTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 256 · prototype

```
UE_API FTransform UMetaHumanIdentityFace::GetFrontalViewFrameTransform() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480681)

Комментарий исходника

```
Returns the head alignment transform for frontal promoted frame of the Neutral Pose or the MetaHuman Identity transform if there is no frontal frame
```

<a id="sym-480953"></a>

## UMetaHumanIdentityFace::SetTemplateMeshTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 259 · prototype

```
UE_API void UMetaHumanIdentityFace::SetTemplateMeshTransform(const FTransform & InTransform,bool bInUpdateRigTransform=false)
```

[Разбор связанной реализации](symbols-0481.md#sym-480682)

Комментарий исходника

```
Sets the transform for the conformal mesh and notifies subscribers
```

<a id="sym-480954"></a>

## UMetaHumanIdentityFace::ResetTemplateMeshTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 262 · prototype

```
UE_API void UMetaHumanIdentityFace::ResetTemplateMeshTransform()
```

[Разбор связанной реализации](symbols-0481.md#sym-480683)

Комментарий исходника

```
Reset the transform the template mesh to its default value
```

<a id="sym-480955"></a>

## UMetaHumanIdentityFace::GetConformalVerticesForAutoRigging

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 266 · prototype

```
UE_API void UMetaHumanIdentityFace::GetConformalVerticesForAutoRigging(TArray<FVector> & OutConformedFaceVertices,TArray<FVector> & OutConformedLeftEyeVertices,TArray<FVector> & OutConformedRightEyeVertices) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480684)

Комментарий исходника

```
Return the vertices of the conformed mesh transformed to the space required by the autorigging backend, for face mesh, left eye mesh and right eye mesh 
if eyes have been fitted. Note that teeth are not available at this stage as we have the neutral pose only and the teeth have not been fitted yet.
```

<a id="sym-480956"></a>

## UMetaHumanIdentityFace::GetConformalVerticesWorldPos

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 271 · prototype

```
UE_API TMap<EIdentityPartMeshes,TArray<FVector>> UMetaHumanIdentityFace::GetConformalVerticesWorldPos(EIdentityPoseType InPoseType) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480685)

Комментарий исходника

```
Return world position of conformal face mesh vertices
```

<a id="sym-480957"></a>

## UMetaHumanIdentityFace::GetConformalVerticesForTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 274 · prototype

```
UE_API TMap<EIdentityPartMeshes,TArray<FVector>> UMetaHumanIdentityFace::GetConformalVerticesForTransform(const FTransform & InMeshTransform,EIdentityPoseType InPoseType) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480686)

Комментарий исходника

```
Return conformal face mesh vertices for a given transform
```

<a id="sym-480958"></a>

## UMetaHumanIdentityFace::CanFitTeeth

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 277 · prototype

```
UE_API bool UMetaHumanIdentityFace::CanFitTeeth() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480609)

Комментарий исходника

```
Returns whether or not teeth can be conformed
```

<a id="sym-480959"></a>

## UMetaHumanIdentityFace::HasValidPromotedFramesForPose

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 279 · prototype

```
UE_API bool UMetaHumanIdentityFace::HasValidPromotedFramesForPose(EIdentityPoseType InPoseType) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480610)

<a id="sym-480960"></a>

## UMetaHumanIdentityFace::FitTeeth

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 282 · prototype

```
UE_API EIdentityErrorCode UMetaHumanIdentityFace::FitTeeth()
```

[Разбор связанной реализации](symbols-0481.md#sym-480611)

Комментарий исходника

```
Fit the teeth to RawCombinedDNABuffer to generate final DNABuffer
```

<a id="sym-480961"></a>

## UMetaHumanIdentityFace::Finalize

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 285 · prototype

```
UE_API EIdentityErrorCode UMetaHumanIdentityFace::Finalize()
```

[Разбор связанной реализации](symbols-0481.md#sym-480612)

Комментарий исходника

```
Finalize changes after DNA has been altered (updates skelmesh and create PCA model using DNABuffer)
```

<a id="sym-480962"></a>

## UMetaHumanIdentityFace::ExportDNADataToFiles

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 288 · prototype

```
UE_API bool UMetaHumanIdentityFace::ExportDNADataToFiles(const FString & InDnaPathWithName,const FString & InBrowsPathWithName)
```

[Разбор связанной реализации](symbols-0481.md#sym-480613)

Комментарий исходника

```
Exports DNA Buffer and Brows data to specified files
```

<a id="sym-480963"></a>

## UMetaHumanIdentityFace::SetRawDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 292 · prototype

```
UE_API void UMetaHumanIdentityFace::SetRawDNABuffer(TConstArrayView<uint8> InRawDNABuffer)
```

[Разбор связанной реализации](symbols-0481.md#sym-480616)

<a id="sym-480964"></a>

## UMetaHumanIdentityFace::GetRawDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 293 · prototype

```
UE_API TArray<uint8> UMetaHumanIdentityFace::GetRawDNABuffer() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480617)

<a id="sym-480965"></a>

## UMetaHumanIdentityFace::HasRawDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 294 · prototype

```
UE_API bool UMetaHumanIdentityFace::HasRawDNABuffer() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480618)

<a id="sym-480966"></a>

## UMetaHumanIdentityFace::ClearRawDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 295 · prototype

```
UE_API void UMetaHumanIdentityFace::ClearRawDNABuffer()
```

[Разбор связанной реализации](symbols-0481.md#sym-480619)

<a id="sym-480967"></a>

## UMetaHumanIdentityFace::SetRawDeltaDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 297 · prototype

```
UE_API void UMetaHumanIdentityFace::SetRawDeltaDNABuffer(TConstArrayView<uint8> InRawDeltaDNABuffer)
```

[Разбор связанной реализации](symbols-0481.md#sym-480620)

<a id="sym-480968"></a>

## UMetaHumanIdentityFace::GetRawDeltaDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 298 · prototype

```
UE_API TArray<uint8> UMetaHumanIdentityFace::GetRawDeltaDNABuffer() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480621)

<a id="sym-480969"></a>

## UMetaHumanIdentityFace::HasRawDeltaDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 299 · prototype

```
UE_API bool UMetaHumanIdentityFace::HasRawDeltaDNABuffer() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480622)

<a id="sym-480970"></a>

## UMetaHumanIdentityFace::ClearRawDeltaDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 300 · prototype

```
UE_API void UMetaHumanIdentityFace::ClearRawDeltaDNABuffer()
```

[Разбор связанной реализации](symbols-0481.md#sym-480623)

<a id="sym-480971"></a>

## UMetaHumanIdentityFace::SetCombinedDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 302 · prototype

```
UE_API void UMetaHumanIdentityFace::SetCombinedDNABuffer(TConstArrayView<uint8> InRawCombinedDNABuffer)
```

[Разбор связанной реализации](symbols-0481.md#sym-480624)

<a id="sym-480972"></a>

## UMetaHumanIdentityFace::GetCombinedDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 303 · prototype

```
UE_API TArray<uint8> UMetaHumanIdentityFace::GetCombinedDNABuffer() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480625)

<a id="sym-480973"></a>

## UMetaHumanIdentityFace::HasCombinedDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 304 · prototype

```
UE_API bool UMetaHumanIdentityFace::HasCombinedDNABuffer() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480626)

<a id="sym-480974"></a>

## UMetaHumanIdentityFace::ClearCombinedDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 305 · prototype

```
UE_API void UMetaHumanIdentityFace::ClearCombinedDNABuffer()
```

[Разбор связанной реализации](symbols-0481.md#sym-480627)

<a id="sym-480975"></a>

## UMetaHumanIdentityFace::SetDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 307 · prototype

```
UE_API void UMetaHumanIdentityFace::SetDNABuffer(TConstArrayView<uint8> InDNABuffer)
```

[Разбор связанной реализации](symbols-0481.md#sym-480628)

<a id="sym-480976"></a>

## UMetaHumanIdentityFace::GetDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 308 · prototype

```
UE_API TArray<uint8> UMetaHumanIdentityFace::GetDNABuffer() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480629)

<a id="sym-480977"></a>

## UMetaHumanIdentityFace::ClearDNABuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 309 · prototype

```
UE_API void UMetaHumanIdentityFace::ClearDNABuffer()
```

[Разбор связанной реализации](symbols-0481.md#sym-480631)

<a id="sym-480978"></a>

## UMetaHumanIdentityFace::SetPCARig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 311 · prototype

```
UE_API void UMetaHumanIdentityFace::SetPCARig(TConstArrayView<uint8> InPCARig)
```

[Разбор связанной реализации](symbols-0481.md#sym-480632)

<a id="sym-480979"></a>

## UMetaHumanIdentityFace::GetPCARig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 312 · prototype

```
UE_API TArray<uint8> UMetaHumanIdentityFace::GetPCARig() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480633)

<a id="sym-480980"></a>

## UMetaHumanIdentityFace::HasPCARig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 313 · prototype

```
UE_API bool UMetaHumanIdentityFace::HasPCARig() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480634)

<a id="sym-480981"></a>

## UMetaHumanIdentityFace::ClearPCARig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 314 · prototype

```
UE_API void UMetaHumanIdentityFace::ClearPCARig()
```

[Разбор связанной реализации](symbols-0481.md#sym-480635)

<a id="sym-480982"></a>

## UMetaHumanIdentityFace::SetBrowsBuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 316 · prototype

```
UE_API void UMetaHumanIdentityFace::SetBrowsBuffer(TConstArrayView<uint8> InBrowsBuffer)
```

[Разбор связанной реализации](symbols-0481.md#sym-480636)

<a id="sym-480983"></a>

## UMetaHumanIdentityFace::GetBrowsBuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 317 · prototype

```
UE_API TArray<uint8> UMetaHumanIdentityFace::GetBrowsBuffer() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480637)

<a id="sym-480984"></a>

## UMetaHumanIdentityFace::HasBrowsBuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 318 · prototype

```
UE_API bool UMetaHumanIdentityFace::HasBrowsBuffer() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480638)

<a id="sym-480985"></a>

## UMetaHumanIdentityFace::ClearBrowsBuffer

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 319 · prototype

```
UE_API void UMetaHumanIdentityFace::ClearBrowsBuffer()
```

[Разбор связанной реализации](symbols-0481.md#sym-480639)

<a id="sym-480986"></a>

## UMetaHumanIdentityFace::SetPredictiveSolvers

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 321 · prototype

```
UE_API void UMetaHumanIdentityFace::SetPredictiveSolvers(TConstArrayView<uint8> InPredictiveSolvers)
```

[Разбор связанной реализации](symbols-0481.md#sym-480640)

<a id="sym-480987"></a>

## UMetaHumanIdentityFace::GetPredictiveSolvers

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 322 · prototype

```
UE_API TArray<uint8> UMetaHumanIdentityFace::GetPredictiveSolvers() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480641)

<a id="sym-480988"></a>

## UMetaHumanIdentityFace::ClearPredictiveSolvers

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 323 · prototype

```
UE_API void UMetaHumanIdentityFace::ClearPredictiveSolvers()
```

[Разбор связанной реализации](symbols-0481.md#sym-480643)

<a id="sym-480989"></a>

## UMetaHumanIdentityFace::SetPredictiveWithoutTeethSolver

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 325 · prototype

```
UE_API void UMetaHumanIdentityFace::SetPredictiveWithoutTeethSolver(TConstArrayView<uint8> InPredictiveWithoutTeethSolver)
```

[Разбор связанной реализации](symbols-0481.md#sym-480644)

<a id="sym-480990"></a>

## UMetaHumanIdentityFace::GetPredictiveWithoutTeethSolver

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 326 · prototype

```
UE_API TArray<uint8> UMetaHumanIdentityFace::GetPredictiveWithoutTeethSolver() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480645)

<a id="sym-480991"></a>

## UMetaHumanIdentityFace::HasPredictiveWithoutTeethSolver

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 327 · prototype

```
UE_API bool UMetaHumanIdentityFace::HasPredictiveWithoutTeethSolver() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480646)

<a id="sym-480992"></a>

## UMetaHumanIdentityFace::ClearPredictiveWithoutTeethSolver

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 328 · prototype

```
UE_API void UMetaHumanIdentityFace::ClearPredictiveWithoutTeethSolver()
```

[Разбор связанной реализации](symbols-0481.md#sym-480647)

<a id="sym-480993"></a>

## UMetaHumanIdentityFace::GetCalibrationsForPoseAndFrame

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 331 · prototype

```
UE_API TArray<FCameraCalibration> UMetaHumanIdentityFace::GetCalibrationsForPoseAndFrame(UMetaHumanIdentityPose * InPose,class UMetaHumanIdentityPromotedFrame * InPromotedFrame) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480687)

Комментарий исходника

```
Get the camera calibrations associated with the provided pose and frame index, and also return the full camera name for that pose and frame
```

<a id="sym-480994"></a>

## UMetaHumanIdentityFace::GetFullCameraName

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 334 · prototype

```
UE_API FString UMetaHumanIdentityFace::GetFullCameraName(UMetaHumanIdentityPose * InPose,class UMetaHumanIdentityPromotedFrame * InPromotedFrame,const FString & InBaseCameraName) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480689)

Комментарий исходника

```
Get the full camera name associated with the provided pose and frame index, given a base camera name which may be empty for M2MH, or a RGB or depth camera name for F2MH
```

<a id="sym-480995"></a>

## UMetaHumanIdentityFace::ApplyDNAToRigComponent

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 457 · prototype

```
UE_API void UMetaHumanIdentityFace::ApplyDNAToRigComponent(TSharedPtr<class IDNAReader> InDNAReader,bool bInUpdateBlendShapes=false,bool bInUpdateSkinWeights=true)
```

[Разбор связанной реализации](symbols-0481.md#sym-480652)

Комментарий исходника

```
A private function uses to apply the supplied DNA to the rig component.
Depending on the level of detail and usage (e.g.only LOD0 has blend shapes), these options can be turned off to save time/memory
```

<a id="sym-480996"></a>

## UMetaHumanIdentityFace::LoadDefaultFaceFittingSolvers

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 460 · prototype

```
UE_API void UMetaHumanIdentityFace::LoadDefaultFaceFittingSolvers()
```

[Разбор связанной реализации](symbols-0481.md#sym-480663)

Комментарий исходника

```
Loads default solvers for face fitting
```

<a id="sym-480997"></a>

## UMetaHumanIdentityFace::SetSkeletalMeshMaterials

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 463 · prototype

```
UE_API void UMetaHumanIdentityFace::SetSkeletalMeshMaterials(const TNotNull<class USkeletalMesh * > InSkelMesh) const
```

[Разбор связанной реализации](symbols-0481.md#sym-480671)

Комментарий исходника

```
Loads topology materials for skeletal mesh
```

<a id="sym-480998"></a>

## UMetaHumanIdentityFace::CreateFaceArchetypeSkelmesh

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 466 · prototype

```
UE_API class USkeletalMesh * UMetaHumanIdentityFace::CreateFaceArchetypeSkelmesh(const FString & InNewRigAssetName,const FString & InNewRigPath)
```

[Разбор связанной реализации](symbols-0481.md#sym-480672)

Комментарий исходника

```
Calls the interchange system to create skelmesh/skeleton assets from the archetype dna file in the plugin content
```

<a id="sym-480999"></a>

## UMetaHumanIdentityFace::InitializeRig

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 489 · prototype

```
UE_API EIdentityErrorCode UMetaHumanIdentityFace::InitializeRig()
```

[Разбор связанной реализации](symbols-0481.md#sym-480673)

Комментарий исходника

```
Initializes the Rig by copying the Face Archetype provided by the plugin
```

<a id="sym-481000"></a>

## UMetaHumanIdentityFace::GetTemplateMeshInitialTransform

Plugins/MetaHuman/MetaHumanAnimator/Source/MetaHumanIdentity/Public/MetaHumanIdentityParts.h, строка 497 · prototype

```
UE_API FTransform UMetaHumanIdentityFace::GetTemplateMeshInitialTransform() const
```

[Разбор связанной реализации](symbols-0481.md#sym-480665)

Комментарий исходника

```
Returns initial template mesh transform
```

