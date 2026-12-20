# Записи 1013001–1014000

[По модулям](README.md) · [Предыдущий том](symbols-1013.md) · [Следующий том](symbols-1015.md)

<a id="sym-1013001"></a>

## FAssetActionUtilityPrototype::GetSupportedClasses

Source/Editor/Blutility/Private/EditorUtilityAssetPrototype.cpp, строка 77 · function

```
TArray<TSoftClassPtr<UObject>> FAssetActionUtilityPrototype::GetSupportedClasses() const
```

AST · строки 77–100

```
79 Объявляет — TArray<TSoftClassPtr<UObject>> SupportedClasses;
81 Объявляет — FString SupportedClassPaths;
82 Если (UtilityBlueprintAsset.GetTagValue(AssetActionUtilityTags::SupportedClasses, SupportedClassPaths))
84   Объявляет — TArray<FString> ClassPaths;
85   Вызывает SupportedClassPaths.ParseIntoArray(ClassPaths, TEXT(","))
86   Вызывает Algo::Transform(ClassPaths, SupportedClasses, [](const FString& ClassPath) { return TSoftClassPtr<UObject>(FSoftClassPath(ClassPath)); })
89 Если (SupportedClasses.Num() == 0)
93   Если (!AssetActionUtilityConsoleVariables::bHideAmbiguousScriptedAssetActions)
95     Вызывает SupportedClasses.Add(TSoftClassPtr<UObject>(UObject::StaticClass()))
99 Возвращает SupportedClasses
```

<a id="sym-1013002"></a>

## FAssetActionUtilityPrototype::GetSupportedClasses::__anon7d71e7f80102

Source/Editor/Blutility/Private/EditorUtilityAssetPrototype.cpp, строка 86 · function

```
FAssetActionUtilityPrototype::GetSupportedClasses::__anon7d71e7f80102(const FString& ClassPath)
```

Лямбда AST · строки 86–86

```
86 Захват лямбды — []
86 Возвращает TSoftClassPtr<UObject>(FSoftClassPath(ClassPath))
```

<a id="sym-1013003"></a>

## FAssetActionUtilityPrototype::GetCallableFunctions

Source/Editor/Blutility/Private/EditorUtilityAssetPrototype.cpp, строка 102 · function

```
TArray<FBlutilityFunctionData> FAssetActionUtilityPrototype::GetCallableFunctions() const
```

AST · строки 102–113

```
104 Объявляет — TArray<FBlutilityFunctionData> FunctionDatas;
106 Объявляет — FString FunctionDataJson;
107 Если (UtilityBlueprintAsset.GetTagValue(AssetActionUtilityTags::CallableFunctions, FunctionDataJson))
109   Вызывает FJsonObjectConverter::JsonArrayStringToUStruct(FunctionDataJson, &FunctionDatas, 0, 0)
112 Возвращает FunctionDatas
```

<a id="sym-1013004"></a>

## FAssetActionUtilityPrototype::GetAssetActionSupportConditions

Source/Editor/Blutility/Private/EditorUtilityAssetPrototype.cpp, строка 115 · function

```
TArray<FAssetActionSupportCondition> FAssetActionUtilityPrototype::GetAssetActionSupportConditions() const
```

AST · строки 115–126

```
117 Объявляет — TArray<FAssetActionSupportCondition> Results;
119 Объявляет — FString Json;
120 Если (UtilityBlueprintAsset.GetTagValue(AssetActionUtilityTags::SupportedConditions, Json))
122   Вызывает FJsonObjectConverter::JsonArrayStringToUStruct(Json, &Results, 0, 0)
125 Возвращает Results
```

<a id="sym-1013005"></a>

## FAssetActionUtilityPrototype::AddTagsFor_Version

Source/Editor/Blutility/Private/EditorUtilityAssetPrototype.cpp, строка 128 · function

```
void FAssetActionUtilityPrototype::AddTagsFor_Version(FAssetRegistryTagsContext Context)
```

AST · строки 128–132

```
131 Вызывает Context.AddTag(UObject::FAssetRegistryTag(AssetActionUtilityTags::BlutilityTagVersion, LexToString(AssetActionUtilityTags::TagVersion), UObject::FAssetRegistryTag::TT_Hidden))
```

<a id="sym-1013006"></a>

## FAssetActionUtilityPrototype::AddTagsFor_SupportedClasses

Source/Editor/Blutility/Private/EditorUtilityAssetPrototype.cpp, строка 134 · function

```
void FAssetActionUtilityPrototype::AddTagsFor_SupportedClasses(const TArray<TSoftClassPtr<UObject>> & SupportedClasses,FAssetRegistryTagsContext Context)
```

AST · строки 134–138

```
136 Объявляет — const FString SupportedClassesString = FString::JoinBy(SupportedClasses, TEXT(","), [](const TSoftClassPtr<UObject>& SupportedClass) { return SupportedClass.ToString(); });
137 Вызывает Context.AddTag(UObject::FAssetRegistryTag(AssetActionUtilityTags::SupportedClasses, SupportedClassesString, UObject::FAssetRegistryTag::TT_Hidden))
```

<a id="sym-1013007"></a>

## FAssetActionUtilityPrototype::AddTagsFor_SupportedClasses::__anon7d71e7f80202

Source/Editor/Blutility/Private/EditorUtilityAssetPrototype.cpp, строка 136 · function

```
FAssetActionUtilityPrototype::AddTagsFor_SupportedClasses::__anon7d71e7f80202(const TSoftClassPtr<UObject>& SupportedClass)
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — []
136 Возвращает SupportedClass.ToString()
```

<a id="sym-1013008"></a>

## FAssetActionUtilityPrototype::AddTagsFor_SupportedConditions

Source/Editor/Blutility/Private/EditorUtilityAssetPrototype.cpp, строка 140 · function

```
void FAssetActionUtilityPrototype::AddTagsFor_SupportedConditions(const TArray<FAssetActionSupportCondition> & SupportedConditions,FAssetRegistryTagsContext Context)
```

AST · строки 140–163

```
142 Объявляет — TArray<TSharedPtr<FJsonValue>> SupportedConditionJsonValues;
143 Перебор — for (const FAssetActionSupportCondition& Condition : SupportedConditions)
145   Объявляет — TSharedPtr<FJsonObject> ConditionJO = FJsonObjectConverter::UStructToJsonObject(Condition);
146   Если (ConditionJO.IsValid())
148     Вызывает SupportedConditionJsonValues.Add(MakeShared<FJsonValueObject>(ConditionJO))
152 Если (SupportedConditionJsonValues.Num() > 0)
154   Объявляет — FString SupportedConditionsJson;
156   Объявляет — TSharedRef<FJsonValueArray> JsonArray = MakeShared<FJsonValueArray>(SupportedConditionJsonValues);
157   Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&SupportedConditionsJson);
158   Вызывает FJsonSerializer::Serialize(JsonArray, FString(), JsonWriter)
161   Вызывает Context.AddTag(UObject::FAssetRegistryTag(AssetActionUtilityTags::SupportedConditions, SupportedConditionsJson, UObject::FAssetRegistryTag::TT_Hidden))
```

<a id="sym-1013009"></a>

## FAssetActionUtilityPrototype::AddTagsFor_IsActionForBlueprints

Source/Editor/Blutility/Private/EditorUtilityAssetPrototype.cpp, строка 165 · function

```
void FAssetActionUtilityPrototype::AddTagsFor_IsActionForBlueprints(bool IsActionForBlueprints,FAssetRegistryTagsContext Context)
```

AST · строки 165–169

```
167 Объявляет — const bool ActionForBlueprint = IsActionForBlueprints;
168 Вызывает Context.AddTag(UObject::FAssetRegistryTag(AssetActionUtilityTags::IsActionForBlueprint, ActionForBlueprint ? TEXT("True") : TEXT("False"), UObject::FAssetRegistryTag::TT_Hidden))
```

<a id="sym-1013010"></a>

## FAssetActionUtilityPrototype::AddTagsFor_CallableFunctions

Source/Editor/Blutility/Private/EditorUtilityAssetPrototype.cpp, строка 171 · function

```
void FAssetActionUtilityPrototype::AddTagsFor_CallableFunctions(const UObject * FunctionsSource,FAssetRegistryTagsContext Context)
```

AST · строки 171–218

```
173 Вызывает check(FunctionsSource)
175 Объявляет — const static FName NAME_CallInEditor(TEXT("CallInEditor"));
176 Объявляет — const static FName NAME_Category(TEXT("Category"));
178 Объявляет — TArray<FBlutilityFunctionData> FunctionDatas;
179 Цикл — for (TFieldIterator<UFunction> FunctionIt(FunctionsSource->GetClass(), EFieldIterationFlags::IncludeSuper); FunctionIt; ++FunctionIt)
181   Если (UFunction* Func = *FunctionIt)
183     Если (Func->HasMetaData(NAME_CallInEditor) && Func->GetReturnProperty() == nullptr)
185       Объявляет — FBlutilityFunctionData Function;
186       Записывает в Function.Class значение Func->GetOuterUClass()
187       Записывает в Function.Name значение Func->GetFName()
188       Записывает в Function.NameText значение Func->GetDisplayNameText()
189       Записывает в Function.Category значение Func->GetMetaData(NAME_Category)
190       Записывает в Function.TooltipText значение Func->GetToolTipText()
192       Вызывает FunctionDatas.Add(MoveTemp(Function))
197 Объявляет — TArray<TSharedPtr<FJsonValue>> FunctionDataJsonValues;
198 Перебор — for (const FBlutilityFunctionData& FunctionData : FunctionDatas)
200   Объявляет — TSharedPtr<FJsonObject> FunctionDataJO = FJsonObjectConverter::UStructToJsonObject(FunctionData);
201   Если (FunctionDataJO.IsValid())
203     Вызывает FunctionDataJsonValues.Add(MakeShared<FJsonValueObject>(FunctionDataJO))
207 Если (FunctionDataJsonValues.Num() > 0)
209   Объявляет — FString FunctionDataJson;
211   Объявляет — TSharedRef<FJsonValueArray> JsonArray = MakeShared<FJsonValueArray>(FunctionDataJsonValues);
212   Объявляет — TSharedRef<TJsonWriter<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>> JsonWriter = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&FunctionDataJson);
213   Вызывает FJsonSerializer::Serialize(JsonArray, FString(), JsonWriter)
216   Вызывает Context.AddTag(UObject::FAssetRegistryTag(AssetActionUtilityTags::CallableFunctions, FunctionDataJson, UObject::FAssetRegistryTag::TT_Hidden))
```

<a id="sym-1013011"></a>

## UEditorUtilityBlueprint::UEditorUtilityBlueprint

Source/Editor/Blutility/Private/EditorUtilityBlueprint.cpp, строка 10 · function

```
UEditorUtilityBlueprint::UEditorUtilityBlueprint(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-1013012"></a>

## UEditorUtilityBlueprint::SupportedByDefaultBlueprintFactory

Source/Editor/Blutility/Private/EditorUtilityBlueprint.cpp, строка 15 · function

```
bool UEditorUtilityBlueprint::SupportedByDefaultBlueprintFactory() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 15–18

```
17 Возвращает false
```

<a id="sym-1013013"></a>

## UEditorUtilityBlueprint::AlwaysCompileOnLoad

Source/Editor/Blutility/Private/EditorUtilityBlueprint.cpp, строка 20 · function

```
bool UEditorUtilityBlueprint::AlwaysCompileOnLoad() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–23

```
22 Возвращает true
```

<a id="sym-1013014"></a>

## FBlutilityBlueprintFactoryFilter::IsClassAllowed

Source/Editor/Blutility/Private/EditorUtilityBlueprintFactory.cpp, строка 42 · function

```
bool FBlutilityBlueprintFactoryFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 42–50

```
44 Если (DisallowedChildOfClasses.Num() == 0 && AllowedChildOfClasses.Num() == 0)
46   Возвращает true
48 Возвращает (InFilterFuncs->IfInChildOfClassesSet(AllowedChildOfClasses, InClass) != EFilterReturn::Failed) && (InFilterFuncs->IfInChildOfClassesSet(DisallowedChildOfClasses, InClass) == EFilterReturn::Failed)
```

<a id="sym-1013015"></a>

## FBlutilityBlueprintFactoryFilter::IsUnloadedClassAllowed

Source/Editor/Blutility/Private/EditorUtilityBlueprintFactory.cpp, строка 52 · function

```
bool FBlutilityBlueprintFactoryFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 52–61

```
54 Если (DisallowedChildOfClasses.Num() == 0 && AllowedChildOfClasses.Num() == 0)
56   Возвращает true
59 Возвращает InFilterFuncs->IfInChildOfClassesSet(AllowedChildOfClasses, InUnloadedClassData) != EFilterReturn::Failed && (InFilterFuncs->IfInChildOfClassesSet(DisallowedChildOfClasses, InUnloadedClassData) == EFilterReturn::Failed)
60 Операция — ;
```

<a id="sym-1013016"></a>

## UEditorUtilityBlueprintFactory::UEditorUtilityBlueprintFactory

Source/Editor/Blutility/Private/EditorUtilityBlueprintFactory.cpp, строка 67 · function

```
UEditorUtilityBlueprintFactory::UEditorUtilityBlueprintFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 67–73

```
68 Инициализирует — : Super(ObjectInitializer)
70 Записывает в bCreateNew значение true
71 Записывает в bEditAfterNew значение true
72 Записывает в SupportedClass значение UEditorUtilityBlueprint::StaticClass()
```

<a id="sym-1013017"></a>

## UEditorUtilityBlueprintFactory::ConfigureProperties

Source/Editor/Blutility/Private/EditorUtilityBlueprintFactory.cpp, строка 75 · function

```
bool UEditorUtilityBlueprintFactory::ConfigureProperties()
```

AST · строки 75–111

```
78 Записывает в ParentClass значение NULL
81 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
84 Объявляет — FClassViewerInitializationOptions Options;
85 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
86 Записывает в Options.DisplayMode значение EClassViewerDisplayMode::TreeView
88 Записывает в Options.bIsBlueprintBaseOnly значение true
90 Записывает в Options.bShowUnloadedBlueprints значение true
91 Записывает в Options.bEditorClassesOnly значение true
93 Вызывает Options.ExtraPickerCommonClasses.Add(AEditorUtilityActor::StaticClass())
94 Вызывает Options.ExtraPickerCommonClasses.Add(UEditorUtilityObject::StaticClass())
95 Вызывает Options.ExtraPickerCommonClasses.Add(UAssetActionUtility::StaticClass())
96 Вызывает Options.ExtraPickerCommonClasses.Add(UEditorFunctionLibrary::StaticClass())
98 Объявляет — TSharedPtr< FBlutilityBlueprintFactoryFilter > Filter = MakeShareable(new FBlutilityBlueprintFactoryFilter);
99 Вызывает Filter->DisallowedChildOfClasses.Add(UEditorUtilityWidget::StaticClass())
100 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
102 Объявляет — const FText TitleText = NSLOCTEXT("EditorFactories", "CreateBlueprintOptions", "Pick Parent Class");
103 Объявляет — UClass* ChosenClass = NULL;
104 Объявляет — const bool bPressedOk = SClassPickerDialog::PickClass(TitleText, Options, ChosenClass, UEditorUtilityBlueprint::StaticClass());
105 Если (bPressedOk)
107   Записывает в ParentClass значение ChosenClass
110 Возвращает bPressedOk
```

<a id="sym-1013018"></a>

## UEditorUtilityBlueprintFactory::FactoryCreateNew

Source/Editor/Blutility/Private/EditorUtilityBlueprintFactory.cpp, строка 113 · function

```
UObject * UEditorUtilityBlueprintFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 113–132

```
116 Вызывает check(Class->IsChildOf(UBlueprint::StaticClass()))
118 Объявляет — EBlueprintType BPType = BPTYPE_Normal;
119 Если (ParentClass == UEditorFunctionLibrary::StaticClass())
121   Записывает в BPType значение BPTYPE_FunctionLibrary
123 Иначе
123   Если ((ParentClass == NULL) || !FKismetEditorUtilities::CanCreateBlueprintOfClass(ParentClass))
125     Объявляет — FFormatNamedArguments Args;
126     Вызывает Args.Add( TEXT("ClassName"), (ParentClass != NULL) ? FText::FromString( ParentClass->GetName() ) : NSLOCTEXT("UnrealEd", "Null", "(null)") )
127     Вызывает FMessageDialog::Open( EAppMsgType::Ok, FText::Format( NSLOCTEXT("UnrealEd", "CannotCreateBlueprintFromClass", "Cannot create a blueprint based on the class '{ClassName}'."), Args ) )
128     Возвращает NULL
131 Возвращает FKismetEditorUtilities::CreateBlueprint(ParentClass, InParent, Name, BPType, UEditorUtilityBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass())
```

<a id="sym-1013019"></a>

## UEditorUtilityBlueprintFactory::CanCreateNew

Source/Editor/Blutility/Private/EditorUtilityBlueprintFactory.cpp, строка 134 · function

```
bool UEditorUtilityBlueprintFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 134–137

```
136 Возвращает true
```

<a id="sym-1013020"></a>

## UEditorUtilityBlueprintFactory::OnClassPicked

Source/Editor/Blutility/Private/EditorUtilityBlueprintFactory.cpp, строка 139 · function

```
void UEditorUtilityBlueprintFactory::OnClassPicked(UClass * InChosenClass)
```

AST · строки 139–143

```
141 Записывает в ParentClass значение InChosenClass
142 Вызывает PickerWindow.Pin()->RequestDestroyWindow()
```

<a id="sym-1013021"></a>

## AEditorUtilityCamera::AEditorUtilityCamera

Source/Editor/Blutility/Private/EditorUtilityCamera.cpp, строка 10 · function

```
AEditorUtilityCamera::AEditorUtilityCamera(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-1013022"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/Blutility/Private/EditorUtilityCommon.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogEditorUtilityBlueprint,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1013023"></a>

## UEditorUtilityDialogLibrary::ShowModalEditorUtilityDialog

Source/Editor/Blutility/Private/EditorUtilityDialogLibrary.cpp, строка 11 · function

```
FEditorUtilityDialogResult UEditorUtilityDialogLibrary::ShowModalEditorUtilityDialog(TSubclassOf<UEditorUtilityDialogWidget> WidgetClass,FText Title,EAppMsgType::Type ButtonLayout,FVector2D Size)
```

AST · строки 11–38

```
17 Объявляет — FEditorUtilityDialogResult Result;
19 Объявляет — TPair<UEditorUtilityDialogWidget*, TSharedPtr<SEditorUtilityDialog>> Created = CreateDialogInternal(WidgetClass, Title, ButtonLayout, Size);
20 Объявляет — UEditorUtilityDialogWidget* Widget = Created.Key;
21 Объявляет — TSharedPtr<SEditorUtilityDialog> Dialog = Created.Value;
22 Если (!Widget || !Dialog.IsValid())
24   Возвращает Result
27 Вызывает Widget->OnDialogOpened()
31 Записывает в Result.ReturnType значение Dialog->ShowModal()
35 Записывает в Result.WidgetInstance значение Dialog->GetHostedWidget()
37 Возвращает Result
```

<a id="sym-1013024"></a>

## UEditorUtilityDialogLibrary::ShowEditorUtilityDialog

Source/Editor/Blutility/Private/EditorUtilityDialogLibrary.cpp, строка 40 · function

```
UEditorUtilityDialogWidget * UEditorUtilityDialogLibrary::ShowEditorUtilityDialog(TSubclassOf<UEditorUtilityDialogWidget> WidgetClass,const FOnEditorUtilityDialogClosed & OnClosed,FText Title,EAppMsgType::Type ButtonLayout,FVector2D Size)
```

AST · строки 40–59

```
47 Объявляет — TPair<UEditorUtilityDialogWidget*, TSharedPtr<SEditorUtilityDialog>> Created = CreateDialogInternal(WidgetClass, Title, ButtonLayout, Size);
48 Объявляет — UEditorUtilityDialogWidget* Widget = Created.Key;
49 Объявляет — TSharedPtr<SEditorUtilityDialog> Dialog = Created.Value;
50 Если (!Widget || !Dialog.IsValid())
52   Возвращает nullptr
55 Вызывает Widget->OnDialogOpened()
56 Вызывает BindNonModalCloseCallback(*Dialog, Widget, OnClosed)
58 Возвращает Widget
```

<a id="sym-1013025"></a>

## UEditorUtilityDialogLibrary::CreateEditorUtilityDialogWidget

Source/Editor/Blutility/Private/EditorUtilityDialogLibrary.cpp, строка 61 · function

```
UEditorUtilityDialogWidget * UEditorUtilityDialogLibrary::CreateEditorUtilityDialogWidget(TSubclassOf<UEditorUtilityDialogWidget> WidgetClass)
```

Возвращает результат SEditorUtilityDialog::CreateHostedWidget с аргументами WidgetClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–69

```
68 Возвращает SEditorUtilityDialog::CreateHostedWidget(WidgetClass)
```

<a id="sym-1013026"></a>

## UEditorUtilityDialogLibrary::ShowModalEditorUtilityDialogInstance

Source/Editor/Blutility/Private/EditorUtilityDialogLibrary.cpp, строка 71 · function

```
FEditorUtilityDialogResult UEditorUtilityDialogLibrary::ShowModalEditorUtilityDialogInstance(UEditorUtilityDialogWidget * WidgetInstance,FText Title,EAppMsgType::Type ButtonLayout,FVector2D Size)
```

AST · строки 71–99

```
77 Объявляет — FEditorUtilityDialogResult Result;
79 Если (!WidgetInstance)
81   Вызывает UE_LOGF(LogEditorUtilityBlueprint, Error, "ShowModalEditorUtilityDialogInstance: WidgetInstance is null.")
82   Возвращает Result
85 Объявляет — TSharedPtr<SEditorUtilityDialog> Dialog = WrapWidgetInDialog(WidgetInstance, Title, ButtonLayout, Size);
86 Если (!Dialog.IsValid())
88   Возвращает Result
91 Вызывает WidgetInstance->OnDialogOpened()
93 Записывает в Result.ReturnType значение Dialog->ShowModal()
96 Записывает в Result.WidgetInstance значение Dialog->GetHostedWidget()
98 Возвращает Result
```

<a id="sym-1013027"></a>

## UEditorUtilityDialogLibrary::ShowEditorUtilityDialogInstance

Source/Editor/Blutility/Private/EditorUtilityDialogLibrary.cpp, строка 101 · function

```
void UEditorUtilityDialogLibrary::ShowEditorUtilityDialogInstance(UEditorUtilityDialogWidget * WidgetInstance,const FOnEditorUtilityDialogClosed & OnClosed,FText Title,EAppMsgType::Type ButtonLayout,FVector2D Size)
```

AST · строки 101–122

```
108 Если (!WidgetInstance)
110   Вызывает UE_LOGF(LogEditorUtilityBlueprint, Error, "ShowEditorUtilityDialogInstance: WidgetInstance is null.")
111   Завершает вызов без значения
114 Объявляет — TSharedPtr<SEditorUtilityDialog> Dialog = WrapWidgetInDialog(WidgetInstance, Title, ButtonLayout, Size);
115 Если (!Dialog.IsValid())
117   Завершает вызов без значения
120 Вызывает WidgetInstance->OnDialogOpened()
121 Вызывает BindNonModalCloseCallback(*Dialog, WidgetInstance, OnClosed)
```

<a id="sym-1013028"></a>

## UEditorUtilityDialogLibrary::CreateDialogInternal

Source/Editor/Blutility/Private/EditorUtilityDialogLibrary.cpp, строка 124 · function

```
TPair<UEditorUtilityDialogWidget *,TSharedPtr<SEditorUtilityDialog>> UEditorUtilityDialogLibrary::CreateDialogInternal(TSubclassOf<UEditorUtilityDialogWidget> WidgetClass,const FText & Title,EAppMsgType::Type ButtonLayout,const FVector2D & Size)
```

AST · строки 124–138

```
130 Объявляет — UEditorUtilityDialogWidget* Widget = SEditorUtilityDialog::CreateHostedWidget(WidgetClass);
131 Если (!Widget)
133   Возвращает TPair<UEditorUtilityDialogWidget*, TSharedPtr<SEditorUtilityDialog>>(nullptr, nullptr)
136 Объявляет — TSharedPtr<SEditorUtilityDialog> Dialog = WrapWidgetInDialog(Widget, Title, ButtonLayout, Size);
137 Возвращает TPair<UEditorUtilityDialogWidget*, TSharedPtr<SEditorUtilityDialog>>(Widget, Dialog)
```

<a id="sym-1013029"></a>

## UEditorUtilityDialogLibrary::WrapWidgetInDialog

Source/Editor/Blutility/Private/EditorUtilityDialogLibrary.cpp, строка 140 · function

```
TSharedPtr<SEditorUtilityDialog> UEditorUtilityDialogLibrary::WrapWidgetInDialog(UEditorUtilityDialogWidget * Widget,const FText & Title,EAppMsgType::Type ButtonLayout,const FVector2D & Size)
```

AST · строки 140–167

```
146 Вызывает check(Widget)
153 Вызывает Widget->Initialize()
155 Объявляет — const FText EffectiveTitle = Title.IsEmpty() ? Widget->DialogTitle : Title;
156 Объявляет — const FVector2D EffectiveSize = Size.IsNearlyZero() ? Widget->DesiredDialogSize : Size;
158 Объявляет — TSharedRef<SEditorUtilityDialog> Dialog = SNew(SEditorUtilityDialog) .Title(EffectiveTitle) .ButtonLayout(ButtonLayout) .ClientSize(EffectiveSize);
164 Вызывает Dialog->SetContent(Widget)
166 Возвращает Dialog
```

<a id="sym-1013030"></a>

## UEditorUtilityDialogLibrary::BindNonModalCloseCallback

Source/Editor/Blutility/Private/EditorUtilityDialogLibrary.cpp, строка 169 · function

```
void UEditorUtilityDialogLibrary::BindNonModalCloseCallback(SEditorUtilityDialog & Dialog,UEditorUtilityDialogWidget * InitialWidget,const FOnEditorUtilityDialogClosed & OnClosed)
```

AST · строки 169–191

```
177 Объявляет — TSharedRef<TWeakObjectPtr<UEditorUtilityDialogWidget>> WidgetHolder = MakeShared<TWeakObjectPtr<UEditorUtilityDialogWidget>>(InitialWidget);
180 Вызывает Dialog.GetOnWidgetRebuilt().AddLambda( [WidgetHolder](UEditorUtilityDialogWidget* NewInstance) { *WidgetHolder = NewInstance; })
186 Вызывает Dialog.Show(FOnEditorUtilityDialogSlateClosedNative::CreateLambda( [OnClosed, WidgetHolder](EAppReturnType::Type Result) { OnClosed.ExecuteIfBound(Result, WidgetHolder->Get()); }))
```

<a id="sym-1013031"></a>

## UEditorUtilityDialogLibrary::BindNonModalCloseCallback::__anon306988070102

Source/Editor/Blutility/Private/EditorUtilityDialogLibrary.cpp, строка 182 · function

```
UEditorUtilityDialogLibrary::BindNonModalCloseCallback::__anon306988070102(UEditorUtilityDialogWidget* NewInstance)
```

Лямбда AST · строки 182–184

```
181 Захват лямбды — [WidgetHolder]
183 Записывает в *WidgetHolder значение NewInstance
```

<a id="sym-1013032"></a>

## UEditorUtilityDialogLibrary::BindNonModalCloseCallback::__anon306988070202

Source/Editor/Blutility/Private/EditorUtilityDialogLibrary.cpp, строка 188 · function

```
UEditorUtilityDialogLibrary::BindNonModalCloseCallback::__anon306988070202(EAppReturnType::Type Result)
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — [OnClosed, WidgetHolder]
189 Вызывает OnClosed.ExecuteIfBound(Result, WidgetHolder->Get())
```

<a id="sym-1013033"></a>

## UEditorUtilityDialogWidget::CloseDialog

Source/Editor/Blutility/Private/EditorUtilityDialogWidget.cpp, строка 6 · function

```
void UEditorUtilityDialogWidget::CloseDialog(EAppReturnType::Type Result)
```

AST · строки 6–12

```
8 Если (TSharedPtr<SEditorUtilityDialog> Dialog = OwningDialog.Pin())
10   Вызывает Dialog->CloseWithResult(Result)
```

<a id="sym-1013034"></a>

## UEditorUtilityDialogWidget::SetOwningDialog

Source/Editor/Blutility/Private/EditorUtilityDialogWidget.cpp, строка 14 · function

```
void UEditorUtilityDialogWidget::SetOwningDialog(TSharedPtr<SEditorUtilityDialog> InDialog)
```

Выполняет присваивание OwningDialog из InDialog. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–17

```
16 Записывает в OwningDialog значение InDialog
```

<a id="sym-1013035"></a>

## UEditorUtilityBlueprintAsyncActionBase::UEditorUtilityBlueprintAsyncActionBase

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 26 · function

```
UEditorUtilityBlueprintAsyncActionBase::UEditorUtilityBlueprintAsyncActionBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 26–29

```
27 Инициализирует — : Super(ObjectInitializer)
28 Пустое тело функции.
```

<a id="sym-1013036"></a>

## UEditorUtilityBlueprintAsyncActionBase::RegisterWithGameInstance

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 31 · function

```
void UEditorUtilityBlueprintAsyncActionBase::RegisterWithGameInstance(const UObject * WorldContextObject)
```

AST · строки 31–35

```
33 Объявляет — UEditorUtilitySubsystem* EditorUtilitySubsystem = GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>();
34 Вызывает EditorUtilitySubsystem->RegisterReferencedObject(this)
```

<a id="sym-1013037"></a>

## UEditorUtilityBlueprintAsyncActionBase::SetReadyToDestroy

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 37 · function

```
void UEditorUtilityBlueprintAsyncActionBase::SetReadyToDestroy()
```

AST · строки 37–43

```
39 Если (UEditorUtilitySubsystem* EditorUtilitySubsystem = GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>())
41   Вызывает EditorUtilitySubsystem->UnregisterReferencedObject(this)
```

<a id="sym-1013038"></a>

## UAsyncEditorDelay::UAsyncEditorDelay

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 45 · function

```
UAsyncEditorDelay::UAsyncEditorDelay(const FObjectInitializer & ObjectInitializer)
```

AST · строки 45–48

```
46 Инициализирует — : Super(ObjectInitializer)
47 Пустое тело функции.
```

<a id="sym-1013039"></a>

## UAsyncEditorDelay::AsyncEditorDelay

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 52 · function

```
UAsyncEditorDelay * UAsyncEditorDelay::AsyncEditorDelay(float Seconds,int32 MinimumFrames)
```

AST · строки 52–58

```
54 Объявляет — UAsyncEditorDelay* NewTask = NewObject<UAsyncEditorDelay>();
55 Вызывает NewTask->Start(Seconds, MinimumFrames)
57 Возвращает NewTask
```

<a id="sym-1013040"></a>

## UAsyncEditorDelay::Start

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 62 · function

```
void UAsyncEditorDelay::Start(float InMinimumSeconds,int32 InMinimumFrames)
```

AST · строки 62–67

```
64 Записывает в EndFrame значение GFrameCounter + InMinimumFrames
65 Записывает в EndTime значение FApp::GetCurrentTime() + InMinimumSeconds
66 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateUObject(this, &UAsyncEditorDelay::HandleComplete), 0)
```

<a id="sym-1013041"></a>

## UAsyncEditorDelay::HandleComplete

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 69 · function

```
bool UAsyncEditorDelay::HandleComplete(float DeltaTime)
```

AST · строки 69–84

```
71 Если (FApp::GetCurrentTime() < EndTime)
73   Возвращает true
76 Если (GFrameCounter < EndFrame)
78   Возвращает true
81 Вызывает Complete.Broadcast()
82 Вызывает SetReadyToDestroy()
83 Возвращает false
```

<a id="sym-1013042"></a>

## UAsyncEditorWaitForGameWorld::UAsyncEditorWaitForGameWorld

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 87 · function

```
UAsyncEditorWaitForGameWorld::UAsyncEditorWaitForGameWorld(const FObjectInitializer & ObjectInitializer)
```

AST · строки 87–90

```
88 Инициализирует — : Super(ObjectInitializer)
89 Пустое тело функции.
```

<a id="sym-1013043"></a>

## UAsyncEditorWaitForGameWorld::AsyncWaitForGameWorld

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 94 · function

```
UAsyncEditorWaitForGameWorld * UAsyncEditorWaitForGameWorld::AsyncWaitForGameWorld(int32 Index,bool Server)
```

AST · строки 94–100

```
96 Объявляет — UAsyncEditorWaitForGameWorld* NewTask = NewObject<UAsyncEditorWaitForGameWorld>();
97 Вызывает NewTask->Start(Index, Server)
99 Возвращает NewTask
```

<a id="sym-1013044"></a>

## UAsyncEditorWaitForGameWorld::Start

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 104 · function

```
void UAsyncEditorWaitForGameWorld::Start(int32 InIndex,bool InServer)
```

AST · строки 104–109

```
106 Записывает в Index значение InIndex
107 Записывает в Server значение InServer
108 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateUObject(this, &UAsyncEditorWaitForGameWorld::OnTick), 0)
```

<a id="sym-1013045"></a>

## UAsyncEditorWaitForGameWorld::OnTick

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 111 · function

```
bool UAsyncEditorWaitForGameWorld::OnTick(float DeltaTime)
```

AST · строки 111–157

```
113 Если (GEditor)
115   Объявляет — int32 PIECount = 0;
116   Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
118     Если (Context.WorldType == EWorldType::PIE)
120       Если (UWorld* World = Context.World())
122         Если (World->GetAuthGameMode())
126           Если (Server || World->GetNetMode() == NM_Standalone)
128             Вызывает Complete.Broadcast(World)
129             Вызывает SetReadyToDestroy()
131             Возвращает false
134           Переходит к следующей итерации — continue;
137         Если (PIECount == Index)
139           Вызывает Complete.Broadcast(World)
140           Вызывает SetReadyToDestroy()
142           Возвращает false
145         Операция — PIECount++
150   Возвращает true
153 Вызывает Complete.Broadcast(nullptr)
154 Вызывает SetReadyToDestroy()
156 Возвращает false
```

<a id="sym-1013046"></a>

## UAsyncEditorOpenMapAndFocusActor::UAsyncEditorOpenMapAndFocusActor

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 160 · function

```
UAsyncEditorOpenMapAndFocusActor::UAsyncEditorOpenMapAndFocusActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 160–163

```
161 Инициализирует — : Super(ObjectInitializer)
162 Пустое тело функции.
```

<a id="sym-1013047"></a>

## UAsyncEditorOpenMapAndFocusActor::AsyncEditorOpenMapAndFocusActor

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 167 · function

```
UAsyncEditorOpenMapAndFocusActor * UAsyncEditorOpenMapAndFocusActor::AsyncEditorOpenMapAndFocusActor(FSoftObjectPath Map,FString FocusActorName)
```

AST · строки 167–173

```
169 Объявляет — UAsyncEditorOpenMapAndFocusActor* NewTask = NewObject<UAsyncEditorOpenMapAndFocusActor>();
170 Вызывает NewTask->Start(Map, FocusActorName)
172 Возвращает NewTask
```

<a id="sym-1013048"></a>

## UAsyncEditorOpenMapAndFocusActor::Start

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 177 · function

```
void UAsyncEditorOpenMapAndFocusActor::Start(FSoftObjectPath InMap,FString InFocusActorName)
```

AST · строки 177–188

```
179 Записывает в Map значение InMap
180 Записывает в FocusActorName значение InFocusActorName
182 Вызывает AddToRoot()
184 Объявляет — UWorld* World = GEditor ? GEditor->GetEditorWorldContext(false).World() : nullptr;
185 Вызывает UKismetSystemLibrary::ExecuteConsoleCommand(World, FString::Printf(TEXT("Automate.OpenMapAndFocusActor %s %s"), *InMap.ToString(), *InFocusActorName))
187 Вызывает FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateUObject(this, &UAsyncEditorOpenMapAndFocusActor::OnTick), 0)
```

<a id="sym-1013049"></a>

## UAsyncEditorOpenMapAndFocusActor::OnTick

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 190 · function

```
bool UAsyncEditorOpenMapAndFocusActor::OnTick(float DeltaTime)
```

AST · строки 190–198

```
192 Вызывает RemoveFromRoot()
194 Вызывает Complete.Broadcast()
195 Вызывает SetReadyToDestroy()
197 Возвращает false
```

<a id="sym-1013050"></a>

## UEditorUtilityLibrary::UEditorUtilityLibrary

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 200 · function

```
UEditorUtilityLibrary::UEditorUtilityLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 200–203

```
201 Инициализирует — : Super(ObjectInitializer)
202 Пустое тело функции.
```

<a id="sym-1013051"></a>

## UEditorUtilityLibrary::GetSelectionSet

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 207 · function

```
TArray<AActor * > UEditorUtilityLibrary::GetSelectionSet()
```

AST · строки 207–219

```
209 Объявляет — TArray<AActor*> Result;
210 Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
212   Если (AActor* Actor = Cast<AActor>(*It))
214     Вызывает Result.Add(Actor)
218 Возвращает Result
```

<a id="sym-1013052"></a>

## UEditorUtilityLibrary::GetSelectionBounds

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 221 · function

```
void UEditorUtilityLibrary::GetSelectionBounds(FVector & Origin,FVector & BoxExtent,float & SphereRadius)
```

AST · строки 221–236

```
223 Объявляет — FBoxSphereBounds::Builder BoundsBuilder;
224 Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
226   Если (AActor* Actor = Cast<AActor>(*It))
228     Обновляет BoundsBuilder операцией += с Actor->GetRootComponent()->Bounds
232 Объявляет — FBoxSphereBounds Extents(BoundsBuilder);
233 Записывает в Origin значение Extents.Origin
234 Записывает в BoxExtent значение Extents.BoxExtent
235 Записывает в SphereRadius значение (float)Extents.SphereRadius
```

<a id="sym-1013053"></a>

## UEditorUtilityLibrary::GetSelectedAssets

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 238 · function

```
TArray<UObject * > UEditorUtilityLibrary::GetSelectedAssets()
```

AST · строки 238–241

```
240 Возвращает GetSelectedAssetsOfClass(UObject::StaticClass())
```

<a id="sym-1013054"></a>

## UEditorUtilityLibrary::GetSelectedAssetsOfClass

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 243 · function

```
TArray<UObject * > UEditorUtilityLibrary::GetSelectedAssetsOfClass(UClass * AssetClass)
```

AST · строки 243–260

```
246 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
247 Объявляет — TArray<FAssetData> SelectedAssets;
248 Вызывает ContentBrowserModule.Get().GetSelectedAssets(SelectedAssets)
250 Объявляет — TArray<UObject*> Result;
251 Перебор — for (FAssetData& AssetData : SelectedAssets)
253   Если (AssetData.IsInstanceOf(AssetClass))
255     Вызывает Result.Add(AssetData.GetAsset())
259 Возвращает Result
```

<a id="sym-1013055"></a>

## UEditorUtilityLibrary::GetSelectedBlueprintClasses

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 262 · function

```
TArray<UClass * > UEditorUtilityLibrary::GetSelectedBlueprintClasses()
```

AST · строки 262–282

```
265 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
266 Объявляет — TArray<FAssetData> SelectedAssets;
267 Вызывает ContentBrowserModule.Get().GetSelectedAssets(SelectedAssets)
269 Объявляет — TArray<UClass*> Result;
270 Перебор — for (FAssetData& AssetData : SelectedAssets)
272   Если (TSubclassOf<UBlueprint> AssetClass = AssetData.GetClass())
274     Если (UBlueprint* Blueprint = Cast<UBlueprint>(AssetData.GetAsset()))
276       Вызывает Result.Add(Blueprint->GeneratedClass)
281 Возвращает Result
```

<a id="sym-1013056"></a>

## UEditorUtilityLibrary::GetSelectedAssetData

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 284 · function

```
TArray<FAssetData> UEditorUtilityLibrary::GetSelectedAssetData()
```

AST · строки 284–291

```
286 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
287 Объявляет — TArray<FAssetData> SelectedAssets;
288 Вызывает ContentBrowserModule.Get().GetSelectedAssets(SelectedAssets)
290 Возвращает SelectedAssets
```

<a id="sym-1013057"></a>

## UEditorUtilityLibrary::RenameAsset

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 293 · function

```
void UEditorUtilityLibrary::RenameAsset(UObject * Asset,const FString & NewName)
```

AST · строки 293–302

```
295 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
297 Объявляет — TArray<FAssetRenameData> AssetsAndNames;
298 Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(Asset->GetOutermost()->GetName());
299 Операция — new (AssetsAndNames) FAssetRenameData(Asset, PackagePath, NewName)
301 Вызывает AssetToolsModule.Get().RenameAssetsWithDialog(AssetsAndNames)
```

<a id="sym-1013058"></a>

## UEditorUtilityLibrary::GetActorReference

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 304 · function

```
AActor * UEditorUtilityLibrary::GetActorReference(FString PathToActor)
```

AST · строки 304–311

```
306 Ветка препроцессора — #if WITH_EDITOR
307   Возвращает Cast<AActor>(StaticFindObject(AActor::StaticClass(), GEditor->GetEditorWorldContext().World(), *PathToActor, EFindObjectFlags::None))
308   Ветка препроцессора — #else
309     Возвращает nullptr
```

<a id="sym-1013059"></a>

## UEditorUtilityLibrary::GetCurrentContentBrowserPath

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 313 · function

```
bool UEditorUtilityLibrary::GetCurrentContentBrowserPath(FString & OutPath)
```

AST · строки 313–326

```
315 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
316 Объявляет — const FContentBrowserItemPath CurrentPath = ContentBrowser.GetCurrentPath();
317 Если (CurrentPath.HasInternalPath())
319   Записывает в OutPath значение CurrentPath.GetInternalPathString()
320   Возвращает !OutPath.IsEmpty()
322 Иначе
324   Возвращает false
```

<a id="sym-1013060"></a>

## UEditorUtilityLibrary::GetCurrentContentBrowserItemPath

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 328 · function

```
FContentBrowserItemPath UEditorUtilityLibrary::GetCurrentContentBrowserItemPath()
```

AST · строки 328–332

```
330 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
331 Возвращает ContentBrowser.GetCurrentPath()
```

<a id="sym-1013061"></a>

## UEditorUtilityLibrary::GetSelectedFolderPaths

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 334 · function

```
TArray<FString> UEditorUtilityLibrary::GetSelectedFolderPaths()
```

AST · строки 334–340

```
336 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
337 Объявляет — TArray<FString> Paths;
338 Вызывает ContentBrowser.GetSelectedFolders(Paths)
339 Возвращает Paths
```

<a id="sym-1013062"></a>

## UEditorUtilityLibrary::GetSelectedPathViewFolderPaths

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 342 · function

```
TArray<FString> UEditorUtilityLibrary::GetSelectedPathViewFolderPaths()
```

AST · строки 342–348

```
344 Объявляет — IContentBrowserSingleton& ContentBrowser = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser").Get();
345 Объявляет — TArray<FString> Paths;
346 Вызывает ContentBrowser.GetSelectedPathViewFolders(Paths)
347 Возвращает Paths
```

<a id="sym-1013063"></a>

## UEditorUtilityLibrary::SyncBrowserToFolders

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 350 · function

```
void UEditorUtilityLibrary::SyncBrowserToFolders(const TArray<FString> & FolderList)
```

AST · строки 350–354

```
352 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
353 Вызывает ContentBrowserModule.Get().SyncBrowserToFolders( FolderList, false, true )
```

<a id="sym-1013064"></a>

## UEditorUtilityLibrary::ConvertToEditorUtilityWidget

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 356 · function

```
void UEditorUtilityLibrary::ConvertToEditorUtilityWidget(UWidgetBlueprint * WidgetBP)
```

AST · строки 356–423

```
358 Если (!WidgetBP)
360   Завершает вызов без значения
363 Если (WidgetBP->IsA<UEditorUtilityWidgetBlueprint>())
365   Завершает вызов без значения
368 Объявляет — FName BPName = WidgetBP->GetFName();
369 Объявляет — UObject* Outer = WidgetBP->GetOuter();
370 Объявляет — EObjectFlags Flags = WidgetBP->GetFlags();
376 Объявляет — TArray<struct FEditedDocumentInfo> OriginalEditedDocuments = WidgetBP->LastEditedDocuments;
377 Вызывает WidgetBP->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors | REN_SkipGeneratedClasses)
378 Объявляет — TArray<UObject*> Children;
379 Вызывает GetObjectsWithOuter(WidgetBP, Children, EGetObjectsFlags::None)
381 Объявляет — UEditorUtilityWidgetBlueprint* EWBP = NewObject<UEditorUtilityWidgetBlueprint>(Outer, BPName, Flags);
382 Если (EWBP->WidgetTree)
386   Вызывает EWBP->WidgetTree->Rename(nullptr, GetTransientPackage(), REN_DontCreateRedirectors)
387   Записывает в EWBP->WidgetTree значение WidgetBP->WidgetTree
389 Перебор — for (UObject* Child : Children)
391   Вызывает Child->Rename(nullptr, EWBP, REN_DontCreateRedirectors | REN_SkipGeneratedClasses | REN_AllowPackageLinkerMismatch)
394 Объявляет — UEngine::FCopyPropertiesForUnrelatedObjectsParams Params;
395 Записывает в Params.bPerformDuplication значение true
396 Записывает в Params.bNotifyObjectReplacement значение false
397 Записывает в Params.bPreserveRootComponent значение false
398 Вызывает UEngine::CopyPropertiesForUnrelatedObjects(WidgetBP, EWBP)
399 Записывает в EWBP->LastEditedDocuments значение OriginalEditedDocuments
401 Записывает в EWBP->GeneratedClass->ClassGeneratedBy значение EWBP
402 Вызывает check(EWBP->GeneratedClass == nullptr || EWBP->GeneratedClass->GetOuter() == EWBP->GetOuter())
404 Объявляет — TMap<UObject*, UObject*> OldToNew;
405 Вызывает OldToNew.Add(WidgetBP, EWBP)
409 Объявляет — TArray<UObject*> Targets = { WidgetBP, GetTransientPackage() };
410 Объявляет — FArchiveReplaceObjectRef<UObject> ReplaceReferencesInRoot(EWBP, OldToNew);
411 Объявляет — FFindReferencersArchive Archive(EWBP, Targets);
412 Вызывает check(Archive.GetReferenceCount(WidgetBP) == 0)
414 Вызывает Children.Reset()
415 Вызывает GetObjectsWithOuter(EWBP->GetOuter(), Children)
417 Перебор — for (UObject* Child : Children)
419   Объявляет — FArchiveReplaceObjectRef<UObject> ReplaceReferences(Child, OldToNew);
420   Объявляет — FFindReferencersArchive Archive2(Child, Targets);
421   Вызывает check(Archive2.GetReferenceCount(WidgetBP) == 0)
```

<a id="sym-1013065"></a>

## UEditorUtilityLibrary::CastToWidgetBlueprint

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 425 · function

```
void UEditorUtilityLibrary::CastToWidgetBlueprint(UObject * Object,ECastToWidgetBlueprintCases & Branches,UWidgetBlueprint * & AsWidgetBlueprint)
```

AST · строки 425–429

```
427 Записывает в AsWidgetBlueprint значение Cast<UWidgetBlueprint>(Object)
428 Записывает в Branches значение (AsWidgetBlueprint == nullptr) ? ECastToWidgetBlueprintCases::CastFailed : ECastToWidgetBlueprintCases::CastSucceeded
```

<a id="sym-1013066"></a>

## UEditorUtilityLibrary::FindSourceWidgetByName

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 431 · function

```
UWidget * UEditorUtilityLibrary::FindSourceWidgetByName(UWidgetBlueprint * WidgetBlueprint,FName WidgetName)
```

AST · строки 431–447

```
433 Объявляет — UWidget* FoundWidget = nullptr;
435 Если (WidgetBlueprint)
437   Вызывает WidgetBlueprint->ForEachSourceWidget([&WidgetName, &FoundWidget](UWidget* Widget) { if (Widget->GetName() == WidgetName) { FoundWidget = Widget; } })
446 Возвращает FoundWidget
```

<a id="sym-1013067"></a>

## UEditorUtilityLibrary::FindSourceWidgetByName::__anon191416b70102

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 438 · function

```
UEditorUtilityLibrary::FindSourceWidgetByName::__anon191416b70102(UWidget* Widget)
```

Лямбда AST · строки 438–443

```
437 Захват лямбды — [&WidgetName, &FoundWidget]
439 Если (Widget->GetName() == WidgetName)
441   Записывает в FoundWidget значение Widget
```

<a id="sym-1013068"></a>

## UEditorUtilityLibrary::AddSourceWidget

Source/Editor/Blutility/Private/EditorUtilityLibrary.cpp, строка 449 · function

```
UWidget * UEditorUtilityLibrary::AddSourceWidget(UWidgetBlueprint * WidgetBlueprint,TSubclassOf<UWidget> WidgetClass,FName WidgetName,FName WidgetParentName)
```

AST · строки 449–499

```
451 Если (!WidgetBlueprint || !WidgetBlueprint->WidgetTree)
453   Вызывает FFrame::KismetExecutionMessage(TEXT("Attempting to add a widget to an invalid Widget Blueprint"), ELogVerbosity::Error)
454   Возвращает nullptr
457 Если (!WidgetClass)
459   Вызывает FFrame::KismetExecutionMessage(TEXT("Attempting to add an invalid widget class to a Widget Blueprint"), ELogVerbosity::Error)
460   Возвращает nullptr
463 Объявляет — UPanelWidget* ParentWidget = WidgetParentName.IsNone() ? nullptr : Cast<UPanelWidget>(FindSourceWidgetByName(WidgetBlueprint, WidgetParentName));
464 Если (!ParentWidget && !WidgetParentName.IsNone())
466   Вызывает FFrame::KismetExecutionMessage(TEXT("Attempting to add a widget to an invalid parent"), ELogVerbosity::Error)
467   Возвращает nullptr
470 Если (WidgetParentName.IsNone() && WidgetBlueprint->WidgetTree->RootWidget != nullptr)
472   Вызывает FFrame::KismetExecutionMessage(TEXT("Attempting to set the root widget when one already exists"), ELogVerbosity::Error)
473   Возвращает nullptr
476 Объявляет — const bool bDoesWidgetNameExist = FindSourceWidgetByName(WidgetBlueprint, WidgetName) != nullptr;
477 Объявляет — const FName UniqueWidgetName = bDoesWidgetNameExist ? MakeUniqueObjectName(WidgetBlueprint->WidgetTree, WidgetClass, WidgetName) : WidgetName;
478 Объявляет — UWidget* NewWidget = WidgetBlueprint->WidgetTree->ConstructWidget(WidgetClass, UniqueWidgetName);
479 Если (!NewWidget)
481   Вызывает FFrame::KismetExecutionMessage(TEXT("Failed to create a widget to add to a Widget Blueprint"), ELogVerbosity::Error)
482   Возвращает nullptr
485 Вызывает WidgetBlueprint->Modify()
487 Если (ParentWidget)
489   Вызывает ParentWidget->AddChild(NewWidget)
491 Иначе
493   Записывает в WidgetBlueprint->WidgetTree->RootWidget значение NewWidget
496 Вызывает WidgetBlueprint->OnVariableAdded(NewWidget->GetFName())
497 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(WidgetBlueprint)
498 Возвращает NewWidget
```

<a id="sym-1013069"></a>

## UEditorUtilityObject::UEditorUtilityObject

Source/Editor/Blutility/Private/EditorUtilityObject.cpp, строка 10 · function

```
UEditorUtilityObject::UEditorUtilityObject(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-1013070"></a>

## UEditorUtilityObject::PostLoad

Source/Editor/Blutility/Private/EditorUtilityObject.cpp, строка 15 · function

```
void UEditorUtilityObject::PostLoad()
```

AST · строки 15–20

```
17 Вызывает Super::PostLoad()
19 Вызывает FEditorToolDelegates::OnEditorToolStarted.Broadcast(GetClass()->GetName())
```

<a id="sym-1013071"></a>

## UE::EditorUtility::Private::GetRunnableClassForAsset

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 62 · function

```
UClass * UE::EditorUtility::Private::GetRunnableClassForAsset(UObject * Asset)
```

AST · строки 62–75

```
64 Если (UClass* Class = Cast<UClass>(Asset))
66   Возвращает Class
69 Если (UBlueprint* Blueprint = Cast<UBlueprint>(Asset))
71   Возвращает Blueprint->GeneratedClass
74 Возвращает Asset->GetClass()
```

<a id="sym-1013072"></a>

## UEditorUtilitySubsystem::UEditorUtilitySubsystem

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 79 · function

```
UEditorUtilitySubsystem::UEditorUtilitySubsystem()
```

AST · строки 79–83

```
80 Инициализирует — : UEditorSubsystem()
81 Пустое тело функции.
```

<a id="sym-1013073"></a>

## UEditorUtilitySubsystem::Initialize

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 85 · function

```
void UEditorUtilitySubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 85–127

```
88 Если (!IConsoleManager::Get().FindConsoleObject(TEXT("RunTask")))
90   Записывает в RunTaskCommandObject значение IConsoleManager::Get().RegisterConsoleCommand( TEXT("RunTask"), TEXT(""), FConsoleCommandWithWorldArgsAndOutputDeviceDelegate::CreateUObject(this, &UEditorUtilitySubsystem::RunTaskCommand), ECVF_Default )
98 Если (!IConsoleManager::Get().FindConsoleObject(TEXT("CancelAllTasks")))
100   Записывает в CancelAllTasksCommandObject значение IConsoleManager::Get().RegisterConsoleCommand( TEXT("CancelAllTasks"), TEXT(""), FConsoleCommandWithWorldArgsAndOutputDeviceDelegate::CreateUObject(this, &UEditorUtilitySubsystem::CancelAllTasksCommand), ECVF_Default )
108 Объявляет — IMainFrameModule& MainFrameModule = IMainFrameModule::Get();
109 Если (MainFrameModule.IsWindowInitialized())
111   Вызывает HandleStartup()
113 Иначе
115   Вызывает MainFrameModule.OnMainFrameCreationFinished().AddUObject(this, &UEditorUtilitySubsystem::MainFrameCreationFinished)
118 Записывает в TickerHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateUObject(this, &UEditorUtilitySubsystem::Tick), 0)
120 Вызывает FEditorDelegates::BeginPIE.AddUObject(this, &UEditorUtilitySubsystem::HandleOnBeginPIE)
121 Вызывает FEditorDelegates::EndPIE.AddUObject(this, &UEditorUtilitySubsystem::HandleOnEndPIE)
123 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
124 Вызывает LevelEditor.OnMapChanged().AddUObject(this, &UEditorUtilitySubsystem::OnMapChanged)
126 Вызывает FKismetEditorUtilities::OnBlueprintGeneratedClassUnloaded.AddUObject(this, &UEditorUtilitySubsystem::OnBlueprintGeneratedClassUnloaded)
```

<a id="sym-1013074"></a>

## UEditorUtilitySubsystem::Deinitialize

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 129 · function

```
void UEditorUtilitySubsystem::Deinitialize()
```

AST · строки 129–157

```
131 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
133   Вызывает IMainFrameModule::Get().OnMainFrameCreationFinished().RemoveAll(this)
136 Вызывает FTSTicker::RemoveTicker(TickerHandle)
138 Если (RunTaskCommandObject)
140   Вызывает IConsoleManager::Get().UnregisterConsoleObject(RunTaskCommandObject)
143 Если (CancelAllTasksCommandObject)
145   Вызывает IConsoleManager::Get().UnregisterConsoleObject(CancelAllTasksCommandObject)
148 Вызывает FEditorDelegates::BeginPIE.RemoveAll(this)
149 Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
151 Если (FLevelEditorModule* LevelEditor = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
153   Вызывает LevelEditor->OnMapChanged().RemoveAll(this)
156 Вызывает FKismetEditorUtilities::OnBlueprintGeneratedClassUnloaded.RemoveAll(this)
```

<a id="sym-1013075"></a>

## UEditorUtilitySubsystem::AddReferencedObjects

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 159 · function

```
void UEditorUtilitySubsystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 159–168

```
161 Вызывает Super::AddReferencedObjects(InThis, Collector)
163 Объявляет — UEditorUtilitySubsystem* This = static_cast<UEditorUtilitySubsystem*>(InThis);
164 Перебор — for (auto& KVP : This->PendingTasks)
166   Вызывает Collector.AddReferencedObjects(KVP.Value)
```

<a id="sym-1013076"></a>

## UEditorUtilitySubsystem::MainFrameCreationFinished

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 170 · function

```
void UEditorUtilitySubsystem::MainFrameCreationFinished(TSharedPtr<SWindow> InRootWindow,bool bIsRunningStartupDialog)
```

Передаёт управление HandleStartup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает HandleStartup()
```

<a id="sym-1013077"></a>

## UEditorUtilitySubsystem::HandleStartup

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 175 · function

```
void UEditorUtilitySubsystem::HandleStartup()
```

AST · строки 175–200

```
178 Перебор — for (const FSoftObjectPath& ObjectPath : StartupObjects)
180   Объявляет — UObject* Object = GetValid(ObjectPath.TryLoad());
181   Если (!Object || Object->IsUnreachable())
183     Вызывает UE_LOGF(LogEditorUtilityBlueprint, Warning, "Could not load: %ls", *ObjectPath.ToString())
184     Переходит к следующей итерации — continue;
187   Вызывает TryRun(Object)
191 Если (IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked(); AssetRegistry.IsLoadingAssets())
194   Вызывает AssetRegistry.OnFilesLoaded().AddUObject(this, &UEditorUtilitySubsystem::HandleStartupAssets)
196 Иначе
198   Вызывает HandleStartupAssets()
```

<a id="sym-1013078"></a>

## UEditorUtilitySubsystem::HandleStartupAssets

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 202 · function

```
void UEditorUtilitySubsystem::HandleStartupAssets()
```

AST · строки 202–242

```
204 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
205 Вызывает check(!AssetRegistry.IsLoadingAssets())
209 Объявляет — FARFilter Filter;
210 Записывает в Filter.bRecursiveClasses значение true
211 Вызывает Filter.ClassPaths.Add(UBlueprintCore::StaticClass()->GetClassPathName())
212 Вызывает Filter.ClassPaths.Add(UBlueprintGeneratedClass::StaticClass()->GetClassPathName())
213 Вызывает Filter.TagsAndValues.Emplace(UE::EditorUtility::Private::RunOnStartupTagName, TEXT("True"))
215 Объявляет — TArray<FAssetData> StartupAssets;
216 Вызывает AssetRegistry.GetAssets(Filter, StartupAssets)
218 Перебор — for (const FAssetData& StartupAsset : StartupAssets)
220   Объявляет — const FString& AssetPath = FPackageName::LongPackageNameToFilename(StartupAsset.PackagePath.ToString());
221   Если (FPaths::IsUnderDirectory(AssetPath, FPaths::GameDevelopersDir()))
223     Если (!FPaths::IsUnderDirectory(AssetPath, FPaths::GameUserDeveloperDir()))
225       Переходит к следующей итерации — continue;
229   Объявляет — UObject* Object = StartupAsset.GetAsset();
230   Если (!Object || Object->IsUnreachable())
232     Вызывает UE_LOGF(LogEditorUtilityBlueprint, Warning, "Could not load: %ls", *StartupAsset.GetSoftObjectPath().ToString())
233     Переходит к следующей итерации — continue;
236   Вызывает TryRun(Object)
241 Вызывает AssetRegistry.OnAssetsAdded().AddUObject(this, &UEditorUtilitySubsystem::HandleDynamicStartupAssets)
```

<a id="sym-1013079"></a>

## UEditorUtilitySubsystem::HandleDynamicStartupAssets

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 244 · function

```
void UEditorUtilitySubsystem::HandleDynamicStartupAssets(TConstArrayView<FAssetData> InAssets)
```

AST · строки 244–265

```
246 Перебор — for (const FAssetData& Asset : InAssets)
248   Если (const UClass* AssetClass = Asset.GetClass(); AssetClass && (AssetClass->IsChildOf<UBlueprintCore>() || AssetClass->IsChildOf<UBlueprintGeneratedClass>()))
251     Если (bool bRunOnStartup = false; Asset.GetTagValue<bool>(UE::EditorUtility::Private::RunOnStartupTagName, bRunOnStartup) && bRunOnStartup)
254       Объявляет — UObject* Object = Asset.GetAsset();
255       Если (!Object || Object->IsUnreachable())
257         Вызывает UE_LOGF(LogEditorUtilityBlueprint, Warning, "Could not load: %ls", *Asset.GetSoftObjectPath().ToString())
258         Переходит к следующей итерации — continue;
261       Вызывает TryRun(Object)
```

<a id="sym-1013080"></a>

## UEditorUtilitySubsystem::OnBlueprintGeneratedClassUnloaded

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 267 · function

```
void UEditorUtilitySubsystem::OnBlueprintGeneratedClassUnloaded(UBlueprintGeneratedClass * BPGC)
```

AST · строки 267–287

```
269 Если (BPGC->IsChildOf<UEditorUtilityToolMenuEntry>())
272   Объявляет — TArray<UObject*> MenuInstanceObjects;
273   Вызывает GetObjectsOfClass(BPGC, MenuInstanceObjects, /*bIncludeDerivedClasses*/false, RF_NewerVersionExists, EInternalObjectFlags::Garbage)
275   Перебор — for (UObject* MenuInstanceObject : MenuInstanceObjects)
277     Объявляет — UEditorUtilityToolMenuEntry* MenuInstance = CastChecked<UEditorUtilityToolMenuEntry>(MenuInstanceObject);
278     Вызывает MenuInstance->UnregisterMenuEntry()
282 Вызывает ReleaseInstanceOfAsset(BPGC)
283 Если (BPGC->ClassGeneratedBy)
285   Вызывает ReleaseInstanceOfAsset(BPGC->ClassGeneratedBy)
```

<a id="sym-1013081"></a>

## UEditorUtilitySubsystem::TryRun

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 289 · function

```
bool UEditorUtilitySubsystem::TryRun(UObject * Asset)
```

AST · строки 289–326

```
291 Если (!Asset || !IsValidChecked(Asset) || Asset->IsUnreachable())
293   Вызывает UE_LOGF(LogEditorUtilityBlueprint, Warning, "Could not run: %ls", Asset ? *Asset->GetPathName() : TEXT("None"))
294   Возвращает false
297 Объявляет — UClass* ObjectClass = UE::EditorUtility::Private::GetRunnableClassForAsset(Asset);
298 Если (!ObjectClass)
300   Вызывает UE_LOGF(LogEditorUtilityBlueprint, Warning, "Missing class: %ls", *Asset->GetPathName())
301   Возвращает false
304 Если (ObjectClass->IsChildOf(AActor::StaticClass()))
306   Вызывает UE_LOGF(LogEditorUtilityBlueprint, Warning, "Could not run because functions on actors can only be called when spawned in a world: %ls", *Asset->GetPathName())
307   Возвращает false
310 Объявляет — UFunction* RunFunction = ObjectClass->FindFunctionByName(UE::EditorUtility::Private::RunFunctionName);
311 Если (RunFunction && RunFunction->ParmsSize == 0)
313   Объявляет — UObject* Instance = NewObject<UObject>(this, ObjectClass);
314   Вызывает ObjectInstances.Add(Asset, Instance)
316   Объявляет — FEditorScriptExecutionGuard ScriptGuard;
317   Вызывает Instance->ProcessEvent(RunFunction, nullptr)
318   Возвращает true
320 Иначе
322   Вызывает UE_LOGF(LogEditorUtilityBlueprint, Warning, "Missing 0 param function named 'Run': %ls", *Asset->GetPathName())
325 Возвращает false
```

<a id="sym-1013082"></a>

## UEditorUtilitySubsystem::TryRunClass

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 328 · function

```
bool UEditorUtilitySubsystem::TryRunClass(UClass * ObjectClass)
```

AST · строки 328–346

```
330 Объявляет — UFunction* RunFunction = ObjectClass->FindFunctionByName(UE::EditorUtility::Private::RunFunctionName);
331 Если (RunFunction && RunFunction->ParmsSize == 0)
333   Объявляет — UObject* Instance = NewObject<UObject>(this, ObjectClass);
334   Вызывает ObjectInstances.Add(ObjectClass, Instance)
336   Объявляет — FEditorScriptExecutionGuard ScriptGuard;
337   Вызывает Instance->ProcessEvent(RunFunction, nullptr)
338   Возвращает true
340 Иначе
342   Вызывает UE_LOGF(LogEditorUtilityBlueprint, Warning, "Missing 0 param function named 'Run': %ls", *ObjectClass->GetPathName())
345 Возвращает false
```

<a id="sym-1013083"></a>

## UEditorUtilitySubsystem::CanRun

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 348 · function

```
bool UEditorUtilitySubsystem::CanRun(UObject * Asset) const
```

AST · строки 348–362

```
350 Объявляет — UClass* ObjectClass = UE::EditorUtility::Private::GetRunnableClassForAsset(Asset);
351 Если (ObjectClass)
353   Если (ObjectClass->IsChildOf(AActor::StaticClass()))
355     Возвращает false
358   Возвращает true
361 Возвращает false
```

<a id="sym-1013084"></a>

## UEditorUtilitySubsystem::ReleaseInstanceOfAsset

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 364 · function

```
void UEditorUtilitySubsystem::ReleaseInstanceOfAsset(UObject * Asset)
```

Передаёт управление ObjectInstances.Remove с аргументами Asset. Сам вызов записан как отдельная инструкция.

AST · строки 364–367

```
366 Вызывает ObjectInstances.Remove(Asset)
```

<a id="sym-1013085"></a>

## UEditorUtilitySubsystem::SpawnAndRegisterTabAndGetID

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 369 · function

```
UEditorUtilityWidget * UEditorUtilitySubsystem::SpawnAndRegisterTabAndGetID(UEditorUtilityWidgetBlueprint * InBlueprint,FName & NewTabID)
```

AST · строки 369–376

```
371 Объявляет — FName TabID;
372 Вызывает RegisterTabAndGetID(InBlueprint, TabID)
373 Вызывает SpawnRegisteredTabByID(TabID)
374 Записывает в NewTabID значение TabID
375 Возвращает FindUtilityWidgetFromBlueprint(InBlueprint)
```

<a id="sym-1013086"></a>

## UEditorUtilitySubsystem::SpawnAndRegisterTab

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 378 · function

```
UEditorUtilityWidget * UEditorUtilitySubsystem::SpawnAndRegisterTab(class UEditorUtilityWidgetBlueprint * InBlueprint)
```

AST · строки 378–382

```
380 Объявляет — FName InTabID;
381 Возвращает SpawnAndRegisterTabAndGetID(InBlueprint, InTabID)
```

<a id="sym-1013087"></a>

## UEditorUtilitySubsystem::SpawnAndRegisterTabWithId

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 384 · function

```
UEditorUtilityWidget * UEditorUtilitySubsystem::SpawnAndRegisterTabWithId(class UEditorUtilityWidgetBlueprint * InBlueprint,FName InTabID)
```

AST · строки 384–389

```
386 Вызывает RegisterTabAndGetID(InBlueprint, InTabID)
387 Вызывает SpawnRegisteredTabByID(InTabID)
388 Возвращает FindUtilityWidgetFromBlueprint(InBlueprint)
```

<a id="sym-1013088"></a>

## UEditorUtilitySubsystem::RegisterTabAndGetID

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 391 · function

```
void UEditorUtilitySubsystem::RegisterTabAndGetID(class UEditorUtilityWidgetBlueprint * InBlueprint,FName & NewTabID)
```

AST · строки 391–438

```
393 Если (InBlueprint && !IsRunningCommandlet())
395   Объявляет — FName RegistrationName = GenerateNewTabID(InBlueprint, NewTabID);
396   Объявляет — FText DisplayName = InBlueprint->GetTabDisplayName();
397   Объявляет — IBlutilityModule& BlutilityModule = FModuleManager::GetModuleChecked<IBlutilityModule>("Blutility");
398   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
400   Если (TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager())
403     Если (InBlueprint->ShouldSpawnAsNomadTab())
405       Если (LevelEditorTabManager->HasTabSpawner(RegistrationName))
407         Вызывает LevelEditorTabManager->UnregisterTabSpawner(RegistrationName)
410       Если (!FGlobalTabmanager::Get()->HasTabSpawner(RegistrationName))
412         Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(RegistrationName, FOnSpawnTab::CreateUObject(InBlueprint, &UEditorUtilityWidgetBlueprint::SpawnEditorUITab)) .SetDisplayName(DisplayName) .SetGroup(BlutilityModule.GetMenuGroup().ToSharedRef())
415         Вызывает InBlueprint->SetRegistrationName(RegistrationName)
418     Иначе
420       Если (FGlobalTabmanager::Get()->HasTabSpawner(RegistrationName))
422         Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(RegistrationName)
425       Если (!LevelEditorTabManager->HasTabSpawner(RegistrationName))
427         Вызывает LevelEditorTabManager->RegisterTabSpawner(RegistrationName, FOnSpawnTab::CreateUObject(InBlueprint, &UEditorUtilityWidgetBlueprint::SpawnEditorUITab)) .SetDisplayName(DisplayName) .SetGroup(BlutilityModule.GetMenuGroup().ToSharedRef())
430         Вызывает InBlueprint->SetRegistrationName(RegistrationName)
434     Вызывает RegisteredTabs.Add(RegistrationName, InBlueprint)
435     Записывает в NewTabID значение RegistrationName
```

<a id="sym-1013089"></a>

## UEditorUtilitySubsystem::SpawnAndRegisterTabAndGetIDGeneratedClass

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 440 · function

```
UEditorUtilityWidget * UEditorUtilitySubsystem::SpawnAndRegisterTabAndGetIDGeneratedClass(UWidgetBlueprintGeneratedClass * InGeneratedWidgetBlueprint,FName & NewTabID)
```

AST · строки 440–459

```
442 Объявляет — FName TabID;
443 Вызывает RegisterTabAndGetIDGeneratedClass(InGeneratedWidgetBlueprint, TabID)
444 Вызывает SpawnRegisteredTabByID(TabID)
445 Записывает в NewTabID значение TabID
447 Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
448 Если (TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager())
450   Если (TSharedPtr<SDockTab> FoundTab = LevelEditorTabManager->FindExistingLiveTab(NewTabID))
452     Если (UEditorUtilityWidget **CreatedUMGWidget = SpawnedFromGeneratedClassTabs.Find(FoundTab.ToSharedRef()))
454       Возвращает *CreatedUMGWidget
458 Возвращает nullptr
```

<a id="sym-1013090"></a>

## UEditorUtilitySubsystem::SpawnAndRegisterTabGeneratedClass

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 461 · function

```
UEditorUtilityWidget * UEditorUtilitySubsystem::SpawnAndRegisterTabGeneratedClass(UWidgetBlueprintGeneratedClass * InGeneratedWidgetBlueprint)
```

AST · строки 461–465

```
463 Объявляет — FName InTabID;
464 Возвращает SpawnAndRegisterTabAndGetIDGeneratedClass(InGeneratedWidgetBlueprint, InTabID)
```

<a id="sym-1013091"></a>

## UEditorUtilitySubsystem::SpawnAndRegisterTabWithIdGeneratedClass

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 467 · function

```
UEditorUtilityWidget * UEditorUtilitySubsystem::SpawnAndRegisterTabWithIdGeneratedClass(UWidgetBlueprintGeneratedClass * InGeneratedWidgetBlueprint,FName InTabID)
```

Возвращает результат SpawnAndRegisterTabAndGetIDGeneratedClass с аргументами InGeneratedWidgetBlueprint, InTabID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 467–470

```
469 Возвращает SpawnAndRegisterTabAndGetIDGeneratedClass(InGeneratedWidgetBlueprint, InTabID)
```

<a id="sym-1013092"></a>

## UEditorUtilitySubsystem::ExtendTabContextMenu

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 472 · function

```
void UEditorUtilitySubsystem::ExtendTabContextMenu(FMenuBuilder & InMenuBuilder,FName InTabId)
```

AST · строки 472–487

```
474 Вызывает InMenuBuilder.BeginSection("DockingTabAssetOptions", LOCTEXT("AssetTabSection", "Assets"))
476 Вызывает InMenuBuilder.AddMenuEntry( LOCTEXT("BrowseAssetInContentBrowser", "Browse to Asset"), LOCTEXT("BrowseAssetInContentBrowserTooltip", "Browse to asset in content browser"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.BrowseContent"), FUIAction( FExecuteAction::CreateUObject(this, &UEditorUtilitySubsystem::OnBrowseAssetInContentBrowser, InTabId), FCanExecuteAction::CreateUObject(this, &UEditorUtilitySubsystem::OnCanBrowseAssetInContentBrowser, InTabId) ) )
486 Вызывает InMenuBuilder.EndSection()
```

<a id="sym-1013093"></a>

## UEditorUtilitySubsystem::OnBrowseAssetInContentBrowser

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 489 · function

```
void UEditorUtilitySubsystem::OnBrowseAssetInContentBrowser(FName InTabId)
```

AST · строки 489–502

```
491 Объявляет — UEditorUtilityWidgetBlueprint** UtilityWidget = RegisteredTabs.Find(InTabId);
492 Если (UtilityWidget == nullptr || (*UtilityWidget) == nullptr)
494   Завершает вызов без значения
497 Если (const FContentBrowserModule* ContentBrowserModule = FModuleManager::GetModulePtr<FContentBrowserModule>("ContentBrowser"))
499   Объявляет — const TArray<UObject*> Assets {*UtilityWidget};
500   Вызывает ContentBrowserModule->Get().SyncBrowserToAssets(Assets)
```

<a id="sym-1013094"></a>

## UEditorUtilitySubsystem::OnCanBrowseAssetInContentBrowser

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 504 · function

```
bool UEditorUtilitySubsystem::OnCanBrowseAssetInContentBrowser(FName InTabId)
```

AST · строки 504–508

```
506 Объявляет — UEditorUtilityWidgetBlueprint** UtilityWidget = RegisteredTabs.Find(InTabId);
507 Возвращает UtilityWidget != nullptr && (*UtilityWidget) != nullptr
```

<a id="sym-1013095"></a>

## UEditorUtilitySubsystem::RegisterTabAndGetIDGeneratedClass

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 510 · function

```
void UEditorUtilitySubsystem::RegisterTabAndGetIDGeneratedClass(UWidgetBlueprintGeneratedClass * InGeneratedWidgetBlueprint,FName & NewTabID)
```

AST · строки 510–542

```
512 Если (InGeneratedWidgetBlueprint && !IsRunningCommandlet())
514   Объявляет — FName RegistrationName = GenerateNewTabID(InGeneratedWidgetBlueprint, NewTabID);
515   Объявляет — FText DisplayName;
516   Объявляет — const UEditorUtilityWidget* EditorUtilityWidget = InGeneratedWidgetBlueprint->GetDefaultObject<UEditorUtilityWidget>();
518   Если (EditorUtilityWidget && !EditorUtilityWidget->GetTabDisplayName().IsEmpty())
520     Записывает в DisplayName значение EditorUtilityWidget->GetTabDisplayName()
522   Иначе
524     Записывает в DisplayName значение FText::FromString(FName::NameToDisplayString(InGeneratedWidgetBlueprint->GetName(), false))
527   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
528   Если (TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager())
530     Если (!LevelEditorTabManager->HasTabSpawner(RegistrationName))
532       Объявляет — IBlutilityModule* BlutilityModule = FModuleManager::GetModulePtr<IBlutilityModule>("Blutility");
533       Вызывает LevelEditorTabManager->RegisterTabSpawner(RegistrationName, FOnSpawnTab::CreateUObject(this, &UEditorUtilitySubsystem::SpawnEditorUITabFromGeneratedClass, InGeneratedWidgetBlueprint)) .SetDisplayName(DisplayName) .SetGroup(BlutilityModule->GetMenuGroup().ToSharedRef())
538     Вызывает RegisteredTabsByGeneratedClass.Add(RegistrationName, InGeneratedWidgetBlueprint)
539     Записывает в NewTabID значение RegistrationName
```

<a id="sym-1013096"></a>

## UEditorUtilitySubsystem::SpawnRegisteredTabByID

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 544 · function

```
bool UEditorUtilitySubsystem::SpawnRegisteredTabByID(FName NewTabID)
```

AST · строки 544–573

```
546 Если (!IsRunningCommandlet())
548   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
549   Если (TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager())
553     Если (TSharedPtr<SDockTab> NewDockTab = LevelEditorTabManager->TryInvokeTab(NewTabID))
555       Вызывает NewDockTab->SetEnabled(FSlateApplication::Get().GetNormalExecutionAttribute())
556       Объявляет — IBlutilityModule* BlutilityModule = FModuleManager::GetModulePtr<IBlutilityModule>("Blutility");
557       Объявляет — UEditorUtilityWidgetBlueprint** WidgetToSpawn = RegisteredTabs.Find(NewTabID);
558       Если (WidgetToSpawn)
560         Вызывает check(*WidgetToSpawn)
561         Вызывает NewDockTab->SetOnExtendContextMenu(SDockTab::FExtendContextMenu::CreateUObject(this, &UEditorUtilitySubsystem::ExtendTabContextMenu, NewTabID))
562         Вызывает BlutilityModule->AddLoadedScriptUI(*WidgetToSpawn)
563         Возвращает true
566     Иначе
568       Вызывает UE_LOGF(LogEditorUtilityBlueprint, Error, "TryInvokeTab failed with TabId: %ls", *NewTabID.ToString())
572 Возвращает false
```

<a id="sym-1013097"></a>

## UEditorUtilitySubsystem::DoesTabExist

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 575 · function

```
bool UEditorUtilitySubsystem::DoesTabExist(FName NewTabID)
```

AST · строки 575–596

```
577 Если (!IsRunningCommandlet())
579   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
580   Если (TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager())
582     Объявляет — TSharedPtr<SDockTab> FoundTab = LevelEditorTabManager->FindExistingLiveTab(NewTabID);
583     Если (FoundTab)
585       Возвращает true
589   Если (TSharedPtr<SDockTab> FoundNomadTab = FGlobalTabmanager::Get()->FindExistingLiveTab(NewTabID))
591     Возвращает true
595 Возвращает false
```

<a id="sym-1013098"></a>

## UEditorUtilitySubsystem::CloseTabByID

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 598 · function

```
bool UEditorUtilitySubsystem::CloseTabByID(FName NewTabID)
```

AST · строки 598–621

```
600 Если (!IsRunningCommandlet())
602   Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
603   Если (TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager())
605     Объявляет — TSharedPtr<SDockTab> FoundTab = LevelEditorTabManager->FindExistingLiveTab(NewTabID);
606     Если (FoundTab)
608       Вызывает FoundTab->RequestCloseTab()
609       Возвращает true
613   Если (TSharedPtr<SDockTab> FoundNomadTab = FGlobalTabmanager::Get()->FindExistingLiveTab(NewTabID))
615     Вызывает FoundNomadTab->RequestCloseTab()
616     Возвращает true
620 Возвращает false
```

<a id="sym-1013099"></a>

## UEditorUtilitySubsystem::UnregisterTabByID

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 623 · function

```
bool UEditorUtilitySubsystem::UnregisterTabByID(FName TabID)
```

AST · строки 623–660

```
625 Если (!IsRunningCommandlet())
627   Объявляет — const FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(TEXT("LevelEditor"));
628   Объявляет — const TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule.GetLevelEditorTabManager();
629   Объявляет — TSharedPtr<SDockTab> FoundTab = LevelEditorTabManager->FindExistingLiveTab(TabID);
631   Если (!FoundTab)
633     Записывает в FoundTab значение FGlobalTabmanager::Get()->FindExistingLiveTab(TabID)
636   Если (FoundTab)
638     Вызывает FoundTab->RequestCloseTab()
641   Если (RegisteredTabs.Contains(TabID))
643     Вызывает RegisteredTabs.Remove(TabID)
645     Если (LevelEditorTabManager->HasTabSpawner(TabID))
647       Вызывает LevelEditorTabManager->UnregisterTabSpawner(TabID)
650     Если (FGlobalTabmanager::Get()->HasTabSpawner(TabID))
652       Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(TabID)
655     Возвращает true
659 Возвращает false
```

<a id="sym-1013100"></a>

## UEditorUtilitySubsystem::FindUtilityWidgetFromBlueprint

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 662 · function

```
UEditorUtilityWidget * UEditorUtilitySubsystem::FindUtilityWidgetFromBlueprint(class UEditorUtilityWidgetBlueprint * InBlueprint)
```

AST · строки 662–671

```
664 Если (!IsValid(InBlueprint))
666   Вызывает UE_LOGF(LogEditorUtilityBlueprint, Error, "Found Invalid Blueprint in FindUtilityWidgetFromBlueprint")
667   Возвращает nullptr
670 Возвращает InBlueprint->GetCreatedWidget()
```

<a id="sym-1013101"></a>

## UEditorUtilitySubsystem::GetTabIDFromBlueprint

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 673 · function

```
FName UEditorUtilitySubsystem::GetTabIDFromBlueprint(class UEditorUtilityWidgetBlueprint * InBlueprint)
```

AST · строки 673–682

```
675 Если (!IsValid(InBlueprint))
677   Вызывает UE_LOGF(LogEditorUtilityBlueprint, Error, "Found Invalid Blueprint in GetTabIDFromBlueprint")
678   Возвращает NAME_None
681 Возвращает InBlueprint->GetRegistrationName()
```

<a id="sym-1013102"></a>

## UEditorUtilitySubsystem::Tick

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 684 · function

```
bool UEditorUtilitySubsystem::Tick(float DeltaTime)
```

AST · строки 684–705

```
686 Объявляет — UEditorUtilityTask* CurrentOrParentTask = GetActiveTask();
687 Объявляет — TArray<TObjectPtr<UEditorUtilityTask>>* PendingChildTasks = PendingTasks.Find(CurrentOrParentTask);
688 Если (PendingChildTasks && PendingChildTasks->Num())
690   Объявляет — UEditorUtilityTask* PendingChildTask = (*PendingChildTasks)[0];
691   Вызывает PendingChildTasks->RemoveAt(0)
693   Вызывает StartTask(PendingChildTask)
699 Если (GetActiveTask() && GetActiveTask()->WasCancelRequested())
701   Вызывает GetActiveTask()->RequestCancel()
704 Возвращает true
```

<a id="sym-1013103"></a>

## UEditorUtilitySubsystem::StartTask

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 707 · function

```
void UEditorUtilitySubsystem::StartTask(UEditorUtilityTask * Task)
```

AST · строки 707–720

```
709 Если (!Task)
711   Завершает вызов без значения
714 Вызывает ActiveTaskStack.Add(Task)
716 Вызывает UE_LOGF(LogEditorUtilityBlueprint, Log, "Running task %ls", *GetPathNameSafe(Task))
719 Вызывает Task->StartExecutingTask()
```

<a id="sym-1013104"></a>

## UEditorUtilitySubsystem::RunTaskCommand

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 722 · function

```
void UEditorUtilitySubsystem::RunTaskCommand(const TArray<FString> & Params,UWorld * InWorld,FOutputDevice & Ar)
```

AST · строки 722–752

```
724 Если (Params.Num() >= 1)
726   Объявляет — FString TaskName = Params[0];
727   Если (UClass* FoundClass = FindClassByName(TaskName))
729     Если (!FoundClass->IsChildOf<UEditorUtilityTask>())
731       Вызывает UE_LOGF(LogEditorUtilityBlueprint, Error, "Found Task: %ls, but it's not a subclass of 'EditorUtilityTask'.", *FoundClass->GetName())
732       Завершает вызов без значения
735     Вызывает UE_LOGF(LogEditorUtilityBlueprint, Log, "Running task %ls", *FoundClass->GetPathName())
737     Объявляет — UEditorUtilityTask* NewTask = NewObject<UEditorUtilityTask>(this, FoundClass);
741     Вызывает RegisterAndExecuteTask(NewTask)
743   Иначе
745     Вызывает UE_LOGF(LogEditorUtilityBlueprint, Error, "Unable to find task named %ls.", *TaskName)
748 Иначе
750   Вызывает UE_LOGF(LogEditorUtilityBlueprint, Error, "No task specified.  RunTask <Name of Task>")
```

<a id="sym-1013105"></a>

## UEditorUtilitySubsystem::CancelAllTasksCommand

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 754 · function

```
void UEditorUtilitySubsystem::CancelAllTasksCommand(const TArray<FString> & Params,UWorld * InWorld,FOutputDevice & Ar)
```

AST · строки 754–762

```
756 Вызывает PendingTasks.Reset()
758 Перебор — for (UEditorUtilityTask* ActiveTask : ActiveTaskStack)
760   Вызывает ActiveTask->RequestCancel()
```

<a id="sym-1013106"></a>

## UEditorUtilitySubsystem::RegisterAndExecuteTask

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 764 · function

```
void UEditorUtilitySubsystem::RegisterAndExecuteTask(UEditorUtilityTask * NewTask,UEditorUtilityTask * OptionalParentTask)
```

AST · строки 764–788

```
766 Если (NewTask != nullptr)
769   Вызывает ensureAlwaysMsgf(NewTask->MyTaskManager == nullptr, TEXT("RegisterAndExecuteTask(this=%s, task=%s) - Passed in task is already registered to %s"), *GetPathName(), *NewTask->GetPathName(), *GetPathNameSafe(NewTask->MyTaskManager))
770   Если (NewTask->MyTaskManager != nullptr)
772     Вызывает NewTask->MyTaskManager->RemoveTaskFromActiveList(NewTask)
776   Вызывает check(!(PendingTasks.Contains(NewTask) || ActiveTaskStack.Contains(NewTask)))
777   Перебор — for (auto& KVP : PendingTasks)
779     Вызывает check(!KVP.Value.Contains(NewTask))
781   Записывает в NewTask->MyTaskManager значение this
782   Записывает в NewTask->MyParentTask значение OptionalParentTask
785   Объявляет — TArray<TObjectPtr<UEditorUtilityTask>>& PendingChildTasks = PendingTasks.FindOrAdd(OptionalParentTask);
786   Вызывает PendingChildTasks.Add(NewTask)
```

<a id="sym-1013107"></a>

## UEditorUtilitySubsystem::RemoveTaskFromActiveList

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 790 · function

```
void UEditorUtilitySubsystem::RemoveTaskFromActiveList(UEditorUtilityTask * Task)
```

AST · строки 790–810

```
792 Если (Task != nullptr)
794   Если (ensure(Task->MyTaskManager == this))
796     Вызывает PendingTasks.Remove(Task)
797     Вызывает ActiveTaskStack.Remove(Task)
800     Перебор — for (auto& KVP : PendingTasks)
802       Вызывает KVP.Value.Remove(Task)
805     Записывает в Task->MyTaskManager значение nullptr
807     Вызывает UE_LOGF(LogEditorUtilityBlueprint, Log, "Task %ls removed", *GetPathNameSafe(Task))
```

<a id="sym-1013108"></a>

## UEditorUtilitySubsystem::RegisterReferencedObject

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 812 · function

```
void UEditorUtilitySubsystem::RegisterReferencedObject(UObject * ObjectToReference)
```

Передаёт управление ReferencedObjects.Add с аргументами ObjectToReference. Сам вызов записан как отдельная инструкция.

AST · строки 812–815

```
814 Вызывает ReferencedObjects.Add(ObjectToReference)
```

<a id="sym-1013109"></a>

## UEditorUtilitySubsystem::UnregisterReferencedObject

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 817 · function

```
void UEditorUtilitySubsystem::UnregisterReferencedObject(UObject * ObjectToReference)
```

Передаёт управление ReferencedObjects.Remove с аргументами ObjectToReference. Сам вызов записан как отдельная инструкция.

AST · строки 817–820

```
819 Вызывает ReferencedObjects.Remove(ObjectToReference)
```

<a id="sym-1013110"></a>

## UEditorUtilitySubsystem::FindClassByName

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 822 · function

```
UClass * UEditorUtilitySubsystem::FindClassByName(const FString & RawTargetName)
```

AST · строки 822–869

```
824 Объявляет — FString TargetName = RawTargetName;
827 Объявляет — bool bIsValidClassName = true;
828 Если (TargetName.IsEmpty() || TargetName.Contains(TEXT(" ")))
830   Записывает в bIsValidClassName значение false
832 Иначе
832   Если (!FPackageName::IsShortPackageName(TargetName))
834     Если (TargetName.Contains(TEXT(".")))
837       Записывает в TargetName значение FPackageName::ExportTextPathToObjectPath(TargetName)
839       Объявляет — FString PackageName;
840       Объявляет — FString ObjectName;
841       Вызывает TargetName.Split(TEXT("."), &PackageName, &ObjectName)
843       Объявляет — const bool bIncludeReadOnlyRoots = true;
844       Объявляет — FText Reason;
845       Если (!FPackageName::IsValidLongPackageName(PackageName, bIncludeReadOnlyRoots, &Reason))
847         Записывает в bIsValidClassName значение false
850     Иначе
852       Записывает в bIsValidClassName значение false
856 Объявляет — UClass* ResultClass = nullptr;
857 Если (bIsValidClassName)
859   Записывает в ResultClass значение UClass::TryFindTypeSlow<UClass>(TargetName)
863 Если (ResultClass == nullptr)
865   Записывает в ResultClass значение FindBlueprintClass(TargetName)
868 Возвращает ResultClass
```

<a id="sym-1013111"></a>

## UEditorUtilitySubsystem::FindBlueprintClass

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 871 · function

```
UClass * UEditorUtilitySubsystem::FindBlueprintClass(const FString & TargetName)
```

AST · строки 871–902

```
873 Объявляет — IAssetRegistry& AssetRegistry = IAssetRegistry::GetChecked();
874 Если (AssetRegistry.IsLoadingAssets())
876   Вызывает AssetRegistry.SearchAllAssets(true)
879 Объявляет — FARFilter Filter;
880 Записывает в Filter.bRecursiveClasses значение true
881 Вызывает Filter.ClassPaths.Add(UBlueprintCore::StaticClass()->GetClassPathName())
882 Вызывает Filter.ClassPaths.Add(UBlueprintGeneratedClass::StaticClass()->GetClassPathName())
886 Объявляет — UClass* FoundClass = nullptr;
887 Вызывает AssetRegistry.EnumerateAssets(Filter, [&FoundClass, TargetName](const FAssetData& AssetData) { if ((AssetData.AssetName.ToString() == TargetName) || (AssetData.GetObjectPathString() == TargetName)) { if (UObject* Asset = AssetData.GetAsset()) { FoundClass = UE::EditorUtility::Private::GetRunnableClassForAsset(Asset); return false; } } return true; }, UE::AssetRegistry::EEnumerateAssetsFlags::AllowUnfilteredArAssets)
901 Возвращает FoundClass
```

<a id="sym-1013112"></a>

## UEditorUtilitySubsystem::FindBlueprintClass::__anon016668110102

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 888 · function

```
UEditorUtilitySubsystem::FindBlueprintClass::__anon016668110102(const FAssetData& AssetData)
```

Лямбда AST · строки 888–899

```
887 Захват лямбды — [&FoundClass, TargetName]
889 Если ((AssetData.AssetName.ToString() == TargetName) || (AssetData.GetObjectPathString() == TargetName))
891   Если (UObject* Asset = AssetData.GetAsset())
893     Записывает в FoundClass значение UE::EditorUtility::Private::GetRunnableClassForAsset(Asset)
894     Возвращает false
898 Возвращает true
```

<a id="sym-1013113"></a>

## UEditorUtilitySubsystem::HandleOnBeginPIE

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 904 · function

```
void UEditorUtilitySubsystem::HandleOnBeginPIE(const bool bIsSimulating)
```

Передаёт управление OnBeginPIE.Broadcast с аргументами bIsSimulating. Сам вызов записан как отдельная инструкция.

AST · строки 904–907

```
906 Вызывает OnBeginPIE.Broadcast(bIsSimulating)
```

<a id="sym-1013114"></a>

## UEditorUtilitySubsystem::HandleOnEndPIE

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 909 · function

```
void UEditorUtilitySubsystem::HandleOnEndPIE(const bool bIsSimulating)
```

Передаёт управление OnEndPIE.Broadcast с аргументами bIsSimulating. Сам вызов записан как отдельная инструкция.

AST · строки 909–912

```
911 Вызывает OnEndPIE.Broadcast(bIsSimulating)
```

<a id="sym-1013115"></a>

## UEditorUtilitySubsystem::SpawnEditorUITabFromGeneratedClass

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 914 · function

```
TSharedRef<SDockTab> UEditorUtilitySubsystem::SpawnEditorUITabFromGeneratedClass(const FSpawnTabArgs & SpawnTabArgs,UWidgetBlueprintGeneratedClass * InGeneratedWidgetBlueprint)
```

AST · строки 914–962

```
916 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab) .IsEnabled(FSlateApplication::Get().GetNormalExecutionAttribute());
918 Объявляет — UEditorUtilityWidget* CreatedUMGWidget = nullptr;
920 Объявляет — auto CreateUtilityWidgetFromGeneratedClass = [&CreatedUMGWidget, &SpawnTabArgs](UWidgetBlueprintGeneratedClass* InGeneratedWidgetBlueprint) { TSharedRef<SWidget> TabWidget = SNullWidget::NullWidget; UClass* BlueprintClass = InGeneratedWidgetBlueprint; TSubclassOf<UEditorUtilityWidget> WidgetClass = BlueprintClass; if (UWorld* World = GEditor->GetEditorWorldContext().World()) { CreatedUMGWidget = CreateWidget<UEditorUtilityWidget>(World, WidgetClass); if (CreatedUMGWidget) { // Editor Utility is flagged as transient to prevent from dirty the World it's created in when a property added to the Utility Widget is changed
				// Also need to recursively mark nested utility widgets as transient to prevent them from dirtying the world (since they'll be created via CreateWidget and not CreateUtilityWidget) UEditorUtilityWidgetBlueprint::MarkTransientRecursive(CreatedUMGWidget); } } if (CreatedUMGWidget) { TabWidget = SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) [ CreatedUMGWidget->TakeWidget() ]; if (UEditorUtilityWidgetBlueprint* WidgetBlueprint = Cast<UEditorUtilityWidgetBlueprint>(InGeneratedWidgetBlueprint->ClassGeneratedBy)) { WidgetBlueprint->SetRegistrationName(SpawnTabArgs.GetTabId().TabType); } } return TabWidget; };
955 Объявляет — TSharedRef<SWidget> TabWidget = CreateUtilityWidgetFromGeneratedClass(InGeneratedWidgetBlueprint);
956 Вызывает SpawnedTab->SetContent(TabWidget)
958 Вызывает SpawnedTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateUObject(this, &UEditorUtilitySubsystem::OnSpawnedFromGeneratedClassTabClosed))
959 Вызывает SpawnedFromGeneratedClassTabs.Add(SpawnedTab, CreatedUMGWidget)
961 Возвращает SpawnedTab
```

<a id="sym-1013116"></a>

## UEditorUtilitySubsystem::SpawnEditorUITabFromGeneratedClass::__anon016668110202

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 921 · function

```
UEditorUtilitySubsystem::SpawnEditorUITabFromGeneratedClass::__anon016668110202(UWidgetBlueprintGeneratedClass* InGeneratedWidgetBlueprint)
```

Лямбда AST · строки 921–953

```
920 Захват лямбды — [&CreatedUMGWidget, &SpawnTabArgs]
922 Объявляет — TSharedRef<SWidget> TabWidget = SNullWidget::NullWidget;
924 Объявляет — UClass* BlueprintClass = InGeneratedWidgetBlueprint;
925 Объявляет — TSubclassOf<UEditorUtilityWidget> WidgetClass = BlueprintClass;
927 Если (UWorld* World = GEditor->GetEditorWorldContext().World())
929   Записывает в CreatedUMGWidget значение CreateWidget<UEditorUtilityWidget>(World, WidgetClass)
930   Если (CreatedUMGWidget)
934     Вызывает UEditorUtilityWidgetBlueprint::MarkTransientRecursive(CreatedUMGWidget)
938 Если (CreatedUMGWidget)
940   Записывает в TabWidget значение SNew(SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Fill) [ CreatedUMGWidget->TakeWidget() ]
947   Если (UEditorUtilityWidgetBlueprint* WidgetBlueprint = Cast<UEditorUtilityWidgetBlueprint>(InGeneratedWidgetBlueprint->ClassGeneratedBy))
949     Вызывает WidgetBlueprint->SetRegistrationName(SpawnTabArgs.GetTabId().TabType)
952 Возвращает TabWidget
```

<a id="sym-1013117"></a>

## UEditorUtilitySubsystem::OnSpawnedFromGeneratedClassTabClosed

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 964 · function

```
void UEditorUtilitySubsystem::OnSpawnedFromGeneratedClassTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 964–972

```
966 Если (UEditorUtilityWidget** Widget = SpawnedFromGeneratedClassTabs.Find(TabBeingClosed))
968   Вызывает (*Widget)->Rename(nullptr, GetTransientPackage())
971 Вызывает SpawnedFromGeneratedClassTabs.Remove(TabBeingClosed)
```

<a id="sym-1013118"></a>

## UEditorUtilitySubsystem::OnMapChanged

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 974 · function

```
void UEditorUtilitySubsystem::OnMapChanged(UWorld * World,EMapChangeType MapChangeType)
```

AST · строки 974–992

```
976 Если (MapChangeType != EMapChangeType::SaveMap)
979   Перебор — for (TPair<TSharedRef<SDockTab>, UEditorUtilityWidget*> SpawnedFromGeneratedClassTab : SpawnedFromGeneratedClassTabs)
981     Объявляет — TSharedRef<SDockTab> CreatedTab = SpawnedFromGeneratedClassTab.Key;
982     Объявляет — UEditorUtilityWidget* CreatedUMGWidget = SpawnedFromGeneratedClassTab.Value;
983     Если (CreatedUMGWidget && World == CreatedUMGWidget->GetWorld())
985       Вызывает CreatedTab->SetContent(SNullWidget::NullWidget)
987       Вызывает CreatedUMGWidget->Rename(nullptr, GetTransientPackage())
990   Вызывает SpawnedFromGeneratedClassTabs.Empty()
```

<a id="sym-1013119"></a>

## UEditorUtilitySubsystem::GenerateNewTabID

Source/Editor/Blutility/Private/EditorUtilitySubsystem.cpp, строка 994 · function

```
FName UEditorUtilitySubsystem::GenerateNewTabID(const UObject * WidgetObject,const FName & OptionalPostfix)
```

AST · строки 994–998

```
996 Объявляет — static const FString DefaultPostfix = "_ActiveTab";
997 Возвращает OptionalPostfix.IsNone() ? FName(*(WidgetObject->GetPathName() + DefaultPostfix)) : FName(*(WidgetObject->GetPathName() + OptionalPostfix.ToString()))
```

<a id="sym-1013120"></a>

## UEditorUtilityTask::UEditorUtilityTask

Source/Editor/Blutility/Private/EditorUtilityTask.cpp, строка 30 · function

```
UEditorUtilityTask::UEditorUtilityTask()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-1013121"></a>

## UEditorUtilityTask::Run

Source/Editor/Blutility/Private/EditorUtilityTask.cpp, строка 34 · function

```
void UEditorUtilityTask::Run()
```

AST · строки 34–38

```
36 Объявляет — UEditorUtilitySubsystem* EditorUtilitySubsystem = GEditor->GetEditorSubsystem<UEditorUtilitySubsystem>();
37 Вызывает EditorUtilitySubsystem->RegisterAndExecuteTask(this, nullptr)
```

<a id="sym-1013122"></a>

## UEditorUtilityTask::GetWorld

Source/Editor/Blutility/Private/EditorUtilityTask.cpp, строка 40 · function

```
UWorld * UEditorUtilityTask::GetWorld() const
```

AST · строки 40–49

```
42 Если (HasAllFlags(RF_ClassDefaultObject))
45   Возвращает nullptr
48 Возвращает GEditor ? GEditor->GetEditorWorldContext(false).World() : nullptr
```

<a id="sym-1013123"></a>

## UEditorUtilityTask::StartExecutingTask

Source/Editor/Blutility/Private/EditorUtilityTask.cpp, строка 51 · function

```
void UEditorUtilityTask::StartExecutingTask()
```

AST · строки 51–60

```
53 Записывает в Cached_GIsRunningUnattendedScript значение GIsRunningUnattendedScript
54 Записывает в GIsRunningUnattendedScript значение true
56 Вызывает CreateNotification()
58 Вызывает BeginExecution()
59 Вызывает ReceiveBeginExecution()
```

<a id="sym-1013124"></a>

## UEditorUtilityTask::FinishExecutingTask

Source/Editor/Blutility/Private/EditorUtilityTask.cpp, строка 62 · function

```
void UEditorUtilityTask::FinishExecutingTask(const bool bSuccess)
```

AST · строки 62–81

```
64 Вызывает SetTaskNotificationText(LOCTEXT("TaskComplete", "Complete"))
66 Если (ensure(MyTaskManager))
68   Вызывает MyTaskManager->RemoveTaskFromActiveList(this)
71 Если (TaskNotification.IsValid())
73   Вызывает TaskNotification->SetComplete(bSuccess)
74   Вызывает TaskNotification.Reset()
77 Записывает в GIsRunningUnattendedScript значение Cached_GIsRunningUnattendedScript
80 Вызывает OnFinished.Broadcast(this)
```

<a id="sym-1013125"></a>

## UEditorUtilityTask::GetTaskTitle

Source/Editor/Blutility/Private/EditorUtilityTask.cpp, строка 83 · function

```
FText UEditorUtilityTask::GetTaskTitle() const
```

AST · строки 83–86

```
85 Возвращает GetClass()->GetDisplayNameText()
```

<a id="sym-1013126"></a>

## UEditorUtilityTask::CreateNotification

Source/Editor/Blutility/Private/EditorUtilityTask.cpp, строка 88 · function

```
void UEditorUtilityTask::CreateNotification()
```

AST · строки 88–105

```
90 Объявляет — FText TaskTitle = GetTaskTitleOverride();
91 Если (TaskTitle.IsEmpty())
93   Записывает в TaskTitle значение GetTaskTitle()
95 Если (TaskTitle.IsEmpty())
97   Записывает в TaskTitle значение GetClass()->GetDisplayNameText()
100 Объявляет — FAsyncTaskNotificationConfig NotificationConfig;
101 Записывает в NotificationConfig.TitleText значение FText::Format(LOCTEXT("NotificationEditorUtilityTaskTitle", "Task {0}"), TaskTitle)
102 Записывает в NotificationConfig.ProgressText значение LOCTEXT("Running", "Running")
103 Записывает в NotificationConfig.bCanCancel значение true
104 Записывает в TaskNotification значение MakeUnique<FAsyncTaskNotification>(NotificationConfig)
```

<a id="sym-1013127"></a>

## UEditorUtilityTask::RequestCancel

Source/Editor/Blutility/Private/EditorUtilityTask.cpp, строка 107 · function

```
void UEditorUtilityTask::RequestCancel()
```

AST · строки 107–120

```
109 Если (!bCancelRequested)
111   Записывает в bCancelRequested значение true
113   Вызывает SetTaskNotificationText(LOCTEXT("TaskCanceling", "Canceling"))
115   Вызывает CancelRequested()
116   Вызывает ReceiveCancelRequested()
118   Вызывает FinishExecutingTask()
```

<a id="sym-1013128"></a>

## UEditorUtilityTask::WasCancelRequested

Source/Editor/Blutility/Private/EditorUtilityTask.cpp, строка 122 · function

```
bool UEditorUtilityTask::WasCancelRequested() const
```

AST · строки 122–133

```
124 Если (TaskNotification.IsValid())
126   Если (TaskNotification->GetPromptAction() == EAsyncTaskNotificationPromptAction::Cancel)
128     Возвращает true
132 Возвращает bCancelRequested
```

<a id="sym-1013129"></a>

## UEditorUtilityTask::SetTaskNotificationText

Source/Editor/Blutility/Private/EditorUtilityTask.cpp, строка 135 · function

```
void UEditorUtilityTask::SetTaskNotificationText(const FText & Text)
```

AST · строки 135–143

```
137 Вызывает UE_LOGF(LogEditorUtilityBlueprint, Log, "%ls: %ls", *GetPathNameSafe(this), *Text.ToString())
139 Если (TaskNotification.IsValid())
141   Вызывает TaskNotification->SetProgressText(Text)
```

<a id="sym-1013130"></a>

## UEditorUtilityWidget::FindChildWidgetByName

Source/Editor/Blutility/Private/EditorUtilityWidget.cpp, строка 17 · function

```
UWidget * UEditorUtilityWidget::FindChildWidgetByName(FName WidgetName) const
```

AST · строки 17–25

```
19 Если (WidgetTree)
21   Возвращает WidgetTree->FindWidget(WidgetName)
24 Возвращает nullptr
```

<a id="sym-1013131"></a>

## UEditorUtilityWidget::ExecuteDefaultAction

Source/Editor/Blutility/Private/EditorUtilityWidget.cpp, строка 27 · function

```
void UEditorUtilityWidget::ExecuteDefaultAction()
```

AST · строки 27–35

```
29 Вызывает check(bAutoRunDefaultAction)
31 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UnrealEd", "BlutilityAction", "Blutility Action"));
32 Объявляет — FEditorScriptExecutionGuard ScriptGuard;
34 Вызывает Run()
```

<a id="sym-1013132"></a>

## UEditorUtilityWidget::NativeOnInitialized

Source/Editor/Blutility/Private/EditorUtilityWidget.cpp, строка 37 · function

```
void UEditorUtilityWidget::NativeOnInitialized()
```

AST · строки 37–42

```
39 Вызывает Super::NativeOnInitialized()
41 Вызывает FEditorToolDelegates::OnEditorToolStarted.Broadcast(GetClass()->GetName())
```

<a id="sym-1013133"></a>

## UEditorUtilityWidgetBlueprint::BeginDestroy

Source/Editor/Blutility/Private/EditorUtilityWidgetBlueprint.cpp, строка 43 · function

```
void UEditorUtilityWidgetBlueprint::BeginDestroy()
```

AST · строки 43–66

```
46 Если (!IsEngineExitRequested() && RegistrationName != NAME_None)
48   Объявляет — IBlutilityModule* BlutilityModule = FModuleManager::GetModulePtr<IBlutilityModule>("Blutility");
49   Если (BlutilityModule)
51     Вызывает BlutilityModule->RemoveLoadedScriptUI(this)
54   Объявляет — FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor"));
55   Если (LevelEditorModule)
57     Объявляет — TSharedPtr<FTabManager> LevelEditorTabManager = LevelEditorModule->GetLevelEditorTabManager();
58     Если (LevelEditorTabManager.IsValid())
60       Вызывает LevelEditorTabManager->UnregisterTabSpawner(RegistrationName)
65 Вызывает Super::BeginDestroy()
```

<a id="sym-1013134"></a>

## UEditorUtilityWidgetBlueprint::SpawnEditorUITab

Source/Editor/Blutility/Private/EditorUtilityWidgetBlueprint.cpp, строка 69 · function

```
TSharedRef<SDockTab> UEditorUtilityWidgetBlueprint::SpawnEditorUITab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 69–105

```
71 Если (bSpawnAsNomadTab)
73   Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab).TabRole(NomadTab);
75   Объявляет — TSharedRef<SWidget> TabWidget = CreateUtilityWidget();
76   Вызывает SpawnedTab->SetContent(TabWidget)
78   Вызывает SpawnedTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateUObject(this, &UEditorUtilityWidgetBlueprint::UpdateRespawnListIfNeeded))
79   Записывает в CreatedTab значение SpawnedTab
81   Вызывает OnCompiled().Remove(OnBlueprintCompileHandle)
82   Записывает в OnBlueprintCompileHandle значение OnCompiled().AddUObject(this, &UEditorUtilityWidgetBlueprint::RegenerateCreatedTab)
84   Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
85   Вызывает LevelEditor.OnMapChanged().AddUObject(this, &UEditorUtilityWidgetBlueprint::ChangeTabWorld)
87   Возвращает SpawnedTab
90 Объявляет — TSharedRef<SDockTab> SpawnedTab = SNew(SDockTab);
92 Объявляет — TSharedRef<SWidget> TabWidget = CreateUtilityWidget();
93 Вызывает SpawnedTab->SetContent(TabWidget)
95 Вызывает SpawnedTab->SetOnTabClosed(SDockTab::FOnTabClosedCallback::CreateUObject(this, &UEditorUtilityWidgetBlueprint::UpdateRespawnListIfNeeded))
96 Записывает в CreatedTab значение SpawnedTab
98 Вызывает OnCompiled().Remove(OnBlueprintCompileHandle)
99 Записывает в OnBlueprintCompileHandle значение OnCompiled().AddUObject(this, &UEditorUtilityWidgetBlueprint::RegenerateCreatedTab)
101 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
102 Вызывает LevelEditor.OnMapChanged().AddUObject(this, &UEditorUtilityWidgetBlueprint::ChangeTabWorld)
104 Возвращает SpawnedTab
```

<a id="sym-1013135"></a>

## UEditorUtilityWidgetBlueprint::CreateUtilityWidget

Source/Editor/Blutility/Private/EditorUtilityWidgetBlueprint.cpp, строка 107 · function

```
TSharedRef<SWidget> UEditorUtilityWidgetBlueprint::CreateUtilityWidget()
```

AST · строки 107–142

```
109 Объявляет — TSharedRef<SWidget> TabWidget = SNullWidget::NullWidget;
111 Объявляет — UClass* BlueprintClass = GeneratedClass;
112 Объявляет — TSubclassOf<UEditorUtilityWidget> WidgetClass = BlueprintClass;
114 Если (CreatedUMGWidget)
116   Вызывает CreatedUMGWidget->Rename(nullptr, GetTransientPackage(), REN_DoNotDirty)
119 Записывает в CreatedUMGWidget значение nullptr
120 Если (UWorld* World = GEditor->GetEditorWorldContext().World())
122   Записывает в CreatedUMGWidget значение CreateWidget<UEditorUtilityWidget>(World, WidgetClass)
123   Если (CreatedUMGWidget)
127     Вызывает MarkTransientRecursive(CreatedUMGWidget)
131 Если (CreatedUMGWidget)
133   Записывает в TabWidget значение SNew(SVerticalBox) .IsEnabled_UObject(this, &UEditorUtilityWidgetBlueprint::IsWidgetEnabled) + SVerticalBox::Slot() .HAlign(HAlign_Fill) [ CreatedUMGWidget->TakeWidget() ]
141 Возвращает TabWidget
```

<a id="sym-1013136"></a>

## UEditorUtilityWidgetBlueprint::IsWidgetEnabled

Source/Editor/Blutility/Private/EditorUtilityWidgetBlueprint.cpp, строка 144 · function

```
bool UEditorUtilityWidgetBlueprint::IsWidgetEnabled() const
```

AST · строки 144–149

```
146 Объявляет — bool bAllowPIE = bIsEnabledInPIE || (GEditor && GEditor->PlayWorld == nullptr);
147 Объявляет — bool bAllowDebugging = bIsEnabledInDebugging || !GIntraFrameDebuggingGameThread;
148 Возвращает bAllowPIE && bAllowDebugging
```

<a id="sym-1013137"></a>

## UEditorUtilityWidgetBlueprint::RegenerateCreatedTab

Source/Editor/Blutility/Private/EditorUtilityWidgetBlueprint.cpp, строка 151 · function

```
void UEditorUtilityWidgetBlueprint::RegenerateCreatedTab(UBlueprint * RecompiledBlueprint)
```

AST · строки 151–158

```
153 Если (TSharedPtr<SDockTab> CreatedTabPinned = CreatedTab.Pin())
155   Объявляет — TSharedRef<SWidget> TabWidget = CreateUtilityWidget();
156   Вызывает CreatedTabPinned->SetContent(TabWidget)
```

<a id="sym-1013138"></a>

## UEditorUtilityWidgetBlueprint::GetTabDisplayName

Source/Editor/Blutility/Private/EditorUtilityWidgetBlueprint.cpp, строка 161 · function

```
FText UEditorUtilityWidgetBlueprint::GetTabDisplayName() const
```

AST · строки 161–170

```
163 Объявляет — const UEditorUtilityWidget* EditorUtilityWidget = GeneratedClass->GetDefaultObject<UEditorUtilityWidget>();
165 Если (EditorUtilityWidget && !EditorUtilityWidget->GetTabDisplayName().IsEmpty())
167   Возвращает EditorUtilityWidget->GetTabDisplayName()
169 Возвращает FText::FromString(FName::NameToDisplayString(GetName(), false))
```

<a id="sym-1013139"></a>

## UEditorUtilityWidgetBlueprint::GetRelevantSettings

Source/Editor/Blutility/Private/EditorUtilityWidgetBlueprint.cpp, строка 172 · function

```
UWidgetEditingProjectSettings * UEditorUtilityWidgetBlueprint::GetRelevantSettings()
```

AST · строки 172–175

```
174 Возвращает GetMutableDefault<UEditorUtilityWidgetProjectSettings>()
```

<a id="sym-1013140"></a>

## UEditorUtilityWidgetBlueprint::GetRelevantSettings

Source/Editor/Blutility/Private/EditorUtilityWidgetBlueprint.cpp, строка 177 · function

```
const UWidgetEditingProjectSettings * UEditorUtilityWidgetBlueprint::GetRelevantSettings() const
```

AST · строки 177–180

```
179 Возвращает GetDefault<UEditorUtilityWidgetProjectSettings>()
```

<a id="sym-1013141"></a>

## UEditorUtilityWidgetBlueprint::ChangeTabWorld

Source/Editor/Blutility/Private/EditorUtilityWidgetBlueprint.cpp, строка 182 · function

```
void UEditorUtilityWidgetBlueprint::ChangeTabWorld(UWorld * World,EMapChangeType MapChangeType)
```

AST · строки 182–203

```
184 Если (MapChangeType == EMapChangeType::TearDownWorld)
187   Если (CreatedUMGWidget && World == CreatedUMGWidget->GetWorld())
189     Если (CreatedTab.IsValid())
191       Вызывает CreatedTab.Pin()->SetContent(SNullWidget::NullWidget)
194     Вызывает CreatedUMGWidget->Rename(nullptr, GetTransientPackage())
195     Записывает в CreatedUMGWidget значение nullptr
198 Иначе
198   Если (MapChangeType != EMapChangeType::SaveMap)
201     Вызывает RegenerateCreatedTab(nullptr)
```

<a id="sym-1013142"></a>

## UEditorUtilityWidgetBlueprint::MarkTransientRecursive

Source/Editor/Blutility/Private/EditorUtilityWidgetBlueprint.cpp, строка 205 · function

```
void UEditorUtilityWidgetBlueprint::MarkTransientRecursive(UEditorUtilityWidget * UtilityWidget)
```

AST · строки 205–223

```
207 Вызывает UtilityWidget->SetFlags(RF_Transient)
209 Объявляет — TArray<UWidget*> AllWidgets;
210 Вызывает UtilityWidget->WidgetTree->GetAllWidgets(AllWidgets)
212 Перебор — for (UWidget* Widget : AllWidgets)
214   Если (UEditorUtilityWidget* ChildUtilityWidget = Cast<UEditorUtilityWidget>(Widget))
216     Вызывает MarkTransientRecursive(ChildUtilityWidget)
217     Если (UPanelSlot* Slot = Widget->Slot)
219       Вызывает Slot->SetFlags(RF_Transient)
```

<a id="sym-1013143"></a>

## UEditorUtilityWidgetBlueprint::UpdateRespawnListIfNeeded

Source/Editor/Blutility/Private/EditorUtilityWidgetBlueprint.cpp, строка 225 · function

```
void UEditorUtilityWidgetBlueprint::UpdateRespawnListIfNeeded(TSharedRef<SDockTab> TabBeingClosed)
```

AST · строки 225–249

```
227 Если (GeneratedClass)
229   Объявляет — const UEditorUtilityWidget* EditorUtilityWidget = GeneratedClass->GetDefaultObject<UEditorUtilityWidget>();
230   Если (EditorUtilityWidget && EditorUtilityWidget->ShouldAlwaysReregisterWithWindowsMenu() == false)
232     Объявляет — IBlutilityModule* BlutilityModule = FModuleManager::GetModulePtr<IBlutilityModule>("Blutility");
233     Вызывает BlutilityModule->RemoveLoadedScriptUI(this)
237 Если (CreatedUMGWidget)
239   Вызывает CreatedUMGWidget->Rename(nullptr, GetTransientPackage())
240   Записывает в CreatedUMGWidget значение nullptr
243 Если (CreatedTab.IsValid())
245   Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
246   Вызывает LevelEditor.OnMapChanged().RemoveAll(this)
```

<a id="sym-1013144"></a>

## UEditorUtilityWidgetBlueprint::GetReparentingRules

Source/Editor/Blutility/Private/EditorUtilityWidgetBlueprint.cpp, строка 251 · function

```
void UEditorUtilityWidgetBlueprint::GetReparentingRules(TSet<const UClass * > & AllowedChildrenOfClasses,TSet<const UClass * > & DisallowedChildrenOfClasses) const
```

AST · строки 251–255

```
253 Вызывает AllowedChildrenOfClasses.Empty()
254 Вызывает AllowedChildrenOfClasses.Add(UEditorUtilityWidget::StaticClass())
```

<a id="sym-1013145"></a>

## FEditorUtilityWidgetBlueprintFactoryFilter::IsClassAllowed

Source/Editor/Blutility/Private/EditorUtilityWidgetBlueprintFactory.cpp, строка 53 · function

```
bool FEditorUtilityWidgetBlueprintFactoryFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 53–57

```
55 Возвращает !InClass->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) != EFilterReturn::Failed
```

<a id="sym-1013146"></a>

## FEditorUtilityWidgetBlueprintFactoryFilter::IsUnloadedClassAllowed

Source/Editor/Blutility/Private/EditorUtilityWidgetBlueprintFactory.cpp, строка 59 · function

```
bool FEditorUtilityWidgetBlueprintFactoryFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 59–63

```
61 Возвращает !InUnloadedClassData->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InUnloadedClassData) != EFilterReturn::Failed
```

<a id="sym-1013147"></a>

## UEditorUtilityWidgetBlueprintFactory::UEditorUtilityWidgetBlueprintFactory

Source/Editor/Blutility/Private/EditorUtilityWidgetBlueprintFactory.cpp, строка 69 · function

```
UEditorUtilityWidgetBlueprintFactory::UEditorUtilityWidgetBlueprintFactory(const FObjectInitializer & ObjectInitializer)
```

AST · строки 69–76

```
70 Инициализирует — : Super(ObjectInitializer)
72 Записывает в bCreateNew значение true
73 Записывает в bEditAfterNew значение true
74 Записывает в SupportedClass значение UEditorUtilityWidgetBlueprint::StaticClass()
75 Записывает в ParentClass значение UEditorUtilityWidget::StaticClass()
```

<a id="sym-1013148"></a>

## UEditorUtilityWidgetBlueprintFactory::ConfigureProperties

Source/Editor/Blutility/Private/EditorUtilityWidgetBlueprintFactory.cpp, строка 78 · function

```
bool UEditorUtilityWidgetBlueprintFactory::ConfigureProperties()
```

AST · строки 78–119

```
80 Если (GetDefault<UEditorUtilityWidgetProjectSettings>()->bUseWidgetTemplateSelector)
83   Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
86   Объявляет — FClassViewerInitializationOptions Options;
87   Записывает в Options.Mode значение EClassViewerMode::ClassPicker
88   Записывает в Options.bShowNoneOption значение true
90   Объявляет — TArray<TSoftClassPtr<UPanelWidget>> CommonRootWidgetClasses = GetDefault<UEditorUtilityWidgetProjectSettings>()->CommonRootWidgetClasses;
91   Цикл — for (int32 Index = 0; Index < CommonRootWidgetClasses.Num(); ++Index)
93     Объявляет — UClass* PanelWidgetClass = CommonRootWidgetClasses[Index].LoadSynchronous();
94     Если (PanelWidgetClass && PanelWidgetClass->IsChildOf(UPanelWidget::StaticClass()))
96       Если (!Options.ExtraPickerCommonClasses.Contains(PanelWidgetClass))
98         Вызывает Options.ExtraPickerCommonClasses.Add(PanelWidgetClass)
103   Если (Options.ExtraPickerCommonClasses.Num() == 0)
105     Вызывает Options.ExtraPickerCommonClasses.Add(UCanvasPanel::StaticClass())
108   Объявляет — TSharedPtr<FEditorUtilityWidgetBlueprintFactoryFilter> Filter = MakeShareable(new FEditorUtilityWidgetBlueprintFactoryFilter);
109   Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
111   Записывает в Filter->DisallowedClassFlags значение CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists
112   Вызывает Filter->AllowedChildrenOfClasses.Add(UPanelWidget::StaticClass())
114   Объявляет — const FText TitleText = LOCTEXT("CreateRootWidgetBlueprint", "Pick Root Widget for New Editor Utility Widget");
115   Возвращает SClassPickerDialog::PickClass(TitleText, Options, static_cast<UClass*&>(RootWidgetClass), UPanelWidget::StaticClass())
118 Возвращает true
```

<a id="sym-1013149"></a>

## UEditorUtilityWidgetBlueprintFactory::FactoryCreateNew

Source/Editor/Blutility/Private/EditorUtilityWidgetBlueprintFactory.cpp, строка 121 · function

```
UObject * UEditorUtilityWidgetBlueprintFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 121–157

```
124 Вызывает check(Class->IsChildOf(UEditorUtilityWidgetBlueprint::StaticClass()))
126 Объявляет — FString ParentPath = InParent->GetPathName();
128 Если ((ParentClass == nullptr) || !FKismetEditorUtilities::CanCreateBlueprintOfClass(ParentClass))
130   Объявляет — FFormatNamedArguments Args;
131   Вызывает Args.Add(TEXT("ClassName"), (ParentClass != nullptr) ? FText::FromString(ParentClass->GetName()) : NSLOCTEXT("UnrealEd", "Null", "(null)"))
132   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format(NSLOCTEXT("UnrealEd", "CannotCreateBlueprintFromClass", "Cannot create a blueprint based on the class '{ClassName}'."), Args))
133   Возвращает nullptr
135 Иначе
138   Если (!GetDefault<UEditorUtilityWidgetProjectSettings>()->bUseWidgetTemplateSelector)
140     Записывает в RootWidgetClass значение UCanvasPanel::StaticClass()
142   Объявляет — UEditorUtilityWidgetBlueprint* NewBP = CastChecked<UEditorUtilityWidgetBlueprint>(FKismetEditorUtilities::CreateBlueprint(ParentClass, InParent, Name, BlueprintType, UEditorUtilityWidgetBlueprint::StaticClass(), UWidgetBlueprintGeneratedClass::StaticClass(), NAME_None));
145   Если (NewBP->WidgetTree->RootWidget == nullptr)
147     Если (TSubclassOf<UPanelWidget> RootWidgetPanel = RootWidgetClass)
149       Объявляет — UWidget* Root = NewBP->WidgetTree->ConstructWidget<UWidget>(RootWidgetPanel);
150       Записывает в NewBP->WidgetTree->RootWidget значение Root
151       Вызывает NewBP->OnVariableAdded(Root->GetFName())
155   Возвращает NewBP
```

<a id="sym-1013150"></a>

## UEditorUtilityWidgetBlueprintFactory::CanCreateNew

Source/Editor/Blutility/Private/EditorUtilityWidgetBlueprintFactory.cpp, строка 159 · function

```
bool UEditorUtilityWidgetBlueprintFactory::CanCreateNew() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 159–162

```
161 Возвращает true
```

<a id="sym-1013151"></a>

## UEditorUtilityButton::UEditorUtilityButton

Source/Editor/Blutility/Private/EditorUtilityWidgetComponents.cpp, строка 10 · function

```
UEditorUtilityButton::UEditorUtilityButton(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer)
13 Вызывает SetStyle(UE::Slate::Private::FDefaultStyleCache::GetEditor().GetButtonStyle())
```

<a id="sym-1013152"></a>

## UEditorUtilityCheckBox::UEditorUtilityCheckBox

Source/Editor/Blutility/Private/EditorUtilityWidgetComponents.cpp, строка 16 · function

```
UEditorUtilityCheckBox::UEditorUtilityCheckBox(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–20

```
17 Инициализирует — : Super(ObjectInitializer)
19 Вызывает SetWidgetStyle(UE::Slate::Private::FDefaultStyleCache::GetEditor().GetCheckboxStyle())
```

<a id="sym-1013153"></a>

## UEditorUtilityCircularThrobber::UEditorUtilityCircularThrobber

Source/Editor/Blutility/Private/EditorUtilityWidgetComponents.cpp, строка 22 · function

```
UEditorUtilityCircularThrobber::UEditorUtilityCircularThrobber(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–26

```
23 Инициализирует — : Super(ObjectInitializer)
25 Вызывает SetImage(UE::Slate::Private::FDefaultStyleCache::GetEditor().GetCircularThrobberBrushStyle())
```

<a id="sym-1013154"></a>

## UEditorUtilityComboBoxKey::UEditorUtilityComboBoxKey

Source/Editor/Blutility/Private/EditorUtilityWidgetComponents.cpp, строка 28 · function

```
UEditorUtilityComboBoxKey::UEditorUtilityComboBoxKey()
```

AST · строки 28–34

```
29 Инициализирует — : Super()
31 Вызывает SetWidgetStyle(UE::Slate::Private::FDefaultStyleCache::GetEditor().GetComboBoxStyle())
32 Вызывает SetItemStyle(UE::Slate::Private::FDefaultStyleCache::GetEditor().GetTableRowStyle())
33 Вызывает InitScrollBarStyle(UE::Slate::Private::FDefaultStyleCache::GetEditor().GetScrollBarStyle())
```

<a id="sym-1013155"></a>

## UEditorUtilityComboBoxString::UEditorUtilityComboBoxString

Source/Editor/Blutility/Private/EditorUtilityWidgetComponents.cpp, строка 36 · function

```
UEditorUtilityComboBoxString::UEditorUtilityComboBoxString(const FObjectInitializer & ObjectInitializer)
```

AST · строки 36–42

```
37 Инициализирует — : Super(ObjectInitializer)
39 Вызывает SetWidgetStyle(UE::Slate::Private::FDefaultStyleCache::GetEditor().GetComboBoxStyle())
40 Вызывает SetItemStyle(UE::Slate::Private::FDefaultStyleCache::GetEditor().GetTableRowStyle())
41 Вызывает InitScrollBarStyle(UE::Slate::Private::FDefaultStyleCache::GetEditor().GetScrollBarStyle())
```

<a id="sym-1013156"></a>

## UEditorUtilityEditableText::UEditorUtilityEditableText

Source/Editor/Blutility/Private/EditorUtilityWidgetComponents.cpp, строка 44 · function

```
UEditorUtilityEditableText::UEditorUtilityEditableText(const FObjectInitializer & ObjectInitializer)
```

AST · строки 44–48

```
45 Инициализирует — : Super(ObjectInitializer)
47 Вызывает SetWidgetStyle(UE::Slate::Private::FDefaultStyleCache::GetEditor().GetEditableTextStyle())
```

<a id="sym-1013157"></a>

## UEditorUtilityEditableTextBox::UEditorUtilityEditableTextBox

Source/Editor/Blutility/Private/EditorUtilityWidgetComponents.cpp, строка 50 · function

```
UEditorUtilityEditableTextBox::UEditorUtilityEditableTextBox(const FObjectInitializer & ObjectInitializer)
```

AST · строки 50–54

```
51 Инициализирует — : Super(ObjectInitializer)
53 Записывает в WidgetStyle значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetEditableTextBoxStyle()
```

<a id="sym-1013158"></a>

## UEditorUtilityExpandableArea::UEditorUtilityExpandableArea

Source/Editor/Blutility/Private/EditorUtilityWidgetComponents.cpp, строка 56 · function

```
UEditorUtilityExpandableArea::UEditorUtilityExpandableArea(const FObjectInitializer & ObjectInitializer)
```

AST · строки 56–61

```
57 Инициализирует — : Super(ObjectInitializer)
59 Вызывает SetStyle(UE::Slate::Private::FDefaultStyleCache::GetEditor().GetExpandableAreaStyle())
60 Вызывает SetBorderBrush(UE::Slate::Private::FDefaultStyleCache::GetEditor().GetExpandableAreaBorderBrush())
```

<a id="sym-1013159"></a>

## UEditorUtilityInputKeySelector::UEditorUtilityInputKeySelector

Source/Editor/Blutility/Private/EditorUtilityWidgetComponents.cpp, строка 63 · function

```
UEditorUtilityInputKeySelector::UEditorUtilityInputKeySelector(const FObjectInitializer & ObjectInitializer)
```

AST · строки 63–68

```
64 Инициализирует — : Super(ObjectInitializer)
66 Вызывает SetButtonStyle(UE::Slate::Private::FDefaultStyleCache::GetEditor().GetButtonStyle())
67 Вызывает SetTextStyle(UE::Slate::Private::FDefaultStyleCache::GetEditor().GetTextBlockStyle())
```

<a id="sym-1013160"></a>

## UEditorUtilityListView::UEditorUtilityListView

Source/Editor/Blutility/Private/EditorUtilityWidgetComponents.cpp, строка 70 · function

```
UEditorUtilityListView::UEditorUtilityListView(const FObjectInitializer & ObjectInitializer)
```

AST · строки 70–75

```
71 Инициализирует — : Super(ObjectInitializer)
73 Записывает в WidgetStyle значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetListViewStyle()
74 Записывает в ScrollBarStyle значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetScrollBarStyle()
```

<a id="sym-1013161"></a>

## UEditorUtilityMultiLineEditableText::UEditorUtilityMultiLineEditableText

Source/Editor/Blutility/Private/EditorUtilityWidgetComponents.cpp, строка 77 · function

```
UEditorUtilityMultiLineEditableText::UEditorUtilityMultiLineEditableText(const FObjectInitializer & ObjectInitializer)
```

AST · строки 77–81

```
78 Инициализирует — : Super(ObjectInitializer)
80 Вызывает SetWidgetStyle(UE::Slate::Private::FDefaultStyleCache::GetEditor().GetTextBlockStyle())
```

<a id="sym-1013162"></a>

## UEditorUtilityMultiLineEditableTextBox::UEditorUtilityMultiLineEditableTextBox

Source/Editor/Blutility/Private/EditorUtilityWidgetComponents.cpp, строка 83 · function

```
UEditorUtilityMultiLineEditableTextBox::UEditorUtilityMultiLineEditableTextBox(const FObjectInitializer & ObjectInitializer)
```

AST с фрагментами · строки 83–90

```
84 Инициализирует — : Super(ObjectInitializer)
86 Записывает в WidgetStyle значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetEditableTextBoxStyle()
87 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS TextStyle_DEPRECATED = WidgetStyle.TextStyle;
89 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1013163"></a>

## UEditorUtilityProgressBar::UEditorUtilityProgressBar

Source/Editor/Blutility/Private/EditorUtilityWidgetComponents.cpp, строка 92 · function

```
UEditorUtilityProgressBar::UEditorUtilityProgressBar(const FObjectInitializer & ObjectInitializer)
```

AST · строки 92–96

```
93 Инициализирует — : Super(ObjectInitializer)
95 Вызывает SetWidgetStyle(UE::Slate::Private::FDefaultStyleCache::GetEditor().GetProgressBarStyle())
```

<a id="sym-1013164"></a>

## UEditorUtilityScrollBar::UEditorUtilityScrollBar

Source/Editor/Blutility/Private/EditorUtilityWidgetComponents.cpp, строка 98 · function

```
UEditorUtilityScrollBar::UEditorUtilityScrollBar(const FObjectInitializer & ObjectInitializer)
```

AST · строки 98–102

```
99 Инициализирует — : Super(ObjectInitializer)
101 Вызывает SetWidgetStyle(UE::Slate::Private::FDefaultStyleCache::GetEditor().GetScrollBarStyle())
```

<a id="sym-1013165"></a>

## UEditorUtilityScrollBox::UEditorUtilityScrollBox

Source/Editor/Blutility/Private/EditorUtilityWidgetComponents.cpp, строка 104 · function

```
UEditorUtilityScrollBox::UEditorUtilityScrollBox(const FObjectInitializer & ObjectInitializer)
```

AST · строки 104–109

```
105 Инициализирует — : Super(ObjectInitializer)
107 Вызывает SetWidgetStyle(UE::Slate::Private::FDefaultStyleCache::GetEditor().GetScrollBoxStyle())
108 Вызывает SetWidgetBarStyle(UE::Slate::Private::FDefaultStyleCache::GetEditor().GetScrollBarStyle())
```

<a id="sym-1013166"></a>

## UEditorUtilitySlider::UEditorUtilitySlider

Source/Editor/Blutility/Private/EditorUtilityWidgetComponents.cpp, строка 111 · function

```
UEditorUtilitySlider::UEditorUtilitySlider(const FObjectInitializer & ObjectInitializer)
```

AST · строки 111–115

```
112 Инициализирует — : Super(ObjectInitializer)
114 Вызывает SetWidgetStyle(UE::Slate::Private::FDefaultStyleCache::GetEditor().GetSliderStyle())
```

<a id="sym-1013167"></a>

## UEditorUtilitySpinBox::UEditorUtilitySpinBox

Source/Editor/Blutility/Private/EditorUtilityWidgetComponents.cpp, строка 117 · function

```
UEditorUtilitySpinBox::UEditorUtilitySpinBox(const FObjectInitializer & ObjectInitializer)
```

AST · строки 117–121

```
118 Инициализирует — : Super(ObjectInitializer)
120 Вызывает SetWidgetStyle(UE::Slate::Private::FDefaultStyleCache::GetEditor().GetSpinBoxStyle())
```

<a id="sym-1013168"></a>

## UEditorUtilityThrobber::UEditorUtilityThrobber

Source/Editor/Blutility/Private/EditorUtilityWidgetComponents.cpp, строка 123 · function

```
UEditorUtilityThrobber::UEditorUtilityThrobber(const FObjectInitializer & ObjectInitializer)
```

AST · строки 123–127

```
124 Инициализирует — : Super(ObjectInitializer)
126 Вызывает SetImage(UE::Slate::Private::FDefaultStyleCache::GetEditor().GetThrobberBrush())
```

<a id="sym-1013169"></a>

## UEditorUtilityTreeView::UEditorUtilityTreeView

Source/Editor/Blutility/Private/EditorUtilityWidgetComponents.cpp, строка 129 · function

```
UEditorUtilityTreeView::UEditorUtilityTreeView(const FObjectInitializer & ObjectInitializer)
```

AST · строки 129–133

```
130 Инициализирует — : Super(ObjectInitializer)
132 Записывает в WidgetStyle значение UE::Slate::Private::FDefaultStyleCache::GetEditor().GetTreeViewStyle()
```

<a id="sym-1013170"></a>

## UEditorUtilityWidgetProjectSettings::GetSectionText

Source/Editor/Blutility/Private/EditorUtilityWidgetProjectSettings.cpp, строка 19 · function

```
FText UEditorUtilityWidgetProjectSettings::GetSectionText() const
```

AST · строки 19–22

```
21 Возвращает NSLOCTEXT("EditorUtilities", "EditorUtilityWidgetsTeamSettingsName", "Editor Utility Widgets (Team)")
```

<a id="sym-1013171"></a>

## UEditorUtilityWidgetProjectSettings::GetSectionDescription

Source/Editor/Blutility/Private/EditorUtilityWidgetProjectSettings.cpp, строка 24 · function

```
FText UEditorUtilityWidgetProjectSettings::GetSectionDescription() const
```

Возвращает результат NSLOCTEXT с аргументами "EditorUtilities", "EditorUtilityWidgetsTeamSettingsDescription", "Configure options for Editor Utility Widgets that affect the whole team.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает NSLOCTEXT("EditorUtilities", "EditorUtilityWidgetsTeamSettingsDescription", "Configure options for Editor Utility Widgets that affect the whole team.")
```

<a id="sym-1013172"></a>

## UEditorUtilityWidgetProjectSettings::PostEditChangeChainProperty

Source/Editor/Blutility/Private/EditorUtilityWidgetProjectSettings.cpp, строка 29 · function

```
void UEditorUtilityWidgetProjectSettings::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 29–46

```
31 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
35 Если (PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
37   Цикл — for (TObjectIterator<UEditorUtilityWidgetBlueprint> BlueprintIt; BlueprintIt; ++BlueprintIt)
39     Объявляет — UEditorUtilityWidgetBlueprint* Blueprint = *BlueprintIt;
40     Если (Blueprint->Status == BS_Error || Blueprint->Status == BS_UpToDateWithWarnings)
42       Записывает в Blueprint->Status значение BS_Dirty
```

<a id="sym-1013173"></a>

## UEditorUtilityWidgetProjectSettings::GetAllowedEditorUtilityActorActions

Source/Editor/Blutility/Private/EditorUtilityWidgetProjectSettings.cpp, строка 48 · function

```
FNamePermissionList & UEditorUtilityWidgetProjectSettings::GetAllowedEditorUtilityActorActions()
```

Границы Ctags · строки 48–51

```
50 Возвращает AllowedEditorUtilityActorActions
```

<a id="sym-1013174"></a>

## UEditorUtilityWidgetProjectSettings::GetAllowedEditorUtilityActorActions

Source/Editor/Blutility/Private/EditorUtilityWidgetProjectSettings.cpp, строка 53 · function

```
const FNamePermissionList & UEditorUtilityWidgetProjectSettings::GetAllowedEditorUtilityActorActions() const
```

Границы Ctags · строки 53–56

```
55 Возвращает AllowedEditorUtilityActorActions
```

<a id="sym-1013175"></a>

## UEditorUtilityWidgetProjectSettings::GetAllowedEditorUtilityAssetActions

Source/Editor/Blutility/Private/EditorUtilityWidgetProjectSettings.cpp, строка 58 · function

```
FNamePermissionList & UEditorUtilityWidgetProjectSettings::GetAllowedEditorUtilityAssetActions()
```

Границы Ctags · строки 58–61

```
60 Возвращает AllowedEditorUtilityAssetActions
```

<a id="sym-1013176"></a>

## UEditorUtilityWidgetProjectSettings::GetAllowedEditorUtilityAssetActions

Source/Editor/Blutility/Private/EditorUtilityWidgetProjectSettings.cpp, строка 63 · function

```
const FNamePermissionList & UEditorUtilityWidgetProjectSettings::GetAllowedEditorUtilityAssetActions() const
```

Границы Ctags · строки 63–66

```
65 Возвращает AllowedEditorUtilityAssetActions
```

<a id="sym-1013177"></a>

## FEditorUtilityWidgetSettingsCustomization::MakeInstance

Source/Editor/Blutility/Private/EditorUtilityWidgetSettingsCustomization.cpp, строка 9 · function

```
TSharedRef<IDetailCustomization> FEditorUtilityWidgetSettingsCustomization::MakeInstance()
```

AST · строки 9–12

```
11 Возвращает MakeShareable( new FEditorUtilityWidgetSettingsCustomization() )
```

<a id="sym-1013178"></a>

## FEditorUtilityWidgetSettingsCustomization::CustomizeDetails

Source/Editor/Blutility/Private/EditorUtilityWidgetSettingsCustomization.cpp, строка 14 · function

```
void FEditorUtilityWidgetSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

AST · строки 14–45

```
17 Объявляет — TSharedPtr<IPropertyHandle> ParentSelectorProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UWidgetEditingProjectSettings, bUseUserWidgetParentClassViewerSelector), UWidgetEditingProjectSettings::StaticClass());
18 Вызывает ParentSelectorProperty->MarkHiddenByCustomization()
19 Объявляет — TSharedPtr<IPropertyHandle> FavoriteParentClassesProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UWidgetEditingProjectSettings, FavoriteWidgetParentClasses), UWidgetEditingProjectSettings::StaticClass());
20 Вызывает FavoriteParentClassesProperty->MarkHiddenByCustomization()
23 Объявляет — TSharedPtr<IPropertyHandle> TemplateSelectorProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UWidgetEditingProjectSettings, bUseWidgetTemplateSelector), UWidgetEditingProjectSettings::StaticClass());
24 Вызывает TemplateSelectorProperty->MarkHiddenByCustomization()
25 Объявляет — TSharedPtr<IPropertyHandle> MakeVariableProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UWidgetEditingProjectSettings, bEnableMakeVariable), UWidgetEditingProjectSettings::StaticClass());
26 Вызывает MakeVariableProperty->MarkHiddenByCustomization()
27 Объявляет — TSharedPtr<IPropertyHandle> WidgetAnimationWindowProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UWidgetEditingProjectSettings, bEnableWidgetAnimationEditor), UWidgetEditingProjectSettings::StaticClass());
28 Вызывает WidgetAnimationWindowProperty->MarkHiddenByCustomization()
29 Объявляет — TSharedPtr<IPropertyHandle> PaletteWindowProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UWidgetEditingProjectSettings, bEnablePaletteWindow), UWidgetEditingProjectSettings::StaticClass());
30 Вызывает PaletteWindowProperty->MarkHiddenByCustomization()
31 Объявляет — TSharedPtr<IPropertyHandle> LibraryWindowProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UWidgetEditingProjectSettings, bEnableLibraryWindow), UWidgetEditingProjectSettings::StaticClass());
32 Вызывает LibraryWindowProperty->MarkHiddenByCustomization()
33 Объявляет — TSharedPtr<IPropertyHandle> HierarchyWindowProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UWidgetEditingProjectSettings, bEnableHierarchyWindow), UWidgetEditingProjectSettings::StaticClass());
34 Вызывает HierarchyWindowProperty->MarkHiddenByCustomization()
35 Объявляет — TSharedPtr<IPropertyHandle> BindWidgetWindowProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UWidgetEditingProjectSettings, bEnableBindWidgetWindow), UWidgetEditingProjectSettings::StaticClass());
36 Вызывает BindWidgetWindowProperty->MarkHiddenByCustomization()
37 Объявляет — TSharedPtr<IPropertyHandle> NavigationSimWindowProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UWidgetEditingProjectSettings, bEnableNavigationSimulationWindow), UWidgetEditingProjectSettings::StaticClass());
38 Вызывает NavigationSimWindowProperty->MarkHiddenByCustomization()
39 Объявляет — TSharedPtr<IPropertyHandle> ConfigPaletteProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UWidgetEditingProjectSettings, bUseEditorConfigPaletteFiltering), UWidgetEditingProjectSettings::StaticClass());
40 Вызывает ConfigPaletteProperty->MarkHiddenByCustomization()
41 Объявляет — TSharedPtr<IPropertyHandle> ClassViewerProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UWidgetEditingProjectSettings, bUseUserWidgetParentDefaultClassViewerSelector), UWidgetEditingProjectSettings::StaticClass());
42 Вызывает ClassViewerProperty->MarkHiddenByCustomization()
43 Объявляет — TSharedPtr<IPropertyHandle> UIComponentsProperty = DetailLayout.GetProperty(GET_MEMBER_NAME_CHECKED(UWidgetEditingProjectSettings, bEnableUIComponentsProperty), UWidgetEditingProjectSettings::StaticClass());
44 Вызывает UIComponentsProperty->MarkHiddenByCustomization()
```

<a id="sym-1013179"></a>

## FEditorUtilityWidgetSettingsCustomization::FEditorUtilityWidgetSettingsCustomization

Source/Editor/Blutility/Private/EditorUtilityWidgetSettingsCustomization.h, строка 16 · prototype

```
FEditorUtilityWidgetSettingsCustomization::FEditorUtilityWidgetSettingsCustomization()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1013180"></a>

## FEditorUtilityWidgetSettingsCustomization::~FEditorUtilityWidgetSettingsCustomization

Source/Editor/Blutility/Private/EditorUtilityWidgetSettingsCustomization.h, строка 17 · prototype

```
FEditorUtilityWidgetSettingsCustomization::~FEditorUtilityWidgetSettingsCustomization()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1013181"></a>

## FEditorUtilityWidgetSettingsCustomization::MakeInstance

Source/Editor/Blutility/Private/EditorUtilityWidgetSettingsCustomization.h, строка 20 · prototype

```
TSharedRef<IDetailCustomization> FEditorUtilityWidgetSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013177)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-1013182"></a>

## FEditorUtilityWidgetSettingsCustomization::CustomizeDetails

Source/Editor/Blutility/Private/EditorUtilityWidgetSettingsCustomization.h, строка 23 · prototype

```
void FEditorUtilityWidgetSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013178)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1013183"></a>

## UDEPRECATED_GlobalEditorUtilityBase::UDEPRECATED_GlobalEditorUtilityBase

Source/Editor/Blutility/Private/GlobalEditorUtilityBase.cpp, строка 21 · function

```
UDEPRECATED_GlobalEditorUtilityBase::UDEPRECATED_GlobalEditorUtilityBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–24

```
22 Инициализирует — : Super(ObjectInitializer)
23 Пустое тело функции.
```

<a id="sym-1013184"></a>

## UDEPRECATED_GlobalEditorUtilityBase::GetWorld

Source/Editor/Blutility/Private/GlobalEditorUtilityBase.cpp, строка 26 · function

```
UWorld * UDEPRECATED_GlobalEditorUtilityBase::GetWorld() const
```

AST · строки 26–29

```
28 Возвращает GEditor->GetEditorWorldContext().World()
```

<a id="sym-1013185"></a>

## UDEPRECATED_GlobalEditorUtilityBase::GetSelectionSet

Source/Editor/Blutility/Private/GlobalEditorUtilityBase.cpp, строка 31 · function

```
TArray<AActor * > UDEPRECATED_GlobalEditorUtilityBase::GetSelectionSet()
```

AST · строки 31–43

```
33 Объявляет — TArray<AActor*> Result;
34 Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
36   Если (AActor* Actor = Cast<AActor>(*It))
38     Вызывает Result.Add(Actor)
42 Возвращает Result
```

<a id="sym-1013186"></a>

## UDEPRECATED_GlobalEditorUtilityBase::GetSelectionBounds

Source/Editor/Blutility/Private/GlobalEditorUtilityBase.cpp, строка 45 · function

```
void UDEPRECATED_GlobalEditorUtilityBase::GetSelectionBounds(FVector & Origin,FVector & BoxExtent,float & SphereRadius)
```

AST · строки 45–60

```
47 Объявляет — FBoxSphereBounds::Builder BoundsBuilder;
48 Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
50   Если (AActor* Actor = Cast<AActor>(*It))
52     Обновляет BoundsBuilder операцией += с Actor->GetRootComponent()->Bounds
56 Объявляет — FBoxSphereBounds Extents(BoundsBuilder);
57 Записывает в Origin значение Extents.Origin
58 Записывает в BoxExtent значение Extents.BoxExtent
59 Записывает в SphereRadius значение (float)Extents.SphereRadius
```

<a id="sym-1013187"></a>

## UDEPRECATED_GlobalEditorUtilityBase::ForEachSelectedActor

Source/Editor/Blutility/Private/GlobalEditorUtilityBase.cpp, строка 62 · function

```
void UDEPRECATED_GlobalEditorUtilityBase::ForEachSelectedActor()
```

AST · строки 62–80

```
64 Объявляет — TArray<AActor*> SelectionSetCache;
65 Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
67   Если (AActor* Actor = Cast<AActor>(*It))
69     Вызывает SelectionSetCache.Add(Actor)
73 Объявляет — int32 Index = 0;
74 Цикл — for (auto ActorIt = SelectionSetCache.CreateIterator(); ActorIt; ++ActorIt)
76   Объявляет — AActor* Actor = *ActorIt;
77   Вызывает OnEachSelectedActor.Broadcast(Actor, Index)
78   Операция — ++Index
```

<a id="sym-1013188"></a>

## UDEPRECATED_GlobalEditorUtilityBase::ForEachSelectedAsset

Source/Editor/Blutility/Private/GlobalEditorUtilityBase.cpp, строка 82 · function

```
void UDEPRECATED_GlobalEditorUtilityBase::ForEachSelectedAsset()
```

AST · строки 82–99

```
85 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
86 Объявляет — TArray<FAssetData> SelectedAssets;
87 Вызывает ContentBrowserModule.Get().GetSelectedAssets(SelectedAssets)
89 Объявляет — int32 Index = 0;
90 Цикл — for (auto AssetIt = SelectedAssets.CreateIterator(); AssetIt; ++AssetIt)
92   Объявляет — const FAssetData& AssetData = *AssetIt;
93   Если (UObject* Asset = AssetData.GetAsset())
95     Вызывает OnEachSelectedAsset.Broadcast(Asset, Index)
96     Операция — ++Index
```

<a id="sym-1013189"></a>

## UDEPRECATED_GlobalEditorUtilityBase::GetSelectedAssets

Source/Editor/Blutility/Private/GlobalEditorUtilityBase.cpp, строка 101 · function

```
TArray<UObject * > UDEPRECATED_GlobalEditorUtilityBase::GetSelectedAssets()
```

AST · строки 101–115

```
104 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
105 Объявляет — TArray<FAssetData> SelectedAssets;
106 Вызывает ContentBrowserModule.Get().GetSelectedAssets(SelectedAssets)
108 Объявляет — TArray<UObject*> Result;
109 Перебор — for (FAssetData& AssetData : SelectedAssets)
111   Вызывает Result.Add(AssetData.GetAsset())
114 Возвращает Result
```

<a id="sym-1013190"></a>

## UDEPRECATED_GlobalEditorUtilityBase::GetEditorUserSettings

Source/Editor/Blutility/Private/GlobalEditorUtilityBase.cpp, строка 117 · function

```
UEditorPerProjectUserSettings * UDEPRECATED_GlobalEditorUtilityBase::GetEditorUserSettings()
```

AST · строки 117–120

```
119 Возвращает GetMutableDefault<UEditorPerProjectUserSettings>()
```

<a id="sym-1013191"></a>

## UDEPRECATED_GlobalEditorUtilityBase::ClearActorSelectionSet

Source/Editor/Blutility/Private/GlobalEditorUtilityBase.cpp, строка 122 · function

```
void UDEPRECATED_GlobalEditorUtilityBase::ClearActorSelectionSet()
```

AST · строки 122–126

```
124 Вызывает GEditor->GetSelectedActors()->DeselectAll()
125 Записывает в bDirtiedSelectionSet значение true
```

<a id="sym-1013192"></a>

## UDEPRECATED_GlobalEditorUtilityBase::SelectNothing

Source/Editor/Blutility/Private/GlobalEditorUtilityBase.cpp, строка 128 · function

```
void UDEPRECATED_GlobalEditorUtilityBase::SelectNothing()
```

AST · строки 128–132

```
130 Вызывает GEditor->SelectNone(true, true, false)
131 Записывает в bDirtiedSelectionSet значение true
```

<a id="sym-1013193"></a>

## UDEPRECATED_GlobalEditorUtilityBase::SetActorSelectionState

Source/Editor/Blutility/Private/GlobalEditorUtilityBase.cpp, строка 134 · function

```
void UDEPRECATED_GlobalEditorUtilityBase::SetActorSelectionState(AActor * Actor,bool bShouldBeSelected)
```

AST · строки 134–138

```
136 Вызывает GEditor->SelectActor(Actor, bShouldBeSelected, /*bNotify=*/ false)
137 Записывает в bDirtiedSelectionSet значение true
```

<a id="sym-1013194"></a>

## UDEPRECATED_GlobalEditorUtilityBase::PostExecutionCleanup

Source/Editor/Blutility/Private/GlobalEditorUtilityBase.cpp, строка 140 · function

```
void UDEPRECATED_GlobalEditorUtilityBase::PostExecutionCleanup()
```

AST · строки 140–150

```
142 Если (bDirtiedSelectionSet)
144   Вызывает GEditor->NoteSelectionChange()
145   Записывает в bDirtiedSelectionSet значение false
148 Вызывает OnEachSelectedActor.Clear()
149 Вызывает OnEachSelectedAsset.Clear()
```

<a id="sym-1013195"></a>

## UDEPRECATED_GlobalEditorUtilityBase::ExecuteDefaultAction

Source/Editor/Blutility/Private/GlobalEditorUtilityBase.cpp, строка 152 · function

```
void UDEPRECATED_GlobalEditorUtilityBase::ExecuteDefaultAction()
```

AST · строки 152–161

```
154 Вызывает check(bAutoRunDefaultAction)
156 Объявляет — FScopedTransaction Transaction( NSLOCTEXT("UnrealEd", "BlutilityAction", "Blutility Action") );
157 Объявляет — FEditorScriptExecutionGuard ScriptGuard;
159 Вызывает OnDefaultActionClicked()
160 Вызывает PostExecutionCleanup()
```

<a id="sym-1013196"></a>

## UDEPRECATED_GlobalEditorUtilityBase::RenameAsset

Source/Editor/Blutility/Private/GlobalEditorUtilityBase.cpp, строка 163 · function

```
void UDEPRECATED_GlobalEditorUtilityBase::RenameAsset(UObject * Asset,const FString & NewName)
```

AST · строки 163–172

```
165 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
167 Объявляет — TArray<FAssetRenameData> AssetsAndNames;
168 Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(Asset->GetOutermost()->GetName());
169 Операция — new (AssetsAndNames) FAssetRenameData(Asset, PackagePath, NewName)
171 Вызывает AssetToolsModule.Get().RenameAssetsWithDialog(AssetsAndNames)
```

<a id="sym-1013197"></a>

## UDEPRECATED_GlobalEditorUtilityBase::GetActorReference

Source/Editor/Blutility/Private/GlobalEditorUtilityBase.cpp, строка 174 · function

```
AActor * UDEPRECATED_GlobalEditorUtilityBase::GetActorReference(FString PathToActor)
```

AST · строки 174–181

```
176 Ветка препроцессора — #if WITH_EDITOR
177   Возвращает Cast<AActor>(StaticFindObject(AActor::StaticClass(), GEditor->GetEditorWorldContext().World(), *PathToActor, EFindObjectFlags::None))
178   Ветка препроцессора — #else
179     Возвращает nullptr
```

<a id="sym-1013198"></a>

## ADEPRECATED_PlacedEditorUtilityBase::ADEPRECATED_PlacedEditorUtilityBase

Source/Editor/Blutility/Private/PlacedEditorUtilityBase.cpp, строка 13 · function

```
ADEPRECATED_PlacedEditorUtilityBase::ADEPRECATED_PlacedEditorUtilityBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–18

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в PrimaryActorTick.bCanEverTick значение true
17 Записывает в HelpText значение TEXT("Please fill out the help text")
```

<a id="sym-1013199"></a>

## ADEPRECATED_PlacedEditorUtilityBase::TickActor

Source/Editor/Blutility/Private/PlacedEditorUtilityBase.cpp, строка 20 · function

```
void ADEPRECATED_PlacedEditorUtilityBase::TickActor(float DeltaSeconds,ELevelTick TickType,FActorTickFunction & ThisTickFunction)
```

AST · строки 20–24

```
22 Объявляет — FEditorScriptExecutionGuard ScriptGuard;
23 Вызывает Super::TickActor(DeltaSeconds, TickType, ThisTickFunction)
```

<a id="sym-1013200"></a>

## ADEPRECATED_PlacedEditorUtilityBase::GetSelectionSet

Source/Editor/Blutility/Private/PlacedEditorUtilityBase.cpp, строка 26 · function

```
TArray<AActor * > ADEPRECATED_PlacedEditorUtilityBase::GetSelectionSet()
```

AST · строки 26–41

```
28 Объявляет — TArray<AActor*> Result;
30 Ветка препроцессора — #if WITH_EDITOR
31   Цикл — for (FSelectionIterator It(GEditor->GetSelectedActorIterator()); It; ++It)
33     Если (AActor* Actor = Cast<AActor>(*It))
35       Вызывает Result.Add(Actor)
40 Возвращает Result
```

<a id="sym-1013201"></a>

## ADEPRECATED_PlacedEditorUtilityBase::GetLevelViewportCameraInfo

Source/Editor/Blutility/Private/PlacedEditorUtilityBase.cpp, строка 43 · function

```
bool ADEPRECATED_PlacedEditorUtilityBase::GetLevelViewportCameraInfo(FVector & CameraLocation,FRotator & CameraRotation)
```

AST · строки 43–64

```
45 Объявляет — bool RetVal = false;
46 Записывает в CameraLocation значение FVector::ZeroVector
47 Записывает в CameraRotation значение FRotator::ZeroRotator
49 Ветка препроцессора — #if WITH_EDITOR
50   Перебор — for (FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
52     Если (LevelVC && LevelVC->IsPerspective())
54       Записывает в CameraLocation значение LevelVC->GetViewLocation()
55       Записывает в CameraRotation значение LevelVC->GetViewRotation()
56       Записывает в RetVal значение true
58       Выходит из ближайшего цикла или switch — break;
63 Возвращает RetVal
```

<a id="sym-1013202"></a>

## ADEPRECATED_PlacedEditorUtilityBase::SetLevelViewportCameraInfo

Source/Editor/Blutility/Private/PlacedEditorUtilityBase.cpp, строка 67 · function

```
void ADEPRECATED_PlacedEditorUtilityBase::SetLevelViewportCameraInfo(FVector CameraLocation,FRotator CameraRotation)
```

AST · строки 67–82

```
70 Ветка препроцессора — #if WITH_EDITOR
71   Перебор — for (FLevelEditorViewportClient* LevelVC : GEditor->GetLevelViewportClients())
73     Если (LevelVC && LevelVC->IsPerspective())
75       Вызывает LevelVC->SetViewLocation(CameraLocation)
76       Вызывает LevelVC->SetViewRotation(CameraRotation)
78       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1013203"></a>

## ADEPRECATED_PlacedEditorUtilityBase::ClearActorSelectionSet

Source/Editor/Blutility/Private/PlacedEditorUtilityBase.cpp, строка 84 · function

```
void ADEPRECATED_PlacedEditorUtilityBase::ClearActorSelectionSet()
```

AST · строки 84–88

```
86 Вызывает GEditor->GetSelectedActors()->DeselectAll()
87 Вызывает GEditor->NoteSelectionChange()
```

<a id="sym-1013204"></a>

## ADEPRECATED_PlacedEditorUtilityBase::SelectNothing

Source/Editor/Blutility/Private/PlacedEditorUtilityBase.cpp, строка 90 · function

```
void ADEPRECATED_PlacedEditorUtilityBase::SelectNothing()
```

Передаёт управление GEditor->SelectNone с аргументами true, true, false. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает GEditor->SelectNone(true, true, false)
```

<a id="sym-1013205"></a>

## ADEPRECATED_PlacedEditorUtilityBase::SetActorSelectionState

Source/Editor/Blutility/Private/PlacedEditorUtilityBase.cpp, строка 95 · function

```
void ADEPRECATED_PlacedEditorUtilityBase::SetActorSelectionState(AActor * Actor,bool bShouldBeSelected)
```

Передаёт управление GEditor->SelectActor с аргументами Actor, bShouldBeSelected, /*bNotify=*/ false. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает GEditor->SelectActor(Actor, bShouldBeSelected, /*bNotify=*/ false)
```

<a id="sym-1013206"></a>

## ADEPRECATED_PlacedEditorUtilityBase::GetActorReference

Source/Editor/Blutility/Private/PlacedEditorUtilityBase.cpp, строка 100 · function

```
AActor * ADEPRECATED_PlacedEditorUtilityBase::GetActorReference(FString PathToActor)
```

AST · строки 100–107

```
102 Ветка препроцессора — #if WITH_EDITOR
103   Возвращает Cast<AActor>(StaticFindObject(AActor::StaticClass(), GEditor->GetEditorWorldContext().World(), *PathToActor, EFindObjectFlags::None))
104   Ветка препроцессора — #else
105     Возвращает nullptr
```

<a id="sym-1013207"></a>

## SEditorUtilityDialog::~SEditorUtilityDialog

Source/Editor/Blutility/Private/SEditorUtilityDialog.cpp, строка 23 · function

```
SEditorUtilityDialog::~SEditorUtilityDialog()
```

Передаёт управление UnsubscribeFromBlueprintCompile без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает UnsubscribeFromBlueprintCompile()
```

<a id="sym-1013208"></a>

## SEditorUtilityDialog::Construct

Source/Editor/Blutility/Private/SEditorUtilityDialog.cpp, строка 28 · function

```
void SEditorUtilityDialog::Construct(const FArguments & InArgs)
```

AST · строки 28–126

```
30 Объявляет — const EAppMsgType::Type MsgType = InArgs._ButtonLayout;
31 Объявляет — EAppReturnType::Type ConfirmResult = EAppReturnType::Ok;
33 Выбор ветви — switch (MsgType)
35   Ветка EAppMsgType::Ok
36     Записывает в ConfirmResult значение EAppReturnType::Ok
37     Записывает в CancelResult значение EAppReturnType::Ok
38     Выходит из ближайшего цикла или switch — break;
39   Ветка EAppMsgType::YesNo
40     Записывает в ConfirmResult значение EAppReturnType::Yes
41     Записывает в CancelResult значение EAppReturnType::No
42     Выходит из ближайшего цикла или switch — break;
43   Ветка EAppMsgType::OkCancel
44     Записывает в ConfirmResult значение EAppReturnType::Ok
45     Записывает в CancelResult значение EAppReturnType::Cancel
46     Выходит из ближайшего цикла или switch — break;
47   Ветка EAppMsgType::YesNoCancel
48     Записывает в ConfirmResult значение EAppReturnType::Yes
49     Записывает в CancelResult значение EAppReturnType::Cancel
50     Выходит из ближайшего цикла или switch — break;
51   Ветка EAppMsgType::CancelRetryContinue
52     Записывает в ConfirmResult значение EAppReturnType::Continue
53     Записывает в CancelResult значение EAppReturnType::Cancel
54     Выходит из ближайшего цикла или switch — break;
55   Ветка EAppMsgType::YesNoYesAllNoAll
56     Записывает в ConfirmResult значение EAppReturnType::Yes
57     Записывает в CancelResult значение EAppReturnType::No
58     Выходит из ближайшего цикла или switch — break;
59   Ветка EAppMsgType::YesNoYesAllNoAllCancel
60     Записывает в ConfirmResult значение EAppReturnType::Yes
61     Записывает в CancelResult значение EAppReturnType::Cancel
62     Выходит из ближайшего цикла или switch — break;
63   Ветка EAppMsgType::YesNoYesAll
64     Записывает в ConfirmResult значение EAppReturnType::Yes
65     Записывает в CancelResult значение EAppReturnType::No
66     Выходит из ближайшего цикла или switch — break;
67   Ветка default
68     Выходит из ближайшего цикла или switch — break;
72 Объявляет — const EAppReturnType::Type LocalConfirmResult = ConfirmResult;
76 Записывает в CommandList значение MakeShared<FUICommandList>()
77 Вызывает CommandList->MapAction(FDialogCommands::Get().Cancel, FUIAction( FSimpleDelegate::CreateSPLambda(this, [this]() { HandleButtonResult(CancelResult); }), FCanExecuteAction::CreateSP(this, &SEditorUtilityDialog::CanExecuteHotkey) ) )
83 Вызывает CommandList->MapAction(FDialogCommands::Get().Confirm, FUIAction( FSimpleDelegate::CreateSPLambda(this, [this, LocalConfirmResult]() { HandleButtonResult(LocalConfirmResult); }), FCanExecuteAction::CreateSP(this, &SEditorUtilityDialog::CanExecuteHotkey) ) )
90 Объявляет — const FVector2D DialogSize = InArgs._ClientSize;
92 Вызывает SWindow::Construct(SWindow::FArguments() .Title(InArgs._Title) .ClientSize(DialogSize) .SizingRule(DialogSize.IsNearlyZero() ? ESizingRule::Autosized : ESizingRule::UserSized) .SupportsMaximize(false) .SupportsMinimize(false) [ SNew(SBorder) .Padding(FMargin(4.f)) .BorderImage(FAppStyle::Get().GetBrush("ToolPanel.GroupBorder")) [ SAssignNew(ContentBox, SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ SNullWidget::NullWidget ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Right) .Padding(FMargin(0.f, 8.f, 0.f, 0.f)) [ CreateButtonBar(InArgs._ButtonLayout) ] ] ] )
122 Вызывает GetOnWindowClosedEvent().AddSPLambda(this, [this](const TSharedRef<SWindow>& ClosedWindow) { HandleWindowClosed(ClosedWindow); })
```

<a id="sym-1013209"></a>

## SEditorUtilityDialog::Construct::__anon1e6762a50102

Source/Editor/Blutility/Private/SEditorUtilityDialog.cpp, строка 79 · function

```
SEditorUtilityDialog::Construct::__anon1e6762a50102()
```

Лямбда AST · строки 79–79

```
79 Захват лямбды — [this]
79 Вызывает HandleButtonResult(CancelResult)
```

<a id="sym-1013210"></a>

## SEditorUtilityDialog::Construct::__anon1e6762a50202

Source/Editor/Blutility/Private/SEditorUtilityDialog.cpp, строка 85 · function

```
SEditorUtilityDialog::Construct::__anon1e6762a50202()
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [this, LocalConfirmResult]
85 Вызывает HandleButtonResult(LocalConfirmResult)
```

<a id="sym-1013211"></a>

## SEditorUtilityDialog::Construct::__anon1e6762a50302

Source/Editor/Blutility/Private/SEditorUtilityDialog.cpp, строка 123 · function

```
SEditorUtilityDialog::Construct::__anon1e6762a50302(const TSharedRef<SWindow>& ClosedWindow)
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — [this]
124 Вызывает HandleWindowClosed(ClosedWindow)
```

<a id="sym-1013212"></a>

## SEditorUtilityDialog::SetContent

Source/Editor/Blutility/Private/SEditorUtilityDialog.cpp, строка 128 · function

```
void SEditorUtilityDialog::SetContent(UEditorUtilityDialogWidget * InWidget)
```

AST · строки 128–170

```
130 Вызывает check(InWidget)
136 Если (ContentBox.IsValid())
138   Операция — ContentBox->GetSlot(0) [ SNullWidget::NullWidget ]
144 Если (UEditorUtilityDialogWidget* OldWidget = HostedWidget.Get())
151   Если (!OldWidget->HasAnyFlags(RF_NewerVersionExists | RF_BeginDestroyed | RF_FinishDestroyed))
153     Вызывает OldWidget->Rename(nullptr, GetTransientPackage(), REN_DoNotDirty | REN_DontCreateRedirectors | REN_NonTransactional)
158 Вызывает HostedWidget.Reset(InWidget)
159 Вызывает InWidget->SetOwningDialog(SharedThis(this))
161 Если (ContentBox.IsValid())
163   Операция — ContentBox->GetSlot(0) [ InWidget->TakeWidget() ]
169 Вызывает SubscribeToBlueprintCompile(InWidget)
```

<a id="sym-1013213"></a>

## SEditorUtilityDialog::CreateHostedWidget

Source/Editor/Blutility/Private/SEditorUtilityDialog.cpp, строка 172 · function

```
UEditorUtilityDialogWidget * SEditorUtilityDialog::CreateHostedWidget(TSubclassOf<UEditorUtilityDialogWidget> WidgetClass)
```

AST · строки 172–196

```
174 Если (!WidgetClass)
176   Вызывает UE_LOGF(LogEditorUtilityBlueprint, Error, "CreateHostedWidget: WidgetClass is null.")
177   Возвращает nullptr
180 Объявляет — UWorld* World = GEditor ? GEditor->GetEditorWorldContext().World() : nullptr;
181 Если (!World)
183   Вызывает UE_LOGF(LogEditorUtilityBlueprint, Error, "CreateHostedWidget: No editor world available.")
184   Возвращает nullptr
187 Объявляет — UEditorUtilityDialogWidget* Widget = CreateWidget<UEditorUtilityDialogWidget>(World, WidgetClass);
188 Если (!Widget)
190   Вызывает UE_LOGF(LogEditorUtilityBlueprint, Error, "CreateHostedWidget: Failed to create widget of class %ls.", *WidgetClass->GetName())
191   Возвращает nullptr
194 Вызывает Widget->SetFlags(RF_Transient)
195 Возвращает Widget
```

<a id="sym-1013214"></a>

## SEditorUtilityDialog::SubscribeToBlueprintCompile

Source/Editor/Blutility/Private/SEditorUtilityDialog.cpp, строка 198 · function

```
void SEditorUtilityDialog::SubscribeToBlueprintCompile(UEditorUtilityDialogWidget * ForWidget)
```

AST · строки 198–218

```
200 Вызывает UnsubscribeFromBlueprintCompile()
202 Если (!ForWidget)
204   Завершает вызов без значения
210 Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(ForWidget->GetClass()->ClassGeneratedBy);
211 Если (!Blueprint)
213   Завершает вызов без значения
216 Записывает в WatchedBlueprint значение Blueprint
217 Записывает в OnBlueprintCompiledHandle значение Blueprint->OnCompiled().AddSP(this, &SEditorUtilityDialog::HandleHostedBlueprintCompiled)
```

<a id="sym-1013215"></a>

## SEditorUtilityDialog::UnsubscribeFromBlueprintCompile

Source/Editor/Blutility/Private/SEditorUtilityDialog.cpp, строка 220 · function

```
void SEditorUtilityDialog::UnsubscribeFromBlueprintCompile()
```

AST · строки 220–228

```
222 Если (UBlueprint* Blueprint = WatchedBlueprint.Get())
224   Вызывает Blueprint->OnCompiled().Remove(OnBlueprintCompiledHandle)
226 Вызывает OnBlueprintCompiledHandle.Reset()
227 Вызывает WatchedBlueprint.Reset()
```

<a id="sym-1013216"></a>

## SEditorUtilityDialog::HandleHostedBlueprintCompiled

Source/Editor/Blutility/Private/SEditorUtilityDialog.cpp, строка 230 · function

```
void SEditorUtilityDialog::HandleHostedBlueprintCompiled(UBlueprint * RecompiledBlueprint)
```

AST · строки 230–282

```
235 Если (bIsClosing)
237   Завершает вызов без значения
242 Объявляет — UClass* NewClass = nullptr;
243 Если (RecompiledBlueprint)
245   Записывает в NewClass значение RecompiledBlueprint->GeneratedClass
248 Объявляет — UEditorUtilityDialogWidget* NewWidget = CreateHostedWidget(NewClass);
249 Если (!NewWidget)
254   Если (ContentBox.IsValid())
256     Операция — ContentBox->GetSlot(0) [ SNullWidget::NullWidget ]
266   Вызывает HostedWidget.Reset()
271   Вызывает OnWidgetRebuiltDelegate.Broadcast(nullptr)
273   Вызывает HandleButtonResult(CancelResult)
274   Завершает вызов без значения
277 Вызывает SetContent(NewWidget)
278 Вызывает NewWidget->OnDialogOpened()
281 Вызывает OnWidgetRebuiltDelegate.Broadcast(NewWidget)
```

<a id="sym-1013217"></a>

## SEditorUtilityDialog::ShowModal

Source/Editor/Blutility/Private/SEditorUtilityDialog.cpp, строка 284 · function

```
EAppReturnType::Type SEditorUtilityDialog::ShowModal()
```

AST · строки 284–305

```
286 Если (!FApp::IsUnattended() && !GIsRunningUnattendedScript && FSlateApplication::IsInitialized())
288   Вызывает FSlateApplication::Get().AddModalWindow( SharedThis(this), FGlobalTabmanager::Get()->GetRootWindow())
292 Иначе
296   Если (UEditorUtilityDialogWidget* Widget = HostedWidget.Get())
298     Вызывает Widget->OnDialogButtonPressed(CancelResult)
299     Вызывает Widget->OnDialogCancelled()
301   Вызывает UE_LOGF(LogEditorUtilityBlueprint, Warning, "SEditorUtilityDialog::ShowModal called in unattended mode, returning default Cancel.")
304 Возвращает LastPressedButton
```

<a id="sym-1013218"></a>

## SEditorUtilityDialog::Show

Source/Editor/Blutility/Private/SEditorUtilityDialog.cpp, строка 307 · function

```
void SEditorUtilityDialog::Show(FOnEditorUtilityDialogSlateClosedNative InOnClosed)
```

AST · строки 307–321

```
309 Записывает в OnClosedDelegate значение InOnClosed
311 Если (!FApp::IsUnattended() && !GIsRunningUnattendedScript && FSlateApplication::IsInitialized())
313   Вызывает FSlateApplication::Get().AddWindow( SharedThis(this), true)
316 Иначе
318   Вызывает OnClosedDelegate.ExecuteIfBound(LastPressedButton)
319   Вызывает UE_LOGF(LogEditorUtilityBlueprint, Warning, "SEditorUtilityDialog::Show called in unattended mode, firing OnClosed immediately.")
```

<a id="sym-1013219"></a>

## SEditorUtilityDialog::CloseWithResult

Source/Editor/Blutility/Private/SEditorUtilityDialog.cpp, строка 323 · function

```
void SEditorUtilityDialog::CloseWithResult(EAppReturnType::Type Result)
```

Передаёт управление HandleButtonResult с аргументами Result. Сам вызов записан как отдельная инструкция.

AST · строки 323–326

```
325 Вызывает HandleButtonResult(Result)
```

<a id="sym-1013220"></a>

## SEditorUtilityDialog::OnKeyDown

Source/Editor/Blutility/Private/SEditorUtilityDialog.cpp, строка 328 · function

```
FReply SEditorUtilityDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 328–335

```
330 Если (CommandList->ProcessCommandBindings(InKeyEvent))
332   Возвращает FReply::Handled()
334 Возвращает SWindow::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-1013221"></a>

## SEditorUtilityDialog::CreateButtonBar

Source/Editor/Blutility/Private/SEditorUtilityDialog.cpp, строка 337 · function

```
TSharedRef<SWidget> SEditorUtilityDialog::CreateButtonBar(EAppMsgType::Type MsgType)
```

AST · строки 337–408

```
339 Объявляет — TSharedRef<SHorizontalBox> ButtonBox = SNew(SHorizontalBox);
341 Объявляет — auto AddButton = [this, &ButtonBox](const FText& Label, EAppReturnType::Type Result, bool bIsPrimary = false) { const FButtonStyle* Style = bIsPrimary ? &FAppStyle::Get().GetWidgetStyle<FButtonStyle>("PrimaryButton") : &FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button"); ButtonBox->AddSlot() .AutoWidth() .Padding(FAppStyle::Get().GetMargin("StandardDialog.SlotPadding")) [ SNew(SButton) .ButtonStyle(Style) .OnClicked_Lambda([this, Result]() { return OnButtonClicked(Result); }) [ SNew(STextBlock) .Text(Label) ] ]; };
361 Выбор ветви — switch (MsgType)
363   Ветка EAppMsgType::Ok
364     Вызывает AddButton(LOCTEXT("Ok", "OK"), EAppReturnType::Ok, true)
365     Выходит из ближайшего цикла или switch — break;
366   Ветка EAppMsgType::YesNo
367     Вызывает AddButton(LOCTEXT("Yes", "Yes"), EAppReturnType::Yes, true)
368     Вызывает AddButton(LOCTEXT("No", "No"), EAppReturnType::No)
369     Выходит из ближайшего цикла или switch — break;
370   Ветка EAppMsgType::OkCancel
371     Вызывает AddButton(LOCTEXT("Ok", "OK"), EAppReturnType::Ok, true)
372     Вызывает AddButton(LOCTEXT("Cancel", "Cancel"), EAppReturnType::Cancel)
373     Выходит из ближайшего цикла или switch — break;
374   Ветка EAppMsgType::YesNoCancel
375     Вызывает AddButton(LOCTEXT("Yes", "Yes"), EAppReturnType::Yes, true)
376     Вызывает AddButton(LOCTEXT("No", "No"), EAppReturnType::No)
377     Вызывает AddButton(LOCTEXT("Cancel", "Cancel"), EAppReturnType::Cancel)
378     Выходит из ближайшего цикла или switch — break;
379   Ветка EAppMsgType::CancelRetryContinue
380     Вызывает AddButton(LOCTEXT("Continue", "Continue"), EAppReturnType::Continue, true)
381     Вызывает AddButton(LOCTEXT("Retry", "Retry"), EAppReturnType::Retry)
382     Вызывает AddButton(LOCTEXT("Cancel", "Cancel"), EAppReturnType::Cancel)
383     Выходит из ближайшего цикла или switch — break;
384   Ветка EAppMsgType::YesNoYesAllNoAll
385     Вызывает AddButton(LOCTEXT("Yes", "Yes"), EAppReturnType::Yes, true)
386     Вызывает AddButton(LOCTEXT("No", "No"), EAppReturnType::No)
387     Вызывает AddButton(LOCTEXT("YesAll", "Yes All"), EAppReturnType::YesAll)
388     Вызывает AddButton(LOCTEXT("NoAll", "No All"), EAppReturnType::NoAll)
389     Выходит из ближайшего цикла или switch — break;
390   Ветка EAppMsgType::YesNoYesAllNoAllCancel
391     Вызывает AddButton(LOCTEXT("Yes", "Yes"), EAppReturnType::Yes, true)
392     Вызывает AddButton(LOCTEXT("No", "No"), EAppReturnType::No)
393     Вызывает AddButton(LOCTEXT("YesAll", "Yes All"), EAppReturnType::YesAll)
394     Вызывает AddButton(LOCTEXT("NoAll", "No All"), EAppReturnType::NoAll)
395     Вызывает AddButton(LOCTEXT("Cancel", "Cancel"), EAppReturnType::Cancel)
396     Выходит из ближайшего цикла или switch — break;
397   Ветка EAppMsgType::YesNoYesAll
398     Вызывает AddButton(LOCTEXT("Yes", "Yes"), EAppReturnType::Yes, true)
399     Вызывает AddButton(LOCTEXT("No", "No"), EAppReturnType::No)
400     Вызывает AddButton(LOCTEXT("YesAll", "Yes All"), EAppReturnType::YesAll)
401     Выходит из ближайшего цикла или switch — break;
402   Ветка default
403     Вызывает AddButton(LOCTEXT("Ok", "OK"), EAppReturnType::Ok, true)
404     Выходит из ближайшего цикла или switch — break;
407 Возвращает ButtonBox
```

<a id="sym-1013222"></a>

## SEditorUtilityDialog::CreateButtonBar::__anon1e6762a50402

Source/Editor/Blutility/Private/SEditorUtilityDialog.cpp, строка 342 · function

```
SEditorUtilityDialog::CreateButtonBar::__anon1e6762a50402(const FText& Label, EAppReturnType::Type Result, bool bIsPrimary = false)
```

Лямбда AST · строки 342–359

```
341 Захват лямбды — [this, &ButtonBox]
343 Объявляет — const FButtonStyle* Style = bIsPrimary ? &FAppStyle::Get().GetWidgetStyle<FButtonStyle>("PrimaryButton") : &FAppStyle::Get().GetWidgetStyle<FButtonStyle>("Button");
347 Операция — ButtonBox->AddSlot() .AutoWidth() .Padding(FAppStyle::Get().GetMargin("StandardDialog.SlotPadding")) [ SNew(SButton) .ButtonStyle(Style) .OnClicked_Lambda([this, Result]() { return OnButtonClicked(Result); }) [ SNew(STextBlock) .Text(Label) ] ]
```

<a id="sym-1013223"></a>

## SEditorUtilityDialog::CreateButtonBar::__anon1e6762a50402::__anon1e6762a50502

Source/Editor/Blutility/Private/SEditorUtilityDialog.cpp, строка 353 · function

```
SEditorUtilityDialog::CreateButtonBar::__anon1e6762a50402::__anon1e6762a50502()
```

Лямбда AST · строки 353–353

```
353 Захват лямбды — [this, Result]
353 Возвращает OnButtonClicked(Result)
```

<a id="sym-1013224"></a>

## SEditorUtilityDialog::OnButtonClicked

Source/Editor/Blutility/Private/SEditorUtilityDialog.cpp, строка 410 · function

```
FReply SEditorUtilityDialog::OnButtonClicked(EAppReturnType::Type Result)
```

AST · строки 410–414

```
412 Вызывает HandleButtonResult(Result)
413 Возвращает FReply::Handled()
```

<a id="sym-1013225"></a>

## SEditorUtilityDialog::HandleButtonResult

Source/Editor/Blutility/Private/SEditorUtilityDialog.cpp, строка 416 · function

```
void SEditorUtilityDialog::HandleButtonResult(EAppReturnType::Type Result)
```

AST · строки 416–441

```
418 Если (bIsClosing)
420   Завершает вызов без значения
422 Записывает в bIsClosing значение true
424 Записывает в LastPressedButton значение Result
426 Если (UEditorUtilityDialogWidget* Widget = HostedWidget.Get())
428   Вызывает Widget->OnDialogButtonPressed(Result)
430   Если (IsPositiveResult(Result))
432     Вызывает Widget->OnDialogConfirmed()
434   Иначе
436     Вызывает Widget->OnDialogCancelled()
440 Вызывает RequestDestroyWindow()
```

<a id="sym-1013226"></a>

## SEditorUtilityDialog::HandleWindowClosed

Source/Editor/Blutility/Private/SEditorUtilityDialog.cpp, строка 443 · function

```
void SEditorUtilityDialog::HandleWindowClosed(const TSharedRef<SWindow> &)
```

AST · строки 443–463

```
448 Вызывает UnsubscribeFromBlueprintCompile()
450 Если (!bIsClosing)
452   Записывает в bIsClosing значение true
453   Записывает в LastPressedButton значение CancelResult
455   Если (UEditorUtilityDialogWidget* Widget = HostedWidget.Get())
457     Вызывает Widget->OnDialogButtonPressed(CancelResult)
458     Вызывает Widget->OnDialogCancelled()
462 Вызывает OnClosedDelegate.ExecuteIfBound(LastPressedButton)
```

<a id="sym-1013227"></a>

## SEditorUtilityDialog::CanExecuteHotkey

Source/Editor/Blutility/Private/SEditorUtilityDialog.cpp, строка 465 · function

```
bool SEditorUtilityDialog::CanExecuteHotkey() const
```

Возвращает результат применения оператора ! к bIsClosing.

AST · строки 465–468

```
467 Возвращает !bIsClosing
```

<a id="sym-1013228"></a>

## SEditorUtilityDialog::IsPositiveResult

Source/Editor/Blutility/Private/SEditorUtilityDialog.cpp, строка 470 · function

```
bool SEditorUtilityDialog::IsPositiveResult(EAppReturnType::Type Result)
```

AST · строки 470–483

```
472 Выбор ветви — switch (Result)
474   Ветка EAppReturnType::Ok
475   Ветка EAppReturnType::Yes
476   Ветка EAppReturnType::YesAll
477   Ветка EAppReturnType::Retry
478   Ветка EAppReturnType::Continue
479     Возвращает true
480   Ветка default
481     Возвращает false
```

<a id="sym-1013229"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/Blutility/Private/SEditorUtilityDialog.h, строка 17 · prototype

```
DECLARE_DELEGATE_OneParam(FOnEditorUtilityDialogSlateClosedNative,EAppReturnType::Type)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnEditorUtilityDialogSlateClosedNative,EAppReturnType::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1013230"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Source/Editor/Blutility/Private/SEditorUtilityDialog.h, строка 25 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnEditorUtilityDialogWidgetRebuilt,UEditorUtilityDialogWidget *)
```

Явное объявление · строки 25–25

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditorUtilityDialogWidgetRebuilt,UEditorUtilityDialogWidget *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1013231"></a>

## SEditorUtilityDialog::SLATE_BEGIN_ARGS

Source/Editor/Blutility/Private/SEditorUtilityDialog.h, строка 36 · function

```
SEditorUtilityDialog::SLATE_BEGIN_ARGS(SEditorUtilityDialog)
```

AST · строки 36–39

```
37 Инициализирует — : _ButtonLayout(EAppMsgType::OkCancel) , _ClientSize(FVector2D::ZeroVector)
39 Пустое тело функции.
```

<a id="sym-1013232"></a>

## SEditorUtilityDialog::SLATE_ARGUMENT

Source/Editor/Blutility/Private/SEditorUtilityDialog.h, строка 40 · prototype

```
SEditorUtilityDialog::SLATE_ARGUMENT(FText,Title)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1013233"></a>

## SEditorUtilityDialog::Construct

Source/Editor/Blutility/Private/SEditorUtilityDialog.h, строка 47 · prototype

```
void SEditorUtilityDialog::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013208)

<a id="sym-1013234"></a>

## SEditorUtilityDialog::SetContent

Source/Editor/Blutility/Private/SEditorUtilityDialog.h, строка 55 · prototype

```
void SEditorUtilityDialog::SetContent(UEditorUtilityDialogWidget * InWidget)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013212)

Комментарий исходника

```
Host the given widget in this dialog. Safe to call multiple times:
tears down any prior hosted widget, installs the new one, wires ownership,
and (re)subscribes to the widget's Blueprint compile delegate so the dialog
rebuilds its content when the user recompiles the widget Blueprint.
```

<a id="sym-1013235"></a>

## SEditorUtilityDialog::ShowModal

Source/Editor/Blutility/Private/SEditorUtilityDialog.h, строка 57 · prototype

```
EAppReturnType::Type SEditorUtilityDialog::ShowModal()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013217)

<a id="sym-1013236"></a>

## SEditorUtilityDialog::Show

Source/Editor/Blutility/Private/SEditorUtilityDialog.h, строка 58 · prototype

```
void SEditorUtilityDialog::Show(FOnEditorUtilityDialogSlateClosedNative OnClosed)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013218)

<a id="sym-1013237"></a>

## SEditorUtilityDialog::CloseWithResult

Source/Editor/Blutility/Private/SEditorUtilityDialog.h, строка 59 · prototype

```
void SEditorUtilityDialog::CloseWithResult(EAppReturnType::Type Result)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013219)

<a id="sym-1013238"></a>

## SEditorUtilityDialog::GetResult

Source/Editor/Blutility/Private/SEditorUtilityDialog.h, строка 60 · function

```
EAppReturnType::Type SEditorUtilityDialog::GetResult() const
```

AST · строки 60–60

```
60 Возвращает LastPressedButton
```

<a id="sym-1013239"></a>

## SEditorUtilityDialog::GetHostedWidget

Source/Editor/Blutility/Private/SEditorUtilityDialog.h, строка 63 · function

```
UEditorUtilityDialogWidget * SEditorUtilityDialog::GetHostedWidget() const
```

Возвращает результат HostedWidget.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает HostedWidget.Get()
```

<a id="sym-1013240"></a>

## SEditorUtilityDialog::GetOnWidgetRebuilt

Source/Editor/Blutility/Private/SEditorUtilityDialog.h, строка 66 · function

```
FOnEditorUtilityDialogWidgetRebuilt & SEditorUtilityDialog::GetOnWidgetRebuilt()
```

Границы Ctags · строки 66–66

```
66 Возвращает OnWidgetRebuiltDelegate
```

<a id="sym-1013241"></a>

## SEditorUtilityDialog::CreateHostedWidget

Source/Editor/Blutility/Private/SEditorUtilityDialog.h, строка 73 · prototype

```
UEditorUtilityDialogWidget * SEditorUtilityDialog::CreateHostedWidget(TSubclassOf<UEditorUtilityDialogWidget> WidgetClass)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013213)

Комментарий исходника

```
Create a dialog widget instance suitable for hosting in an SEditorUtilityDialog.
Single source of truth for world resolution, CreateWidget, RF_Transient flagging,
and error logging. Returns nullptr and logs on failure.
```

<a id="sym-1013242"></a>

## SEditorUtilityDialog::OnKeyDown

Source/Editor/Blutility/Private/SEditorUtilityDialog.h, строка 75 · prototype

```
FReply SEditorUtilityDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013220)

<a id="sym-1013243"></a>

## SEditorUtilityDialog::CreateButtonBar

Source/Editor/Blutility/Private/SEditorUtilityDialog.h, строка 78 · prototype

```
TSharedRef<SWidget> SEditorUtilityDialog::CreateButtonBar(EAppMsgType::Type MsgType)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013221)

<a id="sym-1013244"></a>

## SEditorUtilityDialog::OnButtonClicked

Source/Editor/Blutility/Private/SEditorUtilityDialog.h, строка 79 · prototype

```
FReply SEditorUtilityDialog::OnButtonClicked(EAppReturnType::Type Result)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013224)

<a id="sym-1013245"></a>

## SEditorUtilityDialog::HandleButtonResult

Source/Editor/Blutility/Private/SEditorUtilityDialog.h, строка 80 · prototype

```
void SEditorUtilityDialog::HandleButtonResult(EAppReturnType::Type Result)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013225)

<a id="sym-1013246"></a>

## SEditorUtilityDialog::HandleWindowClosed

Source/Editor/Blutility/Private/SEditorUtilityDialog.h, строка 81 · prototype

```
void SEditorUtilityDialog::HandleWindowClosed(const TSharedRef<SWindow> & ClosedWindow)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013226)

<a id="sym-1013247"></a>

## SEditorUtilityDialog::CanExecuteHotkey

Source/Editor/Blutility/Private/SEditorUtilityDialog.h, строка 82 · prototype

```
bool SEditorUtilityDialog::CanExecuteHotkey() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013227)

<a id="sym-1013248"></a>

## SEditorUtilityDialog::IsPositiveResult

Source/Editor/Blutility/Private/SEditorUtilityDialog.h, строка 83 · prototype

```
bool SEditorUtilityDialog::IsPositiveResult(EAppReturnType::Type Result)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013228)

<a id="sym-1013249"></a>

## SEditorUtilityDialog::SubscribeToBlueprintCompile

Source/Editor/Blutility/Private/SEditorUtilityDialog.h, строка 86 · prototype

```
void SEditorUtilityDialog::SubscribeToBlueprintCompile(UEditorUtilityDialogWidget * ForWidget)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013214)

Комментарий исходника

```
Subscribe to the hosted widget's UBlueprint::OnCompiled so we can rebuild on recompile. Idempotent.
```

<a id="sym-1013250"></a>

## SEditorUtilityDialog::UnsubscribeFromBlueprintCompile

Source/Editor/Blutility/Private/SEditorUtilityDialog.h, строка 89 · prototype

```
void SEditorUtilityDialog::UnsubscribeFromBlueprintCompile()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013215)

Комментарий исходника

```
Unsubscribe from the currently-watched UBlueprint's OnCompiled delegate, if any.
```

<a id="sym-1013251"></a>

## SEditorUtilityDialog::HandleHostedBlueprintCompiled

Source/Editor/Blutility/Private/SEditorUtilityDialog.h, строка 92 · prototype

```
void SEditorUtilityDialog::HandleHostedBlueprintCompiled(UBlueprint * RecompiledBlueprint)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013216)

Комментарий исходника

```
Rebuild-on-compile handler. Replaces the hosted widget with a fresh instance of the recompiled class.
```

<a id="sym-1013252"></a>

## UToolMenuWidget::UToolMenuWidget

Source/Editor/Blutility/Private/ToolMenuWidget.cpp, строка 15 · function

```
UToolMenuWidget::UToolMenuWidget(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–25

```
16 Инициализирует — : Super(ObjectInitializer) , MenuName("MenuBar") , MenuType(EMultiBoxType::MenuBar)
20 Если (MyToolMenu == SNullWidget::NullWidget)
22   Записывает в MyToolMenu значение SNew(SSpacer)
24 Вызывает UpdateFullMenuName()
```

<a id="sym-1013253"></a>

## UToolMenuWidget::RebuildWidget

Source/Editor/Blutility/Private/ToolMenuWidget.cpp, строка 27 · function

```
TSharedRef<SWidget> UToolMenuWidget::RebuildWidget()
```

AST · строки 27–37

```
29 Если (!UToolMenus::Get()->IsMenuRegistered(FullMenuName))
31   Объявляет — UToolMenu* ToolBar = UToolMenus::Get()->RegisterMenu(FullMenuName, NAME_None, MenuType);
34 Объявляет — FToolMenuContext MenuContext;
35 Записывает в MyToolMenu значение UToolMenus::Get()->GenerateWidget(FullMenuName, MenuContext)
36 Возвращает MyToolMenu
```

<a id="sym-1013254"></a>

## UToolMenuWidget::UpdateFullMenuName

Source/Editor/Blutility/Private/ToolMenuWidget.cpp, строка 39 · function

```
void UToolMenuWidget::UpdateFullMenuName()
```

AST · строки 39–60

```
41 Если (HasAnyFlags(RF_ClassDefaultObject))
43   Завершает вызов без значения
48 Объявляет — UEditorUtilityWidgetBlueprint* EUWBlueprintOuter = GetTypedOuter<UEditorUtilityWidgetBlueprint>();
49 Объявляет — UEditorUtilityWidget* EUWOuter = GetTypedOuter<UEditorUtilityWidget>();
51 Если (EUWBlueprintOuter)
53   Записывает в FullMenuName значение FName(*(FString::Format(TEXT("{0}.{1}"), { *(EUWBlueprintOuter->GetName()), *MenuName })))
55 Иначе
55   Если (EUWOuter)
57     Объявляет — FString PackageName = EUWOuter->GetArchetype()->GetPackage()->GetName();
58     Записывает в FullMenuName значение FName(*(FString::Format(TEXT("{0}.{1}"), { *(FPaths::GetBaseFilename(PackageName)), *MenuName })))
```

<a id="sym-1013255"></a>

## UToolMenuWidget::PostInitProperties

Source/Editor/Blutility/Private/ToolMenuWidget.cpp, строка 64 · function

```
void UToolMenuWidget::PostInitProperties()
```

AST · строки 64–72

```
66 Вызывает Super::PostInitProperties()
68 Если (IsValidChecked(this))
70   Вызывает UpdateFullMenuName()
```

<a id="sym-1013256"></a>

## UToolMenuWidget::PostEditChangeProperty

Source/Editor/Blutility/Private/ToolMenuWidget.cpp, строка 74 · function

```
void UToolMenuWidget::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 74–90

```
76 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
78 Если (PropertyChangedEvent.Property)
80   Объявляет — static const FName MenuNameProp("MenuName");
82   Объявляет — FName PropertyName = PropertyChangedEvent.Property->GetFName();
84   Если (PropertyName == MenuNameProp)
86     Вызывает UpdateFullMenuName()
```

<a id="sym-1013257"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Editor/Blutility/Public/AsyncCaptureScene.h, строка 26 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnAsyncCaptureSceneComplete,UTextureRenderTarget2D *,Texture)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAsyncCaptureSceneComplete,UTextureRenderTarget2D *,Texture). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1013258"></a>

## UAsyncCaptureScene::UAsyncCaptureScene

Source/Editor/Blutility/Public/AsyncCaptureScene.h, строка 34 · prototype

```
UAsyncCaptureScene::UAsyncCaptureScene()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012871)

<a id="sym-1013259"></a>

## UAsyncCaptureScene::CaptureSceneAsync

Source/Editor/Blutility/Public/AsyncCaptureScene.h, строка 37 · prototype

```
UAsyncCaptureScene * UAsyncCaptureScene::CaptureSceneAsync(UCameraComponent * ViewCamera,TSubclassOf<ASceneCapture2D> SceneCaptureClass,int ResX,int ResY)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012872)

<a id="sym-1013260"></a>

## UAsyncCaptureScene::CaptureSceneWithWarmupAsync

Source/Editor/Blutility/Public/AsyncCaptureScene.h, строка 40 · prototype

```
UAsyncCaptureScene * UAsyncCaptureScene::CaptureSceneWithWarmupAsync(UCameraComponent * ViewCamera,TSubclassOf<ASceneCapture2D> SceneCaptureClass,int ResX,int ResY,int WarmUpFrames)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012873)

<a id="sym-1013261"></a>

## UAsyncCaptureScene::Activate

Source/Editor/Blutility/Public/AsyncCaptureScene.h, строка 42 · prototype

```
void UAsyncCaptureScene::Activate()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012875)

<a id="sym-1013262"></a>

## UAsyncCaptureScene::NotifyComplete

Source/Editor/Blutility/Public/AsyncCaptureScene.h, строка 50 · prototype

```
void UAsyncCaptureScene::NotifyComplete(UTextureRenderTarget2D * InTexture)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012876)

<a id="sym-1013263"></a>

## UAsyncCaptureScene::Start

Source/Editor/Blutility/Public/AsyncCaptureScene.h, строка 51 · prototype

```
void UAsyncCaptureScene::Start(UCameraComponent * ViewCamera,TSubclassOf<ASceneCapture2D> SceneCaptureClass,int ResX,int ResY,int InWarmUpFrames)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012874)

<a id="sym-1013264"></a>

## UAsyncCaptureScene::FinishLoadingBeforeScreenshot

Source/Editor/Blutility/Public/AsyncCaptureScene.h, строка 52 · prototype

```
void UAsyncCaptureScene::FinishLoadingBeforeScreenshot()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012877)

<a id="sym-1013265"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Editor/Blutility/Public/AsyncImageExport.h, строка 26 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnExportImageAsyncComplete,bool,bSuccess)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnExportImageAsyncComplete,bool,bSuccess). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1013266"></a>

## UAsyncImageExport::UAsyncImageExport

Source/Editor/Blutility/Public/AsyncImageExport.h, строка 34 · prototype

```
UAsyncImageExport::UAsyncImageExport()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012878)

<a id="sym-1013267"></a>

## UAsyncImageExport::ExportImageAsync

Source/Editor/Blutility/Public/AsyncImageExport.h, строка 37 · prototype

```
UAsyncImageExport * UAsyncImageExport::ExportImageAsync(UTexture * Texture,const FString & OutputFile,int Quality=100)
```

Реализация для этой записи пока не установлена.

<a id="sym-1013268"></a>

## UAsyncImageExport::Activate

Source/Editor/Blutility/Public/AsyncImageExport.h, строка 39 · prototype

```
void UAsyncImageExport::Activate()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012881)

<a id="sym-1013269"></a>

## UAsyncImageExport::NotifyComplete

Source/Editor/Blutility/Public/AsyncImageExport.h, строка 47 · prototype

```
void UAsyncImageExport::NotifyComplete(bool bSuccess)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012887)

<a id="sym-1013270"></a>

## UAsyncImageExport::Start

Source/Editor/Blutility/Public/AsyncImageExport.h, строка 48 · prototype

```
void UAsyncImageExport::Start(UTexture * Texture,const FString & OutputFile)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012880)

<a id="sym-1013271"></a>

## UAsyncImageExport::ReadPixelsFromRT

Source/Editor/Blutility/Public/AsyncImageExport.h, строка 49 · prototype

```
void UAsyncImageExport::ReadPixelsFromRT(UTextureRenderTarget2D * InRT,TArray<FColor> * OutPixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1013272"></a>

## UAsyncImageExport::ExportImage

Source/Editor/Blutility/Public/AsyncImageExport.h, строка 50 · prototype

```
void UAsyncImageExport::ExportImage(TArray<FColor> && RawPixels,FIntPoint ImageSize)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012885)

<a id="sym-1013273"></a>

## UAsyncRegisterAndExecuteTask::UAsyncRegisterAndExecuteTask

Source/Editor/Blutility/Public/AsyncRegisterAndExecuteTask.h, строка 22 · prototype

```
UAsyncRegisterAndExecuteTask::UAsyncRegisterAndExecuteTask()
```

[Разбор связанной реализации](symbols-1013.md#sym-1012888)

<a id="sym-1013274"></a>

## UAsyncRegisterAndExecuteTask::RegisterAndExecuteTask

Source/Editor/Blutility/Public/AsyncRegisterAndExecuteTask.h, строка 25 · prototype

```
UAsyncRegisterAndExecuteTask * UAsyncRegisterAndExecuteTask::RegisterAndExecuteTask(UEditorUtilityTask * Task,UEditorUtilityTask * OptionalParentTask=nullptr)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012889)

<a id="sym-1013275"></a>

## UAsyncRegisterAndExecuteTask::Start

Source/Editor/Blutility/Public/AsyncRegisterAndExecuteTask.h, строка 34 · prototype

```
void UAsyncRegisterAndExecuteTask::Start(UEditorUtilityTask * Task,UEditorUtilityTask * OptionalParentTask)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012890)

<a id="sym-1013276"></a>

## UAsyncRegisterAndExecuteTask::HandleFinished

Source/Editor/Blutility/Public/AsyncRegisterAndExecuteTask.h, строка 38 · prototype

```
void UAsyncRegisterAndExecuteTask::HandleFinished(UEditorUtilityTask * Task)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012891)

<a id="sym-1013277"></a>

## FBlutilityMenuExtensions::GetBlutilityClasses

Source/Editor/Blutility/Public/BlutilityMenuExtensions.h, строка 36 · prototype

```
UE_API void FBlutilityMenuExtensions::GetBlutilityClasses(TArray<FAssetData> & OutAssets,FTopLevelAssetPath InClassName)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012933)

Комментарий исходника

```
Helper function to get all Blutility classes derived from the specified class name
```

<a id="sym-1013278"></a>

## FBlutilityMenuExtensions::CreateActorBlutilityActionsMenu

Source/Editor/Blutility/Public/BlutilityMenuExtensions.h, строка 39 · prototype

```
void FBlutilityMenuExtensions::CreateActorBlutilityActionsMenu(FToolMenuSection & InSection,TMap<TSharedRef<FAssetActionUtilityPrototype>,TSet<int32>> Utils,const TArray<AActor * > SelectedSupportedActors)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012935)

Комментарий исходника

```
Helper function that populates a menu based on the exposed functions in a set of Blutility objects
```

<a id="sym-1013279"></a>

## FBlutilityMenuExtensions::CreateAssetBlutilityActionsMenu

Source/Editor/Blutility/Public/BlutilityMenuExtensions.h, строка 40 · prototype

```
void FBlutilityMenuExtensions::CreateAssetBlutilityActionsMenu(FToolMenuSection & InSection,TMap<TSharedRef<FAssetActionUtilityPrototype>,TSet<int32>> Utils,const TArray<FAssetData> SelectedSupportedAssets)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012937)

<a id="sym-1013280"></a>

## FBlutilityMenuExtensions::FObjectActionParams::__anonb977c9370102

Source/Editor/Blutility/Public/BlutilityMenuExtensions.h, строка 56 · function

```
FBlutilityMenuExtensions::FObjectActionParams::__anonb977c9370102(const FProperty*)
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — []
56 Возвращает true
```

<a id="sym-1013281"></a>

## FBlutilityMenuExtensions::CreateObjectBlutilityActionsMenu

Source/Editor/Blutility/Public/BlutilityMenuExtensions.h, строка 60 · prototype

```
UE_API void FBlutilityMenuExtensions::CreateObjectBlutilityActionsMenu(FMenuBuilder & MenuBuilder,const FMenuParams & MenuParams,const FObjectActionParams & ObjectActionParams)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012939)

Комментарий исходника

```
Helper function that populates a menu based on the exposed functions in a set of Blutility objects
```

<a id="sym-1013282"></a>

## FBlutilityMenuExtensions::FFunctionAndUtil::FFunctionAndUtil

Source/Editor/Blutility/Public/BlutilityMenuExtensions.h, строка 70 · function

```
FBlutilityMenuExtensions::FFunctionAndUtil::FFunctionAndUtil(const FBlutilityFunctionData & InFunctionData,const TSharedRef<FAssetActionUtilityPrototype> & InUtil,TSet<int32> & InSelection)
```

AST · строки 70–74

```
71 Инициализирует — : FunctionData(InFunctionData) , Util(InUtil) , SelectionIndices(InSelection)
74 Пустое тело функции.
```

<a id="sym-1013283"></a>

## FBlutilityMenuExtensions::FFunctionAndUtil::operator ==

Source/Editor/Blutility/Public/BlutilityMenuExtensions.h, строка 76 · function

```
bool FBlutilityMenuExtensions::FFunctionAndUtil::operator ==(const FFunctionAndUtil & InFunction) const
```

AST · строки 76–79

```
78 Возвращает FunctionData == InFunction.FunctionData && Util == InFunction.Util
```

<a id="sym-1013284"></a>

## FBlutilityMenuExtensions::FFunctionAndUtil::GetFunction

Source/Editor/Blutility/Public/BlutilityMenuExtensions.h, строка 81 · function

```
UFunction * FBlutilityMenuExtensions::FFunctionAndUtil::GetFunction() const
```

AST · строки 81–92

```
83 Если (const UObject* UtilityCDO = Util->LoadUtilityAsset())
85   Если (const UClass* UtilityClass = UtilityCDO->GetClass())
87     Возвращает UtilityClass->FindFunctionByName(FunctionData.Name)
91 Возвращает nullptr
```

<a id="sym-1013285"></a>

## FBlutilityMenuExtensions::CreateBlutilityActionsMenu

Source/Editor/Blutility/Public/BlutilityMenuExtensions.h, строка 102 · prototype

```
void FBlutilityMenuExtensions::CreateBlutilityActionsMenu(FMenuBuilder & MenuBuilder,TMap<TSharedRef<FAssetActionUtilityPrototype>,TSet<int32>> Utils,const FText & MenuLabel,const FText & MenuToolTip,TFunction<bool (const FProperty * Property)> IsValidPropertyType,const TArray<SelectionType> Selection,const FName & IconName="GraphEditor.Event_16x")
```

[Разбор связанной реализации](symbols-1013.md#sym-1012943)

<a id="sym-1013286"></a>

## FBlutilityMenuExtensions::CreateBlutilityActionsMenu

Source/Editor/Blutility/Public/BlutilityMenuExtensions.h, строка 104 · prototype

```
void FBlutilityMenuExtensions::CreateBlutilityActionsMenu(FToolMenuSection & InSection,TMap<TSharedRef<FAssetActionUtilityPrototype>,TSet<int32>> Utils,const FName & MenuName,const FText & MenuLabel,const FText & MenuToolTip,TFunction<bool (const FProperty * Property)> IsValidPropertyType,const TArray<SelectionType> Selection,const FName & IconName="GraphEditor.Event_16x")
```

[Разбор связанной реализации](symbols-1013.md#sym-1012953)

<a id="sym-1013287"></a>

## FBlutilityMenuExtensions::CreateBlulityActionsSection

Source/Editor/Blutility/Public/BlutilityMenuExtensions.h, строка 106 · prototype

```
void FBlutilityMenuExtensions::CreateBlulityActionsSection(FMenuBuilder & InMenuBuilder,const FObjectActionParams & InObjectActionParams)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012949)

<a id="sym-1013288"></a>

## FBlutilityMenuExtensions::OpenEditorForUtility

Source/Editor/Blutility/Public/BlutilityMenuExtensions.h, строка 107 · prototype

```
void FBlutilityMenuExtensions::OpenEditorForUtility(const FFunctionAndUtil & FunctionAndUtil)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012940)

<a id="sym-1013289"></a>

## FBlutilityMenuExtensions::ExtractFunctions

Source/Editor/Blutility/Public/BlutilityMenuExtensions.h, строка 108 · prototype

```
void FBlutilityMenuExtensions::ExtractFunctions(const TMap<TSharedRef<FAssetActionUtilityPrototype>,TSet<int32>> & Utils,TMap<FString,TArray<FFunctionAndUtil>> & OutCategoryFunctions)
```

[Разбор связанной реализации](symbols-1013.md#sym-1012941)

<a id="sym-1013290"></a>

## FBlutilityFunctionData::operator !=

Source/Editor/Blutility/Public/EditorUtilityAssetPrototype.h, строка 33 · function

```
bool FBlutilityFunctionData::operator !=(const FBlutilityFunctionData & Other) const
```

AST · строки 33–36

```
35 Возвращает !(*this == Other)
```

<a id="sym-1013291"></a>

## FBlutilityFunctionData::operator ==

Source/Editor/Blutility/Public/EditorUtilityAssetPrototype.h, строка 38 · function

```
bool FBlutilityFunctionData::operator ==(const FBlutilityFunctionData & Other) const
```

AST · строки 38–41

```
40 Возвращает Class == Other.Class && Name == Other.Name
```

<a id="sym-1013292"></a>

## FAssetActionUtilityPrototype::FAssetActionUtilityPrototype

Source/Editor/Blutility/Public/EditorUtilityAssetPrototype.h, строка 59 · function

```
FAssetActionUtilityPrototype::FAssetActionUtilityPrototype(const FAssetData & SourceAsset)
```

AST · строки 59–62

```
60 Инициализирует — : UtilityBlueprintAsset(SourceAsset)
61 Пустое тело функции.
```

<a id="sym-1013293"></a>

## FAssetActionUtilityPrototype::LoadUtilityAsset

Source/Editor/Blutility/Public/EditorUtilityAssetPrototype.h, строка 64 · prototype

```
UObject * FAssetActionUtilityPrototype::LoadUtilityAsset() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012998)

<a id="sym-1013294"></a>

## FAssetActionUtilityPrototype::IsLatestVersion

Source/Editor/Blutility/Public/EditorUtilityAssetPrototype.h, строка 66 · prototype

```
UE_API bool FAssetActionUtilityPrototype::IsLatestVersion() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1012999)

<a id="sym-1013295"></a>

## FAssetActionUtilityPrototype::AreSupportedClassesForBlueprints

Source/Editor/Blutility/Public/EditorUtilityAssetPrototype.h, строка 67 · prototype

```
bool FAssetActionUtilityPrototype::AreSupportedClassesForBlueprints() const
```

[Разбор связанной реализации](symbols-1013.md#sym-1013000)

<a id="sym-1013296"></a>

## FAssetActionUtilityPrototype::GetSupportedClasses

Source/Editor/Blutility/Public/EditorUtilityAssetPrototype.h, строка 68 · prototype

```
UE_API TArray<TSoftClassPtr<UObject>> FAssetActionUtilityPrototype::GetSupportedClasses() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013001)

<a id="sym-1013297"></a>

## FAssetActionUtilityPrototype::GetAssetActionSupportConditions

Source/Editor/Blutility/Public/EditorUtilityAssetPrototype.h, строка 69 · prototype

```
TArray<FAssetActionSupportCondition> FAssetActionUtilityPrototype::GetAssetActionSupportConditions() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013004)

<a id="sym-1013298"></a>

## FAssetActionUtilityPrototype::GetCallableFunctions

Source/Editor/Blutility/Public/EditorUtilityAssetPrototype.h, строка 70 · prototype

```
UE_API TArray<FBlutilityFunctionData> FAssetActionUtilityPrototype::GetCallableFunctions() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013003)

<a id="sym-1013299"></a>

## FAssetActionUtilityPrototype::GetUtilityBlueprintAsset

Source/Editor/Blutility/Public/EditorUtilityAssetPrototype.h, строка 72 · function

```
const FAssetData & FAssetActionUtilityPrototype::GetUtilityBlueprintAsset() const
```

Границы Ctags · строки 72–72

```
72 Возвращает UtilityBlueprintAsset
```

<a id="sym-1013300"></a>

## FAssetActionUtilityPrototype::operator !=

Source/Editor/Blutility/Public/EditorUtilityAssetPrototype.h, строка 74 · function

```
bool FAssetActionUtilityPrototype::operator !=(const FAssetActionUtilityPrototype & Other) const
```

AST · строки 74–77

```
76 Возвращает !(*this == Other)
```

<a id="sym-1013301"></a>

## FAssetActionUtilityPrototype::operator ==

Source/Editor/Blutility/Public/EditorUtilityAssetPrototype.h, строка 79 · function

```
bool FAssetActionUtilityPrototype::operator ==(const FAssetActionUtilityPrototype & Other) const
```

Результат определяет оператор == для левого операнда UtilityBlueprintAsset.PackageName и правого операнда Other.UtilityBlueprintAsset.PackageName.

AST · строки 79–82

```
81 Возвращает UtilityBlueprintAsset.PackageName == Other.UtilityBlueprintAsset.PackageName
```

<a id="sym-1013302"></a>

## FAssetActionUtilityPrototype::AddTagsFor_Version

Source/Editor/Blutility/Public/EditorUtilityAssetPrototype.h, строка 85 · prototype

```
void FAssetActionUtilityPrototype::AddTagsFor_Version(FAssetRegistryTagsContext Context)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013005)

<a id="sym-1013303"></a>

## FAssetActionUtilityPrototype::AddTagsFor_SupportedClasses

Source/Editor/Blutility/Public/EditorUtilityAssetPrototype.h, строка 86 · prototype

```
void FAssetActionUtilityPrototype::AddTagsFor_SupportedClasses(const TArray<TSoftClassPtr<UObject>> & SupportedClasses,FAssetRegistryTagsContext Context)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013006)

<a id="sym-1013304"></a>

## FAssetActionUtilityPrototype::AddTagsFor_SupportedConditions

Source/Editor/Blutility/Public/EditorUtilityAssetPrototype.h, строка 87 · prototype

```
void FAssetActionUtilityPrototype::AddTagsFor_SupportedConditions(const TArray<FAssetActionSupportCondition> & SupportedConditions,FAssetRegistryTagsContext Context)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013008)

<a id="sym-1013305"></a>

## FAssetActionUtilityPrototype::AddTagsFor_IsActionForBlueprints

Source/Editor/Blutility/Public/EditorUtilityAssetPrototype.h, строка 88 · prototype

```
void FAssetActionUtilityPrototype::AddTagsFor_IsActionForBlueprints(bool IsActionForBlueprints,FAssetRegistryTagsContext Context)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013009)

<a id="sym-1013306"></a>

## FAssetActionUtilityPrototype::AddTagsFor_CallableFunctions

Source/Editor/Blutility/Public/EditorUtilityAssetPrototype.h, строка 89 · prototype

```
void FAssetActionUtilityPrototype::AddTagsFor_CallableFunctions(const UObject * FunctionsSource,FAssetRegistryTagsContext Context)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013010)

<a id="sym-1013307"></a>

## GetTypeHash

Source/Editor/Blutility/Public/EditorUtilityAssetPrototype.h, строка 95 · function

```
uint32 GetTypeHash(const FAssetActionUtilityPrototype & ExtensionAsset)
```

AST · строки 95–98

```
97 Возвращает HashCombine(GetTypeHash(ExtensionAsset.GetUtilityBlueprintAsset().PackageName), GetTypeHash(ExtensionAsset.GetUtilityBlueprintAsset().AssetName))
```

<a id="sym-1013308"></a>

## UEditorUtilityDialogLibrary::ShowModalEditorUtilityDialog

Source/Editor/Blutility/Public/EditorUtilityDialogLibrary.h, строка 29 · prototype

```
UE_API FEditorUtilityDialogResult UEditorUtilityDialogLibrary::ShowModalEditorUtilityDialog(TSubclassOf<UEditorUtilityDialogWidget> WidgetClass,FText Title,EAppMsgType::Type ButtonLayout=EAppMsgType::OkCancel,FVector2D Size=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013023)

Комментарий исходника

```
Creates an Editor Utility Dialog Widget and shows it as a modal window. Blocks until dismissed.
```

<a id="sym-1013309"></a>

## UEditorUtilityDialogLibrary::ShowEditorUtilityDialog

Source/Editor/Blutility/Public/EditorUtilityDialogLibrary.h, строка 33 · prototype

```
UE_API UEditorUtilityDialogWidget * UEditorUtilityDialogLibrary::ShowEditorUtilityDialog(TSubclassOf<UEditorUtilityDialogWidget> WidgetClass,const FOnEditorUtilityDialogClosed & OnClosed,FText Title=FText::GetEmpty (),EAppMsgType::Type ButtonLayout=EAppMsgType::OkCancel,FVector2D Size=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013024)

Комментарий исходника

```
Creates an Editor Utility Dialog Widget as a non-modal window. Returns immediately. OnClosed fires when dismissed.
```

<a id="sym-1013310"></a>

## UEditorUtilityDialogLibrary::CreateEditorUtilityDialogWidget

Source/Editor/Blutility/Public/EditorUtilityDialogLibrary.h, строка 37 · prototype

```
UE_API UEditorUtilityDialogWidget * UEditorUtilityDialogLibrary::CreateEditorUtilityDialogWidget(TSubclassOf<UEditorUtilityDialogWidget> WidgetClass)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013025)

Комментарий исходника

```
Creates and initializes a dialog widget without showing it. Set data on it, then pass to Show Modal/Non-Modal (Instance).
```

<a id="sym-1013311"></a>

## UEditorUtilityDialogLibrary::ShowModalEditorUtilityDialogInstance

Source/Editor/Blutility/Public/EditorUtilityDialogLibrary.h, строка 41 · prototype

```
UE_API FEditorUtilityDialogResult UEditorUtilityDialogLibrary::ShowModalEditorUtilityDialogInstance(UEditorUtilityDialogWidget * WidgetInstance,FText Title,EAppMsgType::Type ButtonLayout=EAppMsgType::OkCancel,FVector2D Size=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013026)

Комментарий исходника

```
Shows a pre-constructed Editor Utility Dialog Widget as a modal window.
```

<a id="sym-1013312"></a>

## UEditorUtilityDialogLibrary::ShowEditorUtilityDialogInstance

Source/Editor/Blutility/Public/EditorUtilityDialogLibrary.h, строка 45 · prototype

```
UE_API void UEditorUtilityDialogLibrary::ShowEditorUtilityDialogInstance(UEditorUtilityDialogWidget * WidgetInstance,const FOnEditorUtilityDialogClosed & OnClosed,FText Title=FText::GetEmpty (),EAppMsgType::Type ButtonLayout=EAppMsgType::OkCancel,FVector2D Size=FVector2D::ZeroVector)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013027)

Комментарий исходника

```
Shows a pre-constructed Editor Utility Dialog Widget as a non-modal window.
```

<a id="sym-1013313"></a>

## UEditorUtilityDialogLibrary::CreateDialogInternal

Source/Editor/Blutility/Public/EditorUtilityDialogLibrary.h, строка 48 · prototype

```
UE_API TPair<UEditorUtilityDialogWidget *,TSharedPtr<SEditorUtilityDialog>> UEditorUtilityDialogLibrary::CreateDialogInternal(TSubclassOf<UEditorUtilityDialogWidget> WidgetClass,const FText & Title,EAppMsgType::Type ButtonLayout,const FVector2D & Size)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013028)

<a id="sym-1013314"></a>

## UEditorUtilityDialogLibrary::WrapWidgetInDialog

Source/Editor/Blutility/Public/EditorUtilityDialogLibrary.h, строка 50 · prototype

```
UE_API TSharedPtr<SEditorUtilityDialog> UEditorUtilityDialogLibrary::WrapWidgetInDialog(UEditorUtilityDialogWidget * Widget,const FText & Title,EAppMsgType::Type ButtonLayout,const FVector2D & Size)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013029)

<a id="sym-1013315"></a>

## UEditorUtilityDialogLibrary::BindNonModalCloseCallback

Source/Editor/Blutility/Public/EditorUtilityDialogLibrary.h, строка 53 · prototype

```
UE_API void UEditorUtilityDialogLibrary::BindNonModalCloseCallback(SEditorUtilityDialog & Dialog,UEditorUtilityDialogWidget * InitialWidget,const FOnEditorUtilityDialogClosed & OnClosed)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013030)

Комментарий исходника

```
Show the dialog non-modally and route the close callback through a holder that tracks rebuilds.
```

<a id="sym-1013316"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Source/Editor/Blutility/Public/EditorUtilityDialogResult.h, строка 14 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FOnEditorUtilityDialogClosed,EAppReturnType::Type,Result,UEditorUtilityDialogWidget *,WidgetInstance)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnEditorUtilityDialogClosed,EAppReturnType::Type,Result,UEditorUtilityDialogWidget *,WidgetInstance). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1013317"></a>

## UEditorUtilityDialogWidget::OnDialogOpened

Source/Editor/Blutility/Public/EditorUtilityDialogWidget.h, строка 45 · prototype

```
void UEditorUtilityDialogWidget::OnDialogOpened()
```

Явное объявление · строки 45–45

```
45 Объявляет событие UEditorUtilityDialogWidget::OnDialogOpened для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1013318"></a>

## UEditorUtilityDialogWidget::OnDialogConfirmed

Source/Editor/Blutility/Public/EditorUtilityDialogWidget.h, строка 49 · prototype

```
void UEditorUtilityDialogWidget::OnDialogConfirmed()
```

Явное объявление · строки 49–49

```
49 Объявляет событие UEditorUtilityDialogWidget::OnDialogConfirmed для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1013319"></a>

## UEditorUtilityDialogWidget::OnDialogCancelled

Source/Editor/Blutility/Public/EditorUtilityDialogWidget.h, строка 53 · prototype

```
void UEditorUtilityDialogWidget::OnDialogCancelled()
```

Явное объявление · строки 53–53

```
53 Объявляет событие UEditorUtilityDialogWidget::OnDialogCancelled для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1013320"></a>

## UEditorUtilityDialogWidget::OnDialogButtonPressed

Source/Editor/Blutility/Public/EditorUtilityDialogWidget.h, строка 57 · prototype

```
void UEditorUtilityDialogWidget::OnDialogButtonPressed(EAppReturnType::Type Result)
```

Явное объявление · строки 57–57

```
57 Объявляет событие UEditorUtilityDialogWidget::OnDialogButtonPressed для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1013321"></a>

## UEditorUtilityDialogWidget::CloseDialog

Source/Editor/Blutility/Public/EditorUtilityDialogWidget.h, строка 61 · prototype

```
UE_API void UEditorUtilityDialogWidget::CloseDialog(EAppReturnType::Type Result)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013033)

Комментарий исходника

```
Programmatically close this dialog with a specific result.
```

<a id="sym-1013322"></a>

## UEditorUtilityDialogWidget::SetOwningDialog

Source/Editor/Blutility/Public/EditorUtilityDialogWidget.h, строка 64 · prototype

```
void UEditorUtilityDialogWidget::SetOwningDialog(TSharedPtr<SEditorUtilityDialog> InDialog)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013034)

Комментарий исходника

```
Set by the dialog system when the widget is hosted in an SEditorUtilityDialog.
```

<a id="sym-1013323"></a>

## UEditorUtilityBlueprintAsyncActionBase::RegisterWithGameInstance

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 46 · prototype

```
UE_API void UEditorUtilityBlueprintAsyncActionBase::RegisterWithGameInstance(const UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013036)

<a id="sym-1013324"></a>

## UEditorUtilityBlueprintAsyncActionBase::SetReadyToDestroy

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 47 · prototype

```
UE_API void UEditorUtilityBlueprintAsyncActionBase::SetReadyToDestroy()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013037)

<a id="sym-1013325"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 50 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FAsyncDelayComplete)
```

Явное объявление · строки 50–50

```
Объявляет многоадресный делегат. Аргументы объявления — (FAsyncDelayComplete). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1013326"></a>

## UAsyncEditorDelay::AsyncEditorDelay

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 61 · prototype

```
UE_API UAsyncEditorDelay * UAsyncEditorDelay::AsyncEditorDelay(float Seconds,int32 MinimumFrames=30)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013039)

<a id="sym-1013327"></a>

## UAsyncEditorDelay::Start

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 72 · prototype

```
UE_API void UAsyncEditorDelay::Start(float InMinimumSeconds,int32 InMinimumFrames)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013040)

<a id="sym-1013328"></a>

## UAsyncEditorDelay::HandleComplete

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 76 · prototype

```
UE_API bool UAsyncEditorDelay::HandleComplete(float DeltaTime)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013041)

<a id="sym-1013329"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 82 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FAsyncEditorWaitForGameWorldEvent,UWorld *,World)
```

Явное объявление · строки 82–82

```
Объявляет многоадресный делегат. Аргументы объявления — (FAsyncEditorWaitForGameWorldEvent,UWorld *,World). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1013330"></a>

## UAsyncEditorWaitForGameWorld::AsyncWaitForGameWorld

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 93 · prototype

```
UE_API UAsyncEditorWaitForGameWorld * UAsyncEditorWaitForGameWorld::AsyncWaitForGameWorld(int32 Index=0,bool Server=false)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013043)

<a id="sym-1013331"></a>

## UAsyncEditorWaitForGameWorld::Start

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 104 · prototype

```
UE_API void UAsyncEditorWaitForGameWorld::Start(int32 Index,bool Server)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013044)

<a id="sym-1013332"></a>

## UAsyncEditorWaitForGameWorld::OnTick

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 108 · prototype

```
UE_API bool UAsyncEditorWaitForGameWorld::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013045)

<a id="sym-1013333"></a>

## UAsyncEditorOpenMapAndFocusActor::AsyncEditorOpenMapAndFocusActor

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 123 · prototype

```
UE_API UAsyncEditorOpenMapAndFocusActor * UAsyncEditorOpenMapAndFocusActor::AsyncEditorOpenMapAndFocusActor(FSoftObjectPath Map,FString FocusActorName)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013047)

<a id="sym-1013334"></a>

## UAsyncEditorOpenMapAndFocusActor::Start

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 134 · prototype

```
UE_API void UAsyncEditorOpenMapAndFocusActor::Start(FSoftObjectPath InMap,FString InFocusActorName)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013048)

<a id="sym-1013335"></a>

## UAsyncEditorOpenMapAndFocusActor::OnTick

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 138 · prototype

```
UE_API bool UAsyncEditorOpenMapAndFocusActor::OnTick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013049)

<a id="sym-1013336"></a>

## UEditorUtilityLibrary::GetSelectionSet

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 155 · prototype

```
UE_API TArray<AActor * > UEditorUtilityLibrary::GetSelectionSet()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013051)

<a id="sym-1013337"></a>

## UEditorUtilityLibrary::GetSelectionBounds

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 158 · prototype

```
UE_API void UEditorUtilityLibrary::GetSelectionBounds(FVector & Origin,FVector & BoxExtent,float & SphereRadius)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013052)

<a id="sym-1013338"></a>

## UEditorUtilityLibrary::GetSelectedAssets

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 162 · prototype

```
UE_API TArray<UObject * > UEditorUtilityLibrary::GetSelectedAssets()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013053)

Комментарий исходника

```
Gets the set of currently selected assets
```

<a id="sym-1013339"></a>

## UEditorUtilityLibrary::GetSelectedAssetsOfClass

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 165 · prototype

```
UE_API TArray<UObject * > UEditorUtilityLibrary::GetSelectedAssetsOfClass(UClass * AssetClass)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013054)

<a id="sym-1013340"></a>

## UEditorUtilityLibrary::GetSelectedBlueprintClasses

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 169 · prototype

```
UE_API TArray<UClass * > UEditorUtilityLibrary::GetSelectedBlueprintClasses()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013055)

Комментарий исходника

```
Gets the set of currently selected classes
```

<a id="sym-1013341"></a>

## UEditorUtilityLibrary::GetSelectedAssetData

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 173 · prototype

```
UE_API TArray<FAssetData> UEditorUtilityLibrary::GetSelectedAssetData()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013056)

Комментарий исходника

```
Gets the set of currently selected asset data
```

<a id="sym-1013342"></a>

## UEditorUtilityLibrary::RenameAsset

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 177 · prototype

```
UE_API void UEditorUtilityLibrary::RenameAsset(UObject * Asset,const FString & NewName)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013057)

Комментарий исходника

```
Renames an asset (cannot move folders)
```

<a id="sym-1013343"></a>

## UEditorUtilityLibrary::GetActorReference

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 185 · prototype

```
UE_API AActor * UEditorUtilityLibrary::GetActorReference(FString PathToActor)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013058)

Комментарий исходника

```
Attempts to find the actor specified by PathToActor in the current editor world
@param	PathToActor	The path to the actor (e.g. PersistentLevel.PlayerStart)
@return	A reference to the actor, or none if it wasn't found
```

<a id="sym-1013344"></a>

## UEditorUtilityLibrary::GetCurrentContentBrowserPath

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 194 · prototype

```
UE_API bool UEditorUtilityLibrary::GetCurrentContentBrowserPath(FString & OutPath)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013059)

Комментарий исходника

```
Attempts to get the path for the active content browser, returns false if there is no active content browser
or if it was a virtual path
@param	OutPath	The returned path if successfully found
@return	Whether a path was successfully returned
```

<a id="sym-1013345"></a>

## UEditorUtilityLibrary::GetCurrentContentBrowserItemPath

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 198 · prototype

```
UE_API FContentBrowserItemPath UEditorUtilityLibrary::GetCurrentContentBrowserItemPath()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013060)

Комментарий исходника

```
Gets the current content browser path if one is open, whether it is internal or virtual.
```

<a id="sym-1013346"></a>

## UEditorUtilityLibrary::GetSelectedFolderPaths

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 202 · prototype

```
UE_API TArray<FString> UEditorUtilityLibrary::GetSelectedFolderPaths()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013061)

Комментарий исходника

```
Gets the path to the currently selected folder in the content browser
```

<a id="sym-1013347"></a>

## UEditorUtilityLibrary::GetSelectedPathViewFolderPaths

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 206 · prototype

```
UE_API TArray<FString> UEditorUtilityLibrary::GetSelectedPathViewFolderPaths()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013062)

Комментарий исходника

```
Returns the folders that are selected in the path view for the content browser
```

<a id="sym-1013348"></a>

## UEditorUtilityLibrary::SyncBrowserToFolders

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 213 · prototype

```
UE_API void UEditorUtilityLibrary::SyncBrowserToFolders(const TArray<FString> & FolderList)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013063)

Комментарий исходника

```
Sync the Content Browser to the given folder(s)
@param	FolderList	The list of folders to sync to in the Content Browser
```

<a id="sym-1013349"></a>

## UEditorUtilityLibrary::ConvertToEditorUtilityWidget

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 216 · prototype

```
UE_API void UEditorUtilityLibrary::ConvertToEditorUtilityWidget(class UWidgetBlueprint * WidgetBP)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013064)

<a id="sym-1013350"></a>

## UEditorUtilityLibrary::CastToWidgetBlueprint

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 219 · prototype

```
UE_API void UEditorUtilityLibrary::CastToWidgetBlueprint(UObject * Object,ECastToWidgetBlueprintCases & Branches,UWidgetBlueprint * & AsWidgetBlueprint)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013065)

<a id="sym-1013351"></a>

## UEditorUtilityLibrary::FindSourceWidgetByName

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 223 · prototype

```
UE_API UWidget * UEditorUtilityLibrary::FindSourceWidgetByName(UWidgetBlueprint * WidgetBlueprint,FName WidgetName)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013066)

Комментарий исходника

```
Searches the blueprint's widget hierarchy for a widget with the specified name
```

<a id="sym-1013352"></a>

## UEditorUtilityLibrary::AddSourceWidget

Source/Editor/Blutility/Public/EditorUtilityLibrary.h, строка 236 · prototype

```
UE_API UWidget * UEditorUtilityLibrary::AddSourceWidget(UWidgetBlueprint * WidgetBlueprint,TSubclassOf<UWidget> WidgetClass,FName WidgetName,FName WidgetParentName)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013068)

Комментарий исходника

```
Create a new widget and add to the specific widget blueprint's widget tree

@param WidgetBlueprint The widget blueprint to add a widget to
@param WidgetClass The widget class to add to the widget blueprint
@param WidgetName The name to give the new widget
@param WidgetParentName The name of the existing widget that will hold the new widget. Must be an existing Panel Widget or none of if the widget tree is empty and the new widget will become the RootWidget.

@return The widget that was created and added to the widget blueprint
```

<a id="sym-1013353"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 44 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnEditorUtilityPIEEvent,const bool,bIsSimulating)
```

Явное объявление · строки 44–44

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEditorUtilityPIEEvent,const bool,bIsSimulating). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1013354"></a>

## UEditorUtilitySubsystem::UEditorUtilitySubsystem

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 52 · prototype

```
UE_API UEditorUtilitySubsystem::UEditorUtilitySubsystem()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013072)

<a id="sym-1013355"></a>

## UEditorUtilitySubsystem::Initialize

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 54 · prototype

```
UE_API void UEditorUtilitySubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013073)

<a id="sym-1013356"></a>

## UEditorUtilitySubsystem::Deinitialize

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 55 · prototype

```
UE_API void UEditorUtilitySubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013074)

<a id="sym-1013357"></a>

## UEditorUtilitySubsystem::AddReferencedObjects

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 57 · prototype

```
UE_API void UEditorUtilitySubsystem::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013075)

<a id="sym-1013358"></a>

## UEditorUtilitySubsystem::MainFrameCreationFinished

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 59 · prototype

```
UE_API void UEditorUtilitySubsystem::MainFrameCreationFinished(TSharedPtr<SWindow> InRootWindow,bool bIsRunningStartupDialog)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013076)

<a id="sym-1013359"></a>

## UEditorUtilitySubsystem::HandleStartup

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 60 · prototype

```
UE_API void UEditorUtilitySubsystem::HandleStartup()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013077)

<a id="sym-1013360"></a>

## UEditorUtilitySubsystem::ReleaseInstanceOfAsset

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 73 · prototype

```
UE_API void UEditorUtilitySubsystem::ReleaseInstanceOfAsset(UObject * Asset)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013084)

Комментарий исходника

```
Allow startup object to be garbage collected
```

<a id="sym-1013361"></a>

## UEditorUtilitySubsystem::TryRun

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 76 · prototype

```
UE_API bool UEditorUtilitySubsystem::TryRun(UObject * Asset)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013081)

<a id="sym-1013362"></a>

## UEditorUtilitySubsystem::TryRunClass

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 79 · prototype

```
UE_API bool UEditorUtilitySubsystem::TryRunClass(UClass * ObjectClass)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013082)

<a id="sym-1013363"></a>

## UEditorUtilitySubsystem::CanRun

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 82 · prototype

```
UE_API bool UEditorUtilitySubsystem::CanRun(UObject * Asset) const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013083)

<a id="sym-1013364"></a>

## UEditorUtilitySubsystem::SpawnAndRegisterTabAndGetID

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 85 · prototype

```
UE_API UEditorUtilityWidget * UEditorUtilitySubsystem::SpawnAndRegisterTabAndGetID(class UEditorUtilityWidgetBlueprint * InBlueprint,FName & NewTabID)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013085)

<a id="sym-1013365"></a>

## UEditorUtilitySubsystem::SpawnAndRegisterTab

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 88 · prototype

```
UE_API UEditorUtilityWidget * UEditorUtilitySubsystem::SpawnAndRegisterTab(class UEditorUtilityWidgetBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013086)

<a id="sym-1013366"></a>

## UEditorUtilitySubsystem::RegisterTabAndGetID

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 91 · prototype

```
UE_API void UEditorUtilitySubsystem::RegisterTabAndGetID(class UEditorUtilityWidgetBlueprint * InBlueprint,FName & NewTabID)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013088)

<a id="sym-1013367"></a>

## UEditorUtilitySubsystem::SpawnAndRegisterTabWithId

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 97 · prototype

```
UE_API UEditorUtilityWidget * UEditorUtilitySubsystem::SpawnAndRegisterTabWithId(class UEditorUtilityWidgetBlueprint * InBlueprint,FName InTabID)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013087)

Комментарий исходника

```
Unlike SpawnAndRegisterTabAndGetID allows spawn tab while providing TabID from Python scripts or BP
```

<a id="sym-1013368"></a>

## UEditorUtilitySubsystem::SpawnAndRegisterTabAndGetIDGeneratedClass

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 100 · prototype

```
UE_API UEditorUtilityWidget * UEditorUtilitySubsystem::SpawnAndRegisterTabAndGetIDGeneratedClass(UWidgetBlueprintGeneratedClass * InGeneratedWidgetBlueprint,FName & NewTabID)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013089)

<a id="sym-1013369"></a>

## UEditorUtilitySubsystem::SpawnAndRegisterTabGeneratedClass

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 103 · prototype

```
UE_API UEditorUtilityWidget * UEditorUtilitySubsystem::SpawnAndRegisterTabGeneratedClass(UWidgetBlueprintGeneratedClass * InGeneratedWidgetBlueprint)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013090)

<a id="sym-1013370"></a>

## UEditorUtilitySubsystem::RegisterTabAndGetIDGeneratedClass

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 106 · prototype

```
UE_API void UEditorUtilitySubsystem::RegisterTabAndGetIDGeneratedClass(UWidgetBlueprintGeneratedClass * InGeneratedWidgetBlueprint,FName & NewTabID)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013095)

<a id="sym-1013371"></a>

## UEditorUtilitySubsystem::SpawnAndRegisterTabWithIdGeneratedClass

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 112 · prototype

```
UE_API UEditorUtilityWidget * UEditorUtilitySubsystem::SpawnAndRegisterTabWithIdGeneratedClass(UWidgetBlueprintGeneratedClass * InGeneratedWidgetBlueprint,FName InTabID)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013091)

Комментарий исходника

```
Unlike SpawnAndRegisterTabAndGetID allows spawn tab while providing TabID from Python scripts or BP
```

<a id="sym-1013372"></a>

## UEditorUtilitySubsystem::SpawnRegisteredTabByID

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 116 · prototype

```
UE_API bool UEditorUtilitySubsystem::SpawnRegisteredTabByID(FName NewTabID)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013096)

Комментарий исходника

```
Given an ID for a tab, try to find a tab spawner that matches, and then spawn a tab. Returns true if it was able to find a matching tab spawner
```

<a id="sym-1013373"></a>

## UEditorUtilitySubsystem::DoesTabExist

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 120 · prototype

```
UE_API bool UEditorUtilitySubsystem::DoesTabExist(FName NewTabID)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013097)

Комментарий исходника

```
Given an ID for a tab, try to find an existing tab. Returns true if it found a tab.
```

<a id="sym-1013374"></a>

## UEditorUtilitySubsystem::CloseTabByID

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 124 · prototype

```
UE_API bool UEditorUtilitySubsystem::CloseTabByID(FName NewTabID)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013098)

Комментарий исходника

```
Given an ID for a tab, try to find and close an existing tab. Returns true if it found a tab to close.
```

<a id="sym-1013375"></a>

## UEditorUtilitySubsystem::UnregisterTabByID

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 128 · prototype

```
UE_API bool UEditorUtilitySubsystem::UnregisterTabByID(FName TabID)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013099)

Комментарий исходника

```
Given an ID for a tab, try to close and unregister a tab that was registered through this subsystem
```

<a id="sym-1013376"></a>

## UEditorUtilitySubsystem::FindUtilityWidgetFromBlueprint

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 132 · prototype

```
UE_API UEditorUtilityWidget * UEditorUtilitySubsystem::FindUtilityWidgetFromBlueprint(class UEditorUtilityWidgetBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013100)

Комментарий исходника

```
Given an editor utility widget blueprint, get the widget it creates. This will return a null pointer if the widget is not currently in a tab.
```

<a id="sym-1013377"></a>

## UEditorUtilitySubsystem::GetTabIDFromBlueprint

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 136 · prototype

```
UE_API FName UEditorUtilitySubsystem::GetTabIDFromBlueprint(class UEditorUtilityWidgetBlueprint * InBlueprint)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013101)

Комментарий исходника

```
Given an editor utility widget blueprint, get the TabID for it. This will return None if the widget is not currently in a tab.
```

<a id="sym-1013378"></a>

## UEditorUtilitySubsystem::RegisterAndExecuteTask

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 140 · prototype

```
UE_API void UEditorUtilitySubsystem::RegisterAndExecuteTask(UEditorUtilityTask * NewTask,UEditorUtilityTask * OptionalParentTask=nullptr)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013106)

<a id="sym-1013379"></a>

## UEditorUtilitySubsystem::RemoveTaskFromActiveList

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 142 · prototype

```
UE_API void UEditorUtilitySubsystem::RemoveTaskFromActiveList(UEditorUtilityTask * Task)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013107)

<a id="sym-1013380"></a>

## UEditorUtilitySubsystem::RegisterReferencedObject

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 144 · prototype

```
UE_API void UEditorUtilitySubsystem::RegisterReferencedObject(UObject * ObjectToReference)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013108)

<a id="sym-1013381"></a>

## UEditorUtilitySubsystem::UnregisterReferencedObject

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 145 · prototype

```
UE_API void UEditorUtilitySubsystem::UnregisterReferencedObject(UObject * ObjectToReference)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013109)

<a id="sym-1013382"></a>

## UEditorUtilitySubsystem::HandleStartupAssets

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 156 · prototype

```
UE_API void UEditorUtilitySubsystem::HandleStartupAssets()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013078)

<a id="sym-1013383"></a>

## UEditorUtilitySubsystem::HandleDynamicStartupAssets

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 157 · prototype

```
UE_API void UEditorUtilitySubsystem::HandleDynamicStartupAssets(TConstArrayView<FAssetData> InAssets)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013079)

<a id="sym-1013384"></a>

## UEditorUtilitySubsystem::OnBlueprintGeneratedClassUnloaded

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 159 · prototype

```
UE_API void UEditorUtilitySubsystem::OnBlueprintGeneratedClassUnloaded(UBlueprintGeneratedClass * BPGC)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013080)

<a id="sym-1013385"></a>

## UEditorUtilitySubsystem::GetActiveTask

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 161 · function

```
UEditorUtilityTask * UEditorUtilitySubsystem::GetActiveTask()
```

AST · строки 161–161

```
161 Возвращает ActiveTaskStack.Num() > 0 ? ActiveTaskStack[ActiveTaskStack.Num() - 1] : nullptr
```

<a id="sym-1013386"></a>

## UEditorUtilitySubsystem::StartTask

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 163 · prototype

```
UE_API void UEditorUtilitySubsystem::StartTask(UEditorUtilityTask * Task)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013103)

<a id="sym-1013387"></a>

## UEditorUtilitySubsystem::Tick

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 165 · prototype

```
UE_API bool UEditorUtilitySubsystem::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013102)

<a id="sym-1013388"></a>

## UEditorUtilitySubsystem::ProcessRunTaskCommands

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 167 · prototype

```
UE_API void UEditorUtilitySubsystem::ProcessRunTaskCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-1013389"></a>

## UEditorUtilitySubsystem::RunTaskCommand

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 169 · prototype

```
UE_API void UEditorUtilitySubsystem::RunTaskCommand(const TArray<FString> & Params,UWorld * InWorld,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013104)

<a id="sym-1013390"></a>

## UEditorUtilitySubsystem::CancelAllTasksCommand

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 170 · prototype

```
UE_API void UEditorUtilitySubsystem::CancelAllTasksCommand(const TArray<FString> & Params,UWorld * InWorld,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013105)

<a id="sym-1013391"></a>

## UEditorUtilitySubsystem::FindClassByName

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 172 · prototype

```
UE_API UClass * UEditorUtilitySubsystem::FindClassByName(const FString & RawTargetName)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013110)

<a id="sym-1013392"></a>

## UEditorUtilitySubsystem::FindBlueprintClass

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 173 · prototype

```
UE_API UClass * UEditorUtilitySubsystem::FindBlueprintClass(const FString & TargetNameRaw)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013111)

<a id="sym-1013393"></a>

## UEditorUtilitySubsystem::HandleOnBeginPIE

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 176 · prototype

```
UE_API void UEditorUtilitySubsystem::HandleOnBeginPIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013113)

Комментарий исходника

```
Called when Play in Editor begins.
```

<a id="sym-1013394"></a>

## UEditorUtilitySubsystem::HandleOnEndPIE

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 179 · prototype

```
UE_API void UEditorUtilitySubsystem::HandleOnEndPIE(const bool bIsSimulating)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013114)

Комментарий исходника

```
Called when Play in Editor stops.
```

<a id="sym-1013395"></a>

## UEditorUtilitySubsystem::SpawnEditorUITabFromGeneratedClass

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 181 · prototype

```
UE_API TSharedRef<SDockTab> UEditorUtilitySubsystem::SpawnEditorUITabFromGeneratedClass(const FSpawnTabArgs & SpawnTabArgs,UWidgetBlueprintGeneratedClass * InGeneratedWidgetBlueprint)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013115)

<a id="sym-1013396"></a>

## UEditorUtilitySubsystem::OnSpawnedFromGeneratedClassTabClosed

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 183 · prototype

```
UE_API void UEditorUtilitySubsystem::OnSpawnedFromGeneratedClassTabClosed(TSharedRef<SDockTab> TabBeingClosed)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013117)

<a id="sym-1013397"></a>

## UEditorUtilitySubsystem::OnMapChanged

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 185 · prototype

```
UE_API void UEditorUtilitySubsystem::OnMapChanged(UWorld * World,EMapChangeType MapChangeType)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013118)

<a id="sym-1013398"></a>

## UEditorUtilitySubsystem::GenerateNewTabID

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 190 · prototype

```
FName UEditorUtilitySubsystem::GenerateNewTabID(const UObject * WidgetObject,const FName & OptionalPostfix)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013119)

<a id="sym-1013399"></a>

## UEditorUtilitySubsystem::ExtendTabContextMenu

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 192 · prototype

```
void UEditorUtilitySubsystem::ExtendTabContextMenu(FMenuBuilder & InMenuBuilder,FName InTabId)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013092)

<a id="sym-1013400"></a>

## UEditorUtilitySubsystem::OnBrowseAssetInContentBrowser

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 193 · prototype

```
void UEditorUtilitySubsystem::OnBrowseAssetInContentBrowser(FName InTabId)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013093)

<a id="sym-1013401"></a>

## UEditorUtilitySubsystem::OnCanBrowseAssetInContentBrowser

Source/Editor/Blutility/Public/EditorUtilitySubsystem.h, строка 194 · prototype

```
bool UEditorUtilitySubsystem::OnCanBrowseAssetInContentBrowser(FName InTabId)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013094)

<a id="sym-1013402"></a>

## UEditorUtilityWidgetProjectSettings::GetSectionText

Source/Editor/Blutility/Public/EditorUtilityWidgetProjectSettings.h, строка 32 · prototype

```
UE_API FText UEditorUtilityWidgetProjectSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013170)

<a id="sym-1013403"></a>

## UEditorUtilityWidgetProjectSettings::GetSectionDescription

Source/Editor/Blutility/Public/EditorUtilityWidgetProjectSettings.h, строка 33 · prototype

```
UE_API FText UEditorUtilityWidgetProjectSettings::GetSectionDescription() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013171)

<a id="sym-1013404"></a>

## UEditorUtilityWidgetProjectSettings::PostEditChangeChainProperty

Source/Editor/Blutility/Public/EditorUtilityWidgetProjectSettings.h, строка 36 · prototype

```
UE_API void UEditorUtilityWidgetProjectSettings::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013172)

Комментарий исходника

```
Begin UObject Interface
```

<a id="sym-1013405"></a>

## UEditorUtilityWidgetProjectSettings::GetAllowedEditorUtilityActorActions

Source/Editor/Blutility/Public/EditorUtilityWidgetProjectSettings.h, строка 40 · prototype

```
UE_API FNamePermissionList & UEditorUtilityWidgetProjectSettings::GetAllowedEditorUtilityActorActions()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013173)

Комментарий исходника

```
Get the permission list that controls actor actions
```

<a id="sym-1013406"></a>

## UEditorUtilityWidgetProjectSettings::GetAllowedEditorUtilityActorActions

Source/Editor/Blutility/Public/EditorUtilityWidgetProjectSettings.h, строка 41 · prototype

```
UE_API const FNamePermissionList & UEditorUtilityWidgetProjectSettings::GetAllowedEditorUtilityActorActions() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013174)

<a id="sym-1013407"></a>

## UEditorUtilityWidgetProjectSettings::GetAllowedEditorUtilityAssetActions

Source/Editor/Blutility/Public/EditorUtilityWidgetProjectSettings.h, строка 44 · prototype

```
UE_API FNamePermissionList & UEditorUtilityWidgetProjectSettings::GetAllowedEditorUtilityAssetActions()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013175)

Комментарий исходника

```
Get the permission list that controls asset actions
```

<a id="sym-1013408"></a>

## UEditorUtilityWidgetProjectSettings::GetAllowedEditorUtilityAssetActions

Source/Editor/Blutility/Public/EditorUtilityWidgetProjectSettings.h, строка 45 · prototype

```
UE_API const FNamePermissionList & UEditorUtilityWidgetProjectSettings::GetAllowedEditorUtilityAssetActions() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013176)

<a id="sym-1013409"></a>

## IBlutilityModule::IsEditorUtilityBlueprint

Source/Editor/Blutility/Public/IBlutilityModule.h, строка 20 · prototype

```
bool IBlutilityModule::IsEditorUtilityBlueprint(const UBlueprint * Blueprint) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1013410"></a>

## IBlutilityModule::GetMenuGroup

Source/Editor/Blutility/Public/IBlutilityModule.h, строка 23 · prototype

```
TSharedPtr<class FWorkspaceItem> IBlutilityModule::GetMenuGroup() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1013411"></a>

## IBlutilityModule::GetAssetCategories

Source/Editor/Blutility/Public/IBlutilityModule.h, строка 25 · prototype

```
TConstArrayView<FAssetCategoryPath> IBlutilityModule::GetAssetCategories() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1013412"></a>

## IBlutilityModule::AddLoadedScriptUI

Source/Editor/Blutility/Public/IBlutilityModule.h, строка 27 · prototype

```
void IBlutilityModule::AddLoadedScriptUI(class UEditorUtilityWidgetBlueprint * InBlueprint)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1013413"></a>

## IBlutilityModule::RemoveLoadedScriptUI

Source/Editor/Blutility/Public/IBlutilityModule.h, строка 29 · prototype

```
void IBlutilityModule::RemoveLoadedScriptUI(class UEditorUtilityWidgetBlueprint * InBlueprint)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1013414"></a>

## UToolMenuWidget::UToolMenuWidget

Source/Editor/Blutility/Public/ToolMenuWidget.h, строка 24 · prototype

```
UToolMenuWidget::UToolMenuWidget(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013252)

<a id="sym-1013415"></a>

## UToolMenuWidget::PostInitProperties

Source/Editor/Blutility/Public/ToolMenuWidget.h, строка 40 · prototype

```
void UToolMenuWidget::PostInitProperties()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013255)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1013416"></a>

## UToolMenuWidget::PostEditChangeProperty

Source/Editor/Blutility/Public/ToolMenuWidget.h, строка 44 · prototype

```
void UToolMenuWidget::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013256)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-1013417"></a>

## UToolMenuWidget::RebuildWidget

Source/Editor/Blutility/Public/ToolMenuWidget.h, строка 59 · prototype

```
TSharedRef<SWidget> UToolMenuWidget::RebuildWidget()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013253)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-1013418"></a>

## UToolMenuWidget::UpdateFullMenuName

Source/Editor/Blutility/Public/ToolMenuWidget.h, строка 63 · prototype

```
void UToolMenuWidget::UpdateFullMenuName()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013254)

<a id="sym-1013419"></a>

## UCSVtoSVGArugments::UCSVtoSVGArugments

Source/Editor/CSVtoSVG/Private/CSVtoSVGArguments.cpp, строка 13 · function

```
UCSVtoSVGArugments::UCSVtoSVGArugments(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–17

```
14 Инициализирует — : Super(ObjectInitializer)
15 Пустое тело функции.
```

<a id="sym-1013420"></a>

## UCSVtoSVGArugments::GetCommandLine

Source/Editor/CSVtoSVG/Private/CSVtoSVGArguments.cpp, строка 19 · function

```
FString UCSVtoSVGArugments::GetCommandLine() const
```

AST · строки 19–75

```
21 Если (CSV.FilePath.IsEmpty())
23   Возвращает FString()
26 Если (OutputDirectory.Path.IsEmpty())
28   Возвращает FString()
31 Если (OutputFilename.IsEmpty())
33   Возвращает FString()
37 Объявляет — UCSVtoSVGArugments* Default = CastChecked<UCSVtoSVGArugments>(GetClass()->GetDefaultObject());
41 Объявляет — FString Arguments;
42 Цикл — for (TFieldIterator<FProperty> It(GetClass()); It; ++It)
44   Объявляет — const FProperty* Property = *It;
45   Если (Property && Property->HasMetaData("Category") && (Property->GetMetaData("Category") == TEXT("OptionalArguments")))
47     Объявляет — const FString ArgumentName = Property->GetName();
49     Объявляет — FString ArgumentValue;
50     Объявляет — const bool bDifferentThanDefault = Property->ExportText_InContainer(0, ArgumentValue, this, Default, nullptr, PPF_None);
53     Если (bDifferentThanDefault)
56       Если (Property->GetCPPType() == TEXT("bool"))
58         Обновляет Arguments операцией += с FString::Printf(TEXT(" -%s"), *ArgumentName)
60       Иначе
62         Обновляет Arguments операцией += с FString::Printf(TEXT(" -%s %s"), *ArgumentName, *ArgumentValue)
69 Возвращает FString::Printf( TEXT("-csv %s -o %s %s"), *CSV.FilePath, *GetOutputFileName(), *Arguments )
```

<a id="sym-1013421"></a>

## UCSVtoSVGArugments::GetOutputFileName

Source/Editor/CSVtoSVG/Private/CSVtoSVGArguments.cpp, строка 77 · function

```
FString UCSVtoSVGArugments::GetOutputFileName() const
```

Возвращает результат FPaths::Combine с аргументами *OutputDirectory.Path, OutputFilename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает FPaths::Combine(*OutputDirectory.Path, OutputFilename)
```

<a id="sym-1013422"></a>

## IMPLEMENT_MODULE

Source/Editor/CSVtoSVG/Private/CSVtoSVGModule.cpp, строка 28 · prototype

```
IMPLEMENT_MODULE(FCSVtoSVGModule,CSVtoSVG)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1013423"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/CSVtoSVG/Private/CSVtoSVGModule.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY(LogCSVtoSVG)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1013424"></a>

## FCSVtoSVGModule::CreateTab

Source/Editor/CSVtoSVG/Private/CSVtoSVGModule.cpp, строка 36 · function

```
TSharedRef<SDockTab> FCSVtoSVGModule::CreateTab(const FSpawnTabArgs & Args)
```

AST · строки 36–45

```
38 Объявляет — TSharedPtr<SDockTab> MajorTab;
39 Вызывает SAssignNew(MajorTab, SDockTab) .TabRole(ETabRole::MajorTab)
42 Вызывает MajorTab->SetContent(SNew(SCSVtoSVG))
44 Возвращает MajorTab.ToSharedRef()
```

<a id="sym-1013425"></a>

## FCSVtoSVGModule::StartupModule

Source/Editor/CSVtoSVG/Private/CSVtoSVGModule.cpp, строка 48 · function

```
void FCSVtoSVGModule::StartupModule()
```

AST · строки 48–55

```
50 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(FCSVtoSVG::CSVtoSVGApp, FOnSpawnTab::CreateRaw(this, &FCSVtoSVGModule::CreateTab)) .SetDisplayName(NSLOCTEXT("CSVtoSVGApp", "TabTitle", "CSV to SVG")) .SetTooltipText(NSLOCTEXT("CSVtoSVGApp", "TooltipText", "Tool for generating vector line graphs from comma-separated value files generated from CSV profiles.")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetToolsCategory()) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.UserDefinedStruct"))
```

<a id="sym-1013426"></a>

## FCSVtoSVGModule::ShutdownModule

Source/Editor/CSVtoSVG/Private/CSVtoSVGModule.cpp, строка 57 · function

```
void FCSVtoSVGModule::ShutdownModule()
```

AST · строки 57–63

```
59 Если (FSlateApplication::IsInitialized())
61   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(FCSVtoSVG::CSVtoSVGApp)
```

<a id="sym-1013427"></a>

## GenerateSVG

Source/Editor/CSVtoSVG/Private/CSVtoSVGModule.cpp, строка 65 · function

```
FFilePath GenerateSVG(const UCSVtoSVGArugments & Arguments,const TArray<FString> & StatList)
```

AST · строки 65–124

```
67 Объявляет — const FString CSVtoSVGExe = FPaths::Combine(FPaths::EngineDir(), TEXT("Binaries/DotNET/CsvTools"), TEXT("CSVToSVG.exe"));
69 Объявляет — FString CmdLine = Arguments.GetCommandLine();
70 Если (CmdLine.IsEmpty())
72   Возвращает FFilePath()
76 Обновляет CmdLine операцией += с FString(TEXT(" -stats"))
77 Перебор — for (const FString& Stat : StatList)
79   Обновляет CmdLine операцией += с TEXT(" ") + Stat
82 Вызывает UE_LOGF(LogCSVtoSVG, Display, "Generating SVG: %ls %ls", *CSVtoSVGExe, *CmdLine)
85 Объявляет — void* PipeRead = nullptr;
86 Объявляет — void* PipeWrite = nullptr;
87 Если (!FPlatformProcess::CreatePipe(PipeRead, PipeWrite))
89   Возвращает FFilePath()
92 Объявляет — FProcHandle ProcHandle = FPlatformProcess::CreateProc(*CSVtoSVGExe, *CmdLine, true, false, false, nullptr, 0, nullptr, PipeWrite);
93 Если (ProcHandle.IsValid())
95   Объявляет — FString CSVtoCSVOutput;
96   Цикл с условием — while (FPlatformProcess::IsProcRunning(ProcHandle))
98     Обновляет CSVtoCSVOutput операцией += с FPlatformProcess::ReadPipe(PipeRead)
101   Вызывает FPlatformProcess::WaitForProc(ProcHandle)
103   Если (!CSVtoCSVOutput.IsEmpty())
105     Вызывает UE_LOGF(LogCSVtoSVG, Display, "%ls", *CSVtoCSVOutput)
108   Если (!CSVtoCSVOutput.Contains(TEXT("[ERROR]")))
111     Объявляет — const FString OutputFileName = Arguments.GetOutputFileName();
112     Если (!OutputFileName.IsEmpty())
114       Вызывает FPlatformProcess::LaunchURL(*OutputFileName, nullptr, nullptr)
118   Вызывает FPlatformProcess::CloseProc(ProcHandle)
121 Вызывает FPlatformProcess::ClosePipe(PipeRead, PipeWrite)
123 Возвращает FFilePath()
```

<a id="sym-1013428"></a>

## SCSVtoSVG::Construct

Source/Editor/CSVtoSVG/Private/SCSVtoSVG.cpp, строка 38 · function

```
void SCSVtoSVG::Construct(const FArguments & Args)
```

AST · строки 38–101

```
40 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::Get().GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
42 Объявляет — FDetailsViewArgs DetailsViewArgs;
43 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
44 Записывает в DetailsViewArgs.bAllowSearch значение false
45 Записывает в DetailsViewArgs.NotifyHook значение this
46 Записывает в DetailsViewArgs.bShowOptions значение true
47 Записывает в DetailsViewArgs.bShowModifiedPropertiesOption значение true
49 Записывает в Arguments значение TStrongObjectPtr<UCSVtoSVGArugments>(NewObject<UCSVtoSVGArugments>())
50 Вызывает Arguments->LoadEditorConfig()
52 Записывает в CSVtoSVGArgumentsDetailsView значение PropertyEditorModule.CreateDetailView(DetailsViewArgs)
53 Вызывает CSVtoSVGArgumentsDetailsView->SetObject(Arguments.Get())
55 Объявляет — const FMargin PaddingAmount(5.0f);
57 Операция — this->ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(PaddingAmount) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(PaddingAmount) [ SNew(SScrollBox) + SScrollBox::Slot() .Padding(PaddingAmount) [ CSVtoSVGArgumentsDetailsView->AsShared() ] ] + SHorizontalBox::Slot() .Padding(PaddingAmount) [ SAssignNew(StatListView, SStatList) ] ] + SVerticalBox::Slot() .Padding(PaddingAmount) .AutoHeight() .HAlign(HAlign_Right) [ SNew(SButton) .ContentPadding(FAppStyle::GetMargin("StandardDialog.ContentPadding")) .ButtonStyle(FAppStyle::Get(), "FlatButton.Success") .ForegroundColor(FLinearColor::White) .OnClicked(FOnClicked::CreateSP(this, &SCSVtoSVG::OnGenerateGraphClicked)) .ToolTipText(LOCTEXT("GenerateSVGGraphTooltipLoc", "Generates an SVG graph.")) .Text(LOCTEXT("GenerateSVGGraphLoc", "Generate")) ] ]
97 Если (!Arguments->CSV.FilePath.IsEmpty())
99   Вызывает LoadCSVFile(*Arguments->CSV.FilePath)
```

<a id="sym-1013429"></a>

## SCSVtoSVG::~SCSVtoSVG

Source/Editor/CSVtoSVG/Private/SCSVtoSVG.cpp, строка 104 · function

```
SCSVtoSVG::~SCSVtoSVG()
```

Передаёт управление Arguments->SaveEditorConfig без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает Arguments->SaveEditorConfig()
```

<a id="sym-1013430"></a>

## SCSVtoSVG::OnGenerateGraphClicked

Source/Editor/CSVtoSVG/Private/SCSVtoSVG.cpp, строка 109 · function

```
FReply SCSVtoSVG::OnGenerateGraphClicked()
```

AST · строки 109–118

```
111 Объявляет — FFilePath OutputFilePath = GenerateSVG(*Arguments, StatListView->GetSelectedStats());
112 Если (!OutputFilePath.FilePath.IsEmpty())
114   Возвращает FReply::Handled()
117 Возвращает FReply::Unhandled()
```

<a id="sym-1013431"></a>

## SCSVtoSVG::StatListSelectionChanged

Source/Editor/CSVtoSVG/Private/SCSVtoSVG.cpp, строка 120 · function

```
void SCSVtoSVG::StatListSelectionChanged(const TArray<FString> & Stats)
```

Передаёт управление StatListView->UpdateStatList с аргументами Stats. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает StatListView->UpdateStatList(Stats)
```

<a id="sym-1013432"></a>

## SCSVtoSVG::NotifyPostChange

Source/Editor/CSVtoSVG/Private/SCSVtoSVG.cpp, строка 125 · function

```
void SCSVtoSVG::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

AST · строки 125–131

```
127 Если (PropertyChangedEvent.MemberProperty && PropertyChangedEvent.MemberProperty->GetName() == TEXT("CSV"))
129   Вызывает LoadCSVFile(*Arguments->CSV.FilePath)
```

<a id="sym-1013433"></a>

## SCSVtoSVG::LoadCSVFile

Source/Editor/CSVtoSVG/Private/SCSVtoSVG.cpp, строка 133 · function

```
void SCSVtoSVG::LoadCSVFile(const FString & Filepath)
```

AST · строки 133–161

```
135 Объявляет — TArray<FString> Contents;
136 Если (FFileHelper::LoadFileToStringArray(Contents, *Filepath))
138   Если (Contents.Num())
140     Объявляет — const FString& StatLine = Contents[0];
141     Объявляет — TArray<FString> Stats;
142     Вызывает StatLine.ParseIntoArray(Stats, TEXT(","))
144     Вызывает Stats.Sort(TLess<FString>())
146     Вызывает StatListSelectionChanged(Stats)
150   Если (Arguments->OutputFilename.IsEmpty())
152     Записывает в Arguments->OutputFilename значение FPaths::ChangeExtension(FPaths::GetCleanFilename(Arguments->CSV.FilePath), TEXT("svg"))
156   Если (Arguments->OutputDirectory.Path.IsEmpty())
158     Записывает в Arguments->OutputDirectory.Path значение FPaths::ConvertRelativePathToFull(FPaths::GetPath(Arguments->CSV.FilePath))
```

<a id="sym-1013434"></a>

## SCSVtoSVG::SLATE_BEGIN_ARGS

Source/Editor/CSVtoSVG/Private/SCSVtoSVG.h, строка 23 · function

```
SCSVtoSVG::SLATE_BEGIN_ARGS(SCSVtoSVG)
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1013435"></a>

## SCSVtoSVG::SLATE_END_ARGS

Source/Editor/CSVtoSVG/Private/SCSVtoSVG.h, строка 27 · prototype

```
SCSVtoSVG::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1013436"></a>

## SCSVtoSVG::~SCSVtoSVG

Source/Editor/CSVtoSVG/Private/SCSVtoSVG.h, строка 32 · prototype

```
SCSVtoSVG::~SCSVtoSVG()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013429)

Комментарий исходника

```
SCSVtoSVG destructor
```

<a id="sym-1013437"></a>

## SCSVtoSVG::OnGenerateGraphClicked

Source/Editor/CSVtoSVG/Private/SCSVtoSVG.h, строка 36 · prototype

```
FReply SCSVtoSVG::OnGenerateGraphClicked()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013430)

<a id="sym-1013438"></a>

## SCSVtoSVG::StatListSelectionChanged

Source/Editor/CSVtoSVG/Private/SCSVtoSVG.h, строка 38 · prototype

```
void SCSVtoSVG::StatListSelectionChanged(const TArray<FString> & Stats)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013431)

<a id="sym-1013439"></a>

## SCSVtoSVG::NotifyPostChange

Source/Editor/CSVtoSVG/Private/SCSVtoSVG.h, строка 41 · prototype

```
void SCSVtoSVG::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013432)

Комментарий исходника

```
~ Begin FNotifyHook Interface
```

<a id="sym-1013440"></a>

## SCSVtoSVG::LoadCSVFile

Source/Editor/CSVtoSVG/Private/SCSVtoSVG.h, строка 44 · prototype

```
void SCSVtoSVG::LoadCSVFile(const FString & Filepath)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013433)

<a id="sym-1013441"></a>

## SStatList::Construct

Source/Editor/CSVtoSVG/Private/SStatList.cpp, строка 16 · function

```
void SStatList::Construct(const FArguments & Args)
```

AST · строки 16–30

```
18 Записывает в StatListView значение SNew(SListView<TSharedPtr<FString>>) .ListItemsSource(&StatList) .OnGenerateRow(this, &SStatList::OnGenerateWidgetForList)
22 Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ StatListView.ToSharedRef() ] ]
```

<a id="sym-1013442"></a>

## SStatList::OnGenerateWidgetForList

Source/Editor/CSVtoSVG/Private/SStatList.cpp, строка 32 · function

```
TSharedRef<ITableRow> SStatList::OnGenerateWidgetForList(TSharedPtr<FString> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 32–40

```
34 Возвращает SNew(STableRow<TSharedPtr<FString>>, OwnerTable) [ SNew(STextBlock) .Text(FText::FromString(*InItem.Get())) ]
```

<a id="sym-1013443"></a>

## SStatList::UpdateStatList

Source/Editor/CSVtoSVG/Private/SStatList.cpp, строка 42 · function

```
void SStatList::UpdateStatList(const TArray<FString> & StatNames)
```

AST · строки 42–52

```
44 Вызывает StatList.Empty()
46 Перебор — for (const auto& StatName : StatNames)
48   Вызывает StatList.Add(MakeShared<FString>(StatName))
51 Вызывает StatListView->RequestListRefresh()
```

<a id="sym-1013444"></a>

## SStatList::GetSelectedStats

Source/Editor/CSVtoSVG/Private/SStatList.cpp, строка 54 · function

```
TArray<FString> SStatList::GetSelectedStats() const
```

AST · строки 54–68

```
56 Объявляет — TArray<TSharedPtr<FString>> SelectedItems = StatListView->GetSelectedItems();
58 Объявляет — TArray<FString> SelectedStats;
59 Перебор — for (const TSharedPtr<FString>& Item : SelectedItems)
61   Если (Item.IsValid())
63     Вызывает SelectedStats.Add(*Item)
67 Возвращает SelectedStats
```

<a id="sym-1013445"></a>

## SStatList::SLATE_BEGIN_ARGS

Source/Editor/CSVtoSVG/Private/SStatList.h, строка 25 · function

```
SStatList::SLATE_BEGIN_ARGS(SStatList)
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-1013446"></a>

## SStatList::SLATE_END_ARGS

Source/Editor/CSVtoSVG/Private/SStatList.h, строка 29 · prototype

```
SStatList::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1013447"></a>

## SStatList::UpdateStatList

Source/Editor/CSVtoSVG/Private/SStatList.h, строка 33 · prototype

```
void SStatList::UpdateStatList(const TArray<FString> & StatNames)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013443)

<a id="sym-1013448"></a>

## SStatList::GetSelectedStats

Source/Editor/CSVtoSVG/Private/SStatList.h, строка 35 · prototype

```
TArray<FString> SStatList::GetSelectedStats() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013444)

<a id="sym-1013449"></a>

## SStatList::OnGenerateWidgetForList

Source/Editor/CSVtoSVG/Private/SStatList.h, строка 39 · prototype

```
TSharedRef<ITableRow> SStatList::OnGenerateWidgetForList(TSharedPtr<FString> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013442)

<a id="sym-1013450"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/CSVtoSVG/Public/CSVtoSVGArguments.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FCSVtoSVGArugmentsPropertySetModifiedSignature,UObject *,FProperty *)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FCSVtoSVGArugmentsPropertySetModifiedSignature,UObject *,FProperty *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1013451"></a>

## UCSVtoSVGArugments::GetCommandLine

Source/Editor/CSVtoSVG/Public/CSVtoSVGArguments.h, строка 113 · prototype

```
FString UCSVtoSVGArugments::GetCommandLine() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013420)

<a id="sym-1013452"></a>

## UCSVtoSVGArugments::GetOutputFileName

Source/Editor/CSVtoSVG/Public/CSVtoSVGArguments.h, строка 115 · prototype

```
FString UCSVtoSVGArugments::GetOutputFileName() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013421)

<a id="sym-1013453"></a>

## UCSVtoSVGArugments::GetOnModified

Source/Editor/CSVtoSVG/Public/CSVtoSVGArguments.h, строка 118 · function

```
FCSVtoSVGArugmentsPropertySetModifiedSignature & UCSVtoSVGArugments::GetOnModified()
```

Границы Ctags · строки 118–121

```
120 Возвращает OnModified
```

<a id="sym-1013454"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/CSVtoSVG/Public/CSVtoSVGModule.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCSVtoSVG,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1013455"></a>

## GenerateSVG

Source/Editor/CSVtoSVG/Public/CSVtoSVGModule.h, строка 26 · prototype

```
FFilePath GenerateSVG(const UCSVtoSVGArugments & Arguments,const TArray<FString> & StatList)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013427)

Комментарий исходника

```
Generates a SVG graph from the given arguments.

@param	Arguments								The arguments to define and configure graph generation.

@return	File path to the generated SVG file.
```

<a id="sym-1013456"></a>

## FCSVtoSVGModule::StartupModule

Source/Editor/CSVtoSVG/Public/CSVtoSVGModule.h, строка 37 · prototype

```
void FCSVtoSVGModule::StartupModule()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013425)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1013457"></a>

## FCSVtoSVGModule::ShutdownModule

Source/Editor/CSVtoSVG/Public/CSVtoSVGModule.h, строка 42 · prototype

```
void FCSVtoSVGModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013426)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1013458"></a>

## FCSVtoSVGModule::CreateTab

Source/Editor/CSVtoSVG/Public/CSVtoSVGModule.h, строка 45 · prototype

```
TSharedRef<SDockTab> FCSVtoSVGModule::CreateTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013424)

<a id="sym-1013459"></a>

## FClassViewerFilterFuncs::IfInChildOfClassesSet

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 37 · function

```
EFilterReturn::Type FClassViewerFilterFuncs::IfInChildOfClassesSet(TSet<const UClass * > & InSet,const UClass * InClass)
```

AST · строки 37–57

```
39 Вызывает check(InClass)
41 Если (InSet.Num())
44   Цикл — for (auto CurClassIt = InSet.CreateConstIterator(); CurClassIt; ++CurClassIt)
46     Если (InClass->IsChildOf(*CurClassIt))
48       Возвращает EFilterReturn::Passed
52   Возвращает EFilterReturn::Failed
56 Возвращает EFilterReturn::NoItems
```

<a id="sym-1013460"></a>

## FClassViewerFilterFuncs::IfInChildOfClassesSet

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 59 · function

```
EFilterReturn::Type FClassViewerFilterFuncs::IfInChildOfClassesSet(TSet<const UClass * > & InSet,const TSharedPtr<const IUnloadedBlueprintData> InClass)
```

AST · строки 59–79

```
61 Вызывает check(InClass.IsValid())
63 Если (InSet.Num())
66   Цикл — for (auto CurClassIt = InSet.CreateConstIterator(); CurClassIt; ++CurClassIt)
68     Если (InClass->IsChildOf(*CurClassIt))
70       Возвращает EFilterReturn::Passed
74   Возвращает EFilterReturn::Failed
78 Возвращает EFilterReturn::NoItems
```

<a id="sym-1013461"></a>

## FClassViewerFilterFuncs::IfMatchesAllInChildOfClassesSet

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 81 · function

```
EFilterReturn::Type FClassViewerFilterFuncs::IfMatchesAllInChildOfClassesSet(TSet<const UClass * > & InSet,const UClass * InClass)
```

AST · строки 81–103

```
83 Вызывает check(InClass)
85 Если (InSet.Num())
88   Цикл — for (auto CurClassIt = InSet.CreateConstIterator(); CurClassIt; ++CurClassIt)
90     Если (!InClass->IsChildOf(*CurClassIt))
93       Возвращает EFilterReturn::Failed
98   Возвращает EFilterReturn::Passed
102 Возвращает EFilterReturn::NoItems
```

<a id="sym-1013462"></a>

## FClassViewerFilterFuncs::IfMatchesAllInChildOfClassesSet

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 105 · function

```
EFilterReturn::Type FClassViewerFilterFuncs::IfMatchesAllInChildOfClassesSet(TSet<const UClass * > & InSet,const TSharedPtr<const IUnloadedBlueprintData> InClass)
```

AST · строки 105–127

```
107 Вызывает check(InClass.IsValid())
109 Если (InSet.Num())
112   Цикл — for (auto CurClassIt = InSet.CreateConstIterator(); CurClassIt; ++CurClassIt)
114     Если (!InClass->IsChildOf(*CurClassIt))
117       Возвращает EFilterReturn::Failed
122   Возвращает EFilterReturn::Passed
126 Возвращает EFilterReturn::NoItems
```

<a id="sym-1013463"></a>

## FClassViewerFilterFuncs::IfMatchesAll_ObjectsSetIsAClass

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 129 · function

```
EFilterReturn::Type FClassViewerFilterFuncs::IfMatchesAll_ObjectsSetIsAClass(TSet<const UObject * > & InSet,const UClass * InClass)
```

AST · строки 129–151

```
131 Вызывает check(InClass)
133 Если (InSet.Num())
136   Цикл — for (auto CurClassIt = InSet.CreateConstIterator(); CurClassIt; ++CurClassIt)
138     Если (!(*CurClassIt)->IsA(InClass))
141       Возвращает EFilterReturn::Failed
146   Возвращает EFilterReturn::Passed
150 Возвращает EFilterReturn::NoItems
```

<a id="sym-1013464"></a>

## FClassViewerFilterFuncs::IfMatchesAll_ObjectsSetIsAClass

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 153 · function

```
EFilterReturn::Type FClassViewerFilterFuncs::IfMatchesAll_ObjectsSetIsAClass(TSet<const UObject * > & InSet,const TSharedPtr<const IUnloadedBlueprintData> InClass)
```

AST · строки 153–175

```
155 Вызывает check(InClass.IsValid())
157 Если (InSet.Num())
160   Цикл — for (auto CurClassIt = InSet.CreateConstIterator(); CurClassIt; ++CurClassIt)
162     Если (!(*CurClassIt)->IsA(UBlueprintGeneratedClass::StaticClass()))
165       Возвращает EFilterReturn::Failed
170   Возвращает EFilterReturn::Passed
174 Возвращает EFilterReturn::NoItems
```

<a id="sym-1013465"></a>

## FClassViewerFilterFuncs::IfMatchesAll_ClassesSetIsAClass

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 177 · function

```
EFilterReturn::Type FClassViewerFilterFuncs::IfMatchesAll_ClassesSetIsAClass(TSet<const UClass * > & InSet,const UClass * InClass)
```

AST · строки 177–200

```
179 Вызывает check(InClass)
181 Если (InSet.Num())
184   Цикл — for (auto CurClassIt = InSet.CreateConstIterator(); CurClassIt; ++CurClassIt)
186     Объявляет — const UObject* Object = *CurClassIt;
187     Если (!Object->IsA(InClass))
190       Возвращает EFilterReturn::Failed
195   Возвращает EFilterReturn::Passed
199 Возвращает EFilterReturn::NoItems
```

<a id="sym-1013466"></a>

## FClassViewerFilterFuncs::IfMatchesAll_ClassesSetIsAClass

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 202 · function

```
EFilterReturn::Type FClassViewerFilterFuncs::IfMatchesAll_ClassesSetIsAClass(TSet<const UClass * > & InSet,const TSharedPtr<const IUnloadedBlueprintData> InClass)
```

AST · строки 202–225

```
204 Вызывает check(InClass.IsValid())
206 Если (InSet.Num())
209   Цикл — for (auto CurClassIt = InSet.CreateConstIterator(); CurClassIt; ++CurClassIt)
211     Объявляет — const UObject* Object = *CurClassIt;
212     Если (!Object->IsA(UBlueprintGeneratedClass::StaticClass()))
215       Возвращает EFilterReturn::Failed
220   Возвращает EFilterReturn::Passed
224 Возвращает EFilterReturn::NoItems
```

<a id="sym-1013467"></a>

## FClassViewerFilterFuncs::IfMatches_ClassesSetIsAClass

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 227 · function

```
EFilterReturn::Type FClassViewerFilterFuncs::IfMatches_ClassesSetIsAClass(TSet<const UClass * > & InSet,const UClass * InClass)
```

AST · строки 227–248

```
229 Вызывает check(InClass)
231 Если (InSet.Num())
234   Цикл — for (auto CurClassIt = InSet.CreateConstIterator(); CurClassIt; ++CurClassIt)
236     Объявляет — const UObject* Object = *CurClassIt;
237     Если (Object->IsA(InClass))
239       Возвращает EFilterReturn::Passed
243   Возвращает EFilterReturn::Failed
247 Возвращает EFilterReturn::NoItems
```

<a id="sym-1013468"></a>

## FClassViewerFilterFuncs::IfMatches_ClassesSetIsAClass

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 250 · function

```
EFilterReturn::Type FClassViewerFilterFuncs::IfMatches_ClassesSetIsAClass(TSet<const UClass * > & InSet,const TSharedPtr<const IUnloadedBlueprintData> InClass)
```

AST · строки 250–271

```
252 Вызывает check(InClass.IsValid())
254 Если (InSet.Num())
257   Цикл — for (auto CurClassIt = InSet.CreateConstIterator(); CurClassIt; ++CurClassIt)
259     Объявляет — const UObject* Object = *CurClassIt;
260     Если (Object->IsA(UBlueprintGeneratedClass::StaticClass()))
262       Возвращает EFilterReturn::Passed
266   Возвращает EFilterReturn::Failed
270 Возвращает EFilterReturn::NoItems
```

<a id="sym-1013469"></a>

## FClassViewerFilterFuncs::IfInClassesSet

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 273 · function

```
EFilterReturn::Type FClassViewerFilterFuncs::IfInClassesSet(TSet<const UClass * > & InSet,const UClass * InClass)
```

AST · строки 273–291

```
275 Вызывает check(InClass)
277 Если (InSet.Num())
279   Цикл — for (auto CurClassIt = InSet.CreateConstIterator(); CurClassIt; ++CurClassIt)
281     Если (InClass == *CurClassIt)
283       Возвращает EFilterReturn::Passed
286   Возвращает EFilterReturn::Failed
290 Возвращает EFilterReturn::NoItems
```

<a id="sym-1013470"></a>

## FClassViewerFilterFuncs::IfInClassesSet

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 293 · function

```
EFilterReturn::Type FClassViewerFilterFuncs::IfInClassesSet(TSet<const UClass * > & InSet,const TSharedPtr<const IUnloadedBlueprintData> InClass)
```

AST · строки 293–312

```
295 Вызывает check(InClass.IsValid())
297 Если (InSet.Num())
299   Цикл — for (auto CurClassIt = InSet.CreateConstIterator(); CurClassIt; ++CurClassIt)
301     Объявляет — const TSharedPtr<const FUnloadedBlueprintData> UnloadedBlueprintData = StaticCastSharedPtr<const FUnloadedBlueprintData>(InClass);
302     Если (*UnloadedBlueprintData->GetClassViewerNode().Pin()->GetClassName() == (*CurClassIt)->GetName())
304       Возвращает EFilterReturn::Passed
307   Возвращает EFilterReturn::Failed
311 Возвращает EFilterReturn::NoItems
```

<a id="sym-1013471"></a>

## IsBrush

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 318 · function

```
bool IsBrush(const UClass * InClass)
```

AST · строки 318–321

```
320 Возвращает InClass->IsChildOf(ABrush::StaticClass())
```

<a id="sym-1013472"></a>

## IsBrush

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 323 · function

```
bool IsBrush(const TSharedRef<const IUnloadedBlueprintData> & InBlueprintData)
```

AST · строки 323–326

```
325 Возвращает InBlueprintData->IsChildOf(ABrush::StaticClass())
```

<a id="sym-1013473"></a>

## IsPlaceable

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 332 · function

```
bool IsPlaceable(const UClass * InClass)
```

AST · строки 332–336

```
334 Возвращает !InClass->HasAnyClassFlags(CLASS_Abstract | CLASS_NotPlaceable) && InClass->IsChildOf(AActor::StaticClass())
```

<a id="sym-1013474"></a>

## IsPlaceable

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 338 · function

```
bool IsPlaceable(const TSharedRef<const IUnloadedBlueprintData> & InBlueprintData)
```

AST · строки 338–342

```
340 Возвращает !InBlueprintData->HasAnyClassFlags(CLASS_Abstract | CLASS_NotPlaceable) && InBlueprintData->IsChildOf(AActor::StaticClass())
```

<a id="sym-1013475"></a>

## CanCreateBlueprintOfClass

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 349 · function

```
bool CanCreateBlueprintOfClass(UClass * InClass)
```

AST · строки 349–364

```
352 Объявляет — bool bIsClassDeprecated = InClass->HasAnyClassFlags(CLASS_Deprecated);
353 Обновляет InClass->ClassFlags операцией &= с ~CLASS_Deprecated
355 Объявляет — bool bCanCreateBlueprintOfClass = FKismetEditorUtilities::CanCreateBlueprintOfClass(InClass);
358 Если (bIsClassDeprecated)
360   Обновляет InClass->ClassFlags операцией |= с CLASS_Deprecated
363 Возвращает bCanCreateBlueprintOfClass
```

<a id="sym-1013476"></a>

## CheckIfBlueprintBase

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 370 · function

```
bool CheckIfBlueprintBase(const TSharedRef<const IUnloadedBlueprintData> & InBlueprintData)
```

AST · строки 370–380

```
372 Если (InBlueprintData->IsNormalBlueprintType())
374   Объявляет — bool bAllowDerivedBlueprints = false;
375   Вызывает GConfig->GetBool(TEXT("Kismet"), TEXT("AllowDerivedBlueprints"), /*out*/ bAllowDerivedBlueprints, GEngineIni)
377   Возвращает bAllowDerivedBlueprints
379 Возвращает false
```

<a id="sym-1013477"></a>

## PassesTextFilter

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 388 · function

```
bool PassesTextFilter(const FString & InTestString,const TSharedRef<FTextFilterExpressionEvaluator> & InTextFilter)
```

AST · строки 388–391

```
390 Возвращает InTextFilter->TestTextFilter(FBasicStringFilterExpressionContext(InTestString))
```

<a id="sym-1013478"></a>

## IsReinstClass

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 394 · function

```
bool IsReinstClass(const UClass * Class)
```

AST · строки 394–398

```
396 Объявляет — static const FString ReinstPrefix = TEXT("REINST");
397 Возвращает Class && Class->GetFName().ToString().StartsWith(ReinstPrefix)
```

<a id="sym-1013479"></a>

## FClassViewerFilter::FClassViewerFilter

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 400 · function

```
FClassViewerFilter::FClassViewerFilter(const FClassViewerInitializationOptions & InInitOptions)
```

AST · строки 400–432

```
400 Инициализирует — : TextFilter(MakeShared<FTextFilterExpressionEvaluator>(ETextFilterExpressionEvaluatorMode::BasicString)), FilterFunctions(MakeShared<FClassViewerFilterFuncs>()), AssetRegistry(FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get())
406 Если (GEditor)
408   Объявляет — FAssetReferenceFilterContext AssetReferenceFilterContext;
409   Вызывает AssetReferenceFilterContext.AddReferencingAssets(InInitOptions.AdditionalReferencingAssets)
410   Вызывает AssetReferenceFilterContext.AddReferencingAssetsFromPropertyHandle(InInitOptions.PropertyHandle)
411   Записывает в AssetReferenceFilter значение GEditor->MakeAssetReferenceFilter(AssetReferenceFilterContext)
415 Объявляет — FProperty* Property = InInitOptions.PropertyHandle.IsValid() ? InInitOptions.PropertyHandle->GetProperty() : nullptr;
416 Если (Property && Property->GetOwnerProperty()->HasMetaData("GetClassFilter"))
418   Объявляет — const FString& GetClassFilterFunctionName = Property->GetOwnerProperty()->GetMetaData("GetClassFilter");
419   Если (!GetClassFilterFunctionName.IsEmpty())
421     Если (const UClass* OuterBaseClass = InInitOptions.PropertyHandle->GetOuterBaseClass())
423       Объявляет — UObject* OuterBaseCDO = OuterBaseClass->GetDefaultObject<UObject>();
424       Объявляет — const UFunction* GetClassFilterFunction = OuterBaseCDO ? OuterBaseCDO->FindFunction(*GetClassFilterFunctionName) : nullptr;
425       Если (ensure(GetClassFilterFunction && GetClassFilterFunction->HasAllFunctionFlags(FUNC_Static)))
427         Записывает в FilterDelegate значение FOnShouldFilterClass::CreateUFunction(OuterBaseCDO, GetClassFilterFunction->GetFName())
```

<a id="sym-1013480"></a>

## FClassViewerFilter::IsNodeAllowed

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 434 · function

```
bool FClassViewerFilter::IsNodeAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<FClassViewerNode> & InNode,const bool bCheckTextFilter)
```

AST · строки 434–446

```
436 Если (InNode->Class.IsValid())
438   Возвращает IsClassAllowed(InInitOptions, InNode->Class.Get(), FilterFunctions, bCheckTextFilter)
440 Иначе
440   Если (InInitOptions.bShowUnloadedBlueprints && InNode->UnloadedBlueprintData.IsValid())
442     Возвращает IsUnloadedClassAllowed(InInitOptions, InNode->UnloadedBlueprintData.ToSharedRef(), FilterFunctions, bCheckTextFilter)
445 Возвращает false
```

<a id="sym-1013481"></a>

## FClassViewerFilter::IsClassAllowed

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 448 · function

```
bool FClassViewerFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<class FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 448–452

```
450 Объявляет — const bool bCheckTextFilter = true;
451 Возвращает IsClassAllowed(InInitOptions, InClass, InFilterFuncs, bCheckTextFilter)
```

<a id="sym-1013482"></a>

## FClassViewerFilter::IsClassAllowed

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 454 · function

```
bool FClassViewerFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<class FClassViewerFilterFuncs> InFilterFuncs,const bool bCheckTextFilter)
```

AST · строки 454–591

```
456 Если (InInitOptions.bIsActorsOnly && !InClass->IsChildOf(AActor::StaticClass()))
458   Возвращает false
461 Если (InInitOptions.bIsBlueprintBaseOnly && !CanCreateBlueprintOfClass(const_cast<UClass*>(InClass)))
463   Возвращает false
466 Если (InInitOptions.bEditorClassesOnly && !IsEditorOnlyObject(InClass))
468   Возвращает false
472 Объявляет — static const FString DeveloperPathWithSlash = FPackageName::FilenameToLongPackageName(FPaths::GameDevelopersDir());
473 Объявляет — static const FString UserDeveloperPathWithSlash = FPackageName::FilenameToLongPackageName(FPaths::GameUserDeveloperDir());
474 Объявляет — const FString GeneratedClassPathString = InClass->GetPathName();
476 Объявляет — const UClassViewerSettings* ClassViewerSettings = GetDefault<UClassViewerSettings>();
478 Объявляет — EClassViewerDeveloperType AllowedDeveloperType = ClassViewerSettings->DeveloperFolderType;
479 Если (AllowedDeveloperType == EClassViewerDeveloperType::CVDT_None)
481   Если (GeneratedClassPathString.StartsWith(DeveloperPathWithSlash))
483     Возвращает false
486 Иначе
486   Если (AllowedDeveloperType == EClassViewerDeveloperType::CVDT_CurrentUser)
488     Если (GeneratedClassPathString.StartsWith(DeveloperPathWithSlash) && !GeneratedClassPathString.StartsWith(UserDeveloperPathWithSlash))
490       Возвращает false
496 Если (!ClassViewerSettings->DisplayInternalClasses)
498   Перебор — for (const FDirectoryPath& DirPath : InternalPaths)
500     Если (GeneratedClassPathString.StartsWith(DirPath.Path))
502       Возвращает false
506   Перебор — for (const UClass* Class : InternalClasses)
508     Если (InClass->IsChildOf(Class))
510       Возвращает false
516 Если (ClassViewerSettings->AllowedClasses.Num() > 0)
518   Если (!ClassViewerSettings->AllowedClasses.Contains(GeneratedClassPathString))
520     Возвращает false
524 Если (InInitOptions.bIsPlaceableOnly)
526   Если (!IsPlaceable(InClass) || !(InInitOptions.Mode == EClassViewerMode::ClassPicker || !IsBrush(InClass)))
529     Возвращает false
534 Если (IsReinstClass(InClass))
536   Возвращает false
539 Если (FilterDelegate.IsBound())
541   Если (FilterDelegate.Execute(InClass))
543     Возвращает false
547 Перебор — for (const TSharedRef<IClassViewerFilter>& CustomFilter : InInitOptions.ClassFilters)
549   Если (!CustomFilter->IsClassAllowed(InInitOptions, InClass, FilterFunctions))
551     Возвращает false
555 Если (const TSharedPtr<IClassViewerFilter>& GlobalClassFilter = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").GetGlobalClassViewerFilter())
557   Если (!GlobalClassFilter->IsClassAllowed(InInitOptions, InClass, FilterFunctions))
559     Возвращает false
563 Если (bCheckTextFilter && (TextFilter->GetFilterType() != ETextFilterExpressionType::Empty))
565   Объявляет — FString ClassNameWithCppPrefix = FString::Printf(TEXT("%s%s"), InClass->GetPrefixCPP(), *InClass->GetName());
566   Объявляет — bool bPassesTextFilter = PassesTextFilter(InClass->GetName(), TextFilter) || PassesTextFilter(ClassNameWithCppPrefix, TextFilter) || PassesTextFilter(InClass->GetDisplayNameText().ToString(), TextFilter);
569   Если (!bPassesTextFilter && InClass->HasAnyClassFlags(CLASS_Deprecated))
571     Вызывает ClassNameWithCppPrefix.RemoveAt(1, 11)
572     Записывает в bPassesTextFilter значение PassesTextFilter(ClassNameWithCppPrefix, TextFilter)
575   Если (!bPassesTextFilter)
577     Возвращает false
581 Если (AssetReferenceFilter.IsValid() && !InClass->IsNative())
584   Если (!AssetReferenceFilter->PassesFilter(FAssetData(InClass)))
586     Возвращает false
590 Возвращает true
```

<a id="sym-1013483"></a>

## FClassViewerFilter::IsUnloadedClassAllowed

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 593 · function

```
bool FClassViewerFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 593–597

```
595 Объявляет — const bool bCheckTextFilter = true;
596 Возвращает IsUnloadedClassAllowed(InInitOptions, InUnloadedClassData, InFilterFuncs, bCheckTextFilter)
```

<a id="sym-1013484"></a>

## FClassViewerFilter::IsUnloadedClassAllowed

Source/Editor/ClassViewer/Private/ClassViewerFilter.cpp, строка 599 · function

```
bool FClassViewerFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs,const bool bCheckTextFilter)
```

AST · строки 599–713

```
601 Если (InInitOptions.bIsActorsOnly && !InUnloadedClassData->IsChildOf(AActor::StaticClass()))
603   Возвращает false
606 Объявляет — const bool bIsBlueprintBase = CheckIfBlueprintBase(InUnloadedClassData);
607 Если (InInitOptions.bIsBlueprintBaseOnly && !bIsBlueprintBase)
609   Возвращает false
614 Объявляет — static const FString DeveloperPathWithSlash = FPackageName::FilenameToLongPackageName(FPaths::GameDevelopersDir());
615 Объявляет — static const FString UserDeveloperPathWithSlash = FPackageName::FilenameToLongPackageName(FPaths::GameUserDeveloperDir());
616 Объявляет — FTopLevelAssetPath UnloadedAssetPath = InUnloadedClassData->GetClassPathName();
617 Объявляет — FString GeneratedClassPathString = UnloadedAssetPath.ToString();
619 Объявляет — const UClassViewerSettings* ClassViewerSettings = GetDefault<UClassViewerSettings>();
620 Объявляет — EClassViewerDeveloperType AllowedDeveloperType = ClassViewerSettings->DeveloperFolderType;
621 Если (AllowedDeveloperType == EClassViewerDeveloperType::CVDT_None)
623   Если (GeneratedClassPathString.StartsWith(DeveloperPathWithSlash))
625     Возвращает false
628 Иначе
628   Если (AllowedDeveloperType == EClassViewerDeveloperType::CVDT_CurrentUser)
630     Если (GeneratedClassPathString.StartsWith(DeveloperPathWithSlash) && !GeneratedClassPathString.StartsWith(UserDeveloperPathWithSlash))
632       Возвращает false
638 Если (!ClassViewerSettings->DisplayInternalClasses)
640   Перебор — for (const FDirectoryPath& DirPath : InternalPaths)
642     Если (GeneratedClassPathString.StartsWith(DirPath.Path))
644       Возвращает false
650 Если (ClassViewerSettings->AllowedClasses.Num() > 0)
652   Если (!ClassViewerSettings->AllowedClasses.Contains(GeneratedClassPathString))
654     Возвращает false
658 Если (InInitOptions.bIsPlaceableOnly)
660   Если (!IsPlaceable(InUnloadedClassData) || !(InInitOptions.Mode == EClassViewerMode::ClassPicker || !IsBrush(InUnloadedClassData)))
663     Возвращает false
667 Перебор — for (const TSharedRef<IClassViewerFilter>& CustomFilter : InInitOptions.ClassFilters)
669   Если (!CustomFilter->IsUnloadedClassAllowed(InInitOptions, InUnloadedClassData, FilterFunctions))
671     Возвращает false
675 Если (const TSharedPtr<IClassViewerFilter>& GlobalClassFilter = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer").GetGlobalClassViewerFilter())
677   Если (!GlobalClassFilter->IsUnloadedClassAllowed(InInitOptions, InUnloadedClassData, FilterFunctions))
679     Возвращает false
683 Если (bCheckTextFilter && !PassesTextFilter(*InUnloadedClassData->GetClassName().Get(), TextFilter))
685   Возвращает false
688 Если (AssetReferenceFilter.IsValid() && bIsBlueprintBase)
691   Объявляет — const bool bOnlyIncludeOnDiskAssets = true;
692   Объявляет — FAssetData BlueprintAssetData = AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(UnloadedAssetPath), bOnlyIncludeOnDiskAssets);
693   Если (!BlueprintAssetData.IsValid())
695     Объявляет — FString BlueprintAssetPath = GeneratedClassPathString.LeftChop(2);
696     Записывает в BlueprintAssetData значение AssetRegistry.GetAssetByObjectPath(FSoftObjectPath(BlueprintAssetPath), bOnlyIncludeOnDiskAssets)
699   Если (BlueprintAssetData.IsValid())
701     Если (!AssetReferenceFilter->PassesFilter(BlueprintAssetData))
703       Возвращает false
706   Иначе
708     Вызывает UE_LOGF(LogEditorClassViewer, Warning, "Blueprint class cannot be found: %ls", *GeneratedClassPathString)
712 Возвращает true
```

<a id="sym-1013485"></a>

## IMPLEMENT_MODULE

Source/Editor/ClassViewer/Private/ClassViewerModule.cpp, строка 25 · prototype

```
IMPLEMENT_MODULE(FClassViewerModule,ClassViewer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1013486"></a>

## DEFINE_LOG_CATEGORY

Source/Editor/ClassViewer/Private/ClassViewerModule.cpp, строка 27 · prototype

```
DEFINE_LOG_CATEGORY(LogEditorClassViewer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1013487"></a>

## CreateClassPickerTab

Source/Editor/ClassViewer/Private/ClassViewerModule.cpp, строка 34 · function

```
TSharedRef<SDockTab> CreateClassPickerTab(const FSpawnTabArgs & Args)
```

AST · строки 34–46

```
36 Объявляет — FClassViewerInitializationOptions InitOptions;
37 Записывает в InitOptions.Mode значение EClassViewerMode::ClassBrowsing
38 Записывает в InitOptions.DisplayMode значение EClassViewerDisplayMode::TreeView
40 Возвращает SNew(SDockTab) .TabRole( ETabRole::NomadTab ) [ SNew( SClassViewer, InitOptions ) .OnClassPickedDelegate(FOnClassPicked()) ]
```

<a id="sym-1013488"></a>

## FClassViewerModule::StartupModule

Source/Editor/ClassViewer/Private/ClassViewerModule.cpp, строка 49 · function

```
void FClassViewerModule::StartupModule()
```

AST · строки 49–68

```
51 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner( ClassViewerModule::ClassViewerApp, FOnSpawnTab::CreateStatic( &CreateClassPickerTab ) ) .SetDisplayName( NSLOCTEXT("ClassViewerApp", "TabTitle", "Class Viewer") ) .SetTooltipText( NSLOCTEXT("ClassViewerApp", "TooltipText", "Displays all classes that exist within this project.") ) .SetGroup( WorkspaceMenu::GetMenuStructure().GetToolsCategory() ) .SetIcon( FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassViewer.TabIcon") )
57 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
58 Если (SettingsModule != nullptr)
61   Вызывает SettingsModule->RegisterSettings("Project", "Editor", "ClassViewer", LOCTEXT("ClassViewerSettingsName", "Class Viewer"), LOCTEXT("ClassViewerSettingsDescription", "Configure options for the Class Viewer."), GetMutableDefault<UClassViewerProjectSettings>() )
```

<a id="sym-1013489"></a>

## FClassViewerModule::ShutdownModule

Source/Editor/ClassViewer/Private/ClassViewerModule.cpp, строка 70 · function

```
void FClassViewerModule::ShutdownModule()
```

AST · строки 70–86

```
72 Если (FSlateApplication::IsInitialized())
74   Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner( ClassViewerModule::ClassViewerApp )
78 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
80 Если (SettingsModule != nullptr)
82   Вызывает SettingsModule->UnregisterSettings("Project", "Editor", "ClassViewer")
85 Вызывает SClassViewer::DestroyClassHierarchy()
```

<a id="sym-1013490"></a>

## FClassViewerModule::CreateClassViewer

Source/Editor/ClassViewer/Private/ClassViewerModule.cpp, строка 97 · function

```
TSharedRef<SWidget> FClassViewerModule::CreateClassViewer(const FClassViewerInitializationOptions & InitOptions,const FOnClassPicked & OnClassPickedDelegate)
```

AST · строки 97–101

```
99 Возвращает SNew( SClassViewer, InitOptions ) .OnClassPickedDelegate(OnClassPickedDelegate)
```

<a id="sym-1013491"></a>

## FClassViewerModule::CreateClassFilter

Source/Editor/ClassViewer/Private/ClassViewerModule.cpp, строка 103 · function

```
TSharedRef<IClassViewerFilter> FClassViewerModule::CreateClassFilter(const FClassViewerInitializationOptions & InitOptions)
```

AST · строки 103–106

```
105 Возвращает TSharedRef<IClassViewerFilter>(new FClassViewerFilter(InitOptions))
```

<a id="sym-1013492"></a>

## FClassViewerModule::CreateFilterFuncs

Source/Editor/ClassViewer/Private/ClassViewerModule.cpp, строка 108 · function

```
TSharedRef<FClassViewerFilterFuncs> FClassViewerModule::CreateFilterFuncs()
```

AST · строки 108–111

```
110 Возвращает TSharedRef<FClassViewerFilterFuncs>(new FClassViewerFilterFuncs())
```

<a id="sym-1013493"></a>

## FClassViewerModule::RegisterGlobalClassViewerFilter

Source/Editor/ClassViewer/Private/ClassViewerModule.cpp, строка 113 · function

```
void FClassViewerModule::RegisterGlobalClassViewerFilter(const TSharedRef<IClassViewerFilter> & Filter)
```

AST · строки 113–117

```
115 Записывает в GlobalClassViewerFilter значение Filter
116 Вызывает OnGlobalClassViewerFilterModified.Broadcast()
```

<a id="sym-1013494"></a>

## FClassViewerModule::GetGlobalClassViewerFilter

Source/Editor/ClassViewer/Private/ClassViewerModule.cpp, строка 119 · function

```
const TSharedPtr<IClassViewerFilter> & FClassViewerModule::GetGlobalClassViewerFilter()
```

Границы Ctags · строки 119–122

```
121 Возвращает GlobalClassViewerFilter
```

<a id="sym-1013495"></a>

## FClassViewerNode::FClassViewerNode

Source/Editor/ClassViewer/Private/ClassViewerNode.cpp, строка 23 · function

```
FClassViewerNode::FClassViewerNode(UClass * InClass)
```

AST · строки 23–46

```
25 Записывает в Class значение InClass
26 Записывает в ClassName значение MakeShareable(new FString(Class->GetName()))
27 Записывает в ClassDisplayName значение MakeShareable(new FString(Class->GetDisplayNameText().ToString()))
28 Записывает в ClassPath значение Class->GetPathName()
30 Если (Class->GetSuperClass())
32   Записывает в ParentClassPath значение Class->GetSuperClass()->GetClassPathName()
35 Если (Class->ClassGeneratedBy && Class->ClassGeneratedBy->IsA(UBlueprint::StaticClass()))
37   Записывает в Blueprint значение Cast<UBlueprint>(Class->ClassGeneratedBy)
39 Иначе
41   Записывает в Blueprint значение nullptr
44 Записывает в bPassesFilter значение false
45 Записывает в bPassesFilterRegardlessTextFilter значение false
```

<a id="sym-1013496"></a>

## FClassViewerNode::FClassViewerNode

Source/Editor/ClassViewer/Private/ClassViewerNode.cpp, строка 48 · function

```
FClassViewerNode::FClassViewerNode(const FString & InClassName,const FString & InClassDisplayName)
```

AST · строки 48–57

```
50 Записывает в ClassName значение MakeShareable(new FString(InClassName))
51 Записывает в ClassDisplayName значение MakeShareable(new FString(InClassDisplayName))
52 Записывает в bPassesFilter значение false
53 Записывает в bPassesFilterRegardlessTextFilter значение false
55 Записывает в Class значение nullptr
56 Записывает в Blueprint значение nullptr
```

<a id="sym-1013497"></a>

## FClassViewerNode::FClassViewerNode

Source/Editor/ClassViewer/Private/ClassViewerNode.cpp, строка 59 · function

```
FClassViewerNode::FClassViewerNode(const FClassViewerNode & InCopyObject)
```

AST · строки 59–77

```
61 Записывает в ClassName значение InCopyObject.ClassName
62 Записывает в ClassDisplayName значение InCopyObject.ClassDisplayName
63 Записывает в bPassesFilter значение InCopyObject.bPassesFilter
64 Записывает в bPassesFilterRegardlessTextFilter значение InCopyObject.bPassesFilterRegardlessTextFilter
66 Записывает в Class значение InCopyObject.Class
67 Записывает в Blueprint значение InCopyObject.Blueprint
69 Записывает в UnloadedBlueprintData значение InCopyObject.UnloadedBlueprintData
71 Записывает в ClassPath значение InCopyObject.ClassPath
72 Записывает в ParentClassPath значение InCopyObject.ParentClassPath
73 Записывает в ClassName значение InCopyObject.ClassName
74 Записывает в BlueprintAssetPath значение InCopyObject.BlueprintAssetPath
```

<a id="sym-1013498"></a>

## FClassViewerNode::AddChild

Source/Editor/ClassViewer/Private/ClassViewerNode.cpp, строка 84 · function

```
void FClassViewerNode::AddChild(TSharedPtr<FClassViewerNode> Child)
```

AST · строки 84–89

```
86 Вызывает check(Child.IsValid())
87 Записывает в Child->ParentNode значение AsShared()
88 Вызывает ChildrenList.Add(Child)
```

<a id="sym-1013499"></a>

## FClassViewerNode::IsRestricted

Source/Editor/ClassViewer/Private/ClassViewerNode.cpp, строка 91 · function

```
bool FClassViewerNode::IsRestricted() const
```

AST · строки 91–94

```
93 Возвращает PropertyHandle.IsValid() && PropertyHandle->IsRestricted(*ClassName)
```

<a id="sym-1013500"></a>

## FClassViewerNode::GetClassName

Source/Editor/ClassViewer/Private/ClassViewerNode.cpp, строка 96 · function

```
TSharedPtr<FString> FClassViewerNode::GetClassName(EClassViewerNameTypeToDisplay NameType) const
```

AST · строки 96–123

```
98 Выбор ветви — switch (NameType)
100   Ветка EClassViewerNameTypeToDisplay::ClassName
101     Возвращает ClassName
102   Ветка EClassViewerNameTypeToDisplay::DisplayName
103     Возвращает ClassDisplayName
104   Ветка EClassViewerNameTypeToDisplay::Dynamic
105     Объявляет — FString CombinedName;
106     Объявляет — FString SanitizedName = FName::NameToDisplayString(*ClassName.Get(), false);
107     Если (ClassDisplayName.IsValid() && !ClassDisplayName->IsEmpty() && !ClassDisplayName->Equals(SanitizedName) && !ClassDisplayName->Equals(*ClassName.Get()))
109       Объявляет — TArray<FStringFormatArg> Args;
110       Вызывает Args.Add(*ClassName.Get())
111       Вызывает Args.Add(*ClassDisplayName.Get())
112       Записывает в CombinedName значение FString::Format(TEXT("{0} ({1})"), Args)
114     Иначе
116       Записывает в CombinedName значение *ClassName.Get()
118     Возвращает MakeShareable(new FString(CombinedName))
121 Вызывает ensureMsgf(false, TEXT("FClassViewerNode::GetClassName called with invalid name type."))
122 Возвращает ClassName
```

<a id="sym-1013501"></a>

## FClassViewerNode::IsClassPlaceable

Source/Editor/ClassViewer/Private/ClassViewerNode.cpp, строка 125 · function

```
bool FClassViewerNode::IsClassPlaceable() const
```

AST · строки 125–145

```
127 Объявляет — const UClass* LoadedClass = Class.Get();
128 Если (LoadedClass)
130   Объявляет — const bool bPlaceableFlags = !LoadedClass->HasAnyClassFlags(CLASS_Abstract | CLASS_NotPlaceable);
131   Объявляет — const bool bBasedOnActor = LoadedClass->IsChildOf(AActor::StaticClass());
132   Объявляет — const bool bNotABrush = !LoadedClass->IsChildOf(ABrush::StaticClass());
133   Возвращает bPlaceableFlags && bBasedOnActor && bNotABrush
136 Если (UnloadedBlueprintData.IsValid())
138   Объявляет — const bool bPlaceableFlags = !UnloadedBlueprintData->HasAnyClassFlags(CLASS_Abstract | CLASS_NotPlaceable);
139   Объявляет — const bool bBasedOnActor = UnloadedBlueprintData->IsChildOf(AActor::StaticClass());
140   Объявляет — const bool bNotABrush = !UnloadedBlueprintData->IsChildOf(ABrush::StaticClass());
141   Возвращает bPlaceableFlags && bBasedOnActor && bNotABrush
144 Возвращает false
```

<a id="sym-1013502"></a>

## FClassViewerNode::IsBlueprintClass

Source/Editor/ClassViewer/Private/ClassViewerNode.cpp, строка 147 · function

```
bool FClassViewerNode::IsBlueprintClass() const
```

AST · строки 147–150

```
149 Возвращает !BlueprintAssetPath.IsNull()
```

<a id="sym-1013503"></a>

## FClassViewerNode::IsEditorOnlyClass

Source/Editor/ClassViewer/Private/ClassViewerNode.cpp, строка 152 · function

```
bool FClassViewerNode::IsEditorOnlyClass() const
```

AST · строки 152–155

```
154 Возвращает Class.IsValid() && IsEditorOnlyObject(Class.Get())
```

<a id="sym-1013504"></a>

## FClassViewerNode::GetParentNode

Source/Editor/ClassViewer/Private/ClassViewerNode.cpp, строка 157 · function

```
TSharedPtr<FClassViewerNode> FClassViewerNode::GetParentNode() const
```

Возвращает результат ParentNode.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает ParentNode.Pin()
```

<a id="sym-1013505"></a>

## FClassViewerNode::FClassViewerNode

Source/Editor/ClassViewer/Private/ClassViewerNode.h, строка 19 · prototype

```
FClassViewerNode::FClassViewerNode(UClass * Class)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013495)

<a id="sym-1013506"></a>

## FClassViewerNode::FClassViewerNode

Source/Editor/ClassViewer/Private/ClassViewerNode.h, строка 28 · prototype

```
FClassViewerNode::FClassViewerNode(const FString & InClassName,const FString & InClassDisplayName)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013496)

Комментарий исходника

```
Creates a node for the widget's tree.

@param	InClassName						The name of the class this node represents.
@param	InClassDisplayName				The display name of the class this node represents
@param	bInIsPlaceable					true if the class is a placeable class.
```

<a id="sym-1013507"></a>

## FClassViewerNode::FClassViewerNode

Source/Editor/ClassViewer/Private/ClassViewerNode.h, строка 30 · prototype

```
FClassViewerNode::FClassViewerNode(const FClassViewerNode & InCopyObject)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013497)

<a id="sym-1013508"></a>

## FClassViewerNode::AddChild

Source/Editor/ClassViewer/Private/ClassViewerNode.h, строка 37 · prototype

```
void FClassViewerNode::AddChild(TSharedPtr<FClassViewerNode> Child)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013498)

Комментарий исходника

```
Adds the specified child to the node.

@param	Child							The child to be added to this node for the tree.
```

<a id="sym-1013509"></a>

## FClassViewerNode::GetClassName

Source/Editor/ClassViewer/Private/ClassViewerNode.h, строка 43 · function

```
TSharedPtr<FString> FClassViewerNode::GetClassName(bool bUseDisplayName=false) const
```

Выбирает возвращаемое выражение по условию bUseDisplayName. При истинном условии вычисляется ClassDisplayName, при ложном — ClassName.

AST · строки 43–46

```
45 Возвращает bUseDisplayName ? ClassDisplayName : ClassName
```

<a id="sym-1013510"></a>

## FClassViewerNode::GetClassName

Source/Editor/ClassViewer/Private/ClassViewerNode.h, строка 52 · prototype

```
TSharedPtr<FString> FClassViewerNode::GetClassName(EClassViewerNameTypeToDisplay NameType) const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013500)

Комментарий исходника

```
Retrieves the class name this node is associated with. This is not the literal UClass name as it is missing the _C for blueprints
@param	NameType	Whether to use the display name or class name
```

<a id="sym-1013511"></a>

## FClassViewerNode::GetChildrenList

Source/Editor/ClassViewer/Private/ClassViewerNode.h, строка 55 · function

```
TArray<TSharedPtr<FClassViewerNode>> & FClassViewerNode::GetChildrenList()
```

Границы Ctags · строки 55–58

```
57 Возвращает ChildrenList
```

<a id="sym-1013512"></a>

## FClassViewerNode::IsClassPlaceable

Source/Editor/ClassViewer/Private/ClassViewerNode.h, строка 61 · prototype

```
bool FClassViewerNode::IsClassPlaceable() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013501)

Комментарий исходника

```
Checks if the class is placeable.
```

<a id="sym-1013513"></a>

## FClassViewerNode::IsBlueprintClass

Source/Editor/ClassViewer/Private/ClassViewerNode.h, строка 64 · prototype

```
bool FClassViewerNode::IsBlueprintClass() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013502)

Комментарий исходника

```
Checks if this is a blueprint
```

<a id="sym-1013514"></a>

## FClassViewerNode::IsEditorOnlyClass

Source/Editor/ClassViewer/Private/ClassViewerNode.h, строка 67 · prototype

```
bool FClassViewerNode::IsEditorOnlyClass() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013503)

Комментарий исходника

```
Checks if this is an editor module class
```

<a id="sym-1013515"></a>

## FClassViewerNode::IsRestricted

Source/Editor/ClassViewer/Private/ClassViewerNode.h, строка 70 · prototype

```
bool FClassViewerNode::IsRestricted() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013499)

Комментарий исходника

```
Rather this class is not allowed for the specific context
```

<a id="sym-1013516"></a>

## FClassViewerNode::GetParentNode

Source/Editor/ClassViewer/Private/ClassViewerNode.h, строка 73 · prototype

```
TSharedPtr<FClassViewerNode> FClassViewerNode::GetParentNode() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013504)

Комментарий исходника

```
Get the parent node for this node.
```

<a id="sym-1013517"></a>

## UClassViewerProjectSettings::UClassViewerProjectSettings

Source/Editor/ClassViewer/Private/ClassViewerProjectSettings.cpp, строка 7 · function

```
UClassViewerProjectSettings::UClassViewerProjectSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — :Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1013518"></a>

## FClassViewerNodeNameLess::FClassViewerNodeNameLess

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 124 · function

```
FClassViewerNodeNameLess::FClassViewerNodeNameLess(EClassViewerNameTypeToDisplay NameTypeToDisplay=EClassViewerNameTypeToDisplay::ClassName)
```

AST · строки 124–124

```
124 Инициализирует — : NameTypeToDisplay(NameTypeToDisplay)
124 Пустое тело функции.
```

<a id="sym-1013519"></a>

## FClassViewerNodeNameLess::operator ()

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 126 · function

```
bool FClassViewerNodeNameLess::operator ()(TSharedPtr<FClassViewerNode> A,TSharedPtr<FClassViewerNode> B) const
```

AST · строки 126–137

```
128 Вызывает check(A.IsValid())
129 Вызывает check(B.IsValid())
133 Объявляет — bool bUseDisplayName = NameTypeToDisplay == EClassViewerNameTypeToDisplay::DisplayName;
134 Объявляет — const FString& NameA = *A->GetClassName(bUseDisplayName).Get();
135 Объявляет — const FString& NameB = *B->GetClassName(bUseDisplayName).Get();
136 Возвращает NameA.Compare(NameB, ESearchCase::IgnoreCase) < 0
```

<a id="sym-1013520"></a>

## FClassHierarchy::FClassHierarchy

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 145 · prototype

```
FClassHierarchy::FClassHierarchy()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013573)

<a id="sym-1013521"></a>

## FClassHierarchy::~FClassHierarchy

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 146 · prototype

```
FClassHierarchy::~FClassHierarchy()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013574)

<a id="sym-1013522"></a>

## FClassHierarchy::PopulateClassHierarchy

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 149 · prototype

```
void FClassHierarchy::PopulateClassHierarchy()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013589)

Комментарий исходника

```
Populates the class hierarchy tree, pulling in all the loaded and unloaded classes.
```

<a id="sym-1013523"></a>

## FClassHierarchy::PopulateClassHierarchy

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 150 · function

```
void FClassHierarchy::PopulateClassHierarchy(const FAssetData & InAssetData)
```

Передаёт управление PopulateClassHierarchy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 150–150

```
150 Вызывает PopulateClassHierarchy()
```

<a id="sym-1013524"></a>

## FClassHierarchy::SortChildren

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 155 · prototype

```
void FClassHierarchy::SortChildren(TSharedPtr<FClassViewerNode> & InRootNode)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013584)

Комментарий исходника

```
Recursive function to sort a tree.
@param InOutRootNode						The current node to sort.
```

<a id="sym-1013525"></a>

## FClassHierarchy::GetObjectRootNode

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 160 · function

```
const TSharedPtr<FClassViewerNode> FClassHierarchy::GetObjectRootNode() const
```

AST с фрагментами · строки 160–166

```
163 Вызывает check(ObjectClassRoot.IsValid())
165 Возвращает ObjectClassRoot
```

<a id="sym-1013526"></a>

## FClassHierarchy::FindParent

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 175 · prototype

```
TSharedPtr<FClassViewerNode> FClassHierarchy::FindParent(const TSharedPtr<FClassViewerNode> & InRootNode,FTopLevelAssetPath InParentClassname,const UClass * InParentClass)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013577)

Комментарий исходника

```
Finds the parent of a node, recursively going deeper into the hierarchy.
@param InRootNode							The current class node to examine.
@param InParentClassName					The classname to look for.
@param InParentClass						The parent class to look for.

@return The parent node.
```

<a id="sym-1013527"></a>

## FClassHierarchy::UpdateClassInNode

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 181 · prototype

```
void FClassHierarchy::UpdateClassInNode(FTopLevelAssetPath InGeneratedClassPath,UClass * InNewClass,UBlueprint * InNewBluePrint)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013579)

Комментарий исходника

```
Updates the Class of a node. Uses the generated class package name to find the node.
@param InGeneratedClassPath		The path of the generated class to find the node for.
@param InNewClass				The class to update the node with.
```

<a id="sym-1013528"></a>

## FClassHierarchy::FindNodeByGeneratedClassPath

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 188 · prototype

```
TSharedPtr<FClassViewerNode> FClassHierarchy::FindNodeByGeneratedClassPath(const TSharedPtr<FClassViewerNode> & InRootNode,FTopLevelAssetPath InGeneratedClassPath)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013578)

Комментарий исходника

```
Finds the node, recursively going deeper into the hierarchy. Does so by comparing generated class package names.
@param InGeneratedClassPath		The path of the generated class to find the node for.

@return The node.
```

<a id="sym-1013529"></a>

## FClassHierarchy::CreateNodesForLoadedClasses

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 195 · prototype

```
void FClassHierarchy::CreateNodesForLoadedClasses(TSharedPtr<FClassViewerNode> & OutRootNode,TMap<FTopLevelAssetPath,TSharedPtr<FClassViewerNode>> & InOutClassPathToNode)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013576)

Комментарий исходника

```
Adds UClass information to The node in InOutClassPathToNode for every loaded class, creating the node if it does not exist. Does not filter classes.
@param OutRootNode						Out parameter that receives the node pointer for the root UClass.
 @param InOutClassPathToNode				Map containing all nodes.
```

<a id="sym-1013530"></a>

## FClassHierarchy::OnReloadComplete

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 198 · prototype

```
void FClassHierarchy::OnReloadComplete(EReloadCompleteReason Reason)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013575)

Комментарий исходника

```
Called when reload has finished
```

<a id="sym-1013531"></a>

## FClassHierarchy::CreateOrUpdateUnloadedClassNode

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 207 · prototype

```
void FClassHierarchy::CreateOrUpdateUnloadedClassNode(TSharedPtr<FClassViewerNode> & InOutClassViewerNode,const FAssetData & InAssetData,FTopLevelAssetPath InClassPath)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013588)

Комментарий исходника

```
Makes or updates a class viewer node with the data for an unloaded blueprint asset.

@param InOutClassViewerNode		The node to save all the data into.
@param InAssetData				The asset data to pull the tags from.
@parma InClassPath				The class path
```

<a id="sym-1013532"></a>

## FClassHierarchy::FindClass

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 214 · prototype

```
void FClassHierarchy::FindClass(TSharedPtr<FClassViewerNode> InOutClassNode)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013585)

Комментарий исходника

```
Finds the UClass and UBlueprint for the passed in node, utilizing unloaded data to find it.

@param InOutClassNode		The node to find the class and fill out.
```

<a id="sym-1013533"></a>

## FClassHierarchy::SetClassFields

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 217 · prototype

```
void FClassHierarchy::SetClassFields(TSharedPtr<FClassViewerNode> & InOutClassNode,UClass & Class)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013586)

Комментарий исходника

```
Sets the fields calculated from the in-memory UClass on the given Node, if not already set.
```

<a id="sym-1013534"></a>

## FClassHierarchy::FindAndRemoveNodeByClassPath

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 227 · prototype

```
bool FClassHierarchy::FindAndRemoveNodeByClassPath(const TSharedPtr<FClassViewerNode> & InRootNode,FTopLevelAssetPath InClassPath)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013580)

Комментарий исходника

```
Recursively searches through the hierarchy to find and remove the asset. Used when deleting assets.

@param InRootNode	The node to start the search with.
@param InClassPath	The class path of the asset to delete

@return Returns true if the asset was found and deleted successfully.
```

<a id="sym-1013535"></a>

## FClassHierarchy::AddAsset

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 230 · prototype

```
void FClassHierarchy::AddAsset(const FAssetData & InAddedAssetData)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013583)

Комментарий исходника

```
Callback registered to the Asset Registry to be notified when an asset is added.
```

<a id="sym-1013536"></a>

## FClassHierarchy::RemoveAsset

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 233 · prototype

```
void FClassHierarchy::RemoveAsset(const FAssetData & InRemovedAssetData)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013582)

Комментарий исходника

```
Callback registered to the Asset Registry to be notified when an asset is removed.
```

<a id="sym-1013537"></a>

## FClassHierarchy::FixupClassCoreRedirects

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 236 · prototype

```
void FClassHierarchy::FixupClassCoreRedirects(FTopLevelAssetPath & InOutClassPath)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013587)

Комментарий исходника

```
Apply CoreRedirects on TopLevelAssetPath.
```

<a id="sym-1013538"></a>

## ClassViewer::Helpers::DECLARE_MULTICAST_DELEGATE

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 251 · prototype

```
ClassViewer::Helpers::DECLARE_MULTICAST_DELEGATE(FPopulateClassViewer)
```

Явное объявление · строки 251–251

```
Объявляет многоадресный делегат. Аргументы объявления — (FPopulateClassViewer). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1013539"></a>

## ClassViewer::Helpers::GetBlueprint

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 263 · prototype

```
UBlueprint * ClassViewer::Helpers::GetBlueprint(UClass * InClass)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013552)

Комментарий исходника

```
Pre-declare these functions.
```

<a id="sym-1013540"></a>

## ClassViewer::Helpers::UpdateClassInNode

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 264 · prototype

```
void ClassViewer::Helpers::UpdateClassInNode(FTopLevelAssetPath InGeneratedClassPath,UClass * InNewClass,UBlueprint * InNewBluePrint)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013563)

<a id="sym-1013541"></a>

## ClassViewer::Helpers::CanCreateBlueprintOfClass_IgnoreDeprecation

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 271 · function

```
bool ClassViewer::Helpers::CanCreateBlueprintOfClass_IgnoreDeprecation(UClass * InClass)
```

AST · строки 271–286

```
274 Объявляет — bool bIsClassDeprecated = InClass->HasAnyClassFlags(CLASS_Deprecated);
275 Обновляет InClass->ClassFlags операцией &= с ~CLASS_Deprecated
277 Объявляет — bool bCanCreateBlueprintOfClass = FKismetEditorUtilities::CanCreateBlueprintOfClass( InClass );
280 Если (bIsClassDeprecated)
282   Обновляет InClass->ClassFlags операцией |= с CLASS_Deprecated
285 Возвращает bCanCreateBlueprintOfClass
```

<a id="sym-1013542"></a>

## ClassViewer::Helpers::IsAbstract

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 292 · function

```
bool ClassViewer::Helpers::IsAbstract(const UClass * InClass)
```

Возвращает результат InClass->HasAnyClassFlags с аргументами CLASS_Abstract. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–295

```
294 Возвращает InClass->HasAnyClassFlags(CLASS_Abstract)
```

<a id="sym-1013543"></a>

## ClassViewer::Helpers::ConstructClassHierarchy

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 298 · function

```
void ClassViewer::Helpers::ConstructClassHierarchy()
```

AST · строки 298–309

```
300 Если (!ClassHierarchy.IsValid())
302   Записывает в ClassHierarchy значение MakeShareable(new FClassHierarchy)
305   Вызывает GWarn->BeginSlowTask( LOCTEXT("RebuildingClassHierarchy", "Rebuilding Class Hierarchy"), true )
306   Вызывает ClassHierarchy->PopulateClassHierarchy()
307   Вызывает GWarn->EndSlowTask()
```

<a id="sym-1013544"></a>

## ClassViewer::Helpers::DestroyClassHierachy

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 312 · function

```
void ClassViewer::Helpers::DestroyClassHierachy()
```

Передаёт управление ClassHierarchy.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 312–315

```
314 Вызывает ClassHierarchy.Reset()
```

<a id="sym-1013545"></a>

## ClassViewer::Helpers::PopulateClassHierarchy

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 318 · function

```
void ClassViewer::Helpers::PopulateClassHierarchy()
```

AST · строки 318–328

```
320 Если (bPopulateClassHierarchy)
322   Записывает в bPopulateClassHierarchy значение false
324   Вызывает GWarn->BeginSlowTask( LOCTEXT("RebuildingClassHierarchy", "Rebuilding Class Hierarchy"), true )
325   Вызывает ClassHierarchy->PopulateClassHierarchy()
326   Вызывает GWarn->EndSlowTask()
```

<a id="sym-1013546"></a>

## ClassViewer::Helpers::RequestPopulateClassHierarchy

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 331 · function

```
void ClassViewer::Helpers::RequestPopulateClassHierarchy()
```

Выполняет присваивание bPopulateClassHierarchy из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 331–334

```
333 Записывает в bPopulateClassHierarchy значение true
```

<a id="sym-1013547"></a>

## ClassViewer::Helpers::RefreshAll

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 337 · function

```
void ClassViewer::Helpers::RefreshAll()
```

Передаёт управление ClassViewer::Helpers::PopulateClassviewerDelegate.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 337–340

```
339 Вызывает ClassViewer::Helpers::PopulateClassviewerDelegate.Broadcast()
```

<a id="sym-1013548"></a>

## ClassViewer::Helpers::AddChildren_Tree

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 350 · function

```
bool ClassViewer::Helpers::AddChildren_Tree(TSharedPtr<FClassViewerNode> & InOutRootNode,const TSharedPtr<FClassViewerNode> & InOriginalRootNode,const TSharedPtr<FClassViewerFilter> & InClassFilter,const FClassViewerInitializationOptions & InInitOptions)
```

AST · строки 350–381

```
353 Объявляет — bool bCheckTextFilter = true;
354 Записывает в InOutRootNode->bPassesFilter значение InClassFilter->IsNodeAllowed(InInitOptions, InOutRootNode.ToSharedRef(), bCheckTextFilter)
356 Объявляет — bool bReturnPassesFilter = InOutRootNode->bPassesFilter;
358 Записывает в bCheckTextFilter значение false
359 Записывает в InOutRootNode->bPassesFilterRegardlessTextFilter значение bReturnPassesFilter || InClassFilter->IsNodeAllowed(InInitOptions, InOutRootNode.ToSharedRef(), bCheckTextFilter)
361 Объявляет — TArray< TSharedPtr< FClassViewerNode > >& ChildList = InOriginalRootNode->GetChildrenList();
362 Цикл — for(int32 ChildIdx = 0; ChildIdx < ChildList.Num(); ChildIdx++)
364   Объявляет — TSharedPtr< FClassViewerNode > NewNode = MakeShared<FClassViewerNode>( *ChildList[ChildIdx].Get() );
366   Объявляет — const bool bChildrenPassesFilter = AddChildren_Tree(NewNode, ChildList[ChildIdx], InClassFilter, InInitOptions);
367   Обновляет bReturnPassesFilter операцией |= с bChildrenPassesFilter
369   Если (bChildrenPassesFilter)
371     Вызывает InOutRootNode->AddChild(NewNode)
375 Если (bReturnPassesFilter)
377   Вызывает InOutRootNode->GetChildrenList().Sort(FClassViewerNodeNameLess(InInitOptions.NameTypeToDisplay))
380 Возвращает bReturnPassesFilter
```

<a id="sym-1013549"></a>

## ClassViewer::Helpers::GetClassTree

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 390 · function

```
void ClassViewer::Helpers::GetClassTree(TSharedPtr<FClassViewerNode> & InOutRootNode,const TSharedPtr<FClassViewerFilter> & InClassFilter,const FClassViewerInitializationOptions & InInitOptions)
```

AST · строки 390–413

```
393 Объявляет — const TSharedPtr< FClassViewerNode > ObjectClassRoot = ClassHierarchy->GetObjectRootNode();
396 Записывает в InOutRootNode значение MakeShared<FClassViewerNode>(*ObjectClassRoot)
398 Если (InInitOptions.bIsActorsOnly)
400   Цикл — for (int32 ClassIdx = 0; ClassIdx < ObjectClassRoot->GetChildrenList().Num(); ClassIdx++)
402     Объявляет — TSharedPtr<FClassViewerNode> ChildNode = MakeShared<FClassViewerNode>(*ObjectClassRoot->GetChildrenList()[ClassIdx].Get());
403     Если (AddChildren_Tree(ChildNode, ObjectClassRoot->GetChildrenList()[ClassIdx], InClassFilter, InInitOptions))
405       Вызывает InOutRootNode->AddChild(ChildNode)
409 Иначе
411   Вызывает AddChildren_Tree(InOutRootNode, ObjectClassRoot, InClassFilter, InInitOptions)
```

<a id="sym-1013550"></a>

## ClassViewer::Helpers::AddChildren_List

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 423 · function

```
void ClassViewer::Helpers::AddChildren_List(TArray<TSharedPtr<FClassViewerNode>> & InOutNodeList,const TSharedPtr<FClassViewerNode> & InOriginalRootNode,const TSharedPtr<FClassViewerFilter> & InClassFilter,const FClassViewerInitializationOptions & InInitOptions)
```

AST · строки 423–445

```
426 Объявляет — const bool bCheckTextFilter = true;
427 Если (InClassFilter->IsNodeAllowed(InInitOptions, InOriginalRootNode.ToSharedRef(), bCheckTextFilter))
429   Объявляет — TSharedPtr< FClassViewerNode > NewNode = MakeShared<FClassViewerNode>(*InOriginalRootNode.Get());
430   Записывает в NewNode->bPassesFilter значение true
431   Записывает в NewNode->bPassesFilterRegardlessTextFilter значение true
432   Записывает в NewNode->PropertyHandle значение InOriginalRootNode->PropertyHandle
434   Вызывает InOutNodeList.Add(NewNode)
437 Перебор — for(const TSharedPtr<FClassViewerNode>& ChildNode : InOriginalRootNode->GetChildrenList())
439   Объявляет — FClassViewerInitializationOptions TempOptions = InInitOptions;
442   Записывает в TempOptions.bIsActorsOnly значение false
443   Вызывает AddChildren_List(InOutNodeList, ChildNode, InClassFilter, InInitOptions)
```

<a id="sym-1013551"></a>

## ClassViewer::Helpers::GetClassList

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 454 · function

```
void ClassViewer::Helpers::GetClassList(TArray<TSharedPtr<FClassViewerNode>> & InOutNodeList,const TSharedPtr<FClassViewerFilter> & InClassFilter,const FClassViewerInitializationOptions & InInitOptions)
```

AST · строки 454–478

```
457 Объявляет — const TSharedPtr< FClassViewerNode > ObjectClassRoot = ClassHierarchy->GetObjectRootNode();
460 Если (InInitOptions.bShowObjectRootClass)
462   Объявляет — const bool bCheckTextFilter = true;
463   Если (InClassFilter->IsNodeAllowed(InInitOptions, ObjectClassRoot.ToSharedRef(), bCheckTextFilter))
465     Объявляет — TSharedPtr< FClassViewerNode > NewNode = MakeShared<FClassViewerNode>(*ObjectClassRoot.Get());
466     Записывает в NewNode->bPassesFilter значение true
467     Записывает в NewNode->bPassesFilterRegardlessTextFilter значение true
468     Записывает в NewNode->PropertyHandle значение InInitOptions.PropertyHandle
470     Вызывает InOutNodeList.Add(NewNode)
474 Перебор — for(const TSharedPtr<FClassViewerNode>& ChildNode : ObjectClassRoot->GetChildrenList())
476   Вызывает AddChildren_List(InOutNodeList, ChildNode, InClassFilter, InInitOptions)
```

<a id="sym-1013552"></a>

## ClassViewer::Helpers::GetBlueprint

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 485 · function

```
UBlueprint * ClassViewer::Helpers::GetBlueprint(UClass * InClass)
```

AST · строки 485–493

```
487 Если ( InClass->ClassGeneratedBy && InClass->ClassGeneratedBy->IsA(UBlueprint::StaticClass()) )
489   Возвращает Cast<UBlueprint>(InClass->ClassGeneratedBy)
492 Возвращает nullptr
```

<a id="sym-1013553"></a>

## ClassViewer::Helpers::GetClassInfo

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 502 · function

```
void ClassViewer::Helpers::GetClassInfo(TWeakObjectPtr<UClass> InClass,bool & bInOutIsBlueprintBase,bool & bInOutHasBlueprint)
```

AST · строки 502–514

```
504 Если (UClass* Class = InClass.Get())
506   Записывает в bInOutIsBlueprintBase значение CanCreateBlueprintOfClass_IgnoreDeprecation( Class )
507   Записывает в bInOutHasBlueprint значение Class->ClassGeneratedBy != nullptr
509 Иначе
511   Записывает в bInOutIsBlueprintBase значение false
512   Записывает в bInOutHasBlueprint значение false
```

<a id="sym-1013554"></a>

## ClassViewer::Helpers::CreateBlueprint

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 522 · function

```
void ClassViewer::Helpers::CreateBlueprint(const FString & InBlueprintName,UClass * InCreationClass)
```

AST · строки 522–566

```
524 Если (InCreationClass == nullptr || !FKismetEditorUtilities::CanCreateBlueprintOfClass(InCreationClass))
526   Вызывает FMessageDialog::Open( EAppMsgType::Ok, NSLOCTEXT("UnrealEd", "InvalidClassToMakeBlueprintFrom", "Invalid class to make a Blueprint of."))
527   Завершает вызов без значения
531 Объявляет — FString PackageName = InBlueprintName;
534 Объявляет — UPackage* Package = CreatePackage( *PackageName);
535 Вызывает check(Package)
538 Объявляет — TArray<UPackage*> TopLevelPackages;
539 Вызывает TopLevelPackages.Add( Package->GetOutermost() )
540 Если ( !UPackageTools::HandleFullyLoadingPackages( TopLevelPackages, NSLOCTEXT("UnrealEd", "CreateANewObject", "Create a new object") ) )
543   Завершает вызов без значения
546 Объявляет — FName BPName(*FPackageName::GetLongPackageAssetName(PackageName));
548 Если (PromptUserIfExistingObject(BPName.ToString(), PackageName, Package))
551   Объявляет — UBlueprint* NewBP = FKismetEditorUtilities::CreateBlueprint(InCreationClass, Package, BPName, BPTYPE_Normal, UBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass(), FName("ClassViewer"));
552   Если (NewBP)
554     Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(NewBP)
557     Вызывает FAssetRegistryModule::AssetCreated(NewBP)
560     Вызывает Package->MarkPackageDirty()
565 Вызывает RefreshAll()
```

<a id="sym-1013555"></a>

## ClassViewer::Helpers::OpenCreateBlueprintDialog

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 571 · function

```
void ClassViewer::Helpers::OpenCreateBlueprintDialog(UClass * InCreationClass)
```

AST · строки 571–612

```
574 Объявляет — FString DefaultPath;
575 Объявляет — const FString DefaultDirectory = FEditorDirectories::Get().GetLastDirectory(ELastDirectory::NEW_ASSET);
576 Вызывает FPackageName::TryConvertFilenameToLongPackageName(DefaultDirectory, DefaultPath)
578 Если (DefaultPath.IsEmpty())
580   Записывает в DefaultPath значение TEXT("/Game/Blueprints")
584 Вызывает check(InCreationClass != nullptr)
585 Объявляет — const FString ClassName = InCreationClass->ClassGeneratedBy ? InCreationClass->ClassGeneratedBy->GetName() : InCreationClass->GetName();
586 Объявляет — FString DefaultName = LOCTEXT("PrefixNew", "New").ToString() + ClassName;
588 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
589 Объявляет — FString UniquePackageName;
590 Объявляет — FString UniqueAssetName;
591 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(DefaultPath / DefaultName, TEXT(""), UniquePackageName, UniqueAssetName)
592 Записывает в DefaultName значение FPaths::GetCleanFilename(UniqueAssetName)
595 Объявляет — FSaveAssetDialogConfig SaveAssetDialogConfig;
596 Записывает в SaveAssetDialogConfig.DialogTitleOverride значение LOCTEXT("CreateBlueprintDialogTitle", "Create Blueprint Class")
597 Записывает в SaveAssetDialogConfig.DefaultPath значение DefaultPath
598 Записывает в SaveAssetDialogConfig.DefaultAssetName значение DefaultName
599 Записывает в SaveAssetDialogConfig.ExistingAssetPolicy значение ESaveAssetDialogExistingAssetPolicy::AllowButWarn
601 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
602 Объявляет — FString SaveObjectPath = ContentBrowserModule.Get().CreateModalSaveAssetDialog(SaveAssetDialogConfig);
603 Если (!SaveObjectPath.IsEmpty())
605   Объявляет — const FString PackageName = FPackageName::ObjectPathToPackageName(SaveObjectPath);
606   Объявляет — const FString PackageFilename = FPackageName::LongPackageNameToFilename(PackageName);
607   Объявляет — const FString PackagePath = FPaths::GetPath(PackageFilename);
609   Вызывает CreateBlueprint(PackageName, InCreationClass)
610   Вызывает FEditorDirectories::Get().SetLastDirectory(ELastDirectory::NEW_ASSET, PackagePath)
```

<a id="sym-1013556"></a>

## ClassViewer::Helpers::GetCreateBlueprintTooltip

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 615 · function

```
FText ClassViewer::Helpers::GetCreateBlueprintTooltip(UClass * InCreationClass)
```

AST · строки 615–625

```
617 Если (InCreationClass->HasAnyClassFlags(CLASS_Deprecated))
619   Возвращает LOCTEXT("ClassViewerMenuCreateDeprecatedBlueprint_Tooltip", "Class is deprecated!")
621 Иначе
623   Возвращает LOCTEXT("ClassViewerMenuCreateBlueprint_Tooltip", "Creates a Blueprint Class using this class as a base.")
```

<a id="sym-1013557"></a>

## ClassViewer::Helpers::CanOpenCreateBlueprintDialog

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 628 · function

```
bool ClassViewer::Helpers::CanOpenCreateBlueprintDialog(UClass * InCreationClass)
```

AST · строки 628–631

```
630 Возвращает !InCreationClass->HasAnyClassFlags(CLASS_Deprecated)
```

<a id="sym-1013558"></a>

## ClassViewer::Helpers::OpenCreateCPlusPlusClassWizard

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 638 · function

```
void ClassViewer::Helpers::OpenCreateCPlusPlusClassWizard(UClass * InCreationClass)
```

AST · строки 638–645

```
640 Вызывает FGameProjectGenerationModule::Get().OpenAddCodeToProjectDialog( FAddToProjectConfig() .ParentClass(InCreationClass) .ParentWindow(FGlobalTabmanager::Get()->GetRootWindow()) )
```

<a id="sym-1013559"></a>

## ClassViewer::Helpers::LoadClass

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 652 · function

```
void ClassViewer::Helpers::LoadClass(TSharedPtr<FClassViewerNode> InOutClassNode)
```

AST · строки 652–673

```
654 Вызывает GWarn->BeginSlowTask(LOCTEXT("LoadPackage", "Loading Package..."), true)
655 Объявляет — UClass* Class = LoadObject<UClass>(nullptr, *InOutClassNode->ClassPath.ToString());
656 Вызывает GWarn->EndSlowTask()
658 Если (Class)
660   Записывает в InOutClassNode->Blueprint значение Cast<UBlueprint>(Class->ClassGeneratedBy)
661   Записывает в InOutClassNode->Class значение Class
664   Вызывает ClassViewer::Helpers::UpdateClassInNode(InOutClassNode->ClassPath, InOutClassNode->Class.Get(), InOutClassNode->Blueprint.Get() )
666 Иначе
668   Объявляет — FMessageLog EditorErrors("EditorErrors");
669   Объявляет — FFormatNamedArguments Arguments;
670   Вызывает Arguments.Add(TEXT("ObjectName"), FText::FromString(InOutClassNode->ClassPath.ToString()))
671   Вызывает EditorErrors.Error(FText::Format(LOCTEXT("PackageLoadFail", "Failed to load class {ObjectName}"), Arguments))
```

<a id="sym-1013560"></a>

## ClassViewer::Helpers::OpenBlueprintTool

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 680 · function

```
void ClassViewer::Helpers::OpenBlueprintTool(UBlueprint * InBlueprint)
```

AST · строки 680–686

```
682 Если ( InBlueprint != nullptr )
684   Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(InBlueprint)
```

<a id="sym-1013561"></a>

## ClassViewer::Helpers::OpenClassInIDE

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 693 · function

```
void ClassViewer::Helpers::OpenClassInIDE(UClass * InClass)
```

Передаёт управление FSourceCodeNavigation::NavigateToClass с аргументами InClass. Сам вызов записан как отдельная инструкция.

AST · строки 693–697

```
696 Вызывает FSourceCodeNavigation::NavigateToClass(InClass)
```

<a id="sym-1013562"></a>

## ClassViewer::Helpers::FindInContentBrowser

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 705 · function

```
void ClassViewer::Helpers::FindInContentBrowser(UBlueprint * InBlueprint,UClass * InClass)
```

AST · строки 705–720

```
708 Если (InBlueprint)
710   Объявляет — TArray<UObject*> Objects;
711   Вызывает Objects.Add(InBlueprint)
712   Вызывает GEditor->SyncBrowserToObjects(Objects)
714 Иначе
714   Если (InClass)
716     Объявляет — TArray<UObject*> Objects;
717     Вызывает Objects.Add(InClass)
718     Вызывает GEditor->SyncBrowserToObjects(Objects)
```

<a id="sym-1013563"></a>

## ClassViewer::Helpers::UpdateClassInNode

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 726 · function

```
void ClassViewer::Helpers::UpdateClassInNode(FTopLevelAssetPath InGeneratedClassPath,UClass * InNewClass,UBlueprint * InNewBluePrint)
```

Передаёт управление ClassHierarchy->UpdateClassInNode с аргументами InGeneratedClassPath, InNewClass, InNewBluePrint . Сам вызов записан как отдельная инструкция.

AST · строки 726–729

```
728 Вызывает ClassHierarchy->UpdateClassInNode(InGeneratedClassPath, InNewClass, InNewBluePrint )
```

<a id="sym-1013564"></a>

## ClassViewer::Helpers::CreateMenu

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 731 · function

```
TSharedRef<SWidget> ClassViewer::Helpers::CreateMenu(UClass * Class,const bool bIsBlueprint,const bool bHasBlueprint)
```

AST · строки 731–788

```
734 Объявляет — TSharedPtr< FUICommandList > Commands;
736 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
737 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, Commands);
739 Если (bIsBlueprint)
741   Объявляет — TAttribute<FText>::FGetter DynamicTooltipGetter;
742   Вызывает DynamicTooltipGetter.BindStatic(&ClassViewer::Helpers::GetCreateBlueprintTooltip, Class)
743   Объявляет — TAttribute<FText> DynamicTooltipAttribute = TAttribute<FText>::Create(DynamicTooltipGetter);
745   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClassViewerMenuCreateBlueprint", "Create Blueprint Class..."), DynamicTooltipAttribute, FSlateIcon(), FUIAction( FExecuteAction::CreateStatic(&ClassViewer::Helpers::OpenCreateBlueprintDialog, Class), FCanExecuteAction::CreateStatic(&ClassViewer::Helpers::CanOpenCreateBlueprintDialog, Class) ) )
756 Если (bHasBlueprint)
758   Вызывает MenuBuilder.BeginSection("ClassViewerDropDownHasBlueprint")
760   Объявляет — FUIAction Action(FExecuteAction::CreateStatic(&ClassViewer::Helpers::OpenBlueprintTool, ClassViewer::Helpers::GetBlueprint(Class)));
761   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("ClassViewerMenuEditBlueprint", "Edit Blueprint Class..."), LOCTEXT("ClassViewerMenuEditBlueprint_Tooltip", "Open the Blueprint Class in the editor."), FSlateIcon(), Action)
763   Вызывает MenuBuilder.EndSection()
765   Вызывает MenuBuilder.BeginSection("ClassViewerDropDownHasBlueprint2")
767   Объявляет — FUIAction Action(FExecuteAction::CreateStatic(&ClassViewer::Helpers::FindInContentBrowser, ClassViewer::Helpers::GetBlueprint(Class), Class));
768   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("ClassViewerMenuFindContent", "Find in Content Browser..."), LOCTEXT("ClassViewerMenuFindContent_Tooltip", "Find in Content Browser"), FSlateIcon(), Action)
770   Вызывает MenuBuilder.EndSection()
772 Иначе
774   Вызывает MenuBuilder.BeginSection("ClassViewerIsCode")
776   Объявляет — FUIAction Action(FExecuteAction::CreateStatic(&ClassViewer::Helpers::OpenClassInIDE, Class));
777   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("ClassViewerMenuOpenCPlusPlusClass", "Open Source Code..."), LOCTEXT("ClassViewerMenuOpenCPlusPlusClass_Tooltip", "Open the source file for this class in the IDE."), FSlateIcon(), Action)
780   Объявляет — FUIAction Action(FExecuteAction::CreateStatic(&ClassViewer::Helpers::OpenCreateCPlusPlusClassWizard, Class));
781   Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("ClassViewerMenuCreateCPlusPlusClass", "Create New C++ Class..."), LOCTEXT("ClassViewerMenuCreateCPlusPlusClass_Tooltip", "Creates a new C++ class using this class as a base."), FSlateIcon(), Action)
783   Вызывает MenuBuilder.EndSection()
787 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1013565"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 796 · prototype

```
DECLARE_DELEGATE_OneParam(FOnClassItemDoubleClickDelegate,TSharedPtr<FClassViewerNode>)
```

Явное объявление · строки 796–796

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnClassItemDoubleClickDelegate,TSharedPtr<FClassViewerNode>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1013566"></a>

## SClassItem::SLATE_BEGIN_ARGS

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 803 · function

```
SClassItem::SLATE_BEGIN_ARGS(SClassItem)
```

AST · строки 803–810

```
804 Инициализирует — : _ClassName() , _bIsPlaceable(false) , _bIsInClassViewer( true ) , _bDynamicClassLoading( true ) , _HighlightText() , _Font(FAppStyle::Get().GetFontStyle("NormalFont"))
810 Пустое тело функции.
```

<a id="sym-1013567"></a>

## SClassItem::SLATE_ARGUMENT

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 813 · function

```
SClassItem::SLATE_ARGUMENT(TSharedPtr<FString>,ClassName)
```

Границы Ctags · строки 813–941

```
840 Записывает в ClassName значение InArgs._ClassName
841 Записывает в bIsClassPlaceable значение InArgs._bIsPlaceable
842 Записывает в bIsInClassViewer значение InArgs._bIsInClassViewer
843 Записывает в bDynamicClassLoading значение InArgs._bDynamicClassLoading
844 Записывает в AssociatedNode значение InArgs._AssociatedNode
845 Записывает в OnDoubleClicked значение InArgs._OnClassItemDoubleClicked
847 Объявляет — bool bIsBlueprint(false);
848 Объявляет — bool bHasBlueprint(false);
852 Вызывает ClassViewer::Helpers::GetClassInfo(AssociatedNode->Class, bIsBlueprint, bHasBlueprint)
854 Операция — struct Local { static TSharedPtr<SToolTip> GetToolTip(TSharedPtr<FClassViewerNode> AssociatedNode) { TSharedPtr<SToolTip> ToolTip; if( AssociatedNode->PropertyHandle.IsValid() && AssociatedNode->IsRestricted() ) { FText RestrictionToolTip; AssociatedNode->PropertyHandle->GenerateRestrictionToolTip(*AssociatedNode->GetClassName(),RestrictionToolTip); ToolTip = IDocumentation::Get()->CreateToolTip(RestrictionToolTip, nullptr, "", ""); } else if (UClass* Class = AssociatedNode->Class.Get()) { UPackage* Package = Class->GetOutermost(); ToolTip = FEditorClassUtils::GetTooltip(Class); } else if (!AssociatedNode->ClassPath.IsNull()) { ToolTip = SNew(SToolTip).Text(FText::FromString(AssociatedNode->ClassPath.ToString())); } return ToolTip; } }
881 Объявляет — bool bIsRestricted = AssociatedNode->IsRestricted();
883 Объявляет — const FSlateBrush* ClassIcon = FSlateIconFinder::FindIconBrushForClass(AssociatedNode->Class.Get());
885 Операция — this->ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew( SExpanderArrow, SharedThis(this) ) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding( 0.0f, 2.0f, 6.0f, 2.0f ) [ SNew( SImage ) .Image( ClassIcon ) .Visibility( ClassIcon != FAppStyle::GetDefaultBrush()? EVisibility::Visible : EVisibility::Collapsed ) ] +SHorizontalBox::Slot() .FillWidth(1.0f) .Padding( 0.0f, 3.0f, 6.0f, 3.0f ) .VAlign(VAlign_Center) [ SNew( STextBlock ) .Text( FText::FromString(*ClassName.Get()) ) .Font(InArgs._Font) .HighlightText(InArgs._HighlightText) .ColorAndOpacity(FSlateColor::UseForeground()) .ToolTip(Local::GetToolTip(AssociatedNode)) .IsEnabled(!bIsRestricted) ] +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding( 0.0f, 1.0f, 6.0f, 1.0f ) [ SNew( SComboButton ) .ContentPadding(FMargin(2.0f)) .Visibility(this, &SClassItem::ShowOptions) .OnGetMenuContent(this, &SClassItem::GenerateDropDown) ] ]
932 Вызывает UE_LOGF(LogEditorClassViewer, VeryVerbose, "CLASS [%ls]", **ClassName)
935 Вызывает STableRow< TSharedPtr<FString> >::ConstructInternal( STableRow::FArguments() .ShowSelection(true) .OnDragDetected(InArgs._OnDragDetected), InOwnerTableView )
```

<a id="sym-1013568"></a>

## SClassItem::SLATE_ARGUMENT::Local::GetToolTip

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 857 · function

```
TSharedPtr<SToolTip> SClassItem::SLATE_ARGUMENT::Local::GetToolTip(TSharedPtr<FClassViewerNode> AssociatedNode)
```

AST · строки 857–878

```
859 Объявляет — TSharedPtr<SToolTip> ToolTip;
860 Если ( AssociatedNode->PropertyHandle.IsValid() && AssociatedNode->IsRestricted() )
862   Объявляет — FText RestrictionToolTip;
863   Вызывает AssociatedNode->PropertyHandle->GenerateRestrictionToolTip(*AssociatedNode->GetClassName(),RestrictionToolTip)
865   Записывает в ToolTip значение IDocumentation::Get()->CreateToolTip(RestrictionToolTip, nullptr, "", "")
867 Иначе
867   Если (UClass* Class = AssociatedNode->Class.Get())
869     Объявляет — UPackage* Package = Class->GetOutermost();
870     Записывает в ToolTip значение FEditorClassUtils::GetTooltip(Class)
872   Иначе
872     Если (!AssociatedNode->ClassPath.IsNull())
874       Записывает в ToolTip значение SNew(SToolTip).Text(FText::FromString(AssociatedNode->ClassPath.ToString()))
877 Возвращает ToolTip
```

<a id="sym-1013569"></a>

## SClassItem::OnMouseButtonDoubleClick

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 944 · function

```
FReply SClassItem::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 944–968

```
947 Если ( bIsInClassViewer )
949   Если ( bDynamicClassLoading && AssociatedNode->Class == nullptr && AssociatedNode->UnloadedBlueprintData.IsValid() && InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
951     Вызывает ClassViewer::Helpers::LoadClass(AssociatedNode)
954   Если (AssociatedNode->Blueprint.IsValid())
956     Вызывает ClassViewer::Helpers::OpenBlueprintTool(AssociatedNode->Blueprint.Get())
958   Иначе
960     Вызывает ClassViewer::Helpers::OpenClassInIDE(AssociatedNode->Class.Get())
963 Иначе
965   Вызывает OnDoubleClicked.ExecuteIfBound( AssociatedNode )
967 Возвращает FReply::Handled()
```

<a id="sym-1013570"></a>

## SClassItem::ShowOptions

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 970 · function

```
EVisibility SClassItem::ShowOptions() const
```

AST · строки 970–984

```
973 Если (bIsInClassViewer)
975   Объявляет — bool bIsBlueprint(false);
976   Объявляет — bool bHasBlueprint(false);
978   Вызывает ClassViewer::Helpers::GetClassInfo(AssociatedNode->Class, bIsBlueprint, bHasBlueprint)
980   Возвращает (bIsBlueprint || AssociatedNode->Blueprint.IsValid())? EVisibility::Visible : EVisibility::Collapsed
983 Возвращает EVisibility::Collapsed
```

<a id="sym-1013571"></a>

## SClassItem::GenerateDropDown

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 991 · function

```
TSharedRef<SWidget> SClassItem::GenerateDropDown()
```

AST · строки 991–1004

```
993 Если (UClass* Class = AssociatedNode->Class.Get())
995   Объявляет — bool bIsBlueprint(false);
996   Объявляет — bool bHasBlueprint(false);
998   Вызывает ClassViewer::Helpers::GetClassInfo(Class, bIsBlueprint, bHasBlueprint)
999   Записывает в bHasBlueprint значение AssociatedNode->Blueprint.IsValid()
1000   Возвращает ClassViewer::Helpers::CreateMenu(Class, bIsBlueprint, bHasBlueprint)
1003 Возвращает SNullWidget::NullWidget
```

<a id="sym-1013572"></a>

## OnModulesChanged

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1027 · function

```
void OnModulesChanged(FName ModuleThatChanged,EModuleChangeReason ReasonForChange)
```

Передаёт управление ClassViewer::Helpers::RequestPopulateClassHierarchy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1027–1030

```
1029 Вызывает ClassViewer::Helpers::RequestPopulateClassHierarchy()
```

<a id="sym-1013573"></a>

## FClassHierarchy::FClassHierarchy

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1032 · function

```
FClassHierarchy::FClassHierarchy()
```

AST · строки 1032–1048

```
1035 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
1036 Записывает в OnFilesLoadedRequestPopulateClassHierarchyDelegateHandle значение AssetRegistry.OnFilesLoaded().AddStatic( ClassViewer::Helpers::RequestPopulateClassHierarchy )
1037 Вызывает AssetRegistry.OnAssetAdded().AddRaw( this, &FClassHierarchy::AddAsset)
1038 Вызывает AssetRegistry.OnAssetRemoved().AddRaw( this, &FClassHierarchy::RemoveAsset )
1041 Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.AddRaw( this, &FClassHierarchy::OnReloadComplete )
1044 Записывает в OnBlueprintCompiledRequestPopulateClassHierarchyDelegateHandle значение GEditor->OnBlueprintCompiled().AddStatic(ClassViewer::Helpers::RequestPopulateClassHierarchy)
1045 Записывает в OnClassPackageLoadedOrUnloadedRequestPopulateClassHierarchyDelegateHandle значение GEditor->OnClassPackageLoadedOrUnloaded().AddStatic(ClassViewer::Helpers::RequestPopulateClassHierarchy)
1047 Вызывает FModuleManager::Get().OnModulesChanged().AddStatic(&OnModulesChanged)
```

<a id="sym-1013574"></a>

## FClassHierarchy::~FClassHierarchy

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1050 · function

```
FClassHierarchy::~FClassHierarchy()
```

AST · строки 1050–1075

```
1053 Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::Get().GetModulePtr<FAssetRegistryModule>(AssetRegistryConstants::ModuleName))
1055   Объявляет — IAssetRegistry* AssetRegistry = AssetRegistryModule->TryGet();
1056   Если (AssetRegistry)
1058     Вызывает AssetRegistry->OnFilesLoaded().Remove(OnFilesLoadedRequestPopulateClassHierarchyDelegateHandle)
1059     Вызывает AssetRegistry->OnAssetAdded().RemoveAll(this)
1060     Вызывает AssetRegistry->OnAssetRemoved().RemoveAll(this)
1064   Вызывает FCoreUObjectDelegates::ReloadCompleteDelegate.RemoveAll(this)
1066   Если (GEditor)
1069     Вызывает GEditor->OnBlueprintCompiled().Remove(OnBlueprintCompiledRequestPopulateClassHierarchyDelegateHandle)
1070     Вызывает GEditor->OnClassPackageLoadedOrUnloaded().Remove(OnClassPackageLoadedOrUnloadedRequestPopulateClassHierarchyDelegateHandle)
1074 Вызывает FModuleManager::Get().OnModulesChanged().RemoveAll(this)
```

<a id="sym-1013575"></a>

## FClassHierarchy::OnReloadComplete

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1077 · function

```
void FClassHierarchy::OnReloadComplete(EReloadCompleteReason Reason)
```

Передаёт управление ClassViewer::Helpers::RequestPopulateClassHierarchy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1077–1080

```
1079 Вызывает ClassViewer::Helpers::RequestPopulateClassHierarchy()
```

<a id="sym-1013576"></a>

## FClassHierarchy::CreateNodesForLoadedClasses

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1082 · function

```
void FClassHierarchy::CreateNodesForLoadedClasses(TSharedPtr<FClassViewerNode> & OutRootNode,TMap<FTopLevelAssetPath,TSharedPtr<FClassViewerNode>> & InOutClassPathToNode)
```

AST · строки 1082–1104

```
1084 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
1086   Объявляет — UClass* CurrentClass = *ClassIt;
1088   Если (CurrentClass->HasAnyClassFlags(CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_Hidden) || FBlueprintSupport::IsClassPlaceholder(CurrentClass) || FKismetEditorUtilities::IsClassABlueprintSkeleton(CurrentClass))
1092     Переходит к следующей итерации — continue;
1094   Объявляет — TSharedPtr<FClassViewerNode>& Node = InOutClassPathToNode.FindOrAdd(CurrentClass->GetClassPathName());
1095   Если (!Node)
1097     Записывает в Node значение MakeShared<FClassViewerNode>(CurrentClass->GetName(), CurrentClass->GetDisplayNameText().ToString())
1099   Вызывает SetClassFields(Node, *CurrentClass)
1101 Объявляет — TSharedPtr<FClassViewerNode>* ExistingRoot = InOutClassPathToNode.Find(UObject::StaticClass()->GetClassPathName());
1102 Вызывает check(ExistingRoot && ExistingRoot->IsValid())
1103 Записывает в OutRootNode значение *ExistingRoot
```

<a id="sym-1013577"></a>

## FClassHierarchy::FindParent

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1106 · function

```
TSharedPtr<FClassViewerNode> FClassHierarchy::FindParent(const TSharedPtr<FClassViewerNode> & InRootNode,FTopLevelAssetPath InParentClassname,const UClass * InParentClass)
```

AST · строки 1106–1144

```
1109 Если (InRootNode->ClassPath == InParentClassname)
1112   Возвращает InRootNode
1114 Иначе
1117   Объявляет — const UClass* ParentClass = InParentClass;
1119   Если (const UClass* RootClass = InRootNode->Class.Get())
1121     Если (ParentClass == RootClass)
1123       Возвращает InRootNode
1129 Объявляет — TSharedPtr< FClassViewerNode > ReturnNode;
1132 Цикл — for(int32 ChildClassIndex = 0; !ReturnNode.IsValid() && ChildClassIndex < InRootNode->GetChildrenList().Num(); ChildClassIndex++)
1135   Записывает в ReturnNode значение FindParent(InRootNode->GetChildrenList()[ChildClassIndex], InParentClassname, InParentClass)
1137   Если (ReturnNode.IsValid())
1139     Выходит из ближайшего цикла или switch — break;
1143 Возвращает ReturnNode
```

<a id="sym-1013578"></a>

## FClassHierarchy::FindNodeByGeneratedClassPath

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1146 · function

```
TSharedPtr<FClassViewerNode> FClassHierarchy::FindNodeByGeneratedClassPath(const TSharedPtr<FClassViewerNode> & InRootNode,FTopLevelAssetPath InGeneratedClassPath)
```

AST · строки 1146–1168

```
1148 Если (InRootNode->ClassPath == InGeneratedClassPath)
1150   Возвращает InRootNode
1153 Объявляет — TSharedPtr< FClassViewerNode > ReturnNode;
1156 Цикл — for(int32 ChildClassIndex = 0; !ReturnNode.IsValid() && ChildClassIndex < InRootNode->GetChildrenList().Num(); ChildClassIndex++)
1159   Записывает в ReturnNode значение FindNodeByGeneratedClassPath(InRootNode->GetChildrenList()[ChildClassIndex], InGeneratedClassPath)
1161   Если (ReturnNode.IsValid())
1163     Выходит из ближайшего цикла или switch — break;
1167 Возвращает ReturnNode
```

<a id="sym-1013579"></a>

## FClassHierarchy::UpdateClassInNode

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1170 · function

```
void FClassHierarchy::UpdateClassInNode(FTopLevelAssetPath InGeneratedClassPath,UClass * InNewClass,UBlueprint * InNewBluePrint)
```

AST · строки 1170–1179

```
1172 Объявляет — TSharedPtr< FClassViewerNode > Node = FindNodeByGeneratedClassPath(ObjectClassRoot, InGeneratedClassPath);
1174 Если ( Node.IsValid() )
1176   Записывает в Node->Class значение InNewClass
1177   Записывает в Node->Blueprint значение InNewBluePrint
```

<a id="sym-1013580"></a>

## FClassHierarchy::FindAndRemoveNodeByClassPath

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1181 · function

```
bool FClassHierarchy::FindAndRemoveNodeByClassPath(const TSharedPtr<FClassViewerNode> & InRootNode,FTopLevelAssetPath InClassPath)
```

AST · строки 1181–1209

```
1183 Вызывает FixupClassCoreRedirects(InClassPath)
1185 Объявляет — TFunction<bool(const TSharedPtr<FClassViewerNode>&)> FindAndRemoveNodeRecursive;
1186 Записывает в FindAndRemoveNodeRecursive значение [&InClassPath, &FindAndRemoveNodeRecursive](const TSharedPtr<FClassViewerNode>& InRootNode) { // Search the children recursively, one of them might have the parent. TArray<TSharedPtr<FClassViewerNode>>& ChildrenList = InRootNode->GetChildrenList(); for (int32 ChildClassIndex = 0; ChildClassIndex < ChildrenList.Num(); ChildClassIndex++) { if (ChildrenList[ChildClassIndex]->ClassPath == InClassPath) { ChildrenList.RemoveAt(ChildClassIndex); return true; } // Check the child, then check the return to see if it is valid. If it is valid, end the recursion. if (FindAndRemoveNodeRecursive(ChildrenList[ChildClassIndex])) { return true; } } return false; }
1208 Возвращает FindAndRemoveNodeRecursive(InRootNode)
```

<a id="sym-1013581"></a>

## FClassHierarchy::FindAndRemoveNodeByClassPath::__anonb1ac57c80102

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1187 · function

```
FClassHierarchy::FindAndRemoveNodeByClassPath::__anonb1ac57c80102(const TSharedPtr<FClassViewerNode>& InRootNode)
```

Лямбда AST · строки 1187–1206

```
1186 Захват лямбды — [&InClassPath, &FindAndRemoveNodeRecursive]
1189 Объявляет — TArray<TSharedPtr<FClassViewerNode>>& ChildrenList = InRootNode->GetChildrenList();
1190 Цикл — for (int32 ChildClassIndex = 0; ChildClassIndex < ChildrenList.Num(); ChildClassIndex++)
1192   Если (ChildrenList[ChildClassIndex]->ClassPath == InClassPath)
1194     Вызывает ChildrenList.RemoveAt(ChildClassIndex)
1195     Возвращает true
1199   Если (FindAndRemoveNodeRecursive(ChildrenList[ChildClassIndex]))
1201     Возвращает true
1205 Возвращает false
```

<a id="sym-1013582"></a>

## FClassHierarchy::RemoveAsset

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1211 · function

```
void FClassHierarchy::RemoveAsset(const FAssetData & InRemovedAssetData)
```

AST · строки 1211–1223

```
1215 Объявляет — bool bGenerateClassPathIfMissing = true;
1216 Объявляет — const FTopLevelAssetPath ClassPath = FEditorClassUtils::GetClassPathNameFromAsset(InRemovedAssetData, bGenerateClassPathIfMissing);
1218 Если (!ClassPath.IsNull() && FindAndRemoveNodeByClassPath(ObjectClassRoot, ClassPath))
1221   Вызывает ClassViewer::Helpers::RefreshAll()
```

<a id="sym-1013583"></a>

## FClassHierarchy::AddAsset

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1225 · function

```
void FClassHierarchy::AddAsset(const FAssetData & InAddedAssetData)
```

AST · строки 1225–1259

```
1227 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
1228 Если (AssetRegistry.IsLoadingAssets())
1230   Завершает вызов без значения
1233 Объявляет — const FTopLevelAssetPath ClassPath = FEditorClassUtils::GetClassPathNameFromAsset(InAddedAssetData);
1236 Если (!ClassPath.IsNull() && !FindNodeByGeneratedClassPath(ObjectClassRoot, ClassPath).IsValid())
1238   Объявляет — TSharedPtr<FClassViewerNode> NewNode;
1239   Вызывает CreateOrUpdateUnloadedClassNode(NewNode, InAddedAssetData, ClassPath)
1242   Вызывает FindClass(NewNode)
1245   Объявляет — FString ParentClassPath = NewNode->ParentClassPath.ToString();
1246   Объявляет — UClass* ParentClass = FindObject<UClass>(nullptr, *ParentClassPath);
1247   Объявляет — TSharedPtr< FClassViewerNode > ParentNode = FindParent(ObjectClassRoot, NewNode->ParentClassPath, ParentClass);
1248   Если (ParentNode.IsValid())
1250     Вызывает ParentNode->AddChild(NewNode)
1253     Вызывает SortChildren(ObjectClassRoot)
1256     Вызывает ClassViewer::Helpers::RefreshAll()
```

<a id="sym-1013584"></a>

## FClassHierarchy::SortChildren

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1261 · function

```
void FClassHierarchy::SortChildren(TSharedPtr<FClassViewerNode> & InRootNode)
```

AST · строки 1261–1272

```
1263 Объявляет — TArray< TSharedPtr< FClassViewerNode > >& ChildList = InRootNode->GetChildrenList();
1264 Цикл — for(int32 ChildIndex = 0; ChildIndex < ChildList.Num(); ChildIndex++)
1267   Вызывает SortChildren(ChildList[ChildIndex])
1271 Вызывает ChildList.Sort(FClassViewerNodeNameLess())
```

<a id="sym-1013585"></a>

## FClassHierarchy::FindClass

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1274 · function

```
void FClassHierarchy::FindClass(TSharedPtr<FClassViewerNode> InOutClassNode)
```

AST · строки 1274–1282

```
1276 Объявляет — UClass* Class = FindObject<UClass>(nullptr, *InOutClassNode->ClassPath.ToString());
1278 Если (Class)
1280   Вызывает SetClassFields(InOutClassNode, *Class)
```

<a id="sym-1013586"></a>

## FClassHierarchy::SetClassFields

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1284 · function

```
void FClassHierarchy::SetClassFields(TSharedPtr<FClassViewerNode> & InOutClassNode,UClass & Class)
```

AST · строки 1284–1308

```
1286 Если (InOutClassNode->Class.Get())
1289   Завершает вызов без значения
1293 Если (InOutClassNode->ClassPath.IsNull())
1295   Записывает в InOutClassNode->ClassPath значение Class.GetClassPathName()
1297 Если (InOutClassNode->ParentClassPath.IsNull())
1299   Если (Class.GetSuperClass())
1301     Записывает в InOutClassNode->ParentClassPath значение Class.GetSuperClass()->GetClassPathName()
1306 Записывает в InOutClassNode->Blueprint значение Cast<UBlueprint>(Class.ClassGeneratedBy)
1307 Записывает в InOutClassNode->Class значение &Class
```

<a id="sym-1013587"></a>

## FClassHierarchy::FixupClassCoreRedirects

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1311 · function

```
void FClassHierarchy::FixupClassCoreRedirects(FTopLevelAssetPath & InOutClassPath)
```

AST · строки 1311–1329

```
1313 Объявляет — const FCoreRedirectObjectName OldName = FCoreRedirectObjectName(InOutClassPath);
1314 Объявляет — const FCoreRedirectObjectName NewName = FCoreRedirects::GetRedirectedName(ECoreRedirectFlags::Type_Class, OldName);
1316 Если (OldName != NewName)
1318   Объявляет — const FString OldClassPath = InOutClassPath.ToString();
1321   Объявляет — const UClass* FoundOldClass = UClass::TryFindTypeSlow<UClass>(OldClassPath);
1322   Объявляет — const FTopLevelAssetPath NewClassPath(NewName.ToString());
1324   Если (!FoundOldClass || FoundOldClass->GetClassPathName() == NewClassPath)
1326     Записывает в InOutClassPath значение NewClassPath
```

<a id="sym-1013588"></a>

## FClassHierarchy::CreateOrUpdateUnloadedClassNode

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1332 · function

```
void FClassHierarchy::CreateOrUpdateUnloadedClassNode(TSharedPtr<FClassViewerNode> & InOutClassViewerNode,const FAssetData & InAssetData,FTopLevelAssetPath InClassPath)
```

AST · строки 1332–1388

```
1334 Если (!InOutClassViewerNode)
1336   Объявляет — const FString ClassName = InAssetData.AssetName.ToString();
1337   Объявляет — FString ClassDisplayName = InAssetData.GetTagValueRef<FString>(FBlueprintTags::BlueprintDisplayName);
1338   Если (ClassDisplayName.IsEmpty())
1340     Записывает в ClassDisplayName значение ClassName
1342   Записывает в InOutClassViewerNode значение MakeShared<FClassViewerNode>(ClassName, ClassDisplayName)
1345 Если (InOutClassViewerNode->UnloadedBlueprintData.IsValid())
1348   Завершает вызов без значения
1353 Записывает в InOutClassViewerNode->ClassPath значение InClassPath
1355 Если (InOutClassViewerNode->ParentClassPath.IsNull())
1357   Объявляет — FString ParentClassPathString;
1358   Если (InAssetData.GetTagValue(FBlueprintTags::ParentClassPath, ParentClassPathString))
1360     Объявляет — FTopLevelAssetPath ParentClassPath(FTopLevelAssetPath(*FPackageName::ExportTextPathToObjectPath(ParentClassPathString)));
1361     Вызывает FixupClassCoreRedirects(ParentClassPath)
1362     Записывает в InOutClassViewerNode->ParentClassPath значение ParentClassPath
1368 Записывает в InOutClassViewerNode->BlueprintAssetPath значение InAssetData.GetSoftObjectPath()
1371 Объявляет — TSharedPtr<FUnloadedBlueprintData> UnloadedBlueprintData = MakeShareable(new FUnloadedBlueprintData(InOutClassViewerNode));
1372 Записывает в InOutClassViewerNode->UnloadedBlueprintData значение UnloadedBlueprintData
1374 Объявляет — const bool bNormalBlueprintType = InAssetData.GetTagValueRef<FString>(FBlueprintTags::BlueprintType) == TEXT("BPType_Normal");
1375 Вызывает InOutClassViewerNode->UnloadedBlueprintData->SetNormalBlueprintType(bNormalBlueprintType)
1378 Объявляет — const uint32 ClassFlags = InAssetData.GetTagValueRef<uint32>(FBlueprintTags::ClassFlags);
1379 Вызывает InOutClassViewerNode->UnloadedBlueprintData->SetClassFlags(ClassFlags)
1382 Объявляет — TArray<FString> ImplementedInterfaces;
1383 Вызывает FEditorClassUtils::GetImplementedInterfaceClassPathsFromAsset(InAssetData, ImplementedInterfaces)
1384 Перебор — for (const FString& InterfacePath : ImplementedInterfaces)
1386   Вызывает UnloadedBlueprintData->AddImplementedInterface(InterfacePath)
```

<a id="sym-1013589"></a>

## FClassHierarchy::PopulateClassHierarchy

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1390 · function

```
void FClassHierarchy::PopulateClassHierarchy()
```

AST · строки 1390–1475

```
1392 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FClassHierarchy::PopulateClassHierarchy)
1397 Объявляет — TMap<FTopLevelAssetPath, TSharedPtr<FClassViewerNode>> ClassPathToNode;
1402 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
1403 Объявляет — FString ClassPathString;
1405 Объявляет — TArray<FAssetData> Assets;
1406 Вызывает AssetRegistry.GetAssetsByClass(UBlueprint::StaticClass()->GetClassPathName(), Assets, /*bSearchSubClasses=*/true)
1408 Перебор — for (const FAssetData& AssetData : Assets)
1410   Объявляет — FTopLevelAssetPath ClassPath = FEditorClassUtils::GetClassPathNameFromAssetTag(AssetData);
1411   Если (!ClassPath.IsNull())
1413     Вызывает FixupClassCoreRedirects(ClassPath)
1414     Объявляет — TSharedPtr<FClassViewerNode>& Node = ClassPathToNode.FindOrAdd(ClassPath);
1415     Вызывает CreateOrUpdateUnloadedClassNode(Node, AssetData, ClassPath)
1417   Иначе
1419     Вызывает UE_LOGF(LogEditorClassViewer, Warning, "AssetRegistry Blueprint %ls is missing tag value for %ls. Blueprint will not be available to ClassViewer when unloaded.", *AssetData.GetObjectPathString(), *FBlueprintTags::GeneratedClassPath.ToString())
1424 Вызывает Assets.Reset()
1425 Вызывает AssetRegistry.GetAssetsByClass(UBlueprintGeneratedClass::StaticClass()->GetClassPathName(), Assets, /*bSearchSubClasses=*/true)
1427 Перебор — for (const FAssetData& AssetData : Assets)
1429   Объявляет — FTopLevelAssetPath ClassPathNameFromAssetPath = AssetData.GetSoftObjectPath().GetAssetPath();
1430   Вызывает FixupClassCoreRedirects(ClassPathNameFromAssetPath)
1431   Объявляет — TSharedPtr<FClassViewerNode>& Node = ClassPathToNode.FindOrAdd(ClassPathNameFromAssetPath);
1432   Вызывает CreateOrUpdateUnloadedClassNode(Node, AssetData, ClassPathNameFromAssetPath)
1437 Вызывает CreateNodesForLoadedClasses(ObjectClassRoot, ClassPathToNode)
1440 Перебор — for (TPair<FTopLevelAssetPath, TSharedPtr<FClassViewerNode>>& KVPair : ClassPathToNode)
1442   Объявляет — TSharedPtr<FClassViewerNode>& Node = KVPair.Value;
1443   Если (Node == ObjectClassRoot)
1446     Переходит к следующей итерации — continue;
1448   Объявляет — TSharedPtr<FClassViewerNode>* ParentNodePtr = nullptr;
1449   Если (!Node->ParentClassPath.IsNull())
1451     Записывает в ParentNodePtr значение ClassPathToNode.Find(Node->ParentClassPath)
1452     Если (!ParentNodePtr)
1454       Объявляет — FSoftObjectPath SoftParentClass(Node->ParentClassPath);
1455       Вызывает UAssetRegistryHelpers::FixupRedirectedAssetPath(SoftParentClass)
1456       Записывает в ParentNodePtr значение ClassPathToNode.Find(FTopLevelAssetPath(SoftParentClass.ToString()))
1459   Если (!ParentNodePtr)
1461     Вызывает UE_LOGF(LogEditorClassViewer, Warning, "Class %ls has parent %ls, but this parent is not found. The Class will not be shown in ClassViewer.", *KVPair.Key.ToString(), *Node->ParentClassPath.ToString())
1463     Переходит к следующей итерации — continue;
1465   Объявляет — TSharedPtr<FClassViewerNode>& ParentNode = *ParentNodePtr;
1466   Вызывает check(ParentNode)
1467   Вызывает ParentNode->AddChild(Node)
1471 Вызывает SortChildren(ObjectClassRoot)
1474 Вызывает ClassViewer::Helpers::RefreshAll()
```

<a id="sym-1013590"></a>

## SClassViewer::Construct

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1478 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SClassViewer::Construct(const FArguments & InArgs,const FClassViewerInitializationOptions & InInitOptions)
```

AST · строки 1478–1779

```
1480 Записывает в bNeedsRefresh значение true
1481 Записывает в NumClasses значение 0
1484 Вызывает UClassViewerSettings::OnSettingChanged().AddSP(this, &SClassViewer::HandleSettingChanged)
1486 Записывает в InitOptions значение InInitOptions
1488 Записывает в OnClassPicked значение InArgs._OnClassPickedDelegate
1490 Записывает в bSaveExpansionStates значение true
1491 Записывает в bPendingSetExpansionStates значение false
1493 Записывает в ClassFilter значение MakeShareable(new FClassViewerFilter(InitOptions))
1495 Записывает в bEnableClassDynamicLoading значение InInitOptions.bEnableClassDynamicLoading
1497 Объявляет — EVisibility HeaderVisibility = (this->InitOptions.Mode == EClassViewerMode::ClassBrowsing)? EVisibility::Visible : EVisibility::Collapsed;
1500 Если ( InitOptions.DisplayMode == EClassViewerDisplayMode::DefaultView )
1503   Если ( InitOptions.Mode == EClassViewerMode::ClassBrowsing )
1505     Записывает в InitOptions.DisplayMode значение EClassViewerDisplayMode::TreeView
1507   Иначе
1509     Записывает в InitOptions.DisplayMode значение EClassViewerDisplayMode::ListView
1514 Вызывает CustomClassFilterOptions.Empty(InitOptions.ClassFilters.Num())
1517 Объявляет — TArray<TSharedRef<FClassViewerFilterOption>> FilterOptions;
1518 Перебор — for (TSharedRef<IClassViewerFilter> CustomFilter : InitOptions.ClassFilters)
1521   Вызывает CustomFilter->GetFilterOptions(FilterOptions)
1522   Вызывает CustomClassFilterOptions.Append(FilterOptions)
1525   Вызывает FilterOptions.Reset()
1528 Объявляет — TSharedRef<SWidget> FiltersWidget = SNullWidget::NullWidget;
1530 Если (InitOptions.Mode == EClassViewerMode::ClassBrowsing)
1532   Записывает в FiltersWidget значение SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "GenericFilters.ComboButtonStyle") .ForegroundColor(FLinearColor::White) .ContentPadding(0) .ToolTipText(LOCTEXT("Filters_Tooltip", "Filter options for the Class Viewer.")) .OnGetMenuContent(this, &SClassViewer::FillFilterEntries) .HasDownArrow(true) .ContentPadding(FMargin(1, 0)) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "GenericFilters.TextStyle") .Font(FAppStyle::Get().GetFontStyle("FontAwesome.9")) .Text(FText::FromString(FString(TEXT("\xf0b0"))) /*fa-filter*/) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(2, 0, 0, 0) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "GenericFilters.TextStyle") .Text(LOCTEXT("Filters", "Filters")) ] ]
1564 Объявляет — FEditorWidgetsModule& EditorWidgetsModule = FModuleManager::LoadModuleChecked<FEditorWidgetsModule>("EditorWidgets");
1565 Объявляет — TSharedRef<SWidget> AssetDiscoveryIndicator = EditorWidgetsModule.CreateAssetDiscoveryIndicator(EAssetDiscoveryIndicatorScaleMode::Scale_Vertical);
1566 Объявляет — FOnContextMenuOpening OnContextMenuOpening;
1567 Если ( InitOptions.Mode == EClassViewerMode::ClassBrowsing )
1569   Записывает в OnContextMenuOpening значение FOnContextMenuOpening::CreateSP(this, &SClassViewer::BuildMenuWidget)
1572 Вызывает SAssignNew(ClassList, SListView<TSharedPtr< FClassViewerNode > >) .SelectionMode(ESelectionMode::Single) .ListItemsSource(&RootTreeItems) // Generates the actual widget for a tree item .OnGenerateRow(this, &SClassViewer::OnGenerateRowForClassViewer) // Generates the right click menu. .OnContextMenuOpening(OnContextMenuOpening) // Find out when the user selects something in the tree .OnSelectionChanged(this, &SClassViewer::OnClassViewerSelectionChanged) .HeaderRow ( SNew(SHeaderRow) .Visibility(EVisibility::Collapsed) + SHeaderRow::Column(TEXT("Class")) .DefaultLabel(NSLOCTEXT("ClassViewer", "Class", "Class")) )
1589 Вызывает SAssignNew(ClassTree, STreeView<TSharedPtr< FClassViewerNode > >) .SelectionMode(ESelectionMode::Single) .TreeItemsSource(&RootTreeItems) // Called to child items for any given parent item .OnGetChildren(this, &SClassViewer::OnGetChildrenForClassViewerTree) // Called to handle recursively expanding/collapsing items .OnSetExpansionRecursive(this, &SClassViewer::SetAllExpansionStates_Helper) // Generates the actual widget for a tree item .OnGenerateRow(this, &SClassViewer::OnGenerateRowForClassViewer) // Generates the right click menu. .OnContextMenuOpening(OnContextMenuOpening) // Find out when the user selects something in the tree .OnSelectionChanged(this, &SClassViewer::OnClassViewerSelectionChanged) // Called when the expansion state of an item changes .OnExpansionChanged(this, &SClassViewer::OnClassViewerExpansionChanged) .HeaderRow ( SNew(SHeaderRow) .Visibility(EVisibility::Collapsed) + SHeaderRow::Column(TEXT("Class")) .DefaultLabel(NSLOCTEXT("ClassViewer", "Class", "Class")) )
1611 Объявляет — TSharedRef<STreeView<TSharedPtr< FClassViewerNode > > > ClassTreeView = ClassTree.ToSharedRef();
1612 Объявляет — TSharedRef<SListView<TSharedPtr< FClassViewerNode > > > ClassListView = ClassList.ToSharedRef();
1614 Объявляет — bool bHasTitle = InitOptions.ViewerTitleString.IsEmpty() == false;
1617 Объявляет — TSharedPtr< SWidget > ClassViewerContent;
1619 Записывает в ClassViewerContent значение SNew(SBox) .MaxDesiredHeight(800.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush(InitOptions.bShowBackgroundBorder ? "ToolPanel.GroupBorder" : "NoBorder")) [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Visibility(bHasTitle ? EVisibility::Visible : EVisibility::Collapsed) .ColorAndOpacity(FAppStyle::GetColor("MultiboxHookColor")) .Text(InitOptions.ViewerTitleString) ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 2.0f) [ FiltersWidget ] + SHorizontalBox::Slot() .Padding(2.0f, 2.0f, 6.0f, 2.0f) [ SAssignNew(SearchBox, SSearchBox) .OnTextChanged( this, &SClassViewer::OnFilterTextChanged ) .OnTextCommitted( this, &SClassViewer::OnFilterTextCommitted ) ] // View mode combo button + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f, 2.0f) [ SAssignNew(ViewOptionsComboButton, SComboButton) .ContentPadding(0) .ForegroundColor(FSlateColor::UseForeground()) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .HasDownArrow(false) .OnGetMenuContent(this, &SClassViewer::GetViewButtonContent) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ] +SVerticalBox::Slot() .AutoHeight() [ SNew(SSeparator) .Visibility(HeaderVisibility) ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScrollBorder, ClassTreeView) .Visibility(InitOptions.DisplayMode == EClassViewerDisplayMode::TreeView ? EVisibility::Visible : EVisibility::Collapsed) [ ClassTreeView ] ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SScrollBorder, ClassListView) .Visibility(InitOptions.DisplayMode == EClassViewerDisplayMode::ListView ? EVisibility::Visible : EVisibility::Collapsed) [ ClassListView ] ] ] +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Bottom) .Padding(FMargin(24, 0, 24, 0)) [ // Asset discovery indicator AssetDiscoveryIndicator ] ] // Bottom panel + SVerticalBox::Slot() .AutoHeight() .VAlign(VAlign_Center) .Padding(4.0f) [ SNew(STextBlock) .Text(this, &SClassViewer::GetClassCountText) ] ] ]
1740 Если (ViewOptionsComboButton.IsValid())
1742   Вызывает ViewOptionsComboButton->SetVisibility(InitOptions.bAllowViewOptions ? EVisibility::Visible : EVisibility::Collapsed)
1747 Если ( InitOptions.Mode == EClassViewerMode::ClassPicker && InitOptions.DisplayMode == EClassViewerDisplayMode::ListView )
1749   Операция — this->ChildSlot [ SNew(SListViewSelectorDropdownMenu<TSharedPtr<FClassViewerNode>>, SearchBox, ClassList) [ ClassViewerContent.ToSharedRef() ] ]
1757 Иначе
1759   Операция — this->ChildSlot [ ClassViewerContent.ToSharedRef() ]
1766 Вызывает ClassViewer::Helpers::ConstructClassHierarchy()
1769 Если ( this->InitOptions.Mode == EClassViewerMode::ClassBrowsing )
1772   Вызывает MenuPlaceableOnly_Execute()
1775 Вызывает ClassViewer::Helpers::PopulateClassviewerDelegate.AddSP(this, &SClassViewer::Refresh)
1778 Записывает в bPendingFocusNextFrame значение true
```

<a id="sym-1013591"></a>

## SClassViewer::GetContent

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1782 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION TSharedRef<SWidget> SClassViewer::GetContent()
```

Возвращает результат SharedThis с аргументами  this . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1782–1785

```
1784 Возвращает SharedThis( this )
```

<a id="sym-1013592"></a>

## SClassViewer::~SClassViewer

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1787 · function

```
SClassViewer::~SClassViewer()
```

AST · строки 1787–1793

```
1789 Вызывает ClassViewer::Helpers::PopulateClassviewerDelegate.RemoveAll(this)
1792 Вызывает UClassViewerSettings::OnSettingChanged().RemoveAll(this)
```

<a id="sym-1013593"></a>

## SClassViewer::ClearSelection

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1795 · function

```
void SClassViewer::ClearSelection()
```

Передаёт управление ClassTree->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1795–1798

```
1797 Вызывает ClassTree->ClearSelection()
```

<a id="sym-1013594"></a>

## SClassViewer::OnGetChildrenForClassViewerTree

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1800 · function

```
void SClassViewer::OnGetChildrenForClassViewerTree(TSharedPtr<FClassViewerNode> InParent,TArray<TSharedPtr<FClassViewerNode>> & OutChildren)
```

AST · строки 1800–1804

```
1803 Записывает в OutChildren значение InParent->GetChildrenList()
```

<a id="sym-1013595"></a>

## SClassViewer::OnClassViewerSelectionChanged

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1806 · function

```
void SClassViewer::OnClassViewerSelectionChanged(TSharedPtr<FClassViewerNode> Item,ESelectInfo::Type SelectInfo)
```

AST · строки 1806–1853

```
1809 Если (SelectInfo == ESelectInfo::OnNavigation && InitOptions.DisplayMode == EClassViewerDisplayMode::ListView)
1811   Завершает вызов без значения
1815 Если (Item.IsValid() == false || Item->IsRestricted())
1817   Завершает вызов без значения
1820 Если (InitOptions.Mode == EClassViewerMode::ClassBrowsing)
1823   Вызывает GUnrealEd->SetCurrentClass( Item->Class.Get() )
1825 Иначе
1827   Объявляет — UClass* Class = Item->Class.Get();
1830   Если ( bEnableClassDynamicLoading && !Class && Item->UnloadedBlueprintData.IsValid() )
1832     Вызывает ClassViewer::Helpers::LoadClass( Item )
1835     Вызывает Refresh()
1839   Если ( ( Item->Class.IsValid() || !Class ))
1843     Если (Item->bPassesFilterRegardlessTextFilter || Item->bPassesFilter)
1845       Вызывает OnClassPicked.ExecuteIfBound( Item->Class.Get() )
1847     Иначе
1849       Вызывает OnClassPicked.ExecuteIfBound( nullptr )
```

<a id="sym-1013596"></a>

## SClassViewer::OnClassViewerExpansionChanged

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1855 · function

```
void SClassViewer::OnClassViewerExpansionChanged(TSharedPtr<FClassViewerNode> Item,bool bExpanded)
```

AST · строки 1855–1864

```
1858 Если (Item.IsValid() == false || Item->IsRestricted())
1860   Завершает вызов без значения
1863 Вызывает ExpansionStateMap.Add(*(Item->GetClassName()), bExpanded)
```

<a id="sym-1013597"></a>

## SClassViewer::BuildMenuWidget

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1866 · function

```
TSharedPtr<SWidget> SClassViewer::BuildMenuWidget()
```

AST · строки 1866–1908

```
1868 Объявляет — bool bIsBlueprint;
1869 Объявляет — bool bHasBlueprint;
1870 Объявляет — TArray< TSharedPtr< FClassViewerNode > > SelectedList;
1873 Если ( InitOptions.DisplayMode == EClassViewerDisplayMode::TreeView )
1875   Записывает в SelectedList значение ClassTree->GetSelectedItems()
1877 Иначе
1879   Записывает в SelectedList значение ClassList->GetSelectedItems()
1883 Если (SelectedList.Num() == 0)
1885   Возвращает SNullWidget::NullWidget
1889 Если ( bEnableClassDynamicLoading && !SelectedList[0]->Class.IsStale() && !SelectedList[0]->Class.IsValid() && SelectedList[0]->UnloadedBlueprintData.IsValid() )
1891   Вызывает ClassViewer::Helpers::LoadClass(SelectedList[0])
1894   Вызывает Refresh()
1898 Записывает в RightClickClass значение SelectedList[0]->Class.Get()
1899 Записывает в RightClickBlueprint значение SelectedList[0]->Blueprint.Get()
1900 Вызывает ClassViewer::Helpers::GetClassInfo(RightClickClass, bIsBlueprint, bHasBlueprint)
1902 Если (RightClickBlueprint)
1904   Записывает в bHasBlueprint значение true
1907 Возвращает ClassViewer::Helpers::CreateMenu(RightClickClass, bIsBlueprint, bHasBlueprint)
```

<a id="sym-1013598"></a>

## SClassViewer::OnGenerateRowForClassViewer

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1910 · function

```
TSharedRef<ITableRow> SClassViewer::OnGenerateRowForClassViewer(TSharedPtr<FClassViewerNode> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1910–1945

```
1913 Объявляет — float AlphaValue = Item->bPassesFilter? 1.0f : 0.5f;
1916 Объявляет — FText SearchBoxTextForHighlight = SearchBox->GetText();
1917 Объявляет — TSharedPtr<FString> ClassNameDisplay = Item->GetClassName(InitOptions.NameTypeToDisplay);
1918 Если (!SearchBoxTextForHighlight.IsEmpty() && (ClassNameDisplay->Find(*SearchBoxTextForHighlight.ToString()) == INDEX_NONE))
1920   Записывает в SearchBoxTextForHighlight значение FText::FromString(UObjectBase::RemoveClassPrefix(*SearchBoxTextForHighlight.ToString()))
1923 Объявляет — TSharedRef< SClassItem > ReturnRow = SNew(SClassItem, OwnerTable) .ClassName(ClassNameDisplay) .bIsPlaceable(Item->IsClassPlaceable()) .HighlightText(SearchBoxTextForHighlight) .Font(Item->IsClassPlaceable()? FCoreStyle::Get().GetFontStyle("NormalFontItalic") : FCoreStyle::Get().GetFontStyle("NormalFont")) .AssociatedNode(Item) .bIsInClassViewer( InitOptions.Mode == EClassViewerMode::ClassBrowsing ) .bDynamicClassLoading( bEnableClassDynamicLoading ) .OnDragDetected(this, &SClassViewer::OnDragDetected) .OnClassItemDoubleClicked(FOnClassItemDoubleClickDelegate::CreateSP(this, &SClassViewer::ToggleExpansionState_Helper));
1935 Если (!bPendingSetExpansionStates)
1937   Объявляет — bool* bIsExpanded = ExpansionStateMap.Find(*(Item->GetClassName()));
1938   Если (bIsExpanded && *bIsExpanded)
1940     Записывает в bPendingSetExpansionStates значение true
1944 Возвращает ReturnRow
```

<a id="sym-1013599"></a>

## SClassViewer::GetSelectedItems

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1947 · function

```
const TArray<TSharedPtr<FClassViewerNode>> SClassViewer::GetSelectedItems() const
```

AST · строки 1947–1955

```
1949 Если ( InitOptions.DisplayMode == EClassViewerDisplayMode::ListView )
1951   Возвращает ClassList->GetSelectedItems()
1954 Возвращает ClassTree->GetSelectedItems()
```

<a id="sym-1013600"></a>

## SClassViewer::GetNumItems

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1958 · function

```
const int SClassViewer::GetNumItems() const
```

AST · строки 1958–1961

```
1960 Возвращает NumClasses
```

<a id="sym-1013601"></a>

## SClassViewer::GetViewButtonContent

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 1963 · function

```
TSharedRef<SWidget> SClassViewer::GetViewButtonContent()
```

AST · строки 1963–2050

```
1967 Объявляет — FMenuBuilder MenuBuilder(/*bInShouldCloseWindowAfterMenuSelection=*/true, nullptr, nullptr, /*bCloseSelfOnly=*/ true);
1969 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("ExpandAll", "Expand All"), LOCTEXT("ExpandAll_Tooltip", "Expands the entire tree"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SClassViewer::SetAllExpansionStates, bool(true))), NAME_None, EUserInterfaceActionType::Button)
1970 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("CollapseAll", "Collapse All"), LOCTEXT("CollapseAll_Tooltip", "Collapses the entire tree"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SClassViewer::SetAllExpansionStates, bool(false))), NAME_None, EUserInterfaceActionType::Button)
1972 Вызывает MenuBuilder.BeginSection("Filters", LOCTEXT("ClassViewerFiltersHeading", "Class Filters"))
1974 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ShowInternalClassesOption", "Show Internal Classes"), LOCTEXT("ShowInternalClassesOptionToolTip", "Shows internal-use only classes in the view."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SClassViewer::ToggleShowInternalClasses), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SClassViewer::IsShowingInternalClasses) ), NAME_None, EUserInterfaceActionType::ToggleButton )
1987 Перебор — for (const TSharedRef<FClassViewerFilterOption>& FilterOption : CustomClassFilterOptions)
1989   Вызывает MenuBuilder.AddMenuEntry( FilterOption->LabelText, FilterOption->ToolTipText, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SClassViewer::ToggleCustomFilterOption, FilterOption), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SClassViewer::IsCustomFilterOptionEnabled, FilterOption) ), NAME_None, EUserInterfaceActionType::ToggleButton )
2003 Вызывает MenuBuilder.EndSection()
2005 Вызывает MenuBuilder.BeginSection("DeveloperViewType", LOCTEXT("DeveloperViewTypeHeading", "Developer Folder Filter"))
2007 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("NoneDeveloperViewOption", "None"), LOCTEXT("NoneDeveloperViewOptionToolTip", "Filter classes to show no classes in developer folders."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SClassViewer::SetCurrentDeveloperViewType, EClassViewerDeveloperType::CVDT_None), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SClassViewer::IsCurrentDeveloperViewType, EClassViewerDeveloperType::CVDT_None) ), NAME_None, EUserInterfaceActionType::RadioButton )
2020 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CurrentUserDeveloperViewOption", "Current Developer"), LOCTEXT("CurrentUserDeveloperViewOptionToolTip", "Filter classes to allow classes in the current user's development folder."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SClassViewer::SetCurrentDeveloperViewType, EClassViewerDeveloperType::CVDT_CurrentUser), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SClassViewer::IsCurrentDeveloperViewType, EClassViewerDeveloperType::CVDT_CurrentUser) ), NAME_None, EUserInterfaceActionType::RadioButton )
2033 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("AllUsersDeveloperViewOption", "All Developers"), LOCTEXT("AllUsersDeveloperViewOptionToolTip", "Filter classes to allow classes in all users' development folders."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SClassViewer::SetCurrentDeveloperViewType, EClassViewerDeveloperType::CVDT_All), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &SClassViewer::IsCurrentDeveloperViewType, EClassViewerDeveloperType::CVDT_All) ), NAME_None, EUserInterfaceActionType::RadioButton )
2047 Вызывает MenuBuilder.EndSection()
2049 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1013602"></a>

## SClassViewer::SetCurrentDeveloperViewType

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2052 · function

```
void SClassViewer::SetCurrentDeveloperViewType(EClassViewerDeveloperType NewType)
```

AST · строки 2052–2059

```
2054 Если (ensure((int)NewType < (int)EClassViewerDeveloperType::CVDT_Max) && NewType != GetDefault<UClassViewerSettings>()->DeveloperFolderType)
2056   Записывает в GetMutableDefault<UClassViewerSettings>()->DeveloperFolderType значение NewType
2057   Вызывает GetMutableDefault<UClassViewerSettings>()->PostEditChange()
```

<a id="sym-1013603"></a>

## SClassViewer::GetCurrentDeveloperViewType

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2061 · function

```
EClassViewerDeveloperType SClassViewer::GetCurrentDeveloperViewType() const
```

AST · строки 2061–2068

```
2063 Если (!InitOptions.bAllowViewOptions)
2065   Возвращает EClassViewerDeveloperType::CVDT_All
2067 Возвращает GetDefault<UClassViewerSettings>()->DeveloperFolderType
```

<a id="sym-1013604"></a>

## SClassViewer::IsCurrentDeveloperViewType

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2070 · function

```
bool SClassViewer::IsCurrentDeveloperViewType(EClassViewerDeveloperType ViewType) const
```

AST · строки 2070–2073

```
2072 Возвращает GetCurrentDeveloperViewType() == ViewType
```

<a id="sym-1013605"></a>

## SClassViewer::GetInternalOnlyClasses

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2075 · function

```
void SClassViewer::GetInternalOnlyClasses(TArray<FSoftClassPath> & Classes)
```

AST · строки 2075–2082

```
2077 Если (!InitOptions.bAllowViewOptions)
2079   Завершает вызов без значения
2081 Записывает в Classes значение GetDefault<UClassViewerProjectSettings>()->InternalOnlyClasses
```

<a id="sym-1013606"></a>

## SClassViewer::GetInternalOnlyPaths

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2084 · function

```
void SClassViewer::GetInternalOnlyPaths(TArray<FDirectoryPath> & Paths)
```

AST · строки 2084–2091

```
2086 Если (!InitOptions.bAllowViewOptions)
2088   Завершает вызов без значения
2090 Записывает в Paths значение GetDefault<UClassViewerProjectSettings>()->InternalOnlyPaths
```

<a id="sym-1013607"></a>

## SClassViewer::GetClassCountText

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2093 · function

```
FText SClassViewer::GetClassCountText() const
```

AST · строки 2093–2125

```
2096 Объявляет — const int32 NumAssets = GetNumItems();
2097 Объявляет — const int32 NumSelectedAssets = GetSelectedItems().Num();
2099 Объявляет — FText AssetCount = LOCTEXT("AssetCountLabelSingular", "1 item");
2101 Если (NumSelectedAssets == 0)
2103   Если (NumAssets == 1)
2105     Записывает в AssetCount значение LOCTEXT("AssetCountLabelSingular", "1 item")
2107   Иначе
2109     Записывает в AssetCount значение FText::Format(LOCTEXT("AssetCountLabelPlural", "{0} items"), FText::AsNumber(NumAssets))
2112 Иначе
2114   Если (NumAssets == 1)
2116     Записывает в AssetCount значение FText::Format(LOCTEXT("AssetCountLabelSingularPlusSelection", "1 item ({0} selected)"), FText::AsNumber(NumSelectedAssets))
2118   Иначе
2120     Записывает в AssetCount значение FText::Format(LOCTEXT("AssetCountLabelPluralPlusSelection", "{0} items ({1} selected)"), FText::AsNumber(NumAssets), FText::AsNumber(NumSelectedAssets))
2124 Возвращает AssetCount
```

<a id="sym-1013608"></a>

## SClassViewer::ExpandRootNodes

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2128 · function

```
void SClassViewer::ExpandRootNodes()
```

AST · строки 2128–2135

```
2130 Цикл — for (int32 NodeIdx = 0; NodeIdx < RootTreeItems.Num(); ++NodeIdx)
2132   Вызывает ExpansionStateMap.Add(*(RootTreeItems[NodeIdx]->GetClassName()), true)
2133   Вызывает ClassTree->SetItemExpansion(RootTreeItems[NodeIdx], true)
```

<a id="sym-1013609"></a>

## SClassViewer::OnDragDetected

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2137 · function

```
FReply SClassViewer::OnDragDetected(const FGeometry & Geometry,const FPointerEvent & PointerEvent)
```

AST · строки 2137–2174

```
2139 Если (InitOptions.Mode == EClassViewerMode::ClassBrowsing)
2141   Объявляет — const TArray< TSharedPtr< FClassViewerNode > > SelectedItems = GetSelectedItems();
2143   Если ( SelectedItems.Num() > 0 && SelectedItems[0].IsValid() )
2145     Объявляет — TSharedRef< FClassViewerNode > Item = SelectedItems[0].ToSharedRef();
2148     Если ( UClass* Class = Item->Class.Get() )
2151       Если ( Item->Blueprint.IsValid() )
2153         Объявляет — const FAssetData AssetData(Item->Blueprint.Get());
2154         Возвращает FReply::Handled().BeginDragDrop(FContentBrowserDataDragDropOp::Legacy_New(MakeArrayView(&AssetData, 1)))
2156       Иначе
2159         Возвращает FReply::Handled().BeginDragDrop(FClassDragDropOp::New(MakeWeakObjectPtr(Class)))
2162     Иначе
2162       Если (!Item->BlueprintAssetPath.IsNull())
2164         Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(AssetRegistryConstants::ModuleName).Get();
2167         Объявляет — const FAssetData AssetData = AssetRegistry.GetAssetByObjectPath(Item->BlueprintAssetPath);
2168         Возвращает FReply::Handled().BeginDragDrop(FContentBrowserDataDragDropOp::Legacy_New(MakeArrayView(&AssetData, 1)))
2173 Возвращает FReply::Unhandled()
```

<a id="sym-1013610"></a>

## SClassViewer::OnOpenBlueprintTool

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2176 · function

```
void SClassViewer::OnOpenBlueprintTool()
```

Передаёт управление ClassViewer::Helpers::OpenBlueprintTool с аргументами RightClickBlueprint. Сам вызов записан как отдельная инструкция.

AST · строки 2176–2179

```
2178 Вызывает ClassViewer::Helpers::OpenBlueprintTool(RightClickBlueprint)
```

<a id="sym-1013611"></a>

## SClassViewer::FindInContentBrowser

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2181 · function

```
void SClassViewer::FindInContentBrowser()
```

Передаёт управление ClassViewer::Helpers::FindInContentBrowser с аргументами RightClickBlueprint, RightClickClass. Сам вызов записан как отдельная инструкция.

AST · строки 2181–2184

```
2183 Вызывает ClassViewer::Helpers::FindInContentBrowser(RightClickBlueprint, RightClickClass)
```

<a id="sym-1013612"></a>

## SClassViewer::OnFilterTextChanged

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2186 · function

```
void SClassViewer::OnFilterTextChanged(const FText & InFilterText)
```

AST · строки 2186–2194

```
2189 Вызывает ClassFilter->TextFilter->SetFilterText(InFilterText)
2190 Вызывает SearchBox->SetError(ClassFilter->TextFilter->GetFilterErrorText())
2193 Вызывает Refresh()
```

<a id="sym-1013613"></a>

## SClassViewer::OnFilterTextCommitted

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2196 · function

```
void SClassViewer::OnFilterTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 2196–2227

```
2198 Если (CommitInfo == ETextCommit::OnEnter)
2200   Если (InitOptions.Mode == EClassViewerMode::ClassPicker)
2202     Объявляет — TArray< TSharedPtr< FClassViewerNode > > SelectedList = ClassList->GetSelectedItems();
2203     Объявляет — TSharedPtr< FClassViewerNode > FirstSelected;
2205     Объявляет — UClass* Class = nullptr;
2207     Если (SelectedList.Num() > 0)
2209       Записывает в FirstSelected значение SelectedList[0]
2210       Записывает в Class значение FirstSelected->Class.Get()
2213       Если ( bEnableClassDynamicLoading && Class == nullptr && FirstSelected->UnloadedBlueprintData.IsValid())
2215         Вызывает ClassViewer::Helpers::LoadClass(FirstSelected)
2216         Записывает в Class значение FirstSelected->Class.Get()
2220       Если (Class && FirstSelected->bPassesFilter == true)
2222         Вызывает OnClassPicked.ExecuteIfBound(Class)
```

<a id="sym-1013614"></a>

## SClassViewer::Menu_CanExecute

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2229 · function

```
bool SClassViewer::Menu_CanExecute() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2229–2232

```
2231 Возвращает true
```

<a id="sym-1013615"></a>

## SClassViewer::MenuActorsOnly_Execute

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2234 · function

```
void SClassViewer::MenuActorsOnly_Execute()
```

AST · строки 2234–2245

```
2236 Записывает в InitOptions.bIsActorsOnly значение !InitOptions.bIsActorsOnly
2239 Если (!InitOptions.bIsActorsOnly)
2241   Записывает в InitOptions.bIsPlaceableOnly значение false
2244 Вызывает Refresh()
```

<a id="sym-1013616"></a>

## SClassViewer::MenuActorsOnly_IsChecked

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2247 · function

```
bool SClassViewer::MenuActorsOnly_IsChecked() const
```

AST · строки 2247–2250

```
2249 Возвращает InitOptions.bIsActorsOnly
```

<a id="sym-1013617"></a>

## SClassViewer::MenuPlaceableOnly_Execute

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2252 · function

```
void SClassViewer::MenuPlaceableOnly_Execute()
```

AST · строки 2252–2263

```
2254 Записывает в InitOptions.bIsPlaceableOnly значение !InitOptions.bIsPlaceableOnly
2257 Если (InitOptions.bIsPlaceableOnly)
2259   Записывает в InitOptions.bIsActorsOnly значение true
2262 Вызывает Refresh()
```

<a id="sym-1013618"></a>

## SClassViewer::MenuPlaceableOnly_IsChecked

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2265 · function

```
bool SClassViewer::MenuPlaceableOnly_IsChecked() const
```

AST · строки 2265–2268

```
2267 Возвращает InitOptions.bIsPlaceableOnly
```

<a id="sym-1013619"></a>

## SClassViewer::MenuBlueprintBasesOnly_Execute

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2270 · function

```
void SClassViewer::MenuBlueprintBasesOnly_Execute()
```

AST · строки 2270–2275

```
2272 Записывает в InitOptions.bIsBlueprintBaseOnly значение !InitOptions.bIsBlueprintBaseOnly
2274 Вызывает Refresh()
```

<a id="sym-1013620"></a>

## SClassViewer::MenuBlueprintBasesOnly_IsChecked

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2277 · function

```
bool SClassViewer::MenuBlueprintBasesOnly_IsChecked() const
```

AST · строки 2277–2280

```
2279 Возвращает InitOptions.bIsBlueprintBaseOnly
```

<a id="sym-1013621"></a>

## SClassViewer::FillFilterEntries

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2282 · function

```
TSharedRef<SWidget> SClassViewer::FillFilterEntries()
```

AST · строки 2282–2299

```
2284 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
2285 Вызывает MenuBuilder.BeginSection("ClassViewerFilterEntries")
2287 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ActorsOnly", "Actors Only"), LOCTEXT( "ActorsOnly_Tooltip", "Filter the Class Viewer to show only actors" ), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &SClassViewer::MenuActorsOnly_Execute), FCanExecuteAction::CreateRaw(this, &SClassViewer::Menu_CanExecute), FIsActionChecked::CreateRaw(this, &SClassViewer::MenuActorsOnly_IsChecked)), NAME_None, EUserInterfaceActionType::Check )
2288 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("PlaceableOnly", "Placeable Only"), LOCTEXT( "PlaceableOnly_Tooltip", "Filter the Class Viewer to show only placeable actors." ), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &SClassViewer::MenuPlaceableOnly_Execute), FCanExecuteAction::CreateRaw(this, &SClassViewer::Menu_CanExecute), FIsActionChecked::CreateRaw(this, &SClassViewer::MenuPlaceableOnly_IsChecked)), NAME_None, EUserInterfaceActionType::Check )
2290 Вызывает MenuBuilder.EndSection()
2292 Вызывает MenuBuilder.BeginSection("ClassViewerFilterEntries2")
2294 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BlueprintsOnly", "Blueprint Class Bases Only"), LOCTEXT( "BlueprinsOnly_Tooltip", "Filter the Class Viewer to show only base blueprint classes." ), FSlateIcon(), FUIAction(FExecuteAction::CreateRaw(this, &SClassViewer::MenuBlueprintBasesOnly_Execute), FCanExecuteAction::CreateRaw(this, &SClassViewer::Menu_CanExecute), FIsActionChecked::CreateRaw(this, &SClassViewer::MenuBlueprintBasesOnly_IsChecked)), NAME_None, EUserInterfaceActionType::Check )
2296 Вызывает MenuBuilder.EndSection()
2298 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1013622"></a>

## SClassViewer::SetAllExpansionStates

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2301 · function

```
void SClassViewer::SetAllExpansionStates(bool bInExpansionState)
```

AST · строки 2301–2308

```
2304 Цикл — for(int32 ChildIndex = 0; ChildIndex < RootTreeItems.Num(); ChildIndex++)
2306   Вызывает SetAllExpansionStates_Helper( RootTreeItems[ChildIndex], bInExpansionState )
```

<a id="sym-1013623"></a>

## SClassViewer::SetAllExpansionStates_Helper

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2310 · function

```
void SClassViewer::SetAllExpansionStates_Helper(TSharedPtr<FClassViewerNode> InNode,bool bInExpansionState)
```

AST · строки 2310–2319

```
2312 Вызывает ClassTree->SetItemExpansion(InNode, bInExpansionState)
2315 Цикл — for(int32 ChildIndex = 0; ChildIndex < InNode->GetChildrenList().Num(); ChildIndex++)
2317   Вызывает SetAllExpansionStates_Helper( InNode->GetChildrenList()[ChildIndex], bInExpansionState )
```

<a id="sym-1013624"></a>

## SClassViewer::ToggleExpansionState_Helper

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2321 · function

```
void SClassViewer::ToggleExpansionState_Helper(TSharedPtr<FClassViewerNode> InNode)
```

AST · строки 2321–2325

```
2323 Объявляет — bool bExpanded = ClassTree->IsItemExpanded( InNode );
2324 Вызывает ClassTree->SetItemExpansion(InNode, !bExpanded)
```

<a id="sym-1013625"></a>

## SClassViewer::ExpandFilteredInNodes

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2327 · function

```
bool SClassViewer::ExpandFilteredInNodes(TSharedPtr<FClassViewerNode> InNode)
```

AST · строки 2327–2342

```
2329 Объявляет — bool bShouldExpand(InNode->bPassesFilter);
2331 Цикл — for(int32 ChildIdx = 0; ChildIdx < InNode->GetChildrenList().Num(); ChildIdx++)
2333   Обновляет bShouldExpand операцией |= с ExpandFilteredInNodes(InNode->GetChildrenList()[ChildIdx])
2336 Если (bShouldExpand)
2338   Вызывает ClassTree->SetItemExpansion(InNode, true)
2341 Возвращает bShouldExpand
```

<a id="sym-1013626"></a>

## SClassViewer::MapExpansionStatesInTree

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2344 · function

```
void SClassViewer::MapExpansionStatesInTree(TSharedPtr<FClassViewerNode> InItem)
```

AST · строки 2344–2353

```
2346 Вызывает ExpansionStateMap.Add( *(InItem->GetClassName()), ClassTree->IsItemExpanded( InItem ) )
2349 Цикл — for( int32 ChildIdx(0); ChildIdx < InItem->GetChildrenList().Num(); ++ChildIdx )
2351   Вызывает MapExpansionStatesInTree( InItem->GetChildrenList()[ChildIdx] )
```

<a id="sym-1013627"></a>

## SClassViewer::SetExpansionStatesInTree

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2355 · function

```
void SClassViewer::SetExpansionStatesInTree(TSharedPtr<FClassViewerNode> InItem)
```

AST · строки 2355–2376

```
2357 Объявляет — bool* bIsExpanded = ExpansionStateMap.Find( *(InItem->GetClassName()) );
2358 Если ( bIsExpanded )
2360   Вызывает ClassTree->SetItemExpansion( InItem, *bIsExpanded )
2363   Если ( *bIsExpanded )
2365     Цикл — for( int32 ChildIdx(0); ChildIdx < InItem->GetChildrenList().Num(); ++ChildIdx )
2367       Вызывает SetExpansionStatesInTree( InItem->GetChildrenList()[ChildIdx] )
2371 Иначе
2374   Вызывает ClassTree->SetItemExpansion( InItem, false )
```

<a id="sym-1013628"></a>

## SClassViewer::CountTreeItems

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2378 · function

```
int32 SClassViewer::CountTreeItems(FClassViewerNode * Node)
```

AST · строки 2378–2391

```
2380 Если (Node == nullptr)
2382   Возвращает 0
2384 Объявляет — int32 Count = 1;
2385 Объявляет — TArray<TSharedPtr<FClassViewerNode>>& ChildArray = Node->GetChildrenList();
2386 Цикл — for (int32 i = 0; i < ChildArray.Num(); i++)
2388   Обновляет Count операцией += с CountTreeItems(ChildArray[i].Get())
2390 Возвращает Count
```

<a id="sym-1013629"></a>

## SClassViewer::Populate

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2393 · function

```
void SClassViewer::Populate()
```

AST · строки 2393–2626

```
2395 Объявляет — TArray<FTopLevelAssetPath> PreviousSelection;
2397 Объявляет — TArray<TSharedPtr<FClassViewerNode>> SelectedItems = GetSelectedItems();
2398 Если (SelectedItems.Num() > 0)
2400   Перебор — for (TSharedPtr<FClassViewerNode>& Node : SelectedItems)
2402     Если (Node.IsValid())
2404       Вызывает PreviousSelection.Add(Node->ClassPath)
2410 Записывает в bPendingSetExpansionStates значение false
2413 Если (InitOptions.DisplayMode == EClassViewerDisplayMode::TreeView)
2415   Если ( bSaveExpansionStates )
2417     Цикл — for( int32 ChildIdx(0); ChildIdx < RootTreeItems.Num(); ++ChildIdx )
2420       Объявляет — bool* bIsExpanded = ExpansionStateMap.Find( *(RootTreeItems[ChildIdx]->GetClassName()) );
2421       Если ((bIsExpanded && !*bIsExpanded) || !bIsExpanded)
2423         Вызывает ClassTree->SetItemExpansion( RootTreeItems[ChildIdx], false )
2427       Вызывает MapExpansionStatesInTree( RootTreeItems[ChildIdx] )
2432   Записывает в bSaveExpansionStates значение true
2436 Вызывает RootTreeItems.Empty()
2438 Объявляет — TArray<FSoftClassPath> InternalClassNames;
2440 Если (!IsShowingInternalClasses())
2442   Вызывает GetInternalOnlyPaths(ClassFilter->InternalPaths)
2443   Вызывает GetInternalOnlyClasses(InternalClassNames)
2446   Цикл — for (int i = 0; i < InternalClassNames.Num(); i++)
2448     Объявляет — FTopLevelAssetPath PackageClassName(InternalClassNames[i].ToString());
2449     Объявляет — const TSharedPtr<FClassViewerNode> ClassNode = ClassViewer::Helpers::ClassHierarchy->FindNodeByGeneratedClassPath(ClassViewer::Helpers::ClassHierarchy->GetObjectRootNode(), PackageClassName);
2451     Если (ClassNode.IsValid())
2453       Вызывает ClassFilter->InternalClasses.Add(ClassNode->Class.Get())
2461 Если (InitOptions.DisplayMode == EClassViewerDisplayMode::TreeView)
2464   Объявляет — TSharedPtr<FClassViewerNode> RootNode;
2467   Вызывает ClassViewer::Helpers::GetClassTree(RootNode, ClassFilter, InitOptions)
2470   Объявляет — const bool bRestoreExpansionState = ClassFilter->TextFilter->GetFilterType() == ETextFilterExpressionType::Empty;
2472   Если (InitOptions.bShowObjectRootClass)
2474     Вызывает RootTreeItems.Add(RootNode)
2476     Если ( bRestoreExpansionState )
2478       Вызывает SetExpansionStatesInTree( RootNode )
2482     Если (ClassFilter->TextFilter->GetFilterType() != ETextFilterExpressionType::Empty)
2484       Вызывает ExpandFilteredInNodes(RootNode)
2487   Иначе
2490     Цикл — for(int32 ChildIndex = 0; ChildIndex < RootNode->GetChildrenList().Num(); ChildIndex++)
2492       Вызывает RootTreeItems.Add(RootNode->GetChildrenList()[ChildIndex])
2493       Если ( bRestoreExpansionState )
2495         Вызывает SetExpansionStatesInTree( RootTreeItems[ChildIndex] )
2499       Если (ClassFilter->TextFilter->GetFilterType() != ETextFilterExpressionType::Empty)
2501         Вызывает ExpandFilteredInNodes(RootNode->GetChildrenList()[ChildIndex])
2507   Если (InitOptions.bShowNoneOption && InitOptions.Mode == EClassViewerMode::ClassPicker)
2511     Вызывает RootTreeItems.Insert(CreateNoneOption(), 0)
2514   Записывает в NumClasses значение 0
2515   Цикл — for (int32 i = 0; i < RootTreeItems.Num(); i++)
2517     Обновляет NumClasses операцией += с CountTreeItems(RootTreeItems[i].Get())
2521   Вызывает ClassTree->RequestTreeRefresh()
2523   Объявляет — TSharedPtr<FClassViewerNode> ClassNode;
2524   Объявляет — TSharedPtr<FClassViewerNode> ExpandNode;
2525   Если (PreviousSelection.Num() > 0)
2527     Записывает в ClassNode значение ClassViewer::Helpers::ClassHierarchy->FindNodeByGeneratedClassPath(RootNode, PreviousSelection[0])
2528     Записывает в ExpandNode значение ClassNode ? ClassNode->GetParentNode() : nullptr
2530   Иначе
2530     Если (InitOptions.InitiallySelectedClass)
2532       Объявляет — UClass* CurrentClass = InitOptions.InitiallySelectedClass;
2533       Записывает в InitOptions.InitiallySelectedClass значение nullptr
2535       Объявляет — TArray<UClass*> ClassHierarchy;
2536       Цикл с условием — while (CurrentClass)
2538         Вызывает ClassHierarchy.Add(CurrentClass)
2539         Записывает в CurrentClass значение CurrentClass->GetSuperClass()
2542       Записывает в ClassNode значение RootNode
2543       Цикл — for (int32 Index = ClassHierarchy.Num() - 2; Index >= 0; --Index)
2545         Перебор — for (const TSharedPtr<FClassViewerNode>& ChildClassNode : ClassNode->GetChildrenList())
2547           Объявляет — UClass* ChildClass = ChildClassNode->Class.Get();
2548           Если (ChildClass == ClassHierarchy[Index])
2550             Записывает в ClassNode значение ChildClassNode
2551             Выходит из ближайшего цикла или switch — break;
2555       Записывает в ExpandNode значение ClassNode
2558   Цикл — for (; ExpandNode; ExpandNode = ExpandNode->GetParentNode())
2560     Вызывает ClassTree->SetItemExpansion(ExpandNode, true)
2563   Если (ClassNode)
2565     Вызывает ClassTree->SetSelection(ClassNode)
2566     Вызывает ClassTree->RequestScrollIntoView(ClassNode)
2569 Иначе
2572   Вызывает ClassViewer::Helpers::GetClassList(RootTreeItems, ClassFilter, InitOptions)
2574   Если (InitOptions.ClassViewerSortPredicate)
2576     Вызывает RootTreeItems.Sort([this](const TSharedPtr<FClassViewerNode>& A, const TSharedPtr<FClassViewerNode>& B) { FClassViewerSortElementInfo InfoA (A->Class, A->GetClassName(false), A->GetClassName(true)); FClassViewerSortElementInfo InfoB (B->Class, B->GetClassName(false), B->GetClassName(true)); return InitOptions.ClassViewerSortPredicate(InfoA, InfoB); })
2583   Иначе
2586     Вызывает RootTreeItems.Sort(FClassViewerNodeNameLess(InitOptions.NameTypeToDisplay))
2590   Если (InitOptions.bShowNoneOption && InitOptions.Mode == EClassViewerMode::ClassPicker)
2594     Вызывает RootTreeItems.Insert(CreateNoneOption(), 0)
2597   Записывает в NumClasses значение 0
2598   Цикл — for (int32 i = 0; i < RootTreeItems.Num(); i++)
2600     Обновляет NumClasses операцией += с CountTreeItems(RootTreeItems[i].Get())
2604   Вызывает ClassList->RequestListRefresh()
2606   Объявляет — FString ClassPathNameToSelect;
2607   Если (PreviousSelection.Num() > 0)
2609     Записывает в ClassPathNameToSelect значение PreviousSelection[0].ToString()
2611   Иначе
2611     Если (InitOptions.InitiallySelectedClass)
2613       Записывает в ClassPathNameToSelect значение InitOptions.InitiallySelectedClass->GetPathName()
2616   Если (ClassPathNameToSelect.Len() > 0)
2618     Если (TSharedPtr<FClassViewerNode>* ClassNode = RootTreeItems.FindByPredicate([ClassPathNameToSelect](const TSharedPtr< FClassViewerNode > InClassNode) { return InClassNode->Class.IsValid() && (InClassNode->Class->GetPathName() == ClassPathNameToSelect); }))
2620       Вызывает ClassList->SetSelection(*ClassNode)
2621       Вызывает ClassList->RequestScrollIntoView(*ClassNode)
2623     Записывает в InitOptions.InitiallySelectedClass значение nullptr
```

<a id="sym-1013630"></a>

## SClassViewer::Populate::__anonb1ac57c80202

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2577 · function

```
SClassViewer::Populate::__anonb1ac57c80202(const TSharedPtr<FClassViewerNode>& A, const TSharedPtr<FClassViewerNode>& B)
```

Лямбда AST · строки 2577–2581

```
2576 Захват лямбды — [this]
2578 Объявляет — FClassViewerSortElementInfo InfoA (A->Class, A->GetClassName(false), A->GetClassName(true));
2579 Объявляет — FClassViewerSortElementInfo InfoB (B->Class, B->GetClassName(false), B->GetClassName(true));
2580 Возвращает InitOptions.ClassViewerSortPredicate(InfoA, InfoB)
```

<a id="sym-1013631"></a>

## SClassViewer::Populate::__anonb1ac57c80302

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2618 · function

```
SClassViewer::Populate::__anonb1ac57c80302(const TSharedPtr< FClassViewerNode > InClassNode)
```

Лямбда AST · строки 2618–2618

```
2618 Захват лямбды — [ClassPathNameToSelect]
2618 Возвращает InClassNode->Class.IsValid() && (InClassNode->Class->GetPathName() == ClassPathNameToSelect)
```

<a id="sym-1013632"></a>

## SClassViewer::OnKeyDown

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2628 · function

```
FReply SClassViewer::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Возвращает результат ClassTree->OnKeyDown с аргументами MyGeometry,InKeyEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2628–2632

```
2631 Возвращает ClassTree->OnKeyDown(MyGeometry,InKeyEvent)
```

<a id="sym-1013633"></a>

## SClassViewer::OnFocusReceived

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2635 · function

```
FReply SClassViewer::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 2635–2643

```
2637 Если (InFocusEvent.GetCause() == EFocusCause::Navigation)
2639   Вызывает FSlateApplication::Get().SetKeyboardFocus(SearchBox.ToSharedRef(), EFocusCause::SetDirectly)
2642 Возвращает FReply::Unhandled()
```

<a id="sym-1013634"></a>

## SClassViewer::SupportsKeyboardFocus

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2645 · function

```
bool SClassViewer::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2645–2648

```
2647 Возвращает true
```

<a id="sym-1013635"></a>

## SClassViewer::RequestPopulateClassHierarchy

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2650 · function

```
void SClassViewer::RequestPopulateClassHierarchy()
```

Передаёт управление ClassViewer::Helpers::RequestPopulateClassHierarchy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2650–2653

```
2652 Вызывает ClassViewer::Helpers::RequestPopulateClassHierarchy()
```

<a id="sym-1013636"></a>

## SClassViewer::DestroyClassHierarchy

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2655 · function

```
void SClassViewer::DestroyClassHierarchy()
```

Передаёт управление ClassViewer::Helpers::DestroyClassHierachy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2655–2658

```
2657 Вызывает ClassViewer::Helpers::DestroyClassHierachy()
```

<a id="sym-1013637"></a>

## SClassViewer::CreateNoneOption

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2660 · function

```
TSharedPtr<FClassViewerNode> SClassViewer::CreateNoneOption()
```

AST · строки 2660–2669

```
2662 Объявляет — TSharedPtr<FClassViewerNode> NoneItem = MakeShared<FClassViewerNode>("None", "None");
2665 Записывает в NoneItem->bPassesFilter значение true
2666 Записывает в NoneItem->bPassesFilterRegardlessTextFilter значение true
2668 Возвращает NoneItem
```

<a id="sym-1013638"></a>

## SClassViewer::Refresh

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2671 · function

```
void SClassViewer::Refresh()
```

Выполняет присваивание bNeedsRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2671–2674

```
2673 Записывает в bNeedsRefresh значение true
```

<a id="sym-1013639"></a>

## SClassViewer::Tick

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2676 · function

```
void SClassViewer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 2676–2719

```
2679 Вызывает ClassViewer::Helpers::PopulateClassHierarchy()
2682 Если (bPendingFocusNextFrame && SearchBox.IsValid())
2684   Объявляет — FWidgetPath WidgetToFocusPath;
2685   Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked( SearchBox.ToSharedRef(), WidgetToFocusPath )
2686   Вызывает FSlateApplication::Get().SetKeyboardFocus( WidgetToFocusPath, EFocusCause::SetDirectly )
2687   Записывает в bPendingFocusNextFrame значение false
2690 Если (bNeedsRefresh)
2692   Записывает в bNeedsRefresh значение false
2693   Вызывает Populate()
2695   Если (InitOptions.bExpandRootNodes)
2697     Вызывает ExpandRootNodes()
2700   Если (InitOptions.bExpandAllNodes)
2702     Вызывает SetAllExpansionStates(true)
2706   Объявляет — const TArray<TSharedPtr<FClassViewerNode>> SelectedItems = GetSelectedItems();
2707   Если (SelectedItems.Num() > 0)
2709     Вызывает ClassTree->RequestScrollIntoView(SelectedItems[0])
2713 Если (bPendingSetExpansionStates)
2715   Вызывает check(RootTreeItems.Num() > 0)
2716   Вызывает SetExpansionStatesInTree(RootTreeItems[0])
2717   Записывает в bPendingSetExpansionStates значение false
```

<a id="sym-1013640"></a>

## SClassViewer::IsClassAllowed

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2721 · function

```
bool SClassViewer::IsClassAllowed(const UClass * InClass) const
```

Возвращает результат ClassFilter->IsClassAllowed с аргументами InitOptions, InClass, ClassFilter->FilterFunctions. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2721–2724

```
2723 Возвращает ClassFilter->IsClassAllowed(InitOptions, InClass, ClassFilter->FilterFunctions)
```

<a id="sym-1013641"></a>

## SClassViewer::HandleSettingChanged

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2726 · function

```
void SClassViewer::HandleSettingChanged(FName PropertyName)
```

AST · строки 2726–2734

```
2728 Если ((PropertyName == "DisplayInternalClasses") || (PropertyName == "DeveloperFolderType") || (PropertyName == NAME_None))
2732   Вызывает Refresh()
```

<a id="sym-1013642"></a>

## SClassViewer::ToggleShowInternalClasses

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2736 · function

```
void SClassViewer::ToggleShowInternalClasses()
```

AST · строки 2736–2741

```
2738 Вызывает check(IsToggleShowInternalClassesAllowed())
2739 Записывает в GetMutableDefault<UClassViewerSettings>()->DisplayInternalClasses значение !GetDefault<UClassViewerSettings>()->DisplayInternalClasses
2740 Вызывает GetMutableDefault<UClassViewerSettings>()->PostEditChange()
```

<a id="sym-1013643"></a>

## SClassViewer::IsToggleShowInternalClassesAllowed

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2743 · function

```
bool SClassViewer::IsToggleShowInternalClassesAllowed() const
```

AST · строки 2743–2746

```
2745 Возвращает InitOptions.bAllowViewOptions
```

<a id="sym-1013644"></a>

## SClassViewer::IsShowingInternalClasses

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2748 · function

```
bool SClassViewer::IsShowingInternalClasses() const
```

AST · строки 2748–2755

```
2750 Если (!InitOptions.bAllowViewOptions)
2752   Возвращает true
2754 Возвращает IsToggleShowInternalClassesAllowed() ? GetDefault<UClassViewerSettings>()->DisplayInternalClasses : false
```

<a id="sym-1013645"></a>

## SClassViewer::ToggleCustomFilterOption

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2757 · function

```
void SClassViewer::ToggleCustomFilterOption(TSharedRef<FClassViewerFilterOption> FilterOption)
```

AST · строки 2757–2767

```
2759 Записывает в FilterOption->bEnabled значение !FilterOption->bEnabled
2761 Если (FilterOption->OnOptionChanged.IsBound())
2763   Вызывает FilterOption->OnOptionChanged.Execute(FilterOption->bEnabled)
2766 Вызывает Refresh()
```

<a id="sym-1013646"></a>

## SClassViewer::IsCustomFilterOptionEnabled

Source/Editor/ClassViewer/Private/SClassViewer.cpp, строка 2769 · function

```
bool SClassViewer::IsCustomFilterOptionEnabled(TSharedRef<FClassViewerFilterOption> FilterOption) const
```

AST · строки 2769–2772

```
2771 Возвращает FilterOption->bEnabled
```

<a id="sym-1013647"></a>

## FUnloadedBlueprintData::FUnloadedBlueprintData

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.cpp, строка 13 · function

```
FUnloadedBlueprintData::FUnloadedBlueprintData(TWeakPtr<FClassViewerNode> InClassViewerNode)
```

AST · строки 13–16

```
14 Инициализирует — : ClassViewerNode(InClassViewerNode)
15 Пустое тело функции.
```

<a id="sym-1013648"></a>

## FUnloadedBlueprintData::HasAnyClassFlags

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.cpp, строка 18 · function

```
bool FUnloadedBlueprintData::HasAnyClassFlags(uint32 InFlagsToCheck) const
```

AST · строки 18–21

```
20 Возвращает (ClassFlags & InFlagsToCheck) != 0
```

<a id="sym-1013649"></a>

## FUnloadedBlueprintData::HasAllClassFlags

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.cpp, строка 23 · function

```
bool FUnloadedBlueprintData::HasAllClassFlags(uint32 InFlagsToCheck) const
```

AST · строки 23–26

```
25 Возвращает ((ClassFlags & InFlagsToCheck) == InFlagsToCheck)
```

<a id="sym-1013650"></a>

## FUnloadedBlueprintData::SetClassFlags

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.cpp, строка 28 · function

```
void FUnloadedBlueprintData::SetClassFlags(uint32 InFlags)
```

Выполняет присваивание ClassFlags из InFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 28–31

```
30 Записывает в ClassFlags значение InFlags
```

<a id="sym-1013651"></a>

## FUnloadedBlueprintData::IsChildOf

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.cpp, строка 33 · function

```
bool FUnloadedBlueprintData::IsChildOf(const UClass * InClass) const
```

AST · строки 33–48

```
35 Объявляет — TSharedPtr<FClassViewerNode> CurrentNode = ClassViewerNode.Pin()->GetParentNode();
38 Цикл с условием — while (CurrentNode.IsValid())
40   Если (CurrentNode->Class.Get() == InClass)
42     Возвращает true
44   Записывает в CurrentNode значение CurrentNode->GetParentNode()
47 Возвращает false
```

<a id="sym-1013652"></a>

## FUnloadedBlueprintData::ImplementsInterface

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.cpp, строка 50 · function

```
bool FUnloadedBlueprintData::ImplementsInterface(const UClass * InInterface) const
```

AST · строки 50–78

```
52 Объявляет — FString InterfacePath = InInterface->GetPathName();
54 Перебор — for (const FString& DirectlyImplementedInterface : ImplementedInterfaces)
56   Если (DirectlyImplementedInterface == InterfacePath)
58     Возвращает true
63 Объявляет — TSharedPtr<FClassViewerNode> CurrentNode = ClassViewerNode.Pin()->GetParentNode();
64 Цикл с условием — while (CurrentNode.IsValid())
66   Если (CurrentNode->Class.IsValid() && CurrentNode->Class->ImplementsInterface(InInterface))
68     Возвращает true
70   Иначе
70     Если (CurrentNode->UnloadedBlueprintData.IsValid() && CurrentNode->UnloadedBlueprintData->ImplementsInterface(InInterface))
72       Возвращает true
74   Записывает в CurrentNode значение CurrentNode->GetParentNode()
77 Возвращает false
```

<a id="sym-1013653"></a>

## FUnloadedBlueprintData::IsA

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.cpp, строка 80 · function

```
bool FUnloadedBlueprintData::IsA(const UClass * InClass) const
```

AST · строки 80–84

```
83 Возвращает ((UObject*)UBlueprintGeneratedClass::StaticClass())->IsA(InClass)
```

<a id="sym-1013654"></a>

## FUnloadedBlueprintData::GetClassWithin

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.cpp, строка 86 · function

```
const UClass * FUnloadedBlueprintData::GetClassWithin() const
```

AST · строки 86–104

```
88 Объявляет — TSharedPtr<FClassViewerNode> CurrentNode = ClassViewerNode.Pin()->GetParentNode();
90 Цикл с условием — while (CurrentNode.IsValid())
95   Если (CurrentNode->Class.IsValid())
97     Возвращает CurrentNode->Class->ClassWithin
100   Записывает в CurrentNode значение CurrentNode->GetParentNode()
103 Возвращает nullptr
```

<a id="sym-1013655"></a>

## FUnloadedBlueprintData::GetNativeParent

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.cpp, строка 106 · function

```
const UClass * FUnloadedBlueprintData::GetNativeParent() const
```

AST · строки 106–124

```
108 Объявляет — TSharedPtr<FClassViewerNode> CurrentNode = ClassViewerNode.Pin()->GetParentNode();
110 Цикл с условием — while (CurrentNode.IsValid())
115   Если (CurrentNode->Class.IsValid() && CurrentNode->Class->HasAnyClassFlags(CLASS_Native))
117     Возвращает CurrentNode->Class.Get()
120   Записывает в CurrentNode значение CurrentNode->GetParentNode()
123 Возвращает nullptr
```

<a id="sym-1013656"></a>

## FUnloadedBlueprintData::GetClassName

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.cpp, строка 126 · function

```
TSharedPtr<FString> FUnloadedBlueprintData::GetClassName() const
```

AST · строки 126–134

```
128 Если (ClassViewerNode.IsValid())
130   Возвращает ClassViewerNode.Pin()->GetClassName()
133 Возвращает TSharedPtr<FString>()
```

<a id="sym-1013657"></a>

## FUnloadedBlueprintData::GetClassPathName

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.cpp, строка 136 · function

```
FTopLevelAssetPath FUnloadedBlueprintData::GetClassPathName() const
```

AST · строки 136–144

```
138 Если (ClassViewerNode.IsValid())
140   Возвращает ClassViewerNode.Pin()->ClassPath
143 Возвращает FTopLevelAssetPath()
```

<a id="sym-1013658"></a>

## FUnloadedBlueprintData::GetClassViewerNode

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.cpp, строка 146 · function

```
const TWeakPtr<FClassViewerNode> & FUnloadedBlueprintData::GetClassViewerNode() const
```

Границы Ctags · строки 146–149

```
148 Возвращает ClassViewerNode
```

<a id="sym-1013659"></a>

## FUnloadedBlueprintData::AddImplementedInterface

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.cpp, строка 151 · function

```
void FUnloadedBlueprintData::AddImplementedInterface(const FString & InterfaceName)
```

Передаёт управление ImplementedInterfaces.Add с аргументами InterfaceName. Сам вызов записан как отдельная инструкция.

AST · строки 151–154

```
153 Вызывает ImplementedInterfaces.Add(InterfaceName)
```

<a id="sym-1013660"></a>

## FUnloadedBlueprintData::FUnloadedBlueprintData

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.h, строка 19 · prototype

```
FUnloadedBlueprintData::FUnloadedBlueprintData(TWeakPtr<FClassViewerNode> InClassViewerNode)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013647)

<a id="sym-1013661"></a>

## FUnloadedBlueprintData::~FUnloadedBlueprintData

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.h, строка 21 · prototype

```
FUnloadedBlueprintData::~FUnloadedBlueprintData()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1013662"></a>

## FUnloadedBlueprintData::HasAnyClassFlags

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.h, строка 23 · prototype

```
bool FUnloadedBlueprintData::HasAnyClassFlags(uint32 InFlagsToCheck) const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013648)

<a id="sym-1013663"></a>

## FUnloadedBlueprintData::HasAllClassFlags

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.h, строка 25 · prototype

```
bool FUnloadedBlueprintData::HasAllClassFlags(uint32 InFlagsToCheck) const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013649)

<a id="sym-1013664"></a>

## FUnloadedBlueprintData::SetClassFlags

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.h, строка 27 · prototype

```
void FUnloadedBlueprintData::SetClassFlags(uint32 InFlags)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013650)

<a id="sym-1013665"></a>

## FUnloadedBlueprintData::ImplementsInterface

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.h, строка 29 · prototype

```
bool FUnloadedBlueprintData::ImplementsInterface(const UClass * InInterface) const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013652)

<a id="sym-1013666"></a>

## FUnloadedBlueprintData::IsChildOf

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.h, строка 31 · prototype

```
bool FUnloadedBlueprintData::IsChildOf(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013651)

<a id="sym-1013667"></a>

## FUnloadedBlueprintData::IsA

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.h, строка 33 · prototype

```
bool FUnloadedBlueprintData::IsA(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013653)

<a id="sym-1013668"></a>

## FUnloadedBlueprintData::SetNormalBlueprintType

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.h, строка 35 · function

```
void FUnloadedBlueprintData::SetNormalBlueprintType(bool bInNormalBPType)
```

Выполняет присваивание bNormalBlueprintType из bInNormalBPType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в bNormalBlueprintType значение bInNormalBPType
```

<a id="sym-1013669"></a>

## FUnloadedBlueprintData::IsNormalBlueprintType

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.h, строка 37 · function

```
bool FUnloadedBlueprintData::IsNormalBlueprintType() const
```

AST · строки 37–37

```
37 Возвращает bNormalBlueprintType
```

<a id="sym-1013670"></a>

## FUnloadedBlueprintData::GetClassName

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.h, строка 39 · prototype

```
TSharedPtr<FString> FUnloadedBlueprintData::GetClassName() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013656)

<a id="sym-1013671"></a>

## FUnloadedBlueprintData::GetClassPathName

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.h, строка 41 · prototype

```
FTopLevelAssetPath FUnloadedBlueprintData::GetClassPathName() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013657)

<a id="sym-1013672"></a>

## FUnloadedBlueprintData::GetClassWithin

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.h, строка 43 · prototype

```
const UClass * FUnloadedBlueprintData::GetClassWithin() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013654)

<a id="sym-1013673"></a>

## FUnloadedBlueprintData::GetNativeParent

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.h, строка 45 · prototype

```
const UClass * FUnloadedBlueprintData::GetNativeParent() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013655)

<a id="sym-1013674"></a>

## FUnloadedBlueprintData::GetClassViewerNode

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.h, строка 48 · prototype

```
const TWeakPtr<FClassViewerNode> & FUnloadedBlueprintData::GetClassViewerNode() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013658)

Комментарий исходника

```
Retrieves the Class Viewer node this data is associated with.
```

<a id="sym-1013675"></a>

## FUnloadedBlueprintData::AddImplementedInterface

Source/Editor/ClassViewer/Private/UnloadedBlueprintData.h, строка 51 · prototype

```
void FUnloadedBlueprintData::AddImplementedInterface(const FString & InterfacePath)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013659)

Комментарий исходника

```
Adds the path of an interface that this blueprint implements directly.
```

<a id="sym-1013676"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 31 · prototype

```
DECLARE_DELEGATE_OneParam(FOnClassViewerFilterOptionChanged,bool)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnClassViewerFilterOptionChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1013677"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 34 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnShouldFilterClass,const UClass *)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnShouldFilterClass,const UClass *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1013678"></a>

## IClassViewerFilter::~IClassViewerFilter

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 57 · prototype

```
IClassViewerFilter::~IClassViewerFilter()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1013679"></a>

## IClassViewerFilter::IsClassAllowed

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 66 · prototype

```
bool IClassViewerFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<class FClassViewerFilterFuncs> InFilterFuncs)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1013680"></a>

## IClassViewerFilter::IsUnloadedClassAllowed

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 75 · prototype

```
bool IClassViewerFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const class IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<class FClassViewerFilterFuncs> InFilterFuncs)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1013681"></a>

## IClassViewerFilter::GetFilterOptions

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 117 · function

```
void IClassViewerFilter::GetFilterOptions(TArray<TSharedRef<FClassViewerFilterOption>> & OutFilterOptions)
```

AST · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-1013682"></a>

## FClassViewerFilter::FClassViewerFilter

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 124 · prototype

```
FClassViewerFilter::FClassViewerFilter(const FClassViewerInitializationOptions & InInitOptions)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013479)

<a id="sym-1013683"></a>

## FClassViewerFilter::IsNodeAllowed

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 133 · prototype

```
bool FClassViewerFilter::IsNodeAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<FClassViewerNode> & Node,const bool bCheckTextFilter)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013480)

Комментарий исходника

```
This function checks whether a node passes the filter defined by IsClassAllowed/IsUnloadedClassAllowed.

@param InInitOptions				The Class Viewer/Picker options.
@param Node						The Node to check.
@param bCheckTextFilter			Whether to check the TextFilter. Disabling it could be useful e.g., to verify that the parent class of a IsNodeAllowed() object is also valid (regardless of the TextFilter, which will likely fail to pass).
```

<a id="sym-1013684"></a>

## FClassViewerFilter::IsClassAllowed

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 135 · prototype

```
bool FClassViewerFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<class FClassViewerFilterFuncs> InFilterFuncs)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013481)

<a id="sym-1013685"></a>

## FClassViewerFilter::IsClassAllowed

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 136 · prototype

```
bool FClassViewerFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<class FClassViewerFilterFuncs> InFilterFuncs,const bool bCheckTextFilter)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013482)

<a id="sym-1013686"></a>

## FClassViewerFilter::IsUnloadedClassAllowed

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 137 · prototype

```
bool FClassViewerFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const class IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<class FClassViewerFilterFuncs> InFilterFuncs)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013483)

<a id="sym-1013687"></a>

## FClassViewerFilter::IsUnloadedClassAllowed

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 138 · prototype

```
bool FClassViewerFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const class IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<class FClassViewerFilterFuncs> InFilterFuncs,const bool bCheckTextFilter)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013484)

<a id="sym-1013688"></a>

## FClassViewerFilterFuncs::~FClassViewerFilterFuncs

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 157 · prototype

```
FClassViewerFilterFuncs::~FClassViewerFilterFuncs()
```

Явное объявление · строки 157–157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1013689"></a>

## FClassViewerFilterFuncs::IfInChildOfClassesSet

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 167 · prototype

```
UE_API EFilterReturn::Type FClassViewerFilterFuncs::IfInChildOfClassesSet(TSet<const UClass * > & InSet,const UClass * InClass)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013459)

Комментарий исходника

```
Checks if the given Class is a child-of any of the classes in a set.

@param InSet				The set to test against.
@param InClass			The class to test against.

@return					EFilterReturn::Passed if it is a child-of a class in the set, EFilterReturn::Failed if it is not, EFilterReturn::NoItems if the set is empty.
```

<a id="sym-1013690"></a>

## FClassViewerFilterFuncs::IfInChildOfClassesSet

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 177 · prototype

```
UE_API EFilterReturn::Type FClassViewerFilterFuncs::IfInChildOfClassesSet(TSet<const UClass * > & InSet,const TSharedPtr<const class IUnloadedBlueprintData> InClass)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013460)

Комментарий исходника

```
Checks if the given Class is a child-of any of the classes in a set.

@param InSet				The set to test against.
@param InClass			The class to test against.

@return					EFilterReturn::Passed if it is a child-of a class in the set, EFilterReturn::Failed if it is not, EFilterReturn::NoItems if the set is empty.
```

<a id="sym-1013691"></a>

## FClassViewerFilterFuncs::IfMatchesAllInChildOfClassesSet

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 187 · prototype

```
UE_API EFilterReturn::Type FClassViewerFilterFuncs::IfMatchesAllInChildOfClassesSet(TSet<const UClass * > & InSet,const UClass * InClass)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013461)

Комментарий исходника

```
Checks if the given Class is a child-of ALL of the classes in a set.

@param InSet				The set to test against.
@param InClass			The class to test against.

@return					EFilterReturn::Passed if it is a child-of ALL the classes in the set, EFilterReturn::Failed if it is not, EFilterReturn::NoItems if the set is empty.
```

<a id="sym-1013692"></a>

## FClassViewerFilterFuncs::IfMatchesAllInChildOfClassesSet

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 197 · prototype

```
UE_API EFilterReturn::Type FClassViewerFilterFuncs::IfMatchesAllInChildOfClassesSet(TSet<const UClass * > & InSet,const TSharedPtr<const class IUnloadedBlueprintData> InClass)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013462)

Комментарий исходника

```
Checks if the given Class is a child-of ALL of the classes in a set.

@param InSet				The set to test against.
@param InClass			The class to test against.

@return					EFilterReturn::Passed if it is a child-of ALL the classes in the set, EFilterReturn::Failed if it is not, EFilterReturn::NoItems if the set is empty.
```

<a id="sym-1013693"></a>

## FClassViewerFilterFuncs::IfMatchesAll_ObjectsSetIsAClass

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 207 · prototype

```
UE_API EFilterReturn::Type FClassViewerFilterFuncs::IfMatchesAll_ObjectsSetIsAClass(TSet<const UObject * > & InSet,const UClass * InClass)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013463)

Комментарий исходника

```
Checks if ALL the Objects has a Is-A relationship with the passed in class.

@param InSet				The set to test against.
@param InClass			The class to test against.

@return					EFilterReturn::Passed if ALL the Objects set IsA the passed class, EFilterReturn::Failed if it is not, EFilterReturn::NoItems if the set is empty.
```

<a id="sym-1013694"></a>

## FClassViewerFilterFuncs::IfMatchesAll_ObjectsSetIsAClass

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 217 · prototype

```
UE_API EFilterReturn::Type FClassViewerFilterFuncs::IfMatchesAll_ObjectsSetIsAClass(TSet<const UObject * > & InSet,const TSharedPtr<const class IUnloadedBlueprintData> InClass)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013464)

Комментарий исходника

```
Checks if ALL the Objects has a Is-A relationship with the passed in class.

@param InSet				The set to test against.
@param InClass			The class to test against.

@return					EFilterReturn::Passed if ALL the Objects set IsA the passed class, EFilterReturn::Failed if it is not, EFilterReturn::NoItems if the set is empty.
```

<a id="sym-1013695"></a>

## FClassViewerFilterFuncs::IfMatchesAll_ClassesSetIsAClass

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 227 · prototype

```
UE_API EFilterReturn::Type FClassViewerFilterFuncs::IfMatchesAll_ClassesSetIsAClass(TSet<const UClass * > & InSet,const UClass * InClass)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013465)

Комментарий исходника

```
Checks if ALL the Classes set has a Is-A relationship with the passed in class.

@param InSet				The set to test against.
@param InClass			The class to test against.

@return					EFilterReturn::Passed if ALL the Classes set IsA the passed class, EFilterReturn::Failed if it is not, EFilterReturn::NoItems if the set is empty.
```

<a id="sym-1013696"></a>

## FClassViewerFilterFuncs::IfMatchesAll_ClassesSetIsAClass

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 237 · prototype

```
UE_API EFilterReturn::Type FClassViewerFilterFuncs::IfMatchesAll_ClassesSetIsAClass(TSet<const UClass * > & InSet,const TSharedPtr<const class IUnloadedBlueprintData> InClass)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013466)

Комментарий исходника

```
Checks if ALL the Classes set has a Is-A relationship with the passed in class.

@param InSet				The set to test against.
@param InClass			The class to test against.

@return					EFilterReturn::Passed if ALL the Classes set IsA the passed class, EFilterReturn::Failed if it is not, EFilterReturn::NoItems if the set is empty.
```

<a id="sym-1013697"></a>

## FClassViewerFilterFuncs::IfMatches_ClassesSetIsAClass

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 247 · prototype

```
UE_API EFilterReturn::Type FClassViewerFilterFuncs::IfMatches_ClassesSetIsAClass(TSet<const UClass * > & InSet,const UClass * InClass)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013467)

Комментарий исходника

```
Checks if any in the Classes set has a Is-A relationship with the passed in class.

@param InSet				The set to test against.
@param InClass			The class to test against.

@return					EFilterReturn::Passed if the Classes set IsA the passed class, EFilterReturn::Failed if it is not, EFilterReturn::NoItems if the set is empty.
```

<a id="sym-1013698"></a>

## FClassViewerFilterFuncs::IfMatches_ClassesSetIsAClass

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 257 · prototype

```
UE_API EFilterReturn::Type FClassViewerFilterFuncs::IfMatches_ClassesSetIsAClass(TSet<const UClass * > & InSet,const TSharedPtr<const class IUnloadedBlueprintData> InClass)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013468)

Комментарий исходника

```
Checks if any in the Classes set has a Is-A relationship with the passed in class.

@param InSet				The set to test against.
@param InClass			The class to test against.

@return					EFilterReturn::Passed if the Classes set IsA the passed class, EFilterReturn::Failed if it is not, EFilterReturn::NoItems if the set is empty.
```

<a id="sym-1013699"></a>

## FClassViewerFilterFuncs::IfInClassesSet

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 267 · prototype

```
UE_API EFilterReturn::Type FClassViewerFilterFuncs::IfInClassesSet(TSet<const UClass * > & InSet,const UClass * InClass)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013469)

Комментарий исходника

```
Checks if the Class is in the Classes set.

@param InSet				The set to test against.
@param InClass			The class to test against.

@return					EFilterReturn::Passed if the Class is in the Classes set, EFilterReturn::Failed if it is not, EFilterReturn::NoItems if the set is empty.
```

<a id="sym-1013700"></a>

## FClassViewerFilterFuncs::IfInClassesSet

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 277 · prototype

```
UE_API EFilterReturn::Type FClassViewerFilterFuncs::IfInClassesSet(TSet<const UClass * > & InSet,const TSharedPtr<const class IUnloadedBlueprintData> InClass)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013470)

Комментарий исходника

```
Checks if the Class is in the Classes set.

@param InSet				The set to test against.
@param InClass			The class to test against.

@return					EFilterReturn::Passed if the Class is in the Classes set, EFilterReturn::Failed if it is not, EFilterReturn::NoItems if the set is empty.
```

<a id="sym-1013701"></a>

## IUnloadedBlueprintData::HasAnyClassFlags

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 292 · prototype

```
bool IUnloadedBlueprintData::HasAnyClassFlags(uint32 InFlagsToCheck) const
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1013702"></a>

## IUnloadedBlueprintData::HasAllClassFlags

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 300 · prototype

```
bool IUnloadedBlueprintData::HasAllClassFlags(uint32 InFlagsToCheck) const
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1013703"></a>

## IUnloadedBlueprintData::SetClassFlags

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 307 · prototype

```
void IUnloadedBlueprintData::SetClassFlags(uint32 InFlags)
```

Явное объявление · строки 307–307

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1013704"></a>

## IUnloadedBlueprintData::ImplementsInterface

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 314 · prototype

```
bool IUnloadedBlueprintData::ImplementsInterface(const UClass * InInterface) const
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1013705"></a>

## IUnloadedBlueprintData::IsChildOf

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 323 · prototype

```
bool IUnloadedBlueprintData::IsChildOf(const UClass * InClass) const
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1013706"></a>

## IUnloadedBlueprintData::IsA

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 332 · prototype

```
bool IUnloadedBlueprintData::IsA(const UClass * InClass) const
```

Явное объявление · строки 332–332

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1013707"></a>

## IUnloadedBlueprintData::GetClassWithin

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 339 · prototype

```
const UClass * IUnloadedBlueprintData::GetClassWithin() const
```

Явное объявление · строки 339–339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1013708"></a>

## IUnloadedBlueprintData::GetNativeParent

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 346 · prototype

```
const UClass * IUnloadedBlueprintData::GetNativeParent() const
```

Явное объявление · строки 346–346

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1013709"></a>

## IUnloadedBlueprintData::SetNormalBlueprintType

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 351 · prototype

```
void IUnloadedBlueprintData::SetNormalBlueprintType(bool bInNormalBPType)
```

Явное объявление · строки 351–351

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1013710"></a>

## IUnloadedBlueprintData::IsNormalBlueprintType

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 356 · prototype

```
bool IUnloadedBlueprintData::IsNormalBlueprintType() const
```

Явное объявление · строки 356–356

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1013711"></a>

## IUnloadedBlueprintData::GetClassName

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 361 · prototype

```
TSharedPtr<FString> IUnloadedBlueprintData::GetClassName() const
```

Явное объявление · строки 361–361

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1013712"></a>

## IUnloadedBlueprintData::GetClassPathName

Source/Editor/ClassViewer/Public/ClassViewerFilter.h, строка 366 · prototype

```
FTopLevelAssetPath IUnloadedBlueprintData::GetClassPathName() const
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1013713"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Editor/ClassViewer/Public/ClassViewerModule.h, строка 21 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogEditorClassViewer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1013714"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/ClassViewer/Public/ClassViewerModule.h, строка 25 · prototype

```
DECLARE_DELEGATE_OneParam(FOnClassPicked,UClass *)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnClassPicked,UClass *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1013715"></a>

## FClassViewerSortElementInfo::FClassViewerSortElementInfo

Source/Editor/ClassViewer/Public/ClassViewerModule.h, строка 68 · function

```
FClassViewerSortElementInfo::FClassViewerSortElementInfo(TWeakObjectPtr<UClass> InClass,TSharedPtr<FString> InName,TSharedPtr<FString> InDisplayName)
```

AST · строки 68–70

```
69 Инициализирует — : Class(InClass), Name(InName), DisplayName(InDisplayName)
70 Пустое тело функции.
```

<a id="sym-1013716"></a>

## FClassViewerInitializationOptions::FClassViewerInitializationOptions

Source/Editor/ClassViewer/Public/ClassViewerModule.h, строка 162 · function

```
FClassViewerInitializationOptions::FClassViewerInitializationOptions()
```

AST · строки 162–181

```
163 Инициализирует — : Mode( EClassViewerMode::ClassPicker ) , DisplayMode(EClassViewerDisplayMode::DefaultView) , bIsActorsOnly(false) , bIsPlaceableOnly(false) , bIsBlueprintBaseOnly(false) , bShowUnloadedBlueprints(true) , bShowNoneOption(false) , bShowObjectRootClass(false) , bExpandRootNodes(true) , bExpandAllNodes(false) , bEnableClassDynamicLoading(true) , NameTypeToDisplay(EClassViewerNameTypeToDisplay::ClassName) , bAllowViewOptions(true) , bEditorClassesOnly(false) , InitiallySelectedClass(nullptr) , bShowDefaultClasses(true) , bShowClassesViewer(true)
180 Пустое тело функции.
```

<a id="sym-1013717"></a>

## FClassViewerModule::StartupModule

Source/Editor/ClassViewer/Public/ClassViewerModule.h, строка 195 · prototype

```
void FClassViewerModule::StartupModule()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013488)

Комментарий исходника

```
Called right after the module DLL has been loaded and the module object has been created
```

<a id="sym-1013718"></a>

## FClassViewerModule::ShutdownModule

Source/Editor/ClassViewer/Public/ClassViewerModule.h, строка 200 · prototype

```
void FClassViewerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013489)

Комментарий исходника

```
Called before the module is unloaded, right before the module object is destroyed.
```

<a id="sym-1013719"></a>

## FClassViewerModule::CreateClassViewer

Source/Editor/ClassViewer/Public/ClassViewerModule.h, строка 210 · prototype

```
TSharedRef<SWidget> FClassViewerModule::CreateClassViewer(const FClassViewerInitializationOptions & InitOptions,const FOnClassPicked & OnClassPickedDelegate)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013490)

Комментарий исходника

```
Creates a class viewer widget

@param	InitOptions						Programmer-driven configuration for this widget instance
@param	OnClassPickedDelegate			Optional callback when a class is selected in 'class picking' mode

@return	New class viewer widget
```

<a id="sym-1013720"></a>

## FClassViewerModule::CreateClassFilter

Source/Editor/ClassViewer/Public/ClassViewerModule.h, строка 215 · prototype

```
TSharedRef<IClassViewerFilter> FClassViewerModule::CreateClassFilter(const FClassViewerInitializationOptions & InitOptions)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013491)

Комментарий исходника

```
Create a new class filter from the given initialization options.
```

<a id="sym-1013721"></a>

## FClassViewerModule::CreateFilterFuncs

Source/Editor/ClassViewer/Public/ClassViewerModule.h, строка 217 · prototype

```
TSharedRef<FClassViewerFilterFuncs> FClassViewerModule::CreateFilterFuncs()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013492)

<a id="sym-1013722"></a>

## FClassViewerModule::RegisterGlobalClassViewerFilter

Source/Editor/ClassViewer/Public/ClassViewerModule.h, строка 220 · prototype

```
void FClassViewerModule::RegisterGlobalClassViewerFilter(const TSharedRef<IClassViewerFilter> & Filter)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013493)

Комментарий исходника

```
Registers a global filter that affects all class viewer instances (gets combined any local filter)
```

<a id="sym-1013723"></a>

## FClassViewerModule::GetGlobalClassViewerFilter

Source/Editor/ClassViewer/Public/ClassViewerModule.h, строка 223 · prototype

```
const TSharedPtr<IClassViewerFilter> & FClassViewerModule::GetGlobalClassViewerFilter()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013494)

Комментарий исходника

```
Returns the global filter that affects all class viewer instances
```

<a id="sym-1013724"></a>

## FClassViewerModule::GetOnGlobalClassViewerFilterModified

Source/Editor/ClassViewer/Public/ClassViewerModule.h, строка 225 · function

```
FSimpleMulticastDelegate & FClassViewerModule::GetOnGlobalClassViewerFilterModified()
```

Границы Ctags · строки 225–225

```
225 Возвращает OnGlobalClassViewerFilterModified
```

<a id="sym-1013725"></a>

## SClassViewer::SLATE_BEGIN_ARGS

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 60 · function

```
SClassViewer::SLATE_BEGIN_ARGS(SClassViewer)
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-1013726"></a>

## SClassViewer::SLATE_ARGUMENT

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 64 · prototype

```
SClassViewer::SLATE_ARGUMENT(FOnClassPicked,OnClassPickedDelegate)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1013727"></a>

## SClassViewer::GetContent

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 77 · prototype

```
TSharedRef<SWidget> SClassViewer::GetContent()
```

Комментарий исходника

```
Gets the widget contents of the app
```

<a id="sym-1013728"></a>

## SClassViewer::~SClassViewer

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 79 · prototype

```
SClassViewer::~SClassViewer()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013592)

<a id="sym-1013729"></a>

## SClassViewer::ClearSelection

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 82 · prototype

```
void SClassViewer::ClearSelection()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013593)

Комментарий исходника

```
Empty the selection set.
```

<a id="sym-1013730"></a>

## SClassViewer::Tick

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 85 · prototype

```
void SClassViewer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013639)

Комментарий исходника

```
SWidget interface
```

<a id="sym-1013731"></a>

## SClassViewer::OnKeyDown

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 86 · prototype

```
FReply SClassViewer::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013632)

<a id="sym-1013732"></a>

## SClassViewer::OnFocusReceived

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 87 · prototype

```
FReply SClassViewer::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013633)

<a id="sym-1013733"></a>

## SClassViewer::SupportsKeyboardFocus

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 88 · prototype

```
bool SClassViewer::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013634)

<a id="sym-1013734"></a>

## SClassViewer::IsClassAllowed

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 91 · prototype

```
bool SClassViewer::IsClassAllowed(const UClass * InClass) const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013640)

Комментарий исходника

```
Test to see whether the given class would be allowed by this class viewer
```

<a id="sym-1013735"></a>

## SClassViewer::Refresh

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 94 · prototype

```
void SClassViewer::Refresh()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013638)

Комментарий исходника

```
Sends a requests to the Class Viewer to refresh itself the next chance it gets
```

<a id="sym-1013736"></a>

## SClassViewer::RequestPopulateClassHierarchy

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 97 · prototype

```
void SClassViewer::RequestPopulateClassHierarchy()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013635)

Комментарий исходника

```
Requests a repopulation of the internal Class Hierarchy database
```

<a id="sym-1013737"></a>

## SClassViewer::DestroyClassHierarchy

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 100 · prototype

```
void SClassViewer::DestroyClassHierarchy()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013636)

Комментарий исходника

```
Destroys the internal Class Hierarchy database
```

<a id="sym-1013738"></a>

## SClassViewer::OnGetChildrenForClassViewerTree

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 107 · prototype

```
void SClassViewer::OnGetChildrenForClassViewerTree(TSharedPtr<FClassViewerNode> InParent,TArray<TSharedPtr<FClassViewerNode>> & OutChildren)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013594)

Комментарий исходника

```
Retrieves the children for the input node.
@param InParent				The parent node to retrieve the children from.
@param OutChildren			List of children for the parent node.
```

<a id="sym-1013739"></a>

## SClassViewer::OnGenerateRowForClassViewer

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 110 · prototype

```
TSharedRef<ITableRow> SClassViewer::OnGenerateRowForClassViewer(TSharedPtr<FClassViewerNode> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013598)

Комментарий исходника

```
Creates the row widget when called by Slate when an item appears on the tree.
```

<a id="sym-1013740"></a>

## SClassViewer::OnDragDetected

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 113 · prototype

```
FReply SClassViewer::OnDragDetected(const FGeometry & Geometry,const FPointerEvent & PointerEvent)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013609)

Комментарий исходника

```
Invoked when the user attempts to drag an item out of the class browser
```

<a id="sym-1013741"></a>

## SClassViewer::OnFilterTextChanged

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 116 · prototype

```
void SClassViewer::OnFilterTextChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013612)

Комментарий исходника

```
Called by Slate when the filter box changes text.
```

<a id="sym-1013742"></a>

## SClassViewer::OnFilterTextCommitted

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 119 · prototype

```
void SClassViewer::OnFilterTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013613)

Комментарий исходника

```
Called when enter is hit in search box
```

<a id="sym-1013743"></a>

## SClassViewer::OnClassViewerSelectionChanged

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 122 · prototype

```
void SClassViewer::OnClassViewerSelectionChanged(TSharedPtr<FClassViewerNode> Item,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013595)

Комментарий исходника

```
Called by Slate when an item is selected from the tree/list.
```

<a id="sym-1013744"></a>

## SClassViewer::OnClassViewerExpansionChanged

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 125 · prototype

```
void SClassViewer::OnClassViewerExpansionChanged(TSharedPtr<FClassViewerNode> Item,bool bExpanded)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013596)

Комментарий исходника

```
Called by Slate when an item is expanded/collapsed from the tree/list.
```

<a id="sym-1013745"></a>

## SClassViewer::Menu_CanExecute

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 128 · prototype

```
bool SClassViewer::Menu_CanExecute() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013614)

Комментарий исходника

```
A simple function for the filters to keep them enabled.
```

<a id="sym-1013746"></a>

## SClassViewer::MenuActorsOnly_Execute

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 131 · prototype

```
void SClassViewer::MenuActorsOnly_Execute()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013615)

Комментарий исходника

```
Toggles "Actors Only" true/false.
```

<a id="sym-1013747"></a>

## SClassViewer::MenuActorsOnly_IsChecked

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 134 · prototype

```
bool SClassViewer::MenuActorsOnly_IsChecked() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013616)

Комментарий исходника

```
Returns the state of "Actors Only".
```

<a id="sym-1013748"></a>

## SClassViewer::MenuPlaceableOnly_Execute

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 137 · prototype

```
void SClassViewer::MenuPlaceableOnly_Execute()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013617)

Комментарий исходника

```
Toggles "Placeable Only" true/false.
```

<a id="sym-1013749"></a>

## SClassViewer::MenuPlaceableOnly_IsChecked

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 140 · prototype

```
bool SClassViewer::MenuPlaceableOnly_IsChecked() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013618)

Комментарий исходника

```
Returns the state of "Placeable Only".
```

<a id="sym-1013750"></a>

## SClassViewer::MenuBlueprintBasesOnly_Execute

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 143 · prototype

```
void SClassViewer::MenuBlueprintBasesOnly_Execute()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013619)

Комментарий исходника

```
Toggles "Blueprint Bases Only" true/false.
```

<a id="sym-1013751"></a>

## SClassViewer::MenuBlueprintBasesOnly_IsChecked

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 146 · prototype

```
bool SClassViewer::MenuBlueprintBasesOnly_IsChecked() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013620)

Комментарий исходника

```
Returns the state of "Blueprint Bases Only".
```

<a id="sym-1013752"></a>

## SClassViewer::FillFilterEntries

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 149 · prototype

```
TSharedRef<SWidget> SClassViewer::FillFilterEntries()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013621)

Комментарий исходника

```
Fills in the filter menu.
```

<a id="sym-1013753"></a>

## SClassViewer::SetAllExpansionStates

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 156 · prototype

```
void SClassViewer::SetAllExpansionStates(bool bInExpansionState)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013622)

Комментарий исходника

```
Sets all expansion states in the tree.

@param bInExpansionState			The expansion state to set the tree to.
```

<a id="sym-1013754"></a>

## SClassViewer::SetAllExpansionStates_Helper

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 164 · prototype

```
void SClassViewer::SetAllExpansionStates_Helper(TSharedPtr<FClassViewerNode> InNode,bool bInExpansionState)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013623)

Комментарий исходника

```
A helper function to recursively set the tree.

@param	InNode						The current node in the tree.
@param	bInExpansionState			The expansion state to set the tree to.
```

<a id="sym-1013755"></a>

## SClassViewer::ToggleExpansionState_Helper

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 171 · prototype

```
void SClassViewer::ToggleExpansionState_Helper(TSharedPtr<FClassViewerNode> InNode)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013624)

Комментарий исходника

```
A helper function to toggle expansion state of a single node

@param	InNode						The node to toggle expansion.
```

<a id="sym-1013756"></a>

## SClassViewer::BuildMenuWidget

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 174 · prototype

```
TSharedPtr<SWidget> SClassViewer::BuildMenuWidget()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013597)

Комментарий исходника

```
Builds the right click menu widget for the selected node.
```

<a id="sym-1013757"></a>

## SClassViewer::OnOpenBlueprintTool

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 177 · prototype

```
void SClassViewer::OnOpenBlueprintTool()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013610)

Комментарий исходника

```
Menu context option to open the currently selected Blueprint in the editor.
```

<a id="sym-1013758"></a>

## SClassViewer::FindInContentBrowser

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 180 · prototype

```
void SClassViewer::FindInContentBrowser()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013611)

Комментарий исходника

```
Menu context option to find the selected object in the content browser.
```

<a id="sym-1013759"></a>

## SClassViewer::ExpandFilteredInNodes

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 187 · prototype

```
bool SClassViewer::ExpandFilteredInNodes(TSharedPtr<FClassViewerNode> InNode)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013625)

Комментарий исходника

```
Recursive function to expand nodes not filtered out of the tree
@param	InNode				The current node to inspect for expansion.

@return bool				true if the child expanded, thus the parent should.
```

<a id="sym-1013760"></a>

## SClassViewer::MapExpansionStatesInTree

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 192 · prototype

```
void SClassViewer::MapExpansionStatesInTree(TSharedPtr<FClassViewerNode> InItem)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013626)

Комментарий исходника

```
Recursive function to map the expansion states of items in the tree. 
@param InItem		The current item to examine the expansion state of.
```

<a id="sym-1013761"></a>

## SClassViewer::SetExpansionStatesInTree

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 197 · prototype

```
void SClassViewer::SetExpansionStatesInTree(TSharedPtr<FClassViewerNode> InItem)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013627)

Комментарий исходника

```
Recursive function to set the expansion states of items in the tree. 
@param InItem		The current item to set the expansion state of.
```

<a id="sym-1013762"></a>

## SClassViewer::Populate

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 200 · prototype

```
void SClassViewer::Populate()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013629)

Комментарий исходника

```
Populates the tree with items based on the current filter.
```

<a id="sym-1013763"></a>

## SClassViewer::CreateNoneOption

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 203 · prototype

```
TSharedPtr<FClassViewerNode> SClassViewer::CreateNoneOption()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013637)

Комментарий исходника

```
Creates a "None" option for the tree/list.
```

<a id="sym-1013764"></a>

## SClassViewer::GetSelectedItems

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 206 · prototype

```
const TArray<TSharedPtr<FClassViewerNode>> SClassViewer::GetSelectedItems() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013599)

Комментарий исходника

```
Returns an array of the currently selected ClassViewerNodes
```

<a id="sym-1013765"></a>

## SClassViewer::ExpandRootNodes

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 209 · prototype

```
void SClassViewer::ExpandRootNodes()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013608)

Комментарий исходника

```
Expands all of the root nodes
```

<a id="sym-1013766"></a>

## SClassViewer::GetViewButtonContent

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 214 · prototype

```
TSharedRef<SWidget> SClassViewer::GetViewButtonContent()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013601)

Комментарий исходника

```
Handler for when the view combo button is clicked
```

<a id="sym-1013767"></a>

## SClassViewer::GetClassCountText

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 217 · prototype

```
FText SClassViewer::GetClassCountText() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013607)

Комментарий исходника

```
Gets the text for the class count label
```

<a id="sym-1013768"></a>

## SClassViewer::SetCurrentDeveloperViewType

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 220 · prototype

```
void SClassViewer::SetCurrentDeveloperViewType(EClassViewerDeveloperType NewType)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013602)

Комментарий исходника

```
Sets the view type and updates lists accordingly
```

<a id="sym-1013769"></a>

## SClassViewer::CreateCurrentDeveloperView

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 223 · prototype

```
void SClassViewer::CreateCurrentDeveloperView()
```

Комментарий исходника

```
Clears the reference to the current view and creates a new one, based on CurrentViewType
```

<a id="sym-1013770"></a>

## SClassViewer::GetCurrentDeveloperViewType

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 226 · prototype

```
EClassViewerDeveloperType SClassViewer::GetCurrentDeveloperViewType() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013603)

Комментарий исходника

```
Gets the current view type (list or tile)
```

<a id="sym-1013771"></a>

## SClassViewer::IsCurrentDeveloperViewType

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 229 · prototype

```
bool SClassViewer::IsCurrentDeveloperViewType(EClassViewerDeveloperType ViewType) const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013604)

Комментарий исходника

```
Returns true if ViewType is the current view type
```

<a id="sym-1013772"></a>

## SClassViewer::ToggleShowInternalClasses

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 232 · prototype

```
void SClassViewer::ToggleShowInternalClasses()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013642)

Комментарий исходника

```
Toggle whether internal use classes should be shown or not
```

<a id="sym-1013773"></a>

## SClassViewer::IsShowingInternalClasses

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 235 · prototype

```
bool SClassViewer::IsShowingInternalClasses() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013644)

Комментарий исходника

```
Whether or not it's possible to show internal use classes
```

<a id="sym-1013774"></a>

## SClassViewer::IsToggleShowInternalClassesAllowed

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 238 · prototype

```
bool SClassViewer::IsToggleShowInternalClassesAllowed() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013643)

Комментарий исходника

```
Whether or not it's possible to show internal use classes
```

<a id="sym-1013775"></a>

## SClassViewer::ToggleCustomFilterOption

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 241 · prototype

```
void SClassViewer::ToggleCustomFilterOption(TSharedRef<FClassViewerFilterOption> FilterOption)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013645)

Комментарий исходника

```
Toggle whether a custom class filter option is enabled
```

<a id="sym-1013776"></a>

## SClassViewer::IsCustomFilterOptionEnabled

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 244 · prototype

```
bool SClassViewer::IsCustomFilterOptionEnabled(TSharedRef<FClassViewerFilterOption> FilterOption) const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013646)

Комментарий исходника

```
Returns whether a custom class filter option is currently enabled
```

<a id="sym-1013777"></a>

## SClassViewer::GetNumItems

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 247 · prototype

```
const int SClassViewer::GetNumItems() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013600)

Комментарий исходника

```
Get the total number of classes passing the current filters.
```

<a id="sym-1013778"></a>

## SClassViewer::CountTreeItems

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 250 · prototype

```
int32 SClassViewer::CountTreeItems(FClassViewerNode * Node)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013628)

Комментарий исходника

```
Count the number of tree items in the specified hierarchy
```

<a id="sym-1013779"></a>

## SClassViewer::HandleSettingChanged

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 253 · prototype

```
void SClassViewer::HandleSettingChanged(FName PropertyName)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013641)

Комментарий исходника

```
Handle the settings for ClassViewer changing.
```

<a id="sym-1013780"></a>

## SClassViewer::GetInternalOnlyClasses

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 256 · prototype

```
void SClassViewer::GetInternalOnlyClasses(TArray<FSoftClassPath> & Classes)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013605)

Комментарий исходника

```
Accessor for the classnames that have been marked as internal only in settings
```

<a id="sym-1013781"></a>

## SClassViewer::GetInternalOnlyPaths

Source/Editor/ClassViewer/Public/SClassViewer.h, строка 259 · prototype

```
void SClassViewer::GetInternalOnlyPaths(TArray<FDirectoryPath> & Paths)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013606)

Комментарий исходника

```
Accessor for the class paths that have been marked as internal only in settings
```

<a id="sym-1013782"></a>

## FVerseConcreteClassFilter::IsClassAllowed

Source/Editor/ClassViewer/Public/VerseClassConstraintFilters.h, строка 11 · function

```
bool FVerseConcreteClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

Возвращает результат FVerseClassProperty::StaticIsClassConcrete с аргументами InClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает FVerseClassProperty::StaticIsClassConcrete(InClass)
```

<a id="sym-1013783"></a>

## FVerseConcreteClassFilter::IsUnloadedClassAllowed

Source/Editor/ClassViewer/Public/VerseClassConstraintFilters.h, строка 16 · function

```
bool FVerseConcreteClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const class IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<class FClassViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–19

```
18 Возвращает false
```

<a id="sym-1013784"></a>

## FVerseCastableClassFilter::IsClassAllowed

Source/Editor/ClassViewer/Public/VerseClassConstraintFilters.h, строка 26 · function

```
bool FVerseCastableClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

Возвращает результат FVerseClassProperty::StaticIsClassCastable с аргументами InClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает FVerseClassProperty::StaticIsClassCastable(InClass)
```

<a id="sym-1013785"></a>

## FVerseCastableClassFilter::IsUnloadedClassAllowed

Source/Editor/ClassViewer/Public/VerseClassConstraintFilters.h, строка 31 · function

```
bool FVerseCastableClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const class IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<class FClassViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–34

```
33 Возвращает false
```

<a id="sym-1013786"></a>

## FClothMeshPaintAdapterFactory::Construct

Source/Editor/ClothPainter/Private/ClothMeshAdapter.cpp, строка 33 · function

```
TSharedPtr<IMeshPaintGeometryAdapter> FClothMeshPaintAdapterFactory::Construct(UMeshComponent * InComponent,int32 InPaintingMeshLODIndex) const
```

AST · строки 33–48

```
35 Если (USkeletalMeshComponent* Component = Cast<USkeletalMeshComponent>(InComponent))
37   Если (Component->GetSkeletalMeshAsset() != nullptr)
39     Объявляет — TSharedRef<FClothMeshPaintAdapter> Result = MakeShareable(new FClothMeshPaintAdapter());
40     Если (Result->Construct(InComponent, InPaintingMeshLODIndex))
42       Возвращает Result
47 Возвращает nullptr
```

<a id="sym-1013787"></a>

## FClothMeshPaintAdapter::Construct

Source/Editor/ClothPainter/Private/ClothMeshAdapter.cpp, строка 50 · function

```
bool FClothMeshPaintAdapter::Construct(UMeshComponent * InComponent,int32 InPaintingClothLODIndex)
```

AST · строки 50–67

```
52 Записывает в SkeletalMeshComponent значение Cast<USkeletalMeshComponent>(InComponent)
53 Если (SkeletalMeshComponent != nullptr)
55   Если (SkeletalMeshComponent->GetSkeletalMeshAsset() != nullptr)
57     Записывает в ReferencedSkeletalMesh значение SkeletalMeshComponent->GetSkeletalMeshAsset()
58     Записывает в PaintingClothLODIndex значение InPaintingClothLODIndex
59     Записывает в PaintingClothMaskIndex значение INDEX_NONE
61     Объявляет — const bool bSuccess = Initialize();
62     Возвращает bSuccess
66 Возвращает false
```

<a id="sym-1013788"></a>

## FClothMeshPaintAdapter::Initialize

Source/Editor/ClothPainter/Private/ClothMeshAdapter.cpp, строка 69 · function

```
bool FClothMeshPaintAdapter::Initialize()
```

AST · строки 69–82

```
71 Вызывает check(ReferencedSkeletalMesh == SkeletalMeshComponent->GetSkeletalMeshAsset())
73 Объявляет — bool bHaveAsset = false;
74 Объявляет — bool bBaseInit = false;
76 Объявляет — UClothingAssetCommon* ClothingAsset = Cast<UClothingAssetCommon>(SelectedAsset);
78 Записывает в bHaveAsset значение ClothingAsset && ClothingAsset->LodData.IsValidIndex(PaintingClothLODIndex)
79 Записывает в bBaseInit значение FBaseMeshPaintGeometryAdapter::Initialize()
81 Возвращает bHaveAsset && bBaseInit
```

<a id="sym-1013789"></a>

## ClothSegmentTriangleIntersection

Source/Editor/ClothPainter/Private/ClothMeshAdapter.cpp, строка 84 · function

```
bool ClothSegmentTriangleIntersection(const FVector & StartPoint,const FVector & EndPoint,const FVector & A,const FVector & B,const FVector & C,FVector & OutIntersectPoint,FVector & OutTriangleNormal)
```

AST · строки 84–103

```
86 Объявляет — const FVector BA = A - B;
87 Объявляет — const FVector CB = B - C;
88 Объявляет — const FVector TriNormal = BA ^ CB;
90 Объявляет — bool bCollide = FMath::SegmentPlaneIntersection(StartPoint, EndPoint, FPlane(A, TriNormal), OutIntersectPoint);
91 Если (!bCollide)
93   Возвращает false
96 Объявляет — FVector BaryCentric = FMath::ComputeBaryCentric2D(OutIntersectPoint, A, B, C);
97 Если (BaryCentric.X > 0.0f && BaryCentric.Y > 0.0f && BaryCentric.Z > 0.0f)
99   Записывает в OutTriangleNormal значение TriNormal
100   Возвращает true
102 Возвращает false
```

<a id="sym-1013790"></a>

## FClothMeshPaintAdapter::LineTraceComponent

Source/Editor/ClothPainter/Private/ClothMeshAdapter.cpp, строка 104 · function

```
bool FClothMeshPaintAdapter::LineTraceComponent(struct FHitResult & OutHit,const FVector Start,const FVector End,const struct FCollisionQueryParams & Params) const
```

AST · строки 104–139

```
106 Объявляет — const int32 NumTriangles = MeshIndices.Num() / 3;
107 Объявляет — float MinDistance = FLT_MAX;
108 Объявляет — FVector Intersect;
109 Объявляет — FVector Normal;
111 Цикл — for (int32 TriangleIndex = 0; TriangleIndex < NumTriangles; ++TriangleIndex)
113   Объявляет — FVector IntersectPoint;
114   Объявляет — FVector HitNormal;
115   Объявляет — bool bHit = ClothSegmentTriangleIntersection(Start, End, MeshVertices[MeshIndices[(TriangleIndex * 3) + 0]], MeshVertices[MeshIndices[(TriangleIndex * 3) + 1]], MeshVertices[MeshIndices[(TriangleIndex * 3) + 2]], IntersectPoint, HitNormal);
117   Если (bHit)
119     Объявляет — const float Distance = (Start - IntersectPoint).SizeSquared();
120     Если (Distance < MinDistance)
122       Записывает в MinDistance значение Distance
123       Записывает в Intersect значение IntersectPoint
124       Записывает в Normal значение HitNormal
129 Если (MinDistance != FLT_MAX)
131   Записывает в OutHit.Component значение SkeletalMeshComponent
132   Записывает в OutHit.Normal значение Normal.GetSafeNormal()
133   Записывает в OutHit.Location значение Intersect
134   Записывает в OutHit.bBlockingHit значение true
135   Возвращает true
138 Возвращает false
```

<a id="sym-1013791"></a>

## FClothMeshPaintAdapter::QueryPaintableTextures

Source/Editor/ClothPainter/Private/ClothMeshAdapter.cpp, строка 141 · function

```
void FClothMeshPaintAdapter::QueryPaintableTextures(int32 MaterialIndex,int32 & OutDefaultIndex,TArray<struct FPaintableTexture> & InOutTextureList)
```

AST · строки 141–144

```
142 Пустое тело функции.
```

<a id="sym-1013792"></a>

## FClothMeshPaintAdapter::ApplyOrRemoveTextureOverride

Source/Editor/ClothPainter/Private/ClothMeshAdapter.cpp, строка 146 · function

```
void FClothMeshPaintAdapter::ApplyOrRemoveTextureOverride(UTexture * SourceTexture,UTexture * OverrideTexture) const
```

AST · строки 146–149

```
147 Пустое тело функции.
```

<a id="sym-1013793"></a>

## FClothMeshPaintAdapter::PreEdit

Source/Editor/ClothPainter/Private/ClothMeshAdapter.cpp, строка 151 · function

```
void FClothMeshPaintAdapter::PreEdit()
```

AST · строки 151–155

```
153 Вызывает ReferencedSkeletalMesh->Modify()
154 Вызывает SelectedAsset->Modify()
```

<a id="sym-1013794"></a>

## FClothMeshPaintAdapter::PostEdit

Source/Editor/ClothPainter/Private/ClothMeshAdapter.cpp, строка 157 · function

```
void FClothMeshPaintAdapter::PostEdit()
```

AST · строки 157–160

```
158 Пустое тело функции.
```

<a id="sym-1013795"></a>

## FClothMeshPaintAdapter::GetVertexColor

Source/Editor/ClothPainter/Private/ClothMeshAdapter.cpp, строка 162 · function

```
void FClothMeshPaintAdapter::GetVertexColor(int32 VertexIndex,FColor & OutColor,bool bInstance) const
```

AST · строки 162–165

```
164 Вызывает checkf(false, TEXT("Not supported, should not be vertex painting cloth"))
```

<a id="sym-1013796"></a>

## FClothMeshPaintAdapter::SetVertexColor

Source/Editor/ClothPainter/Private/ClothMeshAdapter.cpp, строка 167 · function

```
void FClothMeshPaintAdapter::SetVertexColor(int32 VertexIndex,FColor Color,bool bInstance)
```

AST · строки 167–170

```
169 Вызывает checkf(false, TEXT("Not supported, should not be vertex painting cloth"))
```

<a id="sym-1013797"></a>

## FClothMeshPaintAdapter::GetTextureCoordinate

Source/Editor/ClothPainter/Private/ClothMeshAdapter.cpp, строка 172 · function

```
void FClothMeshPaintAdapter::GetTextureCoordinate(int32 VertexIndex,int32 ChannelIndex,FVector2D & OutTextureCoordinate) const
```

AST · строки 172–175

```
174 Вызывает checkf(false, TEXT("Not supported"))
```

<a id="sym-1013798"></a>

## FClothMeshPaintAdapter::GetComponentToWorldMatrix

Source/Editor/ClothPainter/Private/ClothMeshAdapter.cpp, строка 177 · function

```
FMatrix FClothMeshPaintAdapter::GetComponentToWorldMatrix() const
```

AST · строки 177–180

```
179 Возвращает SkeletalMeshComponent->GetComponentToWorld().ToMatrixWithScale()
```

<a id="sym-1013799"></a>

## FClothMeshPaintAdapter::SphereIntersectVertices

Source/Editor/ClothPainter/Private/ClothMeshAdapter.cpp, строка 182 · function

```
TArray<FVector> FClothMeshPaintAdapter::SphereIntersectVertices(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing) const
```

AST · строки 182–208

```
185 Объявляет — const TArray<uint32> IntersectedTriangles = SphereIntersectTriangles(ComponentSpaceSquaredBrushRadius, ComponentSpaceBrushPosition, ComponentSpaceCameraPosition, bOnlyFrontFacing);
187 Объявляет — TSet<int32> InfluencedVertices;
188 Вызывает InfluencedVertices.Reserve(IntersectedTriangles.Num())
189 Перебор — for (int32 IntersectedTriangle : IntersectedTriangles)
191   Вызывает InfluencedVertices.Add(MeshIndices[IntersectedTriangle * 3 + 0])
192   Вызывает InfluencedVertices.Add(MeshIndices[IntersectedTriangle * 3 + 2])
193   Вызывает InfluencedVertices.Add(MeshIndices[IntersectedTriangle * 3 + 1])
196 Объявляет — TArray<FVector> InRangeVertices;
197 Вызывает InRangeVertices.Empty(MeshVertices.Num())
198 Перебор — for (int32 VertexIndex : InfluencedVertices)
200   Объявляет — const FVector& Vertex = MeshVertices[VertexIndex];
201   Если (FVector::DistSquared(ComponentSpaceBrushPosition, Vertex) <= ComponentSpaceSquaredBrushRadius)
203     Вызывает InRangeVertices.Add(Vertex)
207 Возвращает InRangeVertices
```

<a id="sym-1013800"></a>

## FClothMeshPaintAdapter::SetSelectedClothingAsset

Source/Editor/ClothPainter/Private/ClothMeshAdapter.cpp, строка 210 · function

```
void FClothMeshPaintAdapter::SetSelectedClothingAsset(const FGuid & InAssetGuid,int32 InAssetLod,int32 InMaskIndex)
```

AST · строки 210–243

```
212 Записывает в SelectedAsset значение nullptr
213 Если (InAssetGuid.IsValid() && ReferencedSkeletalMesh)
215   Перебор — for(UClothingAssetBase* Asset : ReferencedSkeletalMesh->GetMeshClothingAssets())
217     Если (const UClothingAssetCommon* const ConcreteAsset = Cast<const UClothingAssetCommon>(Asset))
219       Если (ConcreteAsset->GetAssetGuid() == InAssetGuid)
221         Если (ConcreteAsset->IsValidLod(InAssetLod))
223           Объявляет — const FClothLODDataCommon& LodData = ConcreteAsset->LodData[InAssetLod];
225           Если (LodData.PointWeightMaps.IsValidIndex(InMaskIndex))
227             Записывает в PaintingClothLODIndex значение InAssetLod
228             Записывает в PaintingClothMaskIndex значение InMaskIndex
229             Записывает в SelectedAsset значение Asset
233         Выходит из ближайшего цикла или switch — break;
239 Если (SelectedAsset)
241   Вызывает Initialize()
```

<a id="sym-1013801"></a>

## FClothMeshPaintAdapter::GetVertexNeighbors

Source/Editor/ClothPainter/Private/ClothMeshAdapter.cpp, строка 245 · function

```
const TArray<int32> * FClothMeshPaintAdapter::GetVertexNeighbors(int32 InVertexIndex) const
```

AST · строки 245–256

```
247 Перебор — for(const FClothAssetInfo& Info : AssetInfoMap)
249   Если (InVertexIndex >= Info.VertexStart && InVertexIndex < Info.VertexEnd)
251     Возвращает &Info.NeighborMap[InVertexIndex - Info.VertexStart]
255 Возвращает nullptr
```

<a id="sym-1013802"></a>

## FClothMeshPaintAdapter::InitializeVertexData

Source/Editor/ClothPainter/Private/ClothMeshAdapter.cpp, строка 258 · function

```
bool FClothMeshPaintAdapter::InitializeVertexData()
```

AST · строки 258–332

```
260 Объявляет — int32 VertexOffset = 0;
261 Объявляет — int32 IndexOffset = 0;
263 Вызывает AssetInfoMap.Empty()
265 Вызывает MeshVertices.Empty()
266 Вызывает MeshIndices.Empty()
268 Если (UClothingAssetCommon* const ConcreteAsset = Cast<UClothingAssetCommon>(SelectedAsset))
270   Если (const UDebugSkelMeshComponent* const DebugComponent = Cast<UDebugSkelMeshComponent>(SkeletalMeshComponent))
272     Если (DebugComponent->SkinnedSelectedClothingPositions.Num() > 0)
274       Если (ConcreteAsset->LodData.IsValidIndex(PaintingClothLODIndex))
276         Объявляет — const FClothLODDataCommon& LODData = ConcreteAsset->LodData[PaintingClothLODIndex];
277         Объявляет — const FClothPhysicalMeshData& MeshData = LODData.PhysicalMeshData;
279         Вызывает MeshVertices.Append(DebugComponent->SkinnedSelectedClothingPositions)
280         Вызывает MeshIndices.Append(MeshData.Indices)
282         Цикл — for(int32 Index = IndexOffset; Index < MeshIndices.Num(); ++Index)
284           Обновляет MeshIndices[Index] операцией += с VertexOffset
287         Объявляет — FClothAssetInfo Info;
288         Записывает в Info.IndexStart значение IndexOffset
289         Записывает в Info.VertexStart значение VertexOffset
291         Обновляет IndexOffset операцией += с MeshData.Indices.Num()
292         Обновляет VertexOffset операцией += с MeshData.Vertices.Num()
294         Записывает в Info.IndexEnd значение IndexOffset
295         Записывает в Info.VertexEnd значение VertexOffset
296         Записывает в Info.Asset значение ConcreteAsset
301         Вызывает Info.NeighborMap.AddDefaulted(Info.VertexEnd - Info.VertexStart)
304         Объявляет — const int32 NumTris = MeshIndices.Num() / 3;
305         Цикл — for(int32 TriIndex = 0; TriIndex < NumTris; ++TriIndex)
307           Объявляет — const int32 I0 = MeshIndices[TriIndex * 3];
308           Объявляет — const int32 I1 = MeshIndices[TriIndex * 3 + 1];
309           Объявляет — const int32 I2 = MeshIndices[TriIndex * 3 + 2];
311           Объявляет — TArray<int32>& I0Neighbors = Info.NeighborMap[I0];
312           Объявляет — TArray<int32>& I1Neighbors = Info.NeighborMap[I1];
313           Объявляет — TArray<int32>& I2Neighbors = Info.NeighborMap[I2];
315           Вызывает I0Neighbors.AddUnique(I1)
316           Вызывает I0Neighbors.AddUnique(I2)
318           Вызывает I1Neighbors.AddUnique(I0)
319           Вызывает I1Neighbors.AddUnique(I2)
321           Вызывает I2Neighbors.AddUnique(I0)
322           Вызывает I2Neighbors.AddUnique(I1)
325         Вызывает AssetInfoMap.Add(Info)
331 Возвращает true
```

<a id="sym-1013803"></a>

## FClothMeshPaintAdapter::GetCurrentMask

Source/Editor/ClothPainter/Private/ClothMeshAdapter.cpp, строка 334 · function

```
FPointWeightMap * FClothMeshPaintAdapter::GetCurrentMask() const
```

AST · строки 334–345

```
336 Если (HasValidSelection())
338   Если (UClothingAssetCommon* const ConcreteAsset = Cast<UClothingAssetCommon>(SelectedAsset))
340     Возвращает &ConcreteAsset->LodData[PaintingClothLODIndex].PointWeightMaps[PaintingClothMaskIndex]
344 Возвращает nullptr
```

<a id="sym-1013804"></a>

## FClothMeshPaintAdapter::HasValidSelection

Source/Editor/ClothPainter/Private/ClothMeshAdapter.cpp, строка 347 · function

```
bool FClothMeshPaintAdapter::HasValidSelection() const
```

AST · строки 347–360

```
349 Если (const UClothingAssetCommon* const ConcreteAsset = Cast<UClothingAssetCommon>(SelectedAsset))
352   Если (ConcreteAsset->LodData.IsValidIndex(PaintingClothLODIndex) && ConcreteAsset->LodData[PaintingClothLODIndex].PointWeightMaps.IsValidIndex(PaintingClothMaskIndex))
355     Возвращает true
359 Возвращает false
```

<a id="sym-1013805"></a>

## FClothMeshPaintAdapter::InitializeAdapterGlobals

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 46 · function

```
void FClothMeshPaintAdapter::InitializeAdapterGlobals()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1013806"></a>

## FClothMeshPaintAdapter::AddReferencedObjectsGlobals

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 47 · function

```
void FClothMeshPaintAdapter::AddReferencedObjectsGlobals(FReferenceCollector & Collector)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1013807"></a>

## FClothMeshPaintAdapter::CleanupGlobals

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 48 · function

```
void FClothMeshPaintAdapter::CleanupGlobals()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1013808"></a>

## FClothMeshPaintAdapter::Construct

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 50 · prototype

```
bool FClothMeshPaintAdapter::Construct(UMeshComponent * InComponent,int32 InPaintingMeshLODIndex)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013787)

<a id="sym-1013809"></a>

## FClothMeshPaintAdapter::Initialize

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 51 · prototype

```
bool FClothMeshPaintAdapter::Initialize()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013788)

<a id="sym-1013810"></a>

## FClothMeshPaintAdapter::OnAdded

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 52 · function

```
void FClothMeshPaintAdapter::OnAdded()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1013811"></a>

## FClothMeshPaintAdapter::OnRemoved

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 53 · function

```
void FClothMeshPaintAdapter::OnRemoved()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1013812"></a>

## FClothMeshPaintAdapter::IsValid

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 54 · function

```
bool FClothMeshPaintAdapter::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-1013813"></a>

## FClothMeshPaintAdapter::SupportsTexturePaint

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 56 · function

```
bool FClothMeshPaintAdapter::SupportsTexturePaint() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–56

```
56 Возвращает false
```

<a id="sym-1013814"></a>

## FClothMeshPaintAdapter::SupportsVertexPaint

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 57 · function

```
bool FClothMeshPaintAdapter::SupportsVertexPaint() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 57–57

```
57 Возвращает true
```

<a id="sym-1013815"></a>

## FClothMeshPaintAdapter::LineTraceComponent

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 59 · prototype

```
bool FClothMeshPaintAdapter::LineTraceComponent(struct FHitResult & OutHit,const FVector Start,const FVector End,const struct FCollisionQueryParams & Params) const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013790)

<a id="sym-1013816"></a>

## FClothMeshPaintAdapter::QueryPaintableTextures

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 60 · prototype

```
void FClothMeshPaintAdapter::QueryPaintableTextures(int32 MaterialIndex,int32 & OutDefaultIndex,TArray<struct FPaintableTexture> & InOutTextureList)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013791)

<a id="sym-1013817"></a>

## FClothMeshPaintAdapter::ApplyOrRemoveTextureOverride

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 61 · prototype

```
void FClothMeshPaintAdapter::ApplyOrRemoveTextureOverride(UTexture * SourceTexture,UTexture * OverrideTexture) const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013792)

<a id="sym-1013818"></a>

## FClothMeshPaintAdapter::AddReferencedObjects

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 62 · function

```
void FClothMeshPaintAdapter::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-1013819"></a>

## FClothMeshPaintAdapter::PreEdit

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 64 · prototype

```
void FClothMeshPaintAdapter::PreEdit()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013793)

<a id="sym-1013820"></a>

## FClothMeshPaintAdapter::PostEdit

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 65 · prototype

```
void FClothMeshPaintAdapter::PostEdit()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013794)

<a id="sym-1013821"></a>

## FClothMeshPaintAdapter::GetTextureCoordinate

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 67 · prototype

```
void FClothMeshPaintAdapter::GetTextureCoordinate(int32 VertexIndex,int32 ChannelIndex,FVector2D & OutTextureCoordinate) const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013797)

<a id="sym-1013822"></a>

## FClothMeshPaintAdapter::GetVertexColor

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 68 · prototype

```
void FClothMeshPaintAdapter::GetVertexColor(int32 VertexIndex,FColor & OutColor,bool bInstance=true) const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013795)

<a id="sym-1013823"></a>

## FClothMeshPaintAdapter::SetVertexColor

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 69 · prototype

```
void FClothMeshPaintAdapter::SetVertexColor(int32 VertexIndex,FColor Color,bool bInstance=true)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013796)

<a id="sym-1013824"></a>

## FClothMeshPaintAdapter::GetComponentToWorldMatrix

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 70 · prototype

```
FMatrix FClothMeshPaintAdapter::GetComponentToWorldMatrix() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013798)

<a id="sym-1013825"></a>

## FClothMeshPaintAdapter::SphereIntersectVertices

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 72 · prototype

```
TArray<FVector> FClothMeshPaintAdapter::SphereIntersectVertices(const float ComponentSpaceSquaredBrushRadius,const FVector & ComponentSpaceBrushPosition,const FVector & ComponentSpaceCameraPosition,const bool bOnlyFrontFacing) const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013799)

<a id="sym-1013826"></a>

## FClothMeshPaintAdapter::SetSelectedClothingAsset

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 75 · prototype

```
void FClothMeshPaintAdapter::SetSelectedClothingAsset(const FGuid & InAssetGuid,int32 InAssetLod,int32 InMaskIndex)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013800)

Комментарий исходника

```
Sets the represented clothing asset to the UClothingAssetBase retrieved from the AssetGUID
```

<a id="sym-1013827"></a>

## FClothMeshPaintAdapter::GetVertexNeighbors

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 78 · prototype

```
const TArray<int32> * FClothMeshPaintAdapter::GetVertexNeighbors(int32 InVertexIndex) const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013801)

Комментарий исходника

```
Gets a list of the neighbors of the specified vertex
```

<a id="sym-1013828"></a>

## FClothMeshPaintAdapter::GetCurrentMask

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 81 · prototype

```
FPointWeightMap * FClothMeshPaintAdapter::GetCurrentMask() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013803)

Комментарий исходника

```
Get the current mask we're editing
```

<a id="sym-1013829"></a>

## FClothMeshPaintAdapter::InitializeVertexData

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 86 · prototype

```
bool FClothMeshPaintAdapter::InitializeVertexData()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013802)

Комментарий исходника

```
Initialize adapter data ready for painting
```

<a id="sym-1013830"></a>

## FClothMeshPaintAdapter::HasValidSelection

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 89 · prototype

```
bool FClothMeshPaintAdapter::HasValidSelection() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013804)

Комментарий исходника

```
Whether or not our current asset/lod/mask selection has a valid paintable surface
```

<a id="sym-1013831"></a>

## FClothMeshPaintAdapterFactory::Construct

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 118 · prototype

```
TSharedPtr<IMeshPaintGeometryAdapter> FClothMeshPaintAdapterFactory::Construct(UMeshComponent * InComponent,int32 InPaintingMeshLODIndex) const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013786)

<a id="sym-1013832"></a>

## FClothMeshPaintAdapterFactory::InitializeAdapterGlobals

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 119 · function

```
void FClothMeshPaintAdapterFactory::InitializeAdapterGlobals()
```

Передаёт управление FClothMeshPaintAdapter::InitializeAdapterGlobals без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 119–119

```
119 Вызывает FClothMeshPaintAdapter::InitializeAdapterGlobals()
```

<a id="sym-1013833"></a>

## FClothMeshPaintAdapterFactory::AddReferencedObjectsGlobals

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 120 · function

```
void FClothMeshPaintAdapterFactory::AddReferencedObjectsGlobals(FReferenceCollector & Collector)
```

Передаёт управление FClothMeshPaintAdapter::AddReferencedObjectsGlobals с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 120–120

```
120 Вызывает FClothMeshPaintAdapter::AddReferencedObjectsGlobals(Collector)
```

<a id="sym-1013834"></a>

## FClothMeshPaintAdapterFactory::CleanupGlobals

Source/Editor/ClothPainter/Private/ClothMeshAdapter.h, строка 121 · function

```
void FClothMeshPaintAdapterFactory::CleanupGlobals()
```

Передаёт управление FClothMeshPaintAdapter::CleanupGlobals без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 121–121

```
121 Вызывает FClothMeshPaintAdapter::CleanupGlobals()
```

<a id="sym-1013835"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Editor/ClothPainter/Private/ClothPaintSettings.h, строка 12 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnClothingAssetSelectionChangedMulticaster,UClothingAssetCommon *,int32,int32)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnClothingAssetSelectionChangedMulticaster,UClothingAssetCommon *,int32,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1013836"></a>

## UClothPainterSettings::UClothPainterSettings

Source/Editor/ClothPainter/Private/ClothPaintSettings.h, строка 33 · function

```
UClothPainterSettings::UClothPainterSettings()
```

AST · строки 33–43

```
34 Инициализирует — : UMeshPaintSettings() , ViewMin(0.0f) , ViewMax(100.0f) , bAutoViewRange(false) , AutoCalculatedViewMin(0.0f) , AutoCalculatedViewMax(0.0f) , bFlipNormal(false) , bCullBackface(false) , Opacity(1.f)
43 Пустое тело функции.
```

<a id="sym-1013837"></a>

## UClothPainterSettings::GetViewMin

Source/Editor/ClothPainter/Private/ClothPaintSettings.h, строка 45 · function

```
float UClothPainterSettings::GetViewMin()
```

AST · строки 45–52

```
47 Объявляет — float TempViewMin = bAutoViewRange ? AutoCalculatedViewMin : ViewMin;
51 Возвращает FMath::Clamp(TempViewMin, SMALL_NUMBER, MAX_flt)
```

<a id="sym-1013838"></a>

## UClothPainterSettings::GetViewMax

Source/Editor/ClothPainter/Private/ClothPaintSettings.h, строка 54 · function

```
float UClothPainterSettings::GetViewMax()
```

Выбирает возвращаемое выражение по условию bAutoViewRange. При истинном условии вычисляется AutoCalculatedViewMax, при ложном — ViewMax.

AST · строки 54–57

```
56 Возвращает bAutoViewRange ? AutoCalculatedViewMax : ViewMax
```

<a id="sym-1013839"></a>

## FClothPaintSettingsCustomization::FClothPaintSettingsCustomization

Source/Editor/ClothPainter/Private/ClothPaintSettingsCustomization.cpp, строка 41 · function

```
FClothPaintSettingsCustomization::FClothPaintSettingsCustomization(FClothPainter * InPainter)
```

AST · строки 41–45

```
42 Инициализирует — : Painter(InPainter)
43 Пустое тело функции.
```

<a id="sym-1013840"></a>

## FClothPaintSettingsCustomization::~FClothPaintSettingsCustomization

Source/Editor/ClothPainter/Private/ClothPaintSettingsCustomization.cpp, строка 47 · function

```
FClothPaintSettingsCustomization::~FClothPaintSettingsCustomization()
```

AST · строки 47–50

```
48 Пустое тело функции.
```

<a id="sym-1013841"></a>

## FClothPaintSettingsCustomization::MakeInstance

Source/Editor/ClothPainter/Private/ClothPaintSettingsCustomization.cpp, строка 52 · function

```
TSharedRef<IDetailCustomization> FClothPaintSettingsCustomization::MakeInstance(FClothPainter * InPainter)
```

AST · строки 52–55

```
54 Возвращает MakeShareable(new FClothPaintSettingsCustomization(InPainter))
```

<a id="sym-1013842"></a>

## FClothPaintSettingsCustomization::CustomizeDetails

Source/Editor/ClothPainter/Private/ClothPaintSettingsCustomization.cpp, строка 57 · function

```
void FClothPaintSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 57–107

```
59 Объявляет — TArray<TWeakObjectPtr<UObject>> CustomizedObjects;
60 Вызывает DetailBuilder.GetObjectsBeingCustomized(CustomizedObjects)
62 Объявляет — UClothPainterSettings* PainterSettings = nullptr;
63 Перебор — for(TWeakObjectPtr<UObject>& WeakObj : CustomizedObjects)
65   Если (UObject* CustomizedObject = WeakObj.Get())
67     Если (UClothPainterSettings* Settings = Cast<UClothPainterSettings>(CustomizedObject))
69       Записывает в PainterSettings значение Settings
74 Объявляет — const FName ClothCategory = "ClothPainting";
75 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(ClothCategory);
78 Объявляет — FText ToolText = LOCTEXT("ToolSelectionRow", "Tool");
79 Объявляет — FDetailWidgetRow& ToolSelectionRow = CategoryBuilder.AddCustomRow(ToolText);
81 Операция — ToolSelectionRow.NameContent() [ SNew(STextBlock) .Text(ToolText) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
88 Операция — ToolSelectionRow.ValueContent() [ SNew(SComboBox<TSharedPtr<FClothPaintToolBase>>) .OptionsSource(&Painter->Tools) .OnGenerateWidget(this, &FClothPaintSettingsCustomization::OnGenerateToolComboRow) .OnSelectionChanged(this, &FClothPaintSettingsCustomization::OnHandleToolSelection, &DetailBuilder) [ SNew(STextBlock) .Text(this, &FClothPaintSettingsCustomization::GetToolComboText) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
101 Объявляет — TSharedRef<IPropertyHandle> AutoRangeProperty = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UClothPainterSettings, bAutoViewRange), UClothPainterSettings::StaticClass());
103 Если (AutoRangeProperty->IsValidHandle())
105   Вызывает AutoRangeProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FClothPaintSettingsCustomization::OnAutoRangeFlagChanged))
```

<a id="sym-1013843"></a>

## FClothPaintSettingsCustomization::OnGenerateToolComboRow

Source/Editor/ClothPainter/Private/ClothPaintSettingsCustomization.cpp, строка 109 · function

```
TSharedRef<SWidget> FClothPaintSettingsCustomization::OnGenerateToolComboRow(TSharedPtr<FClothPaintToolBase> InItem)
```

AST · строки 109–119

```
111 Объявляет — FText RowText = LOCTEXT("ToolComboRow_Error", "Invalid");
113 Если (InItem.IsValid())
115   Записывает в RowText значение InItem->GetDisplayName()
118 Возвращает SNew(STextBlock).Text(RowText)
```

<a id="sym-1013844"></a>

## FClothPaintSettingsCustomization::OnHandleToolSelection

Source/Editor/ClothPainter/Private/ClothPaintSettingsCustomization.cpp, строка 121 · function

```
void FClothPaintSettingsCustomization::OnHandleToolSelection(TSharedPtr<FClothPaintToolBase> InItem,ESelectInfo::Type InSelectInfo,IDetailLayoutBuilder * DetailBuider)
```

AST · строки 121–129

```
123 Если (InItem.IsValid() && Painter && Painter->SelectedTool != InItem)
126   Вызывает Painter->SetTool(InItem)
127   Вызывает Painter->Refresh()
```

<a id="sym-1013845"></a>

## FClothPaintSettingsCustomization::GetToolComboText

Source/Editor/ClothPainter/Private/ClothPaintSettingsCustomization.cpp, строка 131 · function

```
FText FClothPaintSettingsCustomization::GetToolComboText() const
```

AST · строки 131–139

```
133 Если (Painter && Painter->SelectedTool.IsValid())
135   Возвращает Painter->SelectedTool->GetDisplayName()
138 Возвращает LOCTEXT("ToolComboRow_Error", "Invalid")
```

<a id="sym-1013846"></a>

## FClothPaintSettingsCustomization::OnAutoRangeFlagChanged

Source/Editor/ClothPainter/Private/ClothPaintSettingsCustomization.cpp, строка 141 · function

```
void FClothPaintSettingsCustomization::OnAutoRangeFlagChanged()
```

Передаёт управление Painter->RecalculateAutoViewRange без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает Painter->RecalculateAutoViewRange()
```

<a id="sym-1013847"></a>

## FClothPaintBrushSettingsCustomization::MakeInstance

Source/Editor/ClothPainter/Private/ClothPaintSettingsCustomization.cpp, строка 148 · function

```
TSharedRef<IDetailCustomization> FClothPaintBrushSettingsCustomization::MakeInstance()
```

AST · строки 148–151

```
150 Возвращает MakeShareable(new FClothPaintBrushSettingsCustomization())
```

<a id="sym-1013848"></a>

## FClothPaintBrushSettingsCustomization::CustomizeDetails

Source/Editor/ClothPainter/Private/ClothPaintSettingsCustomization.cpp, строка 153 · function

```
void FClothPaintBrushSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 153–158

```
155 Объявляет — TSharedRef<IPropertyHandle> ColorViewProp = DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UPaintBrushSettings, ColorViewMode));
157 Вызывает ColorViewProp->MarkHiddenByCustomization()
```

<a id="sym-1013849"></a>

## FClothPaintSettingsCustomization::FClothPaintSettingsCustomization

Source/Editor/ClothPainter/Private/ClothPaintSettingsCustomization.h, строка 19 · prototype

```
FClothPaintSettingsCustomization::FClothPaintSettingsCustomization()
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1013850"></a>

## FClothPaintSettingsCustomization::FClothPaintSettingsCustomization

Source/Editor/ClothPainter/Private/ClothPaintSettingsCustomization.h, строка 20 · prototype

```
FClothPaintSettingsCustomization::FClothPaintSettingsCustomization(FClothPainter * InPainter)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013839)

<a id="sym-1013851"></a>

## FClothPaintSettingsCustomization::~FClothPaintSettingsCustomization

Source/Editor/ClothPainter/Private/ClothPaintSettingsCustomization.h, строка 22 · prototype

```
FClothPaintSettingsCustomization::~FClothPaintSettingsCustomization()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013840)

<a id="sym-1013852"></a>

## FClothPaintSettingsCustomization::MakeInstance

Source/Editor/ClothPainter/Private/ClothPaintSettingsCustomization.h, строка 24 · prototype

```
TSharedRef<IDetailCustomization> FClothPaintSettingsCustomization::MakeInstance(FClothPainter * InPainter)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013841)

<a id="sym-1013853"></a>

## FClothPaintSettingsCustomization::CustomizeDetails

Source/Editor/ClothPainter/Private/ClothPaintSettingsCustomization.h, строка 27 · prototype

```
void FClothPaintSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013842)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1013854"></a>

## FClothPaintSettingsCustomization::OnGenerateToolComboRow

Source/Editor/ClothPainter/Private/ClothPaintSettingsCustomization.h, строка 32 · prototype

```
TSharedRef<SWidget> FClothPaintSettingsCustomization::OnGenerateToolComboRow(TSharedPtr<FClothPaintToolBase> InItem)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013843)

Комментарий исходника

```
Handlers for SCombobox, generation of row widgets, combo text and handling selection change
```

<a id="sym-1013855"></a>

## FClothPaintSettingsCustomization::OnHandleToolSelection

Source/Editor/ClothPainter/Private/ClothPaintSettingsCustomization.h, строка 33 · prototype

```
void FClothPaintSettingsCustomization::OnHandleToolSelection(TSharedPtr<FClothPaintToolBase> InItem,ESelectInfo::Type InSelectInfo,IDetailLayoutBuilder * DetailBuider)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013844)

<a id="sym-1013856"></a>

## FClothPaintSettingsCustomization::GetToolComboText

Source/Editor/ClothPainter/Private/ClothPaintSettingsCustomization.h, строка 34 · prototype

```
FText FClothPaintSettingsCustomization::GetToolComboText() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013845)

<a id="sym-1013857"></a>

## FClothPaintSettingsCustomization::OnAutoRangeFlagChanged

Source/Editor/ClothPainter/Private/ClothPaintSettingsCustomization.h, строка 37 · prototype

```
void FClothPaintSettingsCustomization::OnAutoRangeFlagChanged()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013846)

Комментарий исходника

```
Callback to calculate auto view range values
```

<a id="sym-1013858"></a>

## FClothPaintBrushSettingsCustomization::MakeInstance

Source/Editor/ClothPainter/Private/ClothPaintSettingsCustomization.h, строка 48 · prototype

```
TSharedRef<IDetailCustomization> FClothPaintBrushSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013847)

<a id="sym-1013859"></a>

## FClothPaintBrushSettingsCustomization::CustomizeDetails

Source/Editor/ClothPainter/Private/ClothPaintSettingsCustomization.h, строка 51 · prototype

```
void FClothPaintBrushSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013848)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-1013860"></a>

## FClothPaintToolBase::FClothPaintToolBase

Source/Editor/ClothPainter/Private/ClothPaintToolBase.h, строка 18 · prototype

```
FClothPaintToolBase::FClothPaintToolBase()
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1013861"></a>

## FClothPaintToolBase::FClothPaintToolBase

Source/Editor/ClothPainter/Private/ClothPaintToolBase.h, строка 19 · prototype

```
FClothPaintToolBase::FClothPaintToolBase(const FClothPaintToolBase & Other)
```

Явное объявление · строки 19–19

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1013862"></a>

## FClothPaintToolBase::FClothPaintToolBase

Source/Editor/ClothPainter/Private/ClothPaintToolBase.h, строка 21 · function

```
FClothPaintToolBase::FClothPaintToolBase(TWeakPtr<FClothPainter> InPainter)
```

AST · строки 21–23

```
22 Инициализирует — : Painter(InPainter)
23 Пустое тело функции.
```

<a id="sym-1013863"></a>

## FClothPaintToolBase::~FClothPaintToolBase

Source/Editor/ClothPainter/Private/ClothPaintToolBase.h, строка 25 · prototype

```
FClothPaintToolBase::~FClothPaintToolBase()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1013864"></a>

## FClothPaintToolBase::GetPaintAction

Source/Editor/ClothPainter/Private/ClothPaintToolBase.h, строка 28 · function

```
FPerVertexPaintAction FClothPaintToolBase::GetPaintAction(const FMeshPaintParameters & InPaintParams,UClothPainterSettings * InPainterSettings)
```

Возвращает результат FPerVertexPaintAction без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает FPerVertexPaintAction()
```

<a id="sym-1013865"></a>

## FClothPaintToolBase::InputKey

Source/Editor/ClothPainter/Private/ClothPaintToolBase.h, строка 31 · function

```
bool FClothPaintToolBase::InputKey(IMeshPaintGeometryAdapter * Adapter,FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-1013866"></a>

## FClothPaintToolBase::ShouldRenderInteractors

Source/Editor/ClothPainter/Private/ClothPaintToolBase.h, строка 34 · function

```
bool FClothPaintToolBase::ShouldRenderInteractors() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 34–34

```
34 Возвращает true
```

<a id="sym-1013867"></a>

## FClothPaintToolBase::GetDisplayName

Source/Editor/ClothPainter/Private/ClothPaintToolBase.h, строка 37 · prototype

```
FText FClothPaintToolBase::GetDisplayName() const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1013868"></a>

## FClothPaintToolBase::IsPerVertex

Source/Editor/ClothPainter/Private/ClothPaintToolBase.h, строка 40 · function

```
bool FClothPaintToolBase::IsPerVertex() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-1013869"></a>

## FClothPaintToolBase::Render

Source/Editor/ClothPainter/Private/ClothPaintToolBase.h, строка 43 · function

```
void FClothPaintToolBase::Render(USkeletalMeshComponent * InComponent,IMeshPaintGeometryAdapter * InAdapter,const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1013870"></a>

## FClothPaintToolBase::Activate

Source/Editor/ClothPainter/Private/ClothPaintToolBase.h, строка 46 · function

```
void FClothPaintToolBase::Activate(TWeakPtr<FUICommandList> InCommands)
```

Границы Ctags · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1013871"></a>

## FClothPaintToolBase::Deactivate

Source/Editor/ClothPainter/Private/ClothPaintToolBase.h, строка 49 · function

```
void FClothPaintToolBase::Deactivate(TWeakPtr<FUICommandList> InCommands)
```

Границы Ctags · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1013872"></a>

## FClothPaintToolBase::OnMeshChanged

Source/Editor/ClothPainter/Private/ClothPaintToolBase.h, строка 52 · function

```
void FClothPaintToolBase::OnMeshChanged()
```

Границы Ctags · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1013873"></a>

## FClothPaintToolBase::HasValueRange

Source/Editor/ClothPainter/Private/ClothPaintToolBase.h, строка 55 · function

```
bool FClothPaintToolBase::HasValueRange()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–55

```
55 Возвращает false
```

<a id="sym-1013874"></a>

## FClothPaintToolBase::GetValueRange

Source/Editor/ClothPainter/Private/ClothPaintToolBase.h, строка 58 · function

```
void FClothPaintToolBase::GetValueRange(float & OutRangeMin,float & OutRangeMax)
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1013875"></a>

## FClothPaintToolBase::GetSettingsObject

Source/Editor/ClothPainter/Private/ClothPaintToolBase.h, строка 65 · function

```
UObject * FClothPaintToolBase::GetSettingsObject()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 65–65

```
65 Возвращает nullptr
```

<a id="sym-1013876"></a>

## FClothPaintToolBase::RegisterSettingsObjectCustomizations

Source/Editor/ClothPainter/Private/ClothPaintToolBase.h, строка 68 · function

```
void FClothPaintToolBase::RegisterSettingsObjectCustomizations(IDetailsView * InDetailsView)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-1013877"></a>

## ClothPaintToolCommands::RegisterClothPaintToolCommands

Source/Editor/ClothPainter/Private/ClothPaintToolCommands.cpp, строка 11 · function

```
void ClothPaintToolCommands::RegisterClothPaintToolCommands()
```

Передаёт управление FClothPaintToolCommands_Gradient::Register без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 11–14

```
13 Вызывает FClothPaintToolCommands_Gradient::Register()
```

<a id="sym-1013878"></a>

## FClothPaintToolCommands_Gradient::RegisterCommands

Source/Editor/ClothPainter/Private/ClothPaintToolCommands.cpp, строка 16 · function

```
void FClothPaintToolCommands_Gradient::RegisterCommands()
```

AST · строки 16–19

```
18 Вызывает UI_COMMAND(ApplyGradient, "Apply gradient", "Apply the gradient when the clothing paint gradient tool is active.", EUserInterfaceActionType::Button, FInputChord(EKeys::Enter))
```

<a id="sym-1013879"></a>

## FClothPaintToolCommands_Gradient::Get

Source/Editor/ClothPainter/Private/ClothPaintToolCommands.cpp, строка 21 · function

```
const FClothPaintToolCommands_Gradient & FClothPaintToolCommands_Gradient::Get()
```

Границы Ctags · строки 21–24

```
23 Возвращает TCommands<FClothPaintToolCommands_Gradient>::Get()
```

<a id="sym-1013880"></a>

## ClothPaintToolCommands::RegisterClothPaintToolCommands

Source/Editor/ClothPainter/Private/ClothPaintToolCommands.h, строка 17 · prototype

```
void ClothPaintToolCommands::RegisterClothPaintToolCommands()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013877)

<a id="sym-1013881"></a>

## FClothPaintToolCommands_Gradient::FClothPaintToolCommands_Gradient

Source/Editor/ClothPainter/Private/ClothPaintToolCommands.h, строка 24 · function

```
FClothPaintToolCommands_Gradient::FClothPaintToolCommands_Gradient()
```

AST · строки 24–28

```
25 Инициализирует — : TCommands<FClothPaintToolCommands_Gradient>(TEXT("ClothPainter"), NSLOCTEXT("Contexts", "ClothFillTool", "Cloth Painter - Fill Tool"), NAME_None, FAppStyle::GetAppStyleSetName())
26 Пустое тело функции.
```

<a id="sym-1013882"></a>

## FClothPaintToolCommands_Gradient::RegisterCommands

Source/Editor/ClothPainter/Private/ClothPaintToolCommands.h, строка 30 · prototype

```
void FClothPaintToolCommands_Gradient::RegisterCommands()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013878)

<a id="sym-1013883"></a>

## FClothPaintToolCommands_Gradient::Get

Source/Editor/ClothPainter/Private/ClothPaintToolCommands.h, строка 31 · prototype

```
const FClothPaintToolCommands_Gradient & FClothPaintToolCommands_Gradient::Get()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013879)

<a id="sym-1013884"></a>

## FClothPaintTool_Brush::~FClothPaintTool_Brush

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 61 · function

```
FClothPaintTool_Brush::~FClothPaintTool_Brush()
```

AST · строки 61–67

```
63 Если (Settings)
65   Вызывает Settings->RemoveFromRoot()
```

<a id="sym-1013885"></a>

## FClothPaintTool_Brush::GetDisplayName

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 69 · function

```
FText FClothPaintTool_Brush::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ToolName_Brush", "Brush". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает LOCTEXT("ToolName_Brush", "Brush")
```

<a id="sym-1013886"></a>

## FClothPaintTool_Brush::GetPaintAction

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 74 · function

```
FPerVertexPaintAction FClothPaintTool_Brush::GetPaintAction(const FMeshPaintParameters & InPaintParams,UClothPainterSettings * InPainterSettings)
```

Возвращает результат FPerVertexPaintAction::CreateRaw с аргументами this, &FClothPaintTool_Brush::PaintAction, InPaintParams.InverseBrushToWorldMatrix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает FPerVertexPaintAction::CreateRaw(this, &FClothPaintTool_Brush::PaintAction, InPaintParams.InverseBrushToWorldMatrix)
```

<a id="sym-1013887"></a>

## FClothPaintTool_Brush::GetSettingsObject

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 79 · function

```
UObject * FClothPaintTool_Brush::GetSettingsObject()
```

AST · строки 79–88

```
81 Если (!Settings)
83   Записывает в Settings значение DuplicateObject<UClothPaintTool_BrushSettings>(GetMutableDefault<UClothPaintTool_BrushSettings>(), GetTransientPackage())
84   Вызывает Settings->AddToRoot()
87 Возвращает Settings
```

<a id="sym-1013888"></a>

## FClothPaintTool_Brush::HasValueRange

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 90 · function

```
bool FClothPaintTool_Brush::HasValueRange()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 90–93

```
92 Возвращает true
```

<a id="sym-1013889"></a>

## FClothPaintTool_Brush::GetValueRange

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 95 · function

```
void FClothPaintTool_Brush::GetValueRange(float & OutRangeMin,float & OutRangeMax)
```

AST · строки 95–99

```
97 Записывает в OutRangeMin значение Settings->PaintValue
98 Записывает в OutRangeMax значение OutRangeMin
```

<a id="sym-1013890"></a>

## FClothPaintTool_Brush::PaintAction

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 101 · function

```
void FClothPaintTool_Brush::PaintAction(FPerVertexPaintActionArgs & InArgs,int32 VertexIndex,FMatrix InverseBrushMatrix)
```

AST · строки 101–122

```
103 Объявляет — FClothMeshPaintAdapter* ClothAdapter = (FClothMeshPaintAdapter*)InArgs.Adapter;
104 Если (ClothAdapter)
106   Объявляет — TSharedPtr<FClothPainter> SharedPainter = Painter.Pin();
107   Если (SharedPainter.IsValid())
109     Объявляет — UPaintBrushSettings* BrushSettings = SharedPainter->GetBrushSettings();
110     Объявляет — UClothPainterSettings* PaintSettings = Cast<UClothPainterSettings>(SharedPainter->GetPainterSettings());
112     Объявляет — FVector Position;
113     Вызывает ClothAdapter->GetVertexPosition(VertexIndex, Position)
114     Записывает в Position значение ClothAdapter->GetComponentToWorldMatrix().TransformPosition(Position)
116     Объявляет — float Value = SharedPainter->GetPropertyValue(VertexIndex);
117     Объявляет — const float BrushRadius = BrushSettings->GetBrushRadius();
118     Вызывает MeshPaintHelpers::ApplyBrushToVertex(Position, InverseBrushMatrix, BrushRadius, BrushSettings->BrushFalloffAmount, BrushSettings->BrushStrength, Settings->PaintValue, Value)
119     Вызывает SharedPainter->SetPropertyValue(VertexIndex, Value)
```

<a id="sym-1013891"></a>

## FClothPaintTool_Gradient::~FClothPaintTool_Gradient

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 124 · function

```
FClothPaintTool_Gradient::~FClothPaintTool_Gradient()
```

AST · строки 124–130

```
126 Если (Settings)
128   Вызывает Settings->RemoveFromRoot()
```

<a id="sym-1013892"></a>

## FClothPaintTool_Gradient::GetDisplayName

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 132 · function

```
FText FClothPaintTool_Gradient::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ToolName_Gradient", "Gradient". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает LOCTEXT("ToolName_Gradient", "Gradient")
```

<a id="sym-1013893"></a>

## FClothPaintTool_Gradient::InputKey

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 137 · function

```
bool FClothPaintTool_Gradient::InputKey(IMeshPaintGeometryAdapter * Adapter,FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

AST · строки 137–156

```
139 Объявляет — bool bHandled = false;
141 Если (InKey == EKeys::LeftControl || InKey == EKeys::RightControl)
143   Если (InEvent == IE_Pressed)
145     Записывает в bSelectingBeginPoints значение false
146     Записывает в bHandled значение true
148   Иначе
148     Если (InEvent == IE_Released)
150       Записывает в bSelectingBeginPoints значение true
151       Записывает в bHandled значение true
155 Возвращает bHandled
```

<a id="sym-1013894"></a>

## FClothPaintTool_Gradient::GetPaintAction

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 158 · function

```
FPerVertexPaintAction FClothPaintTool_Gradient::GetPaintAction(const FMeshPaintParameters & InPaintParams,UClothPainterSettings * InPainterSettings)
```

Возвращает результат FPerVertexPaintAction::CreateRaw с аргументами this, &FClothPaintTool_Gradient::PaintAction, InPaintParams.InverseBrushToWorldMatrix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает FPerVertexPaintAction::CreateRaw(this, &FClothPaintTool_Gradient::PaintAction, InPaintParams.InverseBrushToWorldMatrix)
```

<a id="sym-1013895"></a>

## FClothPaintTool_Gradient::IsPerVertex

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 163 · function

```
bool FClothPaintTool_Gradient::IsPerVertex() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 163–166

```
165 Возвращает false
```

<a id="sym-1013896"></a>

## FClothPaintTool_Gradient::Render

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 168 · function

```
void FClothPaintTool_Gradient::Render(USkeletalMeshComponent * InComponent,IMeshPaintGeometryAdapter * InAdapter,const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 168–238

```
170 Объявляет — TSharedPtr<FClothPainter> SharedPainter = Painter.Pin();
172 Если (!SharedPainter.IsValid())
174   Завершает вызов без значения
177 Объявляет — const float VertexPointSize = GetDefault<UMeshPaintSettings>()->VertexPreviewSize;
178 Объявляет — const UClothPainterSettings* PaintSettings = CastChecked<UClothPainterSettings>(SharedPainter->GetPainterSettings());
179 Объявляет — const UPaintBrushSettings* BrushSettings = SharedPainter->GetBrushSettings();
181 Объявляет — TArray<MeshPaintHelpers::FPaintRay> PaintRays;
182 Вызывает MeshPaintHelpers::RetrieveViewportPaintRays(View, Viewport, PDI, PaintRays)
184 Объявляет — const FMatrix ComponentToWorldMatrix = InComponent->GetComponentTransform().ToMatrixWithScale();
186 Перебор — for (const int32& Index : GradientStartIndices)
188   Объявляет — FVector Vertex;
189   Вызывает InAdapter->GetVertexPosition(Index, Vertex)
191   Объявляет — const FVector WorldPositionVertex = ComponentToWorldMatrix.TransformPosition(Vertex);
192   Вызывает PDI->DrawPoint(WorldPositionVertex, FLinearColor::Green, VertexPointSize, SDPG_World)
195 Перебор — for (const int32& Index : GradientEndIndices)
197   Объявляет — FVector Vertex;
198   Вызывает InAdapter->GetVertexPosition(Index, Vertex)
200   Объявляет — const FVector WorldPositionVertex = ComponentToWorldMatrix.TransformPosition(Vertex);
201   Вызывает PDI->DrawPoint(WorldPositionVertex, FLinearColor::Red, VertexPointSize, SDPG_World)
205 Перебор — for (const MeshPaintHelpers::FPaintRay& PaintRay : PaintRays)
207   Объявляет — const FHitResult& HitResult = SharedPainter->GetHitResult(PaintRay.RayStart, PaintRay.RayDirection);
208   Если (HitResult.Component == InComponent)
210     Объявляет — const FVector ComponentSpaceCameraPosition(ComponentToWorldMatrix.InverseTransformPosition(PaintRay.CameraLocation));
211     Объявляет — const FVector ComponentSpaceBrushPosition(ComponentToWorldMatrix.InverseTransformPosition(HitResult.Location));
212     Объявляет — const float ComponentSpaceBrushRadius = ComponentToWorldMatrix.InverseTransformVector(FVector(Settings->bUseRegularBrush ? BrushSettings->GetBrushRadius() : 2.0f, 0.0f, 0.0f)).Size();
213     Объявляет — const float ComponentSpaceSquaredBrushRadius = ComponentSpaceBrushRadius * ComponentSpaceBrushRadius;
216     Объявляет — TArray<FVector> InRangeVertices = InAdapter->SphereIntersectVertices(ComponentSpaceSquaredBrushRadius, ComponentSpaceBrushPosition, ComponentSpaceCameraPosition, BrushSettings->bOnlyFrontFacingTriangles);
217     Вызывает InRangeVertices.Sort([=](const FVector& PointOne, const FVector& PointTwo) { return (PointOne - ComponentSpaceBrushPosition).SizeSquared() < (PointTwo - ComponentSpaceBrushPosition).SizeSquared(); })
223     Если (InRangeVertices.Num())
225       Если (!Settings->bUseRegularBrush)
227         Вызывает InRangeVertices.SetNum(1)
230       Перебор — for (const FVector& Vertex : InRangeVertices)
232         Объявляет — const FVector WorldPositionVertex = ComponentToWorldMatrix.TransformPosition(Vertex);
233         Вызывает PDI->DrawPoint(WorldPositionVertex, bSelectingBeginPoints ? FLinearColor::Green : FLinearColor::Red, VertexPointSize, SDPG_Foreground)
```

<a id="sym-1013897"></a>

## FClothPaintTool_Gradient::Render::__anonfb33e7f90102

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 218 · function

```
FClothPaintTool_Gradient::Render::__anonfb33e7f90102(const FVector& PointOne, const FVector& PointTwo)
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [=]
219 Возвращает (PointOne - ComponentSpaceBrushPosition).SizeSquared() < (PointTwo - ComponentSpaceBrushPosition).SizeSquared()
```

<a id="sym-1013898"></a>

## FClothPaintTool_Gradient::ShouldRenderInteractors

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 240 · function

```
bool FClothPaintTool_Gradient::ShouldRenderInteractors() const
```

AST · строки 240–243

```
242 Возвращает Settings->bUseRegularBrush
```

<a id="sym-1013899"></a>

## FClothPaintTool_Gradient::GetSettingsObject

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 245 · function

```
UObject * FClothPaintTool_Gradient::GetSettingsObject()
```

AST · строки 245–254

```
247 Если (!Settings)
249   Записывает в Settings значение DuplicateObject<UClothPaintTool_GradientSettings>(GetMutableDefault<UClothPaintTool_GradientSettings>(), GetTransientPackage())
250   Вызывает Settings->AddToRoot()
253 Возвращает Settings
```

<a id="sym-1013900"></a>

## FClothPaintTool_Gradient::Activate

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 256 · function

```
void FClothPaintTool_Gradient::Activate(TWeakPtr<FUICommandList> InCommands)
```

AST · строки 256–271

```
258 Вызывает GradientStartIndices.Empty()
259 Вызывает GradientEndIndices.Empty()
261 Объявляет — TSharedPtr<FUICommandList> SharedCommands = InCommands.Pin();
262 Если (SharedCommands.IsValid())
264   Объявляет — const FClothPaintToolCommands_Gradient& Commands = FClothPaintToolCommands_Gradient::Get();
266   Вызывает SharedCommands->MapAction(Commands.ApplyGradient, FExecuteAction::CreateRaw(this, &FClothPaintTool_Gradient::ApplyGradient), FCanExecuteAction::CreateRaw(this, &FClothPaintTool_Gradient::CanApplyGradient) )
```

<a id="sym-1013901"></a>

## FClothPaintTool_Gradient::Deactivate

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 273 · function

```
void FClothPaintTool_Gradient::Deactivate(TWeakPtr<FUICommandList> InCommands)
```

AST · строки 273–282

```
275 Объявляет — TSharedPtr<FUICommandList> SharedCommands = InCommands.Pin();
276 Если (SharedCommands.IsValid())
278   Объявляет — const FClothPaintToolCommands_Gradient& Commands = FClothPaintToolCommands_Gradient::Get();
280   Вызывает SharedCommands->UnmapAction(Commands.ApplyGradient)
```

<a id="sym-1013902"></a>

## FClothPaintTool_Gradient::OnMeshChanged

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 284 · function

```
void FClothPaintTool_Gradient::OnMeshChanged()
```

AST · строки 284–288

```
286 Вызывает GradientStartIndices.Empty()
287 Вызывает GradientEndIndices.Empty()
```

<a id="sym-1013903"></a>

## FClothPaintTool_Gradient::HasValueRange

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 290 · function

```
bool FClothPaintTool_Gradient::HasValueRange()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 290–293

```
292 Возвращает true
```

<a id="sym-1013904"></a>

## FClothPaintTool_Gradient::GetValueRange

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 295 · function

```
void FClothPaintTool_Gradient::GetValueRange(float & OutRangeMin,float & OutRangeMax)
```

AST · строки 295–299

```
297 Записывает в OutRangeMin значение FMath::Min(Settings->GradientStartValue, Settings->GradientEndValue)
298 Записывает в OutRangeMax значение FMath::Max(Settings->GradientStartValue, Settings->GradientEndValue)
```

<a id="sym-1013905"></a>

## FClothPaintTool_Gradient::PaintAction

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 301 · function

```
void FClothPaintTool_Gradient::PaintAction(FPerVertexPaintActionArgs & InArgs,int32 VertexIndex,FMatrix InverseBrushMatrix)
```

AST · строки 301–368

```
303 Объявляет — TSharedPtr<FClothPainter> SharedPainter = Painter.Pin();
304 Если (!SharedPainter.IsValid())
306   Завершает вызов без значения
309 Объявляет — const FHitResult HitResult = InArgs.HitResult;
310 Объявляет — UClothPainterSettings* PaintSettings = CastChecked<UClothPainterSettings>(SharedPainter->GetPainterSettings());
311 Объявляет — const UPaintBrushSettings* BrushSettings = InArgs.BrushSettings;
312 Объявляет — FClothMeshPaintAdapter* Adapter = (FClothMeshPaintAdapter*)InArgs.Adapter;
314 Объявляет — const FMatrix ComponentToWorldMatrix = HitResult.Component->GetComponentTransform().ToMatrixWithScale();
315 Объявляет — const FVector ComponentSpaceCameraPosition(ComponentToWorldMatrix.InverseTransformPosition(InArgs.CameraPosition));
316 Объявляет — const FVector ComponentSpaceBrushPosition(ComponentToWorldMatrix.InverseTransformPosition(HitResult.Location));
317 Объявляет — const float ComponentSpaceBrushRadius = ComponentToWorldMatrix.InverseTransformVector(FVector(Settings->bUseRegularBrush ? BrushSettings->GetBrushRadius() : 2.0f, 0.0f, 0.0f)).Size();
318 Объявляет — const float ComponentSpaceSquaredBrushRadius = ComponentSpaceBrushRadius * ComponentSpaceBrushRadius;
321 Вызывает SharedPainter->SetIsPainting(true)
323 Объявляет — TArray<FVector> InRangeVertices = Adapter->SphereIntersectVertices(ComponentSpaceSquaredBrushRadius, ComponentSpaceBrushPosition, ComponentSpaceCameraPosition, BrushSettings->bOnlyFrontFacingTriangles);
325 Объявляет — TSet<int32> InRangeIndicesSet;
326 Вызывает Adapter->GetInfluencedVertexIndices(ComponentSpaceSquaredBrushRadius, ComponentSpaceBrushPosition, ComponentSpaceCameraPosition, BrushSettings->bOnlyFrontFacingTriangles, InRangeIndicesSet)
329 Объявляет — TArray<int32> InRangeIndices = InRangeIndicesSet.Array();
331 Если (InRangeIndices.Num())
334   Вызывает InRangeIndices.Sort([=](const int32& Idx0, const int32& Idx1) { FVector PointOne; FVector PointTwo; Adapter->GetVertexPosition(Idx0, PointOne); Adapter->GetVertexPosition(Idx1, PointTwo); return (PointOne - ComponentSpaceBrushPosition).SizeSquared() < (PointTwo - ComponentSpaceBrushPosition).SizeSquared(); })
346   Если (!Settings->bUseRegularBrush)
348     Вызывает InRangeIndices.SetNum(1)
351   Объявляет — TArray<int32>& CurrentList = bSelectingBeginPoints ? GradientStartIndices : GradientEndIndices;
352   Объявляет — TArray<int32>& OtherList = bSelectingBeginPoints ? GradientEndIndices : GradientStartIndices;
355   Перебор — for (const int32& Index : InRangeIndices)
357     Если (InArgs.Action == EMeshPaintAction::Erase && CurrentList.Contains(Index))
359       Вызывает CurrentList.Remove(Index)
361     Иначе
361       Если (InArgs.Action == EMeshPaintAction::Paint)
363         Вызывает CurrentList.AddUnique(Index)
364         Вызывает OtherList.Remove(Index)
```

<a id="sym-1013906"></a>

## FClothPaintTool_Gradient::PaintAction::__anonfb33e7f90202

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 335 · function

```
FClothPaintTool_Gradient::PaintAction::__anonfb33e7f90202(const int32& Idx0, const int32& Idx1)
```

Лямбда AST · строки 335–343

```
334 Захват лямбды — [=]
336 Объявляет — FVector PointOne;
337 Объявляет — FVector PointTwo;
339 Вызывает Adapter->GetVertexPosition(Idx0, PointOne)
340 Вызывает Adapter->GetVertexPosition(Idx1, PointTwo)
342 Возвращает (PointOne - ComponentSpaceBrushPosition).SizeSquared() < (PointTwo - ComponentSpaceBrushPosition).SizeSquared()
```

<a id="sym-1013907"></a>

## FClothPaintTool_Gradient::ApplyGradient

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 370 · function

```
void FClothPaintTool_Gradient::ApplyGradient()
```

AST · строки 370–441

```
372 Объявляет — TSharedPtr<FClothPainter> SharedPainter = Painter.Pin();
373 Если (!SharedPainter.IsValid())
375   Завершает вызов без значения
378 Объявляет — TSharedPtr<IMeshPaintGeometryAdapter> SharedAdapter = SharedPainter->GetAdapter();
380 Если (!SharedAdapter.IsValid())
382   Завершает вызов без значения
385 Объявляет — FClothMeshPaintAdapter* Adapter = (FClothMeshPaintAdapter*)SharedAdapter.Get();
388 Объявляет — FScopedTransaction Transaction(LOCTEXT("ApplyGradientTransaction", "Apply gradient"));
390 Вызывает Adapter->PreEdit()
392 Объявляет — const TArray<FVector> Verts = Adapter->GetMeshVertices();
394 Объявляет — const int32 NumVerts = Verts.Num();
395 Цикл — for(int32 VertIndex = 0; VertIndex < NumVerts; ++VertIndex)
397   Объявляет — const FVector& Vert = Verts[VertIndex];
401   Объявляет — float DistanceToStartSq = MAX_flt;
402   Перебор — for(const int32& StartIndex : GradientStartIndices)
404     Объявляет — FVector StartPoint;
405     Вызывает Adapter->GetVertexPosition(StartIndex, StartPoint)
406     Объявляет — const float DistanceSq = (StartPoint - Vert).SizeSquared();
407     Если (DistanceSq < DistanceToStartSq)
409       Записывает в DistanceToStartSq значение DistanceSq
413   Объявляет — float DistanceToEndSq = MAX_flt;
414   Перебор — for(const int32& EndIndex : GradientEndIndices)
416     Объявляет — FVector EndPoint;
417     Вызывает Adapter->GetVertexPosition(EndIndex, EndPoint)
418     Объявляет — const float DistanceSq = (EndPoint - Vert).SizeSquared();
419     Если (DistanceSq < DistanceToEndSq)
421       Записывает в DistanceToEndSq значение DistanceSq
426   Объявляет — UClothPainterSettings* PaintSettings = CastChecked<UClothPainterSettings>(SharedPainter->GetPainterSettings());
427   Объявляет — const float Value = FMath::LerpStable(Settings->GradientStartValue, Settings->GradientEndValue, DistanceToStartSq / (DistanceToStartSq + DistanceToEndSq));
428   Вызывает SharedPainter->SetPropertyValue(VertIndex, Value)
432 Вызывает Adapter->PostEdit()
436 Вызывает GradientStartIndices.Reset()
437 Вызывает GradientEndIndices.Reset()
440 Записывает в bSelectingBeginPoints значение true
```

<a id="sym-1013908"></a>

## FClothPaintTool_Gradient::CanApplyGradient

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 443 · function

```
bool FClothPaintTool_Gradient::CanApplyGradient()
```

AST · строки 443–446

```
445 Возвращает GradientEndIndices.Num() > 0 && GradientStartIndices.Num() > 0
```

<a id="sym-1013909"></a>

## FSmoothToolCustomization::FSmoothToolCustomization

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 451 · prototype

```
FSmoothToolCustomization::FSmoothToolCustomization()
```

Явное объявление · строки 451–451

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1013910"></a>

## FSmoothToolCustomization::FSmoothToolCustomization

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 453 · function

```
FSmoothToolCustomization::FSmoothToolCustomization(TSharedPtr<FClothPainter> InPainter)
```

AST · строки 453–455

```
454 Инициализирует — : Painter(InPainter)
455 Пустое тело функции.
```

<a id="sym-1013911"></a>

## FSmoothToolCustomization::MakeInstance

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 457 · function

```
TSharedRef<IDetailCustomization> FSmoothToolCustomization::MakeInstance(TSharedPtr<FClothPainter> InPainter)
```

AST · строки 457–460

```
459 Возвращает MakeShareable(new FSmoothToolCustomization(InPainter))
```

<a id="sym-1013912"></a>

## FSmoothToolCustomization::CustomizeDetails

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 462 · function

```
void FSmoothToolCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 462–484

```
464 Объявляет — const FName ToolCategoryName = "ToolSettings";
465 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(ToolCategoryName);
467 Объявляет — TArray<TSharedRef<IPropertyHandle>> DefaultProperties;
468 Вызывает CategoryBuilder.GetDefaultProperties(DefaultProperties)
470 Перебор — for(TSharedRef<IPropertyHandle>& Handle : DefaultProperties)
472   Вызывает CategoryBuilder.AddProperty(Handle)
475 Объявляет — FDetailWidgetRow& MeshSmoothRow = CategoryBuilder.AddCustomRow(LOCTEXT("MeshSmoothRowName", "MeshSmooth"));
477 Операция — MeshSmoothRow.ValueContent() [ SNew(SButton) .Text(LOCTEXT("MeshSmoothButtonText", "Smooth Mesh")) .ToolTipText(LOCTEXT("MeshSmoothButtonToolTip", "Applies the smooth operation to the whole mesh at once.")) .OnClicked(this, &FSmoothToolCustomization::OnMeshSmoothClicked) ]
```

<a id="sym-1013913"></a>

## FSmoothToolCustomization::OnMeshSmoothClicked

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 488 · function

```
FReply FSmoothToolCustomization::OnMeshSmoothClicked()
```

AST · строки 488–509

```
490 Если (Painter.IsValid())
492   Объявляет — const int32 NumVerts = Painter->GetAdapter()->GetMeshVertices().Num();
493   Объявляет — TSet<int32> IndexSet;
494   Вызывает IndexSet.Reserve(NumVerts)
496   Цикл — for(int32 Index = 0; Index < NumVerts; ++Index)
498     Вызывает IndexSet.Add(Index)
501   Объявляет — TSharedPtr<FClothPaintTool_Smooth> SmoothTool = StaticCastSharedPtr<FClothPaintTool_Smooth>(Painter->GetSelectedTool());
502   Если (SmoothTool.IsValid())
504     Вызывает SmoothTool->SmoothVertices(IndexSet, Painter)
508 Возвращает FReply::Handled()
```

<a id="sym-1013914"></a>

## FClothPaintTool_Smooth::~FClothPaintTool_Smooth

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 514 · function

```
FClothPaintTool_Smooth::~FClothPaintTool_Smooth()
```

AST · строки 514–520

```
516 Если (Settings)
518   Вызывает Settings->RemoveFromRoot()
```

<a id="sym-1013915"></a>

## FClothPaintTool_Smooth::GetPaintAction

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 522 · function

```
FPerVertexPaintAction FClothPaintTool_Smooth::GetPaintAction(const FMeshPaintParameters & InPaintParams,UClothPainterSettings * InPainterSettings)
```

Возвращает результат FPerVertexPaintAction::CreateRaw с аргументами this, &FClothPaintTool_Smooth::PaintAction, InPaintParams.InverseBrushToWorldMatrix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 522–525

```
524 Возвращает FPerVertexPaintAction::CreateRaw(this, &FClothPaintTool_Smooth::PaintAction, InPaintParams.InverseBrushToWorldMatrix)
```

<a id="sym-1013916"></a>

## FClothPaintTool_Smooth::GetDisplayName

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 527 · function

```
FText FClothPaintTool_Smooth::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ToolName_Smooth", "Smooth". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 527–530

```
529 Возвращает LOCTEXT("ToolName_Smooth", "Smooth")
```

<a id="sym-1013917"></a>

## FClothPaintTool_Smooth::GetSettingsObject

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 532 · function

```
UObject * FClothPaintTool_Smooth::GetSettingsObject()
```

AST · строки 532–541

```
534 Если (!Settings)
536   Записывает в Settings значение DuplicateObject<UClothPaintTool_SmoothSettings>(GetMutableDefault<UClothPaintTool_SmoothSettings>(), GetTransientPackage())
537   Вызывает Settings->AddToRoot()
540 Возвращает Settings
```

<a id="sym-1013918"></a>

## FClothPaintTool_Smooth::IsPerVertex

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 543 · function

```
bool FClothPaintTool_Smooth::IsPerVertex() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 543–546

```
545 Возвращает false
```

<a id="sym-1013919"></a>

## FClothPaintTool_Smooth::RegisterSettingsObjectCustomizations

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 548 · function

```
void FClothPaintTool_Smooth::RegisterSettingsObjectCustomizations(IDetailsView * InDetailsView)
```

AST · строки 548–551

```
550 Вызывает InDetailsView->RegisterInstancedCustomPropertyLayout(UClothPaintTool_SmoothSettings::StaticClass(), FOnGetDetailCustomizationInstance::CreateStatic(&FSmoothToolCustomization::MakeInstance, Painter.Pin()))
```

<a id="sym-1013920"></a>

## FClothPaintTool_Smooth::PaintAction

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 553 · function

```
void FClothPaintTool_Smooth::PaintAction(FPerVertexPaintActionArgs & InArgs,int32 VertexIndex,FMatrix InverseBrushMatrix)
```

AST · строки 553–578

```
555 Объявляет — TSharedPtr<FClothPainter> SharedPainter = Painter.Pin();
556 Если (!SharedPainter.IsValid())
558   Завершает вызов без значения
561 Объявляет — const FHitResult HitResult = InArgs.HitResult;
562 Объявляет — UClothPainterSettings* PaintSettings = CastChecked<UClothPainterSettings>(SharedPainter->GetPainterSettings());
563 Объявляет — const UPaintBrushSettings* BrushSettings = InArgs.BrushSettings;
564 Объявляет — FClothMeshPaintAdapter* Adapter = (FClothMeshPaintAdapter*)InArgs.Adapter;
566 Объявляет — const FMatrix ComponentToWorldMatrix = HitResult.Component->GetComponentTransform().ToMatrixWithScale();
567 Объявляет — const FVector ComponentSpaceCameraPosition(ComponentToWorldMatrix.InverseTransformPosition(InArgs.CameraPosition));
568 Объявляет — const FVector ComponentSpaceBrushPosition(ComponentToWorldMatrix.InverseTransformPosition(HitResult.Location));
569 Объявляет — const float ComponentSpaceBrushRadius = ComponentToWorldMatrix.InverseTransformVector(FVector(BrushSettings->GetBrushRadius(), 0.0f, 0.0f)).Size();
570 Объявляет — const float ComponentSpaceSquaredBrushRadius = ComponentSpaceBrushRadius * ComponentSpaceBrushRadius;
573 Вызывает SharedPainter->SetIsPainting(true)
575 Объявляет — TSet<int32> InfluencedVertices;
576 Вызывает Adapter->GetInfluencedVertexIndices(ComponentSpaceSquaredBrushRadius, ComponentSpaceBrushPosition, ComponentSpaceCameraPosition, BrushSettings->bOnlyFrontFacingTriangles, InfluencedVertices)
577 Вызывает SmoothVertices(InfluencedVertices, SharedPainter)
```

<a id="sym-1013921"></a>

## FClothPaintTool_Smooth::SmoothVertices

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 580 · function

```
void FClothPaintTool_Smooth::SmoothVertices(const TSet<int32> & InfluencedVertices,TSharedPtr<FClothPainter> SharedPainter)
```

AST · строки 580–626

```
582 Вызывает check(SharedPainter.IsValid())
584 Объявляет — TSharedPtr<IMeshPaintGeometryAdapter> AdapterInterface = SharedPainter->GetAdapter();
585 Объявляет — FClothMeshPaintAdapter* Adapter = (FClothMeshPaintAdapter*)AdapterInterface.Get();
587 Объявляет — const int32 NumVerts = InfluencedVertices.Num();
588 Если (NumVerts > 0)
590   Объявляет — TArray<float> NewValues;
591   Вызывает NewValues.AddZeroed(NumVerts)
593   Объявляет — int32 InfluencedIndex = 0;
594   Перебор — for(const int32 Index : InfluencedVertices)
596     Объявляет — const TArray<int32>* Neighbors = Adapter->GetVertexNeighbors(Index);
597     Если (Neighbors && Neighbors->Num() > 0)
599       Объявляет — float Accumulator = 0.0f;
601       Перебор — for(int32 NeighborIndex : (*Neighbors))
603         Обновляет Accumulator операцией += с SharedPainter->GetPropertyValue(NeighborIndex)
606       Записывает в NewValues[InfluencedIndex] значение Accumulator / Neighbors->Num()
608     Иначе
610       Записывает в NewValues[InfluencedIndex] значение SharedPainter->GetPropertyValue(Index)
613     Операция — ++InfluencedIndex
616   Объявляет — int32 ValueIndex = 0;
617   Перебор — for(int32 Index : InfluencedVertices)
619     Объявляет — float Current = SharedPainter->GetPropertyValue(Index);
620     Объявляет — float Difference = NewValues[ValueIndex] - Current;
622     Вызывает SharedPainter->SetPropertyValue(Index, Current + Difference * Settings->Strength)
623     Операция — ++ValueIndex
```

<a id="sym-1013922"></a>

## FClothPaintTool_Fill::~FClothPaintTool_Fill

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 628 · function

```
FClothPaintTool_Fill::~FClothPaintTool_Fill()
```

AST · строки 628–634

```
630 Если (Settings)
632   Вызывает Settings->RemoveFromRoot()
```

<a id="sym-1013923"></a>

## FClothPaintTool_Fill::GetPaintAction

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 636 · function

```
FPerVertexPaintAction FClothPaintTool_Fill::GetPaintAction(const FMeshPaintParameters & InPaintParams,UClothPainterSettings * InPainterSettings)
```

Возвращает результат FPerVertexPaintAction::CreateRaw с аргументами this, &FClothPaintTool_Fill::PaintAction, InPaintParams.InverseBrushToWorldMatrix. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 636–639

```
638 Возвращает FPerVertexPaintAction::CreateRaw(this, &FClothPaintTool_Fill::PaintAction, InPaintParams.InverseBrushToWorldMatrix)
```

<a id="sym-1013924"></a>

## FClothPaintTool_Fill::GetDisplayName

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 641 · function

```
FText FClothPaintTool_Fill::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "ToolName_Fill", "Fill". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 641–644

```
643 Возвращает LOCTEXT("ToolName_Fill", "Fill")
```

<a id="sym-1013925"></a>

## FClothPaintTool_Fill::GetSettingsObject

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 646 · function

```
UObject * FClothPaintTool_Fill::GetSettingsObject()
```

AST · строки 646–655

```
648 Если (!Settings)
650   Записывает в Settings значение DuplicateObject<UClothPaintTool_FillSettings>(GetMutableDefault<UClothPaintTool_FillSettings>(), GetTransientPackage())
651   Вызывает Settings->AddToRoot()
654 Возвращает Settings
```

<a id="sym-1013926"></a>

## FClothPaintTool_Fill::IsPerVertex

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 657 · function

```
bool FClothPaintTool_Fill::IsPerVertex() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 657–660

```
659 Возвращает false
```

<a id="sym-1013927"></a>

## FClothPaintTool_Fill::ShouldRenderInteractors

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 662 · function

```
bool FClothPaintTool_Fill::ShouldRenderInteractors() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 662–665

```
664 Возвращает false
```

<a id="sym-1013928"></a>

## FClothPaintTool_Fill::Render

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 667 · function

```
void FClothPaintTool_Fill::Render(USkeletalMeshComponent * InComponent,IMeshPaintGeometryAdapter * InAdapter,const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 667–715

```
669 Объявляет — TSharedPtr<FClothPainter> SharedPainter = Painter.Pin();
671 Если (!SharedPainter.IsValid())
673   Завершает вызов без значения
676 Объявляет — const float VertexPointSize = GetDefault<UMeshPaintSettings>()->VertexPreviewSize;
677 Объявляет — const UClothPainterSettings* PaintSettings = CastChecked<UClothPainterSettings>(SharedPainter->GetPainterSettings());
678 Объявляет — const UPaintBrushSettings* BrushSettings = SharedPainter->GetBrushSettings();
680 Объявляет — TArray<MeshPaintHelpers::FPaintRay> PaintRays;
681 Вызывает MeshPaintHelpers::RetrieveViewportPaintRays(View, Viewport, PDI, PaintRays)
683 Объявляет — const FMatrix ComponentToWorldMatrix = InComponent->GetComponentTransform().ToMatrixWithScale();
685 Перебор — for(const MeshPaintHelpers::FPaintRay& PaintRay : PaintRays)
687   Объявляет — const FHitResult& HitResult = SharedPainter->GetHitResult(PaintRay.RayStart, PaintRay.RayDirection);
688   Если (HitResult.Component == InComponent)
690     Объявляет — const FVector ComponentSpaceCameraPosition(ComponentToWorldMatrix.InverseTransformPosition(PaintRay.CameraLocation));
691     Объявляет — const FVector ComponentSpaceBrushPosition(ComponentToWorldMatrix.InverseTransformPosition(HitResult.Location));
692     Объявляет — const float ComponentSpaceBrushRadius = ComponentToWorldMatrix.InverseTransformVector(FVector(QueryRadius, 0.0f, 0.0f)).Size();
693     Объявляет — const float ComponentSpaceSquaredBrushRadius = ComponentSpaceBrushRadius * ComponentSpaceBrushRadius;
696     Объявляет — TArray<FVector> InRangeVertices = InAdapter->SphereIntersectVertices(ComponentSpaceSquaredBrushRadius, ComponentSpaceBrushPosition, ComponentSpaceCameraPosition, BrushSettings->bOnlyFrontFacingTriangles);
697     Вызывает InRangeVertices.Sort([=](const FVector& PointOne, const FVector& PointTwo) { return (PointOne - ComponentSpaceBrushPosition).SizeSquared() < (PointTwo - ComponentSpaceBrushPosition).SizeSquared(); })
703     Если (InRangeVertices.Num())
705       Вызывает InRangeVertices.SetNum(1)
707       Перебор — for(const FVector& Vertex : InRangeVertices)
709         Объявляет — const FVector WorldPositionVertex = ComponentToWorldMatrix.TransformPosition(Vertex);
710         Вызывает PDI->DrawPoint(WorldPositionVertex, FLinearColor::Green, VertexPointSize, SDPG_Foreground)
```

<a id="sym-1013929"></a>

## FClothPaintTool_Fill::Render::__anonfb33e7f90302

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 698 · function

```
FClothPaintTool_Fill::Render::__anonfb33e7f90302(const FVector& PointOne, const FVector& PointTwo)
```

Лямбда AST · строки 698–700

```
697 Захват лямбды — [=]
699 Возвращает (PointOne - ComponentSpaceBrushPosition).SizeSquared() < (PointTwo - ComponentSpaceBrushPosition).SizeSquared()
```

<a id="sym-1013930"></a>

## FClothPaintTool_Fill::HasValueRange

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 717 · function

```
bool FClothPaintTool_Fill::HasValueRange()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 717–720

```
719 Возвращает true
```

<a id="sym-1013931"></a>

## FClothPaintTool_Fill::GetValueRange

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 722 · function

```
void FClothPaintTool_Fill::GetValueRange(float & OutRangeMin,float & OutRangeMax)
```

AST · строки 722–726

```
724 Записывает в OutRangeMin значение Settings->FillValue
725 Записывает в OutRangeMax значение OutRangeMin
```

<a id="sym-1013932"></a>

## FClothPaintTool_Fill::PaintAction

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 728 · function

```
void FClothPaintTool_Fill::PaintAction(FPerVertexPaintActionArgs & InArgs,int32 VertexIndex,FMatrix InverseBrushMatrix)
```

AST · строки 728–801

```
730 Объявляет — TSharedPtr<FClothPainter> SharedPainter = Painter.Pin();
731 Если (!SharedPainter.IsValid())
733   Завершает вызов без значения
736 Объявляет — const FHitResult HitResult = InArgs.HitResult;
737 Объявляет — UClothPainterSettings* PaintSettings = CastChecked<UClothPainterSettings>(SharedPainter->GetPainterSettings());
738 Объявляет — const UPaintBrushSettings* BrushSettings = InArgs.BrushSettings;
739 Объявляет — FClothMeshPaintAdapter* Adapter = (FClothMeshPaintAdapter*)InArgs.Adapter;
741 Объявляет — const FMatrix ComponentToWorldMatrix = HitResult.Component->GetComponentTransform().ToMatrixWithScale();
742 Объявляет — const FVector ComponentSpaceCameraPosition(ComponentToWorldMatrix.InverseTransformPosition(InArgs.CameraPosition));
743 Объявляет — const FVector ComponentSpaceBrushPosition(ComponentToWorldMatrix.InverseTransformPosition(HitResult.Location));
744 Объявляет — const float ComponentSpaceBrushRadius = ComponentToWorldMatrix.InverseTransformVector(FVector(QueryRadius, 0.0f, 0.0f)).Size();
745 Объявляет — const float ComponentSpaceSquaredBrushRadius = ComponentSpaceBrushRadius * ComponentSpaceBrushRadius;
748 Вызывает SharedPainter->SetIsPainting(true)
750 Объявляет — TArray<TPair<int32, FVector>> Verts;
751 Вызывает Adapter->GetInfluencedVertexData(ComponentSpaceSquaredBrushRadius, ComponentSpaceBrushPosition, ComponentSpaceCameraPosition, BrushSettings->bOnlyFrontFacingTriangles, Verts)
753 Если (Verts.Num() > 0)
756   Вызывает Verts.Sort([=](const TPair<int32, FVector>& Vert0, const TPair<int32, FVector>& Vert1) { return (Vert0.Value - ComponentSpaceBrushPosition).SizeSquared() < (Vert1.Value - ComponentSpaceBrushPosition).SizeSquared(); })
762   Объявляет — int32 ChosenIndex = Verts[0].Key;
765   Объявляет — TQueue<int32> VertQueue;
768   Объявляет — const float QueryValue = SharedPainter->GetPropertyValue(ChosenIndex);
769   Объявляет — const float MinQueryValue = QueryValue - Settings->Threshold;
770   Объявляет — const float MaxQueryValue = QueryValue + Settings->Threshold;
773   Вызывает SharedPainter->SetPropertyValue(ChosenIndex, Settings->FillValue)
774   Вызывает VertQueue.Enqueue(ChosenIndex)
776   Объявляет — int32 CurrIndex = 0;
777   Цикл с условием — while(!VertQueue.IsEmpty())
780     Вызывает VertQueue.Dequeue(CurrIndex)
783     Объявляет — const TArray<int32>* Neighbors = Adapter->GetVertexNeighbors(CurrIndex);
785     Если (Neighbors && Neighbors->Num() > 0)
787       Перебор — for(int32 NeighborIndex : (*Neighbors))
791         Объявляет — const float NeighborValue = SharedPainter->GetPropertyValue(NeighborIndex);
792         Если (NeighborValue != Settings->FillValue && NeighborValue >= MinQueryValue && NeighborValue <= MaxQueryValue)
794           Вызывает SharedPainter->SetPropertyValue(NeighborIndex, Settings->FillValue)
795           Вызывает VertQueue.Enqueue(NeighborIndex)
```

<a id="sym-1013933"></a>

## FClothPaintTool_Fill::PaintAction::__anonfb33e7f90402

Source/Editor/ClothPainter/Private/ClothPaintTools.cpp, строка 757 · function

```
FClothPaintTool_Fill::PaintAction::__anonfb33e7f90402(const TPair<int32, FVector>& Vert0, const TPair<int32, FVector>& Vert1)
```

Лямбда AST · строки 757–759

```
756 Захват лямбды — [=]
758 Возвращает (Vert0.Value - ComponentSpaceBrushPosition).SizeSquared() < (Vert1.Value - ComponentSpaceBrushPosition).SizeSquared()
```

<a id="sym-1013934"></a>

## UClothPaintTool_BrushSettings::UClothPaintTool_BrushSettings

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 41 · function

```
UClothPaintTool_BrushSettings::UClothPaintTool_BrushSettings()
```

AST · строки 41–45

```
42 Инициализирует — : PaintValue(100.0f)
43 Пустое тело функции.
```

<a id="sym-1013935"></a>

## FClothPaintTool_Brush::FClothPaintTool_Brush

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 58 · function

```
FClothPaintTool_Brush::FClothPaintTool_Brush(TWeakPtr<FClothPainter> InPainter)
```

AST · строки 58–63

```
59 Инициализирует — : FClothPaintToolBase(InPainter) , Settings(nullptr)
61 Пустое тело функции.
```

<a id="sym-1013936"></a>

## FClothPaintTool_Brush::~FClothPaintTool_Brush

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 65 · prototype

```
FClothPaintTool_Brush::~FClothPaintTool_Brush()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013884)

<a id="sym-1013937"></a>

## FClothPaintTool_Brush::GetDisplayName

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 68 · prototype

```
FText FClothPaintTool_Brush::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013885)

Комментарий исходника

```
FClothPaintToolBase interface
```

<a id="sym-1013938"></a>

## FClothPaintTool_Brush::GetPaintAction

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 69 · prototype

```
FPerVertexPaintAction FClothPaintTool_Brush::GetPaintAction(const FMeshPaintParameters & InPaintParams,UClothPainterSettings * InPainterSettings)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013886)

<a id="sym-1013939"></a>

## FClothPaintTool_Brush::GetSettingsObject

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 70 · prototype

```
UObject * FClothPaintTool_Brush::GetSettingsObject()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013887)

<a id="sym-1013940"></a>

## FClothPaintTool_Brush::HasValueRange

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 71 · prototype

```
bool FClothPaintTool_Brush::HasValueRange()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013888)

<a id="sym-1013941"></a>

## FClothPaintTool_Brush::GetValueRange

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 72 · prototype

```
void FClothPaintTool_Brush::GetValueRange(float & OutRangeMin,float & OutRangeMax)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013889)

<a id="sym-1013942"></a>

## FClothPaintTool_Brush::PaintAction

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 81 · prototype

```
void FClothPaintTool_Brush::PaintAction(FPerVertexPaintActionArgs & InArgs,int32 VertexIndex,FMatrix InverseBrushMatrix)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013890)

Комментарий исходника

```
Called when the paint action is applied
```

<a id="sym-1013943"></a>

## UClothPaintTool_GradientSettings::UClothPaintTool_GradientSettings

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 94 · function

```
UClothPaintTool_GradientSettings::UClothPaintTool_GradientSettings()
```

AST · строки 94–100

```
95 Инициализирует — : GradientStartValue(0.0f) , GradientEndValue(100.0f) , bUseRegularBrush(false)
98 Пустое тело функции.
```

<a id="sym-1013944"></a>

## FClothPaintTool_Gradient::FClothPaintTool_Gradient

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 124 · function

```
FClothPaintTool_Gradient::FClothPaintTool_Gradient(TWeakPtr<FClothPainter> InPainter)
```

AST · строки 124–130

```
125 Инициализирует — : FClothPaintToolBase(InPainter) , bSelectingBeginPoints(true) , Settings(nullptr)
128 Пустое тело функции.
```

<a id="sym-1013945"></a>

## FClothPaintTool_Gradient::~FClothPaintTool_Gradient

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 132 · prototype

```
FClothPaintTool_Gradient::~FClothPaintTool_Gradient()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013891)

<a id="sym-1013946"></a>

## FClothPaintTool_Gradient::GetDisplayName

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 135 · prototype

```
FText FClothPaintTool_Gradient::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013892)

Комментарий исходника

```
FClothPaintToolBase interface
```

<a id="sym-1013947"></a>

## FClothPaintTool_Gradient::InputKey

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 136 · prototype

```
bool FClothPaintTool_Gradient::InputKey(IMeshPaintGeometryAdapter * Adapter,FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013893)

<a id="sym-1013948"></a>

## FClothPaintTool_Gradient::GetPaintAction

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 137 · prototype

```
FPerVertexPaintAction FClothPaintTool_Gradient::GetPaintAction(const FMeshPaintParameters & InPaintParams,UClothPainterSettings * InPainterSettings)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013894)

<a id="sym-1013949"></a>

## FClothPaintTool_Gradient::IsPerVertex

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 138 · prototype

```
bool FClothPaintTool_Gradient::IsPerVertex() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013895)

<a id="sym-1013950"></a>

## FClothPaintTool_Gradient::Render

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 139 · prototype

```
void FClothPaintTool_Gradient::Render(USkeletalMeshComponent * InComponent,IMeshPaintGeometryAdapter * InAdapter,const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013896)

<a id="sym-1013951"></a>

## FClothPaintTool_Gradient::ShouldRenderInteractors

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 140 · prototype

```
bool FClothPaintTool_Gradient::ShouldRenderInteractors() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013898)

<a id="sym-1013952"></a>

## FClothPaintTool_Gradient::GetSettingsObject

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 141 · prototype

```
UObject * FClothPaintTool_Gradient::GetSettingsObject()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013899)

<a id="sym-1013953"></a>

## FClothPaintTool_Gradient::Activate

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 142 · prototype

```
void FClothPaintTool_Gradient::Activate(TWeakPtr<FUICommandList> InCommands)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013900)

<a id="sym-1013954"></a>

## FClothPaintTool_Gradient::Deactivate

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 143 · prototype

```
void FClothPaintTool_Gradient::Deactivate(TWeakPtr<FUICommandList> InCommands)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013901)

<a id="sym-1013955"></a>

## FClothPaintTool_Gradient::OnMeshChanged

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 144 · prototype

```
void FClothPaintTool_Gradient::OnMeshChanged()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013902)

<a id="sym-1013956"></a>

## FClothPaintTool_Gradient::HasValueRange

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 145 · prototype

```
bool FClothPaintTool_Gradient::HasValueRange()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013903)

<a id="sym-1013957"></a>

## FClothPaintTool_Gradient::GetValueRange

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 146 · prototype

```
void FClothPaintTool_Gradient::GetValueRange(float & OutRangeMin,float & OutRangeMax)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013904)

<a id="sym-1013958"></a>

## FClothPaintTool_Gradient::PaintAction

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 164 · prototype

```
void FClothPaintTool_Gradient::PaintAction(FPerVertexPaintActionArgs & InArgs,int32 VertexIndex,FMatrix InverseBrushMatrix)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013905)

Комментарий исходника

```
Called when the paint action is applied
```

<a id="sym-1013959"></a>

## FClothPaintTool_Gradient::ApplyGradient

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 167 · prototype

```
void FClothPaintTool_Gradient::ApplyGradient()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013907)

Комментарий исходника

```
Applies the gradient to the currently selected points
```

<a id="sym-1013960"></a>

## FClothPaintTool_Gradient::CanApplyGradient

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 170 · prototype

```
bool FClothPaintTool_Gradient::CanApplyGradient()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013908)

Комментарий исходника

```
Whether we can currently apply a gradient
```

<a id="sym-1013961"></a>

## UClothPaintTool_SmoothSettings::UClothPaintTool_SmoothSettings

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 182 · function

```
UClothPaintTool_SmoothSettings::UClothPaintTool_SmoothSettings()
```

AST · строки 182–186

```
183 Инициализирует — : Strength(0.2f)
184 Пустое тело функции.
```

<a id="sym-1013962"></a>

## FClothPaintTool_Smooth::FClothPaintTool_Smooth

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 201 · function

```
FClothPaintTool_Smooth::FClothPaintTool_Smooth(TWeakPtr<FClothPainter> InPainter)
```

AST · строки 201–206

```
202 Инициализирует — : FClothPaintToolBase(InPainter) , Settings(nullptr)
204 Пустое тело функции.
```

<a id="sym-1013963"></a>

## FClothPaintTool_Smooth::~FClothPaintTool_Smooth

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 208 · prototype

```
FClothPaintTool_Smooth::~FClothPaintTool_Smooth()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013914)

<a id="sym-1013964"></a>

## FClothPaintTool_Smooth::GetPaintAction

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 210 · prototype

```
FPerVertexPaintAction FClothPaintTool_Smooth::GetPaintAction(const FMeshPaintParameters & InPaintParams,UClothPainterSettings * InPainterSettings)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013915)

<a id="sym-1013965"></a>

## FClothPaintTool_Smooth::GetDisplayName

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 211 · prototype

```
FText FClothPaintTool_Smooth::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013916)

<a id="sym-1013966"></a>

## FClothPaintTool_Smooth::GetSettingsObject

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 212 · prototype

```
UObject * FClothPaintTool_Smooth::GetSettingsObject()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013917)

<a id="sym-1013967"></a>

## FClothPaintTool_Smooth::RegisterSettingsObjectCustomizations

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 213 · prototype

```
void FClothPaintTool_Smooth::RegisterSettingsObjectCustomizations(IDetailsView * InDetailsView)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013919)

<a id="sym-1013968"></a>

## FClothPaintTool_Smooth::IsPerVertex

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 214 · prototype

```
bool FClothPaintTool_Smooth::IsPerVertex() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013918)

<a id="sym-1013969"></a>

## FClothPaintTool_Smooth::SmoothVertices

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 217 · prototype

```
void FClothPaintTool_Smooth::SmoothVertices(const TSet<int32> & InfluencedVertices,TSharedPtr<FClothPainter> SharedPainter)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013921)

Комментарий исходника

```
Given a set of vertex indices, apply the smooth operation over the set
```

<a id="sym-1013970"></a>

## FClothPaintTool_Smooth::PaintAction

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 221 · prototype

```
void FClothPaintTool_Smooth::PaintAction(FPerVertexPaintActionArgs & InArgs,int32 VertexIndex,FMatrix InverseBrushMatrix)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013920)

<a id="sym-1013971"></a>

## UClothPaintTool_FillSettings::UClothPaintTool_FillSettings

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 233 · function

```
UClothPaintTool_FillSettings::UClothPaintTool_FillSettings()
```

AST · строки 233–235

```
234 Инициализирует — : Threshold(0.0f), FillValue(100.0f)
235 Пустое тело функции.
```

<a id="sym-1013972"></a>

## FClothPaintTool_Fill::FClothPaintTool_Fill

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 253 · function

```
FClothPaintTool_Fill::FClothPaintTool_Fill(TWeakPtr<FClothPainter> InPainter)
```

AST · строки 253–259

```
254 Инициализирует — : FClothPaintToolBase(InPainter) , Settings(nullptr) , QueryRadius(20.0f)
257 Пустое тело функции.
```

<a id="sym-1013973"></a>

## FClothPaintTool_Fill::~FClothPaintTool_Fill

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 261 · prototype

```
FClothPaintTool_Fill::~FClothPaintTool_Fill()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013922)

<a id="sym-1013974"></a>

## FClothPaintTool_Fill::GetPaintAction

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 264 · prototype

```
FPerVertexPaintAction FClothPaintTool_Fill::GetPaintAction(const FMeshPaintParameters & InPaintParams,UClothPainterSettings * InPainterSettings)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013923)

Комментарий исходника

```
FClothPaintToolBase interface
```

<a id="sym-1013975"></a>

## FClothPaintTool_Fill::GetDisplayName

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 265 · prototype

```
FText FClothPaintTool_Fill::GetDisplayName() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013924)

<a id="sym-1013976"></a>

## FClothPaintTool_Fill::GetSettingsObject

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 266 · prototype

```
UObject * FClothPaintTool_Fill::GetSettingsObject()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013925)

<a id="sym-1013977"></a>

## FClothPaintTool_Fill::IsPerVertex

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 267 · prototype

```
bool FClothPaintTool_Fill::IsPerVertex() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013926)

<a id="sym-1013978"></a>

## FClothPaintTool_Fill::ShouldRenderInteractors

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 268 · prototype

```
bool FClothPaintTool_Fill::ShouldRenderInteractors() const
```

[Разбор связанной реализации](symbols-1014.md#sym-1013927)

<a id="sym-1013979"></a>

## FClothPaintTool_Fill::Render

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 269 · prototype

```
void FClothPaintTool_Fill::Render(USkeletalMeshComponent * InComponent,IMeshPaintGeometryAdapter * InAdapter,const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013928)

<a id="sym-1013980"></a>

## FClothPaintTool_Fill::HasValueRange

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 270 · prototype

```
bool FClothPaintTool_Fill::HasValueRange()
```

[Разбор связанной реализации](symbols-1014.md#sym-1013930)

<a id="sym-1013981"></a>

## FClothPaintTool_Fill::GetValueRange

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 271 · prototype

```
void FClothPaintTool_Fill::GetValueRange(float & OutRangeMin,float & OutRangeMax)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013931)

<a id="sym-1013982"></a>

## FClothPaintTool_Fill::PaintAction

Source/Editor/ClothPainter/Private/ClothPaintTools.h, строка 277 · prototype

```
void FClothPaintTool_Fill::PaintAction(FPerVertexPaintActionArgs & InArgs,int32 VertexIndex,FMatrix InverseBrushMatrix)
```

[Разбор связанной реализации](symbols-1014.md#sym-1013932)

Комментарий исходника

```
Called to apply the fill action
```

<a id="sym-1013983"></a>

## FClothPainter::FClothPainter

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 58 · function

```
FClothPainter::FClothPainter()
```

AST · строки 58–68

```
59 Инициализирует — : IMeshPainter() , SkeletalMeshComponent(nullptr) , PaintSettings(nullptr) , BrushSettings(nullptr)
64 Записывает в VertexPointColor значение FLinearColor::White
65 Записывает в WidgetLineThickness значение .0f
66 Записывает в bShouldSimulate значение false
67 Записывает в bShowHiddenVerts значение false
```

<a id="sym-1013984"></a>

## FClothPainter::~FClothPainter

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 70 · function

```
FClothPainter::~FClothPainter()
```

AST · строки 70–76

```
72 Вызывает SkeletalMeshComponent->SetMeshSectionVisibilityForCloth(SkeletalMeshComponent->SelectedClothingGuidForPainting, true)
75 Записывает в SkeletalMeshComponent->SelectedClothingGuidForPainting значение FGuid()
```

<a id="sym-1013985"></a>

## FClothPainter::Init

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 78 · function

```
void FClothPainter::Init()
```

AST · строки 78–98

```
81 Записывает в BrushSettings значение NewObject<UPaintBrushSettings>(GetTransientPackage())
82 Вызывает BrushSettings->AddToRoot()
83 Записывает в BrushSettings->bOnlyFrontFacingTriangles значение false
84 Записывает в PaintSettings значение GetMutableDefault<UClothPainterSettings>()
85 Вызывает PaintSettings->LoadConfig()
87 Записывает в CommandList значение MakeShareable(new FUICommandList)
89 Вызывает Tools.Add(MakeShared<FClothPaintTool_Brush>(AsShared()))
90 Вызывает Tools.Add(MakeShared<FClothPaintTool_Gradient>(AsShared()))
91 Вызывает Tools.Add(MakeShared<FClothPaintTool_Smooth>(AsShared()))
92 Вызывает Tools.Add(MakeShared<FClothPaintTool_Fill>(AsShared()))
94 Записывает в SelectedTool значение Tools[0]
95 Вызывает SelectedTool->Activate(CommandList)
97 Записывает в Widget значение SNew(SClothPaintWidget, this)
```

<a id="sym-1013986"></a>

## FClothPainter::PaintInternal

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 100 · function

```
bool FClothPainter::PaintInternal(const FVector & InCameraOrigin,const TArrayView<TPair<FVector,FVector>> & Rays,EMeshPaintAction PaintAction,float PaintStrength)
```

AST · строки 100–147

```
102 Объявляет — bool bApplied = false;
104 Если (SkeletalMeshComponent->SelectedClothingGuidForPainting.IsValid() && !bShouldSimulate)
106   Объявляет — USkeletalMesh* SkelMesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
108   Перебор — for (const TPair<FVector, FVector>& Ray : Rays)
110     Объявляет — const FVector& InRayOrigin = Ray.Key;
111     Объявляет — const FVector& InRayDirection = Ray.Value;
112     Объявляет — const FHitResult& HitResult = GetHitResult(InRayOrigin, InRayDirection);
114     Если (HitResult.bBlockingHit)
117       Если (!IsPainting())
119         Вызывает BeginTransaction(LOCTEXT("MeshPaint", "Painting Cloth Property Values"))
120         Записывает в bArePainting значение true
121         Вызывает Adapter->PreEdit()
124       Объявляет — const FMeshPaintParameters Parameters = CreatePaintParameters(HitResult, InCameraOrigin, InRayOrigin, InRayDirection, PaintStrength);
126       Объявляет — FPerVertexPaintActionArgs Args;
127       Записывает в Args.Adapter значение Adapter.Get()
128       Записывает в Args.CameraPosition значение InCameraOrigin
129       Записывает в Args.HitResult значение HitResult
130       Записывает в Args.BrushSettings значение GetBrushSettings()
131       Записывает в Args.Action значение PaintAction
133       Если (SelectedTool->IsPerVertex())
135         Обновляет bApplied операцией |= с MeshPaintHelpers::ApplyPerVertexPaintAction(Args, GetPaintAction(Parameters))
137       Иначе
139         Записывает в bApplied значение true
140         Вызывает GetPaintAction(Parameters).ExecuteIfBound(Args, INDEX_NONE)
146 Возвращает bApplied
```

<a id="sym-1013987"></a>

## FClothPainter::GetPaintAction

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 149 · function

```
FPerVertexPaintAction FClothPainter::GetPaintAction(const FMeshPaintParameters & InPaintParams)
```

AST · строки 149–157

```
151 Если (SelectedTool.IsValid())
153   Возвращает SelectedTool->GetPaintAction(InPaintParams, PaintSettings)
156 Возвращает FPerVertexPaintAction()
```

<a id="sym-1013988"></a>

## FClothPainter::SetTool

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 159 · function

```
void FClothPainter::SetTool(TSharedPtr<FClothPaintToolBase> InTool)
```

AST · строки 159–171

```
161 Если (InTool.IsValid() && Tools.Contains(InTool))
163   Если (SelectedTool.IsValid())
165     Вызывает SelectedTool->Deactivate(CommandList)
168   Записывает в SelectedTool значение InTool
169   Вызывает SelectedTool->Activate(CommandList)
```

<a id="sym-1013989"></a>

## FClothPainter::SetSkeletalMeshComponent

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 173 · function

```
void FClothPainter::SetSkeletalMeshComponent(UDebugSkelMeshComponent * InSkeletalMeshComponent)
```

AST · строки 173–187

```
175 Объявляет — TSharedPtr<FClothMeshPaintAdapter> Result = MakeShareable(new FClothMeshPaintAdapter());
176 Вызывает Result->Construct(InSkeletalMeshComponent, 0)
177 Записывает в Adapter значение Result
179 Записывает в SkeletalMeshComponent значение InSkeletalMeshComponent
181 Вызывает RefreshClothingAssets()
183 Если (Widget.IsValid())
185   Вызывает Widget->OnRefresh()
```

<a id="sym-1013990"></a>

## FClothPainter::GetSkeletalMesh

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 189 · function

```
USkeletalMesh * FClothPainter::GetSkeletalMesh() const
```

AST · строки 189–197

```
191 Если (SkeletalMeshComponent)
193   Возвращает SkeletalMeshComponent->GetSkeletalMeshAsset()
196 Возвращает nullptr
```

<a id="sym-1013991"></a>

## FClothPainter::RefreshClothingAssets

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 199 · function

```
void FClothPainter::RefreshClothingAssets()
```

AST · строки 199–218

```
201 Если (!PaintSettings || !SkeletalMeshComponent)
203   Завершает вызов без значения
206 Вызывает PaintSettings->ClothingAssets.Reset()
208 Если (USkeletalMesh* Mesh = SkeletalMeshComponent->GetSkeletalMeshAsset())
210   Перебор — for(UClothingAssetBase* BaseClothingAsset : Mesh->GetMeshClothingAssets())
212     Если (UClothingAssetCommon* ActualAsset = Cast<UClothingAssetCommon>(BaseClothingAsset))
214       Вызывает PaintSettings->ClothingAssets.AddUnique(ActualAsset)
```

<a id="sym-1013992"></a>

## FClothPainter::EnterPaintMode

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 220 · function

```
void FClothPainter::EnterPaintMode()
```

AST · строки 220–228

```
222 Вызывает Reset()
224 Если (SkeletalMeshComponent)
226   Записывает в HoveredTextCallbackHandle значение SkeletalMeshComponent->RegisterExtendedViewportTextDelegate(FGetExtendedViewportText::CreateSP(this, &FClothPainter::GetViewportText))
```

<a id="sym-1013993"></a>

## FClothPainter::ExitPaintMode

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 230 · function

```
void FClothPainter::ExitPaintMode()
```

AST · строки 230–243

```
232 Если (SkeletalMeshComponent)
234   Вызывает SkeletalMeshComponent->UnregisterExtendedViewportTextDelegate(HoveredTextCallbackHandle)
238 Если (PaintSettings)
240   Вызывает PaintSettings->ClothingAssets.Reset()
241   Вызывает PaintSettings->SaveConfig()
```

<a id="sym-1013994"></a>

## FClothPainter::RecalculateAutoViewRange

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 245 · function

```
void FClothPainter::RecalculateAutoViewRange()
```

AST · строки 245–272

```
247 Если (!Adapter.IsValid())
249   Завершает вызов без значения
252 Объявляет — TSharedPtr<FClothMeshPaintAdapter> ClothAdapter = StaticCastSharedPtr<FClothMeshPaintAdapter>(Adapter);
253 Объявляет — FPointWeightMap* CurrentMask = ClothAdapter->GetCurrentMask();
255 Если (UClothPainterSettings* PainterSettings = Cast<UClothPainterSettings>(GetPainterSettings()))
257   Если (PainterSettings->bAutoViewRange && CurrentMask)
259     Объявляет — float MinValue = MAX_flt;
260     Объявляет — float MaxValue = -MinValue;
261     Вызывает CurrentMask->CalcRanges(MinValue, MaxValue)
263     Записывает в PainterSettings->AutoCalculatedViewMin значение MinValue
264     Записывает в PainterSettings->AutoCalculatedViewMax значение MaxValue
266   Иначе
268     Записывает в PainterSettings->AutoCalculatedViewMin значение 0.0f
269     Записывает в PainterSettings->AutoCalculatedViewMax значение 0.0f
```

<a id="sym-1013995"></a>

## FClothPainter::Tick

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 274 · function

```
void FClothPainter::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

AST · строки 274–329

```
276 Вызывает IMeshPainter::Tick(ViewportClient, DeltaTime)
278 Записывает в SkeletalMeshComponent->MinClothPropertyView значение PaintSettings->GetViewMin()
279 Записывает в SkeletalMeshComponent->MaxClothPropertyView значение PaintSettings->GetViewMax()
281 Если (SelectedTool.IsValid() && PaintSettings->bAutoViewRange)
283   Если (SelectedTool->HasValueRange())
285     Объявляет — float ToolMinRange = SkeletalMeshComponent->MinClothPropertyView;
286     Объявляет — float ToolMaxRange = SkeletalMeshComponent->MaxClothPropertyView;
288     Вызывает SelectedTool->GetValueRange(ToolMinRange, ToolMaxRange)
290     Записывает в SkeletalMeshComponent->MinClothPropertyView значение FMath::Min(SkeletalMeshComponent->MinClothPropertyView, ToolMinRange)
291     Записывает в SkeletalMeshComponent->MaxClothPropertyView значение FMath::Max(SkeletalMeshComponent->MaxClothPropertyView, ToolMaxRange)
295 Записывает в SkeletalMeshComponent->bClothFlipNormal значение PaintSettings->bFlipNormal
296 Записывает в SkeletalMeshComponent->bClothCullBackface значение PaintSettings->bCullBackface
297 Записывает в SkeletalMeshComponent->ClothMeshOpacity значение PaintSettings->Opacity
299 Если ((bShouldSimulate && SkeletalMeshComponent->bDisableClothSimulation) || (!bShouldSimulate && !SkeletalMeshComponent->bDisableClothSimulation))
301   Если (bShouldSimulate)
304     Перебор — for(UClothingAssetCommon* Asset : PaintSettings->ClothingAssets)
306       Если (Asset)
308         Объявляет — constexpr bool bUpdateFixedVertData = true;
309         Объявляет — constexpr bool bInvalidateDerivedDataCache = false;
311         Вызывает Asset->ApplyParameterMasks(bUpdateFixedVertData, bInvalidateDerivedDataCache)
316   Объявляет — FComponentReregisterContext ReregisterContext(SkeletalMeshComponent);
317   Записывает в SkeletalMeshComponent->bDisableClothSimulation значение !bShouldSimulate
318   Записывает в SkeletalMeshComponent->bShowClothData значение !bShouldSimulate
319   Вызывает SkeletalMeshComponent->SetMeshSectionVisibilityForCloth(SkeletalMeshComponent->SelectedClothingGuidForPainting, bShouldSimulate)
320   Вызывает ViewportClient->Invalidate()
325 Если (Adapter.IsValid())
327   Вызывает Adapter->Initialize()
```

<a id="sym-1013996"></a>

## FClothPainter::FinishPainting

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 331 · function

```
void FClothPainter::FinishPainting()
```

AST · строки 331–343

```
333 Если (IsPainting())
335   Вызывает EndTransaction()
336   Вызывает Adapter->PostEdit()
339   Вызывает RecalculateAutoViewRange()
342 Записывает в bArePainting значение false
```

<a id="sym-1013997"></a>

## FClothPainter::Reset

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 345 · function

```
void FClothPainter::Reset()
```

AST · строки 345–356

```
347 Если (Widget.IsValid())
349   Вызывает Widget->Reset()
352 Записывает в bArePainting значение false
353 Вызывает SkeletalMeshComponent->SetMeshSectionVisibilityForCloth(SkeletalMeshComponent->SelectedClothingGuidForPainting, true)
354 Записывает в SkeletalMeshComponent->SelectedClothingGuidForPainting значение FGuid()
355 Записывает в bShouldSimulate значение false
```

<a id="sym-1013998"></a>

## FClothPainter::GetMeshAdapterForComponent

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 358 · function

```
TSharedPtr<IMeshPaintGeometryAdapter> FClothPainter::GetMeshAdapterForComponent(const UMeshComponent * Component)
```

AST · строки 358–366

```
360 Если (Component == SkeletalMeshComponent)
362   Возвращает Adapter
365 Возвращает nullptr
```

<a id="sym-1013999"></a>

## FClothPainter::AddReferencedObjects

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 368 · function

```
void FClothPainter::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 368–373

```
370 Вызывает Collector.AddReferencedObject(SkeletalMeshComponent)
371 Вызывает Collector.AddReferencedObject(BrushSettings)
372 Вызывает Collector.AddReferencedObject(PaintSettings)
```

<a id="sym-1014000"></a>

## FClothPainter::GetBrushSettings

Source/Editor/ClothPainter/Private/ClothPainter.cpp, строка 375 · function

```
UPaintBrushSettings * FClothPainter::GetBrushSettings()
```

AST · строки 375–378

```
377 Возвращает BrushSettings
```

