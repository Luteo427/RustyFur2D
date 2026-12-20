# Записи 1062001–1063000

[По модулям](README.md) · [Предыдущий том](symbols-1062.md) · [Следующий том](symbols-1064.md)

<a id="sym-1062001"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::OnCollectQuickBindActions

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionCustomization.cpp, строка 240 · function

```
void FMovieSceneDirectorBlueprintConditionCustomization::OnCollectQuickBindActions(UBlueprint * Blueprint,FBlueprintActionMenuBuilder & MenuBuilder)
```

Передаёт управление CollectConditionBindActions с аргументами Blueprint, MenuBuilder, false. Сам вызов записан как отдельная инструкция.

AST · строки 240–243

```
242 Вызывает CollectConditionBindActions(Blueprint, MenuBuilder, false)
```

<a id="sym-1062002"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::CollectConditionBindActions

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionCustomization.cpp, строка 245 · function

```
void FMovieSceneDirectorBlueprintConditionCustomization::CollectConditionBindActions(UBlueprint * Blueprint,FBlueprintActionMenuBuilder & MenuBuilder,bool bIsRebinding)
```

AST · строки 245–276

```
249 Если (bIsRebinding)
251   Завершает вызов без значения
256 Объявляет — FBlueprintActionFilter MenuFilter(FBlueprintActionFilter::BPFILTER_RejectGlobalFields | FBlueprintActionFilter::BPFILTER_RejectPermittedSubClasses);
257 Вызывает MenuFilter.PermittedNodeTypes.Add(UK2Node_CallFunction::StaticClass())
258 Вызывает MenuFilter.Context.Blueprints.Add(Blueprint)
260 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
262   Объявляет — UClass* CurrentClass = *ClassIt;
263   Вызывает FBlueprintActionFilter::Add(MenuFilter.TargetClasses, CurrentClass)
266 Объявляет — auto RejectAnyIncompatibleReturnValues = [](const FBlueprintActionFilter& Filter, FBlueprintActionInfo& BlueprintAction) { const UFunction* Function = BlueprintAction.GetAssociatedFunction(); const FBoolProperty* FunctionReturnProperty = CastField<FBoolProperty>(Function->GetReturnProperty()); return FunctionReturnProperty == nullptr; };
273 Вызывает MenuFilter.AddRejectionTest(FBlueprintActionFilter::FRejectionTestDelegate::CreateLambda(RejectAnyIncompatibleReturnValues))
275 Вызывает MenuBuilder.AddMenuSection(MenuFilter, LOCTEXT("DirectorBlueprintConditionCustomization", "Condition Library"), 0)
```

<a id="sym-1062003"></a>

## FMovieSceneDirectorBlueprintConditionCustomization::CollectConditionBindActions::__anon63e3d2ac0102

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionCustomization.cpp, строка 267 · function

```
FMovieSceneDirectorBlueprintConditionCustomization::CollectConditionBindActions::__anon63e3d2ac0102(const FBlueprintActionFilter& Filter, FBlueprintActionInfo& BlueprintAction)
```

Лямбда AST · строки 267–271

```
266 Захват лямбды — []
268 Объявляет — const UFunction* Function = BlueprintAction.GetAssociatedFunction();
269 Объявляет — const FBoolProperty* FunctionReturnProperty = CastField<FBoolProperty>(Function->GetReturnProperty());
270 Возвращает FunctionReturnProperty == nullptr
```

<a id="sym-1062004"></a>

## UMovieSceneDirectorBlueprintConditionExtension::BindTo

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionExtension.cpp, строка 30 · function

```
void UMovieSceneDirectorBlueprintConditionExtension::BindTo(TWeakObjectPtr<UMovieSceneSequence> InMovieSceneSequence)
```

Передаёт управление WeakMovieSceneSequences.AddUnique с аргументами InMovieSceneSequence. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает WeakMovieSceneSequences.AddUnique(InMovieSceneSequence)
```

<a id="sym-1062005"></a>

## UMovieSceneDirectorBlueprintConditionExtension::PostLoad

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionExtension.cpp, строка 35 · function

```
void UMovieSceneDirectorBlueprintConditionExtension::PostLoad()
```

AST · строки 35–39

```
37 Вызывает WeakMovieSceneSequences.Remove(nullptr)
38 Вызывает Super::PostLoad()
```

<a id="sym-1062006"></a>

## UMovieSceneDirectorBlueprintConditionExtension::HandlePreloadObjectsForCompilation

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionExtension.cpp, строка 41 · function

```
void UMovieSceneDirectorBlueprintConditionExtension::HandlePreloadObjectsForCompilation(UBlueprint * OwningBlueprint)
```

AST · строки 41–54

```
43 Перебор — for (TWeakObjectPtr<UMovieSceneSequence> WeakMovieSceneSequence : WeakMovieSceneSequences)
45   Если (UMovieSceneSequence* MovieSceneSequence = WeakMovieSceneSequence.Get())
47     Вызывает UBlueprint::ForceLoad(MovieSceneSequence)
48     Если (UMovieScene* MovieScene = MovieSceneSequence->GetMovieScene())
50       Вызывает UBlueprint::ForceLoad(MovieScene)
```

<a id="sym-1062007"></a>

## UMovieSceneDirectorBlueprintConditionExtension::HandleGenerateFunctionGraphs

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionExtension.cpp, строка 56 · function

```
void UMovieSceneDirectorBlueprintConditionExtension::HandleGenerateFunctionGraphs(FKismetCompilerContext * CompilerContext)
```

AST · строки 56–63

```
58 Перебор — for (TWeakObjectPtr<UMovieSceneSequence> WeakMovieSceneSequence : WeakMovieSceneSequences)
60   Объявляет — UMovieSceneSequence* MovieSceneSequence = WeakMovieSceneSequence.Get();
61   Вызывает HandleGenerateFunctionGraphs(CompilerContext, MovieSceneSequence)
```

<a id="sym-1062008"></a>

## UMovieSceneDirectorBlueprintConditionExtension::HandleGenerateFunctionGraphs

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionExtension.cpp, строка 65 · function

```
void UMovieSceneDirectorBlueprintConditionExtension::HandleGenerateFunctionGraphs(FKismetCompilerContext * CompilerContext,UMovieSceneSequence * MovieSceneSequence)
```

AST · строки 65–159

```
67 Объявляет — UMovieScene* MovieScene = MovieSceneSequence ? MovieSceneSequence->GetMovieScene() : nullptr;
68 Если (!MovieScene)
70   Завершает вызов без значения
73 Вызывает ensureMsgf(!MovieScene->HasAnyFlags(RF_NeedLoad), TEXT("Attempting to generate entry point functions before a movie scene has been loaded"))
77 Объявляет — auto GenerateFunctionGraphs = [CompilerContext] (FMovieSceneDirectorBlueprintConditionData& DirectorBlueprintConditionData) { UEdGraphNode* Endpoint = Cast<UK2Node>(DirectorBlueprintConditionData.WeakEndpoint.Get()); if (Endpoint) { // Set up the endpoint call, with our payload variables. FMovieSceneDirectorBlueprintEndpointCall EndpointCall; EndpointCall.Endpoint = Endpoint; if (!DirectorBlueprintConditionData.ConditionContextPinName.IsNone()) { EndpointCall.ExposedPinNames.Add(DirectorBlueprintConditionData.ConditionContextPinName); } for (auto& Pair : DirectorBlueprintConditionData.PayloadVariables) { EndpointCall.PayloadVariables.Add(Pair.Key, FMovieSceneDirectorBlueprintVariableValue{ Pair.Value.ObjectValue, Pair.Value.Value }); } // Create the endpoint call, and clean-up stale payload variables. FMovieSceneDirectorBlueprintEntrypointResult EntrypointResult = FMovieSceneDirectorBlueprintUtils::GenerateEntryPoint(EndpointCall, CompilerContext); DirectorBlueprintConditionData.CompiledFunctionName = EntrypointResult.CompiledFunctionName; EntrypointResult.CleanUpStalePayloadVariables(DirectorBlueprintConditionData.PayloadVariables); } };
102 Вызывает FMovieSceneDirectorBlueprintConditionUtils::IterateDirectorBlueprintConditions(MovieScene, GenerateFunctionGraphs)
107 Объявляет — TWeakObjectPtr<UMovieSceneSequence> WeakMovieSceneSequence(MovieSceneSequence);
108 Объявляет — auto OnFunctionListGenerated = [WeakMovieSceneSequence](FKismetCompilerContext* CompilerContext) { UMovieSceneSequence* MovieSceneSequence = WeakMovieSceneSequence.Get(); UMovieScene* MovieScene = MovieSceneSequence ? MovieSceneSequence->GetMovieScene() : nullptr; if (!ensureMsgf(MovieSceneSequence, TEXT("A movie scene was garbage-collected while its director blueprint was being compiled!"))) { return; } UBlueprint* Blueprint = CompilerContext->Blueprint; if (!Blueprint->GeneratedClass) { return; } TArray<FMovieSceneDirectorBlueprintConditionData*> DirectorBlueprintConditionDatas; FMovieSceneDirectorBlueprintConditionUtils::GatherDirectorBlueprintConditions(MovieScene, DirectorBlueprintConditionDatas); for (FMovieSceneDirectorBlueprintConditionData* DirectorBlueprintConditionData : DirectorBlueprintConditionDatas) { // Set the pointer to the resolver function to invoke. if (DirectorBlueprintConditionData->CompiledFunctionName != NAME_None) { DirectorBlueprintConditionData->Function = Blueprint->GeneratedClass->FindFunctionByName(DirectorBlueprintConditionData->CompiledFunctionName); } else { DirectorBlueprintConditionData->Function = nullptr; } DirectorBlueprintConditionData->CompiledFunctionName = NAME_None; // Set the pointer to the resolve parameter field, if any. if (DirectorBlueprintConditionData->Function && !DirectorBlueprintConditionData->ConditionContextPinName.IsNone()) { FProperty* ConditionContextProp = DirectorBlueprintConditionData->Function->FindPropertyByName(DirectorBlueprintConditionData->ConditionContextPinName); DirectorBlueprintConditionData->ConditionContextProperty = ConditionContextProp; } else { DirectorBlueprintConditionData->ConditionContextProperty = nullptr; } } if (!Blueprint->bIsRegeneratingOnLoad) { MovieScene->MarkAsChanged(); MovieScene->MarkPackageDirty(); } };
158 Вызывает CompilerContext->OnFunctionListCompiled().AddLambda(OnFunctionListGenerated)
```

<a id="sym-1062009"></a>

## UMovieSceneDirectorBlueprintConditionExtension::HandleGenerateFunctionGraphs::__anon066a6f300102

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionExtension.cpp, строка 80 · function

```
UMovieSceneDirectorBlueprintConditionExtension::HandleGenerateFunctionGraphs::__anon066a6f300102(FMovieSceneDirectorBlueprintConditionData& DirectorBlueprintConditionData)
```

Лямбда AST · строки 80–101

```
78 Захват лямбды — [CompilerContext]
81 Объявляет — UEdGraphNode* Endpoint = Cast<UK2Node>(DirectorBlueprintConditionData.WeakEndpoint.Get());
82 Если (Endpoint)
85   Объявляет — FMovieSceneDirectorBlueprintEndpointCall EndpointCall;
86   Записывает в EndpointCall.Endpoint значение Endpoint
87   Если (!DirectorBlueprintConditionData.ConditionContextPinName.IsNone())
89     Вызывает EndpointCall.ExposedPinNames.Add(DirectorBlueprintConditionData.ConditionContextPinName)
91   Перебор — for (auto& Pair : DirectorBlueprintConditionData.PayloadVariables)
93     Вызывает EndpointCall.PayloadVariables.Add(Pair.Key, FMovieSceneDirectorBlueprintVariableValue{ Pair.Value.ObjectValue, Pair.Value.Value })
97   Объявляет — FMovieSceneDirectorBlueprintEntrypointResult EntrypointResult = FMovieSceneDirectorBlueprintUtils::GenerateEntryPoint(EndpointCall, CompilerContext);
98   Записывает в DirectorBlueprintConditionData.CompiledFunctionName значение EntrypointResult.CompiledFunctionName
99   Вызывает EntrypointResult.CleanUpStalePayloadVariables(DirectorBlueprintConditionData.PayloadVariables)
```

<a id="sym-1062010"></a>

## UMovieSceneDirectorBlueprintConditionExtension::HandleGenerateFunctionGraphs::__anon066a6f300202

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionExtension.cpp, строка 109 · function

```
UMovieSceneDirectorBlueprintConditionExtension::HandleGenerateFunctionGraphs::__anon066a6f300202(FKismetCompilerContext* CompilerContext)
```

Лямбда AST · строки 109–156

```
108 Захват лямбды — [WeakMovieSceneSequence]
110 Объявляет — UMovieSceneSequence* MovieSceneSequence = WeakMovieSceneSequence.Get();
111 Объявляет — UMovieScene* MovieScene = MovieSceneSequence ? MovieSceneSequence->GetMovieScene() : nullptr;
112 Если (!ensureMsgf(MovieSceneSequence, TEXT("A movie scene was garbage-collected while its director blueprint was being compiled!")))
114   Завершает вызов без значения
117 Объявляет — UBlueprint* Blueprint = CompilerContext->Blueprint;
118 Если (!Blueprint->GeneratedClass)
120   Завершает вызов без значения
123 Объявляет — TArray<FMovieSceneDirectorBlueprintConditionData*> DirectorBlueprintConditionDatas;
124 Вызывает FMovieSceneDirectorBlueprintConditionUtils::GatherDirectorBlueprintConditions(MovieScene, DirectorBlueprintConditionDatas)
125 Перебор — for (FMovieSceneDirectorBlueprintConditionData* DirectorBlueprintConditionData : DirectorBlueprintConditionDatas)
128   Если (DirectorBlueprintConditionData->CompiledFunctionName != NAME_None)
130     Записывает в DirectorBlueprintConditionData->Function значение Blueprint->GeneratedClass->FindFunctionByName(DirectorBlueprintConditionData->CompiledFunctionName)
132   Иначе
134     Записывает в DirectorBlueprintConditionData->Function значение nullptr
137   Записывает в DirectorBlueprintConditionData->CompiledFunctionName значение NAME_None
140   Если (DirectorBlueprintConditionData->Function && !DirectorBlueprintConditionData->ConditionContextPinName.IsNone())
142     Объявляет — FProperty* ConditionContextProp = DirectorBlueprintConditionData->Function->FindPropertyByName(DirectorBlueprintConditionData->ConditionContextPinName);
143     Записывает в DirectorBlueprintConditionData->ConditionContextProperty значение ConditionContextProp
145   Иначе
147     Записывает в DirectorBlueprintConditionData->ConditionContextProperty значение nullptr
151 Если (!Blueprint->bIsRegeneratingOnLoad)
153   Вызывает MovieScene->MarkAsChanged()
154   Вызывает MovieScene->MarkPackageDirty()
```

<a id="sym-1062011"></a>

## UMovieSceneDirectorBlueprintConditionExtension::BindTo

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionExtension.h, строка 33 · prototype

```
void UMovieSceneDirectorBlueprintConditionExtension::BindTo(TWeakObjectPtr<UMovieSceneSequence> InMovieSceneSequence)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062004)

Комментарий исходника

```
Bind this extension to the given sequence. This may be called multiple times, but the extension
must only be bound to one sequence.
```

<a id="sym-1062012"></a>

## UMovieSceneDirectorBlueprintConditionExtension::PostLoad

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionExtension.h, строка 37 · prototype

```
void UMovieSceneDirectorBlueprintConditionExtension::PostLoad()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062005)

<a id="sym-1062013"></a>

## UMovieSceneDirectorBlueprintConditionExtension::HandlePreloadObjectsForCompilation

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionExtension.h, строка 39 · prototype

```
void UMovieSceneDirectorBlueprintConditionExtension::HandlePreloadObjectsForCompilation(UBlueprint * OwningBlueprint)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062006)

<a id="sym-1062014"></a>

## UMovieSceneDirectorBlueprintConditionExtension::HandleGenerateFunctionGraphs

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionExtension.h, строка 40 · prototype

```
void UMovieSceneDirectorBlueprintConditionExtension::HandleGenerateFunctionGraphs(FKismetCompilerContext * CompilerContext)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062007)

<a id="sym-1062015"></a>

## UMovieSceneDirectorBlueprintConditionExtension::HandleGenerateFunctionGraphs

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionExtension.h, строка 42 · prototype

```
void UMovieSceneDirectorBlueprintConditionExtension::HandleGenerateFunctionGraphs(FKismetCompilerContext * CompilerContext,UMovieSceneSequence * MovieSceneSequence)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062008)

<a id="sym-1062016"></a>

## FMovieSceneDirectorBlueprintConditionUtils::SetEndpoint

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionUtils.cpp, строка 12 · function

```
void FMovieSceneDirectorBlueprintConditionUtils::SetEndpoint(UMovieScene * MovieScene,FMovieSceneDirectorBlueprintConditionData * DirectorBlueprintConditionData,UK2Node * NewEndpoint)
```

AST · строки 12–33

```
14 Объявляет — UK2Node* ExistingEndpoint = CastChecked<UK2Node>(DirectorBlueprintConditionData->WeakEndpoint.Get(), ECastCheckedType::NullAllowed);
15 Если (ExistingEndpoint)
17   Вызывает ExistingEndpoint->OnUserDefinedPinRenamed().RemoveAll(MovieScene)
20 Если (NewEndpoint)
22   Вызывает checkf( NewEndpoint->IsA<UK2Node_FunctionEntry>(), TEXT("Only functions are supported as dynamic binding endpoints"))
26   Вызывает NewEndpoint->OnUserDefinedPinRenamed().AddUObject(MovieScene, &UMovieScene::OnDirectorBlueprintConditionUserDefinedPinRenamed)
27   Записывает в DirectorBlueprintConditionData->WeakEndpoint значение NewEndpoint
29 Иначе
31   Записывает в DirectorBlueprintConditionData->WeakEndpoint значение nullptr
```

<a id="sym-1062017"></a>

## FMovieSceneDirectorBlueprintConditionUtils::EnsureBlueprintExtensionCreated

Source/Editor/MovieSceneTools/Private/Conditions/MovieSceneDirectorBlueprintConditionUtils.cpp, строка 35 · function

```
void FMovieSceneDirectorBlueprintConditionUtils::EnsureBlueprintExtensionCreated(UMovieSceneSequence * MovieSceneSequence,UBlueprint * Blueprint)
```

AST · строки 35–57

```
37 Если (!Blueprint)
39   Завершает вызов без значения
42 Вызывает check(MovieSceneSequence)
44 Перебор — for (const TObjectPtr<UBlueprintExtension>& Extension : Blueprint->GetExtensions())
46   Объявляет — UMovieSceneDirectorBlueprintConditionExtension* DirectorBlueprintConditionExtension = Cast<UMovieSceneDirectorBlueprintConditionExtension>(Extension);
47   Если (DirectorBlueprintConditionExtension)
49     Вызывает DirectorBlueprintConditionExtension->BindTo(MovieSceneSequence)
50     Завершает вызов без значения
54 Объявляет — UMovieSceneDirectorBlueprintConditionExtension* DirectorBlueprintConditionExtension = NewObject<UMovieSceneDirectorBlueprintConditionExtension>(Blueprint);
55 Вызывает DirectorBlueprintConditionExtension->BindTo(MovieSceneSequence)
56 Вызывает Blueprint->AddExtension(DirectorBlueprintConditionExtension)
```

<a id="sym-1062018"></a>

## FMovieScenePlatformConditionCustomization::MakeInstance

Source/Editor/MovieSceneTools/Private/Conditions/MovieScenePlatformConditionCustomization.cpp, строка 18 · function

```
TSharedRef<IDetailCustomization> FMovieScenePlatformConditionCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMovieScenePlatformConditionCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает MakeShareable(new FMovieScenePlatformConditionCustomization)
```

<a id="sym-1062019"></a>

## FMovieScenePlatformConditionCustomization::CustomizeDetails

Source/Editor/MovieSceneTools/Private/Conditions/MovieScenePlatformConditionCustomization.cpp, строка 23 · function

```
void FMovieScenePlatformConditionCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 23–130

```
25 Записывает в ValidPlatformsPropertyHandle значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMovieScenePlatformCondition, ValidPlatforms), UMovieScenePlatformCondition::StaticClass())
26 Вызывает ValidPlatformsPropertyHandle->MarkHiddenByCustomization()
27 Объявляет — IDetailCategoryBuilder& PlatformsCategory = DetailBuilder.EditCategory(TEXT("Valid Platforms"));
29 Объявляет — const TArray<const FDataDrivenPlatformInfo*>& PlatformInfos = FDataDrivenPlatformInfoRegistry::GetSortedPlatformInfos(EPlatformInfoType::TruePlatformsOnly);
31 Объявляет — auto GetComboButtonText = [this, SharedThis = StaticCastSharedRef<FMovieScenePlatformConditionCustomization>(AsShared())]() -> FText { TArray<FName> CurrentValidPlatformNames = GetCurrentValidPlatformNames(); TArray<FText> CurrentValidPlatforms; CurrentValidPlatforms.Reserve(CurrentValidPlatformNames.Num()); for (const FName& PlatformName : CurrentValidPlatformNames) { CurrentValidPlatforms.Add(FText::FromName(PlatformName)); } if (CurrentValidPlatforms.Num() > 3) { CurrentValidPlatforms.SetNum(3); CurrentValidPlatforms.Add(FText::FromString("...")); } return FText::Join(FText::FromString(", "), CurrentValidPlatforms); };
50 Операция — PlatformsCategory.AddCustomRow(LOCTEXT("ValidPlatforms", "Valid Platforms")) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("ValidPlatforms", "Valid Platforms")) .ToolTipText(LOCTEXT("ValidPlatformsTooltip", "Which platforms will pass the condition")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SComboButton) .ButtonContent() [ SNew(STextBlock) .Text_Lambda(GetComboButtonText) ] .OnGetMenuContent_Lambda([&DetailBuilder, this, SharedThis = StaticCastSharedRef<FMovieScenePlatformConditionCustomization>(AsShared()), PlatformInfos]() { TArray<FName> CurrentValidPlatformNames = GetCurrentValidPlatformNames(); SharedThis->CheckBoxList = SNew(SCheckBoxList) .OnItemCheckStateChanged(this, &FMovieScenePlatformConditionCustomization::OnPlatformCheckChanged) .IncludeGlobalCheckBoxInHeaderRow(false); for (int32 i = 0; i < PlatformInfos.Num(); ++i) { TSharedRef< SWidget > IconWidget = SNullWidget::NullWidget; FSlateIcon SlateIcon(FAppStyle::GetAppStyleSetName(), PlatformInfos[i]->GetIconStyleName(EPlatformIconSize::Normal)); const FSlateBrush* IconBrush = SlateIcon.GetIcon(); if (IconBrush->GetResourceName() != NAME_None) { IconWidget = SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(IconBrush); } const float MenuIconSize = FAppStyle::Get().GetFloat(FAppStyle::GetAppStyleSetName(), ".MenuIconSize", 16.f); SharedThis->CheckBoxList->AddItem( SNew(SHorizontalBox) // Whatever we have in the icon area goes first + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2, 0, 6, 0)) [ SNew(SBox) .Visibility(IconWidget != SNullWidget::NullWidget ? EVisibility::Visible : EVisibility::Collapsed) .WidthOverride(MenuIconSize + 2) .HeightOverride(MenuIconSize) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(MenuIconSize) .HeightOverride(MenuIconSize) [ IconWidget ] ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(FMargin(2, 0, 6, 0)) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), ISlateStyle::Join("Menu", ".Label")) .Text(FText::FromName(PlatformInfos[i]->IniPlatformName)) ], CurrentValidPlatformNames.Contains(PlatformInfos[i]->IniPlatformName)); } return SharedThis->CheckBoxList.ToSharedRef(); }) .OnMenuOpenChanged_Lambda([this, SharedThis = StaticCastSharedRef<FMovieScenePlatformConditionCustomization>(AsShared())](const bool IsOpen) { if (!IsOpen) { ValidPlatformsPropertyHandle->NotifyFinishedChangingProperties(); } }) ]
```

<a id="sym-1062020"></a>

## FMovieScenePlatformConditionCustomization::CustomizeDetails::__anond278c5000102

Source/Editor/MovieSceneTools/Private/Conditions/MovieScenePlatformConditionCustomization.cpp, строка 32 · function

```
FText FMovieScenePlatformConditionCustomization::CustomizeDetails::__anond278c5000102()
```

Лямбда AST · строки 32–48

```
31 Захват лямбды — [this, SharedThis = StaticCastSharedRef<FMovieScenePlatformConditionCustomization>(AsShared())]
33 Объявляет — TArray<FName> CurrentValidPlatformNames = GetCurrentValidPlatformNames();
34 Объявляет — TArray<FText> CurrentValidPlatforms;
35 Вызывает CurrentValidPlatforms.Reserve(CurrentValidPlatformNames.Num())
37 Перебор — for (const FName& PlatformName : CurrentValidPlatformNames)
39   Вызывает CurrentValidPlatforms.Add(FText::FromName(PlatformName))
41 Если (CurrentValidPlatforms.Num() > 3)
43   Вызывает CurrentValidPlatforms.SetNum(3)
44   Вызывает CurrentValidPlatforms.Add(FText::FromString("..."))
47 Возвращает FText::Join(FText::FromString(", "), CurrentValidPlatforms)
```

<a id="sym-1062021"></a>

## FMovieScenePlatformConditionCustomization::CustomizeDetails::__anond278c5000202

Source/Editor/MovieSceneTools/Private/Conditions/MovieScenePlatformConditionCustomization.cpp, строка 67 · function

```
FMovieScenePlatformConditionCustomization::CustomizeDetails::__anond278c5000202()
```

Лямбда AST · строки 67–121

```
66 Захват лямбды — [&DetailBuilder, this, SharedThis = StaticCastSharedRef<FMovieScenePlatformConditionCustomization>(AsShared()), PlatformInfos]
68 Объявляет — TArray<FName> CurrentValidPlatformNames = GetCurrentValidPlatformNames();
70 Записывает в SharedThis->CheckBoxList значение SNew(SCheckBoxList) .OnItemCheckStateChanged(this, &FMovieScenePlatformConditionCustomization::OnPlatformCheckChanged) .IncludeGlobalCheckBoxInHeaderRow(false)
74 Цикл — for (int32 i = 0; i < PlatformInfos.Num(); ++i)
76   Объявляет — TSharedRef< SWidget > IconWidget = SNullWidget::NullWidget;
77   Объявляет — FSlateIcon SlateIcon(FAppStyle::GetAppStyleSetName(), PlatformInfos[i]->GetIconStyleName(EPlatformIconSize::Normal));
78   Объявляет — const FSlateBrush* IconBrush = SlateIcon.GetIcon();
79   Если (IconBrush->GetResourceName() != NAME_None)
81     Записывает в IconWidget значение SNew(SImage) .ColorAndOpacity(FSlateColor::UseSubduedForeground()) .Image(IconBrush)
85   Объявляет — const float MenuIconSize = FAppStyle::Get().GetFloat(FAppStyle::GetAppStyleSetName(), ".MenuIconSize", 16.f);
87   Вызывает SharedThis->CheckBoxList->AddItem( SNew(SHorizontalBox) // Whatever we have in the icon area goes first + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(2, 0, 6, 0)) [ SNew(SBox) .Visibility(IconWidget != SNullWidget::NullWidget ? EVisibility::Visible : EVisibility::Collapsed) .WidthOverride(MenuIconSize + 2) .HeightOverride(MenuIconSize) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(MenuIconSize) .HeightOverride(MenuIconSize) [ IconWidget ] ] ] + SHorizontalBox::Slot() .FillWidth(1.0f) .Padding(FMargin(2, 0, 6, 0)) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), ISlateStyle::Join("Menu", ".Label")) .Text(FText::FromName(PlatformInfos[i]->IniPlatformName)) ], CurrentValidPlatformNames.Contains(PlatformInfos[i]->IniPlatformName))
120 Возвращает SharedThis->CheckBoxList.ToSharedRef()
```

<a id="sym-1062022"></a>

## FMovieScenePlatformConditionCustomization::CustomizeDetails::__anond278c5000302

Source/Editor/MovieSceneTools/Private/Conditions/MovieScenePlatformConditionCustomization.cpp, строка 123 · function

```
FMovieScenePlatformConditionCustomization::CustomizeDetails::__anond278c5000302(const bool IsOpen)
```

Лямбда AST · строки 123–128

```
122 Захват лямбды — [this, SharedThis = StaticCastSharedRef<FMovieScenePlatformConditionCustomization>(AsShared())]
124 Если (!IsOpen)
126   Вызывает ValidPlatformsPropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-1062023"></a>

## FMovieScenePlatformConditionCustomization::GetCurrentValidPlatformNames

Source/Editor/MovieSceneTools/Private/Conditions/MovieScenePlatformConditionCustomization.cpp, строка 132 · function

```
TArray<FName> FMovieScenePlatformConditionCustomization::GetCurrentValidPlatformNames()
```

AST · строки 132–147

```
134 Объявляет — TArray<FName> Names;
136 Объявляет — TArray<void*> RawData;
137 Вызывает ValidPlatformsPropertyHandle->AccessRawData(RawData)
139 Если (RawData.Num() > 0)
141   Если (TArray<FName>* CurrentValidPlatformNamesPtr = reinterpret_cast<TArray<FName>*>(RawData[0]))
143     Записывает в Names значение *CurrentValidPlatformNamesPtr
146 Возвращает Names
```

<a id="sym-1062024"></a>

## FMovieScenePlatformConditionCustomization::OnPlatformCheckChanged

Source/Editor/MovieSceneTools/Private/Conditions/MovieScenePlatformConditionCustomization.cpp, строка 149 · function

```
void FMovieScenePlatformConditionCustomization::OnPlatformCheckChanged(int32 Index)
```

AST · строки 149–196

```
151 Если (CheckBoxList.IsValid())
153   Объявляет — TArray<FName> CurrentValidPlatformNames = GetCurrentValidPlatformNames();
154   Объявляет — const TArray<const FDataDrivenPlatformInfo*>& PlatformInfos = FDataDrivenPlatformInfoRegistry::GetSortedPlatformInfos(EPlatformInfoType::TruePlatformsOnly);
156   Объявляет — TArray<FName> NewValidPlatformNames = CurrentValidPlatformNames;
158   Если (Index == -1)
160     Цикл — for (int32 PlatformIndex = 0; PlatformIndex < PlatformInfos.Num(); PlatformIndex++)
162       Если (CheckBoxList->IsItemChecked(PlatformIndex))
164         Вызывает NewValidPlatformNames.AddUnique(PlatformInfos[PlatformIndex]->IniPlatformName)
166       Иначе
168         Вызывает NewValidPlatformNames.Remove(PlatformInfos[PlatformIndex]->IniPlatformName)
172   Иначе
174     Если (CheckBoxList->IsItemChecked(Index))
176       Вызывает NewValidPlatformNames.Add(PlatformInfos[Index]->IniPlatformName)
178     Иначе
180       Вызывает NewValidPlatformNames.Remove(PlatformInfos[Index]->IniPlatformName)
184   Объявляет — TArray<void*> RawData;
185   Вызывает ValidPlatformsPropertyHandle->AccessRawData(RawData)
186   Если (RawData.Num() == 1)
188     Если (TArray<FName>* CurrentValidPlatformNamesPtr = reinterpret_cast<TArray<FName>*>(RawData[0]))
190       Вызывает ValidPlatformsPropertyHandle->NotifyPreChange()
191       Записывает в *CurrentValidPlatformNamesPtr значение NewValidPlatformNames
192       Вызывает ValidPlatformsPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-1062025"></a>

## FComponentConstraintChannelInterface::GetHandleSection

Source/Editor/MovieSceneTools/Private/Constraints/ComponentConstraintChannelInterface.cpp, строка 20 · function

```
UMovieSceneSection * FComponentConstraintChannelInterface::GetHandleSection(const UTransformableHandle * InHandle,const TSharedPtr<ISequencer> & InSequencer)
```

AST · строки 20–30

```
22 Если (!IsValid(InHandle) || !InHandle->IsValid())
24   Возвращает nullptr
27 Объявляет — const UTransformableComponentHandle* ComponentHandle = static_cast<const UTransformableComponentHandle*>(InHandle);
28 Объявляет — static constexpr bool bConstraintSection = false;
29 Возвращает GetComponentSection(ComponentHandle, InSequencer, bConstraintSection)
```

<a id="sym-1062026"></a>

## FComponentConstraintChannelInterface::GetHandleConstraintSection

Source/Editor/MovieSceneTools/Private/Constraints/ComponentConstraintChannelInterface.cpp, строка 32 · function

```
UMovieSceneSection * FComponentConstraintChannelInterface::GetHandleConstraintSection(const UTransformableHandle * InHandle,const TSharedPtr<ISequencer> & InSequencer)
```

AST · строки 32–42

```
34 Если (!IsValid(InHandle) || !InHandle->IsValid())
36   Возвращает nullptr
39 Объявляет — const UTransformableComponentHandle* ComponentHandle = static_cast<const UTransformableComponentHandle*>(InHandle);
40 Объявляет — static constexpr bool bConstraintSection = true;
41 Возвращает GetComponentSection(ComponentHandle, InSequencer, bConstraintSection)
```

<a id="sym-1062027"></a>

## FComponentConstraintChannelInterface::GetHandleWorld

Source/Editor/MovieSceneTools/Private/Constraints/ComponentConstraintChannelInterface.cpp, строка 44 · function

```
UWorld * FComponentConstraintChannelInterface::GetHandleWorld(UTransformableHandle * InHandle)
```

AST · строки 44–54

```
46 Если (!IsValid(InHandle) || !InHandle->IsValid())
48   Возвращает nullptr
51 Объявляет — const UTransformableComponentHandle* ComponentHandle = static_cast<const UTransformableComponentHandle*>(InHandle);
52 Объявляет — const AActor* Actor = ComponentHandle->Component->GetOwner();
53 Возвращает Actor ? Actor->GetWorld() : nullptr
```

<a id="sym-1062028"></a>

## FComponentConstraintChannelInterface::SmartConstraintKey

Source/Editor/MovieSceneTools/Private/Constraints/ComponentConstraintChannelInterface.cpp, строка 56 · function

```
bool FComponentConstraintChannelInterface::SmartConstraintKey(UTickableTransformConstraint * InConstraint,const TOptional<bool> & InOptActive,const TRange<FFrameNumber> & InTimeRange,const TSharedPtr<ISequencer> & InSequencer)
```

AST · строки 56–311

```
62 Если (!IsValid(InConstraint->ChildTRSHandle) || !InConstraint->ChildTRSHandle->IsValid() || !InSequencer.IsValid())
64   Возвращает false
67 Объявляет — const UTransformableComponentHandle* ComponentHandle = static_cast<UTransformableComponentHandle*>(InConstraint->ChildTRSHandle);
69 Объявляет — UMovieScene3DTransformSection* ConstraintSection = GetComponentSection(ComponentHandle, InSequencer, true);
70 Объявляет — UMovieScene3DTransformSection* TransformSection = GetComponentSection(ComponentHandle, InSequencer, false);
71 Если ((!ConstraintSection) || (!TransformSection))
73   Возвращает false
77 Объявляет — const bool bInfiniteInput = !InTimeRange.HasLowerBound();
78 Объявляет — const TOptional<FFrameNumber> Time = bInfiniteInput ? TOptional<FFrameNumber>() : InTimeRange.GetLowerBoundValue();
80 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("Constraints", "KeyConstraintKey", "Key Constraint Key"));
81 Вызывает TransformSection->Modify()
82 Вызывает ConstraintSection->Modify()
85 Записывает в InConstraint->bDynamicOffset значение true
88 Объявляет — const bool bHadConstraintChannel = ConstraintSection->HasConstraintChannel(InConstraint->ConstraintID);
89 Если (!bHadConstraintChannel)
92   Если (UConstraintsManager* Manager = InConstraint->GetTypedOuter<UConstraintsManager>())
94     Вызывает Manager->RemoveStaticConstraint(InConstraint)
96   Вызывает ConstraintSection->AddConstraintChannel(InConstraint)
97   Вызывает InSequencer->RecreateCurveEditor()
101 Если (FConstraintAndActiveChannel* Channel = ConstraintSection->GetConstraintChannel(InConstraint->ConstraintID))
103   Если (bInfiniteInput)
105     Вызывает ensure(Channel->ActiveChannel.GetNumKeys() == 0)
108   Объявляет — bool ActiveValueToBeSet = bInfiniteInput;
110   Если (bInfiniteInput || (CanAddKey(Channel->ActiveChannel, *Time, ActiveValueToBeSet) && (!InOptActive.IsSet() || InOptActive.GetValue() == ActiveValueToBeSet)))
112     Объявляет — const bool bNeedsCompensation = InConstraint->NeedsCompensation();
115     Объявляет — TGuardValue<bool> CompensateGuard(FMovieSceneConstraintChannelHelper::bDoNotCompensate, true);
116     Объявляет — TGuardValue<bool> RemoveConstraintGuard(FConstraintsManagerController::bDoNotRemoveConstraint, true);
119     Объявляет — const TArrayView<FMovieSceneDoubleChannel*> Channels = ComponentHandle->GetDoubleChannels(TransformSection);
120     Объявляет — TArray<FFrameNumber> FramesToCompensate;
121     Если (bNeedsCompensation)
123       Вызывает FMovieSceneConstraintChannelHelper::GetFramesToCompensate<FMovieSceneDoubleChannel>(Channel->ActiveChannel, ActiveValueToBeSet, Time, Channels, FramesToCompensate)
125     Иначе
127       Если (!bInfiniteInput)
129         Вызывает FramesToCompensate.Add(*Time)
133     Объявляет — const bool bIsActiveByDefault = Channel->ActiveChannel.GetDefault() && *Channel->ActiveChannel.GetDefault();
134     Объявляет — const bool bWasInfinite = bIsActiveByDefault && Channel->ActiveChannel.GetNumKeys() == 0;
136     Объявляет — const FFrameRate TickResolution = InSequencer->GetFocusedTickResolution();
137     Объявляет — const FFrameTime CurrentTime = InSequencer->GetLocalTime().ConvertTo(TickResolution);
138     Объявляет — const FFrameNumber CurrentFrame = CurrentTime.GetFrame();
140     Объявляет — TOptional<FFrameNumber> OptCurrentTime;
141     Объявляет — bool bPropagateRelative = true;
142     Если (!bHadConstraintChannel && ActiveValueToBeSet)
144       Если (!bInfiniteInput && !bWasInfinite)
148         Записывает в Tie(OptCurrentTime, bPropagateRelative) значение IsActiveKeyAddedBeforeCurrentTime(CurrentFrame, *Time, Channels, FramesToCompensate)
151       Иначе
151         Если (bInfiniteInput && !FramesToCompensate.IsEmpty())
154           Вызывает FramesToCompensate.Remove(CurrentFrame)
155           Вызывает FramesToCompensate.Insert(CurrentFrame, 0)
156           Записывает в OptCurrentTime значение CurrentFrame
157           Записывает в bPropagateRelative значение false
161     Объявляет — FCompensationEvaluator::FEvalParameters EvalParams(InSequencer, FramesToCompensate);
162     Записывает в EvalParams.bToActive значение ActiveValueToBeSet
163     Записывает в EvalParams.OptCurrentFrame значение OptCurrentTime
164     Записывает в EvalParams.bPropagateRelative значение bPropagateRelative
166     Если (bWasInfinite)
168       Записывает в EvalParams.bToActive значение false
170     Иначе
170       Если (bIsActiveByDefault && Time)
172         Объявляет — const TMovieSceneChannelData<const bool> ChannelData = Channel->ActiveChannel.GetData();
173         Объявляет — const TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
174         Объявляет — const TArrayView<const bool> Values = ChannelData.GetValues();
176         Объявляет — const bool bInfiniteAtLeft = *Time < Times[0] && !Values[0];
177         Записывает в EvalParams.bInfiniteAtLeft значение bInfiniteAtLeft
180     Если (bHadConstraintChannel && ActiveValueToBeSet && !bWasInfinite)
182       Объявляет — const TMovieSceneChannelData<const bool> ChannelData = Channel->ActiveChannel.GetData();
183       Если (ChannelData.GetTimes().IsEmpty() && !bInfiniteInput)
187         Записывает в EvalParams.bKeepCurrent значение !FramesToCompensate.IsEmpty() && FramesToCompensate[0] == CurrentTime.GetFrame()
192     Объявляет — FCompensationEvaluator Evaluator(InConstraint);
193     Вызывает Evaluator.ComputeLocalTransforms(GetHandleWorld(InConstraint->ChildTRSHandle), EvalParams)
194     Объявляет — TArray<FTransform>& ChildLocals = Evaluator.ChildLocals;
197     Объявляет — TArray<FMovieSceneTangentData> Tangents;
198     Объявляет — static constexpr int32 ChannelIndex = 0, NumChannels = 9;
200     Если (bNeedsCompensation && !bInfiniteInput)
202       Вызывает EvaluateTangentAtThisTime<FMovieSceneDoubleChannel>(ChannelIndex, NumChannels, TransformSection, *Time, Tangents)
205     Объявляет — const EMovieSceneTransformChannel ChannelsToKey = InConstraint->GetChannelsToKey();
208     Если (bNeedsCompensation && !bInfiniteInput)
210       Объявляет — const FFrameNumber TimeMinusOne(*Time - 1);
212       Объявляет — TArray<FTransform> TransformMinusOne({ChildLocals[0]} );
213       Если (ConstraintSection != TransformSection)
215         Вызывает RecomposeTransforms(InSequencer, ComponentHandle->Component.Get(), TransformSection, { TimeMinusOne },TransformMinusOne)
217       Вызывает MovieSceneToolHelpers::AddTransformKeys(TransformSection, { TimeMinusOne }, TransformMinusOne, ChannelsToKey)
219       Вызывает SetTangentsAtThisTime<FMovieSceneDoubleChannel>(ChannelIndex, NumChannels, TransformSection, TimeMinusOne, Tangents)
223     Если (bInfiniteInput)
225       Объявляет — constexpr bool bActiveByDefault = true;
226       Вызывает Channel->ActiveChannel.SetDefault(bActiveByDefault)
228     Иначе
230       Объявляет — TMovieSceneChannelData<bool> ChannelData = Channel->ActiveChannel.GetData();
232       Объявляет — const TArrayView<const FFrameNumber> FrameNumbers = ChannelData.GetTimes();
233       Объявляет — const bool bRemoveInfinite = bIsActiveByDefault && ActiveValueToBeSet && (FrameNumbers.IsEmpty() || *Time < FrameNumbers[0]);
235       Вызывает ChannelData.UpdateOrAddKey(*Time, ActiveValueToBeSet)
237       Если (bRemoveInfinite)
239         Вызывает Channel->ActiveChannel.RemoveDefault()
246     Если (!ChildLocals.IsEmpty())
248       Вызывает ChildLocals.RemoveAt(0)
251     Если (ConstraintSection != TransformSection)
253       Вызывает RecomposeTransforms(InSequencer, ComponentHandle->Component.Get(), TransformSection, FramesToCompensate, ChildLocals)
257     Вызывает MovieSceneToolHelpers::AddTransformKeys(TransformSection, FramesToCompensate, ChildLocals, ChannelsToKey)
260     Если (bNeedsCompensation && !bInfiniteInput)
262       Вызывает SetTangentsAtThisTime<FMovieSceneDoubleChannel>(ChannelIndex, NumChannels, TransformSection, *Time, Tangents)
267     Если (!bInfiniteInput)
269       Объявляет — TArray<FFrameNumber> TimesRemoved;
270       Вызывает CleanDuplicates(Channel->ActiveChannel, TimesRemoved)
274       Перебор — for (const FFrameNumber& TimeToRemove: TimesRemoved)
276         Объявляет — const FFrameNumber TimeMinusOne(TimeToRemove - 1);
277         Вызывает FMovieSceneConstraintChannelHelper::DeleteTransformKeys(Channels, TimeMinusOne)
283     Вызывает InConstraint->SetActive(true)
284     Вызывает InConstraint->Evaluate()
288     Объявляет — EAutoChangeMode AutoChangeMode = InSequencer->GetAutoChangeMode();
289     Если (AutoChangeMode == EAutoChangeMode::AutoKey || AutoChangeMode == EAutoChangeMode::All)
291       Вызывает InSequencer->SetAutoChangeMode(EAutoChangeMode::None)
292     Операция — ;
294     Объявляет — AActor* Actor = ComponentHandle->Component->GetOwner();
295     Объявляет — FProperty* TransformProperty = FindFProperty<FProperty>(USceneComponent::StaticClass(), USceneComponent::GetRelativeLocationPropertyName());
296     Объявляет — FEditPropertyChain PropertyChain;
297     Вызывает PropertyChain.AddHead(TransformProperty)
298     Вызывает FCoreUObjectDelegates::OnPreObjectPropertyChanged.Broadcast(Actor, PropertyChain)
299     Объявляет — FPropertyChangedEvent PropertyChangedEvent(TransformProperty, EPropertyChangeType::ValueSet);
300     Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(Actor, PropertyChangedEvent)
301     Вызывает InSequencer->RequestEvaluate()
303     Если (AutoChangeMode == EAutoChangeMode::AutoKey || AutoChangeMode == EAutoChangeMode::All)
305       Вызывает InSequencer->SetAutoChangeMode(AutoChangeMode)
307     Возвращает true
310 Возвращает false
```

<a id="sym-1062029"></a>

## FComponentConstraintChannelInterface::AddHandleTransformKeys

Source/Editor/MovieSceneTools/Private/Constraints/ComponentConstraintChannelInterface.cpp, строка 313 · function

```
void FComponentConstraintChannelInterface::AddHandleTransformKeys(const TSharedPtr<ISequencer> & InSequencer,const UTransformableHandle * InHandle,const TArray<FFrameNumber> & InFrames,const TArray<FTransform> & InTransforms,const EMovieSceneTransformChannel & InChannels)
```

AST · строки 313–359

```
320 Вызывает ensure(InTransforms.Num())
322 Если (!IsValid(InHandle) || !InHandle->IsValid())
324   Завершает вызов без значения
327 Объявляет — const UTransformableComponentHandle* Handle = static_cast<const UTransformableComponentHandle*>(InHandle);
328 Объявляет — AActor* Actor = Handle->Component->GetOwner();
329 Если (!Actor)
331   Завершает вызов без значения
334 Объявляет — const FGuid Guid = InSequencer->GetHandleToObject(Actor, true);
335 Если (!Guid.IsValid())
337   Завершает вызов без значения
340 Объявляет — UMovieScene3DTransformSection* TransformSection = GetComponentSection(Handle, InSequencer, false);
341 Если (!TransformSection)
343   Завершает вызов без значения
346 Объявляет — const UMovieScene* MovieScene = InSequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
348 Объявляет — const UMovieScene3DTransformSection* ConstraintSection = GetComponentSection(Handle, InSequencer, true);
349 Если (ConstraintSection && TransformSection != ConstraintSection)
351   Объявляет — TArray<FTransform> Transforms(InTransforms);
352   Вызывает RecomposeTransforms(InSequencer, Handle->Component.Get(), TransformSection, InFrames, Transforms)
353   Вызывает Handle->AddTransformKeys(InFrames, Transforms, InChannels, MovieScene->GetTickResolution(), TransformSection, true)
355 Иначе
357   Вызывает Handle->AddTransformKeys(InFrames, InTransforms, InChannels, MovieScene->GetTickResolution(), TransformSection, true)
```

<a id="sym-1062030"></a>

## FComponentConstraintChannelInterface::GetComponentSection

Source/Editor/MovieSceneTools/Private/Constraints/ComponentConstraintChannelInterface.cpp, строка 361 · function

```
UMovieScene3DTransformSection * FComponentConstraintChannelInterface::GetComponentSection(const UTransformableComponentHandle * InHandle,const TSharedPtr<ISequencer> & InSequencer,const bool bIsConstraint)
```

AST · строки 361–449

```
364 Если (!IsValid(InHandle) || !InHandle->IsValid())
366   Возвращает nullptr
369 Объявляет — AActor* Actor = InHandle->Component->GetOwner();
370 Если (!Actor)
372   Возвращает nullptr
375 Объявляет — const FGuid Guid = InSequencer->GetHandleToObject(Actor, true);
376 Если (!Guid.IsValid())
378   Возвращает nullptr
382 Объявляет — const FTransform DefaultTransform = InHandle->GetLocalTransform();
383 Если (!bIsConstraint)
385   Возвращает MovieSceneToolHelpers::GetTransformSection(InSequencer.Get(), Guid, DefaultTransform)
388 Объявляет — const UMovieSceneSequence* MovieSceneSequence = InSequencer ? InSequencer->GetFocusedMovieSceneSequence() : nullptr;
389 Объявляет — UMovieScene* MovieScene = MovieSceneSequence ? MovieSceneSequence->GetMovieScene() : nullptr;
390 Если (!MovieScene)
392   Возвращает nullptr
395 Объявляет — UMovieScene3DTransformTrack* TransformTrack = MovieScene->FindTrack<UMovieScene3DTransformTrack>(Guid);
396 Если (!TransformTrack)
398   Вызывает MovieScene->Modify()
399   Записывает в TransformTrack значение MovieScene->AddTrack<UMovieScene3DTransformTrack>(Guid)
401 Вызывает TransformTrack->Modify()
403 Объявляет — static constexpr FFrameNumber Frame0;
404 Объявляет — bool bSectionAdded = false;
406 Объявляет — const TArray<UMovieSceneSection*>& AllSections = TransformTrack->GetAllSections();
407 Объявляет — UMovieScene3DTransformSection* TransformSection = AllSections.IsEmpty() ? Cast<UMovieScene3DTransformSection>(TransformTrack->FindOrAddSection(Frame0, bSectionAdded)) : Cast<UMovieScene3DTransformSection>(AllSections[0]);
410 Если (!TransformSection)
412   Возвращает nullptr
415 Вызывает TransformSection->Modify()
416 Если (bSectionAdded)
418   Вызывает TransformSection->SetRange(TRange<FFrameNumber>::All())
420   Объявляет — const FMovieSceneChannelProxy& SectionChannelProxy = TransformSection->GetChannelProxy();
421   Объявляет — const TMovieSceneChannelHandle<FMovieSceneDoubleChannel> DoubleChannels[] = { SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Location.X"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Location.Y"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Location.Z"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Rotation.X"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Rotation.Y"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Rotation.Z"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Scale.X"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Scale.Y"), SectionChannelProxy.GetChannelByName<FMovieSceneDoubleChannel>("Scale.Z") };
433   Объявляет — const FVector Location0 = DefaultTransform.GetLocation();
434   Объявляет — const FRotator Rotation0 = DefaultTransform.GetRotation().Rotator();
435   Объявляет — const FVector Scale3D0 = DefaultTransform.GetScale3D();
436   Объявляет — const FTransform::FReal DefaultValues[] = { Location0.X, Location0.Y, Location0.Z, Rotation0.Roll, Rotation0.Pitch, Rotation0.Yaw, Scale3D0.X, Scale3D0.Y, Scale3D0.Z };
439   Цикл — for (int32 Index = 0; Index < 9; Index++)
441     Если (FMovieSceneDoubleChannel* Channel = DoubleChannels[Index].Get())
443       Вызывает Channel->SetDefault(DefaultValues[Index])
448 Возвращает TransformSection
```

<a id="sym-1062031"></a>

## FComponentConstraintChannelInterface::RecomposeTransforms

Source/Editor/MovieSceneTools/Private/Constraints/ComponentConstraintChannelInterface.cpp, строка 451 · function

```
void FComponentConstraintChannelInterface::RecomposeTransforms(const TSharedPtr<ISequencer> & InSequencer,USceneComponent * SceneComponent,UMovieSceneSection * Section,const TArray<FFrameNumber> & InFrames,TArray<FTransform> & InOutTransforms) const
```

AST · строки 451–556

```
455 Объявляет — using namespace UE::MovieScene;
457 Объявляет — FMovieSceneRootEvaluationTemplateInstance& EvaluationTemplate = InSequencer->GetEvaluationTemplate();
458 Объявляет — UMovieSceneEntitySystemLinker* EntityLinker = EvaluationTemplate.GetEntitySystemLinker();
459 Если (!EntityLinker)
461   Завершает вызов без значения
464 Объявляет — UMovieScenePropertyInstantiatorSystem* System = EntityLinker->FindSystem<UMovieScenePropertyInstantiatorSystem>();
465 Если (!System)
467   Завершает вызов без значения
470 Объявляет — TGuardValue<FEntityManager*> DebugVizGuard(GEntityManagerForDebuggingVisualizers, &EntityLinker->EntityManager);
471 Объявляет — TArray<FMovieSceneEntityID> ImportedEntityIDs;
472 Вызывает EvaluationTemplate.FindEntitiesFromOwner(Section, InSequencer->GetFocusedTemplateID(), ImportedEntityIDs)
473 Если (ImportedEntityIDs.Num())
475   Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
476   Объявляет — FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
478   Объявляет — UMovieScene* MovieScene = InSequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
479   Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
480   Объявляет — const EMovieScenePlayerStatus::Type PlaybackStatus = InSequencer->GetPlaybackStatus();
482   Объявляет — TArray<FMovieSceneEntityID> EntityIDs;
483   Объявляет — FDecompositionQuery Query;
484   Записывает в Query.Object значение SceneComponent
485   Записывает в Query.bConvertFromSourceEntityIDs значение false
486   Объявляет — FMovieSceneSequenceTransform RootToLocalTransform = InSequencer->GetFocusedMovieSceneSequenceTransformUnwarped();
487   Объявляет — FMovieSceneInverseSequenceTransform LocalToRootTransform = RootToLocalTransform.Inverse();
490   Цикл — for (int32 Index = 0; Index < InFrames.Num(); ++Index)
492     Объявляет — TOptional<FFrameTime> RootTime = LocalToRootTransform.TryTransformTime(InFrames[Index]);
493     Если (!RootTime)
495       Переходит к следующей итерации — continue;
498     Объявляет — const FMovieSceneEvaluationRange EvaluationRange = FMovieSceneEvaluationRange(RootTime.GetValue(), TickResolution);
499     Объявляет — const FMovieSceneContext Context = FMovieSceneContext(EvaluationRange, PlaybackStatus).SetHasJumped(true);
501     Вызывает EvaluationTemplate.EvaluateSynchronousBlocking(Context)
503     Если (EntityIDs.IsEmpty())
507       Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(BuiltInComponents->ParentEntity) .Read(BuiltInComponents->BoundObject) .FilterAll({ TrackComponents->ComponentTransform.PropertyTag }) .Iterate_PerEntity( &EntityLinker->EntityManager, [SceneComponent, ImportedEntityIDs, &EntityIDs](FMovieSceneEntityID EntityID, FMovieSceneEntityID ParentEntityID, UObject* BoundObject) { if (SceneComponent == BoundObject && ImportedEntityIDs.Contains(ParentEntityID)) { EntityIDs.Add(EntityID); } })
521       Записывает в Query.Entities значение MakeArrayView(EntityIDs)
524     Объявляет — FTransform& Transform = InOutTransforms[Index];
526     Объявляет — const FIntermediate3DTransform CurrentValue(Transform.GetTranslation(), Transform.GetRotation().Rotator(), Transform.GetScale3D());
528     Объявляет — TRecompositionResult<FIntermediate3DTransform> TransformData = System->RecomposeBlendOperational(TrackComponents->ComponentTransform, Query, CurrentValue);
530     Объявляет — double CurrentTransformChannels[9] = { 0, 0, 0, 0, 0, 0, 0, 0, 0 };
531     Объявляет — EMovieSceneTransformChannel ChannelsObtained(EMovieSceneTransformChannel::None);
532     Вызывает check(EntityIDs.Num() == TransformData.Values.Num())
533     Цикл — for (int32 EntityIndex = 0; EntityIndex < TransformData.Values.Num(); ++EntityIndex)
535       Объявляет — const FMovieSceneEntityID& EntityID = EntityIDs[EntityIndex];
537       Объявляет — const FIntermediate3DTransform& EntityTransformData = TransformData.Values[EntityIndex];
538       Объявляет — FComponentMask EntityType = EntityLinker->EntityManager.GetEntityType(EntityID);
539       Цикл — for (int32 CompositeIndex = 0; CompositeIndex < 9; ++CompositeIndex)
541         Объявляет — EMovieSceneTransformChannel ChannelMask = (EMovieSceneTransformChannel)(1 << CompositeIndex);
542         Если (!EnumHasAnyFlags(ChannelsObtained, ChannelMask) && EntityType.Contains(BuiltInComponents->DoubleResult[CompositeIndex]))
544           Вызывает EnumAddFlags(ChannelsObtained, (EMovieSceneTransformChannel)(1 << CompositeIndex))
545           Записывает в CurrentTransformChannels[CompositeIndex] значение EntityTransformData[CompositeIndex]
550     Записывает в Transform значение FTransform( FRotator(CurrentTransformChannels[4], CurrentTransformChannels[5], CurrentTransformChannels[3]), // pitch yaw roll FVector(CurrentTransformChannels[0], CurrentTransformChannels[1], CurrentTransformChannels[2]), FVector(CurrentTransformChannels[6], CurrentTransformChannels[7], CurrentTransformChannels[8]))
```

<a id="sym-1062032"></a>

## FComponentConstraintChannelInterface::RecomposeTransforms::__anon6de9d74d0102

Source/Editor/MovieSceneTools/Private/Constraints/ComponentConstraintChannelInterface.cpp, строка 515 · function

```
FComponentConstraintChannelInterface::RecomposeTransforms::__anon6de9d74d0102(FMovieSceneEntityID EntityID, FMovieSceneEntityID ParentEntityID, UObject* BoundObject)
```

Лямбда AST · строки 515–520

```
514 Захват лямбды — [SceneComponent, ImportedEntityIDs, &EntityIDs]
516 Если (SceneComponent == BoundObject && ImportedEntityIDs.Contains(ParentEntityID))
518   Вызывает EntityIDs.Add(EntityID)
```

<a id="sym-1062033"></a>

## FComponentConstraintChannelInterface::UnregisterTrack

Source/Editor/MovieSceneTools/Private/Constraints/ComponentConstraintChannelInterface.cpp, строка 558 · function

```
void FComponentConstraintChannelInterface::UnregisterTrack(UMovieSceneTrack * InTrack,UWorld * InWorld)
```

AST · строки 558–577

```
560 Вызывает ITransformConstraintChannelInterface::UnregisterTrack(InTrack, InWorld)
562 Объявляет — UMovieScene3DTransformTrack* TransformTrack = Cast<UMovieScene3DTransformTrack>(InTrack);
563 Если (!TransformTrack)
565   Завершает вызов без значения
568 Объявляет — const TArray<UMovieSceneSection*>& AllSections = TransformTrack->GetAllSections();
569 Объявляет — UMovieScene3DTransformSection* Section = AllSections.IsEmpty() ? nullptr : Cast<UMovieScene3DTransformSection>(AllSections[0]);
571 Если (!Section)
573   Завершает вызов без значения
576 Вызывает UnregisterConstraints(Section, InWorld)
```

<a id="sym-1062034"></a>

## FComponentConstraintChannelInterface::~FComponentConstraintChannelInterface

Source/Editor/MovieSceneTools/Private/Constraints/ComponentConstraintChannelInterface.h, строка 17 · prototype

```
FComponentConstraintChannelInterface::~FComponentConstraintChannelInterface()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1062035"></a>

## FComponentConstraintChannelInterface::GetHandleSection

Source/Editor/MovieSceneTools/Private/Constraints/ComponentConstraintChannelInterface.h, строка 20 · prototype

```
UMovieSceneSection * FComponentConstraintChannelInterface::GetHandleSection(const UTransformableHandle * InHandle,const TSharedPtr<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062025)

Комментарий исходника

```
Get the UMovieScene3DTransformSection from the component.
```

<a id="sym-1062036"></a>

## FComponentConstraintChannelInterface::GetHandleConstraintSection

Source/Editor/MovieSceneTools/Private/Constraints/ComponentConstraintChannelInterface.h, строка 21 · prototype

```
UMovieSceneSection * FComponentConstraintChannelInterface::GetHandleConstraintSection(const UTransformableHandle * InHandle,const TSharedPtr<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062026)

<a id="sym-1062037"></a>

## FComponentConstraintChannelInterface::GetHandleWorld

Source/Editor/MovieSceneTools/Private/Constraints/ComponentConstraintChannelInterface.h, строка 24 · prototype

```
UWorld * FComponentConstraintChannelInterface::GetHandleWorld(UTransformableHandle * InHandle)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062027)

Комментарий исходника

```
Get the world from the component.
```

<a id="sym-1062038"></a>

## FComponentConstraintChannelInterface::SmartConstraintKey

Source/Editor/MovieSceneTools/Private/Constraints/ComponentConstraintChannelInterface.h, строка 27 · prototype

```
bool FComponentConstraintChannelInterface::SmartConstraintKey(UTickableTransformConstraint * InConstraint,const TOptional<bool> & InOptActive,const TRange<FFrameNumber> & InTimeRange,const TSharedPtr<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062028)

Комментарий исходника

```
Add an active/inactive key to the constraint channel if needed and does the transform compensation on the component's transform channels.
```

<a id="sym-1062039"></a>

## FComponentConstraintChannelInterface::AddHandleTransformKeys

Source/Editor/MovieSceneTools/Private/Constraints/ComponentConstraintChannelInterface.h, строка 32 · prototype

```
void FComponentConstraintChannelInterface::AddHandleTransformKeys(const TSharedPtr<ISequencer> & InSequencer,const UTransformableHandle * InHandle,const TArray<FFrameNumber> & InFrames,const TArray<FTransform> & InLocalTransforms,const EMovieSceneTransformChannel & InChannels)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062029)

Комментарий исходника

```
Add keys on the component's transform channels.
```

<a id="sym-1062040"></a>

## FComponentConstraintChannelInterface::UnregisterTrack

Source/Editor/MovieSceneTools/Private/Constraints/ComponentConstraintChannelInterface.h, строка 40 · prototype

```
void FComponentConstraintChannelInterface::UnregisterTrack(UMovieSceneTrack * InTrack,UWorld * InWorld)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062033)

<a id="sym-1062041"></a>

## FComponentConstraintChannelInterface::GetComponentSection

Source/Editor/MovieSceneTools/Private/Constraints/ComponentConstraintChannelInterface.h, строка 43 · prototype

```
UMovieScene3DTransformSection * FComponentConstraintChannelInterface::GetComponentSection(const UTransformableComponentHandle * InHandle,const TSharedPtr<ISequencer> & InSequencer,const bool bInConstraint)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062030)

<a id="sym-1062042"></a>

## FComponentConstraintChannelInterface::RecomposeTransforms

Source/Editor/MovieSceneTools/Private/Constraints/ComponentConstraintChannelInterface.h, строка 45 · prototype

```
void FComponentConstraintChannelInterface::RecomposeTransforms(const TSharedPtr<ISequencer> & InSequencer,USceneComponent * SceneComponent,UMovieSceneSection * Section,const TArray<FFrameNumber> & InFrames,TArray<FTransform> & InOutTransforms) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062031)

<a id="sym-1062043"></a>

## FCompensationEvaluator::FCompensationEvaluator

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 34 · function

```
FCompensationEvaluator::FCompensationEvaluator(UTickableTransformConstraint * InConstraint)
```

AST · строки 34–37

```
35 Инициализирует — : Constraint(InConstraint) , Handle(InConstraint ? InConstraint->ChildTRSHandle : nullptr)
37 Пустое тело функции.
```

<a id="sym-1062044"></a>

## FCompensationEvaluator::ComputeLocalTransforms

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 39 · function

```
void FCompensationEvaluator::ComputeLocalTransforms(UWorld * InWorld,const FEvalParameters & InEvalParams)
```

AST · строки 39–287

```
41 Объявляет — using namespace UE::TransformConstraintUtil;
43 Если (!Constraint || !Handle || !InEvalParams.IsValid())
45   Завершает вызов без значения
48 Операция — using ConstraintPtr = TWeakObjectPtr<UTickableConstraint>;
49 Объявляет — const TArray< ConstraintPtr > Constraints = GetHandleTransformConstraints(InWorld);
50 Если (Constraints.IsEmpty())
52   Завершает вызов без значения
55 Объявляет — const TArray<ConstraintPtr> ConstraintsMinusThis = Constraints.FilterByPredicate([this](const ConstraintPtr& InConstraint) { return InConstraint != Constraint; });
61 Объявляет — auto GetLastActiveConstraint = [ConstraintsMinusThis]() { // find last active constraint in the list that is different than the one we want to compensate for const int32 LastActiveIndex = GetLastActiveConstraintIndex(ConstraintsMinusThis); // if found, return its parent global transform return LastActiveIndex > INDEX_NONE ? Cast<UTickableTransformConstraint>(ConstraintsMinusThis[LastActiveIndex]) : nullptr; };
70 Объявляет — bool bShouldPrepareParent = false;
71 Если (TransformableHandleUtils::SkipTicking())
73   Объявляет — USceneComponent* ChildComponent = TransformableHandleUtils::GetTarget<USceneComponent>(Handle);
74   Объявляет — USceneComponent* ParentComponent = TransformableHandleUtils::GetTarget<USceneComponent>(Constraint->ParentTRSHandle);
75   Если (ParentComponent && ParentComponent != ChildComponent)
77     Записывает в bShouldPrepareParent значение [](const USceneComponent* Component) { while (Component) { if (Component->IsA<USkeletalMeshComponent>()) { return true; } Component = Component->GetAttachParent(); } return false; }(ParentComponent)
92 Объявляет — ISequencer* Sequencer = InEvalParams.Sequencer;
93 Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
94 Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
95 Объявляет — const EMovieScenePlayerStatus::Type PlaybackStatus = Sequencer->GetPlaybackStatus();
97 Объявляет — const TConstArrayView<FFrameNumber> Frames(InEvalParams.Frames);
98 Объявляет — const int32 NumFrames = Frames.Num();
101 Объявляет — const FTransform CurrentLocal = Handle->GetLocalTransform();
102 Объявляет — const FTransform CurrentGlobal = Handle->GetGlobalTransform();
103 Объявляет — const FTransform CurrentSpaceGlobal = Constraint->GetParentGlobalTransform();
104 Объявляет — const FTransform CurrentRelative = ComputeRelativeTransform(CurrentLocal, CurrentGlobal, CurrentSpaceGlobal, Constraint);
107 Вызывает ChildLocals.SetNum(NumFrames + 1)
108 Вызывает ChildGlobals.SetNum(NumFrames + 1)
109 Вызывает SpaceGlobals.SetNum(NumFrames + 1)
112 Объявляет — TGuardValue<ITransaction*> TransactionGuard(GUndo, nullptr);
114 Объявляет — const FMovieSceneToolsAnimationBakingWrapper BakingWrapper(MovieScene);
115 Вызывает BakingWrapper.Start()
118 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(InWorld);
119 Объявляет — static constexpr bool bSorted = true;
120 Объявляет — const TArray<ConstraintPtr> AllConstraints = Controller.GetAllConstraints(bSorted);
122 Объявляет — FMovieSceneInverseSequenceTransform LocalToRootTransform = Sequencer->GetFocusedMovieSceneSequenceTransformUnwarped().Inverse();
124 Объявляет — const bool bCreatedBeforeCurrentFrame = InEvalParams.OptCurrentFrame.IsSet();
125 Объявляет — const bool bPropagateRelative = InEvalParams.bPropagateRelative;
127 Цикл — for (int32 Index = 0; Index < NumFrames + 1; ++Index)
129   Объявляет — FFrameNumber FrameNumber = (Index == 0) ? Frames[0] - 1 : Frames[Index - 1];
130   Объявляет — TOptional<FFrameTime> RootTime = LocalToRootTransform.TryTransformTime(FrameNumber);
131   Если (!RootTime)
133     Переходит к следующей итерации — continue;
136   Записывает в FrameNumber значение RootTime->GetFrame()
140   Объявляет — const FMovieSceneEvaluationRange EvaluationRange = FMovieSceneEvaluationRange(FFrameTime(FrameNumber), TickResolution);
141   Объявляет — const FMovieSceneContext Context = FMovieSceneContext(EvaluationRange, PlaybackStatus).SetHasJumped(true);
143   Вызывает BakingWrapper.PreEvaluate(FrameNumber)
145   Вызывает Sequencer->GetEvaluationTemplate().EvaluateSynchronousBlocking(Context)
147   Если (bShouldPrepareParent)
149     Объявляет — constexpr bool bRecursive = true;
150     Объявляет — USceneComponent* ParentComponent = TransformableHandleUtils::GetTarget<USceneComponent>(Constraint->ParentTRSHandle);
151     Вызывает TransformableHandleUtils::MarkComponentForEvaluation(ParentComponent, bRecursive)
155   Вызывает UE::Anim::Constraints::EvaluateConstraints(AllConstraints)
157   Вызывает BakingWrapper.PostEvaluate(FrameNumber)
160   Объявляет — FTransform& ChildLocal = ChildLocals[Index];
161   Объявляет — FTransform& ChildGlobal = ChildGlobals[Index];
162   Объявляет — FTransform& SpaceGlobal = SpaceGlobals[Index];
164   Если (InEvalParams.bKeepCurrent && Index < 2)
166     Записывает в ChildGlobal значение CurrentGlobal
168   Иначе
171     Записывает в ChildLocal значение Handle->GetLocalTransform()
172     Вызывает Handle->PreEvaluate()
173     Записывает в ChildGlobal значение Handle->GetGlobalTransform()
176   Объявляет — const UTickableTransformConstraint* LastConstraint = GetLastActiveConstraint();
179   Если (InEvalParams.bToActive)
183     Если (Index == 0)
185       Если (bCreatedBeforeCurrentFrame)
187         Объявляет — const FFrameNumber CurrentFrame = *InEvalParams.OptCurrentFrame;
188         Если ((bPropagateRelative && FrameNumber < CurrentFrame) || FrameNumber == CurrentFrame)
190           Записывает в SpaceGlobal значение Constraint->GetParentGlobalTransform()
191           Вызывает Handle->SetGlobalTransform(CurrentRelative * SpaceGlobal)
192           Вызывает Handle->PreEvaluate()
193           Записывает в ChildLocal значение Handle->GetLocalTransform()
194           Записывает в ChildGlobal значение Handle->GetGlobalTransform()
196           Если (LastConstraint)
198             Записывает в SpaceGlobal значение LastConstraint->GetParentGlobalTransform()
199             Если (TOptional<FTransform> Relative = GetConstraintsRelativeTransform(ConstraintsMinusThis, ChildLocal, ChildGlobal))
201               Записывает в ChildLocal значение *Relative
206       Иначе
206         Если (LastConstraint)
208           Записывает в SpaceGlobal значение LastConstraint->GetParentGlobalTransform()
209           Если (TOptional<FTransform> Relative = GetConstraintsRelativeTransform(ConstraintsMinusThis, ChildLocal, ChildGlobal))
211             Записывает в ChildLocal значение *Relative
214         Иначе
214           Если (InEvalParams.bKeepCurrent)
216             Записывает в ChildLocal значение CurrentLocal
219     Иначе
221       Если (InEvalParams.bInfiniteAtLeft)
223         Если (Index == 1)
225           Записывает в SpaceGlobal значение Constraint->GetParentGlobalTransform()
226           Записывает в ChildLocal значение ComputeRelativeTransform(ChildLocal, ChildGlobal, SpaceGlobal, Constraint)
228         Иначе
230           Если (LastConstraint)
232             Записывает в SpaceGlobal значение LastConstraint->GetParentGlobalTransform()
233             Если (TOptional<FTransform> Relative = GetConstraintsRelativeTransform(ConstraintsMinusThis, ChildLocal, ChildGlobal))
235               Записывает в ChildLocal значение *Relative
240       Иначе
240         Если (bCreatedBeforeCurrentFrame)
242           Объявляет — const FFrameNumber CurrentFrame = *InEvalParams.OptCurrentFrame;
243           Если ((bPropagateRelative && FrameNumber < CurrentFrame) || FrameNumber == CurrentFrame)
245             Записывает в ChildLocal значение CurrentRelative
247           Иначе
249             Записывает в SpaceGlobal значение Constraint->GetParentGlobalTransform()
250             Записывает в ChildLocal значение ComputeRelativeTransform(ChildLocal, ChildGlobal, SpaceGlobal, Constraint)
253         Иначе
255           Записывает в SpaceGlobal значение Constraint->GetParentGlobalTransform()
256           Записывает в ChildLocal значение ComputeRelativeTransform(ChildLocal, ChildGlobal, SpaceGlobal, Constraint)
260   Иначе
264     Если (Index == 0)
266       Записывает в SpaceGlobal значение Constraint->GetParentGlobalTransform()
267       Записывает в ChildLocal значение ComputeRelativeTransform(ChildLocal, ChildGlobal, SpaceGlobal, Constraint)
269     Иначе
271       Если (LastConstraint)
273         Записывает в SpaceGlobal значение LastConstraint->GetParentGlobalTransform()
274         Если (TOptional<FTransform> Relative = GetConstraintsRelativeTransform(ConstraintsMinusThis, ChildLocal, ChildGlobal))
276           Записывает в ChildLocal значение *Relative
283 Вызывает BakingWrapper.Stop()
286 Вызывает Sequencer->ForceEvaluate()
```

<a id="sym-1062045"></a>

## FCompensationEvaluator::ComputeLocalTransforms::__anonc65a8e370102

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 56 · function

```
FCompensationEvaluator::ComputeLocalTransforms::__anonc65a8e370102(const ConstraintPtr& InConstraint)
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — [this]
57 Возвращает InConstraint != Constraint
```

<a id="sym-1062046"></a>

## FCompensationEvaluator::ComputeLocalTransforms::__anonc65a8e370202

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 62 · function

```
FCompensationEvaluator::ComputeLocalTransforms::__anonc65a8e370202()
```

Лямбда AST · строки 62–68

```
61 Захват лямбды — [ConstraintsMinusThis]
64 Объявляет — const int32 LastActiveIndex = GetLastActiveConstraintIndex(ConstraintsMinusThis);
67 Возвращает LastActiveIndex > INDEX_NONE ? Cast<UTickableTransformConstraint>(ConstraintsMinusThis[LastActiveIndex]) : nullptr
```

<a id="sym-1062047"></a>

## FCompensationEvaluator::ComputeLocalTransforms::__anonc65a8e370302

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 78 · function

```
FCompensationEvaluator::ComputeLocalTransforms::__anonc65a8e370302(const USceneComponent* Component)
```

Лямбда AST · строки 78–88

```
77 Захват лямбды — []
79 Цикл с условием — while (Component)
81   Если (Component->IsA<USkeletalMeshComponent>())
83     Возвращает true
85   Записывает в Component значение Component->GetAttachParent()
87 Возвращает false
```

<a id="sym-1062048"></a>

## FCompensationEvaluator::ComputeLocalTransformsForBaking

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 289 · function

```
void FCompensationEvaluator::ComputeLocalTransformsForBaking(UWorld * InWorld,const FEvalParameters & InEvalParams)
```

AST · строки 289–405

```
291 Если (!InEvalParams.IsValid())
293   Завершает вызов без значения
296 Если (!IsValid(Handle) || !Handle->IsValid())
298   Завершает вызов без значения
301 Операция — using ConstraintPtr = TWeakObjectPtr<UTickableConstraint>;
302 Объявляет — const TArray< ConstraintPtr > Constraints = GetHandleTransformConstraints(InWorld);
304 Объявляет — const TArray< ConstraintPtr > ConstraintsMinusThis = Constraints.FilterByPredicate([this](const ConstraintPtr& InConstraint) { return InConstraint != Constraint; });
310 Объявляет — auto GetLastActiveConstraint = [ConstraintsMinusThis]() { // find last active constraint in the list that is different than the one we want to compensate for const int32 LastActiveIndex = UE::TransformConstraintUtil::GetLastActiveConstraintIndex(ConstraintsMinusThis); // if found, return its parent global transform return LastActiveIndex > INDEX_NONE ? Cast<UTickableTransformConstraint>(ConstraintsMinusThis[LastActiveIndex]) : nullptr; };
319 Объявляет — ISequencer* Sequencer = InEvalParams.Sequencer;
320 Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
321 Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
322 Объявляет — const EMovieScenePlayerStatus::Type PlaybackStatus = Sequencer->GetPlaybackStatus();
324 Объявляет — const TConstArrayView<FFrameNumber> Frames(InEvalParams.Frames);
325 Объявляет — const int32 NumFrames = Frames.Num();
327 Вызывает ChildLocals.SetNum(NumFrames)
328 Вызывает ChildGlobals.SetNum(NumFrames)
329 Вызывает SpaceGlobals.SetNum(NumFrames)
332 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(InWorld);
333 Объявляет — static constexpr bool bSorted = true;
334 Объявляет — const TArray<ConstraintPtr> AllConstraints = Controller.GetAllConstraints(bSorted);
337 Объявляет — TGuardValue<ITransaction*> TransactionGuard(GUndo, nullptr);
339 Объявляет — const FMovieSceneToolsAnimationBakingWrapper BakingWrapper(MovieScene);
340 Вызывает BakingWrapper.Start()
342 Объявляет — FMovieSceneInverseSequenceTransform LocalToRootTransform = Sequencer->GetFocusedMovieSceneSequenceTransformUnwarped().Inverse();
345 Объявляет — const float DisplayRate = static_cast<float>(MovieScene->GetDisplayRate().AsDecimal());
346 Объявляет — const float DeltaTime = DisplayRate > 0.f ? 1.f / DisplayRate : 1.f / 30.f;
348 Цикл — for (int32 Index = 0; Index < NumFrames; ++Index)
350   Объявляет — TOptional<FFrameTime> RootTime = LocalToRootTransform.TryTransformTime(Frames[Index]);
351   Если (!RootTime)
353     Переходит к следующей итерации — continue;
356   Объявляет — FFrameNumber FrameNumber = RootTime->GetFrame();
359   Объявляет — const FMovieSceneEvaluationRange EvaluationRange = FMovieSceneEvaluationRange(FFrameTime(FrameNumber), TickResolution);
360   Объявляет — const FMovieSceneContext Context = FMovieSceneContext(EvaluationRange, PlaybackStatus).SetHasJumped(true);
362   Вызывает BakingWrapper.PreEvaluate(FrameNumber)
364   Вызывает Sequencer->GetEvaluationTemplate().EvaluateSynchronousBlocking(Context)
368   Объявляет — const UE::Anim::FEvaluationForCachingScope CachingScope(DeltaTime);
369   Вызывает UE::Anim::Constraints::EvaluateConstraints(AllConstraints)
372   Вызывает BakingWrapper.PostEvaluate(FrameNumber)
374   Объявляет — FTransform& ChildLocal = ChildLocals[Index];
375   Объявляет — FTransform& ChildGlobal = ChildGlobals[Index];
376   Объявляет — FTransform& SpaceGlobal = SpaceGlobals[Index];
379   Записывает в ChildLocal значение Handle->GetLocalTransform()
380   Записывает в ChildGlobal значение Handle->GetGlobalTransform()
383   Если (const UTickableTransformConstraint* LastConstraint = GetLastActiveConstraint())
385     Записывает в SpaceGlobal значение LastConstraint->GetParentGlobalTransform()
386     Объявляет — TOptional<FTransform> Relative = UE::TransformConstraintUtil::GetConstraintsRelativeTransform(ConstraintsMinusThis, ChildLocal, ChildGlobal);
388     Если (Relative)
390       Записывает в ChildLocal значение *Relative
395 Вызывает BakingWrapper.Stop()
398 Объявляет — const bool bIsValidAfterBaking = IsValid(Handle) && Handle->IsValid();
399 Если (!bIsValidAfterBaking)
403   Вызывает Sequencer->ForceEvaluate()
```

<a id="sym-1062049"></a>

## FCompensationEvaluator::ComputeLocalTransformsForBaking::__anonc65a8e370402

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 306 · function

```
FCompensationEvaluator::ComputeLocalTransformsForBaking::__anonc65a8e370402(const ConstraintPtr& InConstraint)
```

Лямбда AST · строки 306–308

```
305 Захват лямбды — [this]
307 Возвращает InConstraint != Constraint
```

<a id="sym-1062050"></a>

## FCompensationEvaluator::ComputeLocalTransformsForBaking::__anonc65a8e370502

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 311 · function

```
FCompensationEvaluator::ComputeLocalTransformsForBaking::__anonc65a8e370502()
```

Лямбда AST · строки 311–317

```
310 Захват лямбды — [ConstraintsMinusThis]
313 Объявляет — const int32 LastActiveIndex = UE::TransformConstraintUtil::GetLastActiveConstraintIndex(ConstraintsMinusThis);
316 Возвращает LastActiveIndex > INDEX_NONE ? Cast<UTickableTransformConstraint>(ConstraintsMinusThis[LastActiveIndex]) : nullptr
```

<a id="sym-1062051"></a>

## FCompensationEvaluator::ComputeLocalTransformsBeforeDeletion

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 406 · function

```
void FCompensationEvaluator::ComputeLocalTransformsBeforeDeletion(UWorld * InWorld,const FEvalParameters & InEvalParams)
```

AST · строки 406–528

```
408 Если (!InEvalParams.Sequencer)
410   Завершает вызов без значения
413 Объявляет — const TConstArrayView<FFrameNumber> Frames(InEvalParams.Frames);
414 Объявляет — const bool bFromCurrentFrame = Frames.IsEmpty() && InEvalParams.OptCurrentFrame.IsSet();
415 Если (Frames.IsEmpty() && !bFromCurrentFrame)
417   Завершает вызов без значения
420 Операция — using ConstraintPtr = TWeakObjectPtr<UTickableConstraint>;
421 Объявляет — const TArray<ConstraintPtr> Constraints = GetHandleTransformConstraints(InWorld);
422 Объявляет — const TArray<ConstraintPtr> ConstraintsMinusThis = Constraints.FilterByPredicate( [this](const ConstraintPtr& InConstraint) { return InConstraint.Get() != Constraint; });
429 Объявляет — auto GetLastActiveConstraint = [this, ConstraintsMinusThis]() { // find last active constraint in the list that is different than the on we want to compensate for const int32 LastActiveIndex = UE::TransformConstraintUtil::GetLastActiveConstraintIndex(ConstraintsMinusThis); // if found, return its parent global transform return LastActiveIndex > INDEX_NONE ? Cast<UTickableTransformConstraint>(ConstraintsMinusThis[LastActiveIndex]) : nullptr; };
438 Если (bFromCurrentFrame)
441   Объявляет — FTransform& ChildLocal = ChildLocals.Emplace_GetRef(Handle->GetLocalTransform());
442   Объявляет — FTransform& ChildGlobal = ChildGlobals.Emplace_GetRef(Handle->GetGlobalTransform());
443   Объявляет — FTransform& SpaceGlobal = SpaceGlobals.Emplace_GetRef(FTransform::Identity);
446   Если (const UTickableTransformConstraint* LastConstraint = GetLastActiveConstraint())
448     Записывает в SpaceGlobal значение LastConstraint->GetParentGlobalTransform()
449     Объявляет — TOptional<FTransform> Relative = UE::TransformConstraintUtil::GetConstraintsRelativeTransform(ConstraintsMinusThis, ChildLocal, ChildGlobal);
451     Если (Relative)
453       Записывает в ChildLocal значение *Relative
456   Завершает вызов без значения
460 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(InWorld);
461 Объявляет — static constexpr bool bSorted = true;
462 Объявляет — const TArray<ConstraintPtr> AllConstraints = Controller.GetAllConstraints(bSorted);
464 Объявляет — ISequencer* Sequencer = InEvalParams.Sequencer;
465 Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
466 Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
467 Объявляет — const EMovieScenePlayerStatus::Type PlaybackStatus = Sequencer->GetPlaybackStatus();
469 Объявляет — const int32 NumFrames = Frames.Num();
471 Вызывает ChildLocals.SetNum(NumFrames)
472 Вызывает ChildGlobals.SetNum(NumFrames)
473 Вызывает SpaceGlobals.SetNum(NumFrames)
476 Объявляет — TGuardValue<ITransaction*> TransactionGuard(GUndo, nullptr);
478 Объявляет — const FMovieSceneToolsAnimationBakingWrapper BakingWrapper(MovieScene);
479 Вызывает BakingWrapper.Start()
481 Объявляет — FMovieSceneInverseSequenceTransform LocalToRootTransform = Sequencer->GetFocusedMovieSceneSequenceTransformUnwarped().Inverse();
483 Цикл — for (int32 Index = 0; Index < NumFrames; ++Index)
485   Объявляет — TOptional<FFrameTime> RootTime = LocalToRootTransform.TryTransformTime(Frames[Index]);
486   Если (!RootTime)
488     Переходит к следующей итерации — continue;
491   Объявляет — FFrameNumber FrameNumber = RootTime->GetFrame();
494   Объявляет — const FMovieSceneEvaluationRange EvaluationRange = FMovieSceneEvaluationRange(FFrameTime(FrameNumber), TickResolution);
495   Объявляет — const FMovieSceneContext Context = FMovieSceneContext(EvaluationRange, PlaybackStatus).SetHasJumped(true);
497   Вызывает BakingWrapper.PreEvaluate(FrameNumber)
499   Вызывает Sequencer->GetEvaluationTemplate().EvaluateSynchronousBlocking(Context)
502   Вызывает UE::Anim::Constraints::EvaluateConstraints(AllConstraints)
504   Вызывает BakingWrapper.PostEvaluate(FrameNumber)
506   Объявляет — FTransform& ChildLocal = ChildLocals[Index];
507   Объявляет — FTransform& ChildGlobal = ChildGlobals[Index];
508   Объявляет — FTransform& SpaceGlobal = SpaceGlobals[Index];
511   Записывает в ChildLocal значение Handle->GetLocalTransform()
512   Записывает в ChildGlobal значение Handle->GetGlobalTransform()
515   Если (const UTickableTransformConstraint* LastConstraint = GetLastActiveConstraint())
517     Записывает в SpaceGlobal значение LastConstraint->GetParentGlobalTransform()
518     Объявляет — TOptional<FTransform> Relative = UE::TransformConstraintUtil::GetConstraintsRelativeTransform(ConstraintsMinusThis, ChildLocal, ChildGlobal);
520     Если (Relative)
522       Записывает в ChildLocal значение *Relative
527 Вызывает BakingWrapper.Stop()
```

<a id="sym-1062052"></a>

## FCompensationEvaluator::ComputeLocalTransformsBeforeDeletion::__anonc65a8e370602

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 424 · function

```
FCompensationEvaluator::ComputeLocalTransformsBeforeDeletion::__anonc65a8e370602(const ConstraintPtr& InConstraint)
```

Лямбда AST · строки 424–426

```
423 Захват лямбды — [this]
425 Возвращает InConstraint.Get() != Constraint
```

<a id="sym-1062053"></a>

## FCompensationEvaluator::ComputeLocalTransformsBeforeDeletion::__anonc65a8e370702

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 430 · function

```
FCompensationEvaluator::ComputeLocalTransformsBeforeDeletion::__anonc65a8e370702()
```

Лямбда AST · строки 430–436

```
429 Захват лямбды — [this, ConstraintsMinusThis]
432 Объявляет — const int32 LastActiveIndex = UE::TransformConstraintUtil::GetLastActiveConstraintIndex(ConstraintsMinusThis);
435 Возвращает LastActiveIndex > INDEX_NONE ? Cast<UTickableTransformConstraint>(ConstraintsMinusThis[LastActiveIndex]) : nullptr
```

<a id="sym-1062054"></a>

## FCompensationEvaluator::ComputeCompensation

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 530 · function

```
void FCompensationEvaluator::ComputeCompensation(UWorld * InWorld,const TSharedPtr<ISequencer> & InSequencer,const FFrameNumber & InTime)
```

AST · строки 530–632

```
532 Операция — using ConstraintPtr = TWeakObjectPtr<UTickableConstraint>;
533 Объявляет — const TArray<ConstraintPtr> Constraints = GetHandleTransformConstraints(InWorld);
534 Если (Constraints.IsEmpty())
536   Завершает вызов без значения
540 Объявляет — auto GetLastActiveConstraint = [this, Constraints]() { // find last active constraint in the list that is different than the on we want to compensate for const int32 LastActiveIndex = UE::TransformConstraintUtil::GetLastActiveConstraintIndex(Constraints); // if found, return its parent global transform return LastActiveIndex > INDEX_NONE ? Cast<UTickableTransformConstraint>(Constraints[LastActiveIndex]) : nullptr; };
550 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(InWorld);
551 Объявляет — static constexpr bool bSorted = true;
552 Объявляет — const TArray<ConstraintPtr> AllConstraints = Controller.GetAllConstraints(bSorted);
555 Объявляет — TGuardValue<ITransaction*> TransactionGuard(GUndo, nullptr);
557 Объявляет — UMovieScene* MovieScene = InSequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
559 Объявляет — const FMovieSceneToolsAnimationBakingWrapper BakingWrapper(MovieScene);
560 Вызывает BakingWrapper.Start()
562 Объявляет — FMovieSceneInverseSequenceTransform LocalToRootTransform = InSequencer->GetFocusedMovieSceneSequenceTransformUnwarped().Inverse();
564 Объявляет — auto EvaluateAt = [Handle = this->Handle, InSequencer, &AllConstraints, &BakingWrapper, &LocalToRootTransform](FFrameNumber InFrame) { TOptional<FFrameTime> RootTime = LocalToRootTransform.TryTransformTime(InFrame); if (!RootTime) { return; } InFrame = RootTime->GetFrame(); UMovieScene* MovieScene = InSequencer->GetFocusedMovieSceneSequence()->GetMovieScene(); const FFrameRate TickResolution = MovieScene->GetTickResolution(); const EMovieScenePlayerStatus::Type PlaybackStatus = InSequencer->GetPlaybackStatus(); const FMovieSceneEvaluationRange EvaluationRange0 = FMovieSceneEvaluationRange(FFrameTime(InFrame), TickResolution); const FMovieSceneContext Context0 = FMovieSceneContext(EvaluationRange0, PlaybackStatus).SetHasJumped(true); BakingWrapper.PreEvaluate(InFrame); InSequencer->GetEvaluationTemplate().EvaluateSynchronousBlocking(Context0); UE::Anim::Constraints::EvaluateConstraints(AllConstraints); BakingWrapper.PostEvaluate(InFrame); if (Handle) { Handle->PreEvaluate(); } };
597 Вызывает ChildLocals.SetNum(1)
598 Вызывает ChildGlobals.SetNum(1)
599 Вызывает SpaceGlobals.SetNum(1)
603 Вызывает EvaluateAt(InTime)
604 Записывает в ChildGlobals[0] значение Handle->GetGlobalTransform()
607 Вызывает EvaluateAt(InTime - 1)
608 Записывает в ChildLocals[0] значение Handle->GetLocalTransform()
610 Вызывает BakingWrapper.Stop()
613 Если (const UTickableTransformConstraint* LastConstraint = GetLastActiveConstraint())
615   Записывает в SpaceGlobals[0] значение LastConstraint->GetParentGlobalTransform()
616   Объявляет — TOptional<FTransform> Relative = UE::TransformConstraintUtil::GetConstraintsRelativeTransform(Constraints, ChildLocals[0], ChildGlobals[0]);
618   Если (Relative)
620     Записывает в ChildLocals[0] значение *Relative
623 Иначе
625   Объявляет — const FTransform ChildLocal = ChildLocals[0];
626   Вызывает Handle->SetGlobalTransform(ChildGlobals[0])
627   Вызывает Handle->PreEvaluate()
628   Записывает в ChildLocals[0] значение Handle->GetLocalTransform()
629   Вызывает Handle->SetLocalTransform(ChildLocal)
630   Вызывает Handle->PreEvaluate()
```

<a id="sym-1062055"></a>

## FCompensationEvaluator::ComputeCompensation::__anonc65a8e370802

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 541 · function

```
FCompensationEvaluator::ComputeCompensation::__anonc65a8e370802()
```

Лямбда AST · строки 541–547

```
540 Захват лямбды — [this, Constraints]
543 Объявляет — const int32 LastActiveIndex = UE::TransformConstraintUtil::GetLastActiveConstraintIndex(Constraints);
546 Возвращает LastActiveIndex > INDEX_NONE ? Cast<UTickableTransformConstraint>(Constraints[LastActiveIndex]) : nullptr
```

<a id="sym-1062056"></a>

## FCompensationEvaluator::ComputeCompensation::__anonc65a8e370902

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 565 · function

```
FCompensationEvaluator::ComputeCompensation::__anonc65a8e370902(FFrameNumber InFrame)
```

Лямбда AST · строки 565–593

```
564 Захват лямбды — [Handle = this->Handle, InSequencer, &AllConstraints, &BakingWrapper, &LocalToRootTransform]
566 Объявляет — TOptional<FFrameTime> RootTime = LocalToRootTransform.TryTransformTime(InFrame);
567 Если (!RootTime)
569   Завершает вызов без значения
572 Записывает в InFrame значение RootTime->GetFrame()
574 Объявляет — UMovieScene* MovieScene = InSequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
575 Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
576 Объявляет — const EMovieScenePlayerStatus::Type PlaybackStatus = InSequencer->GetPlaybackStatus();
578 Объявляет — const FMovieSceneEvaluationRange EvaluationRange0 = FMovieSceneEvaluationRange(FFrameTime(InFrame), TickResolution);
579 Объявляет — const FMovieSceneContext Context0 = FMovieSceneContext(EvaluationRange0, PlaybackStatus).SetHasJumped(true);
581 Вызывает BakingWrapper.PreEvaluate(InFrame)
583 Вызывает InSequencer->GetEvaluationTemplate().EvaluateSynchronousBlocking(Context0)
585 Вызывает UE::Anim::Constraints::EvaluateConstraints(AllConstraints)
587 Вызывает BakingWrapper.PostEvaluate(InFrame)
589 Если (Handle)
591   Вызывает Handle->PreEvaluate()
```

<a id="sym-1062057"></a>

## FCompensationEvaluator::CacheTransforms

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 634 · function

```
void FCompensationEvaluator::CacheTransforms(UWorld * InWorld,const FEvalParameters & InEvalParams)
```

AST · строки 634–702

```
636 Если (!InEvalParams.IsValid())
638   Завершает вызов без значения
641 Операция — using ConstraintPtr = TWeakObjectPtr<UTickableConstraint>;
644 Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(InWorld);
645 Объявляет — static constexpr bool bSorted = true;
646 Объявляет — const TArray<ConstraintPtr> AllConstraints = Controller.GetAllConstraints(bSorted);
648 Объявляет — ISequencer* Sequencer = InEvalParams.Sequencer;
649 Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
650 Объявляет — const FFrameRate TickResolution = Sequencer->GetRootMovieSceneSequence()->GetMovieScene()->GetTickResolution();
651 Объявляет — const EMovieScenePlayerStatus::Type PlaybackStatus = Sequencer->GetPlaybackStatus();
653 Объявляет — const TConstArrayView<FFrameNumber> Frames(InEvalParams.Frames);
654 Объявляет — const int32 NumFrames = Frames.Num();
656 Вызывает ChildLocals.SetNum(NumFrames)
657 Вызывает ChildGlobals.SetNum(NumFrames)
658 Вызывает SpaceGlobals.SetNum(NumFrames)
660 Объявляет — const FMovieSceneToolsAnimationBakingWrapper BakingWrapper(MovieScene);
662 Объявляет — FMovieSceneInverseSequenceTransform LocalToRootTransform = Sequencer->GetFocusedMovieSceneSequenceTransformUnwarped().Inverse();
664 Объявляет — auto EvaluateAt = [&](FFrameNumber InFrame) { TOptional<FFrameTime> RootTime = LocalToRootTransform.TryTransformTime(InFrame); if (!RootTime) { return; } const FMovieSceneEvaluationRange EvaluationRange = FMovieSceneEvaluationRange(RootTime.GetValue(), TickResolution); const FMovieSceneContext Context = FMovieSceneContext(EvaluationRange, PlaybackStatus).SetHasJumped(true); BakingWrapper.PreEvaluate(InFrame); Sequencer->GetEvaluationTemplate().EvaluateSynchronousBlocking(Context); // evaluate constraints UE::Anim::Constraints::EvaluateConstraints(AllConstraints); BakingWrapper.PostEvaluate(InFrame); };
686 Объявляет — TGuardValue<ITransaction*> TransactionGuard(GUndo, nullptr);
688 Вызывает BakingWrapper.Start()
690 Цикл — for (int32 Index = 0; Index < NumFrames; ++Index)
693   Вызывает EvaluateAt(Frames[Index])
696   Записывает в ChildLocals[Index] значение Handle->GetLocalTransform()
697   Записывает в ChildGlobals[Index] значение Handle->GetGlobalTransform()
698   Записывает в SpaceGlobals[Index] значение Constraint->GetParentGlobalTransform()
701 Вызывает BakingWrapper.Stop()
```

<a id="sym-1062058"></a>

## FCompensationEvaluator::CacheTransforms::__anonc65a8e370a02

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 665 · function

```
FCompensationEvaluator::CacheTransforms::__anonc65a8e370a02(FFrameNumber InFrame)
```

Лямбда AST · строки 665–683

```
664 Захват лямбды — [&]
666 Объявляет — TOptional<FFrameTime> RootTime = LocalToRootTransform.TryTransformTime(InFrame);
667 Если (!RootTime)
669   Завершает вызов без значения
672 Объявляет — const FMovieSceneEvaluationRange EvaluationRange = FMovieSceneEvaluationRange(RootTime.GetValue(), TickResolution);
673 Объявляет — const FMovieSceneContext Context = FMovieSceneContext(EvaluationRange, PlaybackStatus).SetHasJumped(true);
675 Вызывает BakingWrapper.PreEvaluate(InFrame)
677 Вызывает Sequencer->GetEvaluationTemplate().EvaluateSynchronousBlocking(Context)
680 Вызывает UE::Anim::Constraints::EvaluateConstraints(AllConstraints)
682 Вызывает BakingWrapper.PostEvaluate(InFrame)
```

<a id="sym-1062059"></a>

## FCompensationEvaluator::ComputeCurrentTransforms

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 704 · function

```
void FCompensationEvaluator::ComputeCurrentTransforms(UWorld * InWorld)
```

AST · строки 704–745

```
706 Записывает в ChildLocals значение ChildGlobals = SpaceGlobals = {FTransform::Identity}
708 Операция — using ConstraintPtr = TWeakObjectPtr<UTickableConstraint>;
709 Объявляет — const TArray< ConstraintPtr > Constraints = GetHandleTransformConstraints(InWorld);
710 Если (Constraints.IsEmpty())
712   Завершает вызов без значения
715 Перебор — for (const TWeakObjectPtr<UTickableConstraint>& InConstraint : Constraints)
717   Если (InConstraint.IsValid())
719     Вызывает InConstraint->Evaluate()
723 Записывает в ChildLocals[0] значение Handle->GetLocalTransform()
724 Записывает в ChildGlobals[0] значение Handle->GetGlobalTransform()
726 Объявляет — auto GetLastActiveConstraint = [Constraints]() { // find last active constraint in the list that is different than the one we want to compensate for const int32 LastActiveIndex = UE::TransformConstraintUtil::GetLastActiveConstraintIndex(Constraints); // if found, return its parent global transform return LastActiveIndex > INDEX_NONE ? Cast<UTickableTransformConstraint>(Constraints[LastActiveIndex]) : nullptr; };
735 Если (const UTickableTransformConstraint* LastConstraint = GetLastActiveConstraint())
737   Записывает в SpaceGlobals[0] значение LastConstraint->GetParentGlobalTransform()
738   Объявляет — TOptional<FTransform> Relative = UE::TransformConstraintUtil::GetConstraintsRelativeTransform(Constraints, ChildLocals[0], ChildGlobals[0]);
740   Если (Relative)
742     Записывает в ChildLocals[0] значение *Relative
```

<a id="sym-1062060"></a>

## FCompensationEvaluator::ComputeCurrentTransforms::__anonc65a8e370b02

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 727 · function

```
FCompensationEvaluator::ComputeCurrentTransforms::__anonc65a8e370b02()
```

Лямбда AST · строки 727–733

```
726 Захват лямбды — [Constraints]
729 Объявляет — const int32 LastActiveIndex = UE::TransformConstraintUtil::GetLastActiveConstraintIndex(Constraints);
732 Возвращает LastActiveIndex > INDEX_NONE ? Cast<UTickableTransformConstraint>(Constraints[LastActiveIndex]) : nullptr
```

<a id="sym-1062061"></a>

## FCompensationEvaluator::GetHandleTransformConstraints

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 747 · function

```
const TArray<TWeakObjectPtr<UTickableConstraint>> FCompensationEvaluator::GetHandleTransformConstraints(UWorld * InWorld) const
```

AST · строки 747–765

```
749 Операция — using ConstraintPtr = TWeakObjectPtr<UTickableConstraint>;
751 Если (Handle)
754   Объявляет — const FConstraintsManagerController& Controller = FConstraintsManagerController::Get(InWorld);
755   Объявляет — static constexpr bool bSorted = true;
756   Объявляет — const TArray< ConstraintPtr > Constraints = Controller.GetParentConstraints(Handle->GetHash(), bSorted);
757   Возвращает Constraints.FilterByPredicate([](const ConstraintPtr& InConstraint) { return IsValid(InConstraint.Get()) && InConstraint.Get()->IsA<UTickableTransformConstraint>(); })
763 Объявляет — static const TArray< ConstraintPtr > DummyArray;
764 Возвращает DummyArray
```

<a id="sym-1062062"></a>

## FCompensationEvaluator::GetHandleTransformConstraints::__anonc65a8e370c02

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 758 · function

```
FCompensationEvaluator::GetHandleTransformConstraints::__anonc65a8e370c02(const ConstraintPtr& InConstraint)
```

Лямбда AST · строки 758–760

```
757 Захват лямбды — []
759 Возвращает IsValid(InConstraint.Get()) && InConstraint.Get()->IsA<UTickableTransformConstraint>()
```

<a id="sym-1062063"></a>

## FMovieSceneConstraintChannelHelper::HandleConstraintRemoved

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 775 · function

```
void FMovieSceneConstraintChannelHelper::HandleConstraintRemoved(UTickableConstraint * InConstraint,const FMovieSceneConstraintChannel * InConstraintChannel,const TSharedPtr<ISequencer> & InSequencer,UMovieSceneSection * InSection)
```

AST · строки 775–872

```
781 Объявляет — UTickableTransformConstraint* Constraint = Cast<UTickableTransformConstraint>(InConstraint);
782 Если (!Constraint || !Constraint->NeedsCompensation() || !InConstraintChannel || !InSection)
784   Завершает вызов без значения
787 Вызывает InSection->Modify()
788 Объявляет — TGuardValue<bool> CompensateGuard(bDoNotCompensate, true);
789 Если (const UTransformableHandle* Handle = Constraint->ChildTRSHandle)
791   Объявляет — const TArrayView<const FFrameNumber> Times = InConstraintChannel->GetData().GetTimes();
792   Если (Times.IsEmpty() && !InConstraintChannel->IsInfinite())
794     Завершает вызов без значения
798   Объявляет — const TArrayView<FMovieSceneFloatChannel*> FloatTransformChannels = Handle->GetFloatChannels(InSection);
799   Объявляет — const TArrayView<FMovieSceneDoubleChannel*> DoubleTransformChannels = Handle->GetDoubleChannels(InSection);
802   Объявляет — TArray<FFrameNumber> FramesToCompensate;
803   Если (FloatTransformChannels.Num() > 0)
805     Вызывает GetFramesWithinActiveState(*InConstraintChannel, FloatTransformChannels, FramesToCompensate)
807   Иначе
809     Вызывает GetFramesWithinActiveState(*InConstraintChannel, DoubleTransformChannels, FramesToCompensate)
812   Объявляет — const FFrameRate TickResolution = InSequencer->GetFocusedTickResolution();
815   Объявляет — UWorld* World = GCurrentLevelEditingViewportClient ? GCurrentLevelEditingViewportClient->GetWorld() : nullptr;
817   Объявляет — FCompensationEvaluator Evaluator(Constraint);
818   Объявляет — FCompensationEvaluator::FEvalParameters EvalParams(InSequencer, FramesToCompensate);
821   Если (FramesToCompensate.IsEmpty())
823     Объявляет — const FFrameTime CurrentTime = InSequencer->GetLocalTime().ConvertTo(TickResolution);
824     Записывает в EvalParams.OptCurrentFrame значение CurrentTime.GetFrame()
827   Вызывает Evaluator.ComputeLocalTransformsBeforeDeletion(World, EvalParams)
828   Объявляет — const TArray<FTransform>& ChildLocals = Evaluator.ChildLocals;
830   Объявляет — const EMovieSceneTransformChannel ChannelsToKey = Constraint->GetChannelsToKey();
832   Вызывает Handle->AddTransformKeys(FramesToCompensate, ChildLocals, ChannelsToKey, TickResolution, InSection)
835   Если (IMovieSceneConstrainedSection* Section = Cast<IMovieSceneConstrainedSection>(InSection))
838     Объявляет — const TArray<FConstraintAndActiveChannel>& ConstraintChannels = Section->GetConstraintsChannels();
839     Объявляет — const TArray<FConstraintAndActiveChannel> OtherConstraints = ConstraintChannels.FilterByPredicate([Constraint](const FConstraintAndActiveChannel& Channel) { if (const UTickableTransformConstraint* TransformConstraint = Cast< UTickableTransformConstraint>(Channel.GetConstraint())) { return TransformConstraint->GetTargetHash() == Constraint->GetTargetHash() && TransformConstraint != Constraint; } return false; });
849     Если (OtherConstraints.IsEmpty())
852       Объявляет — const EMovieSceneKeyInterpolation KeyType = InSequencer->GetKeyInterpolation();
853       Перебор — for (const FFrameNumber& Time: Times)
855         Объявляет — const FFrameNumber TimeMinusOne = Time - 1;
856         Если (FloatTransformChannels.Num() > 0)
858           Вызывает DeleteTransformKeys(FloatTransformChannels, TimeMinusOne)
860           Вызывает ChangeKeyInterpolation(FloatTransformChannels, Time, KeyType)
862         Иначе
862           Если (DoubleTransformChannels.Num() > 0)
864             Вызывает DeleteTransformKeys(DoubleTransformChannels, TimeMinusOne)
866             Вызывает ChangeKeyInterpolation(DoubleTransformChannels, Time, KeyType)
```

<a id="sym-1062064"></a>

## FMovieSceneConstraintChannelHelper::HandleConstraintRemoved::__anonc65a8e370d02

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 840 · function

```
FMovieSceneConstraintChannelHelper::HandleConstraintRemoved::__anonc65a8e370d02(const FConstraintAndActiveChannel& Channel)
```

Лямбда AST · строки 840–846

```
839 Захват лямбды — [Constraint]
841 Если (const UTickableTransformConstraint* TransformConstraint = Cast< UTickableTransformConstraint>(Channel.GetConstraint()))
843   Возвращает TransformConstraint->GetTargetHash() == Constraint->GetTargetHash() && TransformConstraint != Constraint
845 Возвращает false
```

<a id="sym-1062065"></a>

## FMovieSceneConstraintChannelHelper::HandleConstraintKeyDeleted

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 874 · function

```
void FMovieSceneConstraintChannelHelper::HandleConstraintKeyDeleted(UTickableTransformConstraint * InConstraint,const FMovieSceneConstraintChannel * InConstraintChannel,const TSharedPtr<ISequencer> & InSequencer,UMovieSceneSection * InSection,const FFrameNumber & InTime)
```

AST · строки 874–957

```
881 Если (bDoNotCompensate == true || IsInGameThread() == false)
883   Завершает вызов без значения
886 Если (!InConstraint || !InConstraint->NeedsCompensation())
888   Завершает вызов без значения
892 Объявляет — const FFrameNumber TimeMinusOne(InTime - 1);
894 Объявляет — bool CurrentValue = false, PreviousValue = false;
895 Вызывает InConstraintChannel->Evaluate(TimeMinusOne, PreviousValue)
896 Вызывает InConstraintChannel->Evaluate(InTime, CurrentValue)
898 Если (CurrentValue == PreviousValue)
900   Объявляет — const int32 NumKeys = InConstraintChannel->GetNumKeys();
901   Если (NumKeys > 1)
903     Завершает вызов без значения
907 Объявляет — TGuardValue<bool> CompensateGuard(bDoNotCompensate, true);
909 Если (const UTransformableHandle* ControlHandle = InConstraint->ChildTRSHandle)
912   Объявляет — const TArrayView<FMovieSceneFloatChannel*> FloatTransformChannels = ControlHandle->GetFloatChannels(InSection);
913   Объявляет — const TArrayView<FMovieSceneDoubleChannel*> DoubleTransformChannels = ControlHandle->GetDoubleChannels(InSection);
916   Объявляет — TArray<FFrameNumber> FramesToCompensate;
917   Если (FloatTransformChannels.Num() > 0)
919     Вызывает GetFramesAfter(*InConstraintChannel, InTime, FloatTransformChannels, FramesToCompensate)
921   Иначе
923     Вызывает GetFramesAfter(*InConstraintChannel, InTime, DoubleTransformChannels, FramesToCompensate)
926   Объявляет — UWorld* World = GCurrentLevelEditingViewportClient ? GCurrentLevelEditingViewportClient->GetWorld() : nullptr;
927   Объявляет — FCompensationEvaluator Evaluator(InConstraint);
928   Объявляет — FCompensationEvaluator::FEvalParameters EvalParams(InSequencer, FramesToCompensate);
929   Записывает в EvalParams.bToActive значение PreviousValue
930   Вызывает Evaluator.ComputeLocalTransforms(World, EvalParams)
931   Объявляет — TArray<FTransform>& ChildLocals = Evaluator.ChildLocals;
933   Вызывает InConstraint->SetActive(false)
935   Если (ChildLocals.Num() < 2)
937     Завершает вызов без значения
939   Вызывает ChildLocals.RemoveAt(0)
941   Объявляет — const EMovieSceneTransformChannel ChannelsToKey = InConstraint->GetChannelsToKey();
942   Объявляет — const FFrameRate TickResolution = InSequencer->GetFocusedTickResolution();
944   Вызывает ControlHandle->AddTransformKeys(FramesToCompensate, ChildLocals, ChannelsToKey, TickResolution, InSection)
948   Если (FloatTransformChannels.Num() > 0)
950     Вызывает FMovieSceneConstraintChannelHelper::DeleteTransformKeys(FloatTransformChannels, TimeMinusOne)
952   Иначе
954     Вызывает FMovieSceneConstraintChannelHelper::DeleteTransformKeys(DoubleTransformChannels, TimeMinusOne)
```

<a id="sym-1062066"></a>

## FMovieSceneConstraintChannelHelper::HandleConstraintKeyMoved

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 959 · function

```
void FMovieSceneConstraintChannelHelper::HandleConstraintKeyMoved(const UTickableTransformConstraint * InConstraint,const FMovieSceneConstraintChannel * InConstraintChannel,UMovieSceneSection * InSection,const FFrameNumber & InCurrentFrame,const FFrameNumber & InNextFrame)
```

AST · строки 959–994

```
965 Объявляет — const FFrameNumber Delta = InNextFrame - InCurrentFrame;
966 Если (Delta == 0)
968   Завершает вызов без значения
971 Если (!InConstraint || !InConstraintChannel || !InSection)
973   Завершает вызов без значения
976 Если (const UTransformableHandle* ControlHandle = InConstraint->ChildTRSHandle)
980   Объявляет — const TArrayView<FMovieSceneFloatChannel*> FloatTransformChannels = ControlHandle->GetFloatChannels(InSection);
981   Объявляет — const TArrayView<FMovieSceneDoubleChannel*> DoubleTransformChannels = ControlHandle->GetDoubleChannels(InSection);
984   Если (FloatTransformChannels.Num() > 0)
986     Вызывает FMovieSceneConstraintChannelHelper::MoveTransformKeys(FloatTransformChannels, InCurrentFrame, InNextFrame)
988   Иначе
990     Вызывает FMovieSceneConstraintChannelHelper::MoveTransformKeys(DoubleTransformChannels, InCurrentFrame, InNextFrame)
```

<a id="sym-1062067"></a>

## UE::Constraints::Private::ShowSpawnableWarning

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 999 · function

```
void UE::Constraints::Private::ShowSpawnableWarning(const FText & InNotification)
```

AST · строки 999–1010

```
1002 Вызывает UE_LOGF(LogTemp, Warning, "%ls", *InNotification.ToString())
1005 Объявляет — FNotificationInfo Info(InNotification);
1006 Записывает в Info.Image значение FAppStyle::GetBrush(TEXT("MessageLog.Warning"))
1007 Записывает в Info.ExpireDuration значение 5.0f
1009 Вызывает FSlateNotificationManager::Get().AddNotification(Info)
```

<a id="sym-1062068"></a>

## UE::Constraints::Private::ShowSpawnableDiscrepancyWarning

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 1012 · function

```
void UE::Constraints::Private::ShowSpawnableDiscrepancyWarning(const TObjectPtr<UTransformableHandle> & InSpawnableHandle,const TObjectPtr<UTransformableHandle> & InNonSpawnableHandle)
```

AST · строки 1012–1030

```
1015 Если (!IsValid(InSpawnableHandle) || !IsValid(InNonSpawnableHandle))
1017   Завершает вызов без значения
1020 Объявляет — FFormatNamedArguments Args;
1021 Вызывает Args.Add(TEXT("Spawnable"), FText::FromString(InSpawnableHandle->GetLabel()))
1022 Вызывает Args.Add(TEXT("NonSpawnable"), FText::FromString(InNonSpawnableHandle->GetLabel()))
1024 Объявляет — const FText Notification = FText::Format( NSLOCTEXT("FMovieSceneConstraintChannelHelper", "ChildParentSpawnableDiscrepancy", "Object '{Spawnable}' is spawnable whereas '{NonSpawnable}' is not.\n" "Consider making '{NonSpawnable}' spawnable to avoid a future undefined state of this constraint."), Args);
1029 Вызывает ShowSpawnableWarning(Notification)
```

<a id="sym-1062069"></a>

## UE::Constraints::Private::ShowNonSpawnableWarning

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 1032 · function

```
void UE::Constraints::Private::ShowNonSpawnableWarning(const TObjectPtr<UTransformableHandle> & InNonSpawnableHandle0,const TObjectPtr<UTransformableHandle> & InNonSpawnableHandle1)
```

AST · строки 1032–1050

```
1035 Если (!IsValid(InNonSpawnableHandle0) || !IsValid(InNonSpawnableHandle1))
1037   Завершает вызов без значения
1040 Объявляет — FFormatNamedArguments Args;
1041 Вызывает Args.Add(TEXT("NonSpawnable0"), FText::FromString(InNonSpawnableHandle0->GetLabel()))
1042 Вызывает Args.Add(TEXT("NonSpawnable1"), FText::FromString(InNonSpawnableHandle1->GetLabel()))
1044 Объявляет — const FText Notification = FText::Format( NSLOCTEXT("FMovieSceneConstraintChannelHelper", "ChildParentNonSpawnable", "Objects '{NonSpawnable0}' and '{NonSpawnable1}' are not spawnable.\n" "Consider making them spawnable if you want them, as well as this constraint, to be fully integrated to your level sequence."), Args);
1049 Вызывает ShowSpawnableWarning(Notification)
```

<a id="sym-1062070"></a>

## FMovieSceneConstraintChannelHelper::AddConstraintToSequencer

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 1054 · function

```
bool FMovieSceneConstraintChannelHelper::AddConstraintToSequencer(const TSharedPtr<ISequencer> & InSequencer,UTickableTransformConstraint * InConstraint,const FSequencerCreationOptions & InOptions)
```

AST · строки 1054–1128

```
1059 Объявляет — UMovieSceneSequence* MovieSceneSequence = InSequencer.IsValid() ? InSequencer->GetFocusedMovieSceneSequence() : nullptr;
1060 Если (!MovieSceneSequence)
1062   Возвращает false
1065 Объявляет — ITransformConstraintChannelInterface* Interface = InConstraint ? GetHandleInterface(InConstraint->ChildTRSHandle) : nullptr;
1066 Если (!Interface)
1068   Возвращает false
1071 Объявляет — const bool bIsChildSpawnable = IsHandleSpawnable(InSequencer, InConstraint->ChildTRSHandle);
1072 Объявляет — const bool bIsParentSpawnable = IsHandleSpawnable(InSequencer, InConstraint->ParentTRSHandle);
1075 Вызывает CreateBindingIDForHandle(InSequencer, InConstraint->ChildTRSHandle)
1076 Вызывает CreateBindingIDForHandle(InSequencer, InConstraint->ParentTRSHandle)
1079 Объявляет — const bool IsOuterASection = !!Cast<IMovieSceneConstrainedSection>(InConstraint->GetOuter());
1080 Если (IsOuterASection)
1082   Возвращает true
1086 Если (bIsChildSpawnable != bIsParentSpawnable)
1088   Объявляет — const TObjectPtr<UTransformableHandle>& SpawnableHandle = bIsChildSpawnable ? InConstraint->ChildTRSHandle : InConstraint->ParentTRSHandle;
1089   Объявляет — const TObjectPtr<UTransformableHandle>& NonSpawnableHandle = bIsChildSpawnable ? InConstraint->ParentTRSHandle : InConstraint->ChildTRSHandle;
1091   Вызывает UE::Constraints::Private::ShowSpawnableDiscrepancyWarning(SpawnableHandle, NonSpawnableHandle)
1093 Иначе
1093   Если (!bIsChildSpawnable && !bIsParentSpawnable)
1095     Объявляет — const FMovieSceneObjectBindingID& ChildBindingID = InConstraint->ChildTRSHandle->ConstraintBindingID;
1096     Объявляет — const FMovieSceneObjectBindingID& ParentBindingID = InConstraint->ParentTRSHandle->ConstraintBindingID;
1097     Если (ChildBindingID.IsValid() && ParentBindingID.IsValid())
1099       Вызывает UE::Constraints::Private::ShowNonSpawnableWarning(InConstraint->ChildTRSHandle, InConstraint->ParentTRSHandle)
1103 Объявляет — const FFrameRate TickResolution = InSequencer->GetFocusedTickResolution();
1104 Объявляет — const FFrameTime FrameTime = InSequencer->GetLocalTime().ConvertTo(TickResolution);
1106 Объявляет — TRange<FFrameNumber> Range;
1108 Выбор ветви — switch (InOptions.CreationTime)
1110   Ветка ECreationTime::CurrentFrame
1111     Записывает в Range значение TRange<FFrameNumber>(FrameTime.GetFrame())
1112     Выходит из ближайшего цикла или switch — break;
1113   Ветка ECreationTime::FromStart
1115     Объявляет — const UMovieScene* MovieScene = MovieSceneSequence->GetMovieScene();
1116     Если (ensure(MovieScene))
1118       Записывает в Range значение TRange<FFrameNumber>(MovieScene->GetPlaybackRange().GetLowerBoundValue())
1120     Выходит из ближайшего цикла или switch — break;
1122   Ветка ECreationTime::Infinite
1123   Ветка default
1124     Выходит из ближайшего цикла или switch — break;
1127 Возвращает Interface->SmartConstraintKey(InConstraint, TOptional<bool>(), Range, InSequencer)
```

<a id="sym-1062071"></a>

## FMovieSceneConstraintChannelHelper::SmartConstraintKey

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 1130 · function

```
bool FMovieSceneConstraintChannelHelper::SmartConstraintKey(const TSharedPtr<ISequencer> & InSequencer,UTickableTransformConstraint * InConstraint,const TOptional<bool> & InOptActive,const TOptional<FFrameNumber> & InOptFrameTime)
```

AST · строки 1130–1166

```
1136 Если (!InSequencer.IsValid() || !InSequencer->GetFocusedMovieSceneSequence())
1138   Возвращает false
1141 Объявляет — ITransformConstraintChannelInterface* Interface = GetHandleInterface(InConstraint->ChildTRSHandle);
1142 Если (!Interface)
1144   Возвращает false
1147 Объявляет — FFrameNumber Time;
1148 Если (InOptFrameTime.IsSet())
1150   Записывает в Time значение InOptFrameTime.GetValue()
1152 Иначе
1154   Объявляет — const FFrameRate TickResolution = InSequencer->GetFocusedTickResolution();
1155   Объявляет — const FFrameTime FrameTime = InSequencer->GetLocalTime().ConvertTo(TickResolution);
1156   Записывает в Time значение FrameTime.GetFrame()
1160 Вызывает CreateBindingIDForHandle(InSequencer, InConstraint->ChildTRSHandle)
1161 Вызывает CreateBindingIDForHandle(InSequencer, InConstraint->ParentTRSHandle)
1163 Объявляет — const bool bSucceeded = Interface->SmartConstraintKey(InConstraint, InOptActive, TRange<FFrameNumber>(Time), InSequencer);
1165 Возвращает bSucceeded
```

<a id="sym-1062072"></a>

## FMovieSceneConstraintChannelHelper::Compensate

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 1168 · function

```
void FMovieSceneConstraintChannelHelper::Compensate(const TSharedPtr<ISequencer> & InSequencer,const UTickableTransformConstraint * InConstraint,const TOptional<FFrameNumber> & InOptTime,const bool bCompPreviousTick)
```

AST · строки 1168–1196

```
1174 Если (!InSequencer.IsValid() || !InSequencer->GetFocusedMovieSceneSequence())
1176   Завершает вызов без значения
1179 Объявляет — const TObjectPtr<UTransformableHandle>& Handle = InConstraint->ChildTRSHandle;
1181 Объявляет — ITransformConstraintChannelInterface* Interface = GetHandleInterface(Handle);
1182 Если (!Interface)
1184   Завершает вызов без значения
1187 Объявляет — IMovieSceneConstrainedSection* Section = Cast<IMovieSceneConstrainedSection>(Interface->GetHandleConstraintSection(Handle, InSequencer));
1188 Объявляет — const UWorld* World = Interface->GetHandleWorld(Handle);
1190 Если (!Section || !IsValid(World))
1192   Завершает вызов без значения
1195 Вызывает CompensateIfNeeded(InSequencer, Section, InOptTime, bCompPreviousTick, Handle->GetHash())
```

<a id="sym-1062073"></a>

## FMovieSceneConstraintChannelHelper::CompensateIfNeeded

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 1198 · function

```
void FMovieSceneConstraintChannelHelper::CompensateIfNeeded(const TSharedPtr<ISequencer> & InSequencer,IMovieSceneConstrainedSection * ConstraintSection,const TOptional<FFrameNumber> & OptionalTime,const bool bCompPreviousTick,const int32 InChildHash)
```

AST · строки 1198–1323

```
1205 Если (bDoNotCompensate)
1207   Завершает вызов без значения
1210 Объявляет — TGuardValue<bool> CompensateGuard(bDoNotCompensate, true);
1213 Объявляет — TArray<FFrameNumber> OptionalTimeArray;
1214 Если (OptionalTime.IsSet())
1216   Вызывает OptionalTimeArray.Add(OptionalTime.GetValue())
1219 Объявляет — auto GetConstraintTimesToCompensate = [&OptionalTimeArray](const FConstraintAndActiveChannel& Channel)->TArrayView<const FFrameNumber> { if (OptionalTimeArray.IsEmpty()) { return Channel.ActiveChannel.GetData().GetTimes(); } return OptionalTimeArray; };
1229 Объявляет — const TArray<FConstraintAndActiveChannel>& ConstraintChannels = ConstraintSection->GetConstraintsChannels();
1230 Объявляет — TArray<FConstraintAndActiveChannel> TransformConstraintsChannels;
1231 Вызывает Algo::CopyIf(ConstraintChannels, TransformConstraintsChannels, [InChildHash](const FConstraintAndActiveChannel& InChannel) { if (!InChannel.GetConstraint().Get()) { return false; } if ((InChildHash != INDEX_NONE) && (InChannel.GetConstraint()->GetTargetHash() != InChildHash)) { return false; } const UTickableTransformConstraint* Constraint = Cast<UTickableTransformConstraint>(InChannel.GetConstraint().Get()); //if no InChildHash specified(== INDEX_NONE) then do all! return Constraint && (InChildHash == INDEX_NONE || Constraint->GetTargetHash() == InChildHash) && Constraint->NeedsCompensation(); } )
1252 Операция — using CompensationData = TPair< UTickableTransformConstraint*, TArray<FFrameNumber> >;
1253 Объявляет — TArray< CompensationData > ToCompensate;
1256 Перебор — for (const FConstraintAndActiveChannel& Channel : TransformConstraintsChannels)
1258   Объявляет — const TArrayView<const FFrameNumber> FramesToCompensate = GetConstraintTimesToCompensate(Channel);
1259   Перебор — for (const FFrameNumber& Time : FramesToCompensate)
1261     Объявляет — const FFrameNumber TimeMinusOne(Time - 1);
1263     Объявляет — bool CurrentValue = false, PreviousValue = false;
1264     Вызывает Channel.ActiveChannel.Evaluate(TimeMinusOne, PreviousValue)
1265     Вызывает Channel.ActiveChannel.Evaluate(Time, CurrentValue)
1267     Если (CurrentValue != PreviousValue)
1269       Объявляет — UTickableTransformConstraint* Constraint = Cast<UTickableTransformConstraint>(Channel.GetConstraint().Get());
1272       Объявляет — int32 DataIndex = ToCompensate.IndexOfByPredicate([Constraint](const CompensationData& InData) { return InData.Key->GetTargetHash() == Constraint->GetTargetHash(); });
1278       Если (DataIndex == INDEX_NONE)
1280         Записывает в DataIndex значение ToCompensate.Emplace(Constraint, TArray<FFrameNumber>() )
1284       Объявляет — TArray<FFrameNumber>& Times = ToCompensate[DataIndex].Value;
1285       Вызывает Times.AddUnique(Time)
1291 Объявляет — bool bNeedsEvaluation = false;
1292 Перебор — for (const CompensationData& Data: ToCompensate)
1294   Объявляет — UTickableTransformConstraint* Constraint = Data.Key;
1295   Объявляет — const TObjectPtr<UTransformableHandle>& Handle = Constraint->ChildTRSHandle;
1296   Если (ITransformConstraintChannelInterface* Interface = GetHandleInterface(Handle))
1298     Объявляет — UWorld* World = Interface->GetHandleWorld(Handle);
1300     Объявляет — FCompensationEvaluator Evaluator(Constraint);
1301     Объявляет — const EMovieSceneTransformChannel ChannelsToKey = Constraint->GetChannelsToKey();
1302     Перебор — for (const FFrameNumber& Time : Data.Value)
1304       Объявляет — const FFrameNumber EvalTime = bCompPreviousTick ? Time : Time - 1;
1305       Объявляет — const FFrameNumber SetTime = bCompPreviousTick ? Time - 1 : Time;
1309       Вызывает Evaluator.ComputeCompensation(World, InSequencer, EvalTime)
1310       Объявляет — const TArray<FTransform>& LocalTransforms = Evaluator.ChildLocals;
1312       Вызывает Interface->AddHandleTransformKeys(InSequencer, Handle, { SetTime }, LocalTransforms, ChannelsToKey)
1314       Записывает в bNeedsEvaluation значение true
1319 Если (bNeedsEvaluation)
1321   Вызывает InSequencer->ForceEvaluate()
```

<a id="sym-1062074"></a>

## FMovieSceneConstraintChannelHelper::CompensateIfNeeded::__anonc65a8e370e02

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 1220 · function

```
TArrayView<const FFrameNumber> FMovieSceneConstraintChannelHelper::CompensateIfNeeded::__anonc65a8e370e02(const FConstraintAndActiveChannel& Channel)
```

Лямбда AST · строки 1220–1226

```
1219 Захват лямбды — [&OptionalTimeArray]
1221 Если (OptionalTimeArray.IsEmpty())
1223   Возвращает Channel.ActiveChannel.GetData().GetTimes()
1225 Возвращает OptionalTimeArray
```

<a id="sym-1062075"></a>

## FMovieSceneConstraintChannelHelper::CompensateIfNeeded::__anonc65a8e370f02

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 1233 · function

```
FMovieSceneConstraintChannelHelper::CompensateIfNeeded::__anonc65a8e370f02(const FConstraintAndActiveChannel& InChannel)
```

Лямбда AST · строки 1233–1247

```
1232 Захват лямбды — [InChildHash]
1234 Если (!InChannel.GetConstraint().Get())
1236   Возвращает false
1239 Если ((InChildHash != INDEX_NONE) && (InChannel.GetConstraint()->GetTargetHash() != InChildHash))
1241   Возвращает false
1244 Объявляет — const UTickableTransformConstraint* Constraint = Cast<UTickableTransformConstraint>(InChannel.GetConstraint().Get());
1246 Возвращает Constraint && (InChildHash == INDEX_NONE || Constraint->GetTargetHash() == InChildHash) && Constraint->NeedsCompensation()
```

<a id="sym-1062076"></a>

## FMovieSceneConstraintChannelHelper::CompensateIfNeeded::__anonc65a8e371002

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 1273 · function

```
FMovieSceneConstraintChannelHelper::CompensateIfNeeded::__anonc65a8e371002(const CompensationData& InData)
```

Лямбда AST · строки 1273–1275

```
1272 Захват лямбды — [Constraint]
1274 Возвращает InData.Key->GetTargetHash() == Constraint->GetTargetHash()
```

<a id="sym-1062077"></a>

## FMovieSceneConstraintChannelHelper::GetConstraintSectionAndChannel

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 1324 · function

```
FConstraintSections FMovieSceneConstraintChannelHelper::GetConstraintSectionAndChannel(const UTickableTransformConstraint * InConstraint,const TSharedPtr<ISequencer> & InSequencer)
```

AST · строки 1324–1359

```
1328 Объявляет — FConstraintSections ReturnValue;
1330 Если (InSequencer.IsValid() == false)
1332   Возвращает ReturnValue
1334 Объявляет — const TObjectPtr<UTransformableHandle>& ChildHandle = InConstraint->ChildTRSHandle;
1336 Объявляет — const FConstraintChannelInterfaceRegistry& InterfaceRegistry = FConstraintChannelInterfaceRegistry::Get();
1337 Записывает в ReturnValue.Interface значение InterfaceRegistry.FindConstraintChannelInterface(ChildHandle->GetClass())
1338 Если (!ReturnValue.Interface)
1340   Возвращает ReturnValue
1343 Записывает в ReturnValue.ConstraintSection значение ReturnValue.Interface->GetHandleConstraintSection(ChildHandle, InSequencer)
1344 Записывает в ReturnValue.ChildTransformSection значение ReturnValue.Interface->GetHandleSection(ChildHandle, InSequencer)
1346 Объявляет — ITransformConstraintChannelInterface* ParentInterface = InterfaceRegistry.FindConstraintChannelInterface(InConstraint->ParentTRSHandle->GetClass());
1347 Если (ParentInterface)
1349   Записывает в ReturnValue.ParentTransformSection значение ParentInterface->GetHandleSection(InConstraint->ParentTRSHandle, InSequencer)
1351 Объявляет — IMovieSceneConstrainedSection* ConstrainedSection = Cast<IMovieSceneConstrainedSection>(ReturnValue.ConstraintSection);
1352 Если (ConstrainedSection == nullptr )
1354   Возвращает ReturnValue
1357 Записывает в ReturnValue.ActiveChannel значение ConstrainedSection->GetConstraintChannel(InConstraint->ConstraintID)
1358 Возвращает ReturnValue
```

<a id="sym-1062078"></a>

## FMovieSceneConstraintChannelHelper::GetTransformFramesForConstraintHandles

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 1361 · function

```
void FMovieSceneConstraintChannelHelper::GetTransformFramesForConstraintHandles(const UTickableTransformConstraint * InConstraint,const TSharedPtr<ISequencer> & InSequencer,const FFrameNumber & StartFrame,const FFrameNumber & EndFrame,TArray<FFrameNumber> & OutFramesToBake)
```

AST · строки 1361–1421

```
1368 Если ((InConstraint == nullptr) || (InConstraint->ChildTRSHandle == nullptr) || (InConstraint->ParentTRSHandle == nullptr))
1370   Завершает вызов без значения
1373 Объявляет — FConstraintSections ConstraintSections = FMovieSceneConstraintChannelHelper::GetConstraintSectionAndChannel( InConstraint, InSequencer);
1375 Если (ConstraintSections.ChildTransformSection)
1377   Объявляет — const TArrayView<FMovieSceneFloatChannel*> FloatTransformChannels = InConstraint->ChildTRSHandle->GetFloatChannels(ConstraintSections.ChildTransformSection);
1378   Объявляет — TArray<FFrameNumber> TransformFrameTimes = FMovieSceneConstraintChannelHelper::GetTransformTimes( FloatTransformChannels, StartFrame, EndFrame);
1382   Перебор — for (FFrameNumber& Frame : TransformFrameTimes)
1384     Вызывает OutFramesToBake.Add(Frame)
1387   Объявляет — const TArrayView<FMovieSceneDoubleChannel*> DoubleTransformChannels = InConstraint->ChildTRSHandle->GetDoubleChannels(ConstraintSections.ChildTransformSection);
1388   Записывает в TransformFrameTimes значение FMovieSceneConstraintChannelHelper::GetTransformTimes( DoubleTransformChannels, StartFrame, EndFrame)
1392   Перебор — for (FFrameNumber& Frame : TransformFrameTimes)
1394     Вызывает OutFramesToBake.Add(Frame)
1398 Если (ConstraintSections.ParentTransformSection)
1400   Объявляет — const TArrayView<FMovieSceneFloatChannel*> FloatTransformChannels = InConstraint->ParentTRSHandle->GetFloatChannels(ConstraintSections.ParentTransformSection);
1401   Объявляет — TArray<FFrameNumber> TransformFrameTimes = FMovieSceneConstraintChannelHelper::GetTransformTimes( FloatTransformChannels, StartFrame, EndFrame);
1405   Перебор — for (FFrameNumber& Frame : TransformFrameTimes)
1407     Вызывает OutFramesToBake.Add(Frame)
1410   Объявляет — const TArrayView<FMovieSceneDoubleChannel*> DoubleTransformChannels = InConstraint->ParentTRSHandle->GetDoubleChannels(ConstraintSections.ParentTransformSection);
1411   Записывает в TransformFrameTimes значение FMovieSceneConstraintChannelHelper::GetTransformTimes( DoubleTransformChannels, StartFrame, EndFrame)
1415   Перебор — for (FFrameNumber& Frame : TransformFrameTimes)
1417     Вызывает OutFramesToBake.Add(Frame)
```

<a id="sym-1062079"></a>

## FMovieSceneConstraintChannelHelper::GetHandleInterface

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 1423 · function

```
ITransformConstraintChannelInterface * FMovieSceneConstraintChannelHelper::GetHandleInterface(const UTransformableHandle * InHandle)
```

AST · строки 1423–1432

```
1425 Если (!IsValid(InHandle) || !InHandle->IsValid())
1427   Возвращает nullptr
1430 Объявляет — const FConstraintChannelInterfaceRegistry& InterfaceRegistry = FConstraintChannelInterfaceRegistry::Get();
1431 Возвращает InterfaceRegistry.FindConstraintChannelInterface(InHandle->GetClass())
```

<a id="sym-1062080"></a>

## FMovieSceneConstraintChannelHelper::IsHandleSpawnable

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 1434 · function

```
bool FMovieSceneConstraintChannelHelper::IsHandleSpawnable(const TSharedPtr<ISequencer> & InSequencer,const UTransformableHandle * InHandle)
```

AST · строки 1434–1451

```
1436 Если (!InHandle || !InSequencer.IsValid())
1438   Возвращает false
1441 Если (USceneComponent* SceneComponent = Cast<USceneComponent>(InHandle->GetTarget().Get()))
1443   Если (AActor* Actor = SceneComponent->GetTypedOuter<AActor>())
1445     Объявляет — const TOptional<FMovieSceneSpawnableAnnotation> Spawnable = FMovieSceneSpawnableAnnotation::Find(Actor);
1446     Возвращает Spawnable.IsSet()
1450 Возвращает false
```

<a id="sym-1062081"></a>

## FMovieSceneConstraintChannelHelper::CreateBindingIDForHandle

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 1453 · function

```
void FMovieSceneConstraintChannelHelper::CreateBindingIDForHandle(const TSharedPtr<ISequencer> & InSequencer,UTransformableHandle * InHandle)
```

AST · строки 1453–1493

```
1455 Если (InHandle == nullptr || InSequencer.IsValid() == false)
1457   Завершает вызов без значения
1461 Объявляет — static constexpr bool bCreateHandleIfMissing = true;
1463 Если (USceneComponent* SceneComponent = Cast<USceneComponent>(InHandle->GetTarget().Get()))
1465   Если (AActor* Actor = SceneComponent->GetTypedOuter<AActor>())
1467     Объявляет — TOptional<FMovieSceneSpawnableAnnotation> Spawnable = FMovieSceneSpawnableAnnotation::Find(Actor);
1468     Если (Spawnable.IsSet())
1471       Записывает в InHandle->ConstraintBindingID значение UE::MovieScene::FRelativeObjectBindingID(InSequencer->GetFocusedTemplateID(), Spawnable->SequenceID, Spawnable->ObjectBindingID, *(InSequencer.Get()))
1474     Иначе
1476       Объявляет — const FGuid Guid = InSequencer->GetHandleToObject(Actor, bCreateHandleIfMissing);
1477       Записывает в InHandle->ConstraintBindingID значение UE::MovieScene::FRelativeObjectBindingID(Guid)
1483     Если (InHandle->ConstraintBindingID.IsValid() && SceneComponent != Actor->GetRootComponent())
1485       Объявляет — const FGuid ComponentHandle = InSequencer->GetHandleToObject(SceneComponent, bCreateHandleIfMissing);
1486       Если (ComponentHandle.IsValid())
1488         Записывает в InHandle->ConstraintBindingID значение UE::MovieScene::FRelativeObjectBindingID(ComponentHandle)
```

<a id="sym-1062082"></a>

## FMovieSceneConstraintChannelHelper::HandleConstraintPropertyChanged

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 1495 · function

```
void FMovieSceneConstraintChannelHelper::HandleConstraintPropertyChanged(UTickableTransformConstraint * InConstraint,const FMovieSceneConstraintChannel & InActiveChannel,const FPropertyChangedEvent & InPropertyChangedEvent,const TSharedPtr<ISequencer> & InSequencer,UMovieSceneSection * InSection)
```

AST · строки 1495–1525

```
1502 Если (!InConstraint || !InSection || !InSequencer.IsValid())
1504   Завершает вызов без значения
1507 Объявляет — const FName PropertyName = InPropertyChangedEvent.GetPropertyName();
1508 Если (PropertyName == UTickableParentConstraint::GetScalingPropertyName())
1510   Возвращает CompensateScale(Cast<UTickableParentConstraint>(InConstraint), InActiveChannel, InSequencer, InSection)
1513 Объявляет — auto IsOffsetProperty = [](const FName InPropertyName) { return InPropertyName == GET_MEMBER_NAME_CHECKED(UTickableTranslationConstraint, OffsetTranslation) || InPropertyName == GET_MEMBER_NAME_CHECKED(UTickableRotationConstraint, OffsetRotation) || InPropertyName == GET_MEMBER_NAME_CHECKED(UTickableScaleConstraint, OffsetScale) || InPropertyName == GET_MEMBER_NAME_CHECKED(UTickableParentConstraint, OffsetTransform); };
1521 Если (IsOffsetProperty(PropertyName) || IsOffsetProperty(InPropertyChangedEvent.GetMemberPropertyName()))
1523   Возвращает HandleOffsetChanged(InConstraint, InActiveChannel, InSequencer)
```

<a id="sym-1062083"></a>

## FMovieSceneConstraintChannelHelper::HandleConstraintPropertyChanged::__anonc65a8e371102

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 1514 · function

```
FMovieSceneConstraintChannelHelper::HandleConstraintPropertyChanged::__anonc65a8e371102(const FName InPropertyName)
```

Лямбда AST · строки 1514–1519

```
1513 Захват лямбды — []
1515 Возвращает InPropertyName == GET_MEMBER_NAME_CHECKED(UTickableTranslationConstraint, OffsetTranslation) || InPropertyName == GET_MEMBER_NAME_CHECKED(UTickableRotationConstraint, OffsetRotation) || InPropertyName == GET_MEMBER_NAME_CHECKED(UTickableScaleConstraint, OffsetScale) || InPropertyName == GET_MEMBER_NAME_CHECKED(UTickableParentConstraint, OffsetTransform)
```

<a id="sym-1062084"></a>

## FMovieSceneConstraintChannelHelper::CompensateScale

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 1527 · function

```
void FMovieSceneConstraintChannelHelper::CompensateScale(UTickableParentConstraint * InParentConstraint,const FMovieSceneConstraintChannel & InActiveChannel,const TSharedPtr<ISequencer> & InSequencer,UMovieSceneSection * InSection)
```

AST · строки 1527–1612

```
1533 Если (!InParentConstraint)
1535   Завершает вызов без значения
1538 Объявляет — TObjectPtr<UTransformableHandle> Handle = InParentConstraint->ChildTRSHandle;
1539 Объявляет — ITransformConstraintChannelInterface* Interface = GetHandleInterface(Handle);
1540 Если (!Interface)
1542   Завершает вызов без значения
1545 Объявляет — const TArrayView<const FFrameNumber> Times = InActiveChannel.GetTimes();
1546 Если (Times.IsEmpty())
1548   Завершает вызов без значения
1552 Объявляет — const TArrayView<FMovieSceneFloatChannel*> FloatTransformChannels = Handle->GetFloatChannels(InSection);
1553 Объявляет — const TArrayView<FMovieSceneDoubleChannel*> DoubleTransformChannels = Handle->GetDoubleChannels(InSection);
1556 Объявляет — TArray<FFrameNumber> ActiveTimes;
1557 Если (!FloatTransformChannels.IsEmpty())
1559   Вызывает GetFramesWithinActiveState(InActiveChannel, FloatTransformChannels, ActiveTimes)
1561 Иначе
1563   Вызывает GetFramesWithinActiveState(InActiveChannel, DoubleTransformChannels, ActiveTimes)
1566 Если (ActiveTimes.IsEmpty())
1568   Завершает вызов без значения
1571 Объявляет — const bool bRefScalingValue = InParentConstraint->IsScalingEnabled();
1578 Вызывает InParentConstraint->SetScaling(!bRefScalingValue)
1580 Объявляет — TGuardValue<bool> CompensateGuard(bDoNotCompensate, true);
1581 Вызывает InSection->Modify()
1583 Объявляет — FCompensationEvaluator Evaluator(InParentConstraint);
1584 Объявляет — const FCompensationEvaluator::FEvalParameters EvalParams(InSequencer, ActiveTimes);
1585 Объявляет — UWorld* World = GCurrentLevelEditingViewportClient ? GCurrentLevelEditingViewportClient->GetWorld() : nullptr;
1586 Вызывает Evaluator.CacheTransforms(World, EvalParams)
1588 Объявляет — TArray<FTransform>& ChildLocals = Evaluator.ChildLocals;
1589 Объявляет — const TArray<FTransform>& ChildGlobals = Evaluator.ChildGlobals;
1590 Объявляет — const TArray<FTransform>& SpaceGlobals = Evaluator.SpaceGlobals;
1592 Объявляет — const int32 NumTransforms = ChildLocals.Num();
1594 Если (bRefScalingValue)
1597   Цикл — for (int Index = 0; Index < NumTransforms; Index++)
1599     Объявляет — FTransform& ChildLocal = ChildLocals[Index];
1600     Объявляет — const FTransform Offset = ChildGlobals[Index].GetRelativeTransform(SpaceGlobals[Index]);
1601     Вызывает ChildLocal.SetScale3D(Offset.GetScale3D())
1608 Вызывает Interface->AddHandleTransformKeys(InSequencer, Handle, ActiveTimes, ChildLocals, EMovieSceneTransformChannel::Scale)
1611 Вызывает InParentConstraint->SetScaling(bRefScalingValue)
```

<a id="sym-1062085"></a>

## FMovieSceneConstraintChannelHelper::HandleOffsetChanged

Source/Editor/MovieSceneTools/Private/Constraints/MovieSceneConstraintChannelHelper.cpp, строка 1614 · function

```
void FMovieSceneConstraintChannelHelper::HandleOffsetChanged(UTickableTransformConstraint * InConstraint,const FMovieSceneConstraintChannel & InActiveChannel,const TSharedPtr<ISequencer> & InSequencer)
```

AST · строки 1614–1657

```
1619 Если (!InConstraint || !InSequencer.IsValid())
1621   Завершает вызов без значения
1624 Объявляет — TObjectPtr<UTransformableHandle> Handle = InConstraint->ChildTRSHandle;
1625 Объявляет — ITransformConstraintChannelInterface* Interface = GetHandleInterface(Handle);
1626 Если (!Interface)
1628   Завершает вызов без значения
1631 Объявляет — const TArrayView<const FFrameNumber> Times = InActiveChannel.GetTimes();
1632 Если (Times.IsEmpty() && !InActiveChannel.IsInfinite())
1634   Завершает вызов без значения
1637 Объявляет — const FFrameRate TickResolution = InSequencer->GetFocusedTickResolution();
1638 Объявляет — const FFrameTime FrameTime = InSequencer->GetLocalTime().ConvertTo(TickResolution);
1639 Объявляет — const FFrameNumber Time = FrameTime.GetFrame();
1641 Объявляет — bool bIsActive = false;
1641 Вызывает InActiveChannel.Evaluate(Time, bIsActive)
1642 Если (bIsActive)
1644   Объявляет — const EMovieSceneTransformChannel Channels = InConstraint->GetChannelsToKey();
1647   Объявляет — FCompensationEvaluator Evaluator(InConstraint);
1648   Объявляет — UWorld* World = GCurrentLevelEditingViewportClient ? GCurrentLevelEditingViewportClient->GetWorld() : nullptr;
1649   Вызывает Evaluator.ComputeCurrentTransforms(World)
1652   Вызывает Interface->AddHandleTransformKeys(InSequencer, Handle, {Time}, {Evaluator.ChildLocals[0]}, Channels)
1655   Вызывает InSequencer->ForceEvaluate()
```

<a id="sym-1062086"></a>

## ITransformConstraintChannelInterface::ITransformConstraintChannelInterface

Source/Editor/MovieSceneTools/Private/Constraints/TransformConstraintChannelInterface.cpp, строка 13 · function

```
ITransformConstraintChannelInterface::ITransformConstraintChannelInterface()
```

Передаёт управление Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает Initialize()
```

<a id="sym-1062087"></a>

## ITransformConstraintChannelInterface::~ITransformConstraintChannelInterface

Source/Editor/MovieSceneTools/Private/Constraints/TransformConstraintChannelInterface.cpp, строка 18 · function

```
ITransformConstraintChannelInterface::~ITransformConstraintChannelInterface()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает Shutdown()
```

<a id="sym-1062088"></a>

## ITransformConstraintChannelInterface::Initialize

Source/Editor/MovieSceneTools/Private/Constraints/TransformConstraintChannelInterface.cpp, строка 23 · function

```
void ITransformConstraintChannelInterface::Initialize()
```

AST · строки 23–28

```
25 Объявляет — ISequencerModule& SequencerModule = FModuleManager::Get().LoadModuleChecked<ISequencerModule>("Sequencer");
26 Записывает в SequencerCreatedHandle значение SequencerModule.RegisterOnSequencerCreated( FOnSequencerCreated::FDelegate::CreateRaw(this, &ITransformConstraintChannelInterface::OnSequencerCreated))
```

<a id="sym-1062089"></a>

## ITransformConstraintChannelInterface::Shutdown

Source/Editor/MovieSceneTools/Private/Constraints/TransformConstraintChannelInterface.cpp, строка 30 · function

```
void ITransformConstraintChannelInterface::Shutdown()
```

AST · строки 30–49

```
32 Перебор — for (const TWeakPtr<ISequencer>& Sequencer : Sequencers)
34   Если (Sequencer.IsValid())
36     Вызывает Sequencer.Pin()->OnCloseEvent().RemoveAll(this)
39 Вызывает Sequencers.Reset()
41 Если (ISequencerModule* SequencerModulePtr = FModuleManager::Get().GetModulePtr<ISequencerModule>("Sequencer"))
43   Если (SequencerCreatedHandle.IsValid())
45     Вызывает SequencerModulePtr->UnregisterOnSequencerCreated(SequencerCreatedHandle)
48 Вызывает SequencerCreatedHandle.Reset()
```

<a id="sym-1062090"></a>

## ITransformConstraintChannelInterface::OnSequencerCreated

Source/Editor/MovieSceneTools/Private/Constraints/TransformConstraintChannelInterface.cpp, строка 51 · function

```
void ITransformConstraintChannelInterface::OnSequencerCreated(TSharedRef<ISequencer> InSequencer)
```

AST · строки 51–55

```
53 Вызывает Sequencers.Add(TWeakPtr<ISequencer>(InSequencer))
54 Вызывает InSequencer->OnCloseEvent().AddRaw(this, &ITransformConstraintChannelInterface::OnSequencerClosed)
```

<a id="sym-1062091"></a>

## ITransformConstraintChannelInterface::CanAddKey

Source/Editor/MovieSceneTools/Private/Constraints/TransformConstraintChannelInterface.cpp, строка 58 · function

```
bool ITransformConstraintChannelInterface::CanAddKey(const FMovieSceneConstraintChannel & InActiveChannel,const FFrameNumber & InTime,bool & ActiveValue)
```

AST · строки 58–82

```
60 Объявляет — const TMovieSceneChannelData<const bool> ChannelData = InActiveChannel.GetData();
61 Объявляет — const TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
62 Если (Times.IsEmpty())
64   Записывает в ActiveValue значение !InActiveChannel.IsInfinite()
65   Возвращает true
68 Если (const TOptional<bool> OptDefault = InActiveChannel.GetDefault())
70   Объявляет — const TArrayView<const bool> Values = ChannelData.GetValues();
71   Если (InTime < Times[0] && !Values[0])
73     Записывает в ActiveValue значение OptDefault && *OptDefault
74     Возвращает true
78 Вызывает InActiveChannel.Evaluate(InTime, ActiveValue)
79 Записывает в ActiveValue значение !ActiveValue
81 Возвращает true
```

<a id="sym-1062092"></a>

## ITransformConstraintChannelInterface::CleanDuplicates

Source/Editor/MovieSceneTools/Private/Constraints/TransformConstraintChannelInterface.cpp, строка 84 · function

```
void ITransformConstraintChannelInterface::CleanDuplicates(FMovieSceneConstraintChannel & InOutActiveChannel,TArray<FFrameNumber> & OutTimesRemoved)
```

AST · строки 84–117

```
86 Объявляет — TMovieSceneChannelData<bool> ChannelData = InOutActiveChannel.GetData();
87 Объявляет — const TArrayView<const FFrameNumber> Times = ChannelData.GetTimes();
88 Объявляет — const TArrayView<const bool> ActiveValues = ChannelData.GetValues();
90 Объявляет — const int32 NumTimes = Times.Num();
91 Если (NumTimes == 0 || ActiveValues.Num() != NumTimes)
93   Завершает вызов без значения
96 Если (NumTimes > 1)
98   Цикл — for (int32 Index = NumTimes-1; Index >= 1; --Index)
101     Если (ActiveValues[Index] == ActiveValues[Index-1])
103       Вызывает OutTimesRemoved.Add(Times[Index])
104       Вызывает ChannelData.RemoveKey(Index)
110 Объявляет — const TOptional<bool> OptDefault = InOutActiveChannel.GetDefault();
111 Объявляет — const bool bIsDefaultTrue = OptDefault && *OptDefault;
112 Если (!ActiveValues[0] && !bIsDefaultTrue)
114   Вызывает OutTimesRemoved.Add(Times[0])
115   Вызывает ChannelData.RemoveKey(0)
```

<a id="sym-1062093"></a>

## ITransformConstraintChannelInterface::OnSequencerClosed

Source/Editor/MovieSceneTools/Private/Constraints/TransformConstraintChannelInterface.cpp, строка 119 · function

```
void ITransformConstraintChannelInterface::OnSequencerClosed(TSharedRef<ISequencer> InSequencer)
```

AST · строки 119–144

```
121 Объявляет — UWorld* World = [InSequencer]() -> UWorld* { if (const TSharedPtr<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState = InSequencer->FindSharedPlaybackState()) { if (UObject* PlaybackContext = SharedPlaybackState->GetPlaybackContext()) { return PlaybackContext->GetWorld(); } } return nullptr; }();
133 Если (World)
135   Объявляет — UMovieSceneSequence* RootSceneSequence = InSequencer->GetRootMovieSceneSequence();
136   Если (const UMovieScene* RootMovieScene = RootSceneSequence ? RootSceneSequence->GetMovieScene() : nullptr)
138     Вызывает UnregisterMovieScene(RootMovieScene, World)
142 Вызывает InSequencer->OnCloseEvent().RemoveAll(this)
143 Вызывает Sequencers.Remove(InSequencer)
```

<a id="sym-1062094"></a>

## ITransformConstraintChannelInterface::OnSequencerClosed::__anonccbb4c760102

Source/Editor/MovieSceneTools/Private/Constraints/TransformConstraintChannelInterface.cpp, строка 122 · function

```
UWorld * ITransformConstraintChannelInterface::OnSequencerClosed::__anonccbb4c760102()
```

Лямбда AST · строки 122–131

```
121 Захват лямбды — [InSequencer]
123 Если (const TSharedPtr<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState = InSequencer->FindSharedPlaybackState())
125   Если (UObject* PlaybackContext = SharedPlaybackState->GetPlaybackContext())
127     Возвращает PlaybackContext->GetWorld()
130 Возвращает nullptr
```

<a id="sym-1062095"></a>

## ITransformConstraintChannelInterface::UnregisterMovieScene

Source/Editor/MovieSceneTools/Private/Constraints/TransformConstraintChannelInterface.cpp, строка 146 · function

```
void ITransformConstraintChannelInterface::UnregisterMovieScene(const UMovieScene * InMovieScene,UWorld * InWorld)
```

AST · строки 146–165

```
148 Если (!InMovieScene)
150   Завершает вызов без значения
153 Перебор — for (UMovieSceneTrack* Track: InMovieScene->GetTracks())
155   Вызывает UnregisterTrack(Track, InWorld)
158 Перебор — for (const FMovieSceneBinding& Binding: InMovieScene->GetBindings())
160   Перебор — for (UMovieSceneTrack* Track: Binding.GetTracks())
162     Вызывает UnregisterTrack(Track, InWorld)
```

<a id="sym-1062096"></a>

## ITransformConstraintChannelInterface::UnregisterTrack

Source/Editor/MovieSceneTools/Private/Constraints/TransformConstraintChannelInterface.cpp, строка 167 · function

```
void ITransformConstraintChannelInterface::UnregisterTrack(UMovieSceneTrack * InTrack,UWorld * InWorld)
```

AST · строки 167–183

```
169 Если (UMovieSceneSubTrack* SubTrack = Cast<UMovieSceneSubTrack>(InTrack))
171   Перебор — for (const UMovieSceneSection* Section: SubTrack->GetAllSections())
173     Если (const UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section))
175       Объявляет — const UMovieSceneSequence* SubSequence = SubSection->GetSequence();
176       Если (const UMovieScene* SubMovieScene = SubSequence ? SubSequence->GetMovieScene() : nullptr)
178         Вызывает UnregisterMovieScene(SubMovieScene, InWorld)
```

<a id="sym-1062097"></a>

## ITransformConstraintChannelInterface::UnregisterConstraints

Source/Editor/MovieSceneTools/Private/Constraints/TransformConstraintChannelInterface.cpp, строка 185 · function

```
void ITransformConstraintChannelInterface::UnregisterConstraints(IMovieSceneConstrainedSection * InSection,UWorld * InWorld)
```

AST · строки 185–205

```
187 Если (!InSection || !InWorld)
189   Завершает вызов без значения
192 Объявляет — const TArray<FConstraintAndActiveChannel> Constraints = InSection->GetConstraintsChannels();
193 Если (Constraints.IsEmpty())
195   Завершает вызов без значения
198 Перебор — for (const FConstraintAndActiveChannel& ConstraintAndActiveChannel : Constraints)
200   Если (UTickableConstraint* Constraint = ConstraintAndActiveChannel.GetConstraint())
202     Вызывает FConstraintsManagerController::Get(InWorld).UnregisterConstraint(Constraint)
```

<a id="sym-1062098"></a>

## FConstraintChannelInterfaceRegistry::Get

Source/Editor/MovieSceneTools/Private/Constraints/TransformConstraintChannelInterface.cpp, строка 207 · function

```
FConstraintChannelInterfaceRegistry & FConstraintChannelInterfaceRegistry::Get()
```

Границы Ctags · строки 207–211

```
209 Объявляет — static FConstraintChannelInterfaceRegistry Singleton;
210 Возвращает Singleton
```

<a id="sym-1062099"></a>

## FConstraintChannelInterfaceRegistry::FindConstraintChannelInterface

Source/Editor/MovieSceneTools/Private/Constraints/TransformConstraintChannelInterface.cpp, строка 213 · function

```
ITransformConstraintChannelInterface * FConstraintChannelInterfaceRegistry::FindConstraintChannelInterface(const UClass * InClass) const
```

AST · строки 213–218

```
215 Объявляет — const TUniquePtr<ITransformConstraintChannelInterface>* Interface = HandleToInterfaceMap.Find(InClass);
216 Вызывает ensureMsgf(Interface, TEXT("No constraint channel interface found for class %s. Did you call RegisterConstraintChannelInterface<> for that class?"), *InClass->GetName())
217 Возвращает Interface ? Interface->Get() : nullptr
```

<a id="sym-1062100"></a>

## SBoolCurveKeyEditor::Construct

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SBoolCurveKeyEditor.cpp, строка 17 · function

```
void SBoolCurveKeyEditor::Construct(const FArguments & InArgs,const TSequencerKeyEditor<FMovieSceneBoolChannel,bool> & InKeyEditor)
```

AST · строки 17–27

```
19 Записывает в KeyEditor значение InKeyEditor
21 Операция — ChildSlot [ SNew(SCheckBox) .IsChecked(this, &SBoolCurveKeyEditor::IsChecked) .OnCheckStateChanged(this, &SBoolCurveKeyEditor::OnCheckStateChanged) ]
```

<a id="sym-1062101"></a>

## SBoolCurveKeyEditor::IsChecked

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SBoolCurveKeyEditor.cpp, строка 29 · function

```
ECheckBoxState SBoolCurveKeyEditor::IsChecked() const
```

AST · строки 29–32

```
31 Возвращает KeyEditor.GetCurrentValue() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-1062102"></a>

## SBoolCurveKeyEditor::OnCheckStateChanged

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SBoolCurveKeyEditor.cpp, строка 34 · function

```
void SBoolCurveKeyEditor::OnCheckStateChanged(ECheckBoxState NewCheckboxState)
```

AST · строки 34–40

```
36 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetBoolKey", "Set Bool Key Value"));
38 Объявляет — const bool bNewValue = NewCheckboxState == ECheckBoxState::Checked;
39 Вызывает KeyEditor.SetValueWithNotify(bNewValue, EMovieSceneDataChangeType::TrackValueChangedRefreshImmediately)
```

<a id="sym-1062103"></a>

## SBoolCurveKeyEditor::SLATE_BEGIN_ARGS

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SBoolCurveKeyEditor.h, строка 19 · function

```
SBoolCurveKeyEditor::SLATE_BEGIN_ARGS(SBoolCurveKeyEditor)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1062104"></a>

## SBoolCurveKeyEditor::SLATE_END_ARGS

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SBoolCurveKeyEditor.h, строка 20 · prototype

```
SBoolCurveKeyEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1062105"></a>

## SBoolCurveKeyEditor::Construct

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SBoolCurveKeyEditor.h, строка 22 · prototype

```
void SBoolCurveKeyEditor::Construct(const FArguments & InArgs,const TSequencerKeyEditor<FMovieSceneBoolChannel,bool> & InKeyEditor)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062100)

<a id="sym-1062106"></a>

## SBoolCurveKeyEditor::IsChecked

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SBoolCurveKeyEditor.h, строка 26 · prototype

```
ECheckBoxState SBoolCurveKeyEditor::IsChecked() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062101)

<a id="sym-1062107"></a>

## SBoolCurveKeyEditor::OnCheckStateChanged

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SBoolCurveKeyEditor.h, строка 27 · prototype

```
void SBoolCurveKeyEditor::OnCheckStateChanged(ECheckBoxState)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062102)

<a id="sym-1062108"></a>

## SEnumCurveKeyEditor::Construct

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SEnumKeyEditor.cpp, строка 10 · function

```
void SEnumCurveKeyEditor::Construct(const FArguments & InArgs,const TSequencerKeyEditor<FMovieSceneByteChannel,uint8> & InKeyEditor,UEnum * Enum)
```

AST · строки 10–22

```
12 Записывает в KeyEditor значение InKeyEditor
14 Операция — ChildSlot [ MovieSceneToolHelpers::MakeEnumComboBox( Enum, TAttribute<int32>::Create(TAttribute<int32>::FGetter::CreateSP(this, &SEnumCurveKeyEditor::OnGetCurrentValueAsInt)), SEnumComboBox::FOnEnumSelectionChanged::CreateSP(this, &SEnumCurveKeyEditor::OnChangeKey) ) ]
```

<a id="sym-1062109"></a>

## SEnumCurveKeyEditor::OnChangeKey

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SEnumKeyEditor.cpp, строка 24 · function

```
void SEnumCurveKeyEditor::OnChangeKey(int32 Selection,ESelectInfo::Type SelectionType)
```

AST · строки 24–28

```
26 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetKey", "Set Enum Key Value"));
27 Вызывает KeyEditor.SetValueWithNotify(Selection, EMovieSceneDataChangeType::TrackValueChangedRefreshImmediately)
```

<a id="sym-1062110"></a>

## SEnumCurveKeyEditor::SLATE_BEGIN_ARGS

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SEnumKeyEditor.h, строка 13 · function

```
SEnumCurveKeyEditor::SLATE_BEGIN_ARGS(SEnumCurveKeyEditor)
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-1062111"></a>

## SEnumCurveKeyEditor::SLATE_END_ARGS

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SEnumKeyEditor.h, строка 14 · prototype

```
SEnumCurveKeyEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1062112"></a>

## SEnumCurveKeyEditor::Construct

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SEnumKeyEditor.h, строка 16 · prototype

```
void SEnumCurveKeyEditor::Construct(const FArguments & InArgs,const TSequencerKeyEditor<FMovieSceneByteChannel,uint8> & InKeyEditor,UEnum * Enum)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062108)

<a id="sym-1062113"></a>

## SEnumCurveKeyEditor::OnGetCurrentValueAsInt

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SEnumKeyEditor.h, строка 20 · function

```
int32 SEnumCurveKeyEditor::OnGetCurrentValueAsInt() const
```

Возвращает результат KeyEditor.GetCurrentValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает KeyEditor.GetCurrentValue()
```

<a id="sym-1062114"></a>

## SEnumCurveKeyEditor::OnChangeKey

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SEnumKeyEditor.h, строка 21 · prototype

```
void SEnumCurveKeyEditor::OnChangeKey(int32 Selection,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062109)

<a id="sym-1062115"></a>

## SNonThrottledSpinBox::OnMouseButtonDown

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SNumericKeyEditor.h, строка 20 · function

```
FReply SNonThrottledSpinBox::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 20–28

```
22 Объявляет — FReply Reply = SSpinBox<T>::OnMouseButtonDown(MyGeometry, MouseEvent);
23 Если (Reply.IsEventHandled())
25   Вызывает Reply.PreventThrottling()
27 Возвращает Reply
```

<a id="sym-1062116"></a>

## SNonThrottledSpinBox::OnFocusReceived

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SNumericKeyEditor.h, строка 30 · function

```
FReply SNonThrottledSpinBox::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 30–34

```
32 Вызывает KeyEditor->BeginEditing(KeyEditor->GetCurrentTime())
33 Возвращает SSpinBox<T>::OnFocusReceived(MyGeometry, InFocusEvent)
```

<a id="sym-1062117"></a>

## SNonThrottledSpinBox::SetKeyEditor

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SNumericKeyEditor.h, строка 36 · function

```
void SNonThrottledSpinBox::SetKeyEditor(TSharedPtr<ISequencerKeyEditor<T>> InKeyEditor)
```

Выполняет присваивание KeyEditor из InKeyEditor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–39

```
38 Записывает в KeyEditor значение InKeyEditor
```

<a id="sym-1062118"></a>

## SNumericKeyEditorWidget::SLATE_BEGIN_ARGS

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SNumericKeyEditor.h, строка 53 · function

```
SNumericKeyEditorWidget::SLATE_BEGIN_ARGS(SNumericKeyEditorWidget)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1062119"></a>

## SNumericKeyEditorWidget::SLATE_END_ARGS

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SNumericKeyEditor.h, строка 54 · function

```
SNumericKeyEditorWidget::SLATE_END_ARGS()
```

Границы Ctags · строки 54–63

```
59 Объявляет — TSharedRef<TSequencerKeyEditorWrapper<ChannelType, NumericType>> KeyEditorWrapper = MakeShared<TSequencerKeyEditorWrapper<ChannelType, NumericType>>(InKeyEditor);
62 Вызывает Construct(InArgs, KeyEditorWrapper)
```

<a id="sym-1062120"></a>

## SNumericKeyEditorWidget::Construct

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SNumericKeyEditor.h, строка 65 · function

```
void SNumericKeyEditorWidget::Construct(const FArguments & InArgs,const TSharedRef<ISequencerKeyEditor<NumericType>> & InKeyEditor)
```

AST · строки 65–117

```
67 Записывает в KeyEditor значение InKeyEditor
69 Объявляет — const FProperty* Property = nullptr;
70 Объявляет — ISequencer* Sequencer = InKeyEditor->GetSequencer();
71 Объявляет — FTrackInstancePropertyBindings* PropertyBindings = InKeyEditor->GetPropertyBindings();
72 Если (Sequencer && PropertyBindings)
74   Перебор — for (TWeakObjectPtr<> WeakObject : Sequencer->FindBoundObjects(InKeyEditor->GetObjectBindingID(), Sequencer->GetFocusedTemplateID()))
76     Если (UObject* Object = WeakObject.Get())
78       Записывает в Property значение PropertyBindings->GetProperty(*Object)
79       Если (Property)
81         Выходит из ближайшего цикла или switch — break;
87 Объявляет — const typename TNumericPropertyParams<NumericType>::FMetaDataGetter MetaDataGetter = TNumericPropertyParams<NumericType>::FMetaDataGetter::CreateLambda([&](const FName& Key) { return InKeyEditor->GetMetaData(Key); });
92 Объявляет — TNumericPropertyParams<NumericType> NumericPropertyParams(Property, MetaDataGetter);
94 Операция — ChildSlot [ SAssignNew(SpinBox, SNonThrottledSpinBox<NumericType>) .Style(&FAppStyle::GetWidgetStyle<FSpinBoxStyle>("Sequencer.HyperlinkSpinBox")) .Font(FAppStyle::GetFontStyle("Sequencer.AnimationOutliner.RegularFont")) .MinValue(NumericPropertyParams.MinValue) .MaxValue(NumericPropertyParams.MaxValue) .TypeInterface(InKeyEditor->GetNumericTypeInterface()) .MinSliderValue(NumericPropertyParams.MinSliderValue) .MaxSliderValue(NumericPropertyParams.MaxSliderValue) .SliderExponent(NumericPropertyParams.SliderExponent) .Delta(NumericPropertyParams.Delta) // LinearDeltaSensitivity needs to be left unset if not provided, rather than being set to some default .LinearDeltaSensitivity(NumericPropertyParams.GetLinearDeltaSensitivityAttribute()) .WheelStep(NumericPropertyParams.WheelStep) .Value_Raw(KeyEditor.Get(), &ISequencerKeyEditor<NumericType>::GetCurrentValue) .OnValueChanged(this, &SNumericKeyEditorWidget::OnValueChanged) .OnValueCommitted(this, &SNumericKeyEditorWidget::OnValueCommitted) .OnBeginSliderMovement(this, &SNumericKeyEditorWidget::OnBeginSliderMovement) .OnEndSliderMovement(this, &SNumericKeyEditorWidget::OnEndSliderMovement) ]
116 Вызывает SpinBox->SetKeyEditor(KeyEditor)
```

<a id="sym-1062121"></a>

## SNumericKeyEditorWidget::Construct::__anon445686160102

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SNumericKeyEditor.h, строка 88 · function

```
SNumericKeyEditorWidget::Construct::__anon445686160102(const FName& Key)
```

Лямбда AST · строки 88–90

```
87 Захват лямбды — [&]
89 Возвращает InKeyEditor->GetMetaData(Key)
```

<a id="sym-1062122"></a>

## SNumericKeyEditorWidget::GetForegroundColor

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SNumericKeyEditor.h, строка 121 · function

```
FSlateColor SNumericKeyEditorWidget::GetForegroundColor() const
```

AST · строки 121–131

```
123 Если (KeyEditor->GetEditingKeySelection())
125   Возвращает FLinearColor::Yellow
127 Иначе
129   Возвращает FSlateColor::UseForeground()
```

<a id="sym-1062123"></a>

## SNumericKeyEditorWidget::OnBeginSliderMovement

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SNumericKeyEditor.h, строка 133 · function

```
void SNumericKeyEditorWidget::OnBeginSliderMovement()
```

AST · строки 133–137

```
135 Записывает в bSliding значение true
136 Вызывает GEditor->BeginTransaction(LOCTEXT("SetNumericKey", "Set Key Value"))
```

<a id="sym-1062124"></a>

## SNumericKeyEditorWidget::OnEndSliderMovement

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SNumericKeyEditor.h, строка 139 · function

```
void SNumericKeyEditorWidget::OnEndSliderMovement(NumericType Value)
```

AST · строки 139–147

```
141 Если (GEditor->IsTransactionActive())
143   Вызывает KeyEditor->SetValue(Value)
144   Вызывает GEditor->EndTransaction()
146 Записывает в bSliding значение false
```

<a id="sym-1062125"></a>

## SNumericKeyEditorWidget::OnValueChanged

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SNumericKeyEditor.h, строка 149 · function

```
void SNumericKeyEditorWidget::OnValueChanged(NumericType Value)
```

AST · строки 149–157

```
153 Если (bSliding)
155   Вызывает KeyEditor->SetValueWithNotify(Value, EMovieSceneDataChangeType::TrackValueChanged)
```

<a id="sym-1062126"></a>

## SNumericKeyEditorWidget::OnValueCommitted

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SNumericKeyEditor.h, строка 159 · function

```
void SNumericKeyEditorWidget::OnValueCommitted(NumericType Value,ETextCommit::Type CommitInfo)
```

AST с фрагментами · строки 159–172

```
161 Если (CommitInfo == ETextCommit::OnEnter || CommitInfo == ETextCommit::OnUserMovedFocus #if !UE_BUILD_SHIPPING || CommitInfo == ETextCommit::Default #endif // !UE_BUILD_SHIPPING )
167   Объявляет — const FScopedTransaction Transaction( LOCTEXT("SetNumericKey", "Set Key Value") );
168   Вызывает KeyEditor->SetValueWithNotify(Value, EMovieSceneDataChangeType::TrackValueChangedRefreshImmediately)
171 Вызывает KeyEditor->EndEditing()
```

<a id="sym-1062127"></a>

## SStringCurveKeyEditor::Construct

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SStringCurveKeyEditor.cpp, строка 16 · function

```
void SStringCurveKeyEditor::Construct(const FArguments & InArgs,const TSequencerKeyEditor<FMovieSceneStringChannel,FString> & InKeyEditor)
```

AST · строки 16–30

```
18 Записывает в KeyEditor значение InKeyEditor
20 Операция — ChildSlot [ SNew(SEditableTextBox) .Padding(FMargin(0.0, 2.0, 0.0, 2.0)) .Font(FAppStyle::GetFontStyle("Sequencer.AnimationOutliner.RegularFont")) .MinDesiredWidth(10.f) .SelectAllTextWhenFocused(true) .Text(this, &SStringCurveKeyEditor::GetText) .OnTextCommitted(this, &SStringCurveKeyEditor::OnTextCommitted) ]
```

<a id="sym-1062128"></a>

## SStringCurveKeyEditor::GetText

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SStringCurveKeyEditor.cpp, строка 32 · function

```
FText SStringCurveKeyEditor::GetText() const
```

AST · строки 32–35

```
34 Возвращает FText::FromString(KeyEditor.GetCurrentValue())
```

<a id="sym-1062129"></a>

## SStringCurveKeyEditor::OnTextCommitted

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SStringCurveKeyEditor.cpp, строка 37 · function

```
void SStringCurveKeyEditor::OnTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 37–41

```
39 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetStringKey", "Set String Key Value"));
40 Вызывает KeyEditor.SetValueWithNotify(InText.ToString(), EMovieSceneDataChangeType::TrackValueChangedRefreshImmediately)
```

<a id="sym-1062130"></a>

## SStringCurveKeyEditor::SLATE_BEGIN_ARGS

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SStringCurveKeyEditor.h, строка 19 · function

```
SStringCurveKeyEditor::SLATE_BEGIN_ARGS(SStringCurveKeyEditor)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1062131"></a>

## SStringCurveKeyEditor::SLATE_END_ARGS

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SStringCurveKeyEditor.h, строка 20 · prototype

```
SStringCurveKeyEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1062132"></a>

## SStringCurveKeyEditor::Construct

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SStringCurveKeyEditor.h, строка 22 · prototype

```
void SStringCurveKeyEditor::Construct(const FArguments & InArgs,const TSequencerKeyEditor<FMovieSceneStringChannel,FString> & InKeyEditor)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062127)

<a id="sym-1062133"></a>

## SStringCurveKeyEditor::GetText

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SStringCurveKeyEditor.h, строка 26 · prototype

```
FText SStringCurveKeyEditor::GetText() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062128)

<a id="sym-1062134"></a>

## SStringCurveKeyEditor::OnTextCommitted

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SStringCurveKeyEditor.h, строка 27 · prototype

```
void SStringCurveKeyEditor::OnTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062129)

<a id="sym-1062135"></a>

## STextCurveKeyEditor::Construct

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/STextCurveKeyEditor.cpp, строка 9 · function

```
void STextCurveKeyEditor::Construct(const FArguments & InArgs,const TSequencerKeyEditor<FMovieSceneTextChannel,FText> & InKeyEditor)
```

AST · строки 9–21

```
11 Записывает в KeyEditor значение InKeyEditor
13 Операция — ChildSlot [ SNew(SEditableTextBox) .MinDesiredWidth(10.f) .SelectAllTextWhenFocused(true) .Text(this, &STextCurveKeyEditor::GetText) .OnTextCommitted(this, &STextCurveKeyEditor::OnTextCommitted) ]
```

<a id="sym-1062136"></a>

## STextCurveKeyEditor::GetText

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/STextCurveKeyEditor.cpp, строка 23 · function

```
FText STextCurveKeyEditor::GetText() const
```

Возвращает результат KeyEditor.GetCurrentValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает KeyEditor.GetCurrentValue()
```

<a id="sym-1062137"></a>

## STextCurveKeyEditor::OnTextCommitted

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/STextCurveKeyEditor.cpp, строка 28 · function

```
void STextCurveKeyEditor::OnTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 28–32

```
30 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetTextKey", "Set Text Key Value"));
31 Вызывает KeyEditor.SetValueWithNotify(InText, EMovieSceneDataChangeType::TrackValueChangedRefreshImmediately)
```

<a id="sym-1062138"></a>

## STextCurveKeyEditor::SLATE_BEGIN_ARGS

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/STextCurveKeyEditor.h, строка 18 · function

```
STextCurveKeyEditor::SLATE_BEGIN_ARGS(STextCurveKeyEditor)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1062139"></a>

## STextCurveKeyEditor::SLATE_END_ARGS

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/STextCurveKeyEditor.h, строка 19 · prototype

```
STextCurveKeyEditor::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1062140"></a>

## STextCurveKeyEditor::GetText

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/STextCurveKeyEditor.h, строка 25 · prototype

```
FText STextCurveKeyEditor::GetText() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062136)

Комментарий исходника

```
Gets the evaluated Text value at the current sequencer time
```

<a id="sym-1062141"></a>

## STextCurveKeyEditor::OnTextCommitted

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/STextCurveKeyEditor.h, строка 28 · prototype

```
void STextCurveKeyEditor::OnTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062137)

Комментарий исходника

```
Updates the CachedText result to the committed text and adds/updates a key to the text channel at the current sequencer time
```

<a id="sym-1062142"></a>

## ISequencerKeyEditor::~ISequencerKeyEditor

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 24 · prototype

```
ISequencerKeyEditor::~ISequencerKeyEditor()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1062143"></a>

## ISequencerKeyEditor::GetNumericTypeInterface

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 26 · prototype

```
TSharedPtr<INumericTypeInterface<ValueType>> ISequencerKeyEditor::GetNumericTypeInterface() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1062144"></a>

## ISequencerKeyEditor::GetExternalValue

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 27 · prototype

```
TOptional<ValueType> ISequencerKeyEditor::GetExternalValue() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1062145"></a>

## ISequencerKeyEditor::GetCurrentValue

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 28 · prototype

```
ValueType ISequencerKeyEditor::GetCurrentValue() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1062146"></a>

## ISequencerKeyEditor::SetValue

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 29 · prototype

```
void ISequencerKeyEditor::SetValue(const ValueType & InValue)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1062147"></a>

## ISequencerKeyEditor::SetValueWithNotify

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 30 · prototype

```
void ISequencerKeyEditor::SetValueWithNotify(const ValueType & InValue,EMovieSceneDataChangeType NotifyType=EMovieSceneDataChangeType::TrackValueChanged)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1062148"></a>

## ISequencerKeyEditor::GetObjectBindingID

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 31 · prototype

```
const FGuid & ISequencerKeyEditor::GetObjectBindingID() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1062149"></a>

## ISequencerKeyEditor::GetSequencer

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 32 · prototype

```
ISequencer * ISequencerKeyEditor::GetSequencer() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1062150"></a>

## ISequencerKeyEditor::GetPropertyBindings

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 33 · prototype

```
FTrackInstancePropertyBindings * ISequencerKeyEditor::GetPropertyBindings() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1062151"></a>

## ISequencerKeyEditor::GetMetaData

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 34 · prototype

```
FString ISequencerKeyEditor::GetMetaData(const FName & Key) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1062152"></a>

## ISequencerKeyEditor::GetEditingKeySelection

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 35 · prototype

```
bool ISequencerKeyEditor::GetEditingKeySelection() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1062153"></a>

## ISequencerKeyEditor::GetCurrentTime

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 36 · prototype

```
FFrameTime ISequencerKeyEditor::GetCurrentTime() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1062154"></a>

## ISequencerKeyEditor::BeginEditing

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 37 · prototype

```
void ISequencerKeyEditor::BeginEditing(FFrameTime)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1062155"></a>

## ISequencerKeyEditor::EndEditing

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 38 · prototype

```
void ISequencerKeyEditor::EndEditing()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1062156"></a>

## TSequencerKeyEditor::TSequencerKeyEditor

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 44 · function

```
TSequencerKeyEditor::TSequencerKeyEditor()
```

AST · строки 44–45

```
45 Пустое тело функции.
```

<a id="sym-1062157"></a>

## TSequencerKeyEditor::TSequencerKeyEditor

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 47 · function

```
TSequencerKeyEditor::TSequencerKeyEditor(FGuid InObjectBindingID,TMovieSceneChannelHandle<ChannelType> InChannelHandle,TWeakObjectPtr<UMovieSceneSection> InWeakSection,TWeakPtr<ISequencer> InWeakSequencer,TWeakPtr<FTrackInstancePropertyBindings> InWeakPropertyBindings,TFunction<TOptional<ValueType> (UObject &,FTrackInstancePropertyBindings *)> InOnGetExternalValue)
```

AST · строки 47–61

```
55 Инициализирует — : ObjectBindingID(InObjectBindingID) , ChannelHandle(InChannelHandle) , WeakSection(InWeakSection) , WeakSequencer(InWeakSequencer) , WeakPropertyBindings(InWeakPropertyBindings) , OnGetExternalValue(InOnGetExternalValue)
61 Пустое тело функции.
```

<a id="sym-1062158"></a>

## TSequencerKeyEditor::Get

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 63 · function

```
TOptional<ValueType> TSequencerKeyEditor::Get(const FGuid & ObjectBindingID,ISequencer * Sequencer,FTrackInstancePropertyBindings * PropertyBindings,const TFunction<TOptional<ValueType> (UObject &,FTrackInstancePropertyBindings *)> & OnGetExternalValue)
```

AST · строки 63–83

```
65 Если (!Sequencer || !ObjectBindingID.IsValid() || !OnGetExternalValue)
67   Возвращает TOptional<ValueType>()
70 Перебор — for (TWeakObjectPtr<> WeakObject : Sequencer->FindBoundObjects(ObjectBindingID, Sequencer->GetFocusedTemplateID()))
72   Если (UObject* Object = WeakObject.Get())
74     Объявляет — TOptional<ValueType> ExternalValue = OnGetExternalValue(*Object, PropertyBindings);
75     Если (ExternalValue.IsSet())
77       Возвращает ExternalValue
82 Возвращает TOptional<ValueType>()
```

<a id="sym-1062159"></a>

## TSequencerKeyEditor::SetOwningObject

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 85 · function

```
void TSequencerKeyEditor::SetOwningObject(TWeakObjectPtr<UMovieSceneSignedObject> InWeakOwningObject)
```

Выполняет присваивание WeakOwningObject из InWeakOwningObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 85–88

```
87 Записывает в WeakOwningObject значение InWeakOwningObject
```

<a id="sym-1062160"></a>

## TSequencerKeyEditor::SetNumericTypeInterface

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 90 · function

```
void TSequencerKeyEditor::SetNumericTypeInterface(TSharedPtr<INumericTypeInterface<ValueType>> InNumericTypeInterface)
```

Выполняет присваивание NumericTypeInterface из InNumericTypeInterface. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–93

```
92 Записывает в NumericTypeInterface значение InNumericTypeInterface
```

<a id="sym-1062161"></a>

## TSequencerKeyEditor::GetNumericTypeInterface

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 95 · function

```
TSharedPtr<INumericTypeInterface<ValueType>> TSequencerKeyEditor::GetNumericTypeInterface() const
```

AST · строки 95–98

```
97 Возвращает NumericTypeInterface
```

<a id="sym-1062162"></a>

## TSequencerKeyEditor::GetExternalValue

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 100 · function

```
TOptional<ValueType> TSequencerKeyEditor::GetExternalValue() const
```

AST · строки 100–103

```
102 Возвращает Get(ObjectBindingID, WeakSequencer.Pin().Get(), WeakPropertyBindings.Pin().Get(), OnGetExternalValue)
```

<a id="sym-1062163"></a>

## TSequencerKeyEditor::GetCurrentValue

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 105 · function

```
ValueType TSequencerKeyEditor::GetCurrentValue() const
```

AST · строки 105–140

```
107 Объявляет — using namespace UE::MovieScene;
109 Объявляет — ChannelType* Channel = ChannelHandle.Get();
110 Объявляет — ISequencer* Sequencer = WeakSequencer.Pin().Get();
111 Объявляет — UMovieSceneSection* OwningSection = WeakSection.Get();
112 Объявляет — const FMovieSceneChannelMetaData* ChannelMetaData = ChannelHandle.GetMetaData();
114 Объявляет — ValueType Result{};
116 Если (Channel && ChannelMetaData && Sequencer && OwningSection)
118   Объявляет — FFrameTime LocalTime = GetCurrentTime();
119   Объявляет — const FFrameTime CurrentTime = UE::MovieScene::ClampToDiscreteRange(LocalTime, OwningSection->GetRange()) - ChannelMetaData->GetOffsetTime(OwningSection);
122   Если (!EvaluateChannel(OwningSection, Channel, CurrentTime, Result))
124     Если (TOptional<ValueType> ExternalValue = GetExternalValue())
126       Если (ExternalValue.IsSet())
128         Записывает в Result значение ExternalValue.GetValue()
133   Если (ChannelMetaData->bInvertValue)
135     Вызывает InvertValue(Result)
139 Возвращает Result
```

<a id="sym-1062164"></a>

## TSequencerKeyEditor::InitializeChannelGroups

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 142 · function

```
void TSequencerKeyEditor::InitializeChannelGroups()
```

AST · строки 142–185

```
144 Вызывает ChannelNameToInitialValue.Reset()
146 Объявляет — using namespace UE::MovieScene;
148 Объявляет — ChannelType* Channel = ChannelHandle.Get();
149 Объявляет — ISequencer* Sequencer = WeakSequencer.Pin().Get();
150 Объявляет — UMovieSceneSection* OwningSection = WeakSection.Get();
151 Объявляет — const FMovieSceneChannelMetaData* ChannelMetaData = ChannelHandle.GetMetaData();
153 Если (Channel && ChannelMetaData && Sequencer && OwningSection)
155   Объявляет — FFrameTime LocalTime = GetCurrentTime();
156   Объявляет — const FFrameTime CurrentTime = UE::MovieScene::ClampToDiscreteRange(LocalTime, OwningSection->GetRange()) - ChannelMetaData->GetOffsetTime(OwningSection);
159   Объявляет — const FMovieSceneChannelProxy& ChannelProxy = OwningSection->GetChannelProxy();
160   Объявляет — TArray<FMovieSceneChannelHandle> GroupedChannels = GetGroupedChannels(ChannelProxy, ChannelMetaData->Group);
161   Перебор — for (FMovieSceneChannelHandle GroupChannelHandle : GroupedChannels)
163     Объявляет — const FMovieSceneChannelMetaData* GroupChannelMetaData = GroupChannelHandle.GetMetaData();
164     Если (!GroupChannelMetaData)
166       Переходит к следующей итерации — continue;
169     Если (ChannelType* GroupChannel = reinterpret_cast<ChannelType*>(GroupChannelHandle.Get()))
171       Объявляет — ValueType Result{};
173       Если (EvaluateChannel(OwningSection, GroupChannel, CurrentTime, Result))
175         Если (GroupChannelMetaData->bInvertValue)
177           Вызывает InvertValue(Result)
180         Вызывает ChannelNameToInitialValue.Add(GroupChannelMetaData->Name, Result)
```

<a id="sym-1062165"></a>

## TSequencerKeyEditor::GetEditingKeySelection

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 187 · function

```
bool TSequencerKeyEditor::GetEditingKeySelection() const
```

AST · строки 187–216

```
189 Объявляет — using namespace UE::MovieScene;
190 Объявляет — using namespace Sequencer;
191 Объявляет — using namespace UE::Sequencer;
193 Объявляет — ChannelType* Channel = ChannelHandle.Get();
195 Объявляет — ISequencer* Sequencer = WeakSequencer.Pin().Get();
196 Объявляет — const FKeySelection& KeySelection = Sequencer->GetViewModel()->GetSelection()->KeySelection;
199 Объявляет — bool bAllowEditingKeySelection = false;
200 Объявляет — int32 NumSelectedKeys = 0;
201 Перебор — for (FKeyHandle Key : KeySelection)
204   Объявляет — TSharedPtr<FChannelModel> ChannelModel = KeySelection.GetModelForKey(Key);
205   Если (ChannelModel && ChannelModel->GetChannel() == Channel)
207     Операция — ++NumSelectedKeys
208     Если (NumSelectedKeys > 1)
210       Возвращает true
215 Возвращает false
```

<a id="sym-1062166"></a>

## TSequencerKeyEditor::GetGroupedChannels

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 218 · function

```
TArray<FMovieSceneChannelHandle> TSequencerKeyEditor::GetGroupedChannels(const FMovieSceneChannelProxy & ChannelProxy,const FText & Group)
```

AST · строки 218–232

```
220 Объявляет — TArray<FMovieSceneChannelHandle> GroupedChannelHandles;
222 Перебор — for (const FMovieSceneChannelMetaData& EachChannelMetaData : ChannelProxy.GetMetaData<ChannelType>())
224   Если (EachChannelMetaData.Group.IdenticalTo(Group))
226     Объявляет — FMovieSceneChannelHandle GroupChannelHandle = ChannelProxy.GetChannelByName(EachChannelMetaData.Name);
227     Вызывает GroupedChannelHandles.Add(GroupChannelHandle)
231 Возвращает GroupedChannelHandles
```

<a id="sym-1062167"></a>

## TSequencerKeyEditor::SetValue

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 234 · function

```
void TSequencerKeyEditor::SetValue(const ValueType & InValue)
```

AST · строки 234–435

```
236 Объявляет — using namespace UE::MovieScene;
237 Объявляет — using namespace Sequencer;
238 Объявляет — using namespace UE::Sequencer;
240 Объявляет — UMovieSceneSection* OwningSection = WeakSection.Get();
241 Если (!OwningSection)
243   Завершает вызов без значения
246 Объявляет — ChannelType* Channel = ChannelHandle.Get();
247 Объявляет — ISequencer* Sequencer = WeakSequencer.Pin().Get();
248 Объявляет — const FMovieSceneChannelMetaData* ChannelMetaData = ChannelHandle.GetMetaData();
250 Если (OwningSection->IsReadOnly() || !Channel || !Sequencer || !ChannelMetaData)
252   Завершает вызов без значения
255 Объявляет — UMovieSceneSignedObject* Owner = WeakOwningObject.Get();
256 Если (!Owner)
258   Записывает в Owner значение OwningSection
261 Вызывает Owner->Modify()
262 Вызывает Owner->SetFlags(RF_Transactional)
267 Если (Owner != OwningSection)
269   Вызывает OwningSection->Modify()
272 Объявляет — const bool bAutoSetTrackDefaults = Sequencer->GetAutoSetTrackDefaults();
273 Объявляет — const bool bPreserveRatio = ChannelMetaData ? ChannelMetaData->bPreserveRatio : false;
274 Объявляет — const bool bCanPreserveRatio = ChannelMetaData ? ChannelMetaData->bCanPreserveRatio : false;
276 Объявляет — const FKeySelection& KeySelection = Sequencer->GetViewModel()->GetSelection()->KeySelection;
278 Объявляет — ValueType NewValue = InValue;
279 Если (ChannelMetaData && ChannelMetaData->bInvertValue)
281   Вызывает InvertValue(NewValue)
284 Объявляет — FFrameTime LocalTime = GetCurrentTime();
285 Объявляет — const FFrameNumber CurrentTime = LocalTime.RoundToFrame() - ChannelMetaData->GetOffsetTime(OwningSection);
287 Объявляет — const bool bEditingKeySelection = GetEditingKeySelection();
288 Если (bEditingKeySelection)
290   Перебор — for (FKeyHandle Key : KeySelection)
293     Объявляет — TSharedPtr<FChannelModel> ChannelModel = KeySelection.GetModelForKey(Key);
294     Если (ChannelModel && ChannelModel->GetKeyArea() && ChannelModel->GetKeyArea()->GetChannel().GetChannelTypeName() == ChannelHandle.GetChannelTypeName())
296       Объявляет — UMovieSceneSection* Section = ChannelModel->GetSection();
297       Если (Section && Section->TryModify())
299         Вызывает AssignValue(reinterpret_cast<ChannelType*>(ChannelModel->GetChannel()), Key, NewValue)
304 Иначе
304   Если (bPreserveRatio && bCanPreserveRatio)
306     Объявляет — const FMovieSceneChannelProxy& ChannelProxy = OwningSection->GetChannelProxy();
308     Объявляет — TArray<FMovieSceneChannelHandle> GroupedChannels = GetGroupedChannels(ChannelProxy, ChannelMetaData->Group);
311     Объявляет — bool bHasAnyKeys = false;
312     Перебор — for (FMovieSceneChannelHandle GroupChannelHandle : GroupedChannels)
314       Если (ChannelType* GroupChannel = reinterpret_cast<ChannelType*>(GroupChannelHandle.Get()))
316         Если (GroupChannel->GetNumKeys() != 0)
318           Записывает в bHasAnyKeys значение true
319           Выходит из ближайшего цикла или switch — break;
324     Объявляет — ValueType Ratio = NewValue;
325     Если (ChannelNameToInitialValue.Contains(ChannelMetaData->Name))
327       Объявляет — FMovieSceneChannelTraitsTransform<ValueType> Transform;
328       Записывает в Transform.Scale значение ChannelNameToInitialValue[ChannelMetaData->Name]
329       Вызывает ReciprocalValue(Transform.Scale)
330       Вызывает TransformValue(Ratio, Transform)
333     Перебор — for (FMovieSceneChannelHandle GroupChannelHandle : GroupedChannels)
335       Если (ChannelType* GroupChannel = reinterpret_cast<ChannelType*>(GroupChannelHandle.Get()))
337         Объявляет — const FMovieSceneChannelMetaData* GroupChannelMetaData = GroupChannelHandle.GetMetaData();
338         Если (!GroupChannelMetaData)
340           Переходит к следующей итерации — continue;
343         Объявляет — ValueType NewPreserveRatioValue = NewValue;
344         Если (ChannelNameToInitialValue.Contains(GroupChannelMetaData->Name))
346           Записывает в NewPreserveRatioValue значение ChannelNameToInitialValue[GroupChannelMetaData->Name]
347           Объявляет — FMovieSceneChannelTraitsTransform<ValueType> Transform;
348           Записывает в Transform.Scale значение Ratio
349           Вызывает TransformValue(NewPreserveRatioValue, Transform)
352         Если (bHasAnyKeys)
354           Объявляет — TArray<FKeyHandle> GroupKeysAtCurrentTime;
355           Вызывает GroupChannel->GetKeys(TRange<FFrameNumber>(CurrentTime), nullptr, &GroupKeysAtCurrentTime)
357           Если (GroupKeysAtCurrentTime.Num() > 0)
359             Вызывает AssignValue(GroupChannel, GroupKeysAtCurrentTime[0], NewPreserveRatioValue)
361           Иначе
363             Объявляет — EMovieSceneKeyInterpolation Interpolation = GetInterpolationMode(GroupChannel, CurrentTime, Sequencer->GetKeyInterpolation());
364             Если (!ValueExistsAtTime(GroupChannel, CurrentTime, NewPreserveRatioValue))
366               Вызывает AddKeyToChannel(GroupChannel, CurrentTime, NewPreserveRatioValue, Interpolation)
369             Вызывает OwningSection->ExpandToFrame(LocalTime.RoundToFrame())
375         Если (bAutoSetTrackDefaults)
377           Вызывает SetChannelDefault(GroupChannel, NewPreserveRatioValue)
381         Вызывает GroupChannel->PostEditChange()
382         Объявляет — TArray<FFrameNumber> Frames;
383         Вызывает Frames.Add(CurrentTime)
384         Вызывает Sequencer->OnChannelChangedWithTime().Broadcast(Frames, GroupChannelMetaData, OwningSection)
388   Иначе
390     Объявляет — EMovieSceneKeyInterpolation Interpolation = GetInterpolationMode(Channel, CurrentTime, Sequencer->GetKeyInterpolation());
392     Объявляет — TArray<FKeyHandle> KeysAtCurrentTime;
393     Вызывает Channel->GetKeys(TRange<FFrameNumber>(CurrentTime), nullptr, &KeysAtCurrentTime)
395     Если (KeysAtCurrentTime.Num() > 0)
397       Вызывает AssignValue(Channel, KeysAtCurrentTime[0], NewValue)
399     Иначе
401       Объявляет — bool bHasAnyKeys = Channel->GetNumKeys() != 0;
403       Если (bHasAnyKeys || bAutoSetTrackDefaults == false)
407         Если (!ValueExistsAtTime(Channel, CurrentTime, NewValue))
409           Вызывает AddKeyToChannel(Channel, CurrentTime, NewValue, Interpolation)
412         Записывает в bHasAnyKeys значение Channel->GetNumKeys() != 0
415       Если (bHasAnyKeys)
417         Вызывает OwningSection->ExpandToFrame(LocalTime.RoundToFrame())
423     Если (bAutoSetTrackDefaults)
425       Вызывает SetChannelDefault(Channel, NewValue)
429     Вызывает Channel->PostEditChange()
430     Объявляет — TArray<FFrameNumber> Frames;
431     Вызывает Frames.Add(CurrentTime)
432     Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData();
433     Вызывает Sequencer->OnChannelChangedWithTime().Broadcast(Frames, MetaData, OwningSection)
```

<a id="sym-1062168"></a>

## TSequencerKeyEditor::SetValueWithNotify

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 437 · function

```
void TSequencerKeyEditor::SetValueWithNotify(const ValueType & InValue,EMovieSceneDataChangeType NotifyType=EMovieSceneDataChangeType::TrackValueChanged)
```

AST · строки 437–444

```
439 Вызывает SetValue(InValue)
440 Если (ISequencer* Sequencer = WeakSequencer.Pin().Get())
442   Вызывает Sequencer->NotifyMovieSceneDataChanged(NotifyType)
```

<a id="sym-1062169"></a>

## TSequencerKeyEditor::SetApplyInUnwarpedLocalSpace

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 446 · function

```
void TSequencerKeyEditor::SetApplyInUnwarpedLocalSpace(bool bInApplyInUnwarpedLocalSpace)
```

Выполняет присваивание bApplyInUnwarpedLocalSpace из bInApplyInUnwarpedLocalSpace. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 446–449

```
448 Записывает в bApplyInUnwarpedLocalSpace значение bInApplyInUnwarpedLocalSpace
```

<a id="sym-1062170"></a>

## TSequencerKeyEditor::GetObjectBindingID

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 451 · function

```
const FGuid & TSequencerKeyEditor::GetObjectBindingID() const
```

Границы Ctags · строки 451–454

```
453 Возвращает ObjectBindingID
```

<a id="sym-1062171"></a>

## TSequencerKeyEditor::GetSequencer

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 456 · function

```
ISequencer * TSequencerKeyEditor::GetSequencer() const
```

AST · строки 456–459

```
458 Возвращает WeakSequencer.Pin().Get()
```

<a id="sym-1062172"></a>

## TSequencerKeyEditor::GetPropertyBindings

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 461 · function

```
FTrackInstancePropertyBindings * TSequencerKeyEditor::GetPropertyBindings() const
```

AST · строки 461–464

```
463 Возвращает WeakPropertyBindings.Pin().Get()
```

<a id="sym-1062173"></a>

## TSequencerKeyEditor::GetMetaData

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 466 · function

```
FString TSequencerKeyEditor::GetMetaData(const FName & Key) const
```

AST · строки 466–490

```
468 Объявляет — ISequencer* Sequencer = GetSequencer();
469 Объявляет — FTrackInstancePropertyBindings* PropertyBindings = GetPropertyBindings();
470 Если (Sequencer && PropertyBindings)
472   Перебор — for (TWeakObjectPtr<> WeakObject : Sequencer->FindBoundObjects(ObjectBindingID, Sequencer->GetFocusedTemplateID()))
474     Если (UObject* Object = WeakObject.Get())
476       Если (FProperty* Property = PropertyBindings->GetProperty(*Object))
478         Возвращает Property->GetMetaData(Key)
484 Если (const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData())
486   Возвращает MetaData->GetPropertyMetaData(Key)
489 Возвращает FString()
```

<a id="sym-1062174"></a>

## TSequencerKeyEditor::GetCurrentTime

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 492 · function

```
FFrameTime TSequencerKeyEditor::GetCurrentTime() const
```

AST · строки 492–507

```
494 Если (EditingTime.IsSet())
496   Возвращает EditingTime.GetValue()
499 Объявляет — ISequencer* Sequencer = GetSequencer();
500 Если (Sequencer)
504   Возвращает bApplyInUnwarpedLocalSpace ? Sequencer->GetUnwarpedLocalTime().Time : Sequencer->GetLocalTime().Time
506 Возвращает 0
```

<a id="sym-1062175"></a>

## TSequencerKeyEditor::BeginEditing

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 509 · function

```
void TSequencerKeyEditor::BeginEditing(FFrameTime InEditingTime)
```

AST · строки 509–514

```
511 Записывает в EditingTime значение InEditingTime
513 Вызывает InitializeChannelGroups()
```

<a id="sym-1062176"></a>

## TSequencerKeyEditor::EndEditing

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 516 · function

```
void TSequencerKeyEditor::EndEditing()
```

Передаёт управление EditingTime.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 516–519

```
518 Вызывает EditingTime.Reset()
```

<a id="sym-1062177"></a>

## TSequencerKeyEditorWrapper::TSequencerKeyEditorWrapper

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 546 · function

```
TSequencerKeyEditorWrapper::TSequencerKeyEditorWrapper(const TSequencerKeyEditor<ChannelType,ValueType> & InKeyEditor)
```

AST · строки 546–548

```
547 Инициализирует — : Impl(InKeyEditor)
548 Пустое тело функции.
```

<a id="sym-1062178"></a>

## TSequencerKeyEditorWrapper::GetNumericTypeInterface

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 550 · function

```
TSharedPtr<INumericTypeInterface<ValueType>> TSequencerKeyEditorWrapper::GetNumericTypeInterface() const
```

Возвращает результат Impl.GetNumericTypeInterface без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 550–553

```
552 Возвращает Impl.GetNumericTypeInterface()
```

<a id="sym-1062179"></a>

## TSequencerKeyEditorWrapper::GetExternalValue

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 554 · function

```
TOptional<ValueType> TSequencerKeyEditorWrapper::GetExternalValue() const
```

Возвращает результат Impl.GetExternalValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 554–557

```
556 Возвращает Impl.GetExternalValue()
```

<a id="sym-1062180"></a>

## TSequencerKeyEditorWrapper::GetCurrentValue

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 558 · function

```
ValueType TSequencerKeyEditorWrapper::GetCurrentValue() const
```

Возвращает результат Impl.GetCurrentValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 558–561

```
560 Возвращает Impl.GetCurrentValue()
```

<a id="sym-1062181"></a>

## TSequencerKeyEditorWrapper::SetValue

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 562 · function

```
void TSequencerKeyEditorWrapper::SetValue(const ValueType & InValue)
```

Возвращает результат Impl.SetValue с аргументами InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–565

```
564 Возвращает Impl.SetValue(InValue)
```

<a id="sym-1062182"></a>

## TSequencerKeyEditorWrapper::SetValueWithNotify

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 566 · function

```
void TSequencerKeyEditorWrapper::SetValueWithNotify(const ValueType & InValue,EMovieSceneDataChangeType NotifyType)
```

Возвращает результат Impl.SetValueWithNotify с аргументами InValue, NotifyType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 566–569

```
568 Возвращает Impl.SetValueWithNotify(InValue, NotifyType)
```

<a id="sym-1062183"></a>

## TSequencerKeyEditorWrapper::GetObjectBindingID

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 570 · function

```
const FGuid & TSequencerKeyEditorWrapper::GetObjectBindingID() const
```

Возвращает результат Impl.GetObjectBindingID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 570–573

```
572 Возвращает Impl.GetObjectBindingID()
```

<a id="sym-1062184"></a>

## TSequencerKeyEditorWrapper::GetSequencer

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 574 · function

```
ISequencer * TSequencerKeyEditorWrapper::GetSequencer() const
```

Возвращает результат Impl.GetSequencer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 574–577

```
576 Возвращает Impl.GetSequencer()
```

<a id="sym-1062185"></a>

## TSequencerKeyEditorWrapper::GetPropertyBindings

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 578 · function

```
FTrackInstancePropertyBindings * TSequencerKeyEditorWrapper::GetPropertyBindings() const
```

Возвращает результат Impl.GetPropertyBindings без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 578–581

```
580 Возвращает Impl.GetPropertyBindings()
```

<a id="sym-1062186"></a>

## TSequencerKeyEditorWrapper::GetMetaData

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 582 · function

```
FString TSequencerKeyEditorWrapper::GetMetaData(const FName & Key) const
```

Возвращает результат Impl.GetMetaData с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–585

```
584 Возвращает Impl.GetMetaData(Key)
```

<a id="sym-1062187"></a>

## TSequencerKeyEditorWrapper::GetEditingKeySelection

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 586 · function

```
bool TSequencerKeyEditorWrapper::GetEditingKeySelection() const
```

Возвращает результат Impl.GetEditingKeySelection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 586–589

```
588 Возвращает Impl.GetEditingKeySelection()
```

<a id="sym-1062188"></a>

## TSequencerKeyEditorWrapper::GetCurrentTime

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 590 · function

```
FFrameTime TSequencerKeyEditorWrapper::GetCurrentTime() const
```

Возвращает результат Impl.GetCurrentTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 590–593

```
592 Возвращает Impl.GetCurrentTime()
```

<a id="sym-1062189"></a>

## TSequencerKeyEditorWrapper::BeginEditing

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 594 · function

```
void TSequencerKeyEditorWrapper::BeginEditing(FFrameTime InFrameTime)
```

Передаёт управление Impl.BeginEditing с аргументами InFrameTime. Сам вызов записан как отдельная инструкция.

AST · строки 594–597

```
596 Вызывает Impl.BeginEditing(InFrameTime)
```

<a id="sym-1062190"></a>

## TSequencerKeyEditorWrapper::EndEditing

Source/Editor/MovieSceneTools/Private/CurveKeyEditors/SequencerKeyEditor.h, строка 598 · function

```
void TSequencerKeyEditorWrapper::EndEditing()
```

Передаёт управление Impl.EndEditing без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 598–601

```
600 Вызывает Impl.EndEditing()
```

<a id="sym-1062191"></a>

## IMovieSceneDecorationMenuProvider::GetModularFeatureName

Source/Editor/MovieSceneTools/Private/Decorations/IMovieSceneDecorationMenuProvider.cpp, строка 5 · function

```
FName IMovieSceneDecorationMenuProvider::GetModularFeatureName()
```

AST · строки 5–9

```
7 Объявляет — static FName FeatureName = FName(TEXT("MovieSceneDecorationProvider"));
8 Возвращает FeatureName
```

<a id="sym-1062192"></a>

## IMovieSceneDecorationMenuProvider::~IMovieSceneDecorationMenuProvider

Source/Editor/MovieSceneTools/Private/Decorations/IMovieSceneDecorationMenuProvider.cpp, строка 11 · function

```
IMovieSceneDecorationMenuProvider::~IMovieSceneDecorationMenuProvider()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1062193"></a>

## FMovieSceneDecorationContainerCustomization::MakeInstance

Source/Editor/MovieSceneTools/Private/Decorations/MovieSceneDecorationContainerCustomization.cpp, строка 21 · function

```
TSharedRef<IPropertyTypeCustomization> FMovieSceneDecorationContainerCustomization::MakeInstance()
```

AST · строки 21–24

```
23 Возвращает MakeShared<FMovieSceneDecorationContainerCustomization>()
```

<a id="sym-1062194"></a>

## FMovieSceneDecorationContainerCustomization::CustomizeHeader

Source/Editor/MovieSceneTools/Private/Decorations/MovieSceneDecorationContainerCustomization.cpp, строка 26 · function

```
void FMovieSceneDecorationContainerCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

Передаёт управление PropertyHandle->MarkHiddenByCustomization без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–30

```
29 Вызывает PropertyHandle->MarkHiddenByCustomization()
```

<a id="sym-1062195"></a>

## FMovieSceneDecorationContainerCustomization::CustomizeChildren

Source/Editor/MovieSceneTools/Private/Decorations/MovieSceneDecorationContainerCustomization.cpp, строка 32 · function

```
void FMovieSceneDecorationContainerCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 32–88

```
34 Записывает в PropertyUtils значение CustomizationUtils.GetPropertyUtilities()
37 Объявляет — IDetailLayoutBuilder& LayoutBuilder = ChildBuilder.GetParentCategory().GetParentLayout();
39 Объявляет — TArray<UObject*> OuterObjects;
40 Вызывает PropertyHandle->GetOuterObjects(OuterObjects)
42 Если (OuterObjects.Num() > 0)
44   Если (UMovieSceneDecorationContainerObject* Container = Cast<UMovieSceneDecorationContainerObject>(OuterObjects[0]))
47     Объявляет — TSet<UClass*> CompatibleClasses;
48     Вызывает IMovieSceneModule::Get().GetCompatibleDecorationsForContainer(Container, CompatibleClasses)
50     Перебор — for (UObject* DecorationObject : Container->GetDecorations())
52       Если (DecorationObject)
54         Объявляет — UClass* DecorationClass = DecorationObject->GetClass();
57         Объявляет — IDetailCategoryBuilder& DecorationCategory = LayoutBuilder.EditCategory(*DecorationClass->GetName(), DecorationClass->GetDisplayNameText(), ECategoryPriority::Uncommon);
61         Если (CompatibleClasses.Contains(DecorationClass))
63           Вызывает DecorationCategory.HeaderContent( SNew(SButton) .OnClicked_Lambda([this, Container, DecorationClass]() { OnRemoveDecoration(Container, DecorationClass); return FReply::Handled(); }) .ToolTipText(FText::Format(LOCTEXT("RemoveModifiersTooltip", "Remove {0} modifier from this container"), DecorationClass->GetDisplayNameText())) [ SNew(STextBlock) .Text(LOCTEXT("RemoveModifier", "Remove Modifier")) ] )
79         Вызывает DecorationCategory.AddExternalObjects(TArray<UObject*>({DecorationObject}), EPropertyLocation::Default, FAddPropertyParams().HideRootObjectNode(true).AllowChildren(true))
85     Вызывает AddCompatibleDecorationsUI(Container, LayoutBuilder)
```

<a id="sym-1062196"></a>

## FMovieSceneDecorationContainerCustomization::CustomizeChildren::__anonf9a8fa800102

Source/Editor/MovieSceneTools/Private/Decorations/MovieSceneDecorationContainerCustomization.cpp, строка 66 · function

```
FMovieSceneDecorationContainerCustomization::CustomizeChildren::__anonf9a8fa800102()
```

Лямбда AST · строки 66–69

```
65 Захват лямбды — [this, Container, DecorationClass]
67 Вызывает OnRemoveDecoration(Container, DecorationClass)
68 Возвращает FReply::Handled()
```

<a id="sym-1062197"></a>

## FMovieSceneDecorationContainerCustomization::AddCompatibleDecorationsUI

Source/Editor/MovieSceneTools/Private/Decorations/MovieSceneDecorationContainerCustomization.cpp, строка 90 · function

```
void FMovieSceneDecorationContainerCustomization::AddCompatibleDecorationsUI(UMovieSceneDecorationContainerObject * Container,IDetailLayoutBuilder & LayoutBuilder)
```

AST · строки 90–133

```
93 Объявляет — TSet<UClass*> CompatibleClasses;
94 Вызывает IMovieSceneModule::Get().GetCompatibleDecorationsForContainer(Container, CompatibleClasses)
97 Объявляет — TArrayView<const TObjectPtr<UObject>> ExistingDecorations = Container->GetDecorations();
98 Перебор — for (const TObjectPtr<UObject>& Decoration : ExistingDecorations)
100   Если (Decoration)
102     Вызывает CompatibleClasses.Remove(Decoration->GetClass())
107 Если (CompatibleClasses.Num() == 0)
109   Завершает вызов без значения
113 Объявляет — IDetailCategoryBuilder& AddDecorationsCategory = LayoutBuilder.EditCategory("Modifiers", LOCTEXT("AddModifiersCategory", "Modifiers"), ECategoryPriority::Uncommon);
116 Операция — AddDecorationsCategory.AddCustomRow(LOCTEXT("AddModifierRow", "Add Modifier")) .WholeRowContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(2.0f) [ SNew(SComboButton) .OnGetMenuContent(this, &FMovieSceneDecorationContainerCustomization::OnGetAddDecorationMenuContent, Container, CompatibleClasses) .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("AddModifier", "Add Modifier")) ] ] ]
```

<a id="sym-1062198"></a>

## FMovieSceneDecorationContainerCustomization::OnGetAddDecorationMenuContent

Source/Editor/MovieSceneTools/Private/Decorations/MovieSceneDecorationContainerCustomization.cpp, строка 135 · function

```
TSharedRef<SWidget> FMovieSceneDecorationContainerCustomization::OnGetAddDecorationMenuContent(UMovieSceneDecorationContainerObject * Container,TSet<UClass * > CompatibleClasses)
```

AST · строки 135–160

```
137 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
139 Перебор — for (UClass* DecorationClass : CompatibleClasses)
141   Если (!DecorationClass)
143     Переходит к следующей итерации — continue;
146   Объявляет — FText DisplayName = DecorationClass->GetDisplayNameText();
147   Объявляет — FText ToolTip = FText::Format(LOCTEXT("AddModifierTooltip", "Add {0} modifier to this container"), DisplayName);
149   Вызывает MenuBuilder.AddMenuEntry( DisplayName, ToolTip, FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FMovieSceneDecorationContainerCustomization::OnAddDecoration, Container, DecorationClass) ) )
159 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1062199"></a>

## FMovieSceneDecorationContainerCustomization::OnAddDecoration

Source/Editor/MovieSceneTools/Private/Decorations/MovieSceneDecorationContainerCustomization.cpp, строка 162 · function

```
void FMovieSceneDecorationContainerCustomization::OnAddDecoration(UMovieSceneDecorationContainerObject * Container,UClass * DecorationClass)
```

AST · строки 162–179

```
164 Если (!Container || !DecorationClass)
166   Завершает вызов без значения
169 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddModifier", "Add Modifier"));
170 Вызывает Container->Modify()
172 Объявляет — UObject* NewDecoration = NewObject<UObject>(Container, DecorationClass, NAME_None, RF_Transactional);
173 Вызывает Container->AddDecoration(NewDecoration)
175 Если (PropertyUtils.IsValid())
177   Вызывает PropertyUtils.Pin()->RequestForceRefresh()
```

<a id="sym-1062200"></a>

## FMovieSceneDecorationContainerCustomization::OnRemoveDecoration

Source/Editor/MovieSceneTools/Private/Decorations/MovieSceneDecorationContainerCustomization.cpp, строка 181 · function

```
void FMovieSceneDecorationContainerCustomization::OnRemoveDecoration(UMovieSceneDecorationContainerObject * Container,UClass * DecorationClass)
```

AST · строки 181–197

```
183 Если (!Container || !DecorationClass)
185   Завершает вызов без значения
188 Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveModifierTransaction", "Remove Modifier"));
189 Вызывает Container->Modify()
191 Вызывает Container->RemoveDecoration(DecorationClass)
193 Если (PropertyUtils.IsValid())
195   Вызывает PropertyUtils.Pin()->RequestForceRefresh()
```

<a id="sym-1062201"></a>

## FSkeletalAnimationTrackEditModeTool::FSkeletalAnimationTrackEditModeTool

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 45 · function

```
FSkeletalAnimationTrackEditModeTool::FSkeletalAnimationTrackEditModeTool(FSkeletalAnimationTrackEditMode * InMode)
```

AST · строки 45–45

```
45 Инициализирует — : EdMode(InMode)
45 Пустое тело функции.
```

<a id="sym-1062202"></a>

## FSkeletalAnimationTrackEditModeTool::~FSkeletalAnimationTrackEditModeTool

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 46 · function

```
FSkeletalAnimationTrackEditModeTool::~FSkeletalAnimationTrackEditModeTool()
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-1062203"></a>

## FSkeletalAnimationTrackEditModeTool::GetName

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 48 · function

```
FString FSkeletalAnimationTrackEditModeTool::GetName() const
```

Возвращает результат TEXT с аргументами "Sequencer Edit". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает TEXT("Sequencer Edit")
```

<a id="sym-1062204"></a>

## FSkeletalAnimationTrackEditModeTool::InputKey

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 53 · prototype

```
bool FSkeletalAnimationTrackEditModeTool::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062205)

Комментарий исходника

```
@return		true if the key was handled by this editor mode tool.
```

<a id="sym-1062205"></a>

## FSkeletalAnimationTrackEditModeTool::InputKey

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 59 · function

```
bool FSkeletalAnimationTrackEditModeTool::InputKey(FEditorViewportClient * ViewportClient,FViewport * Viewport,FKey Key,EInputEvent Event)
```

AST · строки 59–81

```
61 Если (Key == EKeys::LeftMouseButton)
63   Если (Event == IE_Pressed)
65     Объявляет — int32 HitX = ViewportClient->Viewport->GetMouseX();
66     Объявляет — int32 HitY = ViewportClient->Viewport->GetMouseY();
67     Объявляет — HHitProxy* HitResult = ViewportClient->Viewport->GetHitProxy(HitX, HitY);
69     Если (HitResult)
71       Если (HitResult->IsA(HMovieSceneSkeletalAnimationRootHitProxy::StaticGetType()))
73         Объявляет — HMovieSceneSkeletalAnimationRootHitProxy* Proxy = (HMovieSceneSkeletalAnimationRootHitProxy*)HitResult;
74         Вызывает EdMode->OnKeySelected(ViewportClient->Viewport, Proxy)
80 Возвращает FModeTool::InputKey(ViewportClient, Viewport, Key, Event)
```

<a id="sym-1062206"></a>

## FSkeletalAnimationTrackEditMode::FSkeletalAnimationTrackEditMode

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 85 · function

```
FSkeletalAnimationTrackEditMode::FSkeletalAnimationTrackEditMode()
```

AST · строки 85–94

```
86 Инициализирует — : bIsTransacting(false) , bManipulatorMadeChange(false) , RootTransform(FTransform::Identity)
90 Объявляет — FSkeletalAnimationTrackEditModeTool* EdModeTool = new FSkeletalAnimationTrackEditModeTool(this);
92 Вызывает Tools.Add(EdModeTool)
93 Вызывает SetCurrentTool(EdModeTool)
```

<a id="sym-1062207"></a>

## FSkeletalAnimationTrackEditMode::~FSkeletalAnimationTrackEditMode

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 96 · function

```
FSkeletalAnimationTrackEditMode::~FSkeletalAnimationTrackEditMode()
```

AST · строки 96–98

```
97 Пустое тело функции.
```

<a id="sym-1062208"></a>

## FSkeletalAnimationTrackEditMode::UsesToolkits

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 100 · function

```
bool FSkeletalAnimationTrackEditMode::UsesToolkits() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–103

```
102 Возвращает false
```

<a id="sym-1062209"></a>

## FSkeletalAnimationTrackEditMode::Enter

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 105 · function

```
void FSkeletalAnimationTrackEditMode::Enter()
```

Передаёт управление FEdMode::Enter без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 105–111

```
108 Вызывает FEdMode::Enter()
```

<a id="sym-1062210"></a>

## FSkeletalAnimationTrackEditMode::Exit

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 113 · function

```
void FSkeletalAnimationTrackEditMode::Exit()
```

AST · строки 113–124

```
115 Если (bIsTransacting)
117   Если (GEditor)
119     Вызывает GEditor->EndTransaction()
121   Записывает в bIsTransacting значение false
123 Вызывает FEdMode::Exit()
```

<a id="sym-1062211"></a>

## FSkeletalAnimationTrackEditMode::Tick

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 127 · function

```
void FSkeletalAnimationTrackEditMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

Передаёт управление FEdMode::Tick с аргументами ViewportClient, DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает FEdMode::Tick(ViewportClient, DeltaTime)
```

<a id="sym-1062212"></a>

## IsVirtualBone

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 133 · function

```
bool IsVirtualBone(USkeleton * Skeleton,FName BoneName)
```

AST · строки 133–137

```
135 Вызывает checkf(Skeleton != nullptr, TEXT("Invalid Skeleton ptr"))
136 Возвращает Skeleton->GetVirtualBones().IndexOfByPredicate([&](const FVirtualBone& VirtualBone) { return VirtualBone.VirtualBoneName == BoneName; }) != INDEX_NONE
```

<a id="sym-1062213"></a>

## IsVirtualBone::__anon1d182fa60102

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 136 · function

```
IsVirtualBone::__anon1d182fa60102(const FVirtualBone& VirtualBone)
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [&]
136 Возвращает VirtualBone.VirtualBoneName == BoneName
```

<a id="sym-1062214"></a>

## DrawBonesFromCompactPose

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 139 · function

```
void DrawBonesFromCompactPose(const FCompactPose & Pose,USkeletalMeshComponent * MeshComponent,bool bIncludeRootBone,FPrimitiveDrawInterface * PDI,const FLinearColor & DrawColour,FCompactPoseBoneIndex RootBoneIndex,FVector & LocationOfRootBone)
```

AST · строки 139–212

```
142 Записывает в LocationOfRootBone значение FVector(TNumericLimits<float>::Max(), TNumericLimits<float>::Max(), TNumericLimits<float>::Max())
143 Если (Pose.GetNumBones() > 0 && MeshComponent != nullptr)
145   Объявляет — FSkelDebugDrawConfig DrawConfig;
146   Записывает в DrawConfig.BoneDrawMode значение EBoneDrawMode::All
147   Записывает в DrawConfig.BoneDrawSize значение 1.f
148   Записывает в DrawConfig.bAddHitProxy значение false
149   Записывает в DrawConfig.bForceDraw значение true
150   Записывает в DrawConfig.DefaultBoneColor значение DrawColour
151   Записывает в DrawConfig.AffectedBoneColor значение DrawColour
152   Записывает в DrawConfig.SelectedBoneColor значение DrawColour
153   Записывает в DrawConfig.ParentOfSelectedBoneColor значение DrawColour
155   Объявляет — TArray<uint16> RequiredBones;
156   Объявляет — TArray<FTransform> WorldTransforms;
157   Вызывает WorldTransforms.AddUninitialized(Pose.GetBoneContainer().GetNumBones())
159   Объявляет — TArray<FLinearColor> BoneColours;
160   Вызывает BoneColours.AddUninitialized(Pose.GetBoneContainer().GetNumBones())
162   Объявляет — const FReferenceSkeleton& RefSkeleton = Pose.GetBoneContainer().GetReferenceSkeleton();
165   Перебор — for (FCompactPoseBoneIndex BoneIndex : Pose.ForEachBoneIndex())
167     Если (IsVirtualBone(MeshComponent->GetSkeletalMeshAsset()->GetSkeleton(), RefSkeleton.GetBoneName(BoneIndex.GetInt())))
169       Переходит к следующей итерации — continue;
171     Объявляет — FMeshPoseBoneIndex MeshBoneIndex = Pose.GetBoneContainer().MakeMeshPoseIndex(BoneIndex);
172     Вызывает RequiredBones.Add(MeshBoneIndex.GetInt())
174     Объявляет — int32 ParentIndex = Pose.GetBoneContainer().GetParentBoneIndex(MeshBoneIndex.GetInt());
177     Если (ParentIndex == INDEX_NONE)
179       Объявляет — FTransform RootBone = (bIncludeRootBone == true) ? Pose[BoneIndex] : FTransform::Identity;
180       Записывает в WorldTransforms[MeshBoneIndex.GetInt()] значение RootBone * MeshComponent->GetComponentTransform()
182     Иначе
184       Записывает в WorldTransforms[MeshBoneIndex.GetInt()] значение Pose[BoneIndex] * WorldTransforms[ParentIndex]
186     Если (RootBoneIndex == BoneIndex)
188       Записывает в LocationOfRootBone.X значение WorldTransforms[MeshBoneIndex.GetInt()].GetLocation().X
189       Записывает в LocationOfRootBone.Y значение WorldTransforms[MeshBoneIndex.GetInt()].GetLocation().Y
191     Если (LocationOfRootBone.Z > WorldTransforms[MeshBoneIndex.GetInt()].GetLocation().Z)
193       Записывает в LocationOfRootBone.Z значение WorldTransforms[MeshBoneIndex.GetInt()].GetLocation().Z
195     Записывает в BoneColours[MeshBoneIndex.GetInt()] значение DrawColour
197   Если (MeshComponent && MeshComponent->GetSkeletalMeshAsset())
199     Вызывает SkeletalDebugRendering::DrawBones( PDI, MeshComponent->GetComponentLocation(), RequiredBones, MeshComponent->GetSkeletalMeshAsset()->GetRefSkeleton(), WorldTransforms, /*SelectedBones*/TArray<int32>(), BoneColours, /*HitProxies*/TArray<TRefCountPtr<HHitProxy>>(), DrawConfig )
```

<a id="sym-1062215"></a>

## FSkeletalAnimationTrackEditMode::AddReferencedObjects

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 213 · function

```
void FSkeletalAnimationTrackEditMode::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление FEdMode::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает FEdMode::AddReferencedObjects(Collector)
```

<a id="sym-1062216"></a>

## RenderTrail

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 219 · function

```
void RenderTrail(UObject * BoundObject,UMovieSceneSkeletalAnimationTrack * SkelAnimTrack,UE::MovieScene::FSystemInterrogator & Interrogator,USkeletalMeshComponent * SkelMeshComp,const TSharedPtr<ISequencer> & Sequencer,FPrimitiveDrawInterface * PDI)
```

AST · строки 219–264

```
222 Если (!Sequencer.IsValid())
224   Завершает вызов без значения
227 Объявляет — const FLinearColor RootMotionColor(0.75, 0.75, 0.75, 1.0f);
228 Объявляет — TOptional<FVector> OldKeyPos_G;
230 Объявляет — int32 Index = 0;
231 Если (SkelAnimTrack->GetAllSections().Num() > 0)
233   Объявляет — TOptional<FTransform> InitialActorTransform;
235   Объявляет — const FMovieSceneRootEvaluationTemplateInstance& EvaluationTemplate = Sequencer->GetEvaluationTemplate();
236   Объявляет — const UMovieSceneEntitySystemLinker* EntityLinker = EvaluationTemplate.GetEntitySystemLinker();
237   Если (EntityLinker)
239     Объявляет — const UMovieSceneSkeletalAnimationSystem* SkeletalAnimationSystem = EntityLinker->FindSystem<UMovieSceneSkeletalAnimationSystem>();
240     Если (SkeletalAnimationSystem)
243       Записывает в InitialActorTransform значение SkeletalAnimationSystem->GetInitialActorTransform(SkelMeshComp)
244       Объявляет — TOptional<FQuat> InverseMeshToActorRotation = SkeletalAnimationSystem->GetInverseMeshToActorRotation(SkelMeshComp);
245       Если (InitialActorTransform.IsSet() && InverseMeshToActorRotation.IsSet())
247         Вызывает InitialActorTransform->SetRotation(InitialActorTransform->GetRotation() * InverseMeshToActorRotation.GetValue())
252   Объявляет — const FTransform SkelMeshTransform = SkelAnimTrack->RootMotionParams.RootMotionStartOffset * ((InitialActorTransform.IsSet()) ? InitialActorTransform.GetValue() : SkelMeshComp->GetSocketTransform(NAME_None));
253   Перебор — for (const FTransform& Transform : SkelAnimTrack->RootMotionParams.RootTransforms)
255     Объявляет — FVector NewKeyPos = Transform.GetLocation();
256     Объявляет — FVector NewKeyPos_G = SkelMeshTransform.TransformPosition(NewKeyPos);
257     Если (OldKeyPos_G.IsSet())
259       Вызывает PDI->DrawLine(OldKeyPos_G.GetValue(), NewKeyPos_G, RootMotionColor, SDPG_Foreground)
261     Записывает в OldKeyPos_G значение NewKeyPos_G
```

<a id="sym-1062217"></a>

## FSkeletalAnimationTrackEditMode::Render

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 266 · function

```
void FSkeletalAnimationTrackEditMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

AST · строки 266–414

```
268 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
269 Если (!Sequencer.IsValid())
271   Завершает вызов без значения
274 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
275 Если (!Sequence)
277   Завершает вызов без значения
280 Объявляет — const UMovieScene* MovieScene = Sequence->GetMovieScene();
281 Если (!MovieScene)
283   Завершает вызов без значения
286 Объявляет — TMap<const FMovieSceneBinding*, bool> ObjectBindingNodesSelectionMap;
288 Перебор — for (const FMovieSceneBinding& Binding : MovieScene->GetBindings())
290   Объявляет — TArrayView<TWeakObjectPtr<UObject>> BoundObjects = Sequencer->FindObjectsInCurrentSequence(Binding.GetObjectGuid());
291   Перебор — for (UMovieSceneTrack* Track : Binding.GetTracks())
293     Если (!Track->IsEvalDisabled())
295       Если (UMovieSceneSkeletalAnimationTrack* SkelAnimTrack = Cast<UMovieSceneSkeletalAnimationTrack>(Track))
297         Перебор — for (TWeakObjectPtr<> WeakBinding : BoundObjects)
299           Объявляет — UObject* BoundObject = WeakBinding.Get();
300           Если (BoundObject)
303             Объявляет — USkeletalMeshComponent* SkelMeshComp = MovieSceneToolHelpers::AcquireSkeletalMeshFromObject(BoundObject);
304             Если (SkelMeshComp && SkelMeshComp->GetAnimInstance())
308               Если (SkelAnimTrack->bShowRootMotionTrail)
310                 Если (SkelAnimTrack->RootMotionParams.bCacheRootTransforms == false)
312                   Записывает в SkelAnimTrack->RootMotionParams.bCacheRootTransforms значение true
313                   Вызывает SkelAnimTrack->SetUpRootMotions(true)
316                 Вызывает RenderTrail(BoundObject, SkelAnimTrack, InterrogationLinker, SkelMeshComp, Sequencer, PDI)
318               Иначе
320                 Записывает в SkelAnimTrack->RootMotionParams.bCacheRootTransforms значение false
321                 Вызывает SkelAnimTrack->RootMotionParams.RootTransforms.SetNum(0)
325               Объявляет — const FLinearColor Colors[5] = { FLinearColor(1.0f,0.0f,1.0f,1.0f), FLinearColor(0.0f,1.0f,0.0f,1.0f), FLinearColor(0.0f, 0.0f, 1.0f, 1.0f), FLinearColor(0.5f, 0.5f, 0.0f, 1.0f), FLinearColor(0.0f, 0.5f, 0.5f, 1.0f) };
328               Объявляет — int32 SectionIndex = 0;
329               Объявляет — FQualifiedFrameTime CurrentTime = Sequencer->GetLocalTime();
331               Перебор — for (UMovieSceneSection* Section : Track->GetAllSections())
333                 Объявляет — UMovieSceneSkeletalAnimationSection* AnimSection = Cast<UMovieSceneSkeletalAnimationSection>(Section);
334                 Если (AnimSection && AnimSection->bShowSkeleton && AnimSection->IsActive())
336                   Объявляет — UAnimSequence* AnimSequence = Cast<UAnimSequence>(AnimSection->Params.Animation);
337                   Если (AnimSequence)
339                     Объявляет — int32 Index = AnimSection->SetBoneIndexForRootMotionCalculations(SkelAnimTrack->bBlendFirstChildOfRoot);
340                     Объявляет — FMemMark Mark(FMemStack::Get());
341                     Объявляет — FCompactPose OutPose;
342                     Вызывает OutPose.ResetToRefPose(SkelMeshComp->GetAnimInstance()->GetRequiredBones())
344                     Объявляет — FBlendedCurve OutCurve;
345                     Вызывает OutCurve.InitFrom(SkelMeshComp->GetAnimInstance()->GetRequiredBones())
346                     Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
347                     Объявляет — FAnimationPoseData AnimationPoseData(OutPose, OutCurve, TempAttributes);
349                     Объявляет — const double Seconds = AnimSection->MapTimeToAnimation(CurrentTime.Time, CurrentTime.Rate);
350                     Объявляет — FAnimExtractContext ExtractionContext(Seconds, false);
352                     Вызывает AnimSequence->GetAnimationPose(AnimationPoseData, ExtractionContext)
354                     Объявляет — FFrameTime TimeToSample = CurrentTime.Time;
355                     Если (TimeToSample < AnimSection->GetRange().GetLowerBoundValue())
357                       Записывает в TimeToSample значение AnimSection->GetRange().GetLowerBoundValue()
359                     Иначе
359                       Если (TimeToSample > AnimSection->GetRange().GetUpperBoundValue())
361                         Записывает в TimeToSample значение AnimSection->GetRange().GetUpperBoundValue()
363                     Объявляет — FTransform RootMotionAtStart, ParentTransform;
364                     Объявляет — UMovieSceneSkeletalAnimationSection::FRootMotionTransformParam Param;
365                     Записывает в Param.FrameRate значение MovieScene->GetTickResolution()
366                     Записывает в Param.CurrentTime значение TimeToSample
367                     Вызывает AnimSection->GetRootMotionTransform(AnimationPoseData, Param)
368                     Записывает в RootMotionAtStart значение Param.OutTransform
369                     Записывает в RootMotionAtStart значение RootMotionAtStart * AnimSection->PreviousTransform
370                     Объявляет — FCompactPoseBoneIndex PoseIndex = AnimationPoseData.GetPose().GetBoneContainer().GetCompactPoseIndexFromSkeletonIndex(Index);
371                     Записывает в OutPose[PoseIndex] значение RootMotionAtStart
373                     Объявляет — FLinearColor SectionColor = FLinearColor(AnimSection->GetColorTint());
375                     Объявляет — const float Alpha = SectionColor.A;
376                     Записывает в SectionColor.A значение 1.f
378                     Объявляет — FLinearColor BoneColor = Colors[SectionIndex % 5] * (1.f - Alpha) + SectionColor * Alpha;
380                     Объявляет — FVector RootLocation;
381                     Вызывает DrawBonesFromCompactPose(OutPose, SkelMeshComp, (AnimSection->Params.SwapRootBone == ESwapRootBone::SwapRootBone_None), PDI, BoneColor, PoseIndex, RootLocation)
384                     Если (IsRootSelected(AnimSection))
386                       Записывает в RootTransform значение RootMotionAtStart
387                       Вызывает RootTransform.SetLocation(RootLocation)
390                     Если (PDI != nullptr)
392                       Если (PDI->IsHitTesting())
394                         Вызывает PDI->SetHitProxy(new HMovieSceneSkeletalAnimationRootHitProxy(AnimSection, SkelMeshComp))
396                       Вызывает PDI->DrawPoint(RootLocation, Colors[SectionIndex % 5], 10.f, SDPG_Foreground)
397                       Если (PDI->IsHitTesting())
399                         Вызывает PDI->SetHitProxy(nullptr)
403                     Операция — ++SectionIndex
```

<a id="sym-1062218"></a>

## FSkeletalAnimationTrackEditMode::IsRootSelected

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 416 · function

```
bool FSkeletalAnimationTrackEditMode::IsRootSelected(UMovieSceneSkeletalAnimationSection * AnimSection) const
```

AST · строки 416–426

```
418 Перебор — for (const FSelectedRootData& RootData : SelectedRootData)
420   Если (RootData.SelectedSection.Get() == AnimSection)
422     Возвращает true
425 Возвращает false
```

<a id="sym-1062219"></a>

## FSkeletalAnimationTrackEditMode::InputKey

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 428 · function

```
bool FSkeletalAnimationTrackEditMode::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

Возвращает результат FEdMode::InputKey с аргументами InViewportClient, InViewport, InKey, InEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–431

```
430 Возвращает FEdMode::InputKey(InViewportClient, InViewport, InKey, InEvent)
```

<a id="sym-1062220"></a>

## FSkeletalAnimationTrackEditMode::EndTracking

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 433 · function

```
bool FSkeletalAnimationTrackEditMode::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 433–450

```
435 Если (bIsTransacting)
437   Если (bManipulatorMadeChange)
439     Записывает в bManipulatorMadeChange значение false
440     Вызывает GEditor->EndTransaction()
443   Записывает в bIsTransacting значение false
444   Возвращает true
447 Записывает в bManipulatorMadeChange значение false
449 Возвращает false
```

<a id="sym-1062221"></a>

## FSkeletalAnimationTrackEditMode::StartTracking

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 452 · function

```
bool FSkeletalAnimationTrackEditMode::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 452–463

```
454 Если (!bIsTransacting)
456   Записывает в bIsTransacting значение (IsSomethingSelected())
458   Записывает в bManipulatorMadeChange значение false
460   Возвращает bIsTransacting
462 Возвращает false
```

<a id="sym-1062222"></a>

## FSkeletalAnimationTrackEditMode::BeginTransform

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 465 · function

```
bool FSkeletalAnimationTrackEditMode::BeginTransform(const FGizmoState & InState)
```

AST · строки 465–476

```
467 Если (!bIsTransacting)
469   Записывает в bIsTransacting значение (IsSomethingSelected())
471   Записывает в bManipulatorMadeChange значение false
473   Возвращает bIsTransacting
475 Возвращает false
```

<a id="sym-1062223"></a>

## FSkeletalAnimationTrackEditMode::EndTransform

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 478 · function

```
bool FSkeletalAnimationTrackEditMode::EndTransform(const FGizmoState & InState)
```

AST · строки 478–495

```
480 Если (bIsTransacting)
482   Если (bManipulatorMadeChange)
484     Записывает в bManipulatorMadeChange значение false
485     Вызывает GEditor->EndTransaction()
488   Записывает в bIsTransacting значение false
489   Возвращает true
492 Записывает в bManipulatorMadeChange значение false
494 Возвращает false
```

<a id="sym-1062224"></a>

## FSkeletalAnimationTrackEditMode::UsesTransformWidget

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 497 · function

```
bool FSkeletalAnimationTrackEditMode::UsesTransformWidget() const
```

Возвращает результат IsSomethingSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 497–500

```
499 Возвращает IsSomethingSelected()
```

<a id="sym-1062225"></a>

## FSkeletalAnimationTrackEditMode::UsesTransformWidget

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 502 · function

```
bool FSkeletalAnimationTrackEditMode::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

Возвращает результат IsSomethingSelected без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–505

```
504 Возвращает IsSomethingSelected()
```

<a id="sym-1062226"></a>

## FSkeletalAnimationTrackEditMode::GetWidgetLocation

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 507 · function

```
FVector FSkeletalAnimationTrackEditMode::GetWidgetLocation() const
```

AST · строки 507–528

```
509 Объявляет — FVector PivotLocation(0.0, 0.0, 0.0);
510 Если (IsSomethingSelected() && WeakSequencer.IsValid())
512   Объявляет — FQualifiedFrameTime CurrentTime = WeakSequencer.Pin()->GetLocalTime();
513   Объявляет — bool bSelectionValid = false;
514   Перебор — for (FSelectedRootData Data : SelectedRootData)
516     Если (Data.SelectedMeshComp.IsValid() && Data.SelectedSection.IsValid() && Data.SelectedSection->GetRange().Contains(CurrentTime.Time.GetFrame()))
518       Записывает в bSelectionValid значение true
521   Если (bSelectionValid)
523     Записывает в PivotLocation значение RootTransform.GetLocation()
524     Возвращает PivotLocation
527 Возвращает FEdMode::GetWidgetLocation()
```

<a id="sym-1062227"></a>

## FSkeletalAnimationTrackEditMode::GetPivotForOrbit

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 530 · function

```
bool FSkeletalAnimationTrackEditMode::GetPivotForOrbit(FVector & OutPivot) const
```

AST · строки 530–538

```
532 Если (IsSomethingSelected())
534   Записывает в OutPivot значение GetWidgetLocation()
535   Возвращает true
537 Возвращает FEdMode::GetPivotForOrbit(OutPivot)
```

<a id="sym-1062228"></a>

## FSkeletalAnimationTrackEditMode::GetTransformAtFirstSectionStart

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 540 · function

```
bool FSkeletalAnimationTrackEditMode::GetTransformAtFirstSectionStart(FTransform & OutTransform,FTransform & OutParentTransform) const
```

AST · строки 540–561

```
542 Если (IsSomethingSelected() && WeakSequencer.IsValid())
544   Объявляет — FQualifiedFrameTime CurrentTime = WeakSequencer.Pin()->GetLocalTime();
545   Объявляет — int32 NumSelected = 0;
546   Перебор — for (FSelectedRootData Data : SelectedRootData)
548     Если (Data.SelectedMeshComp.IsValid() && Data.SelectedMeshComp->GetAnimInstance() && Data.SelectedSection.IsValid() && Data.SelectedSection->GetRange().Contains(CurrentTime.Time.GetFrame()))
550       Объявляет — FTransform ComponentTransform = Data.SelectedMeshComp->GetComponentTransform();
551       Объявляет — FTransform PivotTransform, PivotParentTransform;
553       Вызывает Data.CalcTransform(Data.SelectedSection->GetRange().GetLowerBoundValue(), PivotTransform, PivotParentTransform)
554       Записывает в OutTransform значение PivotTransform * ComponentTransform
555       Записывает в OutParentTransform значение PivotParentTransform * ComponentTransform
556       Возвращает true
560 Возвращает false
```

<a id="sym-1062229"></a>

## FSkeletalAnimationTrackEditMode::GetCustomDrawingCoordinateSystem

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 563 · function

```
bool FSkeletalAnimationTrackEditMode::GetCustomDrawingCoordinateSystem(FMatrix & OutMatrix,void * InData)
```

AST · строки 563–573

```
566 Объявляет — FTransform Transform, ParentTransform;
567 Если (GetTransformAtFirstSectionStart(Transform, ParentTransform))
569   Записывает в OutMatrix значение Transform.ToMatrixNoScale().RemoveTranslation()
570   Возвращает true
572 Возвращает false
```

<a id="sym-1062230"></a>

## FSkeletalAnimationTrackEditMode::GetCustomInputCoordinateSystem

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 575 · function

```
bool FSkeletalAnimationTrackEditMode::GetCustomInputCoordinateSystem(FMatrix & OutMatrix,void * InData)
```

Возвращает результат GetCustomDrawingCoordinateSystem с аргументами OutMatrix, InData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 575–578

```
577 Возвращает GetCustomDrawingCoordinateSystem(OutMatrix, InData)
```

<a id="sym-1062231"></a>

## FSkeletalAnimationTrackEditMode::HandleClick

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 581 · function

```
bool FSkeletalAnimationTrackEditMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

AST · строки 581–632

```
583 Вызывает SelectedRootData.Empty()
584 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
585 Если (Sequencer.IsValid())
587   Если (HitProxy && HitProxy->IsA(HMovieSceneSkeletalAnimationRootHitProxy::StaticGetType()))
589     Объявляет — HMovieSceneSkeletalAnimationRootHitProxy* Proxy = (HMovieSceneSkeletalAnimationRootHitProxy*)HitProxy;
591     Если (Sequencer.IsValid())
593       Если (FSlateApplication::Get().GetModifierKeys().IsShiftDown() == false && FSlateApplication::Get().GetModifierKeys().IsControlDown() == false)
596         Вызывает SelectedRootData.Empty()
597         Если (GEditor)
599           Вызывает GEditor->Exec(GetWorld(), TEXT("SELECT NONE"))
602       Объявляет — UMovieSceneSkeletalAnimationSection* Section = Proxy->AnimSection.Get();
603       Объявляет — USkeletalMeshComponent* Comp = Proxy->SkelMeshComp.Get();
605       Если (Section && Comp)
607         Объявляет — FSelectedRootData RootData(Section, Comp);
609         Если (FSlateApplication::Get().GetModifierKeys().IsControlDown() == true)
611           Если (SelectedRootData.Contains(RootData))
613             Вызывает SelectedRootData.Remove(RootData)
615           Иначе
617             Вызывает SelectedRootData.Add(RootData)
620         Иначе
622           Если (SelectedRootData.Contains(RootData) == false)
624             Вызывает SelectedRootData.Add(RootData)
631 Возвращает false
```

<a id="sym-1062232"></a>

## FSelectedRootData::FSelectedRootData

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 634 · function

```
FSelectedRootData::FSelectedRootData(UMovieSceneSkeletalAnimationSection * InSection,USkeletalMeshComponent * InComp)
```

AST · строки 634–638

```
634 Инициализирует — : SelectedSection(InSection), SelectedMeshComp(InComp)
637 Объявляет — FFrameTime StartTime = SelectedSection->GetRange().GetLowerBoundValue();
```

<a id="sym-1062233"></a>

## FSelectedRootData::CalcTransform

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 640 · function

```
void FSelectedRootData::CalcTransform(const FFrameTime & FrameTime,FTransform & OutTransform,FTransform & OutParentTransform)
```

AST · строки 640–667

```
642 Объявляет — UMovieSceneSkeletalAnimationSection* Section = SelectedSection.Get();
643 Объявляет — USkeletalMeshComponent* Comp = SelectedMeshComp.Get();
644 Записывает в OutTransform значение FTransform(FTransform::Identity)
645 Записывает в OutParentTransform значение FTransform(FTransform::Identity)
646 Если (Section && Comp && Comp->GetAnimInstance())
648   Если (UMovieScene* MovieScene = Section->GetTypedOuter<UMovieScene>())
650     Объявляет — FMemMark Mark(FMemStack::Get());
651     Объявляет — FCompactPose OutPose;
652     Вызывает OutPose.ResetToRefPose(Comp->GetAnimInstance()->GetRequiredBones())
653     Объявляет — FBlendedCurve OutCurve;
654     Вызывает OutCurve.InitFrom(Comp->GetAnimInstance()->GetRequiredBones())
655     Объявляет — UE::Anim::FStackAttributeContainer TempAttributes;
656     Объявляет — FAnimationPoseData AnimationPoseData(OutPose, OutCurve, TempAttributes);
658     Объявляет — UMovieSceneSkeletalAnimationSection::FRootMotionTransformParam Param;
659     Записывает в Param.FrameRate значение MovieScene->GetTickResolution()
660     Записывает в Param.CurrentTime значение FrameTime
661     Вызывает Section->GetRootMotionTransform(AnimationPoseData, Param)
662     Записывает в OutTransform значение Param.OutTransform * Param.OutRootStartTransform * Section->PreviousTransform
663     Записывает в OutParentTransform значение Param.OutParentTransform * Param.OutRootStartTransform * Section->PreviousTransform
```

<a id="sym-1062234"></a>

## FSkeletalAnimationTrackEditMode::IsSomethingSelected

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 669 · function

```
bool FSkeletalAnimationTrackEditMode::IsSomethingSelected() const
```

AST · строки 669–672

```
671 Возвращает SelectedRootData.Num() > 0
```

<a id="sym-1062235"></a>

## FSkeletalAnimationTrackEditMode::SelectNone

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 674 · function

```
void FSkeletalAnimationTrackEditMode::SelectNone()
```

AST · строки 674–678

```
676 Вызывает SelectedRootData.Empty()
677 Вызывает FEdMode::SelectNone()
```

<a id="sym-1062236"></a>

## FSkeletalAnimationTrackEditMode::OnKeySelected

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 680 · function

```
void FSkeletalAnimationTrackEditMode::OnKeySelected(FViewport * Viewport,HMovieSceneSkeletalAnimationRootHitProxy * Proxy)
```

AST · строки 680–684

```
683 Завершает вызов без значения
```

<a id="sym-1062237"></a>

## FSkeletalAnimationTrackEditMode::InputDelta

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 686 · function

```
bool FSkeletalAnimationTrackEditMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 686–763

```
688 Объявляет — FVector Drag = InDrag;
689 Объявляет — FRotator Rot = InRot;
691 Объявляет — const bool bCtrlDown = InViewport->KeyState(EKeys::LeftControl) || InViewport->KeyState(EKeys::RightControl);
692 Объявляет — const bool bShiftDown = InViewport->KeyState(EKeys::LeftShift) || InViewport->KeyState(EKeys::RightShift);
693 Объявляет — const bool bAltDown = InViewport->KeyState(EKeys::LeftAlt) || InViewport->KeyState(EKeys::RightAlt);
694 Объявляет — const bool bMouseButtonDown = InViewport->KeyState(EKeys::LeftMouseButton);
696 Объявляет — const UE::Widget::EWidgetMode WidgetMode = InViewportClient->GetWidgetMode();
697 Объявляет — const EAxisList::Type CurrentAxis = InViewportClient->GetCurrentWidgetAxis();
699 Если (bIsTransacting && bMouseButtonDown && !bCtrlDown && !bShiftDown && !bAltDown && CurrentAxis != EAxisList::None)
701   Объявляет — const bool bDoRotation = !Rot.IsZero() && (WidgetMode == UE::Widget::WM_Rotate || WidgetMode == UE::Widget::WM_TranslateRotateZ);
702   Объявляет — const bool bDoTranslation = !Drag.IsZero() && (WidgetMode == UE::Widget::WM_Translate || WidgetMode == UE::Widget::WM_TranslateRotateZ);
704   Объявляет — FTransform CurrentTransform,ParentTransform;
705   Если ((bDoRotation || bDoTranslation) && GetTransformAtFirstSectionStart(CurrentTransform,ParentTransform))
707     Перебор — for (const FSelectedRootData Data : SelectedRootData)
709       Если (bDoRotation)
711         Объявляет — FQuat CurrentRotation = CurrentTransform.GetRotation();
712         Записывает в CurrentRotation значение (InRot.Quaternion() * CurrentRotation)
713         Вызывает CurrentTransform.SetRotation(CurrentRotation)
715       Если (bDoTranslation)
717         Объявляет — FVector CurrentLocation = CurrentTransform.GetLocation();
718         Записывает в CurrentLocation значение CurrentLocation + InDrag
719         Вызывает CurrentTransform.SetLocation(CurrentLocation)
722       Если (bManipulatorMadeChange == false)
724         Записывает в bManipulatorMadeChange значение true
725         Вызывает GEditor->BeginTransaction(LOCTEXT("MoveRootControlTransaction", "Move Root Control"))
727       Если (Data.SelectedSection.IsValid() && Data.SelectedMeshComp.IsValid())
729         Записывает в CurrentTransform значение CurrentTransform.GetRelativeTransform(ParentTransform)
731         Если (bDoRotation)
733           Объявляет — UMovieSceneSkeletalAnimationTrack* Track = Data.SelectedSection.Get()->GetTypedOuter<UMovieSceneSkeletalAnimationTrack>();
734           Вызывает Track->Modify()
735           Вызывает Data.SelectedSection.Get()->Modify()
736           Записывает в Data.SelectedSection.Get()->StartRotationOffset значение CurrentTransform.GetRotation().Rotator()
737           Записывает в Data.SelectedSection.Get()->GetRootMotionParams()->bRootMotionsDirty значение true
738           Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
739           Если (Sequencer.IsValid())
741             Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
744         Если (bDoTranslation)
746           Объявляет — UMovieSceneSkeletalAnimationTrack* Track = Data.SelectedSection.Get()->GetTypedOuter<UMovieSceneSkeletalAnimationTrack>();
747           Вызывает Track->Modify()
748           Вызывает Data.SelectedSection.Get()->Modify()
749           Записывает в Data.SelectedSection.Get()->StartLocationOffset значение CurrentTransform.GetLocation()
750           Записывает в Data.SelectedSection.Get()->GetRootMotionParams()->bRootMotionsDirty значение true
751           Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
752           Если (Sequencer.IsValid())
754             Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::TrackValueChanged)
759     Возвращает true
762 Возвращает false
```

<a id="sym-1062238"></a>

## FSkeletalAnimationTrackEditMode::ShouldDrawWidget

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 765 · function

```
bool FSkeletalAnimationTrackEditMode::ShouldDrawWidget() const
```

AST · строки 765–773

```
767 Если (IsSomethingSelected())
769   Возвращает true
772 Возвращает FEdMode::ShouldDrawWidget()
```

<a id="sym-1062239"></a>

## FSkeletalAnimationTrackEditMode::IsCompatibleWith

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.cpp, строка 775 · function

```
bool FSkeletalAnimationTrackEditMode::IsCompatibleWith(FEditorModeID OtherModeID) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 775–778

```
777 Возвращает true
```

<a id="sym-1062240"></a>

## FSelectedRootData::FSelectedRootData

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 18 · prototype

```
FSelectedRootData::FSelectedRootData(UMovieSceneSkeletalAnimationSection * InSection,USkeletalMeshComponent * InComp)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062232)

<a id="sym-1062241"></a>

## FSelectedRootData::operator ==

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 19 · function

```
bool FSelectedRootData::operator ==(const FSelectedRootData & InData) const
```

AST · строки 19–19

```
19 Возвращает (InData.SelectedSection == SelectedSection && InData.SelectedMeshComp == SelectedMeshComp)
```

<a id="sym-1062242"></a>

## FSelectedRootData::CalcTransform

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 20 · prototype

```
void FSelectedRootData::CalcTransform(const FFrameTime & Frametime,FTransform & OutTransform,FTransform & OutParentTransform)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062233)

<a id="sym-1062243"></a>

## FSkeletalAnimationTrackEditMode::FSkeletalAnimationTrackEditMode

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 31 · prototype

```
FSkeletalAnimationTrackEditMode::FSkeletalAnimationTrackEditMode()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062206)

<a id="sym-1062244"></a>

## FSkeletalAnimationTrackEditMode::~FSkeletalAnimationTrackEditMode

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 32 · prototype

```
FSkeletalAnimationTrackEditMode::~FSkeletalAnimationTrackEditMode()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062207)

<a id="sym-1062245"></a>

## FSkeletalAnimationTrackEditMode::UsesToolkits

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 35 · prototype

```
bool FSkeletalAnimationTrackEditMode::UsesToolkits() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062208)

Комментарий исходника

```
FEdMode interface
```

<a id="sym-1062246"></a>

## FSkeletalAnimationTrackEditMode::Enter

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 36 · prototype

```
void FSkeletalAnimationTrackEditMode::Enter()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062209)

<a id="sym-1062247"></a>

## FSkeletalAnimationTrackEditMode::Exit

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 37 · prototype

```
void FSkeletalAnimationTrackEditMode::Exit()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062210)

<a id="sym-1062248"></a>

## FSkeletalAnimationTrackEditMode::Tick

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 38 · prototype

```
void FSkeletalAnimationTrackEditMode::Tick(FEditorViewportClient * ViewportClient,float DeltaTime)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062211)

<a id="sym-1062249"></a>

## FSkeletalAnimationTrackEditMode::Render

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 39 · prototype

```
void FSkeletalAnimationTrackEditMode::Render(const FSceneView * View,FViewport * Viewport,FPrimitiveDrawInterface * PDI)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062217)

<a id="sym-1062250"></a>

## FSkeletalAnimationTrackEditMode::InputKey

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 40 · prototype

```
bool FSkeletalAnimationTrackEditMode::InputKey(FEditorViewportClient * InViewportClient,FViewport * InViewport,FKey InKey,EInputEvent InEvent)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062219)

<a id="sym-1062251"></a>

## FSkeletalAnimationTrackEditMode::EndTracking

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 41 · prototype

```
bool FSkeletalAnimationTrackEditMode::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062220)

<a id="sym-1062252"></a>

## FSkeletalAnimationTrackEditMode::StartTracking

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 42 · prototype

```
bool FSkeletalAnimationTrackEditMode::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062221)

<a id="sym-1062253"></a>

## FSkeletalAnimationTrackEditMode::BeginTransform

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 43 · prototype

```
bool FSkeletalAnimationTrackEditMode::BeginTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062222)

<a id="sym-1062254"></a>

## FSkeletalAnimationTrackEditMode::EndTransform

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 44 · prototype

```
bool FSkeletalAnimationTrackEditMode::EndTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062223)

<a id="sym-1062255"></a>

## FSkeletalAnimationTrackEditMode::HandleClick

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 45 · prototype

```
bool FSkeletalAnimationTrackEditMode::HandleClick(FEditorViewportClient * InViewportClient,HHitProxy * HitProxy,const FViewportClick & Click)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062231)

<a id="sym-1062256"></a>

## FSkeletalAnimationTrackEditMode::SelectNone

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 46 · prototype

```
void FSkeletalAnimationTrackEditMode::SelectNone()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062235)

<a id="sym-1062257"></a>

## FSkeletalAnimationTrackEditMode::InputDelta

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 47 · prototype

```
bool FSkeletalAnimationTrackEditMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062237)

<a id="sym-1062258"></a>

## FSkeletalAnimationTrackEditMode::UsesTransformWidget

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 48 · prototype

```
bool FSkeletalAnimationTrackEditMode::UsesTransformWidget() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062224)

<a id="sym-1062259"></a>

## FSkeletalAnimationTrackEditMode::UsesTransformWidget

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 49 · prototype

```
bool FSkeletalAnimationTrackEditMode::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062225)

<a id="sym-1062260"></a>

## FSkeletalAnimationTrackEditMode::GetWidgetLocation

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 50 · prototype

```
FVector FSkeletalAnimationTrackEditMode::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062226)

<a id="sym-1062261"></a>

## FSkeletalAnimationTrackEditMode::ShouldDrawWidget

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 51 · prototype

```
bool FSkeletalAnimationTrackEditMode::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062238)

<a id="sym-1062262"></a>

## FSkeletalAnimationTrackEditMode::GetPivotForOrbit

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 52 · prototype

```
bool FSkeletalAnimationTrackEditMode::GetPivotForOrbit(FVector & OutPivot) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062227)

<a id="sym-1062263"></a>

## FSkeletalAnimationTrackEditMode::GetCustomDrawingCoordinateSystem

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 53 · prototype

```
bool FSkeletalAnimationTrackEditMode::GetCustomDrawingCoordinateSystem(FMatrix & OutMatrix,void * InData)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062229)

<a id="sym-1062264"></a>

## FSkeletalAnimationTrackEditMode::GetCustomInputCoordinateSystem

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 54 · prototype

```
bool FSkeletalAnimationTrackEditMode::GetCustomInputCoordinateSystem(FMatrix & OutMatrix,void * InData)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062230)

<a id="sym-1062265"></a>

## FSkeletalAnimationTrackEditMode::IsCompatibleWith

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 55 · prototype

```
bool FSkeletalAnimationTrackEditMode::IsCompatibleWith(FEditorModeID OtherModeID) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062239)

<a id="sym-1062266"></a>

## FSkeletalAnimationTrackEditMode::RequiresLegacyViewportInteractions

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 56 · function

```
bool FSkeletalAnimationTrackEditMode::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–56

```
56 Возвращает false
```

<a id="sym-1062267"></a>

## FSkeletalAnimationTrackEditMode::AddReferencedObjects

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 59 · prototype

```
void FSkeletalAnimationTrackEditMode::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062215)

Комментарий исходника

```
GCObject
```

<a id="sym-1062268"></a>

## FSkeletalAnimationTrackEditMode::OnKeySelected

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 61 · prototype

```
void FSkeletalAnimationTrackEditMode::OnKeySelected(FViewport * Viewport,HMovieSceneSkeletalAnimationRootHitProxy * KeyProxy)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062236)

<a id="sym-1062269"></a>

## FSkeletalAnimationTrackEditMode::SetSequencer

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 64 · function

```
void FSkeletalAnimationTrackEditMode::SetSequencer(const TSharedPtr<ISequencer> & InSequencer)
```

Выполняет присваивание WeakSequencer из InSequencer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–64

```
64 Записывает в WeakSequencer значение InSequencer
```

<a id="sym-1062270"></a>

## FSkeletalAnimationTrackEditMode::IsSomethingSelected

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 68 · prototype

```
bool FSkeletalAnimationTrackEditMode::IsSomethingSelected() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062234)

<a id="sym-1062271"></a>

## FSkeletalAnimationTrackEditMode::GetTransformAtFirstSectionStart

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 69 · prototype

```
bool FSkeletalAnimationTrackEditMode::GetTransformAtFirstSectionStart(FTransform & OutWorld,FTransform & OutParent) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062228)

<a id="sym-1062272"></a>

## FSkeletalAnimationTrackEditMode::IsRootSelected

Source/Editor/MovieSceneTools/Private/EditModes/SkeletalAnimationTrackEditMode.h, строка 70 · prototype

```
bool FSkeletalAnimationTrackEditMode::IsRootSelected(UMovieSceneSkeletalAnimationSection * Section) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062218)

<a id="sym-1062273"></a>

## FSubTrackEditorMode::FSubTrackEditorMode

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 27 · function

```
FSubTrackEditorMode::FSubTrackEditorMode()
```

AST · строки 27–32

```
29 Вызывает CachedLocation.Reset()
30 Вызывает PreviewCoordinateSpaceRotation.Reset()
31 Вызывает PreviewLocation.Reset()
```

<a id="sym-1062274"></a>

## FSubTrackEditorMode::~FSubTrackEditorMode

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 34 · function

```
FSubTrackEditorMode::~FSubTrackEditorMode()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-1062275"></a>

## FSubTrackEditorMode::Initialize

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 38 · function

```
void FSubTrackEditorMode::Initialize()
```

AST · строки 38–43

```
40 Вызывает CachedLocation.Reset()
41 Вызывает PreviewCoordinateSpaceRotation.Reset()
42 Вызывает PreviewLocation.Reset()
```

<a id="sym-1062276"></a>

## FSubTrackEditorMode::InputDelta

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 45 · function

```
bool FSubTrackEditorMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

AST · строки 45–85

```
47 Если (!bIsTracking || AreAnyActorsSelected() || (InDrag.IsNearlyZero() && InRot.IsNearlyZero()))
49   Возвращает false
51 Объявляет — const bool bCtrlDown = InViewport->KeyState(EKeys::LeftControl) || InViewport->KeyState(EKeys::RightControl);
52 Объявляет — const bool bShiftDown = InViewport->KeyState(EKeys::LeftShift) || InViewport->KeyState(EKeys::RightShift);
53 Объявляет — const bool bAltDown = InViewport->KeyState(EKeys::LeftAlt) || InViewport->KeyState(EKeys::RightAlt);
54 Объявляет — const bool bLeftMouseButtonDown = InViewport->KeyState(EKeys::LeftMouseButton);
55 Объявляет — const bool bMiddleMouseButtonDown = InViewport->KeyState(EKeys::MiddleMouseButton);
56 Объявляет — const bool bRightMouseButtonDown = InViewport->KeyState(EKeys::RightMouseButton);
57 Объявляет — const bool bAnyModifiers = bAltDown || bCtrlDown || bShiftDown;
59 Объявляет — const EAxisList::Type CurrentAxis = InViewportClient->GetCurrentWidgetAxis();
61 Объявляет — const bool bIndirectManipulate = (bMiddleMouseButtonDown || bRightMouseButtonDown) && CurrentAxis != EAxisList::None;
62 Объявляет — const bool bAxisManipulate = bCtrlDown && bLeftMouseButtonDown && CurrentAxis != EAxisList::None;
63 Объявляет — const bool bDoManipulate = (bLeftMouseButtonDown && !bAnyModifiers && CurrentAxis != EAxisList::None) || bIndirectManipulate || bAxisManipulate;
68 Если (bDoManipulate)
70   Объявляет — const FTransform TransformOriginFocusedSequence = GetTransformOriginForSequence(GetFocusedSequenceID());
73   Объявляет — const FTransform LocalRotation = TransformOriginFocusedSequence * FTransform(InRot) * TransformOriginFocusedSequence.Inverse();
74   Объявляет — const FTransform LocalPosition = TransformOriginFocusedSequence * FTransform(InDrag) * TransformOriginFocusedSequence.Inverse();
77   Обновляет PreviewCoordinateSpaceRotation.GetValue() операцией *= с FTransform(InRot).ToMatrixNoScale().RemoveTranslation()
78   Обновляет PreviewLocation.GetValue() операцией += с InDrag
80   Вызывает OnOriginValueChanged.Broadcast(LocalPosition.GetLocation(), LocalRotation.Rotator())
81   Возвращает true
84 Возвращает false
```

<a id="sym-1062277"></a>

## FSubTrackEditorMode::StartTracking

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 87 · function

```
bool FSubTrackEditorMode::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 87–95

```
89 Если (HandleBeginTransform())
91   Возвращает true
94 Возвращает FEdMode::StartTracking(InViewportClient, InViewport)
```

<a id="sym-1062278"></a>

## FSubTrackEditorMode::EndTracking

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 97 · function

```
bool FSubTrackEditorMode::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

AST · строки 97–105

```
99 Если (HandleEndTransform())
101   Возвращает true
104 Возвращает FEdMode::EndTracking(InViewportClient, InViewport)
```

<a id="sym-1062279"></a>

## FSubTrackEditorMode::BeginTransform

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 107 · function

```
bool FSubTrackEditorMode::BeginTransform(const FGizmoState & InState)
```

Возвращает результат HandleBeginTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает HandleBeginTransform()
```

<a id="sym-1062280"></a>

## FSubTrackEditorMode::EndTransform

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 112 · function

```
bool FSubTrackEditorMode::EndTransform(const FGizmoState & InState)
```

Возвращает результат HandleEndTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает HandleEndTransform()
```

<a id="sym-1062281"></a>

## FSubTrackEditorMode::HandleBeginTransform

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 117 · function

```
bool FSubTrackEditorMode::HandleBeginTransform()
```

AST · строки 117–132

```
119 Если (const UMovieSceneSubSection* SubSection = GetSectionToEdit())
121   Записывает в bIsTracking значение true
122   Записывает в PreviewCoordinateSpaceRotation значение GetFinalTransformOriginForSubSection(SubSection).ToMatrixNoScale().RemoveTranslation()
123   Если (!PreviewLocation.IsSet())
125     Записывает в PreviewLocation значение GetAverageLocationOfBindingsInSubSection(SubSection)
127   Вызывает GEditor->BeginTransaction(LOCTEXT("EditSubseqeunceTransformOriginTransaction", "Edit Subsequence Transform Origin"))
128   Возвращает true
131 Возвращает false
```

<a id="sym-1062282"></a>

## FSubTrackEditorMode::HandleEndTransform

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 134 · function

```
bool FSubTrackEditorMode::HandleEndTransform()
```

AST · строки 134–147

```
136 Если (bIsTracking)
138   Записывает в bIsTracking значение false
141   Вызывает PreviewCoordinateSpaceRotation.Reset()
142   Вызывает GEditor->EndTransaction()
143   Возвращает true
146 Возвращает false
```

<a id="sym-1062283"></a>

## FSubTrackEditorMode::UsesTransformWidget

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 149 · function

```
bool FSubTrackEditorMode::UsesTransformWidget() const
```

AST · строки 149–157

```
151 Объявляет — const UMovieSceneSubSection* SubSection = GetSelectedSection();
152 Если (!AreAnyActorsSelected() && SubSection)
154   Возвращает DoesSubSectionHaveTransformOverrides(*SubSection)
156 Возвращает false
```

<a id="sym-1062284"></a>

## FSubTrackEditorMode::UsesTransformWidget

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 159 · function

```
bool FSubTrackEditorMode::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

AST · строки 159–167

```
161 Объявляет — const UMovieSceneSubSection* SubSection = GetSelectedSection();
162 Если (!AreAnyActorsSelected() && SubSection)
164   Возвращает DoesSubSectionHaveTransformOverrides(*SubSection)
166 Возвращает false
```

<a id="sym-1062285"></a>

## FSubTrackEditorMode::GetSequenceIDForSubSection

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 169 · function

```
TOptional<FMovieSceneSequenceID> FSubTrackEditorMode::GetSequenceIDForSubSection(const UMovieSceneSubSection * InSubSection) const
```

AST · строки 169–197

```
171 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
173 Если (!Sequencer)
175   Возвращает TOptional<FMovieSceneSequenceID>()
178 Объявляет — const FMovieSceneRootEvaluationTemplateInstance& EvaluationTemplate = Sequencer->GetEvaluationTemplate();
180 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = EvaluationTemplate.GetCompiledDataManager();
181 Объявляет — UMovieSceneSequence* RootSequence = EvaluationTemplate.GetSequence(Sequencer->GetRootTemplateID());
182 Объявляет — const FMovieSceneCompiledDataID DataID = CompiledDataManager->Compile(RootSequence);
184 Объявляет — const FMovieSceneSequenceHierarchy& Hierarchy = CompiledDataManager->GetHierarchyChecked(DataID);
186 Объявляет — UE::MovieScene::FSubSequencePath Path;
187 Объявляет — const TOptional<FMovieSceneSequenceID> ParentSequenceID = GetFocusedSequenceID();
189 Если (!ParentSequenceID)
191   Возвращает TOptional<FMovieSceneSequenceID>()
194 Вызывает Path.Reset(ParentSequenceID.GetValue(), &Hierarchy)
196 Возвращает Path.ResolveChildSequenceID(InSubSection->GetSequenceID())
```

<a id="sym-1062286"></a>

## FSubTrackEditorMode::GetFocusedSequenceID

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 199 · function

```
TOptional<FMovieSceneSequenceID> FSubTrackEditorMode::GetFocusedSequenceID() const
```

AST · строки 199–209

```
201 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
203 Если (!Sequencer)
205   Возвращает TOptional<FMovieSceneSequenceID>()
208 Возвращает Sequencer->GetFocusedTemplateID()
```

<a id="sym-1062287"></a>

## FSubTrackEditorMode::GetFinalTransformOriginForSubSection

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 211 · function

```
FTransform FSubTrackEditorMode::GetFinalTransformOriginForSubSection(const UMovieSceneSubSection * InSubSection) const
```

AST · строки 211–216

```
213 Объявляет — const TOptional<FMovieSceneSequenceID> ChildSequenceID = GetSequenceIDForSubSection(InSubSection);
215 Возвращает GetTransformOriginForSequence(ChildSequenceID)
```

<a id="sym-1062288"></a>

## FSubTrackEditorMode::GetTransformOriginForSequence

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 218 · function

```
FTransform FSubTrackEditorMode::GetTransformOriginForSequence(const TOptional<FMovieSceneSequenceID> InSequenceID) const
```

AST · строки 218–268

```
220 Объявляет — FTransform TransformOrigin = FTransform::Identity;
222 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
224 Если (!Sequencer)
226   Возвращает TransformOrigin
229 Объявляет — const FMovieSceneRootEvaluationTemplateInstance& EvaluationTemplate = Sequencer->GetEvaluationTemplate();
231 Объявляет — const IMovieScenePlaybackClient* Client = Sequencer->GetPlaybackClient();
232 Объявляет — const UObject* InstanceData = Client ? Client->GetInstanceData() : nullptr;
233 Объявляет — const IMovieSceneTransformOrigin* RawInterface = Cast<const IMovieSceneTransformOrigin>(InstanceData);
235 Объявляет — const bool bHasInterface = RawInterface || (InstanceData && InstanceData->GetClass()->ImplementsInterface(UMovieSceneTransformOrigin::StaticClass()));
236 Если (bHasInterface)
239   Записывает в TransformOrigin значение RawInterface ? RawInterface->GetTransformOrigin() : IMovieSceneTransformOrigin::Execute_BP_GetTransformOrigin(InstanceData)
242 Объявляет — const UMovieSceneEntitySystemLinker* EntityLinker = EvaluationTemplate.GetEntitySystemLinker();
243 Если (!EntityLinker || !InSequenceID)
245   Возвращает TransformOrigin
248 Объявляет — const UMovieSceneTransformOriginSystem* TransformOriginSystem = EntityLinker->FindSystem<UMovieSceneTransformOriginSystem>();
250 Если (!TransformOriginSystem)
252   Возвращает TransformOrigin
255 Объявляет — const TSparseArray<FTransform>& TransformOrigins = TransformOriginSystem->GetTransformOriginsByInstanceID();
256 Объявляет — const TMap<FMovieSceneSequenceID, UE::MovieScene::FInstanceHandle> SequenceIDToInstanceHandle = TransformOriginSystem->GetSequenceIDToInstanceHandle();
258 Если (SequenceIDToInstanceHandle.Contains(InSequenceID.GetValue()))
260   Объявляет — const UE::MovieScene::FInstanceHandle CurrentHandle = SequenceIDToInstanceHandle[InSequenceID.GetValue()];
261   Если (TransformOrigins.IsValidIndex(CurrentHandle.InstanceID))
263     Записывает в TransformOrigin значение TransformOrigins[CurrentHandle.InstanceID]
267 Возвращает TransformOrigin
```

<a id="sym-1062289"></a>

## FSubTrackEditorMode::AreAnyActorsSelected

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 270 · function

```
bool FSubTrackEditorMode::AreAnyActorsSelected() const
```

AST · строки 270–281

```
272 Если (Owner)
274   Если (USelection* SelectedActors = Owner->GetSelectedActors())
276     Возвращает SelectedActors->Num() > 0
280 Возвращает false
```

<a id="sym-1062290"></a>

## FSubTrackEditorMode::GetWidgetLocation

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 283 · function

```
FVector FSubTrackEditorMode::GetWidgetLocation() const
```

AST · строки 283–299

```
285 Если (const UMovieSceneSubSection* SubSection = GetSectionToEdit())
287   Объявляет — const FVector NewLocation = PreviewLocation.IsSet() ? PreviewLocation.GetValue() : GetAverageLocationOfBindingsInSubSection(SubSection);
289   Если (!CachedLocation.IsSet() || !NewLocation.Equals(CachedLocation.GetValue()))
291     Записывает в CachedLocation значение NewLocation
293     Вызывает GEditor->RedrawLevelEditingViewports(true)
295   Возвращает CachedLocation.GetValue()
298 Возвращает FEdMode::GetWidgetLocation()
```

<a id="sym-1062291"></a>

## FSubTrackEditorMode::GetAverageLocationOfBindingsInSubSection

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 301 · function

```
FVector FSubTrackEditorMode::GetAverageLocationOfBindingsInSubSection(const UMovieSceneSubSection * SubSection) const
```

AST · строки 301–345

```
303 Объявляет — FVector TotalPosition = FVector::ZeroVector;
304 Объявляет — int32 ActorCount = 0;
306 Объявляет — const UMovieSceneSequence* CurrentSequence = SubSection->GetSequence();
307 Если (!CurrentSequence)
309   Возвращает TotalPosition
312 Объявляет — const UMovieScene* CurrentMovieScene = CurrentSequence->GetMovieScene();
313 Если (!CurrentMovieScene)
315   Возвращает TotalPosition
318 Объявляет — TArray<FMovieSceneBinding> Bindings = CurrentMovieScene->GetBindings();
320 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
322 Если (!Sequencer)
324   Возвращает FVector::ZeroVector
327 Объявляет — const FMovieSceneSequenceID FocusedSequenceID = GetFocusedSequenceID().GetValue();
329 Объявляет — const FMovieSceneRootEvaluationTemplateInstance& EvaluationTemplate = Sequencer->GetEvaluationTemplate();
330 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = EvaluationTemplate.GetCompiledDataManager();
331 Объявляет — UMovieSceneSequence* RootSequence = Sequencer->GetRootMovieSceneSequence();
334 Объявляет — const FMovieSceneCompiledDataID DataID = CompiledDataManager->Compile(RootSequence);
335 Объявляет — const FMovieSceneSequenceHierarchy Hierarchy = CompiledDataManager->GetHierarchyChecked(DataID);
337 Вызывает RecursiveAccumulateBindingPositions(SubSection, TotalPosition, ActorCount, &Hierarchy, FocusedSequenceID, FocusedSequenceID, Sequencer)
339 Если (ActorCount > 0)
341   Возвращает TotalPosition / ActorCount
344 Возвращает FVector::ZeroVector
```

<a id="sym-1062292"></a>

## FSubTrackEditorMode::RecursiveAccumulateBindingPositions

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 347 · function

```
void FSubTrackEditorMode::RecursiveAccumulateBindingPositions(const UMovieSceneSubSection * SubSection,FVector & AccumulatedLocation,int32 & ActorCount,const FMovieSceneSequenceHierarchy * Hierarchy,const FMovieSceneSequenceID FocusedSequenceID,const FMovieSceneSequenceID ParentSequenceID,const TSharedPtr<ISequencer> Sequencer) const
```

AST · строки 347–404

```
350 Объявляет — const UMovieSceneSequence* CurrentSequence = SubSection->GetSequence();
351 Если (!CurrentSequence)
353   Завершает вызов без значения
356 Объявляет — const UMovieScene* CurrentMovieScene = CurrentSequence->GetMovieScene();
357 Если (!CurrentMovieScene)
359   Завершает вызов без значения
362 Объявляет — TArray<FMovieSceneBinding> Bindings = CurrentMovieScene->GetBindings();
364 Объявляет — UE::MovieScene::FSubSequencePath Path;
366 Вызывает Path.Reset(ParentSequenceID, Hierarchy)
368 Объявляет — const FMovieSceneSequenceID ResolvedSequenceID = Path.ResolveChildSequenceID(SubSection->GetSequenceID());
370 Перебор — for (FMovieSceneBinding& Binding : Bindings)
372   Объявляет — FMovieSceneObjectBindingID RelativeBinding = UE::MovieScene::FRelativeObjectBindingID(FocusedSequenceID, ResolvedSequenceID, Binding.GetObjectGuid(), Hierarchy);
374   Перебор — for (TWeakObjectPtr<> Object : RelativeBinding.ResolveBoundObjects(FocusedSequenceID, *Sequencer.Get()))
376     Если (TStrongObjectPtr<UObject> StrongObject = Object.Pin())
378       Если (const AActor* BoundActor = Cast<AActor>(StrongObject.Get()))
380         Обновляет AccumulatedLocation операцией += с BoundActor->GetActorLocation()
381         Операция — ActorCount++
387 Объявляет — const TArray<UMovieSceneTrack*> Tracks = CurrentMovieScene->GetTracks();
389 Перебор — for (UMovieSceneTrack* Track : Tracks)
391   Если (Track)
393     Если (const UMovieSceneSubTrack* SubTrack = Cast<UMovieSceneSubTrack>(Track))
395       Перебор — for (UMovieSceneSection* Section : SubTrack->GetAllSections())
397         Объявляет — const UMovieSceneSubSection* ChildSubSection = Cast<UMovieSceneSubSection>(Section);
399         Вызывает RecursiveAccumulateBindingPositions(ChildSubSection, AccumulatedLocation, ActorCount, Hierarchy, FocusedSequenceID, ResolvedSequenceID, Sequencer)
```

<a id="sym-1062293"></a>

## FSubTrackEditorMode::ShouldDrawWidget

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 406 · function

```
bool FSubTrackEditorMode::ShouldDrawWidget() const
```

AST · строки 406–416

```
408 Если (GetSectionToEdit())
410   Возвращает true
414 Вызывает CachedLocation.Reset()
415 Возвращает false
```

<a id="sym-1062294"></a>

## FSubTrackEditorMode::GetPivotForOrbit

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 418 · function

```
bool FSubTrackEditorMode::GetPivotForOrbit(FVector & OutPivot) const
```

Возвращает результат FEdMode::GetPivotForOrbit с аргументами OutPivot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 418–421

```
420 Возвращает FEdMode::GetPivotForOrbit(OutPivot)
```

<a id="sym-1062295"></a>

## FSubTrackEditorMode::GetCustomDrawingCoordinateSystem

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 423 · function

```
bool FSubTrackEditorMode::GetCustomDrawingCoordinateSystem(FMatrix & OutMatrix,void * InData)
```

AST · строки 423–445

```
425 Если (GetModeManager()->GetCoordSystem() != COORD_Local)
427   Возвращает false
430 Если (const UMovieSceneSubSection* SubSection = GetSectionToEdit())
434   Если (PreviewCoordinateSpaceRotation.IsSet())
436     Записывает в OutMatrix значение PreviewCoordinateSpaceRotation.GetValue().RemoveTranslation()
437     Возвращает true
440   Записывает в OutMatrix значение GetFinalTransformOriginForSubSection(SubSection).ToMatrixNoScale().RemoveTranslation()
441   Возвращает true
444 Возвращает FEdMode::GetCustomDrawingCoordinateSystem(OutMatrix, InData)
```

<a id="sym-1062296"></a>

## FSubTrackEditorMode::GetCustomInputCoordinateSystem

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 447 · function

```
bool FSubTrackEditorMode::GetCustomInputCoordinateSystem(FMatrix & OutMatrix,void * InData)
```

Возвращает результат FEdMode::GetCustomInputCoordinateSystem с аргументами OutMatrix, InData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 447–450

```
449 Возвращает FEdMode::GetCustomInputCoordinateSystem(OutMatrix, InData)
```

<a id="sym-1062297"></a>

## FSubTrackEditorMode::IsCompatibleWith

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 452 · function

```
bool FSubTrackEditorMode::IsCompatibleWith(FEditorModeID OtherModeID) const
```

AST · строки 452–459

```
454 Если (IncompatibleEditorModes.Contains(OtherModeID))
456   Возвращает false
458 Возвращает true
```

<a id="sym-1062298"></a>

## FSubTrackEditorMode::ClearCachedCoordinates

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 461 · function

```
void FSubTrackEditorMode::ClearCachedCoordinates()
```

AST · строки 461–466

```
463 Вызывает PreviewLocation.Reset()
464 Вызывает CachedLocation.Reset()
465 Вызывает PreviewCoordinateSpaceRotation.Reset()
```

<a id="sym-1062299"></a>

## FSubTrackEditorMode::DoesSubSectionHaveTransformOverrides

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 468 · function

```
bool FSubTrackEditorMode::DoesSubSectionHaveTransformOverrides(const UMovieSceneSubSection & SubSection)
```

AST · строки 468–478

```
470 Если (SubSection.IsActive())
472   Объявляет — const EMovieSceneTransformChannel SectionTransformChannels = SubSection.GetMask().GetChannels();
474   Возвращает EnumHasAnyFlags(SectionTransformChannels, EMovieSceneTransformChannel::Translation) || EnumHasAnyFlags(SectionTransformChannels, EMovieSceneTransformChannel::Rotation)
477 Возвращает false
```

<a id="sym-1062300"></a>

## FSubTrackEditorMode::GetSelectedSection

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 480 · function

```
UMovieSceneSubSection * FSubTrackEditorMode::GetSelectedSection() const
```

AST · строки 480–543

```
482 Объявляет — const TSharedPtr<ISequencer> PinnedSequencer = WeakSequencer.Pin();
483 Объявляет — UMovieSceneSubSection* SelectedSection = nullptr;
484 Если (!PinnedSequencer.IsValid())
486   Возвращает SelectedSection
489 Объявляет — TArray<UMovieSceneSection*> SelectedSections;
490 Вызывает PinnedSequencer->GetSelectedSections(SelectedSections)
492 Перебор — for(UMovieSceneSection* Section : SelectedSections)
494   Если (UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section))
497     Если (SubSection->IsTransformOriginEditable())
499       Записывает в SelectedSection значение SubSection
504 Если (SelectedSection)
506   Возвращает SelectedSection
509 Объявляет — TArray<UMovieSceneTrack*> SelectedTracks;
510 Вызывает PinnedSequencer->GetSelectedTracks(SelectedTracks)
511 Перебор — for(UMovieSceneTrack* Track : SelectedTracks)
514   Если (const UMovieSceneSubTrack* SubTrack = Cast<UMovieSceneSubTrack>(Track))
516     Если (SubTrack->GetSectionToKey())
518       Объявляет — UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(SubTrack->GetSectionToKey());
519       Если (SubSection && SubSection->IsTransformOriginEditable())
521         Записывает в SelectedSection значение SubSection
524     Иначе
524       Если (SubTrack->GetAllSections().Num())
527         Перебор — for(UMovieSceneSection* Section : SubTrack->FindAllSections(PinnedSequencer.Get()->GetLocalTime().Time.FrameNumber))
529           Если (UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section))
531             Если (SubSection->IsTransformOriginEditable())
533               Записывает в SelectedSection значение SubSection
534               Выходит из ближайшего цикла или switch — break;
542 Возвращает SelectedSection
```

<a id="sym-1062301"></a>

## FSubTrackEditorMode::GetSectionToEdit

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.cpp, строка 545 · function

```
UMovieSceneSubSection * FSubTrackEditorMode::GetSectionToEdit() const
```

AST · строки 545–554

```
547 Объявляет — UMovieSceneSubSection* SubSectionToReturn = GetSelectedSection();
548 Если (!AreAnyActorsSelected() && SubSectionToReturn && DoesSubSectionHaveTransformOverrides(*SubSectionToReturn))
550   Возвращает SubSectionToReturn
553 Возвращает nullptr
```

<a id="sym-1062302"></a>

## FSubTrackEditorMode::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 13 · prototype

```
FSubTrackEditorMode::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnOriginValueChanged,FVector,FRotator)
```

Явное объявление · строки 13–13

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOriginValueChanged,FVector,FRotator). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1062303"></a>

## FSubTrackEditorMode::Initialize

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 19 · prototype

```
void FSubTrackEditorMode::Initialize()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062275)

Комментарий исходника

```
FEdMode interface
```

<a id="sym-1062304"></a>

## FSubTrackEditorMode::InputDelta

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 20 · prototype

```
bool FSubTrackEditorMode::InputDelta(FEditorViewportClient * InViewportClient,FViewport * InViewport,FVector & InDrag,FRotator & InRot,FVector & InScale)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062276)

<a id="sym-1062305"></a>

## FSubTrackEditorMode::StartTracking

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 21 · prototype

```
bool FSubTrackEditorMode::StartTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062277)

<a id="sym-1062306"></a>

## FSubTrackEditorMode::EndTracking

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 22 · prototype

```
bool FSubTrackEditorMode::EndTracking(FEditorViewportClient * InViewportClient,FViewport * InViewport)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062278)

<a id="sym-1062307"></a>

## FSubTrackEditorMode::UsesTransformWidget

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 23 · prototype

```
bool FSubTrackEditorMode::UsesTransformWidget() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062283)

<a id="sym-1062308"></a>

## FSubTrackEditorMode::UsesTransformWidget

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 24 · prototype

```
bool FSubTrackEditorMode::UsesTransformWidget(UE::Widget::EWidgetMode CheckMode) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062284)

<a id="sym-1062309"></a>

## FSubTrackEditorMode::GetWidgetLocation

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 25 · prototype

```
FVector FSubTrackEditorMode::GetWidgetLocation() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062290)

<a id="sym-1062310"></a>

## FSubTrackEditorMode::ShouldDrawWidget

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 26 · prototype

```
bool FSubTrackEditorMode::ShouldDrawWidget() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062293)

<a id="sym-1062311"></a>

## FSubTrackEditorMode::GetPivotForOrbit

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 27 · prototype

```
bool FSubTrackEditorMode::GetPivotForOrbit(FVector & OutPivot) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062294)

<a id="sym-1062312"></a>

## FSubTrackEditorMode::GetCustomDrawingCoordinateSystem

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 28 · prototype

```
bool FSubTrackEditorMode::GetCustomDrawingCoordinateSystem(FMatrix & OutMatrix,void * InData)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062295)

<a id="sym-1062313"></a>

## FSubTrackEditorMode::GetCustomInputCoordinateSystem

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 29 · prototype

```
bool FSubTrackEditorMode::GetCustomInputCoordinateSystem(FMatrix & OutMatrix,void * InData)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062296)

<a id="sym-1062314"></a>

## FSubTrackEditorMode::IsCompatibleWith

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 30 · prototype

```
bool FSubTrackEditorMode::IsCompatibleWith(FEditorModeID OtherModeID) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062297)

<a id="sym-1062315"></a>

## FSubTrackEditorMode::RequiresLegacyViewportInteractions

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 31 · function

```
bool FSubTrackEditorMode::RequiresLegacyViewportInteractions() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 31–31

```
31 Возвращает false
```

<a id="sym-1062316"></a>

## FSubTrackEditorMode::SetSequencer

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 33 · function

```
void FSubTrackEditorMode::SetSequencer(const TSharedPtr<ISequencer> & InSequencer)
```

Выполняет присваивание WeakSequencer из InSequencer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в WeakSequencer значение InSequencer
```

<a id="sym-1062317"></a>

## FSubTrackEditorMode::GetOnOriginValueChanged

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 34 · function

```
FOnOriginValueChanged & FSubTrackEditorMode::GetOnOriginValueChanged()
```

Границы Ctags · строки 34–34

```
34 Возвращает OnOriginValueChanged
```

<a id="sym-1062318"></a>

## FSubTrackEditorMode::ClearCachedCoordinates

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 36 · prototype

```
void FSubTrackEditorMode::ClearCachedCoordinates()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062298)

<a id="sym-1062319"></a>

## FSubTrackEditorMode::BeginTransform

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 39 · prototype

```
bool FSubTrackEditorMode::BeginTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062279)

Комментарий исходника

```
Start IGizmoEdModeInterface overrides
```

<a id="sym-1062320"></a>

## FSubTrackEditorMode::EndTransform

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 40 · prototype

```
bool FSubTrackEditorMode::EndTransform(const FGizmoState & InState)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062280)

<a id="sym-1062321"></a>

## FSubTrackEditorMode::DoesSubSectionHaveTransformOverrides

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 45 · prototype

```
bool FSubTrackEditorMode::DoesSubSectionHaveTransformOverrides(const UMovieSceneSubSection & SubSection)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062299)

Комментарий исходника

```
Returns true if there are any sub tracks with active transform origin overrides.
```

<a id="sym-1062322"></a>

## FSubTrackEditorMode::GetSequenceIDForSubSection

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 48 · prototype

```
TOptional<FMovieSceneSequenceID> FSubTrackEditorMode::GetSequenceIDForSubSection(const UMovieSceneSubSection * InSubSection) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062285)

Комментарий исходника

```
Gets the sequence ID from the context of the subsection in the current hierarchy.
```

<a id="sym-1062323"></a>

## FSubTrackEditorMode::GetFocusedSequenceID

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 50 · prototype

```
TOptional<FMovieSceneSequenceID> FSubTrackEditorMode::GetFocusedSequenceID() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062286)

Комментарий исходника

```
Gets the sequence ID of the currently focused sequence.
```

<a id="sym-1062324"></a>

## FSubTrackEditorMode::GetFinalTransformOriginForSubSection

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 52 · prototype

```
FTransform FSubTrackEditorMode::GetFinalTransformOriginForSubSection(const UMovieSceneSubSection * SubSection) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062287)

Комментарий исходника

```
Gets the transform origin of the provided section, after all parent transforms have been applied.
```

<a id="sym-1062325"></a>

## FSubTrackEditorMode::GetTransformOriginForSequence

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 54 · prototype

```
FTransform FSubTrackEditorMode::GetTransformOriginForSequence(TOptional<FMovieSceneSequenceID> InSequenceID) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062288)

Комментарий исходника

```
Gets the transform origin corresponding to the sequence in the current hierarchy matching the provided sequence ID.
```

<a id="sym-1062326"></a>

## FSubTrackEditorMode::AreAnyActorsSelected

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 56 · prototype

```
bool FSubTrackEditorMode::AreAnyActorsSelected() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062289)

Комментарий исходника

```
returns true if any actors are selected in the level editor. This is used to prevent this editor mode from being active when actors are selected.
```

<a id="sym-1062327"></a>

## FSubTrackEditorMode::GetAverageLocationOfBindingsInSubSection

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 58 · prototype

```
FVector FSubTrackEditorMode::GetAverageLocationOfBindingsInSubSection(const UMovieSceneSubSection * SubSection) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062291)

Комментарий исходника

```
Gets the average location of the objects in a subsection.
```

<a id="sym-1062328"></a>

## FSubTrackEditorMode::RecursiveAccumulateBindingPositions

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 60 · prototype

```
void FSubTrackEditorMode::RecursiveAccumulateBindingPositions(const UMovieSceneSubSection * SubSection,FVector & AccumulatedLocation,int32 & ActorCount,const FMovieSceneSequenceHierarchy * Hierarchy,const FMovieSceneSequenceID FocusedSequenceID,const FMovieSceneSequenceID ParentSequenceID,const TSharedPtr<ISequencer> Sequencer) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062292)

Комментарий исходника

```
Accumulate the positions and counts of all bound objects in and descended from the given SubSection
```

<a id="sym-1062329"></a>

## FSubTrackEditorMode::GetSelectedSection

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 64 · prototype

```
UMovieSceneSubSection * FSubTrackEditorMode::GetSelectedSection() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062300)

Комментарий исходника

```
Returns the currently selected section.
```

<a id="sym-1062330"></a>

## FSubTrackEditorMode::GetSectionToEdit

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 66 · prototype

```
UMovieSceneSubSection * FSubTrackEditorMode::GetSectionToEdit() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062301)

Комментарий исходника

```
Returns the selected section, if its origin overrides can be edited, and there are no selected actors.
```

<a id="sym-1062331"></a>

## FSubTrackEditorMode::HandleBeginTransform

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 91 · prototype

```
bool FSubTrackEditorMode::HandleBeginTransform()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062281)

Комментарий исходника

```
Manages the start and end of a transform action in the viewport
```

<a id="sym-1062332"></a>

## FSubTrackEditorMode::HandleEndTransform

Source/Editor/MovieSceneTools/Private/EditModes/SubTrackEditorMode.h, строка 92 · prototype

```
bool FSubTrackEditorMode::HandleEndTransform()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062282)

<a id="sym-1062333"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFCPXMLExporter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1062334"></a>

## FFCPXMLExportVisitor::FFCPXMLExportVisitor

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 20 · function

```
FFCPXMLExportVisitor::FFCPXMLExportVisitor(FString InSaveFilename,TSharedRef<FMovieSceneExportData> InExportData,TSharedRef<FMovieSceneTranslatorContext> InExportContext)
```

AST · строки 20–36

```
20 Инициализирует — : FFCPXMLNodeVisitor() , ExportData(InExportData) , ExportContext(InExportContext) , SaveFilePath(InSaveFilename)
26 Записывает в SaveFilePath значение FPaths::GetPath(InSaveFilename)
27 Если (FPaths::IsRelative(SaveFilePath))
29   Записывает в SaveFilePath значение FPaths::ConvertRelativePathToFull(SaveFilePath)
32 Записывает в SequenceId значение 0
33 Записывает в MasterClipId значение 0
34 Записывает в ClipItemId значение 0
35 Записывает в FileId значение 0
```

<a id="sym-1062335"></a>

## FFCPXMLExportVisitor::~FFCPXMLExportVisitor

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 38 · function

```
FFCPXMLExportVisitor::~FFCPXMLExportVisitor()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1062336"></a>

## FFCPXMLExportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 40 · function

```
bool FFCPXMLExportVisitor::VisitNode(TSharedRef<FFCPXMLBasicNode> InBasicNode)
```

Возвращает результат InBasicNode->VisitChildren с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает InBasicNode->VisitChildren(*this)
```

<a id="sym-1062337"></a>

## FFCPXMLExportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 45 · function

```
bool FFCPXMLExportVisitor::VisitNode(TSharedRef<FFCPXMLXmemlNode> InXmemlNode)
```

AST · строки 45–70

```
47 Объявляет — float EditTime = 0.f;
50 Если (InXmemlNode->GetChildCount() == 0)
52   Если (!ConstructProjectNode(InXmemlNode))
54     Возвращает false
69 Возвращает InXmemlNode->VisitChildren(*this)
```

<a id="sym-1062338"></a>

## FFCPXMLExportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 72 · function

```
bool FFCPXMLExportVisitor::VisitNode(TSharedRef<FFCPXMLSequenceNode> InSequenceNode)
```

Возвращает результат InSequenceNode->VisitChildren с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает InSequenceNode->VisitChildren(*this)
```

<a id="sym-1062339"></a>

## FFCPXMLExportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 77 · function

```
bool FFCPXMLExportVisitor::VisitNode(TSharedRef<FFCPXMLVideoNode> InVideoNode)
```

Возвращает результат InVideoNode->VisitChildren с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает InVideoNode->VisitChildren(*this)
```

<a id="sym-1062340"></a>

## FFCPXMLExportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 82 · function

```
bool FFCPXMLExportVisitor::VisitNode(TSharedRef<FFCPXMLAudioNode> InAudioNode)
```

Возвращает результат InAudioNode->VisitChildren с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает InAudioNode->VisitChildren(*this)
```

<a id="sym-1062341"></a>

## FFCPXMLExportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 87 · function

```
bool FFCPXMLExportVisitor::VisitNode(TSharedRef<FFCPXMLTrackNode> InTrackNode)
```

Возвращает результат InTrackNode->VisitChildren с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает InTrackNode->VisitChildren(*this)
```

<a id="sym-1062342"></a>

## FFCPXMLExportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 92 · function

```
bool FFCPXMLExportVisitor::VisitNode(TSharedRef<FFCPXMLClipNode> InClipNode)
```

Возвращает результат InClipNode->VisitChildren с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает InClipNode->VisitChildren(*this)
```

<a id="sym-1062343"></a>

## FFCPXMLExportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 97 · function

```
bool FFCPXMLExportVisitor::VisitNode(TSharedRef<FFCPXMLClipItemNode> InClipItemNode)
```

Возвращает результат InClipItemNode->VisitChildren с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает InClipItemNode->VisitChildren(*this)
```

<a id="sym-1062344"></a>

## FFCPXMLExportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 102 · function

```
bool FFCPXMLExportVisitor::VisitNode(TSharedRef<FFCPXMLFileNode> InFileNode)
```

Возвращает результат InFileNode->VisitChildren с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает InFileNode->VisitChildren(*this)
```

<a id="sym-1062345"></a>

## FFCPXMLExportVisitor::ConstructProjectNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 109 · function

```
bool FFCPXMLExportVisitor::ConstructProjectNode(TSharedRef<FFCPXMLNode> InParentNode)
```

AST · строки 109–134

```
111 Объявляет — TSharedRef<FFCPXMLNode> ProjectNode = InParentNode->CreateChildNode(TEXT("project"));
113 Объявляет — TSharedRef<FFCPXMLNode> NameNode = ProjectNode->CreateChildNode(TEXT("name"));
114 Вызывает NameNode->SetContent(ExportData->MovieSceneData->Name + TEXT("Project"))
116 Объявляет — TSharedRef<FFCPXMLNode> ChildrenNode = ProjectNode->CreateChildNode(TEXT("children"));
118 Если (!ConstructMasterVideoClipNodes(ChildrenNode))
120   Возвращает false
123 Если (!ConstructMasterAudioClipNodes(ChildrenNode))
125   Возвращает false
128 Если (!ConstructSequenceNode(ChildrenNode))
130   Возвращает false
133 Возвращает true
```

<a id="sym-1062346"></a>

## FFCPXMLExportVisitor::ConstructMasterVideoClipNodes

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 136 · function

```
bool FFCPXMLExportVisitor::ConstructMasterVideoClipNodes(TSharedRef<FFCPXMLNode> InParentNode)
```

AST · строки 136–170

```
138 Если (!ExportData->IsExportDataValid() || !ExportData->MovieSceneData.IsValid() || !ExportData->MovieSceneData->CinematicData.IsValid())
140   Возвращает false
143 Объявляет — TSharedPtr<FMovieSceneExportCinematicData> CinematicData = ExportData->MovieSceneData->CinematicData;
144 Если (!CinematicData.IsValid())
146   Возвращает false
149 Перебор — for (TSharedPtr<FMovieSceneExportCinematicSectionData> CinematicSection : CinematicData->CinematicSections)
151   Если (!CinematicSection.IsValid())
153     Переходит к следующей итерации — continue;
157   Если (CinematicSection->bWithinPlaybackRange == false)
159     Записывает в CinematicSection->bEnabled значение false
160     Переходит к следующей итерации — continue;
163   Если (!ConstructMasterClipNode(InParentNode, CinematicSection, CinematicData))
165     Возвращает false
169 Возвращает true
```

<a id="sym-1062347"></a>

## FFCPXMLExportVisitor::ConstructMasterAudioClipNodes

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 172 · function

```
bool FFCPXMLExportVisitor::ConstructMasterAudioClipNodes(TSharedRef<FFCPXMLNode> InParentNode)
```

AST · строки 172–207

```
174 Если (!ExportData->IsExportDataValid() || !ExportData->MovieSceneData.IsValid())
176   Возвращает false
179 Перебор — for (TSharedPtr<FMovieSceneExportAudioData> AudioData : ExportData->MovieSceneData->AudioData)
181   Если (!AudioData.IsValid())
183     Возвращает false
186   Перебор — for (TSharedPtr<FMovieSceneExportAudioTrackData> AudioTrack : AudioData->AudioTracks)
188     Если (!AudioTrack.IsValid())
190       Возвращает false
193     Перебор — for (TSharedPtr<FMovieSceneExportAudioSectionData> AudioSection : AudioTrack->AudioSections)
195       Объявляет — bool bMasterClipExists = false;
196       Объявляет — FString MasterClipName;
197       Вызывает HasMasterClipIdName(AudioSection, MasterClipName, bMasterClipExists)
199       Если (!bMasterClipExists)
201         Вызывает ConstructMasterClipNode(InParentNode, AudioSection, AudioData)
206 Возвращает true
```

<a id="sym-1062348"></a>

## FFCPXMLExportVisitor::ConstructMasterClipNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 209 · function

```
bool FFCPXMLExportVisitor::ConstructMasterClipNode(TSharedRef<FFCPXMLNode> InParentNode,const TSharedPtr<FMovieSceneExportCinematicSectionData> InCinematicSectionData,const TSharedPtr<FMovieSceneExportCinematicData> InCinematicData)
```

AST · строки 209–265

```
211 Если (!InCinematicSectionData.IsValid())
213   Возвращает false
216 Объявляет — int32 Duration{ 0 };
217 Объявляет — int32 StartFrame{ 0 };
218 Объявляет — int32 EndFrame{ 0 };
219 Объявляет — int32 InFrame{ 0 };
220 Объявляет — int32 OutFrame{ 0 };
221 Объявляет — FString SectionName = InCinematicSectionData->DisplayName;
222 Вызывает GetCinematicSectionFrames(InCinematicSectionData, Duration, StartFrame, EndFrame, InFrame, OutFrame)
225 Объявляет — FString MasterClipName{ TEXT("") };
226 Вызывает GetMasterClipIdName(InCinematicSectionData, MasterClipName)
228 Объявляет — TSharedRef<FFCPXMLNode> ClipNode = InParentNode->CreateChildNode(TEXT("clip"));
229 Вызывает ClipNode->AddAttribute(TEXT("id"), MasterClipName)
233 Вызывает ClipNode->CreateChildNode(TEXT("masterclipid"))->SetContent(MasterClipName)
234 Вызывает ClipNode->CreateChildNode(TEXT("ismasterclip"))->SetContent(true)
235 Вызывает ClipNode->CreateChildNode(TEXT("duration"))->SetContent(Duration)
237 Если (!ConstructRateNode(ClipNode))
239   Возвращает false
242 Вызывает ClipNode->CreateChildNode(TEXT("in"))->SetContent(InFrame)
243 Вызывает ClipNode->CreateChildNode(TEXT("out"))->SetContent(OutFrame)
244 Вызывает ClipNode->CreateChildNode(TEXT("name"))->SetContent(SectionName)
245 Объявляет — TSharedRef<FFCPXMLNode> MediaNode = ClipNode->CreateChildNode(TEXT("media"));
246 Объявляет — TSharedRef<FFCPXMLNode> VideoNode = MediaNode->CreateChildNode(TEXT("video"));
247 Объявляет — TSharedRef<FFCPXMLNode> TrackNode = VideoNode->CreateChildNode(TEXT("track"));
249 Если (!ConstructVideoClipItemNode(TrackNode, InCinematicSectionData, InCinematicData, true))
251   Возвращает false
254 Если (!ConstructLoggingInfoNode(ClipNode, InCinematicSectionData->MovieSceneSection))
256   Возвращает false
259 Если (!ConstructColorInfoNode(ClipNode))
261   Возвращает false
264 Возвращает true
```

<a id="sym-1062349"></a>

## FFCPXMLExportVisitor::ConstructMasterClipNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 267 · function

```
bool FFCPXMLExportVisitor::ConstructMasterClipNode(TSharedRef<FFCPXMLNode> InParentNode,const TSharedPtr<FMovieSceneExportAudioSectionData> InAudioSectionData,const TSharedPtr<FMovieSceneExportAudioData> InAudioData)
```

AST · строки 267–340

```
269 Если (!InAudioSectionData.IsValid())
271   Возвращает false
274 Объявляет — bool bIsStereo = (InAudioSectionData->NumChannels == 2);
276 Объявляет — int32 Duration{ 0 };
277 Объявляет — int32 StartFrame{ 0 };
278 Объявляет — int32 EndFrame{ 0 };
279 Объявляет — int32 InFrame{ 0 };
280 Объявляет — int32 OutFrame{ 0 };
281 Объявляет — FString SectionName = InAudioSectionData->DisplayName;
282 Вызывает GetAudioSectionFrames(InAudioSectionData, Duration, StartFrame, EndFrame, InFrame, OutFrame)
285 Объявляет — FString MasterClipName{ TEXT("") };
286 Вызывает GetMasterClipIdName(InAudioSectionData, MasterClipName)
288 Объявляет — TSharedRef<FFCPXMLNode> ClipNode = InParentNode->CreateChildNode(TEXT("clip"));
289 Вызывает ClipNode->AddAttribute(TEXT("id"), MasterClipName)
290 Вызывает ClipNode->AddAttribute(TEXT("explodedTracks"), TEXT("true"))
294 Вызывает ClipNode->CreateChildNode(TEXT("masterclipid"))->SetContent(MasterClipName)
295 Вызывает ClipNode->CreateChildNode(TEXT("ismasterclip"))->SetContent(true)
296 Вызывает ClipNode->CreateChildNode(TEXT("duration"))->SetContent(Duration)
298 Если (!ConstructRateNode(ClipNode))
300   Возвращает false
303 Вызывает ClipNode->CreateChildNode(TEXT("in"))->SetContent(InFrame)
304 Вызывает ClipNode->CreateChildNode(TEXT("out"))->SetContent(OutFrame)
305 Вызывает ClipNode->CreateChildNode(TEXT("name"))->SetContent(SectionName)
306 Объявляет — TSharedRef<FFCPXMLNode> MediaNode = ClipNode->CreateChildNode(TEXT("media"));
307 Объявляет — TSharedRef<FFCPXMLNode> AudioNode = MediaNode->CreateChildNode(TEXT("audio"));
308 Объявляет — TSharedRef<FFCPXMLNode> TrackNode = AudioNode->CreateChildNode(TEXT("track"));
310 Объявляет — FString ClipItemIdName1{ TEXT("") };
311 Объявляет — FString ClipItemIdName2{ TEXT("") };
312 Вызывает GetNextClipItemIdName(ClipItemIdName1)
313 Если (bIsStereo)
315   Вызывает GetNextClipItemIdName(ClipItemIdName2)
317 Если (!ConstructAudioClipItemNode(TrackNode, InAudioSectionData, InAudioData, 1, true, ClipItemIdName1, ClipItemIdName2, 1, 1, 1, 2))
319   Возвращает false
323 Если (bIsStereo)
325   Записывает в TrackNode значение AudioNode->CreateChildNode(TEXT("track"))
327   Если (!ConstructAudioClipItemNode(TrackNode, InAudioSectionData, InAudioData, 2, true, ClipItemIdName1, ClipItemIdName2, 1, 1, 1, 2))
329     Возвращает false
333 Если (!ConstructLoggingInfoNode(ClipNode, InAudioSectionData))
335   Возвращает false
339 Возвращает true
```

<a id="sym-1062350"></a>

## FFCPXMLExportVisitor::ConstructLoggingInfoNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 344 · function

```
bool FFCPXMLExportVisitor::ConstructLoggingInfoNode(TSharedRef<FFCPXMLNode> InParentNode,const UMovieSceneSection * InMovieSceneSection)
```

AST · строки 344–374

```
346 Если (!IsValid(InMovieSceneSection))
348   Возвращает false
351 Объявляет — TSharedRef<FFCPXMLNode> LoggingInfoNode = InParentNode->CreateChildNode(TEXT("logginginfo"));
352 Вызывает ConstructLoggingInfoElements(LoggingInfoNode, InMovieSceneSection)
354 Объявляет — TSharedPtr<FFCPXMLNode> LogNoteNode = LoggingInfoNode->GetChildNode(TEXT("lognote"), ENodeInherit::NoInherit, ENodeReference::NoReferences);
355 Если (!LogNoteNode.IsValid())
357   Записывает в LogNoteNode значение LoggingInfoNode->CreateChildNode(TEXT("lognote"))
360 Объявляет — FString Metadata{ TEXT("") };
361 Объявляет — const UMovieSceneCinematicShotSection* ShotSection = Cast<UMovieSceneCinematicShotSection>(InMovieSceneSection);
362 Если (ShotSection == nullptr)
364   Возвращает false
367 Если (!CreateCinematicSectionMetadata(ShotSection, Metadata))
369   Возвращает false
371 Вызывает LogNoteNode->SetContent(Metadata)
373 Возвращает true
```

<a id="sym-1062351"></a>

## FFCPXMLExportVisitor::ConstructLoggingInfoNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 377 · function

```
bool FFCPXMLExportVisitor::ConstructLoggingInfoNode(TSharedRef<FFCPXMLNode> InParentNode,const TSharedPtr<FMovieSceneExportAudioSectionData> InSectionData)
```

AST · строки 377–437

```
379 Если (!ExportData->MovieSceneData.IsValid() || !InSectionData.IsValid() || InSectionData->MovieSceneSection == nullptr)
381   Возвращает false
383 Объявляет — const UMovieSceneAudioSection* AudioSection = Cast<UMovieSceneAudioSection>(InSectionData->MovieSceneSection);
384 Если (AudioSection == nullptr)
386   Возвращает false
388 Объявляет — USoundBase *Sound = AudioSection->GetSound();
389 Если (Sound == nullptr)
392   Возвращает true
394 Объявляет — USoundWave* SoundWave = Cast<USoundWave>(Sound);
395 Если (SoundWave == nullptr)
398   Возвращает true
401 Объявляет — TSharedRef<FFCPXMLNode> LoggingInfoNode = InParentNode->CreateChildNode(TEXT("logginginfo"));
402 Вызывает ConstructLoggingInfoElements(LoggingInfoNode, InSectionData->MovieSceneSection)
404 Объявляет — TSharedPtr<FFCPXMLNode> LogNoteNode = LoggingInfoNode->GetChildNode(TEXT("lognote"), ENodeInherit::NoInherit, ENodeReference::NoReferences);
405 Если (!LogNoteNode.IsValid())
407   Записывает в LogNoteNode значение LoggingInfoNode->CreateChildNode(TEXT("lognote"))
410 Объявляет — TArray <TSharedPtr<FMovieSceneExportAudioSectionData> > AudioSectionsData;
411 Вызывает ExportData->FindAudioSections(SoundWave->GetPathName(), AudioSectionsData)
413 Объявляет — TArray< const UMovieSceneAudioSection*> AudioSections;
414 Перебор — for (TSharedPtr<FMovieSceneExportAudioSectionData> AudioSectionData : AudioSectionsData)
416   Если (AudioSectionData.IsValid() && AudioSectionData->MovieSceneSection != nullptr)
418     Объявляет — const UMovieSceneAudioSection* Section = Cast<UMovieSceneAudioSection>(AudioSectionData->MovieSceneSection);
419     Если (Section != nullptr && Section->GetSound() != nullptr)
421       Если (Section->GetSound()->GetPathName() == SoundWave->GetPathName())
423         Вызывает AudioSections.Add(Section)
429 Объявляет — FString Metadata{ TEXT("") };
430 Если (!CreateSoundWaveMetadata(SoundWave, AudioSections, Metadata))
432   Возвращает false
434 Вызывает LogNoteNode->SetContent(Metadata)
436 Возвращает true
```

<a id="sym-1062352"></a>

## FFCPXMLExportVisitor::ConstructLoggingInfoElements

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 440 · function

```
void FFCPXMLExportVisitor::ConstructLoggingInfoElements(TSharedRef<FFCPXMLNode> InLoggingInfoNode,const UObject * InObject)
```

AST · строки 440–458

```
442 Объявляет — TSharedRef<FFCPXMLNode> DescriptionNode = InLoggingInfoNode->CreateChildNode(TEXT("description"));
443 Объявляет — TSharedRef<FFCPXMLNode> SceneNode = InLoggingInfoNode->CreateChildNode(TEXT("scene"));
444 Объявляет — TSharedRef<FFCPXMLNode> ShotTakeNode = InLoggingInfoNode->CreateChildNode(TEXT("shottake"));
445 Объявляет — TSharedRef<FFCPXMLNode> GoodNode = InLoggingInfoNode->CreateChildNode(TEXT("good"));
446 Объявляет — TSharedRef<FFCPXMLNode> OriginalVideoNode = InLoggingInfoNode->CreateChildNode(TEXT("originalvideofilename"));
447 Объявляет — TSharedRef<FFCPXMLNode> OriginalAudioNode = InLoggingInfoNode->CreateChildNode(TEXT("originalaudiofilename"));
449 Если (InObject != nullptr)
451   Вызывает SetLoggingInfoElementValue(DescriptionNode, InObject, TEXT("description"))
452   Вызывает SetLoggingInfoElementValue(SceneNode, InObject, TEXT("scene"))
453   Вызывает SetLoggingInfoElementValue(ShotTakeNode, InObject, TEXT("shottake"))
454   Вызывает SetLoggingInfoElementValue(GoodNode, InObject, TEXT("good"))
455   Вызывает SetLoggingInfoElementValue(OriginalVideoNode, InObject, TEXT("originalvideofilename"))
456   Вызывает SetLoggingInfoElementValue(OriginalAudioNode, InObject, TEXT("originalaudiofilename"))
```

<a id="sym-1062353"></a>

## FFCPXMLExportVisitor::SetLoggingInfoElementValue

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 461 · function

```
void FFCPXMLExportVisitor::SetLoggingInfoElementValue(TSharedPtr<FFCPXMLNode> InNode,const UObject * InObject,const FString & InElement)
```

AST · строки 461–476

```
463 Если (InNode.IsValid() && InObject != nullptr)
465   Объявляет — UPackage* Package = InObject->GetOutermost();
466   Вызывает check(Package)
468   Объявляет — FMetaData& MetaData = Package->GetMetaData();
470   Если (MetaData.HasValue(InObject, *InElement))
472     Объявляет — FString Value = MetaData.GetValue(InObject, *InElement);
473     Вызывает InNode->SetContent(Value)
```

<a id="sym-1062354"></a>

## FFCPXMLExportVisitor::ConstructColorInfoNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 479 · function

```
bool FFCPXMLExportVisitor::ConstructColorInfoNode(TSharedRef<FFCPXMLNode> InParentNode)
```

AST · строки 479–489

```
481 Объявляет — TSharedPtr<FFCPXMLNode> ColorInfoNode = InParentNode->CreateChildNode(TEXT("colorinfo"));
482 Вызывает ColorInfoNode->CreateChildNode(TEXT("lut"))
483 Вызывает ColorInfoNode->CreateChildNode(TEXT("lut1"))
484 Вызывает ColorInfoNode->CreateChildNode(TEXT("asc_sop"))
485 Вызывает ColorInfoNode->CreateChildNode(TEXT("asc_sat"))
486 Вызывает ColorInfoNode->CreateChildNode(TEXT("lut2"))
488 Возвращает true
```

<a id="sym-1062355"></a>

## FFCPXMLExportVisitor::ConstructSequenceNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 491 · function

```
bool FFCPXMLExportVisitor::ConstructSequenceNode(TSharedRef<FFCPXMLNode> InParentNode)
```

AST · строки 491–533

```
493 Если (!ExportData->IsExportDataValid() || !ExportData->MovieSceneData.IsValid())
495   Возвращает false
498 Объявляет — TSharedRef<FFCPXMLNode> SequenceNode = InParentNode->CreateChildNode("sequence");
501 Вызывает SequenceNode->AddAttribute(TEXT("id"), FString::Printf(TEXT("sequence-%d"), ++SequenceId))
504 Объявляет — TSharedRef<FFCPXMLNode> DurationNode = SequenceNode->CreateChildNode(TEXT("duration"));
505 Вызывает DurationNode->SetContent(ExportData->MovieSceneData->Duration)
507 Если (!ConstructRateNode(SequenceNode))
509   Возвращает false
512 Объявляет — TSharedRef<FFCPXMLNode> NameNode = SequenceNode->CreateChildNode(TEXT("name"));
513 Вызывает NameNode->SetContent(ExportData->MovieSceneData->Name)
515 Объявляет — TSharedRef<FFCPXMLNode> MediaNode = SequenceNode->CreateChildNode(TEXT("media"));
517 Если (!ConstructVideoNode(MediaNode))
519   Возвращает false
522 Если (!ConstructAudioNode(MediaNode))
524   Возвращает false
527 Если (!ConstructTimecodeNode(SequenceNode))
529   Возвращает false
532 Возвращает true
```

<a id="sym-1062356"></a>

## FFCPXMLExportVisitor::ConstructVideoNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 535 · function

```
bool FFCPXMLExportVisitor::ConstructVideoNode(TSharedRef<FFCPXMLNode> InParentNode)
```

AST · строки 535–567

```
537 Если (!ExportData->IsExportDataValid() || !ExportData->MovieSceneData.IsValid() || !ExportData->MovieSceneData->CinematicData.IsValid())
539   Возвращает false
542 Объявляет — TSharedPtr<FMovieSceneExportCinematicData> CinematicData = ExportData->MovieSceneData->CinematicData;
543 Если (!CinematicData.IsValid())
545   Возвращает false
548 Объявляет — TSharedRef<FFCPXMLNode> VideoNode = InParentNode->CreateChildNode(TEXT("video"));
550 Объявляет — TSharedRef<FFCPXMLNode> FormatNode = VideoNode->CreateChildNode(TEXT("format"));
552 Если (!ConstructVideoSampleCharacteristicsNode(FormatNode, ExportData->GetResX(), ExportData->GetResY()))
554   Возвращает false
558 Цикл — for (int32 RowIndex = CinematicData->CinematicTracks.Num()-1; RowIndex >= 0; --RowIndex)
560   Если (!ConstructVideoTrackNode(VideoNode, CinematicData->CinematicTracks[RowIndex], CinematicData))
562     Возвращает false
566 Возвращает true
```

<a id="sym-1062357"></a>

## FFCPXMLExportVisitor::ConstructAudioNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 569 · function

```
bool FFCPXMLExportVisitor::ConstructAudioNode(TSharedRef<FFCPXMLNode> InParentNode)
```

AST · строки 569–638

```
571 Если (!ExportData->IsExportDataValid())
573   Возвращает false
576 Объявляет — TSharedRef<FFCPXMLNode> AudioNode = InParentNode->CreateChildNode(TEXT("audio"));
578 Объявляет — int32 NumChannels = 1;
579 Перебор — for (TSharedPtr<FMovieSceneExportAudioData> AudioData : ExportData->MovieSceneData->AudioData)
581   Если (HasStereoAudioSections(AudioData->AudioSections))
583     Записывает в NumChannels значение 2
584     Выходит из ближайшего цикла или switch — break;
587 Вызывает AudioNode->CreateChildNode(TEXT("numOutputChannels"))->SetContent(NumChannels)
589 Объявляет — TSharedRef<FFCPXMLNode> FormatNode = AudioNode->CreateChildNode(TEXT("format"));
591 Если (!ConstructAudioSampleCharacteristicsNode(FormatNode, ExportData->GetDefaultAudioDepth(), ExportData->GetDefaultAudioSampleRate()))
593   Возвращает false
596 Объявляет — int32 Downmix = 0;
597 Объявляет — TSharedRef<FFCPXMLNode> OutputsNode = AudioNode->CreateChildNode(TEXT("outputs"));
599 Объявляет — TSharedRef<FFCPXMLNode> GroupNode = OutputsNode->CreateChildNode(TEXT("group"));
600 Вызывает GroupNode->CreateChildNode(TEXT("index"))->SetContent(1)
601 Вызывает GroupNode->CreateChildNode(TEXT("numchannels"))->SetContent(1)
602 Вызывает GroupNode->CreateChildNode(TEXT("downmix"))->SetContent(Downmix)
603 Объявляет — TSharedRef<FFCPXMLNode> ChannelNode = GroupNode->CreateChildNode(TEXT("channel"));
604 Вызывает ChannelNode->CreateChildNode(TEXT("index"))->SetContent(1)
606 Если (NumChannels == 2)
608   Записывает в GroupNode значение OutputsNode->CreateChildNode(TEXT("group"))
609   Вызывает GroupNode->CreateChildNode(TEXT("index"))->SetContent(2)
610   Вызывает GroupNode->CreateChildNode(TEXT("numchannels"))->SetContent(1)
611   Вызывает GroupNode->CreateChildNode(TEXT("downmix"))->SetContent(Downmix)
612   Записывает в ChannelNode значение GroupNode->CreateChildNode(TEXT("channel"))
613   Вызывает ChannelNode->CreateChildNode(TEXT("index"))->SetContent(2)
616 Объявляет — uint32 TrackIndex = 1;
619 Цикл — for (int32 RowIndex = ExportData->MovieSceneData->AudioData.Num() - 1; RowIndex >= 0; --RowIndex)
621   Если (!ExportData->MovieSceneData->AudioData[RowIndex].IsValid())
623     Возвращает false
626   Перебор — for (TSharedPtr<FMovieSceneExportAudioTrackData> AudioTrack : ExportData->MovieSceneData->AudioData[RowIndex]->AudioTracks)
628     Объявляет — uint32 OutNumTracks{ 0 };
629     Если (!ConstructAudioTrackNode(AudioNode, AudioTrack, ExportData->MovieSceneData->AudioData[RowIndex], TrackIndex, OutNumTracks))
631       Возвращает false
633     Обновляет TrackIndex операцией += с OutNumTracks
637 Возвращает true
```

<a id="sym-1062358"></a>

## FFCPXMLExportVisitor::ConstructVideoTrackNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 640 · function

```
bool FFCPXMLExportVisitor::ConstructVideoTrackNode(TSharedRef<FFCPXMLNode> InParentNode,const TSharedPtr<FMovieSceneExportCinematicTrackData> InCinematicTrackData,const TSharedPtr<FMovieSceneExportCinematicData> InCinematicData)
```

AST · строки 640–670

```
642 Если (!ExportData->IsExportDataValid() || !InCinematicTrackData.IsValid())
644   Возвращает false
647 Объявляет — TSharedRef<FFCPXMLNode> TrackNode = InParentNode->CreateChildNode(TEXT("track"));
649 Перебор — for (TSharedPtr<FMovieSceneExportCinematicSectionData> CinematicSection : InCinematicTrackData->CinematicSections)
652   Если (!CinematicSection.IsValid() || !CinematicSection->bEnabled)
654     Переходит к следующей итерации — continue;
657   Если (!ConstructVideoClipItemNode(TrackNode, CinematicSection, InCinematicData, false))
659     Возвращает false
663 Объявляет — TSharedRef<FFCPXMLNode> EnabledNode = TrackNode->CreateChildNode(TEXT("enabled"));
664 Вызывает EnabledNode->SetContent(true)
666 Объявляет — TSharedRef<FFCPXMLNode> LockedNode = TrackNode->CreateChildNode(TEXT("locked"));
667 Вызывает LockedNode->SetContent(false)
669 Возвращает true
```

<a id="sym-1062359"></a>

## FFCPXMLExportVisitor::HasStereoAudioSections

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 672 · function

```
bool FFCPXMLExportVisitor::HasStereoAudioSections(const TArray<TSharedPtr<FMovieSceneExportAudioSectionData>> & InAudioSections) const
```

AST · строки 672–682

```
674 Перебор — for (TSharedPtr<FMovieSceneExportAudioSectionData> AudioSection : InAudioSections)
676   Если (AudioSection.IsValid() && AudioSection->NumChannels == 2)
678     Возвращает true
681 Возвращает false
```

<a id="sym-1062360"></a>

## FFCPXMLExportVisitor::ConstructAudioTrackNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 684 · function

```
bool FFCPXMLExportVisitor::ConstructAudioTrackNode(TSharedRef<FFCPXMLNode> InParentNode,const TSharedPtr<FMovieSceneExportAudioTrackData> InAudioTrackData,const TSharedPtr<FMovieSceneExportAudioData> InAudioData,uint32 InTrackIndex,uint32 OutNumTracks)
```

AST · строки 684–821

```
686 Если (!ExportData->IsExportDataValid() || !InAudioTrackData.IsValid())
688   Возвращает false
691 Объявляет — bool bTrackHasStereoClips = HasStereoAudioSections(InAudioTrackData->AudioSections);
692 Объявляет — int32 TrackIndex1{ 0 };
693 Объявляет — int32 TrackIndex2{ 0 };
695 Если (bTrackHasStereoClips)
697   Записывает в OutNumTracks значение 2
698   Записывает в TrackIndex1 значение InTrackIndex
699   Записывает в TrackIndex2 значение InTrackIndex + 1
701 Иначе
703   Записывает в OutNumTracks значение 1
704   Записывает в TrackIndex1 значение InTrackIndex
705   Записывает в TrackIndex2 значение InTrackIndex
709 Объявляет — FString ClipItemIdName{ TEXT("") };
710 Объявляет — TArray<FString> ClipItem1;
711 Объявляет — TArray<FString> ClipItem2;
712 Объявляет — TArray<int32> ClipIndex1;
713 Объявляет — TArray<int32> ClipIndex2;
715 Объявляет — int32 Index = 0;
716 Перебор — for (TSharedPtr<FMovieSceneExportAudioSectionData> AudioSection : InAudioTrackData->AudioSections)
718   Если (AudioSection->NumChannels < 1)
720     Вызывает ExportContext->AddMessage(EMessageSeverity::Warning, FText::Format(LOCTEXT("FCPXMLAudioChannelsInvalidWarning", "FCP XML export only supports mono or stereo audio. Skipping audio section '{0}' which an invalid number of channels: '{1}'."), FText::FromString(AudioSection->DisplayName), FText::FromString(FString::FromInt(AudioSection->NumChannels))))
725     Переходит к следующей итерации — continue;
727   Иначе
727     Если (AudioSection->NumChannels > 2)
729       Вызывает ExportContext->AddMessage(EMessageSeverity::Warning, FText::Format(LOCTEXT("FCPXMLAudioChannelsUnsupportedWarning", "FCP XML export only supports mono or stereo audio. Skipping audio section '{0}' which has '{1}' channels."), FText::FromString(AudioSection->DisplayName), FText::FromString(FString::FromInt(AudioSection->NumChannels))))
734       Переходит к следующей итерации — continue;
737   Вызывает GetNextClipItemIdName(ClipItemIdName)
738   Вызывает ClipItem1.Add(ClipItemIdName)
739   Вызывает ClipIndex1.Add(++Index)
742 Записывает в Index значение 0
743 Перебор — for (TSharedPtr<FMovieSceneExportAudioSectionData> AudioSection : InAudioTrackData->AudioSections)
745   Если (AudioSection->NumChannels == 1)
747     Вызывает ClipItem2.Add(FString(TEXT("")))
748     Вызывает ClipIndex2.Add(-1)
750   Иначе
750     Если (AudioSection->NumChannels == 2)
752       Вызывает GetNextClipItemIdName(ClipItemIdName)
753       Вызывает ClipItem2.Add(ClipItemIdName)
754       Вызывает ClipIndex2.Add(++Index)
759 Объявляет — TSharedRef<FFCPXMLNode> TrackNode = InParentNode->CreateChildNode(TEXT("track"));
760 Вызывает TrackNode->AddAttribute(TEXT("currentExplodedTrackIndex"), TEXT("0"))
761 Вызывает TrackNode->AddAttribute(TEXT("totalExplodedTrackCount"), bTrackHasStereoClips ? TEXT("2") : TEXT("1"))
762 Вызывает TrackNode->AddAttribute(TEXT("premiereTrackType"), bTrackHasStereoClips ? TEXT("Stereo") : TEXT("Mono"))
764 Записывает в Index значение 0
765 Перебор — for (TSharedPtr<FMovieSceneExportAudioSectionData> AudioSection : InAudioTrackData->AudioSections)
767   Если (AudioSection->NumChannels < 1 || AudioSection->NumChannels > 2)
769     Переходит к следующей итерации — continue;
772   Если (!ConstructAudioClipItemNode(TrackNode, AudioSection, InAudioData, 1, false, ClipItem1[Index], ClipItem2[Index], ClipIndex1[Index], ClipIndex2[Index], TrackIndex1, TrackIndex2))
774     Возвращает false
776   Операция — Index++
780 Объявляет — TSharedRef<FFCPXMLNode> EnabledNode = TrackNode->CreateChildNode(TEXT("enabled"));
781 Вызывает EnabledNode->SetContent(true)
783 Объявляет — TSharedRef<FFCPXMLNode> LockedNode = TrackNode->CreateChildNode(TEXT("locked"));
784 Вызывает LockedNode->SetContent(false)
787 Если (bTrackHasStereoClips)
789   Записывает в TrackNode значение InParentNode->CreateChildNode(TEXT("track"))
790   Вызывает TrackNode->AddAttribute(TEXT("currentExplodedTrackIndex"), TEXT("1"))
791   Вызывает TrackNode->AddAttribute(TEXT("totalExplodedTrackCount"), TEXT("2"))
792   Вызывает TrackNode->AddAttribute(TEXT("premiereTrackType"), TEXT("Stereo"))
794   Записывает в Index значение 0
795   Перебор — for (TSharedPtr<FMovieSceneExportAudioSectionData> AudioSection : InAudioTrackData->AudioSections)
797     Если (AudioSection->NumChannels < 1 || AudioSection->NumChannels > 2)
799       Переходит к следующей итерации — continue;
802     Если (AudioSection->NumChannels == 2)
804       Если (!ConstructAudioClipItemNode(TrackNode, AudioSection, InAudioData, 2, false, ClipItem1[Index], ClipItem2[Index], ClipIndex1[Index], ClipIndex2[Index], TrackIndex1, TrackIndex2))
806         Возвращает false
809     Операция — Index++
813   Записывает в EnabledNode значение TrackNode->CreateChildNode(TEXT("enabled"))
814   Вызывает EnabledNode->SetContent(true)
816   Записывает в LockedNode значение TrackNode->CreateChildNode(TEXT("locked"))
817   Вызывает LockedNode->SetContent(false)
820 Возвращает true
```

<a id="sym-1062361"></a>

## FFCPXMLExportVisitor::ConstructVideoClipItemNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 823 · function

```
bool FFCPXMLExportVisitor::ConstructVideoClipItemNode(TSharedRef<FFCPXMLNode> InParentNode,const TSharedPtr<FMovieSceneExportCinematicSectionData> InCinematicSectionData,const TSharedPtr<FMovieSceneExportCinematicData> InCinematicData,bool bInMasterClip)
```

AST · строки 823–882

```
825 Если (!ExportData->IsExportDataValid() || !InCinematicSectionData.IsValid())
827   Возвращает false
830 Объявляет — TSharedRef<FFCPXMLNode> ClipItemNode = InParentNode->CreateChildNode(TEXT("clipitem"));
832 Объявляет — int32 Duration{ 0 };
833 Объявляет — int32 In{ 0 };
834 Объявляет — int32 Out{ 0 };
835 Объявляет — int32 Start{ 0 };
836 Объявляет — int32 End{ 0 };
837 Вызывает GetCinematicSectionFrames(InCinematicSectionData, Duration, Start, End, In, Out)
839 Объявляет — FString MasterClipIdName = TEXT("");
840 Вызывает GetMasterClipIdName(InCinematicSectionData, MasterClipIdName)
842 Объявляет — FString ClipItemIdName{ TEXT("") };
843 Вызывает GetNextClipItemIdName(ClipItemIdName)
846 Вызывает ClipItemNode->AddAttribute(TEXT("id"), ClipItemIdName)
849 Вызывает ClipItemNode->CreateChildNode(TEXT("masterclipid"))->SetContent(MasterClipIdName)
850 Вызывает ClipItemNode->CreateChildNode(TEXT("ismasterclip"))->SetContent(bInMasterClip)
851 Вызывает ClipItemNode->CreateChildNode(TEXT("name"))->SetContent(InCinematicSectionData->DisplayName)
852 Вызывает ClipItemNode->CreateChildNode(TEXT("enabled"))->SetContent(true)
853 Вызывает ClipItemNode->CreateChildNode(TEXT("duration"))->SetContent(Duration)
855 Если (!ConstructRateNode(ClipItemNode))
857   Возвращает false
860 Если (!bInMasterClip)
862   Вызывает ClipItemNode->CreateChildNode(TEXT("start"))->SetContent(Start)
863   Вызывает ClipItemNode->CreateChildNode(TEXT("end"))->SetContent(End)
866 Вызывает ClipItemNode->CreateChildNode(TEXT("in"))->SetContent(In)
867 Вызывает ClipItemNode->CreateChildNode(TEXT("out"))->SetContent(Out)
869 Если (bInMasterClip)
871   Вызывает ClipItemNode->CreateChildNode(TEXT("anamorphic"))->SetContent(false)
872   Вызывает ClipItemNode->CreateChildNode(TEXT("pixelaspectratio"))->SetContent(FString(TEXT("square")))
873   Вызывает ClipItemNode->CreateChildNode(TEXT("fielddominance"))->SetContent(FString(TEXT("lower")))
876 Если (!ConstructVideoFileNode(ClipItemNode, InCinematicSectionData, Duration, bInMasterClip))
878   Возвращает false
881 Возвращает true
```

<a id="sym-1062362"></a>

## FFCPXMLExportVisitor::ConstructAudioClipItemNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 884 · function

```
bool FFCPXMLExportVisitor::ConstructAudioClipItemNode(TSharedRef<FFCPXMLNode> InParentNode,const TSharedPtr<FMovieSceneExportAudioSectionData> InAudioSectionData,const TSharedPtr<FMovieSceneExportAudioData> InAudioData,int32 InChannel,bool bInMasterClip,const FString & InClipItemIdName1,const FString & InClipItemIdName2,int32 InClipIndex1,int32 InClipIndex2,int32 InTrackIndex1,int32 InTrackIndex2)
```

AST · строки 884–965

```
888 Если (!ExportData->IsExportDataValid() || !InAudioSectionData.IsValid())
890   Возвращает false
893 Объявляет — bool bIsStereo = (InAudioSectionData->NumChannels == 2);
895 Объявляет — int32 Duration{ 0 };
896 Объявляет — int32 In{ 0 };
897 Объявляет — int32 Out{ 0 };
898 Объявляет — int32 Start{ 0 };
899 Объявляет — int32 End{ 0 };
900 Вызывает GetAudioSectionFrames(InAudioSectionData, Duration, Start, End, In, Out)
902 Объявляет — FString MasterClipIdName;
903 Вызывает GetMasterClipIdName(InAudioSectionData, MasterClipIdName)
905 Объявляет — FString ClipItemIdName = (InChannel == 1 ? InClipItemIdName1 : InClipItemIdName2);
907 Объявляет — TSharedRef<FFCPXMLNode> ClipItemNode = InParentNode->CreateChildNode(TEXT("clipitem"));
908 Вызывает ClipItemNode->AddAttribute(TEXT("id"), ClipItemIdName)
909 Если (!bInMasterClip)
911   Вызывает ClipItemNode->AddAttribute(TEXT("premiereChannelType"), InAudioSectionData->NumChannels == 2 ? TEXT("stereo") : TEXT("mono"))
915 Вызывает ClipItemNode->CreateChildNode(TEXT("masterclipid"))->SetContent(MasterClipIdName)
916 Вызывает ClipItemNode->CreateChildNode(TEXT("name"))->SetContent(InAudioSectionData->DisplayName)
918 Если (!bInMasterClip)
920   Вызывает ClipItemNode->CreateChildNode(TEXT("enabled"))->SetContent(true)
921   Вызывает ClipItemNode->CreateChildNode(TEXT("duration"))->SetContent(Duration)
924 Если (!ConstructRateNode(ClipItemNode))
926   Возвращает false
929 Если (!bInMasterClip)
931   Вызывает ClipItemNode->CreateChildNode(TEXT("start"))->SetContent(Start)
932   Вызывает ClipItemNode->CreateChildNode(TEXT("end"))->SetContent(End)
933   Вызывает ClipItemNode->CreateChildNode(TEXT("in"))->SetContent(In)
934   Вызывает ClipItemNode->CreateChildNode(TEXT("out"))->SetContent(Out)
937 Если (!ConstructAudioFileNode(ClipItemNode, InAudioSectionData, InChannel))
939   Возвращает false
942 Объявляет — TSharedRef<FFCPXMLNode> SourceTrackNode = ClipItemNode->CreateChildNode(TEXT("sourcetrack"));
943 Вызывает SourceTrackNode->CreateChildNode(TEXT("mediatype"))->SetContent(FString(TEXT("audio")))
944 Вызывает SourceTrackNode->CreateChildNode(TEXT("trackindex"))->SetContent(InChannel)
947 Если (bIsStereo)
949   Объявляет — TSharedRef<FFCPXMLNode> LinkNode = ClipItemNode->CreateChildNode(TEXT("link"));
950   Вызывает LinkNode->CreateChildNode(TEXT("linkclipref"))->SetContent(InClipItemIdName1)
951   Вызывает LinkNode->CreateChildNode(TEXT("mediatype"))->SetContent(FString(TEXT("audio")))
952   Вызывает LinkNode->CreateChildNode(TEXT("trackindex"))->SetContent(InTrackIndex1)
953   Вызывает LinkNode->CreateChildNode(TEXT("clipindex"))->SetContent(InClipIndex1)
954   Вызывает LinkNode->CreateChildNode(TEXT("groupindex"))->SetContent(1)
956   Записывает в LinkNode значение ClipItemNode->CreateChildNode(TEXT("link"))
957   Вызывает LinkNode->CreateChildNode(TEXT("linkclipref"))->SetContent(InClipItemIdName2)
958   Вызывает LinkNode->CreateChildNode(TEXT("mediatype"))->SetContent(FString(TEXT("audio")))
959   Вызывает LinkNode->CreateChildNode(TEXT("trackindex"))->SetContent(InTrackIndex2)
960   Вызывает LinkNode->CreateChildNode(TEXT("clipindex"))->SetContent(InClipIndex1)
961   Вызывает LinkNode->CreateChildNode(TEXT("groupindex"))->SetContent(1)
964 Возвращает true
```

<a id="sym-1062363"></a>

## FFCPXMLExportVisitor::ConstructVideoFileNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 967 · function

```
bool FFCPXMLExportVisitor::ConstructVideoFileNode(TSharedRef<FFCPXMLNode> InParentNode,const TSharedPtr<FMovieSceneExportCinematicSectionData> InCinematicSectionData,int32 Duration,bool bInMasterClip)
```

AST · строки 967–1018

```
969 Если (!ExportData->IsExportDataValid() || !InCinematicSectionData.IsValid())
971   Возвращает false
974 Объявляет — FString FileIdName{ TEXT("") };
975 Объявляет — bool bFileExists = false;
976 Вызывает GetFileIdName(InCinematicSectionData, FileIdName, bFileExists)
979 Объявляет — TSharedRef<FFCPXMLNode> FileNode = InParentNode->CreateChildNode(TEXT("file"));
980 Вызывает FileNode->AddAttribute(TEXT("id"), FileIdName)
982 Если (!bFileExists)
984   Объявляет — FString FilePath = InCinematicSectionData->SourceFilePath.IsEmpty() ? SaveFilePath : InCinematicSectionData->SourceFilePath;
985   Объявляет — FString FilePathName = SaveFilePath + TEXT("/") + InCinematicSectionData->SourceFilename;
986   Объявляет — FString FilePathUrl = FString(TEXT("file://localhost/")) + FilePathName.Replace(TEXT(" "), TEXT("%20")).Replace(TEXT(":"), TEXT("%3a"));
989   Объявляет — TSharedRef<FFCPXMLNode> NameNode = FileNode->CreateChildNode(TEXT("name"));
990   Вызывает NameNode->SetContent(InCinematicSectionData->SourceFilename)
992   Объявляет — TSharedRef<FFCPXMLNode> PathUrlNode = FileNode->CreateChildNode(TEXT("pathurl"));
993   Вызывает PathUrlNode->SetContent(FilePathUrl)
995   Если (!ConstructRateNode(FileNode))
997     Возвращает false
1000   Объявляет — TSharedRef<FFCPXMLNode> DurationNode = FileNode->CreateChildNode(TEXT("duration"));
1001   Вызывает DurationNode->SetContent(static_cast<int32>(Duration))
1003   Если (!ConstructTimecodeNode(FileNode))
1005     Возвращает false
1008   Объявляет — TSharedRef<FFCPXMLNode> MediaNode = FileNode->CreateChildNode(TEXT("media"));
1009   Объявляет — TSharedRef<FFCPXMLNode> VideoNode = MediaNode->CreateChildNode(TEXT("video"));
1011   Если (!ConstructVideoSampleCharacteristicsNode(VideoNode, ExportData->GetResX(), ExportData->GetResY()))
1013     Возвращает false
1017 Возвращает true
```

<a id="sym-1062364"></a>

## FFCPXMLExportVisitor::ConstructAudioFileNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 1020 · function

```
bool FFCPXMLExportVisitor::ConstructAudioFileNode(TSharedRef<FFCPXMLNode> InParentNode,const TSharedPtr<FMovieSceneExportAudioSectionData> InAudioSectionData,int32 InChannel)
```

AST · строки 1020–1095

```
1022 Объявляет — FString FileIdName{ TEXT("") };
1023 Объявляет — bool bFileExists = false;
1024 Вызывает GetFileIdName(InAudioSectionData, FileIdName, bFileExists)
1026 Объявляет — int32 Duration{ 0 };
1027 Объявляет — int32 In{ 0 };
1028 Объявляет — int32 Out{ 0 };
1029 Объявляет — int32 Start{ 0 };
1030 Объявляет — int32 End{ 0 };
1031 Вызывает GetAudioSectionFrames(InAudioSectionData, Duration, Start, End, In, Out)
1034 Объявляет — TSharedRef<FFCPXMLNode> FileNode = InParentNode->CreateChildNode(TEXT("file"));
1035 Вызывает FileNode->AddAttribute(TEXT("id"), FileIdName)
1038 Если (!bFileExists)
1041   Объявляет — FString FilePathName = InAudioSectionData->SourceFilePath + TEXT("/") + InAudioSectionData->SourceFilename;
1042   Объявляет — FString FilePathUrl = FString(TEXT("file://localhost/")) + FilePathName.Replace(TEXT(" "), TEXT("%20")).Replace(TEXT(":"), TEXT("%3a"));
1045   Объявляет — TSharedRef<FFCPXMLNode> NameNode = FileNode->CreateChildNode(TEXT("name"));
1046   Вызывает NameNode->SetContent(InAudioSectionData->SourceFilename)
1048   Объявляет — TSharedRef<FFCPXMLNode> PathUrlNode = FileNode->CreateChildNode(TEXT("pathurl"));
1049   Вызывает PathUrlNode->SetContent(FilePathUrl)
1051   Если (!ConstructRateNode(FileNode))
1053     Возвращает false
1056   Если (!ConstructTimecodeNode(FileNode))
1058     Возвращает false
1061   Вызывает FileNode->CreateChildNode(TEXT("duration"))->SetContent(static_cast<int32>(Duration))
1063   Объявляет — TSharedRef<FFCPXMLNode> MediaNode = FileNode->CreateChildNode(TEXT("media"));
1064   Объявляет — TSharedRef<FFCPXMLNode> AudioNode = MediaNode->CreateChildNode(TEXT("audio"));
1066   Если (!ConstructAudioSampleCharacteristicsNode(AudioNode, InAudioSectionData->Depth, InAudioSectionData->SampleRate))
1068     Возвращает false
1070   Вызывает AudioNode->CreateChildNode(TEXT("channelcount"))->SetContent(1)
1072   Если (InAudioSectionData->NumChannels == 2)
1074     Вызывает AudioNode->CreateChildNode(TEXT("layout"))->SetContent(TEXT("stereo"))
1075     Объявляет — TSharedRef<FFCPXMLNode> AudioChannelNode = AudioNode->CreateChildNode(TEXT("audiochannel"));
1076     Вызывает AudioChannelNode->CreateChildNode(TEXT("sourcechannel"))->SetContent(1)
1077     Вызывает AudioChannelNode->CreateChildNode(TEXT("channellabel"))->SetContent(FString(TEXT("left")))
1080     Записывает в AudioNode значение MediaNode->CreateChildNode(TEXT("audio"))
1081     Если (!ConstructAudioSampleCharacteristicsNode(AudioNode, InAudioSectionData->Depth, InAudioSectionData->SampleRate))
1083       Возвращает false
1085     Вызывает AudioNode->CreateChildNode(TEXT("channelcount"))->SetContent(1)
1086     Вызывает AudioNode->CreateChildNode(TEXT("layout"))->SetContent(TEXT("stereo"))
1088     Записывает в AudioChannelNode значение AudioNode->CreateChildNode(TEXT("audiochannel"))
1089     Вызывает AudioChannelNode->CreateChildNode(TEXT("sourcechannel"))->SetContent(2)
1090     Вызывает AudioChannelNode->CreateChildNode(TEXT("channellabel"))->SetContent(FString(TEXT("right")))
1094 Возвращает true
```

<a id="sym-1062365"></a>

## FFCPXMLExportVisitor::ConstructVideoSampleCharacteristicsNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 1097 · function

```
bool FFCPXMLExportVisitor::ConstructVideoSampleCharacteristicsNode(TSharedRef<FFCPXMLNode> InParentNode,int InWidth,int InHeight)
```

AST · строки 1097–1113

```
1099 Объявляет — TSharedRef<FFCPXMLNode> SampleCharacteristicsNode = InParentNode->CreateChildNode(TEXT("samplecharacteristics"));
1101 Если (!ConstructRateNode(SampleCharacteristicsNode))
1103   Возвращает false
1106 Вызывает SampleCharacteristicsNode->CreateChildNode(TEXT("width"))->SetContent(InWidth)
1107 Вызывает SampleCharacteristicsNode->CreateChildNode(TEXT("height"))->SetContent(InHeight)
1108 Вызывает SampleCharacteristicsNode->CreateChildNode(TEXT("anamorphic"))->SetContent(false)
1109 Вызывает SampleCharacteristicsNode->CreateChildNode(TEXT("pixelaspectratio"))->SetContent(FString(TEXT("square")))
1110 Вызывает SampleCharacteristicsNode->CreateChildNode(TEXT("fielddominance"))->SetContent(FString(TEXT("lower")))
1112 Возвращает true
```

<a id="sym-1062366"></a>

## FFCPXMLExportVisitor::ConstructAudioSampleCharacteristicsNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 1115 · function

```
bool FFCPXMLExportVisitor::ConstructAudioSampleCharacteristicsNode(TSharedRef<FFCPXMLNode> InParentNode,int InDepth,int InSampleRate)
```

AST · строки 1115–1122

```
1117 Объявляет — TSharedRef<FFCPXMLNode> SampleCharacteristicsNode = InParentNode->CreateChildNode(TEXT("samplecharacteristics"));
1118 Вызывает SampleCharacteristicsNode->CreateChildNode(TEXT("depth"))->SetContent(InDepth)
1119 Вызывает SampleCharacteristicsNode->CreateChildNode(TEXT("samplerate"))->SetContent(InSampleRate)
1121 Возвращает true
```

<a id="sym-1062367"></a>

## FFCPXMLExportVisitor::ConstructRateNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 1124 · function

```
bool FFCPXMLExportVisitor::ConstructRateNode(TSharedRef<FFCPXMLNode> InParentNode)
```

AST · строки 1124–1135

```
1126 Объявляет — TSharedRef<FFCPXMLNode> RateNode = InParentNode->CreateChildNode(TEXT("rate"));
1128 Объявляет — TSharedRef<FFCPXMLNode> TimebaseNode = RateNode->CreateChildNode(TEXT("timebase"));
1129 Вызывает TimebaseNode->SetContent(static_cast<int32>(ExportData->GetNearestWholeFrameRate()))
1131 Объявляет — TSharedRef<FFCPXMLNode> NTSCNode = RateNode->CreateChildNode(TEXT("ntsc"));
1132 Вызывает NTSCNode->SetContent(ExportData->GetFrameRateIsNTSC())
1134 Возвращает true
```

<a id="sym-1062368"></a>

## FFCPXMLExportVisitor::ConstructTimecodeNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 1137 · function

```
bool FFCPXMLExportVisitor::ConstructTimecodeNode(TSharedRef<FFCPXMLNode> InParentNode)
```

AST · строки 1137–1150

```
1139 Объявляет — TSharedRef<FFCPXMLNode> TimecodeNode = InParentNode->CreateChildNode(TEXT("timecode"));
1141 Если (!ConstructRateNode(TimecodeNode))
1143   Возвращает false
1146 Вызывает TimecodeNode->CreateChildNode(TEXT("string"))->SetContent(FString(TEXT("00:00:00:00")))
1147 Вызывает TimecodeNode->CreateChildNode(TEXT("frame"))->SetContent(0)
1149 Возвращает true
```

<a id="sym-1062369"></a>

## FFCPXMLExportVisitor::GetCinematicSectionFrames

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 1154 · function

```
bool FFCPXMLExportVisitor::GetCinematicSectionFrames(const TSharedPtr<FMovieSceneExportCinematicSectionData> InCinematicSectionData,int32 & OutDuration,int32 & OutStartFrame,int32 & OutEndFrame,int32 & OutInFrame,int32 & OutOutFrame)
```

AST · строки 1154–1176

```
1156 Если (!InCinematicSectionData.IsValid() || !ExportData->MovieSceneData.IsValid())
1158   Возвращает false
1161 Объявляет — int32 HandleFrames = ExportData->GetHandleFrames();
1162 Записывает в OutStartFrame значение InCinematicSectionData->StartFrame.Value
1170 Записывает в OutEndFrame значение InCinematicSectionData->EndFrame.Value
1171 Записывает в OutDuration значение OutEndFrame - OutStartFrame
1172 Записывает в OutInFrame значение HandleFrames
1173 Записывает в OutOutFrame значение HandleFrames + OutDuration
1175 Возвращает true
```

<a id="sym-1062370"></a>

## FFCPXMLExportVisitor::GetAudioSectionFrames

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 1179 · function

```
bool FFCPXMLExportVisitor::GetAudioSectionFrames(const TSharedPtr<FMovieSceneExportAudioSectionData> InAudioSectionData,int32 & OutDuration,int32 & OutStartFrame,int32 & OutEndFrame,int32 & OutInFrame,int32 & OutOutFrame)
```

AST · строки 1179–1193

```
1181 Если (!InAudioSectionData.IsValid() || !ExportData->MovieSceneData.IsValid())
1183   Возвращает false
1186 Записывает в OutStartFrame значение InAudioSectionData->StartFrame.Value
1187 Записывает в OutEndFrame значение InAudioSectionData->EndFrame.Value
1188 Записывает в OutDuration значение OutEndFrame - OutStartFrame
1189 Записывает в OutInFrame значение 0
1190 Записывает в OutOutFrame значение OutDuration
1192 Возвращает true
```

<a id="sym-1062371"></a>

## FFCPXMLExportVisitor::HasMasterClipIdName

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 1195 · function

```
bool FFCPXMLExportVisitor::HasMasterClipIdName(const TSharedPtr<FMovieSceneExportSectionData> InSection,FString & OutName,bool & bOutMasterClipExists)
```

AST · строки 1195–1221

```
1197 Если (!InSection.IsValid())
1199   Возвращает false
1202 Объявляет — FString Key;
1203 Если (!ComposeFileKey(InSection, Key))
1205   Возвращает false
1208 Если (MasterClipIdMap.Num() > 0)
1210   Объявляет — uint32 *FoundId = MasterClipIdMap.Find(Key);
1211   Если (FoundId != nullptr)
1213     Записывает в OutName значение FString::Printf(TEXT("masterclip-%d"), *FoundId)
1214     Записывает в bOutMasterClipExists значение true
1215     Возвращает true
1219 Записывает в bOutMasterClipExists значение false
1220 Возвращает true
```

<a id="sym-1062372"></a>

## FFCPXMLExportVisitor::GetMasterClipIdName

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 1223 · function

```
bool FFCPXMLExportVisitor::GetMasterClipIdName(const TSharedPtr<FMovieSceneExportSectionData> InSection,FString & OutName)
```

AST · строки 1223–1249

```
1225 Если (!InSection.IsValid())
1227   Возвращает false
1230 Объявляет — bool bMasterClipExists = false;
1231 Если (!HasMasterClipIdName(InSection, OutName, bMasterClipExists))
1233   Возвращает false
1236 Объявляет — FString Key;
1237 Если (!ComposeFileKey(InSection, Key))
1239   Возвращает false
1242 Если (!bMasterClipExists)
1244   Операция — ++MasterClipId
1245   Вызывает MasterClipIdMap.Add(Key, MasterClipId)
1246   Записывает в OutName значение FString::Printf(TEXT("masterclip-%d"), MasterClipId)
1248 Возвращает true
```

<a id="sym-1062373"></a>

## FFCPXMLExportVisitor::GetFileIdName

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 1251 · function

```
bool FFCPXMLExportVisitor::GetFileIdName(const TSharedPtr<FMovieSceneExportSectionData> InSection,FString & OutFileIdName,bool & OutFileExists)
```

AST · строки 1251–1280

```
1253 Если (!InSection.IsValid())
1255   Возвращает false
1258 Объявляет — FString Key;
1259 Если (!ComposeFileKey(InSection, Key))
1261   Возвращает false
1264 Если (FileIdMap.Num() > 0)
1266   Объявляет — uint32 *FoundFileId = FileIdMap.Find(Key);
1267   Если (FoundFileId != nullptr)
1269     Записывает в OutFileIdName значение FString::Printf(TEXT("file-%d"), *FoundFileId)
1270     Записывает в OutFileExists значение true
1271     Возвращает true
1275 Операция — ++FileId
1276 Вызывает FileIdMap.Add(Key, FileId)
1277 Записывает в OutFileIdName значение FString::Printf(TEXT("file-%d"), FileId)
1278 Записывает в OutFileExists значение false
1279 Возвращает true
```

<a id="sym-1062374"></a>

## FFCPXMLExportVisitor::GetNextClipItemIdName

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 1282 · function

```
void FFCPXMLExportVisitor::GetNextClipItemIdName(FString & OutName)
```

AST · строки 1282–1286

```
1284 Операция — ++ClipItemId
1285 Записывает в OutName значение FString::Printf(TEXT("clipitem-%d"), ClipItemId)
```

<a id="sym-1062375"></a>

## FFCPXMLExportVisitor::ComposeFileKey

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 1289 · function

```
bool FFCPXMLExportVisitor::ComposeFileKey(const TSharedPtr<FMovieSceneExportSectionData> InSection,FString & OutName)
```

AST · строки 1289–1298

```
1291 Если (!InSection.IsValid())
1293   Возвращает false
1296 Записывает в OutName значение InSection->MovieSceneSection->GetPathName()
1297 Возвращает true
```

<a id="sym-1062376"></a>

## FFCPXMLExportVisitor::CreateCinematicSectionMetadata

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 1300 · function

```
bool FFCPXMLExportVisitor::CreateCinematicSectionMetadata(const UMovieSceneCinematicShotSection * InSection,FString & OutMetadata) const
```

AST · строки 1300–1317

```
1302 Если (InSection == nullptr)
1304   Возвращает false
1307 Записывает в OutMetadata значение TEXT("[UEShotSection=") + InSection->GetPathName() + TEXT("]")
1310 Объявляет — int32 HandleFrames = ExportData->GetHandleFrames();
1311 Объявляет — FFrameRate TickResolution = InSection->GetTypedOuter<UMovieScene>()->GetTickResolution();
1312 Объявляет — int32 StartFrameOffset = ConvertFrameTime(InSection->Parameters.StartFrameOffset, TickResolution, ExportData->GetFrameRate()).CeilToFrame().Value;
1314 Обновляет OutMetadata операцией += с TEXT("[UEShotStartOffset=") + FString::FromInt(StartFrameOffset) + TEXT("]")
1315 Обновляет OutMetadata операцией += с TEXT("[UEShotHandleFrames=") + FString::FromInt(HandleFrames) + TEXT("]")
1316 Возвращает true
```

<a id="sym-1062377"></a>

## FFCPXMLExportVisitor::CreateSoundWaveMetadata

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 1320 · function

```
bool FFCPXMLExportVisitor::CreateSoundWaveMetadata(const USoundWave * InSoundWave,const TArray<const UMovieSceneAudioSection * > InAudioSections,FString & OutMetadata) const
```

AST · строки 1320–1347

```
1322 Если (InSoundWave == nullptr)
1324   Возвращает false
1327 Объявляет — TArray<FString> SectionsAdded;
1328 Объявляет — bool bTopLevelAdded = false;
1329 Записывает в OutMetadata значение TEXT("[UESoundWave=") + InSoundWave->GetPathName() + TEXT("]")
1330 Перебор — for (const UMovieSceneAudioSection* AudioSection : InAudioSections)
1332   Если (!bTopLevelAdded)
1334     Обновляет OutMetadata операцией += с TEXT("[UEAudioSectionTopLevel=") + FFCPXMLExportVisitor::GetAudioSectionTopLevelName(AudioSection) + TEXT("]")
1335     Записывает в bTopLevelAdded значение true
1339   Объявляет — FString SectionName = FFCPXMLExportVisitor::GetAudioSectionName(AudioSection);
1340   Если (SectionsAdded.Num() == 0 || !SectionsAdded.Contains(SectionName))
1342     Обновляет OutMetadata операцией += с TEXT("[UEAudioSection=") + SectionName + TEXT("]")
1343     Вызывает SectionsAdded.Add(SectionName)
1346 Возвращает true
```

<a id="sym-1062378"></a>

## FFCPXMLExportVisitor::GetAudioSectionTopLevelName

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 1349 · function

```
FString FFCPXMLExportVisitor::GetAudioSectionTopLevelName(const UMovieSceneAudioSection * InAudioSection)
```

AST · строки 1349–1352

```
1351 Возвращает InAudioSection->GetOutermost()->GetName()
```

<a id="sym-1062379"></a>

## FFCPXMLExportVisitor::GetAudioSectionName

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.cpp, строка 1354 · function

```
FString FFCPXMLExportVisitor::GetAudioSectionName(const UMovieSceneSection * InAudioSection)
```

Возвращает результат InAudioSection->GetFullGroupName с аргументами false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1354–1357

```
1356 Возвращает InAudioSection->GetFullGroupName(false)
```

<a id="sym-1062380"></a>

## FFCPXMLExportVisitor::FFCPXMLExportVisitor

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 25 · prototype

```
FFCPXMLExportVisitor::FFCPXMLExportVisitor(FString InSaveFilename,TSharedRef<FMovieSceneExportData> InExportData,TSharedRef<FMovieSceneTranslatorContext> InExportContext)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062334)

Комментарий исходника

```
Constructor
```

<a id="sym-1062381"></a>

## FFCPXMLExportVisitor::~FFCPXMLExportVisitor

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 27 · prototype

```
FFCPXMLExportVisitor::~FFCPXMLExportVisitor()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062335)

Комментарий исходника

```
Destructor
```

<a id="sym-1062382"></a>

## FFCPXMLExportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 32 · prototype

```
bool FFCPXMLExportVisitor::VisitNode(TSharedRef<FFCPXMLBasicNode> InBasicNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062336)

Комментарий исходника

```
Called when visiting a FFCPXMLBasicNode during visitor traversal.
```

<a id="sym-1062383"></a>

## FFCPXMLExportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 34 · prototype

```
bool FFCPXMLExportVisitor::VisitNode(TSharedRef<FFCPXMLXmemlNode> InXmemlNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062337)

Комментарий исходника

```
Called when visiting a FFCPXMLXmemlNode during visitor traversal.
```

<a id="sym-1062384"></a>

## FFCPXMLExportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 36 · prototype

```
bool FFCPXMLExportVisitor::VisitNode(TSharedRef<FFCPXMLSequenceNode> InSequenceNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062338)

Комментарий исходника

```
Called when visiting a FFCPXMLSequenceNode during visitor traversal.
```

<a id="sym-1062385"></a>

## FFCPXMLExportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 38 · prototype

```
bool FFCPXMLExportVisitor::VisitNode(TSharedRef<FFCPXMLVideoNode> InVideoNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062339)

Комментарий исходника

```
Called when visiting a FFCPXMLVideoNode during visitor traversal.
```

<a id="sym-1062386"></a>

## FFCPXMLExportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 40 · prototype

```
bool FFCPXMLExportVisitor::VisitNode(TSharedRef<FFCPXMLAudioNode> InAudioNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062340)

Комментарий исходника

```
Called when visiting a FFCPXMLAudioNode during visitor traversal.
```

<a id="sym-1062387"></a>

## FFCPXMLExportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 42 · prototype

```
bool FFCPXMLExportVisitor::VisitNode(TSharedRef<FFCPXMLTrackNode> InTrackNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062341)

Комментарий исходника

```
Called when visiting a FFCPXMLTrackNode during visitor traversal.
```

<a id="sym-1062388"></a>

## FFCPXMLExportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 44 · prototype

```
bool FFCPXMLExportVisitor::VisitNode(TSharedRef<FFCPXMLClipNode> InClipNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062342)

Комментарий исходника

```
Called when visiting a FFCPXMLClipNode during visitor traversal.
```

<a id="sym-1062389"></a>

## FFCPXMLExportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 46 · prototype

```
bool FFCPXMLExportVisitor::VisitNode(TSharedRef<FFCPXMLClipItemNode> InClipItemNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062343)

Комментарий исходника

```
Called when visiting a FFCPXMLClipItemNode during visitor traversal.
```

<a id="sym-1062390"></a>

## FFCPXMLExportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 48 · prototype

```
bool FFCPXMLExportVisitor::VisitNode(TSharedRef<FFCPXMLFileNode> InFileNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062344)

Комментарий исходника

```
Called when visiting a FFCPXMLFileNode during visitor traversal.
```

<a id="sym-1062391"></a>

## FFCPXMLExportVisitor::ConstructProjectNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 52 · prototype

```
bool FFCPXMLExportVisitor::ConstructProjectNode(TSharedRef<FFCPXMLNode> InParentNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062345)

Комментарий исходника

```
Creates project node.
```

<a id="sym-1062392"></a>

## FFCPXMLExportVisitor::ConstructMasterVideoClipNodes

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 54 · prototype

```
bool FFCPXMLExportVisitor::ConstructMasterVideoClipNodes(TSharedRef<FFCPXMLNode> InParentNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062346)

Комментарий исходника

```
Creates master video clip nodes.
```

<a id="sym-1062393"></a>

## FFCPXMLExportVisitor::ConstructMasterAudioClipNodes

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 56 · prototype

```
bool FFCPXMLExportVisitor::ConstructMasterAudioClipNodes(TSharedRef<FFCPXMLNode> InParentNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062347)

Комментарий исходника

```
Creates master audio clip nodes.
```

<a id="sym-1062394"></a>

## FFCPXMLExportVisitor::ConstructMasterClipNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 58 · prototype

```
bool FFCPXMLExportVisitor::ConstructMasterClipNode(TSharedRef<FFCPXMLNode> InParentNode,const TSharedPtr<FMovieSceneExportCinematicSectionData> InCinematicSectionData,const TSharedPtr<FMovieSceneExportCinematicData> InCinematicData)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062348)

Комментарий исходника

```
Creates master video clip node.
```

<a id="sym-1062395"></a>

## FFCPXMLExportVisitor::ConstructMasterClipNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 60 · prototype

```
bool FFCPXMLExportVisitor::ConstructMasterClipNode(TSharedRef<FFCPXMLNode> InParentNode,const TSharedPtr<FMovieSceneExportAudioSectionData> InAudioSectionData,const TSharedPtr<FMovieSceneExportAudioData> InCinematicData)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062349)

Комментарий исходника

```
Creates master audio clip node.
```

<a id="sym-1062396"></a>

## FFCPXMLExportVisitor::ConstructColorInfoNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 62 · prototype

```
bool FFCPXMLExportVisitor::ConstructColorInfoNode(TSharedRef<FFCPXMLNode> InParentNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062354)

Комментарий исходника

```
Creates colorinfo node.
```

<a id="sym-1062397"></a>

## FFCPXMLExportVisitor::ConstructLoggingInfoNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 64 · prototype

```
bool FFCPXMLExportVisitor::ConstructLoggingInfoNode(TSharedRef<FFCPXMLNode> InParentNode,const UMovieSceneSection * InMovieSceneSection)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062350)

Комментарий исходника

```
Creates logginginfo node.
```

<a id="sym-1062398"></a>

## FFCPXMLExportVisitor::ConstructLoggingInfoNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 66 · prototype

```
bool FFCPXMLExportVisitor::ConstructLoggingInfoNode(TSharedRef<FFCPXMLNode> InParentNode,const TSharedPtr<FMovieSceneExportAudioSectionData> InSectionData)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062351)

Комментарий исходника

```
Creates logginginfo node.
```

<a id="sym-1062399"></a>

## FFCPXMLExportVisitor::ConstructSequenceNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 68 · prototype

```
bool FFCPXMLExportVisitor::ConstructSequenceNode(TSharedRef<FFCPXMLNode> InParentNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062355)

Комментарий исходника

```
Creates sequence node.
```

<a id="sym-1062400"></a>

## FFCPXMLExportVisitor::ConstructVideoNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 70 · prototype

```
bool FFCPXMLExportVisitor::ConstructVideoNode(TSharedRef<FFCPXMLNode> InParentNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062356)

Комментарий исходника

```
Creates video node.
```

<a id="sym-1062401"></a>

## FFCPXMLExportVisitor::ConstructAudioNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 72 · prototype

```
bool FFCPXMLExportVisitor::ConstructAudioNode(TSharedRef<FFCPXMLNode> InParentNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062357)

Комментарий исходника

```
Creates audio node.
```

<a id="sym-1062402"></a>

## FFCPXMLExportVisitor::ConstructVideoTrackNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 74 · prototype

```
bool FFCPXMLExportVisitor::ConstructVideoTrackNode(TSharedRef<FFCPXMLNode> InParentNode,const TSharedPtr<FMovieSceneExportCinematicTrackData> InCinematicTrackData,const TSharedPtr<FMovieSceneExportCinematicData> InCinematicData)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062358)

Комментарий исходника

```
Creates video track node.
```

<a id="sym-1062403"></a>

## FFCPXMLExportVisitor::ConstructAudioTrackNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 76 · prototype

```
bool FFCPXMLExportVisitor::ConstructAudioTrackNode(TSharedRef<FFCPXMLNode> InParentNode,const TSharedPtr<FMovieSceneExportAudioTrackData> InAudioTrackData,const TSharedPtr<FMovieSceneExportAudioData> InAudioData,uint32 InTrackIndex,uint32 OutNumTracks)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062360)

Комментарий исходника

```
Creates audio track node.
```

<a id="sym-1062404"></a>

## FFCPXMLExportVisitor::ConstructVideoClipItemNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 78 · prototype

```
bool FFCPXMLExportVisitor::ConstructVideoClipItemNode(TSharedRef<FFCPXMLNode> InParentNode,const TSharedPtr<FMovieSceneExportCinematicSectionData> InCinematicSectionData,const TSharedPtr<FMovieSceneExportCinematicData> InCinematicData,bool bInMasterClip)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062361)

Комментарий исходника

```
Creates video clip item node.
```

<a id="sym-1062405"></a>

## FFCPXMLExportVisitor::ConstructAudioClipItemNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 80 · prototype

```
bool FFCPXMLExportVisitor::ConstructAudioClipItemNode(TSharedRef<FFCPXMLNode> InParentNode,const TSharedPtr<FMovieSceneExportAudioSectionData> InAudioSectionData,const TSharedPtr<FMovieSceneExportAudioData> InAudioData,int32 InChannel,bool bInMasterClip,const FString & InClipItemIdName1,const FString & InClipItemIdName2,int32 InClipIndex1,int32 InClipIndex2,int32 InTrackIndex1,int32 InTrackIndex2)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062362)

Комментарий исходника

```
Creates audio clip item node.
```

<a id="sym-1062406"></a>

## FFCPXMLExportVisitor::ConstructVideoFileNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 84 · prototype

```
bool FFCPXMLExportVisitor::ConstructVideoFileNode(TSharedRef<FFCPXMLNode> InParentNode,const TSharedPtr<FMovieSceneExportCinematicSectionData> InCinematicSectionData,int32 InDuration,bool bInMasterClip)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062363)

Комментарий исходника

```
Creates video file node.
```

<a id="sym-1062407"></a>

## FFCPXMLExportVisitor::ConstructAudioFileNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 86 · prototype

```
bool FFCPXMLExportVisitor::ConstructAudioFileNode(TSharedRef<FFCPXMLNode> InParentNode,const TSharedPtr<FMovieSceneExportAudioSectionData> InAudioSectionData,int32 InChannel)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062364)

Комментарий исходника

```
Creates audio file node.
```

<a id="sym-1062408"></a>

## FFCPXMLExportVisitor::ConstructVideoSampleCharacteristicsNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 88 · prototype

```
bool FFCPXMLExportVisitor::ConstructVideoSampleCharacteristicsNode(TSharedRef<FFCPXMLNode> InParentNode,int InWidth,int InHeight)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062365)

Комментарий исходника

```
Creates video sample characteristics node
```

<a id="sym-1062409"></a>

## FFCPXMLExportVisitor::ConstructAudioSampleCharacteristicsNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 90 · prototype

```
bool FFCPXMLExportVisitor::ConstructAudioSampleCharacteristicsNode(TSharedRef<FFCPXMLNode> InParentNode,int InDepth,int InSampleRate)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062366)

Комментарий исходника

```
Creates audio video sample characteristics node
```

<a id="sym-1062410"></a>

## FFCPXMLExportVisitor::ConstructRateNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 92 · prototype

```
bool FFCPXMLExportVisitor::ConstructRateNode(TSharedRef<FFCPXMLNode> InParentNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062367)

Комментарий исходника

```
Creates rate node.
```

<a id="sym-1062411"></a>

## FFCPXMLExportVisitor::ConstructTimecodeNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 94 · prototype

```
bool FFCPXMLExportVisitor::ConstructTimecodeNode(TSharedRef<FFCPXMLNode> InParentNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062368)

Комментарий исходника

```
Creates timecode node.
```

<a id="sym-1062412"></a>

## FFCPXMLExportVisitor::ConstructLoggingInfoElements

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 96 · prototype

```
void FFCPXMLExportVisitor::ConstructLoggingInfoElements(TSharedRef<FFCPXMLNode> InLoggingInfoNode,const UObject * InObject=nullptr)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062352)

Комментарий исходника

```
Creates logginginfo elements.
```

<a id="sym-1062413"></a>

## FFCPXMLExportVisitor::SetLoggingInfoElementValue

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 98 · prototype

```
void FFCPXMLExportVisitor::SetLoggingInfoElementValue(TSharedPtr<FFCPXMLNode> InNode,const UObject * InObject,const FString & InElement)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062353)

Комментарий исходника

```
Set logginginfo element value.
```

<a id="sym-1062414"></a>

## FFCPXMLExportVisitor::GetCinematicSectionFrames

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 100 · prototype

```
bool FFCPXMLExportVisitor::GetCinematicSectionFrames(const TSharedPtr<FMovieSceneExportCinematicSectionData> InCinematicSectionData,int32 & OutDuration,int32 & OutStartFrame,int32 & OutEndFrame,int32 & OutInFrame,int32 & OutOutFrame)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062369)

Комментарий исходника

```
Get cinematic duration, start, end, in, out frames for a given cinematic shot section
```

<a id="sym-1062415"></a>

## FFCPXMLExportVisitor::GetAudioSectionFrames

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 102 · prototype

```
bool FFCPXMLExportVisitor::GetAudioSectionFrames(const TSharedPtr<FMovieSceneExportAudioSectionData> InAudioSectionData,int32 & OutDuration,int32 & OutStartFrame,int32 & OutEndFrame,int32 & OutInFrame,int32 & OutOutFrame)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062370)

Комментарий исходника

```
Get audio duration, start, end, in, out frames for a given cinematic shot section
```

<a id="sym-1062416"></a>

## FFCPXMLExportVisitor::HasMasterClipIdName

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 107 · prototype

```
bool FFCPXMLExportVisitor::HasMasterClipIdName(const TSharedPtr<FMovieSceneExportSectionData> InSection,FString & OutName,bool & bOutMasterClipExists)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062371)

Комментарий исходника

```
Has master clip id for given section
```

<a id="sym-1062417"></a>

## FFCPXMLExportVisitor::GetMasterClipIdName

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 109 · prototype

```
bool FFCPXMLExportVisitor::GetMasterClipIdName(const TSharedPtr<FMovieSceneExportSectionData> InSection,FString & OutName)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062372)

Комментарий исходника

```
Get master clip id name for section
```

<a id="sym-1062418"></a>

## FFCPXMLExportVisitor::GetFileIdName

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 111 · prototype

```
bool FFCPXMLExportVisitor::GetFileIdName(const TSharedPtr<FMovieSceneExportSectionData> InSection,FString & OutName,bool & bFileExists)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062373)

Комментарий исходника

```
Get file id name for section, adds to file map if a new id name is created
```

<a id="sym-1062419"></a>

## FFCPXMLExportVisitor::GetNextClipItemIdName

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 113 · prototype

```
void FFCPXMLExportVisitor::GetNextClipItemIdName(FString & OutName)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062374)

Комментарий исходника

```
Get next clip item name
```

<a id="sym-1062420"></a>

## FFCPXMLExportVisitor::ComposeFileKey

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 116 · prototype

```
bool FFCPXMLExportVisitor::ComposeFileKey(const TSharedPtr<FMovieSceneExportSectionData> InSection,FString & OutName)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062375)

Комментарий исходника

```
Compose key for section file
```

<a id="sym-1062421"></a>

## FFCPXMLExportVisitor::HasStereoAudioSections

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 119 · prototype

```
bool FFCPXMLExportVisitor::HasStereoAudioSections(const TArray<TSharedPtr<FMovieSceneExportAudioSectionData>> & InAudioTrackData) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062359)

Комментарий исходника

```
Returns true if audio track data contains sections with 2 channels
```

<a id="sym-1062422"></a>

## FFCPXMLExportVisitor::CreateCinematicSectionMetadata

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 122 · prototype

```
bool FFCPXMLExportVisitor::CreateCinematicSectionMetadata(const UMovieSceneCinematicShotSection * InSection,FString & OutMetadata) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062376)

Комментарий исходника

```
Get metadata section name from sequencer shot name - format is "[UESection=sectionobjectname]", whitespace ok.
```

<a id="sym-1062423"></a>

## FFCPXMLExportVisitor::CreateSoundWaveMetadata

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 124 · prototype

```
bool FFCPXMLExportVisitor::CreateSoundWaveMetadata(const USoundWave * InSoundWave,const TArray<const UMovieSceneAudioSection * > InAudioSections,FString & OutMetadata) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062377)

Комментарий исходника

```
Get metadata section name from sequencer shot name - format is "[UESoundWave=soundwaveobjectname]", whitespace ok.
```

<a id="sym-1062424"></a>

## FFCPXMLExportVisitor::GetAudioSectionTopLevelName

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 126 · prototype

```
FString FFCPXMLExportVisitor::GetAudioSectionTopLevelName(const UMovieSceneAudioSection * InAudioSection)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062378)

Комментарий исходника

```
Get id for audio top level section
```

<a id="sym-1062425"></a>

## FFCPXMLExportVisitor::GetAudioSectionName

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLExport.h, строка 128 · prototype

```
FString FFCPXMLExportVisitor::GetAudioSectionName(const UMovieSceneSection * InAudioSection)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062379)

Комментарий исходника

```
Get audio section group name
```

<a id="sym-1062426"></a>

## FFCPXMLFile::FFCPXMLFile

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.cpp, строка 12 · function

```
FFCPXMLFile::FFCPXMLFile()
```

Выполняет присваивание RootNode из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 12–15

```
14 Записывает в RootNode значение nullptr
```

<a id="sym-1062427"></a>

## FFCPXMLFile::ConstructFile

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.cpp, строка 17 · function

```
void FFCPXMLFile::ConstructFile(const FString & InProjectName)
```

AST · строки 17–21

```
19 Записывает в RootNode значение MakeShared<FFCPXMLXmemlNode>(nullptr, AsShared())
20 Вызывает RootNode->AddAttribute(TEXT("version"), TEXT("4"))
```

<a id="sym-1062428"></a>

## FFCPXMLFile::LoadFile

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.cpp, строка 23 · function

```
bool FFCPXMLFile::LoadFile(const FString & InFile,EConstructMethod::Type InConstructMethod)
```

AST · строки 23–56

```
25 Вызывает Clear()
27 Объявляет — bool bResult = true;
29 Объявляет — FXmlFile *XmlFile = new FXmlFile(InFile, InConstructMethod);
30 Если (XmlFile->IsValid())
32   Объявляет — FXmlNode* XmlRootNode = XmlFile->GetRootNode();
33   Если (XmlRootNode == nullptr)
35     Записывает в bResult значение false
37   Иначе
39     Записывает в RootNode значение FFCPXMLNode::CreateFFCPXMLNode(XmlRootNode->GetTag(), nullptr, AsShared())
40     Вызывает RootNode->CopyFrom(XmlRootNode)
43     Объявляет — FFCPXMLFileSetupVisitor FileSetupVisitor;
44     Записывает в bResult значение Accept(FileSetupVisitor)
47 Иначе
49   Записывает в ErrorMessage значение FText::FromString(XmlFile->GetLastError())
50   Записывает в bResult значение false
53 Операция — delete XmlFile
55 Возвращает bResult
```

<a id="sym-1062429"></a>

## FFCPXMLFile::GetLastError

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.cpp, строка 58 · function

```
FText FFCPXMLFile::GetLastError() const
```

AST · строки 58–61

```
60 Возвращает ErrorMessage
```

<a id="sym-1062430"></a>

## FFCPXMLFile::Clear

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.cpp, строка 63 · function

```
void FFCPXMLFile::Clear()
```

AST · строки 63–69

```
66 Записывает в RootNode значение nullptr
67 Записывает в ErrorMessage значение FText()
68 Вызывает ReferenceMap.Empty()
```

<a id="sym-1062431"></a>

## FFCPXMLFile::IsValidFile

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.cpp, строка 71 · function

```
bool FFCPXMLFile::IsValidFile() const
```

AST · строки 71–74

```
73 Возвращает (RootNode.IsValid())
```

<a id="sym-1062432"></a>

## FFCPXMLFile::Accept

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.cpp, строка 76 · function

```
bool FFCPXMLFile::Accept(FFCPXMLNodeVisitor & InNodeVisitor)
```

AST · строки 76–83

```
78 Если (!RootNode.IsValid())
80   Возвращает false
82 Возвращает RootNode->Accept(InNodeVisitor)
```

<a id="sym-1062433"></a>

## FFCPXMLFile::GetRootNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.cpp, строка 85 · function

```
const TSharedPtr<FFCPXMLNode> FFCPXMLFile::GetRootNode() const
```

AST · строки 85–88

```
87 Возвращает RootNode
```

<a id="sym-1062434"></a>

## FFCPXMLFile::GetRootNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.cpp, строка 90 · function

```
TSharedPtr<FFCPXMLNode> FFCPXMLFile::GetRootNode()
```

AST · строки 90–93

```
92 Возвращает RootNode
```

<a id="sym-1062435"></a>

## FFCPXMLFile::Save

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.cpp, строка 95 · function

```
bool FFCPXMLFile::Save(const FString & InPath)
```

AST · строки 95–125

```
97 Если (!RootNode.IsValid())
99   Возвращает false
101 Объявляет — bool bResult = false;
103 Объявляет — FString Xml(TEXT(""));
104 Объявляет — FString Indent(TEXT(""));
105 Вызывает RootNode->GetXmlBuffer(Indent, Xml)
107 Объявляет — FXmlFile *XmlFile = new FXmlFile(Xml, EConstructMethod::ConstructFromBuffer);
108 Если (XmlFile->IsValid())
110   Записывает в bResult значение XmlFile->Save(InPath)
111   Если (!bResult)
113     Записывает в ErrorMessage значение FText::FromString(XmlFile->GetLastError())
116 Иначе
118   Записывает в ErrorMessage значение LOCTEXT("FileSaveFail", "Failed to import the file.")
119   Записывает в bResult значение false
122 Операция — delete XmlFile
124 Возвращает bResult
```

<a id="sym-1062436"></a>

## FFCPXMLFile::AddReference

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.cpp, строка 127 · function

```
bool FFCPXMLFile::AddReference(const FString & InElement,const FString & InId,TSharedPtr<FFCPXMLNode> InNode)
```

AST · строки 127–136

```
129 Объявляет — FString Key = ComposeKey(InElement, InId);
130 Если (ReferenceMap.Contains(Key))
132   Возвращает false
134 Вызывает ReferenceMap.Add(Key, InNode)
135 Возвращает true
```

<a id="sym-1062437"></a>

## FFCPXMLFile::GetReference

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.cpp, строка 138 · function

```
TSharedPtr<FFCPXMLNode> FFCPXMLFile::GetReference(const FString & InElement,const FString & InId)
```

AST · строки 138–146

```
140 Объявляет — TSharedPtr<FFCPXMLNode>* NodePtr = ReferenceMap.Find(ComposeKey(InElement, InId));
141 Если (NodePtr == nullptr)
143   Возвращает nullptr
145 Возвращает *NodePtr
```

<a id="sym-1062438"></a>

## FFCPXMLFile::ComposeKey

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.cpp, строка 148 · function

```
FString FFCPXMLFile::ComposeKey(const FString & A,const FString & B)
```

AST · строки 148–151

```
150 Возвращает FString(A + TEXT("|") + B)
```

<a id="sym-1062439"></a>

## FFCPXMLFileSetupVisitor::FFCPXMLFileSetupVisitor

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.cpp, строка 154 · function

```
FFCPXMLFileSetupVisitor::FFCPXMLFileSetupVisitor()
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-1062440"></a>

## FFCPXMLFileSetupVisitor::~FFCPXMLFileSetupVisitor

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.cpp, строка 156 · function

```
FFCPXMLFileSetupVisitor::~FFCPXMLFileSetupVisitor()
```

AST · строки 156–156

```
156 Пустое тело функции.
```

<a id="sym-1062441"></a>

## FFCPXMLFileSetupVisitor::AddReferenceId

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.cpp, строка 159 · function

```
void FFCPXMLFileSetupVisitor::AddReferenceId(FString InType,TSharedRef<FFCPXMLNode> InNode)
```

AST · строки 159–171

```
161 Объявляет — FString IdValue;
163 Если (InNode->GetAttributeValue(TEXT("id"), IdValue))
165   Объявляет — TSharedPtr<FFCPXMLNode> RefNode = InNode->GetReference(InType, IdValue);
166   Если (!RefNode.IsValid())
168     Вызывает InNode->AddReference(InType, IdValue, InNode)
```

<a id="sym-1062442"></a>

## FFCPXMLFileSetupVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.cpp, строка 173 · function

```
bool FFCPXMLFileSetupVisitor::VisitNode(TSharedRef<FFCPXMLBasicNode> InBasicNode)
```

Возвращает результат InBasicNode->VisitChildren с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–177

```
176 Возвращает InBasicNode->VisitChildren(*this)
```

<a id="sym-1062443"></a>

## FFCPXMLFileSetupVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.cpp, строка 179 · function

```
bool FFCPXMLFileSetupVisitor::VisitNode(TSharedRef<FFCPXMLXmemlNode> InXmemlNode)
```

Возвращает результат InXmemlNode->VisitChildren с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает InXmemlNode->VisitChildren(*this)
```

<a id="sym-1062444"></a>

## FFCPXMLFileSetupVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.cpp, строка 184 · function

```
bool FFCPXMLFileSetupVisitor::VisitNode(TSharedRef<FFCPXMLSequenceNode> InSequenceNode)
```

AST · строки 184–188

```
186 Вызывает AddReferenceId(TEXT("sequence"), InSequenceNode)
187 Возвращает InSequenceNode->VisitChildren(*this)
```

<a id="sym-1062445"></a>

## FFCPXMLFileSetupVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.cpp, строка 190 · function

```
bool FFCPXMLFileSetupVisitor::VisitNode(TSharedRef<FFCPXMLVideoNode> InVideoNode)
```

Возвращает результат InVideoNode->VisitChildren с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает InVideoNode->VisitChildren(*this)
```

<a id="sym-1062446"></a>

## FFCPXMLFileSetupVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.cpp, строка 195 · function

```
bool FFCPXMLFileSetupVisitor::VisitNode(TSharedRef<FFCPXMLAudioNode> InAudioNode)
```

Возвращает результат InAudioNode->VisitChildren с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–198

```
197 Возвращает InAudioNode->VisitChildren(*this)
```

<a id="sym-1062447"></a>

## FFCPXMLFileSetupVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.cpp, строка 200 · function

```
bool FFCPXMLFileSetupVisitor::VisitNode(TSharedRef<FFCPXMLTrackNode> InTrackNode)
```

Возвращает результат InTrackNode->VisitChildren с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 200–203

```
202 Возвращает InTrackNode->VisitChildren(*this)
```

<a id="sym-1062448"></a>

## FFCPXMLFileSetupVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.cpp, строка 205 · function

```
bool FFCPXMLFileSetupVisitor::VisitNode(TSharedRef<FFCPXMLClipNode> InClipNode)
```

AST · строки 205–209

```
207 Вызывает AddReferenceId(TEXT("clip"), InClipNode)
208 Возвращает InClipNode->VisitChildren(*this)
```

<a id="sym-1062449"></a>

## FFCPXMLFileSetupVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.cpp, строка 211 · function

```
bool FFCPXMLFileSetupVisitor::VisitNode(TSharedRef<FFCPXMLClipItemNode> InClipItemNode)
```

AST · строки 211–215

```
213 Вызывает AddReferenceId(TEXT("clipitem"), InClipItemNode)
214 Возвращает InClipItemNode->VisitChildren(*this)
```

<a id="sym-1062450"></a>

## FFCPXMLFileSetupVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.cpp, строка 217 · function

```
bool FFCPXMLFileSetupVisitor::VisitNode(TSharedRef<FFCPXMLFileNode> InFileNode)
```

AST · строки 217–221

```
219 Вызывает AddReferenceId(TEXT("file"), InFileNode)
220 Возвращает InFileNode->VisitChildren(*this)
```

<a id="sym-1062451"></a>

## FFCPXMLFile::FFCPXMLFile

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 25 · prototype

```
FFCPXMLFile::FFCPXMLFile()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062426)

Комментарий исходника

```
Default constructor
```

<a id="sym-1062452"></a>

## FFCPXMLFile::~FFCPXMLFile

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 28 · function

```
FFCPXMLFile::~FFCPXMLFile()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–28

```
28 Вызывает Clear()
```

<a id="sym-1062453"></a>

## FFCPXMLFile::ConstructFile

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 33 · prototype

```
void FFCPXMLFile::ConstructFile(const FString & InProjectName)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062427)

Комментарий исходника

```
Initializes the file root in preparation to construct XML file
```

<a id="sym-1062454"></a>

## FFCPXMLFile::LoadFile

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 41 · prototype

```
bool FFCPXMLFile::LoadFile(const FString & InPath,EConstructMethod::Type InConstructMethod=EConstructMethod::ConstructFromFile)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062428)

Комментарий исходника

```
Loads the file with the passed path. Path is either treated as a filename to open, or as a text
buffer to load.
@param	Path				The path/text to use
@param	ConstructMethod		Whether to load a file of use the string as a buffer of xml data
```

<a id="sym-1062455"></a>

## FFCPXMLFile::GetLastError

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 44 · prototype

```
FText FFCPXMLFile::GetLastError() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062429)

Комментарий исходника

```
Gets the last error message from the class
```

<a id="sym-1062456"></a>

## FFCPXMLFile::Clear

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 47 · prototype

```
void FFCPXMLFile::Clear()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062430)

Комментарий исходника

```
Clears the file of all internals. Note: Makes any existing pointers to file and nodes INVALID
```

<a id="sym-1062457"></a>

## FFCPXMLFile::IsValidFile

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 50 · prototype

```
bool FFCPXMLFile::IsValidFile() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062431)

Комментарий исходника

```
Checks to see if a file is loaded
```

<a id="sym-1062458"></a>

## FFCPXMLFile::Accept

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 53 · prototype

```
bool FFCPXMLFile::Accept(FFCPXMLNodeVisitor & InNodeVisitor)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062432)

Комментарий исходника

```
Accepts a node visitor
```

<a id="sym-1062459"></a>

## FFCPXMLFile::GetRootNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 60 · prototype

```
const TSharedPtr<FFCPXMLNode> FFCPXMLFile::GetRootNode() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062433)

Комментарий исходника

```
Returns the root node of the loaded file. nullptr if no file loaded.
It is assumed that there will always be one and only one root node.
@return						Pointer to root node
```

<a id="sym-1062460"></a>

## FFCPXMLFile::GetRootNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 67 · prototype

```
TSharedPtr<FFCPXMLNode> FFCPXMLFile::GetRootNode()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062434)

Комментарий исходника

```
Returns the root node of the loaded file. nullptr if no file loaded.
It is assumed that there will always be one and only one root node.
@return						Pointer to root node
```

<a id="sym-1062461"></a>

## FFCPXMLFile::Save

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 74 · prototype

```
bool FFCPXMLFile::Save(const FString & InPath)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062435)

Комментарий исходника

```
Write to disk, UTF-8 format
@param	Path				File path to save to
@return						Whether writing the XML to a file succeeded
```

<a id="sym-1062462"></a>

## FFCPXMLFile::AddReference

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 77 · prototype

```
bool FFCPXMLFile::AddReference(const FString & InElement,const FString & InId,TSharedPtr<FFCPXMLNode>)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062436)

Комментарий исходника

```
Add reference id to map
```

<a id="sym-1062463"></a>

## FFCPXMLFile::GetReference

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 80 · prototype

```
TSharedPtr<FFCPXMLNode> FFCPXMLFile::GetReference(const FString & InElement,const FString & InId)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062437)

Комментарий исходника

```
Get node associated with reference id
```

<a id="sym-1062464"></a>

## FFCPXMLFile::ComposeKey

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 85 · prototype

```
FString FFCPXMLFile::ComposeKey(const FString & A,const FString & B)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062438)

Комментарий исходника

```
Compose single map key using two string inputs
```

<a id="sym-1062465"></a>

## FFCPXMLFileSetupVisitor::FFCPXMLFileSetupVisitor

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 103 · prototype

```
FFCPXMLFileSetupVisitor::FFCPXMLFileSetupVisitor()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062439)

Комментарий исходника

```
Constructor
```

<a id="sym-1062466"></a>

## FFCPXMLFileSetupVisitor::~FFCPXMLFileSetupVisitor

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 105 · prototype

```
FFCPXMLFileSetupVisitor::~FFCPXMLFileSetupVisitor()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062440)

Комментарий исходника

```
Destructor
```

<a id="sym-1062467"></a>

## FFCPXMLFileSetupVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 109 · prototype

```
bool FFCPXMLFileSetupVisitor::VisitNode(TSharedRef<FFCPXMLBasicNode> InBasicNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062442)

Комментарий исходника

```
Called when visiting a FFCPXMLBasicNode during visitor traversal.
```

<a id="sym-1062468"></a>

## FFCPXMLFileSetupVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 111 · prototype

```
bool FFCPXMLFileSetupVisitor::VisitNode(TSharedRef<FFCPXMLXmemlNode> InXmemlNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062443)

Комментарий исходника

```
Called when visiting a FFCPXMLMemlNode during visitor traversal.
```

<a id="sym-1062469"></a>

## FFCPXMLFileSetupVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 113 · prototype

```
bool FFCPXMLFileSetupVisitor::VisitNode(TSharedRef<FFCPXMLSequenceNode> InSequenceNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062444)

Комментарий исходника

```
Called when visiting a FFCPXMLSequenceNode during visitor traversal.
```

<a id="sym-1062470"></a>

## FFCPXMLFileSetupVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 115 · prototype

```
bool FFCPXMLFileSetupVisitor::VisitNode(TSharedRef<FFCPXMLVideoNode> InVideoNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062445)

Комментарий исходника

```
Called when visiting a FFCPXMLVideoNode during visitor traversal.
```

<a id="sym-1062471"></a>

## FFCPXMLFileSetupVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 117 · prototype

```
bool FFCPXMLFileSetupVisitor::VisitNode(TSharedRef<FFCPXMLAudioNode> InAudioNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062446)

Комментарий исходника

```
Called when visiting a FFCPXMLAudioNode during visitor traversal.
```

<a id="sym-1062472"></a>

## FFCPXMLFileSetupVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 119 · prototype

```
bool FFCPXMLFileSetupVisitor::VisitNode(TSharedRef<FFCPXMLTrackNode> InTrackNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062447)

Комментарий исходника

```
Called when visiting a FFCPXMLTrackNode during visitor traversal.
```

<a id="sym-1062473"></a>

## FFCPXMLFileSetupVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 121 · prototype

```
bool FFCPXMLFileSetupVisitor::VisitNode(TSharedRef<FFCPXMLClipNode> InClipNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062448)

Комментарий исходника

```
Called when visiting a FFCPXMLClipNode during visitor traversal.
```

<a id="sym-1062474"></a>

## FFCPXMLFileSetupVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 123 · prototype

```
bool FFCPXMLFileSetupVisitor::VisitNode(TSharedRef<FFCPXMLClipItemNode> InClipItemNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062449)

Комментарий исходника

```
Called when visiting a FFCPXMLClipItemNode during visitor traversal.
```

<a id="sym-1062475"></a>

## FFCPXMLFileSetupVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 125 · prototype

```
bool FFCPXMLFileSetupVisitor::VisitNode(TSharedRef<FFCPXMLFileNode> InFileNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062450)

Комментарий исходника

```
Called when visiting a FFCPXMLFileNode during visitor traversal.
```

<a id="sym-1062476"></a>

## FFCPXMLFileSetupVisitor::AddReferenceId

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLFile.h, строка 129 · prototype

```
void FFCPXMLFileSetupVisitor::AddReferenceId(FString InType,TSharedRef<FFCPXMLNode> InNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062441)

Комментарий исходника

```
Adds a reference id to node common data, if id does not already exist
```

<a id="sym-1062477"></a>

## FFCPXMLImportVisitor::FFCPXMLImportVisitor

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 52 · function

```
FFCPXMLImportVisitor::FFCPXMLImportVisitor(TSharedRef<FMovieSceneImportData> InImportData,TSharedRef<FMovieSceneTranslatorContext> InImportContext)
```

AST · строки 52–78

```
52 Инициализирует — : FFCPXMLNodeVisitor() , ImportData(InImportData) , ImportContext(InImportContext) , bInSequenceNode(false) , bInVideoNode(false) , bInAudioNode(false) , bInVideoTrackNode(false) , bInAudioTrackNode(false) , CurrVideoTrackRowIndex(0) , CurrAudioTrackListIndex(0) , CurrAudioData(nullptr) , CurrAudioTrackRowIndex(0) , bCurrImportAudioTrackIsStereoChannel(false) , MaxVideoTrackRowIndex(0) , MaxAudioTrackRowIndex(0)
69 Вызывает ConstructAudioTrackList()
70 Если (AudioTrackList.Num() > 0)
72   Если (AudioTrackList[0].IsValid())
74     Записывает в CurrAudioData значение AudioTrackList[0]->AudioTrackData
75     Записывает в CurrAudioTrackRowIndex значение AudioTrackList[0]->RowIndex
```

<a id="sym-1062478"></a>

## FFCPXMLImportVisitor::~FFCPXMLImportVisitor

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 80 · function

```
FFCPXMLImportVisitor::~FFCPXMLImportVisitor()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1062479"></a>

## FFCPXMLImportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 82 · function

```
bool FFCPXMLImportVisitor::VisitNode(TSharedRef<FFCPXMLBasicNode> InBasicNode)
```

Возвращает результат InBasicNode->VisitChildren с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает InBasicNode->VisitChildren(*this)
```

<a id="sym-1062480"></a>

## FFCPXMLImportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 87 · function

```
bool FFCPXMLImportVisitor::VisitNode(TSharedRef<FFCPXMLXmemlNode> InXmemlNode)
```

Возвращает результат InXmemlNode->VisitChildren с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает InXmemlNode->VisitChildren(*this)
```

<a id="sym-1062481"></a>

## FFCPXMLImportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 92 · function

```
bool FFCPXMLImportVisitor::VisitNode(TSharedRef<FFCPXMLSequenceNode> InSequenceNode)
```

AST · строки 92–103

```
94 Объявляет — bool bPrev = bInSequenceNode;
95 Записывает в bInSequenceNode значение true
98 Объявляет — bool bSuccess = InSequenceNode->VisitChildren(*this, true);
100 Записывает в bInSequenceNode значение false
102 Возвращает bSuccess
```

<a id="sym-1062482"></a>

## FFCPXMLImportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 105 · function

```
bool FFCPXMLImportVisitor::VisitNode(TSharedRef<FFCPXMLVideoNode> InVideoNode)
```

AST · строки 105–118

```
107 Объявляет — bool bPrev = bInVideoNode;
108 Записывает в bInVideoNode значение true
109 Объявляет — int32 PrevVideoTrackRowIndex = CurrVideoTrackRowIndex;
110 Записывает в CurrVideoTrackRowIndex значение 0
112 Объявляет — bool bSuccess = InVideoNode->VisitChildren(*this);
114 Записывает в bInVideoNode значение bPrev
115 Записывает в CurrVideoTrackRowIndex значение PrevVideoTrackRowIndex
117 Возвращает bSuccess
```

<a id="sym-1062483"></a>

## FFCPXMLImportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 120 · function

```
bool FFCPXMLImportVisitor::VisitNode(TSharedRef<FFCPXMLAudioNode> InAudioNode)
```

AST · строки 120–130

```
122 Объявляет — bool bPrev = bInAudioNode;
123 Записывает в bInAudioNode значение true
125 Объявляет — bool bSuccess = InAudioNode->VisitChildren(*this);
127 Записывает в bInAudioNode значение bPrev
129 Возвращает bSuccess
```

<a id="sym-1062484"></a>

## FFCPXMLImportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 132 · function

```
bool FFCPXMLImportVisitor::VisitNode(TSharedRef<FFCPXMLTrackNode> InTrackNode)
```

AST · строки 132–187

```
134 Объявляет — bool bPrevInTrackNode = false;
135 Объявляет — int32 PrevTrackIndex = 0;
137 Если (bInSequenceNode && bInVideoNode)
139   Записывает в bPrevInTrackNode значение bInVideoTrackNode
140   Записывает в bInVideoTrackNode значение true
142 Иначе
142   Если (bInSequenceNode && bInAudioNode)
144     Записывает в bPrevInTrackNode значение bInAudioTrackNode
145     Записывает в bInAudioTrackNode значение true
146     Записывает в bCurrImportAudioTrackIsStereoChannel значение false
149 Объявляет — bool bSuccess = InTrackNode->VisitChildren(*this);
151 Если (bInSequenceNode && bInVideoNode)
153   Записывает в bInVideoTrackNode значение bPrevInTrackNode
154   Операция — CurrVideoTrackRowIndex++
155   Если (MaxVideoTrackRowIndex < CurrVideoTrackRowIndex)
157     Записывает в MaxVideoTrackRowIndex значение CurrVideoTrackRowIndex
160 Иначе
160   Если (bInSequenceNode && bInAudioNode)
162     Записывает в bInAudioTrackNode значение bPrevInTrackNode
163     Если (!bCurrImportAudioTrackIsStereoChannel)
165       Операция — CurrAudioTrackListIndex++
166       Если (CurrAudioTrackListIndex < AudioTrackList.Num())
168         Если (!AudioTrackList[CurrAudioTrackListIndex].IsValid())
170           Возвращает false
172         Записывает в CurrAudioData значение AudioTrackList[CurrAudioTrackListIndex]->AudioTrackData
173         Записывает в CurrAudioTrackRowIndex значение AudioTrackList[CurrAudioTrackListIndex]->RowIndex
175       Иначе
177         Операция — CurrAudioTrackRowIndex++
180     Если (MaxAudioTrackRowIndex < CurrAudioTrackRowIndex)
182       Записывает в MaxAudioTrackRowIndex значение CurrAudioTrackRowIndex
186 Возвращает bSuccess
```

<a id="sym-1062485"></a>

## FFCPXMLImportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 189 · function

```
bool FFCPXMLImportVisitor::VisitNode(TSharedRef<FFCPXMLClipNode> InClipNode)
```

AST · строки 189–224

```
192 Объявляет — bool bIsMasterClip = false;
193 Объявляет — FString MasterClipName(TEXT(""));
194 Объявляет — FString LogNoteMetadata(TEXT(""));
196 Вызывает InClipNode->GetChildValue<bool>("ismasterclip", bIsMasterClip, ENodeInherit::NoInherit)
198 Объявляет — bool bHasMasterClipName = InClipNode->GetChildValue<FString>("masterclipid", MasterClipName, ENodeInherit::NoInherit);
200 Объявляет — TSharedPtr<FFCPXMLNode> LoggingInfoNode = InClipNode->GetChildNode("logginginfo", ENodeInherit::NoInherit, ENodeReference::NoReferences);
201 Если (LoggingInfoNode.IsValid())
203   Объявляет — bool bHasLoggingShotTrack = LoggingInfoNode->GetChildValue<FString>("lognote", LogNoteMetadata, ENodeInherit::NoInherit, ENodeReference::NoReferences);
205   Если (!LogNoteMetadata.IsEmpty() && bHasMasterClipName && !MasterClipName.IsEmpty())
207     Объявляет — FString SectionName{ TEXT("") };
208     Объявляет — TSharedPtr<FFCPXMLImportAudioMetadata> AudioMetadata;
210     Если (GetCinematicSectionPathNameFromMetadata(LogNoteMetadata, SectionName))
212       Вызывает AddMasterClipCinematicSectionPathName(MasterClipName, SectionName)
214     Иначе
214       Если (GetAudioFromMetadata(LogNoteMetadata, AudioMetadata))
216         Вызывает AddMasterClipAudioMetadata(MasterClipName, AudioMetadata)
218     Вызывает AddMasterClipLoggingNode(MasterClipName, LoggingInfoNode)
223 Возвращает InClipNode->VisitChildren(*this, true)
```

<a id="sym-1062486"></a>

## FFCPXMLImportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 226 · function

```
bool FFCPXMLImportVisitor::VisitNode(TSharedRef<FFCPXMLClipItemNode> InClipItemNode)
```

AST · строки 226–242

```
228 Если (bInSequenceNode)
230   Если (bInVideoTrackNode && !VisitVideoClipItemNode(InClipItemNode))
232     Возвращает false
234   Иначе
234     Если (bInAudioTrackNode && !VisitAudioClipItemNode(InClipItemNode))
236       Возвращает false
241 Возвращает InClipItemNode->VisitChildren(*this, true)
```

<a id="sym-1062487"></a>

## FFCPXMLImportVisitor::VisitVideoClipItemNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 244 · function

```
bool FFCPXMLImportVisitor::VisitVideoClipItemNode(TSharedRef<FFCPXMLClipItemNode> InClipItemNode)
```

AST · строки 244–328

```
246 Если (!bInSequenceNode || !bInVideoTrackNode)
248   Возвращает false
251 Объявляет — FString ClipItemName{ TEXT("") };
252 Объявляет — FString ClipItemId{ TEXT("") };
253 Объявляет — FString MasterClipId{ TEXT("") };
254 Объявляет — FString LogNote{ TEXT("") };
255 Объявляет — FString Filename{ TEXT("") };
256 Объявляет — TSharedPtr<FFCPXMLNode> LoggingInfoNode = nullptr;
257 Объявляет — FFrameRate FrameRate;
258 Объявляет — FFrameNumber StartOffset;
259 Объявляет — FFrameNumber Start;
260 Объявляет — FFrameNumber End;
262 Если (!GetClipItemNodeData(InClipItemNode, ClipItemName, ClipItemId, MasterClipId, LoggingInfoNode, LogNote, Filename, FrameRate, StartOffset,Start, End))
264   Возвращает false
268 Если (!LoggingInfoNode.IsValid() && !MasterClipId.IsEmpty())
270   Вызывает GetMasterClipLoggingNode(MasterClipId, LoggingInfoNode)
273   Если (LoggingInfoNode.IsValid())
275     Если (!LoggingInfoNode->GetChildValue<FString>("lognote", LogNote, ENodeInherit::NoInherit, ENodeReference::NoReferences))
277       Записывает в LogNote значение TEXT("")
282 Объявляет — FString SectionPathName = GetCinematicSectionPathName(LogNote, MasterClipId);
284 Объявляет — int32 HandleFrames = 0;
285 Объявляет — int32 OriginalStartOffset = 0;
286 Объявляет — TOptional<FFrameNumber> NewStartOffset;
287 Если (GetCinematicSectionHandleFramesFromMetadata(LogNote, HandleFrames) && GetCinematicSectionStartOffsetFromMetadata(LogNote, OriginalStartOffset))
289   Записывает в NewStartOffset значение OriginalStartOffset - (HandleFrames - StartOffset)
291 Иначе
293   Записывает в NewStartOffset значение StartOffset
297 Объявляет — TSharedPtr<FMovieSceneImportCinematicSectionData> SectionData = nullptr;
298 Если (!SectionPathName.IsEmpty())
300   Записывает в SectionData значение ImportData->FindCinematicSection(SectionPathName)
303 Если (SectionData.IsValid())
306   Если (!ImportData->SetCinematicSection(SectionData, CurrVideoTrackRowIndex, FrameRate, Start, End, NewStartOffset))
308     Возвращает false
311 Иначе
314   Записывает в SectionData значение ImportData->CreateCinematicSection(ClipItemName, CurrVideoTrackRowIndex, FrameRate, Start, End, NewStartOffset.IsSet() ? NewStartOffset.GetValue() : 0)
315   Если (!SectionData.IsValid())
317     Возвращает false
322 Если (LoggingInfoNode.IsValid())
324   Вызывает ImportSectionMetaData(LoggingInfoNode, SectionData->CinematicSection)
327 Возвращает true
```

<a id="sym-1062488"></a>

## FFCPXMLImportVisitor::VisitAudioClipItemNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 331 · function

```
bool FFCPXMLImportVisitor::VisitAudioClipItemNode(TSharedRef<FFCPXMLClipItemNode> InClipItemNode)
```

AST · строки 331–437

```
334 Если (!bInSequenceNode || !bInAudioTrackNode)
336   Возвращает false
339 Объявляет — FString ClipItemName{ TEXT("") };
340 Объявляет — FString ClipItemId{ TEXT("") };
341 Объявляет — FString MasterClipId{ TEXT("") };
342 Объявляет — FString LogNote{ TEXT("") };
343 Объявляет — FString Filename{ TEXT("") };
344 Объявляет — TSharedPtr<FFCPXMLNode> LoggingInfoNode = nullptr;
345 Объявляет — FFrameRate FrameRate;
346 Объявляет — FFrameNumber StartOffset;
347 Объявляет — FFrameNumber Start;
348 Объявляет — FFrameNumber End;
351 Если (!GetClipItemNodeData(InClipItemNode, ClipItemName, ClipItemId, MasterClipId, LoggingInfoNode, LogNote, Filename, FrameRate, StartOffset, Start, End))
353   Возвращает false
357 Если (!bCurrImportAudioTrackIsStereoChannel && GetAudioClipItemNodeChannel(InClipItemNode, ClipItemId) == 2)
359   Записывает в bCurrImportAudioTrackIsStereoChannel значение true
363 Если (bCurrImportAudioTrackIsStereoChannel)
365   Возвращает true
369 Если (!LoggingInfoNode.IsValid() && !MasterClipId.IsEmpty())
371   Вызывает GetMasterClipLoggingNode(MasterClipId, LoggingInfoNode)
374   Если (LoggingInfoNode.IsValid())
376     Если (!LoggingInfoNode->GetChildValue<FString>("lognote", LogNote, ENodeInherit::NoInherit, ENodeReference::NoReferences))
378       Записывает в LogNote значение TEXT("")
384 Объявляет — TSharedPtr<FFCPXMLImportAudioMetadata> AudioMetadata = GetAudioMetadataObject(LogNote, MasterClipId);
387 Объявляет — TSharedPtr<FMovieSceneImportAudioSectionData> AudioSectionData = nullptr;
388 Объявляет — TSharedPtr<FMovieSceneImportAudioData> AudioData = nullptr;
389 Если (AudioMetadata.IsValid())
391   Если (!GetNextAudioSection(AudioMetadata, AudioData, AudioSectionData))
393     Возвращает false
397 Если (AudioSectionData.IsValid())
399   Если (CurrAudioData.IsValid() && CurrAudioData->MovieSceneTrack != nullptr && AudioData.IsValid() && AudioData->MovieSceneTrack != nullptr && CurrAudioData->MovieSceneTrack->GetFullName() != AudioData->MovieSceneTrack->GetFullName())
404     Если (!ImportData->MoveAudioSection(AudioSectionData, AudioData, CurrAudioData, CurrAudioTrackRowIndex))
406       Возвращает false
410   Если (!ImportData->SetAudioSection(AudioSectionData, CurrAudioTrackRowIndex, FrameRate, Start, End, StartOffset))
412     Возвращает false
415 Иначе
417   Объявляет — bool bUseSoundPathName = (AudioMetadata.IsValid() && !AudioMetadata->SoundPathName.IsEmpty());
418   Объявляет — FString SoundWaveName = bUseSoundPathName ? AudioMetadata->SoundPathName : Filename;
419   Если (!SoundWaveName.IsEmpty())
422     Записывает в AudioSectionData значение ImportData->CreateAudioSection(SoundWaveName, bUseSoundPathName, CurrAudioData, CurrAudioTrackRowIndex, FrameRate, Start, End, StartOffset)
423     Если (!AudioSectionData.IsValid())
425       Возвращает false
431 Если (LoggingInfoNode.IsValid() && AudioSectionData.IsValid())
433   Вызывает ImportSectionMetaData(LoggingInfoNode, AudioSectionData->AudioSection)
436 Возвращает true
```

<a id="sym-1062489"></a>

## FFCPXMLImportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 439 · function

```
bool FFCPXMLImportVisitor::VisitNode(TSharedRef<FFCPXMLFileNode> InFileNode)
```

Возвращает результат InFileNode->VisitChildren с аргументами *this, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–443

```
442 Возвращает InFileNode->VisitChildren(*this, true)
```

<a id="sym-1062490"></a>

## FFCPXMLImportVisitor::GetClipItemNodeData

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 446 · function

```
bool FFCPXMLImportVisitor::GetClipItemNodeData(TSharedRef<FFCPXMLClipItemNode> InClipItemNode,FString & OutClipItemName,FString & OutClipItemId,FString & OutMasterClipId,TSharedPtr<FFCPXMLNode> & OutLoggingInfoNode,FString & OutLogNote,FString & OutFilename,FFrameRate & OutFrameRate,FFrameNumber & OutStartOffset,FFrameNumber & OutStart,FFrameNumber & OutEnd)
```

AST · строки 446–541

```
451 Если (!InClipItemNode->GetChildValue("name", OutClipItemName, ENodeInherit::NoInherit) || OutClipItemName.IsEmpty())
453   Возвращает false
457 Если (!InClipItemNode->GetAttributeValue("id", OutClipItemId) || OutClipItemId.IsEmpty())
459   Возвращает false
463 Если (!InClipItemNode->GetChildValue<FString>("masterclipid", OutMasterClipId, ENodeInherit::NoInherit))
465   Записывает в OutMasterClipId значение TEXT("")
469 Записывает в OutLoggingInfoNode значение InClipItemNode->GetChildNode("logginginfo", ENodeInherit::NoInherit, ENodeReference::NoReferences)
472 Если (OutLoggingInfoNode.IsValid())
474   Если (!OutLoggingInfoNode->GetChildValue<FString>("lognote", OutLogNote, ENodeInherit::NoInherit, ENodeReference::NoReferences))
476     Записывает в OutLogNote значение TEXT("")
481 Объявляет — int32 FrameRateTimebase = 0;
482 Если (!InClipItemNode->GetChildSubValue<int32>("rate", "timebase", FrameRateTimebase, ENodeInherit::CheckInherit))
484   Возвращает false
487 Объявляет — bool bFrameRateIsNTSC = false;
488 Если (!InClipItemNode->GetChildSubValue<bool>("rate", "ntsc", bFrameRateIsNTSC, ENodeInherit::CheckInherit))
490   Записывает в bFrameRateIsNTSC значение false
494 Объявляет — int32 StartVal = 0;
495 Если (!InClipItemNode->GetChildValue("start", StartVal, ENodeInherit::NoInherit))
497   Возвращает false
499 Объявляет — FFrameNumber StartFrame = StartVal;
502 Объявляет — int32 EndVal = 0;
503 Если (!InClipItemNode->GetChildValue("end", EndVal, ENodeInherit::NoInherit))
505   Возвращает false
509 Объявляет — int32 InVal = 0;
510 Объявляет — bool bInDefault = false;
511 Если (!InClipItemNode->GetChildValue("in", InVal, ENodeInherit::NoInherit))
513   Записывает в bInDefault значение true
517 Объявляет — int32 OutVal = 0;
518 Объявляет — bool bOutDefault = false;
519 Если (!InClipItemNode->GetChildValue("out", OutVal, ENodeInherit::NoInherit))
521   Записывает в bOutDefault значение true
524 Объявляет — uint32 Numerator = static_cast<uint32>(FrameRateTimebase);
525 Записывает в OutFrameRate значение FFrameRate(Numerator, 1)
526 Записывает в OutStartOffset значение bInDefault ? 0 : InVal
527 Записывает в OutStart значение StartVal
528 Записывает в OutEnd значение EndVal
530 Объявляет — TSharedPtr<FFCPXMLNode> LinkNode = InClipItemNode->GetChildNode("file", ENodeInherit::NoInherit, ENodeReference::CheckReferences);
531 Если (LinkNode.IsValid())
533   Объявляет — TSharedPtr<FFCPXMLNode> NameNode = LinkNode->GetChildNode("name", ENodeInherit::NoInherit, ENodeReference::CheckReferences);
534   Если (NameNode.IsValid())
536     Вызывает NameNode->GetContent(OutFilename)
540 Возвращает true
```

<a id="sym-1062491"></a>

## FFCPXMLImportVisitor::GetAudioClipItemNodeChannel

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 543 · function

```
int32 FFCPXMLImportVisitor::GetAudioClipItemNodeChannel(TSharedRef<FFCPXMLClipItemNode> InClipItemNode,const FString & InClipItemId)
```

AST · строки 543–557

```
545 Объявляет — TSharedPtr<FFCPXMLNode> LinkNode = InClipItemNode->GetChildNode("link", ENodeInherit::NoInherit, ENodeReference::NoReferences);
546 Если (LinkNode.IsValid())
548   Объявляет — TSharedPtr<FFCPXMLNode>LinkClipRefNode = LinkNode->GetChildNode("linkclipref", ENodeInherit::NoInherit, ENodeReference::NoReferences);
549   Если (LinkClipRefNode.IsValid())
551     Объявляет — FString CompareClipItemId;
552     Вызывает LinkClipRefNode->GetContent(CompareClipItemId)
553     Возвращает (InClipItemId == CompareClipItemId) ? 1 : 2
556 Возвращает 1
```

<a id="sym-1062492"></a>

## FFCPXMLImportVisitor::ConstructAudioTrackList

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 559 · function

```
bool FFCPXMLImportVisitor::ConstructAudioTrackList()
```

AST · строки 559–578

```
561 Если (!ImportData->MovieSceneData.IsValid())
563   Возвращает false
566 Перебор — for (TSharedPtr<FMovieSceneImportAudioData> AudioData : ImportData->MovieSceneData->AudioData)
568   Перебор — for (TSharedPtr<FMovieSceneImportAudioTrackData> AudioTrackData : AudioData->AudioTracks)
570     Если (AudioTrackData.IsValid())
572       Объявляет — TSharedPtr<FFCPXMLImportAudioTrackListItem> ListItem = MakeShared<FFCPXMLImportAudioTrackListItem>(AudioData, AudioTrackData->RowIndex);
573       Вызывает AudioTrackList.Add(ListItem)
577 Возвращает true
```

<a id="sym-1062493"></a>

## FFCPXMLImportVisitor::AddMasterClipCinematicSectionPathName

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 581 · function

```
bool FFCPXMLImportVisitor::AddMasterClipCinematicSectionPathName(const FString & InMasterClipIdName,const FString & InSectionPathName)
```

AST · строки 581–590

```
583 Если (MasterClipCinematicSectionMap.Contains(InMasterClipIdName))
585   Возвращает false
588 Вызывает MasterClipCinematicSectionMap.Add(InMasterClipIdName, InSectionPathName)
589 Возвращает true
```

<a id="sym-1062494"></a>

## FFCPXMLImportVisitor::GetMasterClipCinematicSectionPathName

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 593 · function

```
bool FFCPXMLImportVisitor::GetMasterClipCinematicSectionPathName(const FString & InMasterClipIdName,FString & OutSectionPathName) const
```

AST · строки 593–603

```
595 Объявляет — const FString* Name = MasterClipCinematicSectionMap.Find(InMasterClipIdName);
596 Если (Name == nullptr)
598   Возвращает false
601 Записывает в OutSectionPathName значение *Name
602 Возвращает true
```

<a id="sym-1062495"></a>

## FFCPXMLImportVisitor::GetCinematicSectionPathName

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 606 · function

```
FString FFCPXMLImportVisitor::GetCinematicSectionPathName(const FString & InMetadata,const FString & InMasterClipId)
```

AST · строки 606–630

```
608 Если (!InMetadata.IsEmpty())
610   Объявляет — FString SectionPathName(TEXT(""));
611   Если (GetCinematicSectionPathNameFromMetadata(InMetadata, SectionPathName))
613     Если (!InMasterClipId.IsEmpty())
615       Вызывает AddMasterClipCinematicSectionPathName(InMasterClipId, SectionPathName)
617     Возвращает SectionPathName
621 Если (!InMasterClipId.IsEmpty())
623   Объявляет — FString SectionPathName(TEXT(""));
624   Если (GetMasterClipCinematicSectionPathName(InMasterClipId, SectionPathName))
626     Возвращает SectionPathName
629 Возвращает TEXT("")
```

<a id="sym-1062496"></a>

## FFCPXMLImportVisitor::AddMasterClipAudioMetadata

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 633 · function

```
bool FFCPXMLImportVisitor::AddMasterClipAudioMetadata(const FString & InMasterClipIdName,TSharedPtr<FFCPXMLImportAudioMetadata> InAudioMetadata)
```

AST · строки 633–643

```
635 Если (MasterClipAudioSectionMap.Contains(InMasterClipIdName))
637   Возвращает false
640 Вызывает MasterClipAudioSectionMap.Add(InMasterClipIdName, InAudioMetadata)
642 Возвращает true
```

<a id="sym-1062497"></a>

## FFCPXMLImportVisitor::GetMasterClipAudioMetadata

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 646 · function

```
bool FFCPXMLImportVisitor::GetMasterClipAudioMetadata(const FString & InMasterClipIdName,TSharedPtr<FFCPXMLImportAudioMetadata> & OutAudioMetadata) const
```

AST · строки 646–656

```
648 Объявляет — const TSharedPtr<FFCPXMLImportAudioMetadata>* AudioMetadata = MasterClipAudioSectionMap.Find(InMasterClipIdName);
649 Если (AudioMetadata == nullptr)
651   Возвращает false
654 Записывает в OutAudioMetadata значение *AudioMetadata
655 Возвращает true
```

<a id="sym-1062498"></a>

## FFCPXMLImportVisitor::GetAudioMetadataObject

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 659 · function

```
TSharedPtr<FFCPXMLImportAudioMetadata> FFCPXMLImportVisitor::GetAudioMetadataObject(const FString & InLogNote,const FString & InMasterClipId)
```

AST · строки 659–686

```
664 Объявляет — TSharedPtr<FFCPXMLImportAudioMetadata> AudioMetadata = nullptr;
666 Если (!InMasterClipId.IsEmpty())
668   Вызывает GetMasterClipAudioMetadata(InMasterClipId, AudioMetadata)
669   Если (AudioMetadata.IsValid())
671     Возвращает AudioMetadata
675 Если (!InLogNote.IsEmpty())
677   Вызывает GetAudioFromMetadata(InLogNote, AudioMetadata)
679   Если (!InMasterClipId.IsEmpty() && AudioMetadata.IsValid())
681     Вызывает AddMasterClipAudioMetadata(InMasterClipId, AudioMetadata)
685 Возвращает AudioMetadata
```

<a id="sym-1062499"></a>

## FFCPXMLImportVisitor::GetNextAudioSection

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 689 · function

```
bool FFCPXMLImportVisitor::GetNextAudioSection(TSharedPtr<FFCPXMLImportAudioMetadata> InAudioMetadata,TSharedPtr<FMovieSceneImportAudioData> & OutAudioData,TSharedPtr<FMovieSceneImportAudioSectionData> & OutAudioSectionData)
```

AST · строки 689–715

```
691 Если (!InAudioMetadata.IsValid())
693   Возвращает false
697 Объявляет — FString AudioSectionPathName{ TEXT("") };
698 Перебор — for (TSharedPtr<FFCPXMLImportAudioSectionMetadata> Section : InAudioMetadata->AudioSections)
700   Если (Section.IsValid() && !Section->bAudioSectionUpdated)
702     Записывает в AudioSectionPathName значение Section->AudioSectionPathName
703     Записывает в Section->bAudioSectionUpdated значение true
704     Выходит из ближайшего цикла или switch — break;
709 Если (!AudioSectionPathName.IsEmpty())
711   Записывает в OutAudioSectionData значение ImportData->FindAudioSection(AudioSectionPathName, OutAudioData)
714 Возвращает true
```

<a id="sym-1062500"></a>

## FFCPXMLImportVisitor::AddMasterClipLoggingNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 717 · function

```
bool FFCPXMLImportVisitor::AddMasterClipLoggingNode(const FString & InMasterClipName,TSharedPtr<FFCPXMLNode> InLoggingInfoNode)
```

AST · строки 717–726

```
719 Если (MasterClipLoggingNodeMap.Contains(InMasterClipName))
721   Возвращает false
724 Вызывает MasterClipLoggingNodeMap.Add(InMasterClipName, InLoggingInfoNode)
725 Возвращает true
```

<a id="sym-1062501"></a>

## FFCPXMLImportVisitor::GetMasterClipLoggingNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 728 · function

```
bool FFCPXMLImportVisitor::GetMasterClipLoggingNode(const FString & InMasterClipName,TSharedPtr<FFCPXMLNode> & OutLoggingInfoNode) const
```

AST · строки 728–738

```
730 Объявляет — const TSharedPtr<FFCPXMLNode>* LoggingNode = MasterClipLoggingNodeMap.Find(InMasterClipName);
731 Если (LoggingNode == nullptr)
733   Возвращает false
736 Записывает в OutLoggingInfoNode значение *LoggingNode
737 Возвращает true
```

<a id="sym-1062502"></a>

## FFCPXMLImportVisitor::SetMetaDataValue

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 740 · function

```
bool FFCPXMLImportVisitor::SetMetaDataValue(TSharedPtr<FFCPXMLNode> InNode,const FString & InElement,FMetaData & InMetaData,const UMovieSceneSection * InSection) const
```

AST · строки 740–754

```
742 Если (!InNode.IsValid() || InSection == nullptr)
744   Возвращает false
747 Объявляет — FString Value;
748 Вызывает InNode->GetChildValue(InElement, Value, ENodeInherit::NoInherit, ENodeReference::NoReferences)
749 Если (!Value.IsEmpty())
751   Вызывает InMetaData.SetValue(InSection, *InElement, *Value)
753 Возвращает true
```

<a id="sym-1062503"></a>

## FFCPXMLImportVisitor::ImportSectionMetaData

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 757 · function

```
bool FFCPXMLImportVisitor::ImportSectionMetaData(const TSharedPtr<FFCPXMLNode> & InLoggingInfoNode,const UMovieSceneSection * InSection) const
```

AST · строки 757–775

```
759 Если (InLoggingInfoNode.IsValid())
761   Объявляет — UPackage* Package = InSection->GetOutermost();
762   Вызывает check(Package)
764   Объявляет — FMetaData& MetaData = Package->GetMetaData();
766   Вызывает SetMetaDataValue(InLoggingInfoNode, TEXT("description"), MetaData, InSection)
767   Вызывает SetMetaDataValue(InLoggingInfoNode, TEXT("scene"), MetaData, InSection)
768   Вызывает SetMetaDataValue(InLoggingInfoNode, TEXT("shottake"), MetaData, InSection)
769   Вызывает SetMetaDataValue(InLoggingInfoNode, TEXT("good"), MetaData, InSection)
770   Вызывает SetMetaDataValue(InLoggingInfoNode, TEXT("originalvideofilename"), MetaData, InSection)
771   Вызывает SetMetaDataValue(InLoggingInfoNode, TEXT("originalaudiofilename"), MetaData, InSection)
774 Возвращает true
```

<a id="sym-1062504"></a>

## FFCPXMLImportVisitor::ParseMetadata

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 778 · function

```
bool FFCPXMLImportVisitor::ParseMetadata(const FString & InMetadata,const FString & InKey,FString & OutValue,FString & OutMetadata) const
```

AST · строки 778–796

```
780 Объявляет — FString A{ TEXT("") };
781 Объявляет — FString B{ TEXT("") };
782 Объявляет — FString C{ TEXT("") };
784 Если (InMetadata.Split(InKey, &A, &B))
786   Если (B.Split(TEXT("="), &A, &C))
788     Если (C.Split(TEXT("]"), &A, &OutMetadata))
790       Записывает в OutValue значение A.TrimStartAndEnd()
791       Возвращает true
795 Возвращает false
```

<a id="sym-1062505"></a>

## FFCPXMLImportVisitor::ParseMetadata

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 799 · function

```
bool FFCPXMLImportVisitor::ParseMetadata(const FString & InMetadata,const FString & InKey,FString & OutValue) const
```

AST · строки 799–803

```
801 Объявляет — FString MetadataRemaining{ TEXT("") };
802 Возвращает ParseMetadata(InMetadata, InKey, OutValue, MetadataRemaining)
```

<a id="sym-1062506"></a>

## FFCPXMLImportVisitor::GetCinematicSectionPathNameFromMetadata

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 806 · function

```
bool FFCPXMLImportVisitor::GetCinematicSectionPathNameFromMetadata(const FString & InMetadata,FString & OutSectionObjectName) const
```

AST · строки 806–809

```
808 Возвращает ParseMetadata(InMetadata, TEXT("UEShotSection"), OutSectionObjectName)
```

<a id="sym-1062507"></a>

## FFCPXMLImportVisitor::GetCinematicSectionHandleFramesFromMetadata

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 812 · function

```
bool FFCPXMLImportVisitor::GetCinematicSectionHandleFramesFromMetadata(const FString & InMetadata,int32 & OutHandleFrames) const
```

AST · строки 812–821

```
814 Объявляет — FString HandleFrameData;
815 Объявляет — bool bSuccess = ParseMetadata(InMetadata, TEXT("UEShotHandleFrames"), HandleFrameData);
816 Если (bSuccess)
818   Записывает в OutHandleFrames значение FCString::Atoi(*HandleFrameData)
820 Возвращает bSuccess
```

<a id="sym-1062508"></a>

## FFCPXMLImportVisitor::GetCinematicSectionStartOffsetFromMetadata

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 824 · function

```
bool FFCPXMLImportVisitor::GetCinematicSectionStartOffsetFromMetadata(const FString & InMetadata,int32 & OutStartOffset) const
```

AST · строки 824–833

```
826 Объявляет — FString StartOffsetData;
827 Объявляет — bool bSuccess = ParseMetadata(InMetadata, TEXT("UEShotStartOffset"), StartOffsetData);
828 Если (bSuccess)
830   Записывает в OutStartOffset значение FCString::Atoi(*StartOffsetData)
832 Возвращает bSuccess
```

<a id="sym-1062509"></a>

## FFCPXMLImportVisitor::GetAudioFromMetadata

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.cpp, строка 836 · function

```
bool FFCPXMLImportVisitor::GetAudioFromMetadata(const FString & InMetadata,TSharedPtr<FFCPXMLImportAudioMetadata> & OutAudioMetadata) const
```

AST · строки 836–862

```
838 Объявляет — FString Metadata1{ TEXT("") };
839 Объявляет — FString SoundWavePathName;
840 Объявляет — bool bSuccess = ParseMetadata(InMetadata, TEXT("UESoundWave"), SoundWavePathName, Metadata1);
841 Записывает в OutAudioMetadata значение MakeShared<FFCPXMLImportAudioMetadata>(SoundWavePathName)
843 Если (bSuccess)
845   Объявляет — FString Metadata2{ TEXT("") };
846   Объявляет — FString AudioSectionTopLevel{ TEXT("") };
847   Записывает в bSuccess значение ParseMetadata(Metadata1, TEXT("UEAudioSectionTopLevel"), AudioSectionTopLevel, Metadata2)
849   Если (bSuccess)
851     Объявляет — FString AudioSection{ TEXT("") };
852     Цикл с условием — while (ParseMetadata(Metadata2, TEXT("UEAudioSection"), AudioSection, Metadata1))
854       Объявляет — FString AudioSectionPathName = AudioSectionTopLevel + TEXT(".") + AudioSection;
855       Объявляет — TSharedPtr<FFCPXMLImportAudioSectionMetadata> AudioSectionMetadata = MakeShared<FFCPXMLImportAudioSectionMetadata>(AudioSectionPathName);
856       Вызывает OutAudioMetadata->AudioSections.Add(AudioSectionMetadata)
857       Записывает в Metadata2 значение Metadata1
861 Возвращает true
```

<a id="sym-1062510"></a>

## FFCPXMLImportAudioTrackListItem::FFCPXMLImportAudioTrackListItem

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 14 · function

```
FFCPXMLImportAudioTrackListItem::FFCPXMLImportAudioTrackListItem(TSharedPtr<FMovieSceneImportAudioData> InAudioTrackData,int InRowIndex)
```

AST · строки 14–14

```
14 Инициализирует — : AudioTrackData(InAudioTrackData), RowIndex(InRowIndex)
14 Пустое тело функции.
```

<a id="sym-1062511"></a>

## FFCPXMLImportAudioSectionMetadata::FFCPXMLImportAudioSectionMetadata

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 22 · function

```
FFCPXMLImportAudioSectionMetadata::FFCPXMLImportAudioSectionMetadata(const FString & InAudioSectionPathName)
```

AST · строки 22–22

```
22 Инициализирует — : AudioSectionPathName(InAudioSectionPathName), bAudioSectionUpdated(false)
22 Пустое тело функции.
```

<a id="sym-1062512"></a>

## FFCPXMLImportAudioMetadata::FFCPXMLImportAudioMetadata

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 30 · function

```
FFCPXMLImportAudioMetadata::FFCPXMLImportAudioMetadata(const FString & InSoundPathName)
```

AST · строки 30–30

```
30 Инициализирует — : SoundPathName(InSoundPathName)
30 Пустое тело функции.
```

<a id="sym-1062513"></a>

## FFCPXMLImportAudioMetadata::FFCPXMLImportAudioMetadata

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 31 · function

```
FFCPXMLImportAudioMetadata::FFCPXMLImportAudioMetadata()
```

AST · строки 31–31

```
31 Инициализирует — : SoundPathName(TEXT(""))
31 Пустое тело функции.
```

<a id="sym-1062514"></a>

## FFCPXMLImportVisitor::FFCPXMLImportVisitor

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 43 · prototype

```
FFCPXMLImportVisitor::FFCPXMLImportVisitor(TSharedRef<FMovieSceneImportData> InImportData,TSharedRef<FMovieSceneTranslatorContext> InImportContext)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062477)

Комментарий исходника

```
Constructor
```

<a id="sym-1062515"></a>

## FFCPXMLImportVisitor::~FFCPXMLImportVisitor

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 45 · prototype

```
FFCPXMLImportVisitor::~FFCPXMLImportVisitor()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062478)

Комментарий исходника

```
Destructor
```

<a id="sym-1062516"></a>

## FFCPXMLImportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 49 · prototype

```
bool FFCPXMLImportVisitor::VisitNode(TSharedRef<FFCPXMLBasicNode> InBasicNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062479)

Комментарий исходника

```
Called when visiting a FFCPXMLBasicNode during visitor traversal.
```

<a id="sym-1062517"></a>

## FFCPXMLImportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 51 · prototype

```
bool FFCPXMLImportVisitor::VisitNode(TSharedRef<FFCPXMLXmemlNode> InXmemlNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062480)

Комментарий исходника

```
Called when visiting a FFCPXMLMemlNode during visitor traversal.
```

<a id="sym-1062518"></a>

## FFCPXMLImportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 53 · prototype

```
bool FFCPXMLImportVisitor::VisitNode(TSharedRef<FFCPXMLSequenceNode> InSequenceNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062481)

Комментарий исходника

```
Called when visiting a FFCPXMLSequenceNode during visitor traversal.
```

<a id="sym-1062519"></a>

## FFCPXMLImportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 55 · prototype

```
bool FFCPXMLImportVisitor::VisitNode(TSharedRef<FFCPXMLVideoNode> InVideoNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062482)

Комментарий исходника

```
Called when visiting a FFCPXMLVideoNode during visitor traversal.
```

<a id="sym-1062520"></a>

## FFCPXMLImportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 57 · prototype

```
bool FFCPXMLImportVisitor::VisitNode(TSharedRef<FFCPXMLAudioNode> InAudioNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062483)

Комментарий исходника

```
Called when visiting a FFCPXMLAudioNode during visitor traversal.
```

<a id="sym-1062521"></a>

## FFCPXMLImportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 59 · prototype

```
bool FFCPXMLImportVisitor::VisitNode(TSharedRef<FFCPXMLTrackNode> InTrackNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062484)

Комментарий исходника

```
Called when visiting a FFCPXMLTrackNode during visitor traversal.
```

<a id="sym-1062522"></a>

## FFCPXMLImportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 61 · prototype

```
bool FFCPXMLImportVisitor::VisitNode(TSharedRef<FFCPXMLClipNode> InClipNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062485)

Комментарий исходника

```
Called when visiting a FFCPXMLClipNode during visitor traversal.
```

<a id="sym-1062523"></a>

## FFCPXMLImportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 63 · prototype

```
bool FFCPXMLImportVisitor::VisitNode(TSharedRef<FFCPXMLClipItemNode> InClipItemNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062486)

Комментарий исходника

```
Called when visiting a FFCPXMLClipItemNode during visitor traversal.
```

<a id="sym-1062524"></a>

## FFCPXMLImportVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 65 · prototype

```
bool FFCPXMLImportVisitor::VisitNode(TSharedRef<FFCPXMLFileNode> InFileNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062489)

Комментарий исходника

```
Called when visiting a FFCPXMLFileNode during visitor traversal.
```

<a id="sym-1062525"></a>

## FFCPXMLImportVisitor::VisitVideoClipItemNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 69 · prototype

```
bool FFCPXMLImportVisitor::VisitVideoClipItemNode(TSharedRef<FFCPXMLClipItemNode> InClipItemNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062487)

Комментарий исходника

```
Called when visiting a video FFCPXMLClipItemNode during visitor traversal.
```

<a id="sym-1062526"></a>

## FFCPXMLImportVisitor::VisitAudioClipItemNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 71 · prototype

```
bool FFCPXMLImportVisitor::VisitAudioClipItemNode(TSharedRef<FFCPXMLClipItemNode> InClipItemNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062488)

Комментарий исходника

```
Called when visiting an audio FFCPXMLClipItemNode during visitor traversal.
```

<a id="sym-1062527"></a>

## FFCPXMLImportVisitor::GetClipItemNodeData

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 73 · prototype

```
bool FFCPXMLImportVisitor::GetClipItemNodeData(TSharedRef<FFCPXMLClipItemNode> InClipItemNode,FString & OutClipItemName,FString & OutClipItemId,FString & OutMasterClipId,TSharedPtr<FFCPXMLNode> & OutLoggingInfoNode,FString & OutLogNote,FString & OutFilename,FFrameRate & OutFrameRate,FFrameNumber & StartOffset,FFrameNumber & Start,FFrameNumber & End)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062490)

Комментарий исходника

```
Get clipitem node data used by both video and audio clipitems
```

<a id="sym-1062528"></a>

## FFCPXMLImportVisitor::GetAudioClipItemNodeChannel

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 76 · prototype

```
int32 FFCPXMLImportVisitor::GetAudioClipItemNodeChannel(TSharedRef<FFCPXMLClipItemNode> InClipItemNode,const FString & InClipItemId)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062491)

Комментарий исходника

```
Query which channel audio clipitem node represents
```

<a id="sym-1062529"></a>

## FFCPXMLImportVisitor::ConstructAudioTrackList

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 79 · prototype

```
bool FFCPXMLImportVisitor::ConstructAudioTrackList()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062492)

Комментарий исходника

```
Construct list of audio tracks and row indexes
```

<a id="sym-1062530"></a>

## FFCPXMLImportVisitor::AddMasterClipCinematicSectionPathName

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 82 · prototype

```
bool FFCPXMLImportVisitor::AddMasterClipCinematicSectionPathName(const FString & InMasterClipIdName,const FString & InSectionPathName)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062493)

Комментарий исходника

```
Add entry to master cinematic clip section name map
```

<a id="sym-1062531"></a>

## FFCPXMLImportVisitor::GetMasterClipCinematicSectionPathName

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 84 · prototype

```
bool FFCPXMLImportVisitor::GetMasterClipCinematicSectionPathName(const FString & InMasterClipIdName,FString & OutSectionPathName) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062494)

Комментарий исходника

```
Query master cinematic clip section name map
```

<a id="sym-1062532"></a>

## FFCPXMLImportVisitor::GetCinematicSectionPathName

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 86 · prototype

```
FString FFCPXMLImportVisitor::GetCinematicSectionPathName(const FString & InMetadata,const FString & InMasterClipId)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062495)

Комментарий исходника

```
Get cinematic section path name based on node metadata and masterclip id
```

<a id="sym-1062533"></a>

## FFCPXMLImportVisitor::AddMasterClipAudioMetadata

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 89 · prototype

```
bool FFCPXMLImportVisitor::AddMasterClipAudioMetadata(const FString & InMasterClipIdName,TSharedPtr<FFCPXMLImportAudioMetadata> InAudioMetadata)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062496)

Комментарий исходника

```
Add entry to master clip audio section map
```

<a id="sym-1062534"></a>

## FFCPXMLImportVisitor::GetMasterClipAudioMetadata

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 91 · prototype

```
bool FFCPXMLImportVisitor::GetMasterClipAudioMetadata(const FString & InMasterClipIdName,TSharedPtr<FFCPXMLImportAudioMetadata> & OutAudioMetadata) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062497)

Комментарий исходника

```
Query master clip audio section map
```

<a id="sym-1062535"></a>

## FFCPXMLImportVisitor::GetAudioMetadataObject

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 93 · prototype

```
TSharedPtr<FFCPXMLImportAudioMetadata> FFCPXMLImportVisitor::GetAudioMetadataObject(const FString & InLogNote,const FString & InMasterClipId)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062498)

Комментарий исходника

```
Get audio metadata object based on log note and master clip id
```

<a id="sym-1062536"></a>

## FFCPXMLImportVisitor::GetNextAudioSection

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 95 · prototype

```
bool FFCPXMLImportVisitor::GetNextAudioSection(TSharedPtr<FFCPXMLImportAudioMetadata> InAudioMetadata,TSharedPtr<FMovieSceneImportAudioData> & OutAudioData,TSharedPtr<FMovieSceneImportAudioSectionData> & OutAudioSectionData)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062499)

Комментарий исходника

```
Get next audio section based on audio metadata
```

<a id="sym-1062537"></a>

## FFCPXMLImportVisitor::AddMasterClipLoggingNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 98 · prototype

```
bool FFCPXMLImportVisitor::AddMasterClipLoggingNode(const FString & InMasterClipIdName,TSharedPtr<FFCPXMLNode> InLoggingInfoNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062500)

Комментарий исходника

```
Add entry to metadata map
```

<a id="sym-1062538"></a>

## FFCPXMLImportVisitor::GetMasterClipLoggingNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 100 · prototype

```
bool FFCPXMLImportVisitor::GetMasterClipLoggingNode(const FString & InMasterClipIdName,TSharedPtr<FFCPXMLNode> & InLoggingInfoNode) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062501)

Комментарий исходника

```
Query master clip logging node
```

<a id="sym-1062539"></a>

## FFCPXMLImportVisitor::SetMetaDataValue

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 103 · prototype

```
bool FFCPXMLImportVisitor::SetMetaDataValue(TSharedPtr<FFCPXMLNode> InNode,const FString & InElement,FMetaData & InMetaData,const UMovieSceneSection * InSection) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062502)

Комментарий исходника

```
Helper method
```

<a id="sym-1062540"></a>

## FFCPXMLImportVisitor::ImportSectionMetaData

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 105 · prototype

```
bool FFCPXMLImportVisitor::ImportSectionMetaData(const TSharedPtr<FFCPXMLNode> & InLoggingInfoNode,const UMovieSceneSection * InSection) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062503)

Комментарий исходника

```
Import logging info metadata to sequencer section
```

<a id="sym-1062541"></a>

## FFCPXMLImportVisitor::ParseMetadata

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 108 · prototype

```
bool FFCPXMLImportVisitor::ParseMetadata(const FString & InMetadata,const FString & InKey,FString & OutValue,FString & OutMetadata) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062504)

Комментарий исходника

```
parse metadata of the format "[tag=value]", whitespace ok.
```

<a id="sym-1062542"></a>

## FFCPXMLImportVisitor::ParseMetadata

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 110 · prototype

```
bool FFCPXMLImportVisitor::ParseMetadata(const FString & InMetadata,const FString & InKey,FString & OutValue) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062505)

Комментарий исходника

```
parse metadata of the format "[tag=value]", whitespace ok.
```

<a id="sym-1062543"></a>

## FFCPXMLImportVisitor::GetCinematicSectionPathNameFromMetadata

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 112 · prototype

```
bool FFCPXMLImportVisitor::GetCinematicSectionPathNameFromMetadata(const FString & InMetadata,FString & OutSectionObjectName) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062506)

Комментарий исходника

```
Get sequencer section id from section metadata. Format is "[UEShotSection=sectionobjectname]", whitespace ok.
```

<a id="sym-1062544"></a>

## FFCPXMLImportVisitor::GetCinematicSectionHandleFramesFromMetadata

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 114 · prototype

```
bool FFCPXMLImportVisitor::GetCinematicSectionHandleFramesFromMetadata(const FString & InMetadata,int32 & OutHandleFrames) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062507)

Комментарий исходника

```
Get sequencer shot handle frames from section metadata. Format is "[UEShotHandleFrames=handleframes]", whitespace ok.
```

<a id="sym-1062545"></a>

## FFCPXMLImportVisitor::GetCinematicSectionStartOffsetFromMetadata

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 116 · prototype

```
bool FFCPXMLImportVisitor::GetCinematicSectionStartOffsetFromMetadata(const FString & InMetadata,int32 & OutStartOffset) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062508)

Комментарий исходника

```
Get sequencer shot start offset frame from section metadata. Format is "[UEShotStartOffset=startoffset]", whitespace ok.
```

<a id="sym-1062546"></a>

## FFCPXMLImportVisitor::GetAudioFromMetadata

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 118 · prototype

```
bool FFCPXMLImportVisitor::GetAudioFromMetadata(const FString & InMetadata,TSharedPtr<FFCPXMLImportAudioMetadata> & OutAudioMetadata) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062509)

Комментарий исходника

```
Get sequencer sound wave id and audio section ids from metadata. Format is "[UESoundWave=trackobjectname][UEAudioSectionTopLevel=toplevelobjectname][UEAudioSection=audiosectionobjectname]", whitespace ok.
```

<a id="sym-1062547"></a>

## FFCPXMLImportVisitor::GetMaxVideoTrackRowIndex

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 122 · function

```
int32 FFCPXMLImportVisitor::GetMaxVideoTrackRowIndex() const
```

AST · строки 122–122

```
122 Возвращает MaxVideoTrackRowIndex
```

<a id="sym-1062548"></a>

## FFCPXMLImportVisitor::GetMaxAudioTrackRowIndex

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLImport.h, строка 123 · function

```
int32 FFCPXMLImportVisitor::GetMaxAudioTrackRowIndex() const
```

AST · строки 123–123

```
123 Возвращает MaxAudioTrackRowIndex
```

<a id="sym-1062549"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMetadataExport.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogFCPXMLMetadataExporter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1062550"></a>

## FFCPXMLMetadataExportVisitor::FFCPXMLMetadataExportVisitor

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMetadataExport.cpp, строка 8 · function

```
FFCPXMLMetadataExportVisitor::FFCPXMLMetadataExportVisitor(FString InSaveFilename,TSharedRef<FMovieSceneExportData> InExportData,TSharedRef<FMovieSceneTranslatorContext> InExportContext,const FMovieSceneExportMetadata * InMovieSceneExportMetadata)
```

AST · строки 8–12

```
8 Инициализирует — : FFCPXMLExportVisitor(InSaveFilename, InExportData, InExportContext), MovieSceneExportMetadata(InMovieSceneExportMetadata)
11 Пустое тело функции.
```

<a id="sym-1062551"></a>

## FFCPXMLMetadataExportVisitor::~FFCPXMLMetadataExportVisitor

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMetadataExport.cpp, строка 14 · function

```
FFCPXMLMetadataExportVisitor::~FFCPXMLMetadataExportVisitor()
```

AST · строки 14–14

```
14 Пустое тело функции.
```

<a id="sym-1062552"></a>

## GetPreferredFormat

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMetadataExport.cpp, строка 17 · function

```
FString GetPreferredFormat(const TArray<FString> & Extensions)
```

AST · строки 17–39

```
20 Объявляет — const TArray<FString> PreferredFormats = { TEXT("MXF"), TEXT("MOV"), TEXT("AVI"), TEXT("EXR"), TEXT("PNG"), TEXT("JPEG"), TEXT("JPG") };
30 Перебор — for (const FString& Format : PreferredFormats)
32   Если (Extensions.Contains(Format))
34     Возвращает Format
38 Возвращает Extensions[0]
```

<a id="sym-1062553"></a>

## FFCPXMLMetadataExportVisitor::ConstructMasterVideoClipNodes

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMetadataExport.cpp, строка 41 · function

```
bool FFCPXMLMetadataExportVisitor::ConstructMasterVideoClipNodes(TSharedRef<FFCPXMLNode> InParentNode)
```

AST · строки 41–78

```
43 Если (!ExportData->IsExportDataValid() || !ExportData->MovieSceneData.IsValid() || !ExportData->MovieSceneData->CinematicData.IsValid())
45   Возвращает false
48 Если (!MovieSceneExportMetadata)
50   Возвращает false
54 Перебор — for (const FMovieSceneExportMetadataShot& Shot : MovieSceneExportMetadata->Shots)
56   Перебор — for (const TPair < FString, TMap<FString, FMovieSceneExportMetadataClip> >& Clip : Shot.Clips)
58     Объявляет — const TMap<FString, FMovieSceneExportMetadataClip>& ExtensionList = Clip.Value;
59     Если (ExtensionList.Num() > 0)
61       Объявляет — TArray<FString> Extensions;
62       Вызывает ExtensionList.GetKeys(Extensions)
63       Объявляет — FString PreferredFormat = GetPreferredFormat(Extensions);
64       Вызывает check(ExtensionList.Contains(PreferredFormat))
65       Объявляет — const FMovieSceneExportMetadataClip& ClipMetadata = ExtensionList[PreferredFormat];
66       Если (ClipMetadata.IsValid())
68         Если (!ConstructMasterClipNode(InParentNode, Clip.Key, Shot, ClipMetadata, Shot.HandleFrames))
70           Возвращает false
77 Возвращает true
```

<a id="sym-1062554"></a>

## FFCPXMLMetadataExportVisitor::ConstructMasterClipNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMetadataExport.cpp, строка 81 · function

```
bool FFCPXMLMetadataExportVisitor::ConstructMasterClipNode(TSharedRef<FFCPXMLNode> InParentNode,const FString & InClipName,const FMovieSceneExportMetadataShot & InShotMetadata,const FMovieSceneExportMetadataClip & InClipMetadata,const int32 HandleFrames)
```

AST · строки 81–142

```
83 Объявляет — int32 Duration = InClipMetadata.GetDuration();
84 Объявляет — int32 StartFrame = InClipMetadata.StartFrame;
92 Объявляет — int32 EndFrame = InClipMetadata.EndFrame + 1;
93 Объявляет — int32 InFrame = HandleFrames;
94 Объявляет — int32 OutFrame = InFrame + Duration;
95 Объявляет — FString SectionName = InClipName;
98 Объявляет — FString MasterClipName{ TEXT("") };
99 Вызывает GetMasterClipIdName(InClipName, MasterClipName)
101 Объявляет — TSharedRef<FFCPXMLNode> ClipNode = InParentNode->CreateChildNode(TEXT("clip"));
102 Вызывает ClipNode->AddAttribute(TEXT("id"), MasterClipName)
106 Вызывает ClipNode->CreateChildNode(TEXT("masterclipid"))->SetContent(MasterClipName)
107 Вызывает ClipNode->CreateChildNode(TEXT("ismasterclip"))->SetContent(true)
108 Вызывает ClipNode->CreateChildNode(TEXT("duration"))->SetContent(Duration)
110 Если (!ConstructRateNode(ClipNode))
112   Возвращает false
115 Вызывает ClipNode->CreateChildNode(TEXT("in"))->SetContent(InFrame)
116 Вызывает ClipNode->CreateChildNode(TEXT("out"))->SetContent(OutFrame)
117 Вызывает ClipNode->CreateChildNode(TEXT("name"))->SetContent(SectionName)
118 Объявляет — TSharedRef<FFCPXMLNode> MediaNode = ClipNode->CreateChildNode(TEXT("media"));
119 Объявляет — TSharedRef<FFCPXMLNode> VideoNode = MediaNode->CreateChildNode(TEXT("video"));
120 Объявляет — TSharedRef<FFCPXMLNode> TrackNode = VideoNode->CreateChildNode(TEXT("track"));
122 Если (!ConstructVideoClipItemNode(TrackNode, SectionName, InClipMetadata, HandleFrames, true))
124   Возвращает false
127 Объявляет — UMovieSceneCinematicShotSection* ShotSection = InShotMetadata.MovieSceneShotSection.Get();
128 Если (ShotSection)
130   Если (!ConstructLoggingInfoNode(ClipNode, ShotSection))
132     Возвращает false
136 Если (!ConstructColorInfoNode(ClipNode))
138   Возвращает false
141 Возвращает true
```

<a id="sym-1062555"></a>

## FFCPXMLMetadataExportVisitor::ConstructVideoClipItemNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMetadataExport.cpp, строка 144 · function

```
bool FFCPXMLMetadataExportVisitor::ConstructVideoClipItemNode(TSharedRef<FFCPXMLNode> InParentNode,const FString & InClipName,const FMovieSceneExportMetadataClip & InClipMetadata,const int32 HandleFrames,bool bInMasterClip)
```

AST · строки 144–205

```
147 Объявляет — TSharedRef<FFCPXMLNode> ClipItemNode = InParentNode->CreateChildNode(TEXT("clipitem"));
149 Объявляет — int32 Duration = InClipMetadata.GetDuration();
150 Объявляет — int32 StartFrame = InClipMetadata.StartFrame;
158 Объявляет — int32 EndFrame = InClipMetadata.EndFrame + 1;
159 Объявляет — int32 InFrame = HandleFrames;
160 Объявляет — int32 OutFrame = InFrame + Duration;
162 Объявляет — FString MasterClipIdName = TEXT("");
163 Вызывает GetMasterClipIdName(InClipName, MasterClipIdName)
165 Объявляет — FString ClipItemIdName{ TEXT("") };
166 Вызывает GetNextClipItemIdName(ClipItemIdName)
169 Вызывает ClipItemNode->AddAttribute(TEXT("id"), ClipItemIdName)
172 Вызывает ClipItemNode->CreateChildNode(TEXT("masterclipid"))->SetContent(MasterClipIdName)
173 Вызывает ClipItemNode->CreateChildNode(TEXT("ismasterclip"))->SetContent(bInMasterClip)
174 Вызывает ClipItemNode->CreateChildNode(TEXT("name"))->SetContent(InClipName)
175 Вызывает ClipItemNode->CreateChildNode(TEXT("enabled"))->SetContent(true)
176 Вызывает ClipItemNode->CreateChildNode(TEXT("duration"))->SetContent(Duration)
178 Если (!ConstructRateNode(ClipItemNode))
180   Возвращает false
183 Если (!bInMasterClip)
185   Вызывает ClipItemNode->CreateChildNode(TEXT("start"))->SetContent(StartFrame)
186   Вызывает ClipItemNode->CreateChildNode(TEXT("end"))->SetContent(EndFrame)
189 Вызывает ClipItemNode->CreateChildNode(TEXT("in"))->SetContent(InFrame)
190 Вызывает ClipItemNode->CreateChildNode(TEXT("out"))->SetContent(OutFrame)
192 Если (bInMasterClip)
194   Вызывает ClipItemNode->CreateChildNode(TEXT("anamorphic"))->SetContent(false)
195   Вызывает ClipItemNode->CreateChildNode(TEXT("pixelaspectratio"))->SetContent(FString(TEXT("square")))
196   Вызывает ClipItemNode->CreateChildNode(TEXT("fielddominance"))->SetContent(FString(TEXT("lower")))
199 Если (!ConstructVideoFileNode(ClipItemNode, InClipMetadata.FileName, Duration, bInMasterClip))
201   Возвращает false
204 Возвращает true
```

<a id="sym-1062556"></a>

## FFCPXMLMetadataExportVisitor::GetMasterClipIdName

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMetadataExport.cpp, строка 207 · function

```
bool FFCPXMLMetadataExportVisitor::GetMasterClipIdName(const FString & InClipName,FString & OutName)
```

AST · строки 207–224

```
209 Если (MasterClipIdMap.Num() > 0)
211   Объявляет — uint32* FoundId = MasterClipIdMap.Find(InClipName);
212   Если (FoundId != nullptr)
214     Записывает в OutName значение FString::Printf(TEXT("masterclip-%d"), *FoundId)
215     Возвращает true
219 Операция — ++MasterClipId
220 Вызывает MasterClipIdMap.Add(InClipName, MasterClipId)
221 Записывает в OutName значение FString::Printf(TEXT("masterclip-%d"), MasterClipId)
223 Возвращает true
```

<a id="sym-1062557"></a>

## FFCPXMLMetadataExportVisitor::GetFileIdName

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMetadataExport.cpp, строка 226 · function

```
bool FFCPXMLMetadataExportVisitor::GetFileIdName(const FString & InFileName,FString & OutFileIdName,bool & OutFileExists)
```

AST · строки 226–244

```
228 Если (FileIdMap.Num() > 0)
230   Объявляет — uint32* FoundFileId = FileIdMap.Find(InFileName);
231   Если (FoundFileId != nullptr)
233     Записывает в OutFileIdName значение FString::Printf(TEXT("file-%d"), *FoundFileId)
234     Записывает в OutFileExists значение true
235     Возвращает true
239 Операция — ++FileId
240 Вызывает FileIdMap.Add(InFileName, FileId)
241 Записывает в OutFileIdName значение FString::Printf(TEXT("file-%d"), FileId)
242 Записывает в OutFileExists значение false
243 Возвращает true
```

<a id="sym-1062558"></a>

## FFCPXMLMetadataExportVisitor::ConstructVideoTrackNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMetadataExport.cpp, строка 246 · function

```
bool FFCPXMLMetadataExportVisitor::ConstructVideoTrackNode(TSharedRef<FFCPXMLNode> InParentNode,const TSharedPtr<FMovieSceneExportCinematicTrackData> InCinematicTrackData,const TSharedPtr<FMovieSceneExportCinematicData> InCinematicData)
```

AST · строки 246–293

```
248 Если (!ExportData->IsExportDataValid() || !InCinematicTrackData.IsValid())
250   Возвращает false
253 Объявляет — TSharedRef<FFCPXMLNode> TrackNode = InParentNode->CreateChildNode(TEXT("track"));
255 Перебор — for (TSharedPtr<FMovieSceneExportCinematicSectionData> CinematicSection : InCinematicTrackData->CinematicSections)
257   Перебор — for (const FMovieSceneExportMetadataShot& Shot : MovieSceneExportMetadata->Shots)
259     Объявляет — UMovieSceneCinematicShotSection* ShotSection = Shot.MovieSceneShotSection.Get();
260     Если (ShotSection && ShotSection == CinematicSection->MovieSceneSection)
262       Перебор — for (const TPair < FString, TMap<FString, FMovieSceneExportMetadataClip> >& Clip : Shot.Clips)
264         Объявляет — const TMap<FString, FMovieSceneExportMetadataClip>& ExtensionList = Clip.Value;
265         Если (ExtensionList.Num() > 0)
267           Объявляет — TArray<FString> Extensions;
268           Вызывает ExtensionList.GetKeys(Extensions)
269           Объявляет — FString PreferredFormat = GetPreferredFormat(Extensions);
270           Вызывает check(ExtensionList.Contains(PreferredFormat))
271           Объявляет — const FMovieSceneExportMetadataClip& ClipMetadata = ExtensionList[PreferredFormat];
272           Если (ClipMetadata.IsValid())
274             Если (!ConstructVideoClipItemNode(TrackNode, Clip.Key, ClipMetadata, Shot.HandleFrames, false))
276               Возвращает false
281       Выходит из ближайшего цикла или switch — break;
286 Объявляет — TSharedRef<FFCPXMLNode> EnabledNode = TrackNode->CreateChildNode(TEXT("enabled"));
287 Вызывает EnabledNode->SetContent(true)
289 Объявляет — TSharedRef<FFCPXMLNode> LockedNode = TrackNode->CreateChildNode(TEXT("locked"));
290 Вызывает LockedNode->SetContent(false)
292 Возвращает true
```

<a id="sym-1062559"></a>

## FFCPXMLMetadataExportVisitor::ConstructVideoFileNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMetadataExport.cpp, строка 295 · function

```
bool FFCPXMLMetadataExportVisitor::ConstructVideoFileNode(TSharedRef<FFCPXMLNode> InParentNode,const FString & InFileName,int32 Duration,bool bInMasterClip)
```

AST · строки 295–345

```
297 Если (!ExportData->IsExportDataValid())
299   Возвращает false
302 Объявляет — FString FileIdName{ TEXT("") };
303 Объявляет — bool bFileExists = false;
304 Вызывает GetFileIdName(InFileName, FileIdName, bFileExists)
307 Объявляет — TSharedRef<FFCPXMLNode> FileNode = InParentNode->CreateChildNode(TEXT("file"));
308 Вызывает FileNode->AddAttribute(TEXT("id"), FileIdName)
310 Если (!bFileExists)
312   Объявляет — FString FilePathName = SaveFilePath + TEXT("/") + InFileName;
313   Объявляет — FString FilePathUrl = FString(TEXT("file://localhost/")) + FilePathName.Replace(TEXT(" "), TEXT("%20")).Replace(TEXT(":"), TEXT("%3a"));
316   Объявляет — TSharedRef<FFCPXMLNode> NameNode = FileNode->CreateChildNode(TEXT("name"));
317   Вызывает NameNode->SetContent(InFileName)
319   Объявляет — TSharedRef<FFCPXMLNode> PathUrlNode = FileNode->CreateChildNode(TEXT("pathurl"));
320   Вызывает PathUrlNode->SetContent(FilePathUrl)
322   Если (!ConstructRateNode(FileNode))
324     Возвращает false
327   Объявляет — TSharedRef<FFCPXMLNode> DurationNode = FileNode->CreateChildNode(TEXT("duration"));
328   Вызывает DurationNode->SetContent(static_cast<int32>(Duration))
330   Если (!ConstructTimecodeNode(FileNode))
332     Возвращает false
335   Объявляет — TSharedRef<FFCPXMLNode> MediaNode = FileNode->CreateChildNode(TEXT("media"));
336   Объявляет — TSharedRef<FFCPXMLNode> VideoNode = MediaNode->CreateChildNode(TEXT("video"));
338   Если (!ConstructVideoSampleCharacteristicsNode(VideoNode, ExportData->GetResX(), ExportData->GetResY()))
340     Возвращает false
344 Возвращает true
```

<a id="sym-1062560"></a>

## FFCPXMLMetadataExportVisitor::FFCPXMLMetadataExportVisitor

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMetadataExport.h, строка 15 · prototype

```
FFCPXMLMetadataExportVisitor::FFCPXMLMetadataExportVisitor(FString InSaveFilename,TSharedRef<FMovieSceneExportData> InExportData,TSharedRef<FMovieSceneTranslatorContext> InExportContext,const FMovieSceneExportMetadata * InMovieSceneExportMetadata)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062550)

Комментарий исходника

```
Constructor
```

<a id="sym-1062561"></a>

## FFCPXMLMetadataExportVisitor::~FFCPXMLMetadataExportVisitor

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMetadataExport.h, строка 17 · prototype

```
FFCPXMLMetadataExportVisitor::~FFCPXMLMetadataExportVisitor()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062551)

Комментарий исходника

```
Destructor
```

<a id="sym-1062562"></a>

## FFCPXMLMetadataExportVisitor::ConstructMasterVideoClipNodes

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMetadataExport.h, строка 20 · prototype

```
bool FFCPXMLMetadataExportVisitor::ConstructMasterVideoClipNodes(TSharedRef<FFCPXMLNode> InParentNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062553)

Комментарий исходника

```
Creates master video clip nodes.
```

<a id="sym-1062563"></a>

## FFCPXMLMetadataExportVisitor::ConstructVideoTrackNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMetadataExport.h, строка 21 · prototype

```
bool FFCPXMLMetadataExportVisitor::ConstructVideoTrackNode(TSharedRef<FFCPXMLNode> InParentNode,const TSharedPtr<FMovieSceneExportCinematicTrackData> InCinematicTrackData,const TSharedPtr<FMovieSceneExportCinematicData> InCinematicData)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062558)

<a id="sym-1062564"></a>

## FFCPXMLMetadataExportVisitor::ConstructMasterClipNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMetadataExport.h, строка 23 · prototype

```
bool FFCPXMLMetadataExportVisitor::ConstructMasterClipNode(TSharedRef<FFCPXMLNode> InParentNode,const FString & InClipName,const FMovieSceneExportMetadataShot & InShotMetadata,const FMovieSceneExportMetadataClip & InClipMetadata,const int32 HandleFrames)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062554)

<a id="sym-1062565"></a>

## FFCPXMLMetadataExportVisitor::ConstructVideoClipItemNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMetadataExport.h, строка 24 · prototype

```
bool FFCPXMLMetadataExportVisitor::ConstructVideoClipItemNode(TSharedRef<FFCPXMLNode> InParentNode,const FString & InClipName,const FMovieSceneExportMetadataClip & InClipMetadata,const int32 HandleFrames,bool bInMasterClip)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062555)

<a id="sym-1062566"></a>

## FFCPXMLMetadataExportVisitor::GetMasterClipIdName

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMetadataExport.h, строка 25 · prototype

```
bool FFCPXMLMetadataExportVisitor::GetMasterClipIdName(const FString & InClipName,FString & OutName)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062556)

<a id="sym-1062567"></a>

## FFCPXMLMetadataExportVisitor::GetFileIdName

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMetadataExport.h, строка 26 · prototype

```
bool FFCPXMLMetadataExportVisitor::GetFileIdName(const FString & InFileName,FString & OutFileIdName,bool & OutFileExists)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062557)

<a id="sym-1062568"></a>

## FFCPXMLMetadataExportVisitor::ConstructVideoFileNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMetadataExport.h, строка 27 · prototype

```
bool FFCPXMLMetadataExportVisitor::ConstructVideoFileNode(TSharedRef<FFCPXMLNode> InParentNode,const FString & InClipName,int32 Duration,bool bInMasterClip)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062559)

<a id="sym-1062569"></a>

## FFCPXMLImporter::FFCPXMLImporter

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMovieSceneTranslator.cpp, строка 26 · function

```
FFCPXMLImporter::FFCPXMLImporter()
```

AST · строки 26–29

```
27 Инициализирует — : FMovieSceneImporter()
28 Пустое тело функции.
```

<a id="sym-1062570"></a>

## FFCPXMLImporter::~FFCPXMLImporter

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMovieSceneTranslator.cpp, строка 31 · function

```
FFCPXMLImporter::~FFCPXMLImporter()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-1062571"></a>

## FFCPXMLImporter::GetFileTypeDescription

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMovieSceneTranslator.cpp, строка 35 · function

```
FText FFCPXMLImporter::GetFileTypeDescription() const
```

AST · строки 35–38

```
37 Возвращает FText::FromString(TEXT("Final Cut Pro 7 XML (*.xml)|*.xml|"))
```

<a id="sym-1062572"></a>

## FFCPXMLImporter::GetDialogTitle

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMovieSceneTranslator.cpp, строка 40 · function

```
FText FFCPXMLImporter::GetDialogTitle() const
```

Возвращает результат LOCTEXT с аргументами "ImportFCPXML", "Import FCP 7 XML from...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает LOCTEXT("ImportFCPXML", "Import FCP 7 XML from...")
```

<a id="sym-1062573"></a>

## FFCPXMLImporter::GetTransactionDescription

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMovieSceneTranslator.cpp, строка 45 · function

```
FText FFCPXMLImporter::GetTransactionDescription() const
```

Возвращает результат LOCTEXT с аргументами "ImportFCPXMLTransaction", "Import FCP 7 XML". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает LOCTEXT("ImportFCPXMLTransaction", "Import FCP 7 XML")
```

<a id="sym-1062574"></a>

## FFCPXMLImporter::GetMessageLogWindowTitle

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMovieSceneTranslator.cpp, строка 50 · function

```
FName FFCPXMLImporter::GetMessageLogWindowTitle() const
```

AST · строки 50–53

```
52 Возвращает FName(TEXT("Final Cut Pro 7 XML Import"))
```

<a id="sym-1062575"></a>

## FFCPXMLImporter::GetMessageLogLabel

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMovieSceneTranslator.cpp, строка 55 · function

```
FText FFCPXMLImporter::GetMessageLogLabel() const
```

Возвращает результат LOCTEXT с аргументами "FCPXMLImportLogLabel", "FCP 7 XML Import Log". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает LOCTEXT("FCPXMLImportLogLabel", "FCP 7 XML Import Log")
```

<a id="sym-1062576"></a>

## FFCPXMLImporter::Import

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMovieSceneTranslator.cpp, строка 60 · function

```
bool FFCPXMLImporter::Import(UMovieScene * InMovieScene,FFrameRate InFrameRate,FString InFilename,TSharedRef<FMovieSceneTranslatorContext> InContext)
```

AST · строки 60–131

```
63 Объявляет — TSharedRef<FMovieSceneImportData> ImportData = MakeShared<FMovieSceneImportData>(InMovieScene, InContext);
64 Если (!ImportData->IsImportDataValid())
66   Возвращает false
70 Объявляет — FString InString;
71 Если (!FFileHelper::LoadFileToString(InString, *InFilename))
73   Возвращает false
77 Объявляет — TSharedRef<FFCPXMLFile> FCPXMLFile = MakeShared<FFCPXMLFile>();
78 Объявляет — bool bSuccess = FCPXMLFile->LoadFile(InString, EConstructMethod::ConstructFromBuffer);
80 Если (bSuccess && FCPXMLFile->IsValidFile())
83   Объявляет — FFCPXMLImportVisitor ImportVisitor(ImportData, InContext);
84   Записывает в bSuccess значение FCPXMLFile->Accept(ImportVisitor)
87   Если (ImportData->GetCinematicData(false).IsValid())
89     Объявляет — int32 MaxVideoTrackRowIndex = ImportVisitor.GetMaxVideoTrackRowIndex();
90     Перебор — for (TSharedPtr<FMovieSceneImportCinematicSectionData> SectionData : ImportData->GetCinematicData(false)->CinematicSections)
92       Если (SectionData.IsValid())
94         Объявляет — UMovieSceneCinematicShotSection* CinematicSection = SectionData.Get()->CinematicSection;
95         Если (CinematicSection)
97           Вызывает CinematicSection->SetRowIndex(MaxVideoTrackRowIndex - CinematicSection->GetRowIndex())
102   Если (ImportData->GetAudioData().IsValid())
104     Объявляет — int32 MaxAudioTrackRowIndex = ImportVisitor.GetMaxAudioTrackRowIndex();
105     Перебор — for (TSharedPtr<FMovieSceneImportAudioSectionData> SectionData : ImportData->GetAudioData()->AudioSections)
107       Если (SectionData.IsValid())
109         Объявляет — UMovieSceneAudioSection* AudioSection = SectionData.Get()->AudioSection;
110         Если (AudioSection)
112           Вызывает AudioSection->SetRowIndex(MaxAudioTrackRowIndex - AudioSection->GetRowIndex())
120 Если (!bSuccess && !InContext->ContainsMessageType(EMessageSeverity::Error))
122   Объявляет — FText ErrorMessage = FCPXMLFile->GetLastError();
123   Если (ErrorMessage.IsEmptyOrWhitespace())
125     Записывает в ErrorMessage значение LOCTEXT("FCPXMLImportGenericError", "Generic error occurred importing Final Cut Pro 7 XML file.")
127   Вызывает InContext->AddMessage(EMessageSeverity::Error, ErrorMessage)
130 Возвращает bSuccess
```

<a id="sym-1062577"></a>

## FFCPXMLExporter::FFCPXMLExporter

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMovieSceneTranslator.cpp, строка 136 · function

```
FFCPXMLExporter::FFCPXMLExporter()
```

AST · строки 136–139

```
137 Инициализирует — : FMovieSceneExporter()
138 Пустое тело функции.
```

<a id="sym-1062578"></a>

## FFCPXMLExporter::~FFCPXMLExporter

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMovieSceneTranslator.cpp, строка 141 · function

```
FFCPXMLExporter::~FFCPXMLExporter()
```

AST · строки 141–143

```
142 Пустое тело функции.
```

<a id="sym-1062579"></a>

## FFCPXMLExporter::GetFileTypeDescription

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMovieSceneTranslator.cpp, строка 145 · function

```
FText FFCPXMLExporter::GetFileTypeDescription() const
```

AST · строки 145–148

```
147 Возвращает FText::FromString(TEXT("Final Cut Pro 7 XML (*.xml)|*.xml|"))
```

<a id="sym-1062580"></a>

## FFCPXMLExporter::GetDialogTitle

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMovieSceneTranslator.cpp, строка 150 · function

```
FText FFCPXMLExporter::GetDialogTitle() const
```

Возвращает результат LOCTEXT с аргументами "ExportFCPXML", "Export FCP 7 XML to...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает LOCTEXT("ExportFCPXML", "Export FCP 7 XML to...")
```

<a id="sym-1062581"></a>

## FFCPXMLExporter::GetDefaultFileExtension

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMovieSceneTranslator.cpp, строка 155 · function

```
FText FFCPXMLExporter::GetDefaultFileExtension() const
```

AST · строки 155–158

```
157 Возвращает FText::FromString(TEXT("xml"))
```

<a id="sym-1062582"></a>

## FFCPXMLExporter::GetNotificationExportFinished

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMovieSceneTranslator.cpp, строка 160 · function

```
FText FFCPXMLExporter::GetNotificationExportFinished() const
```

Возвращает результат LOCTEXT с аргументами "FCPXMLExportFinished", "FCP 7 XML Export finished". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает LOCTEXT("FCPXMLExportFinished", "FCP 7 XML Export finished")
```

<a id="sym-1062583"></a>

## FFCPXMLExporter::GetNotificationHyperlinkText

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMovieSceneTranslator.cpp, строка 165 · function

```
FText FFCPXMLExporter::GetNotificationHyperlinkText() const
```

Возвращает результат LOCTEXT с аргументами "OpenFCPXMLExportFolder", "Open FCP 7 XML Export Folder...". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает LOCTEXT("OpenFCPXMLExportFolder", "Open FCP 7 XML Export Folder...")
```

<a id="sym-1062584"></a>

## FFCPXMLExporter::GetMessageLogWindowTitle

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMovieSceneTranslator.cpp, строка 170 · function

```
FName FFCPXMLExporter::GetMessageLogWindowTitle() const
```

AST · строки 170–173

```
172 Возвращает FName(TEXT("Final Cut Pro 7 XML Export"))
```

<a id="sym-1062585"></a>

## FFCPXMLExporter::GetMessageLogLabel

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMovieSceneTranslator.cpp, строка 175 · function

```
FText FFCPXMLExporter::GetMessageLogLabel() const
```

Возвращает результат LOCTEXT с аргументами "FCPXMLExportLogLabel", "FCP 7 XML Export Log". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает LOCTEXT("FCPXMLExportLogLabel", "FCP 7 XML Export Log")
```

<a id="sym-1062586"></a>

## FFCPXMLExporter::Export

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLMovieSceneTranslator.cpp, строка 180 · function

```
bool FFCPXMLExporter::Export(const UMovieScene * InMovieScene,FString InFilenameFormat,FFrameRate InFrameRate,uint32 InResX,uint32 InResY,int32 InHandleFrames,FString InSaveFilename,TSharedRef<FMovieSceneTranslatorContext> InContext,FString InMovieExtension,const FMovieSceneExportMetadata * InMetadata)
```

AST · строки 180–232

```
183 Объявляет — FString AcceptedFormat = TEXT("{shot_name}");
184 Если (InFilenameFormat != AcceptedFormat)
186   Вызывает InContext->AddMessage(EMessageSeverity::Warning, FText::Format(LOCTEXT("FCPXMLExportFilenameFormatWarning", "FCP 7 XML export expects rendered video sequences with filename format '{0}' but most recent rendered filename format is '{1}'."), FText::FromString(AcceptedFormat), FText::FromString(InFilenameFormat)))
193 Объявляет — TSharedRef<FFCPXMLFile> FCPXMLFile = MakeShared<FFCPXMLFile>();
194 Вызывает FCPXMLFile->ConstructFile(FPaths::GetBaseFilename(InSaveFilename, true))
196 Объявляет — TSharedRef<FMovieSceneExportData> ExportData = MakeShared<FMovieSceneExportData>(InMovieScene, InFrameRate, InResX, InResY, InHandleFrames, InSaveFilename, InContext, InMovieExtension);
199 Объявляет — FFCPXMLExportVisitor* ExportVisitor;
201 Если (InMetadata)
203   Записывает в ExportVisitor значение new FFCPXMLMetadataExportVisitor(InSaveFilename, ExportData, InContext, InMetadata)
205 Иначе
207   Записывает в ExportVisitor значение new FFCPXMLExportVisitor(InSaveFilename, ExportData, InContext)
210 Объявляет — bool bSuccess = FCPXMLFile->Accept(*ExportVisitor);
211 Если (bSuccess && FCPXMLFile->IsValidFile())
214   Записывает в bSuccess значение FCPXMLFile->Save(InSaveFilename)
218 Если (!bSuccess && !InContext->ContainsMessageType(EMessageSeverity::Error))
220   Объявляет — FText Message = FCPXMLFile->GetLastError();
221   Если (Message.IsEmptyOrWhitespace())
223     Записывает в Message значение LOCTEXT("FCPXMLExportGenericError", "Generic error occurred exporting Final Cut Pro 7 XML file.")
226   Вызывает InContext->AddMessage(EMessageSeverity::Error, Message)
229 Операция — delete ExportVisitor
231 Возвращает bSuccess
```

<a id="sym-1062587"></a>

## __anon3ec1838d0111::FCPXMLStringToFloat

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 16 · function

```
bool __anon3ec1838d0111::FCPXMLStringToFloat(const FString & InValue,float & OutValue)
```

AST · строки 16–24

```
18 Если (InValue.IsNumeric())
20   Записывает в OutValue значение FCString::Atof(*InValue)
21   Возвращает true
23 Возвращает false
```

<a id="sym-1062588"></a>

## __anon3ec1838d0111::FCPXMLStringToInt

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 27 · function

```
bool __anon3ec1838d0111::FCPXMLStringToInt(const FString & InValue,int32 & OutValue)
```

AST · строки 27–38

```
29 Объявляет — int32 Index;
30 Объявляет — bool bIsInteger = InValue.IsNumeric() && !InValue.FindChar('.', Index);
31 Если (bIsInteger)
33   Записывает в OutValue значение FCString::Atoi(*InValue)
34   Возвращает true
37 Возвращает false
```

<a id="sym-1062589"></a>

## __anon3ec1838d0111::FCPXMLStringToBool

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 41 · function

```
bool __anon3ec1838d0111::FCPXMLStringToBool(const FString & InValue,bool & OutValue)
```

AST · строки 41–55

```
43 Если (InValue == FString(TEXT("TRUE")))
45   Записывает в OutValue значение true
46   Возвращает true
48 Иначе
48   Если (InValue == FString(TEXT("FALSE")))
50     Записывает в OutValue значение false
51     Возвращает true
54 Возвращает false
```

<a id="sym-1062590"></a>

## FFCPXMLAttribute::GetTag

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 59 · function

```
const FString & FFCPXMLAttribute::GetTag() const
```

Границы Ctags · строки 59–62

```
61 Возвращает Tag
```

<a id="sym-1062591"></a>

## FFCPXMLAttribute::GetValue

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 65 · function

```
const FString & FFCPXMLAttribute::GetValue() const
```

Границы Ctags · строки 65–68

```
67 Возвращает Value
```

<a id="sym-1062592"></a>

## FFCPXMLAttribute::GetValue

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 70 · function

```
bool FFCPXMLAttribute::GetValue(FString & OutValue) const
```

AST · строки 70–74

```
72 Записывает в OutValue значение Value
73 Возвращает true
```

<a id="sym-1062593"></a>

## FFCPXMLAttribute::GetValue

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 76 · function

```
bool FFCPXMLAttribute::GetValue(float & OutValue) const
```

Возвращает результат FCPXMLStringToFloat с аргументами Value, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает FCPXMLStringToFloat(Value, OutValue)
```

<a id="sym-1062594"></a>

## FFCPXMLAttribute::GetValue

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 81 · function

```
bool FFCPXMLAttribute::GetValue(int32 & OutValue) const
```

Возвращает результат FCPXMLStringToInt с аргументами Value, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает FCPXMLStringToInt(Value, OutValue)
```

<a id="sym-1062595"></a>

## FFCPXMLAttribute::GetValue

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 86 · function

```
bool FFCPXMLAttribute::GetValue(bool & OutValue) const
```

Возвращает результат FCPXMLStringToBool с аргументами Value, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает FCPXMLStringToBool(Value, OutValue)
```

<a id="sym-1062596"></a>

## FFCPXMLNode::FFCPXMLNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 92 · function

```
FFCPXMLNode::FFCPXMLNode(const FString InTag,TSharedPtr<FFCPXMLNode> InParent,TSharedPtr<FFCPXMLFile> InFile)
```

AST · строки 92–97

```
94 Записывает в Tag значение InTag
95 Записывает в Parent значение InParent
96 Записывает в ContainingFile значение InFile
```

<a id="sym-1062597"></a>

## FFCPXMLNode::Accept

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 100 · function

```
bool FFCPXMLNode::Accept(FFCPXMLNodeVisitor & NodeVisitor)
```

Возвращает результат DoAccept с аргументами NodeVisitor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает DoAccept(NodeVisitor)
```

<a id="sym-1062598"></a>

## FFCPXMLNode::VisitChildren

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 106 · function

```
bool FFCPXMLNode::VisitChildren(FFCPXMLNodeVisitor & NodeVisitor,bool VisitRefNodeChildren)
```

AST · строки 106–136

```
108 Перебор — for (TSharedPtr<FFCPXMLNode> Child : Children)
110   Если (!Child->Accept(NodeVisitor))
112     Возвращает false
116 Если (VisitRefNodeChildren)
118   Объявляет — TSharedPtr<FFCPXMLNode> RefNode = GetReferenceNode();
119   Если (RefNode.IsValid())
121     Перебор — for (TSharedPtr<FFCPXMLNode> RefChild : RefNode->Children)
125       Если (!GetChildNodeOnly(RefChild->Tag).IsValid())
127         Если (!RefChild->Accept(NodeVisitor))
129           Возвращает false
135 Возвращает true
```

<a id="sym-1062599"></a>

## FFCPXMLNode::CopyFrom

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 139 · function

```
void FFCPXMLNode::CopyFrom(FXmlNode * InNode)
```

AST · строки 139–161

```
141 Записывает в Tag значение InNode->GetTag()
142 Записывает в Content значение InNode->GetContent()
144 Объявляет — TArray<FXmlAttribute> InAttributes = InNode->GetAttributes();
145 Перебор — for (const FXmlAttribute& Attr : InAttributes)
147   Вызывает Attributes.Push(FFCPXMLAttribute(Attr.GetTag(), Attr.GetValue()))
150 Объявляет — TArray<FXmlNode*> InChildren = InNode->GetChildrenNodes();
151 Перебор — for (FXmlNode* Child : InChildren)
153   Если (Child != nullptr)
155     Объявляет — TSharedPtr<FFCPXMLFile> FilePtr = ContainingFile.Pin();
156     Объявляет — TSharedRef<FFCPXMLNode> ChildNode = FFCPXMLNode::CreateFFCPXMLNode(Child->GetTag(), AsShared(), FilePtr);
157     Вызывает ChildNode->CopyFrom(Child)
158     Вызывает Children.Push(ChildNode)
```

<a id="sym-1062600"></a>

## FFCPXMLNode::GetXmlBuffer

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 164 · function

```
void FFCPXMLNode::GetXmlBuffer(const FString & Indent,FString & Output) const
```

AST с фрагментами · строки 164–200

```
167 Обновляет Output операцией += с Indent + FString::Printf(TEXT("<%s"), *Tag)
168 Перебор — for (FFCPXMLAttribute Attribute : Attributes)
170   Объявляет — FString EscapedValue = Attribute.GetValue();
171   Вызывает EscapedValue.ReplaceInline(TEXT("&"), TEXT("&amp;"), ESearchCase::CaseSensitive)
172   Вызывает EscapedValue.ReplaceInline(TEXT("\""), TEXT("&quot;"), ESearchCase::CaseSensitive)
173   Вызывает EscapedValue.ReplaceInline(TEXT("'"), TEXT("&apos;"), ESearchCase::CaseSensitive)
174   Вызывает EscapedValue.ReplaceInline(TEXT("<"), TEXT("&lt;"), ESearchCase::CaseSensitive)
175   Вызывает EscapedValue.ReplaceInline(TEXT(">"), TEXT("&gt;"), ESearchCase::CaseSensitive)
176   Обновляет Output операцией += с FString::Printf(TEXT(" %s=\"%s\""), *Attribute.GetTag(), *EscapedValue)
180 Если (Children.Num() == 0)
182   Если (Content.Len() == 0)
184     Обновляет Output операцией += с TEXT(" />")
184     Операция — LINE_TERMINATOR
186   Иначе
188     Обновляет Output операцией += с TEXT(">") + Content + FString::Printf(TEXT("</%s>"), *Tag) + LINE_TERMINATOR
191 Иначе
193   Обновляет Output операцией += TEXT(">") с LINE_TERMINATOR
194   Перебор — for (const TSharedPtr<FFCPXMLNode> ChildNode : Children)
196     Вызывает ChildNode->GetXmlBuffer(Indent + TEXT("\t"), Output)
198   Обновляет Output операцией += с Indent + FString::Printf(TEXT("</%s>"), *Tag) + LINE_TERMINATOR
```

<a id="sym-1062601"></a>

## FFCPXMLNode::GetTag

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 202 · function

```
const FString & FFCPXMLNode::GetTag() const
```

Границы Ctags · строки 202–205

```
204 Возвращает Tag
```

<a id="sym-1062602"></a>

## FFCPXMLNode::GetContent

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 207 · function

```
const FString & FFCPXMLNode::GetContent() const
```

Границы Ctags · строки 207–210

```
209 Возвращает Content
```

<a id="sym-1062603"></a>

## FFCPXMLNode::GetContent

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 212 · function

```
bool FFCPXMLNode::GetContent(FString & OutValue) const
```

AST · строки 212–216

```
214 Записывает в OutValue значение Content
215 Возвращает true
```

<a id="sym-1062604"></a>

## FFCPXMLNode::GetContent

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 218 · function

```
bool FFCPXMLNode::GetContent(float & OutValue) const
```

Возвращает результат FCPXMLStringToFloat с аргументами Content, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает FCPXMLStringToFloat(Content, OutValue)
```

<a id="sym-1062605"></a>

## FFCPXMLNode::GetContent

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 223 · function

```
bool FFCPXMLNode::GetContent(int32 & OutValue) const
```

Возвращает результат FCPXMLStringToInt с аргументами Content, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–226

```
225 Возвращает FCPXMLStringToInt(Content, OutValue)
```

<a id="sym-1062606"></a>

## FFCPXMLNode::GetContent

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 228 · function

```
bool FFCPXMLNode::GetContent(bool & OutValue) const
```

Возвращает результат FCPXMLStringToBool с аргументами Content, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–231

```
230 Возвращает FCPXMLStringToBool(Content, OutValue)
```

<a id="sym-1062607"></a>

## FFCPXMLNode::SetContent

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 233 · function

```
void FFCPXMLNode::SetContent(const FString & InContent)
```

Выполняет присваивание Content из InContent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 233–236

```
235 Записывает в Content значение InContent
```

<a id="sym-1062608"></a>

## FFCPXMLNode::SetContent

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 238 · function

```
void FFCPXMLNode::SetContent(float InContent)
```

AST · строки 238–241

```
240 Записывает в Content значение FString::Printf(TEXT("%f"), InContent)
```

<a id="sym-1062609"></a>

## FFCPXMLNode::SetContent

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 243 · function

```
void FFCPXMLNode::SetContent(int32 InContent)
```

AST · строки 243–246

```
245 Записывает в Content значение FString::Printf(TEXT("%d"), InContent)
```

<a id="sym-1062610"></a>

## FFCPXMLNode::SetContent

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 248 · function

```
void FFCPXMLNode::SetContent(bool InContent)
```

AST · строки 248–258

```
250 Если (InContent)
252   Записывает в Content значение FString(TEXT("TRUE"))
254 Иначе
256   Записывает в Content значение FString(TEXT("FALSE"))
```

<a id="sym-1062611"></a>

## FFCPXMLNode::GetChildNodes

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 260 · function

```
const TArray<TSharedRef<FFCPXMLNode>> & FFCPXMLNode::GetChildNodes() const
```

Границы Ctags · строки 260–263

```
262 Возвращает Children
```

<a id="sym-1062612"></a>

## FFCPXMLNode::GetChildNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 265 · function

```
TSharedPtr<FFCPXMLNode> FFCPXMLNode::GetChildNode(const FString & InElement,ENodeInherit CheckInherit,ENodeReference CheckRefIds) const
```

AST · строки 265–294

```
267 Объявляет — TSharedPtr<FFCPXMLNode> Node = GetChildNodeOnly(InElement);
268 Если (Node.IsValid())
270   Возвращает Node
274 Если (CheckRefIds == ENodeReference::CheckReferences)
276   Записывает в Node значение GetChildNodeReference(InElement)
277   Если (Node.IsValid())
279     Возвращает Node
284 Если (CheckInherit == ENodeInherit::CheckInherit)
286   Объявляет — TSharedPtr<FFCPXMLNode> LockedParent(Parent.Pin());
287   Если (LockedParent.IsValid())
289     Возвращает LockedParent->GetChildNodeInherit(InElement)
293 Возвращает nullptr
```

<a id="sym-1062613"></a>

## FFCPXMLNode::GetChildNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 296 · function

```
TSharedPtr<FFCPXMLNode> FFCPXMLNode::GetChildNode(const FString & InElement,const FString & InSubElement,ENodeInherit CheckInherit,ENodeReference CheckRefIds) const
```

AST · строки 296–329

```
298 Объявляет — TSharedPtr<FFCPXMLNode> Node = GetChildNodeOnly(InElement);
299 Если (Node.IsValid())
301   Объявляет — TSharedPtr<FFCPXMLNode> SubElementNode = GetChildNodeOnly(InSubElement);
302   Если (SubElementNode.IsValid())
304     Возвращает SubElementNode
309 Если (CheckRefIds == ENodeReference::CheckReferences)
311   Записывает в Node значение GetChildNodeReference(InElement, InSubElement)
312   Если (Node.IsValid())
314     Возвращает Node
319 Если (CheckInherit == ENodeInherit::CheckInherit)
321   Объявляет — TSharedPtr<FFCPXMLNode> LockedParent(Parent.Pin());
322   Если (LockedParent.IsValid())
324     Возвращает LockedParent->GetChildNodeInherit(InElement, InSubElement)
328 Возвращает nullptr
```

<a id="sym-1062614"></a>

## FFCPXMLNode::GetChildNodeOnly

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 331 · function

```
TSharedPtr<FFCPXMLNode> FFCPXMLNode::GetChildNodeOnly(const FString & InElement) const
```

AST · строки 331–341

```
333 Перебор — for (TSharedPtr<FFCPXMLNode> Child : Children)
335   Если (Child->GetTag() == InElement)
337     Возвращает Child
340 Возвращает nullptr
```

<a id="sym-1062615"></a>

## FFCPXMLNode::GetChildNodeOnly

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 343 · function

```
TSharedPtr<FFCPXMLNode> FFCPXMLNode::GetChildNodeOnly(const FString & InElement,const FString & InSubElement) const
```

AST · строки 343–353

```
345 Перебор — for (TSharedPtr<FFCPXMLNode> Child : Children)
347   Если (Child->GetTag() == InElement)
349     Возвращает Child->GetChildNodeOnly(InSubElement)
352 Возвращает nullptr
```

<a id="sym-1062616"></a>

## FFCPXMLNode::GetReferenceNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 355 · function

```
TSharedPtr<FFCPXMLNode> FFCPXMLNode::GetReferenceNode() const
```

AST · строки 355–364

```
357 Объявляет — FString Id;
358 Если (GetAttributeValue(TEXT("id"), Id))
360   Возвращает GetReference(Tag, Id)
363 Возвращает nullptr
```

<a id="sym-1062617"></a>

## FFCPXMLNode::GetChildNodeReference

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 366 · function

```
TSharedPtr<FFCPXMLNode> FFCPXMLNode::GetChildNodeReference(const FString & InElement) const
```

AST · строки 366–374

```
368 Объявляет — TSharedPtr<FFCPXMLNode> RefNode = GetReferenceNode();
369 Если (RefNode.IsValid())
371   Возвращает RefNode->GetChildNodeOnly(InElement)
373 Возвращает nullptr
```

<a id="sym-1062618"></a>

## FFCPXMLNode::GetChildNodeReference

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 376 · function

```
TSharedPtr<FFCPXMLNode> FFCPXMLNode::GetChildNodeReference(const FString & InElement,const FString & InSubElement) const
```

AST · строки 376–388

```
378 Объявляет — TSharedPtr<FFCPXMLNode> RefNode = GetReferenceNode();
379 Если (RefNode.IsValid())
381   Объявляет — TSharedPtr<FFCPXMLNode> ElementNode = RefNode->GetChildNodeOnly(InElement);
382   Если (ElementNode.IsValid())
384     Возвращает ElementNode->GetChildNodeOnly(InSubElement)
387 Возвращает nullptr
```

<a id="sym-1062619"></a>

## FFCPXMLNode::GetChildNodeInherit

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 390 · function

```
TSharedPtr<FFCPXMLNode> FFCPXMLNode::GetChildNodeInherit(const FString & InElement) const
```

AST · строки 390–408

```
392 Объявляет — TSharedPtr<FFCPXMLNode> LockedParent(Parent.Pin());
393 Если (LockedParent.IsValid())
395   Объявляет — TSharedPtr<FFCPXMLNode> Node = LockedParent->GetChildNodeOnly(InElement);
396   Если (Node.IsValid())
398     Возвращает Node
400   Иначе
403     Возвращает LockedParent->GetChildNodeInherit(InElement)
407 Возвращает nullptr
```

<a id="sym-1062620"></a>

## FFCPXMLNode::GetChildNodeInherit

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 410 · function

```
TSharedPtr<FFCPXMLNode> FFCPXMLNode::GetChildNodeInherit(const FString & InElement,const FString & InSubElement) const
```

AST · строки 410–428

```
412 Объявляет — TSharedPtr<FFCPXMLNode> LockedParent(Parent.Pin());
413 Если (LockedParent.IsValid())
415   Объявляет — TSharedPtr<FFCPXMLNode> Node = LockedParent->GetChildNodeOnly(InElement, InSubElement);
416   Если (Node.IsValid())
418     Возвращает Node
420   Иначе
423     Возвращает LockedParent->GetChildNodeInherit(InElement, InSubElement)
427 Возвращает nullptr
```

<a id="sym-1062621"></a>

## FFCPXMLNode::AppendChildNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 430 · function

```
void FFCPXMLNode::AppendChildNode(TSharedRef<FFCPXMLNode> InNode)
```

Передаёт управление Children.Push с аргументами InNode. Сам вызов записан как отдельная инструкция.

AST · строки 430–433

```
432 Вызывает Children.Push(InNode)
```

<a id="sym-1062622"></a>

## FFCPXMLNode::CreateChildNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 435 · function

```
TSharedRef<FFCPXMLNode> FFCPXMLNode::CreateChildNode(const FString & InTag)
```

AST · строки 435–441

```
437 Объявляет — TSharedPtr<FFCPXMLFile> FilePtr = ContainingFile.Pin();
438 Объявляет — TSharedRef<FFCPXMLNode> NewNode = FFCPXMLNode::CreateFFCPXMLNode(InTag, AsShared(), FilePtr);
439 Вызывает Children.Push(NewNode)
440 Возвращает NewNode
```

<a id="sym-1062623"></a>

## FFCPXMLNode::AddAttribute

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 443 · function

```
void FFCPXMLNode::AddAttribute(const FString & InTag,const FString & InValue)
```

AST · строки 443–447

```
445 Объявляет — FFCPXMLAttribute Attr(InTag, InValue);
446 Вызывает Attributes.Push(Attr)
```

<a id="sym-1062624"></a>

## FFCPXMLNode::GetAttributes

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 449 · function

```
const TArray<FFCPXMLAttribute> & FFCPXMLNode::GetAttributes() const
```

Границы Ctags · строки 449–452

```
451 Возвращает Attributes
```

<a id="sym-1062625"></a>

## FFCPXMLNode::GetAttribute

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 454 · function

```
bool FFCPXMLNode::GetAttribute(const FString & InTag,FFCPXMLAttribute & OutAttr) const
```

AST · строки 454–466

```
456 Перебор — for (const FFCPXMLAttribute& Attr : Attributes)
458   Если (Attr.GetTag() == InTag)
460     Записывает в OutAttr значение Attr
461     Возвращает true
465 Возвращает false
```

<a id="sym-1062626"></a>

## FFCPXMLNode::AddReference

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 469 · function

```
bool FFCPXMLNode::AddReference(const FString & InElement,const FString & InId,TSharedPtr<FFCPXMLNode> InNode)
```

AST · строки 469–477

```
471 Объявляет — TSharedPtr<FFCPXMLFile> LockedFile(ContainingFile.Pin());
472 Если (LockedFile.IsValid())
474   Возвращает LockedFile->AddReference(InElement, InId, InNode)
476 Возвращает false
```

<a id="sym-1062627"></a>

## FFCPXMLNode::GetReference

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 480 · function

```
TSharedPtr<FFCPXMLNode> FFCPXMLNode::GetReference(const FString & InElement,const FString & InId) const
```

AST · строки 480–488

```
482 Объявляет — TSharedPtr<FFCPXMLFile> LockedFile(ContainingFile.Pin());
483 Если (LockedFile.IsValid())
485   Возвращает LockedFile->GetReference(InElement, InId)
487 Возвращает nullptr
```

<a id="sym-1062628"></a>

## FFCPXMLNode::CreateFFCPXMLNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 491 · function

```
TSharedRef<FFCPXMLNode> FFCPXMLNode::CreateFFCPXMLNode(FString InTag,TSharedPtr<FFCPXMLNode> InParent,TSharedPtr<FFCPXMLFile> InFile)
```

AST · строки 491–536

```
493 Если (InTag == "xmeml")
495   Объявляет — TSharedRef<FFCPXMLXmemlNode> XmemlRef = MakeShared<FFCPXMLXmemlNode>(InParent, InFile);
496   Возвращает XmemlRef
498 Иначе
498   Если (InTag == "sequence")
500     Объявляет — TSharedRef<FFCPXMLSequenceNode> SeqRef = MakeShared<FFCPXMLSequenceNode>(InParent, InFile);
501     Возвращает SeqRef
503   Иначе
503     Если (InTag == "video")
505       Объявляет — TSharedRef<FFCPXMLVideoNode> VideoRef = MakeShared<FFCPXMLVideoNode>(InParent, InFile);
506       Возвращает VideoRef
508     Иначе
508       Если (InTag == "audio")
510         Объявляет — TSharedRef<FFCPXMLAudioNode> AudioRef = MakeShared<FFCPXMLAudioNode>(InParent, InFile);
511         Возвращает AudioRef
513       Иначе
513         Если (InTag == "track")
515           Объявляет — TSharedRef<FFCPXMLTrackNode> TrackRef = MakeShared<FFCPXMLTrackNode>(InParent, InFile);
516           Возвращает TrackRef
518         Иначе
518           Если (InTag == "clip")
520             Объявляет — TSharedRef<FFCPXMLClipNode> ClipRef = MakeShared<FFCPXMLClipNode>(InParent, InFile);
521             Возвращает ClipRef
523           Иначе
523             Если (InTag == "clipitem")
525               Объявляет — TSharedRef<FFCPXMLClipItemNode> ClipItemRef = MakeShared<FFCPXMLClipItemNode>(InParent, InFile);
526               Возвращает ClipItemRef
528             Иначе
528               Если (InTag == "file")
530                 Объявляет — TSharedRef<FFCPXMLFileNode> FileRef = MakeShared<FFCPXMLFileNode>(InParent, InFile);
531                 Возвращает FileRef
534 Объявляет — TSharedRef<FFCPXMLBasicNode> BasicRef = MakeShared<FFCPXMLBasicNode>(InTag, InParent, InFile);
535 Возвращает BasicRef
```

<a id="sym-1062629"></a>

## FFCPXMLBasicNode::FFCPXMLBasicNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 538 · function

```
FFCPXMLBasicNode::FFCPXMLBasicNode(FString InTag,TSharedPtr<FFCPXMLNode> InParent,TSharedPtr<FFCPXMLFile> InFile)
```

AST · строки 538–538

```
538 Инициализирует — : FFCPXMLNode(InTag, InParent, InFile)
538 Пустое тело функции.
```

<a id="sym-1062630"></a>

## FFCPXMLBasicNode::DoAccept

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 540 · function

```
bool FFCPXMLBasicNode::DoAccept(FFCPXMLNodeVisitor & NodeVisitor)
```

AST · строки 540–543

```
542 Возвращает NodeVisitor.VisitNode(StaticCastSharedRef<FFCPXMLBasicNode>(AsShared()))
```

<a id="sym-1062631"></a>

## FFCPXMLXmemlNode::FFCPXMLXmemlNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 545 · function

```
FFCPXMLXmemlNode::FFCPXMLXmemlNode(TSharedPtr<FFCPXMLNode> InParent,TSharedPtr<FFCPXMLFile> InFile)
```

AST · строки 545–545

```
545 Инициализирует — : FFCPXMLNode(FString(TEXT("xmeml")), InParent, InFile)
545 Пустое тело функции.
```

<a id="sym-1062632"></a>

## FFCPXMLXmemlNode::DoAccept

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 547 · function

```
bool FFCPXMLXmemlNode::DoAccept(FFCPXMLNodeVisitor & NodeVisitor)
```

AST · строки 547–550

```
549 Возвращает NodeVisitor.VisitNode(StaticCastSharedRef<FFCPXMLXmemlNode>(AsShared()))
```

<a id="sym-1062633"></a>

## FFCPXMLSequenceNode::FFCPXMLSequenceNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 552 · function

```
FFCPXMLSequenceNode::FFCPXMLSequenceNode(TSharedPtr<FFCPXMLNode> InParent,TSharedPtr<FFCPXMLFile> InFile)
```

AST · строки 552–552

```
552 Инициализирует — : FFCPXMLNode(FString(TEXT("sequence")), InParent, InFile)
552 Пустое тело функции.
```

<a id="sym-1062634"></a>

## FFCPXMLSequenceNode::DoAccept

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 554 · function

```
bool FFCPXMLSequenceNode::DoAccept(FFCPXMLNodeVisitor & NodeVisitor)
```

AST · строки 554–557

```
556 Возвращает NodeVisitor.VisitNode(StaticCastSharedRef<FFCPXMLSequenceNode>(AsShared()))
```

<a id="sym-1062635"></a>

## FFCPXMLVideoNode::FFCPXMLVideoNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 559 · function

```
FFCPXMLVideoNode::FFCPXMLVideoNode(TSharedPtr<FFCPXMLNode> InParent,TSharedPtr<FFCPXMLFile> InFile)
```

AST · строки 559–559

```
559 Инициализирует — : FFCPXMLNode(FString(TEXT("video")), InParent, InFile)
559 Пустое тело функции.
```

<a id="sym-1062636"></a>

## FFCPXMLVideoNode::DoAccept

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 561 · function

```
bool FFCPXMLVideoNode::DoAccept(FFCPXMLNodeVisitor & NodeVisitor)
```

AST · строки 561–564

```
563 Возвращает NodeVisitor.VisitNode(StaticCastSharedRef<FFCPXMLVideoNode>(AsShared()))
```

<a id="sym-1062637"></a>

## FFCPXMLAudioNode::FFCPXMLAudioNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 566 · function

```
FFCPXMLAudioNode::FFCPXMLAudioNode(TSharedPtr<FFCPXMLNode> InParent,TSharedPtr<FFCPXMLFile> InFile)
```

AST · строки 566–566

```
566 Инициализирует — : FFCPXMLNode(FString(TEXT("audio")), InParent, InFile)
566 Пустое тело функции.
```

<a id="sym-1062638"></a>

## FFCPXMLAudioNode::DoAccept

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 568 · function

```
bool FFCPXMLAudioNode::DoAccept(FFCPXMLNodeVisitor & NodeVisitor)
```

AST · строки 568–571

```
570 Возвращает NodeVisitor.VisitNode(StaticCastSharedRef<FFCPXMLAudioNode>(AsShared()))
```

<a id="sym-1062639"></a>

## FFCPXMLClipNode::FFCPXMLClipNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 573 · function

```
FFCPXMLClipNode::FFCPXMLClipNode(TSharedPtr<FFCPXMLNode> InParent,TSharedPtr<FFCPXMLFile> InFile)
```

AST · строки 573–573

```
573 Инициализирует — : FFCPXMLNode(FString(TEXT("clip")), InParent, InFile)
573 Пустое тело функции.
```

<a id="sym-1062640"></a>

## FFCPXMLClipNode::DoAccept

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 575 · function

```
bool FFCPXMLClipNode::DoAccept(FFCPXMLNodeVisitor & NodeVisitor)
```

AST · строки 575–578

```
577 Возвращает NodeVisitor.VisitNode(StaticCastSharedRef<FFCPXMLClipNode>(AsShared()))
```

<a id="sym-1062641"></a>

## FFCPXMLClipItemNode::FFCPXMLClipItemNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 580 · function

```
FFCPXMLClipItemNode::FFCPXMLClipItemNode(TSharedPtr<FFCPXMLNode> InParent,TSharedPtr<FFCPXMLFile> InFile)
```

AST · строки 580–580

```
580 Инициализирует — : FFCPXMLNode(FString(TEXT("clipitem")), InParent, InFile)
580 Пустое тело функции.
```

<a id="sym-1062642"></a>

## FFCPXMLClipItemNode::DoAccept

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 582 · function

```
bool FFCPXMLClipItemNode::DoAccept(FFCPXMLNodeVisitor & NodeVisitor)
```

AST · строки 582–585

```
584 Возвращает NodeVisitor.VisitNode(StaticCastSharedRef<FFCPXMLClipItemNode>(AsShared()))
```

<a id="sym-1062643"></a>

## FFCPXMLTrackNode::FFCPXMLTrackNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 587 · function

```
FFCPXMLTrackNode::FFCPXMLTrackNode(TSharedPtr<FFCPXMLNode> InParent,TSharedPtr<FFCPXMLFile> InFile)
```

AST · строки 587–587

```
587 Инициализирует — : FFCPXMLNode(FString(TEXT("track")), InParent, InFile)
587 Пустое тело функции.
```

<a id="sym-1062644"></a>

## FFCPXMLTrackNode::DoAccept

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 589 · function

```
bool FFCPXMLTrackNode::DoAccept(FFCPXMLNodeVisitor & NodeVisitor)
```

AST · строки 589–592

```
591 Возвращает NodeVisitor.VisitNode(StaticCastSharedRef<FFCPXMLTrackNode>(AsShared()))
```

<a id="sym-1062645"></a>

## FFCPXMLFileNode::FFCPXMLFileNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 594 · function

```
FFCPXMLFileNode::FFCPXMLFileNode(TSharedPtr<FFCPXMLNode> InParent,TSharedPtr<FFCPXMLFile> InFile)
```

AST · строки 594–594

```
594 Инициализирует — : FFCPXMLNode(FString(TEXT("file")), InParent, InFile)
594 Пустое тело функции.
```

<a id="sym-1062646"></a>

## FFCPXMLFileNode::DoAccept

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.cpp, строка 596 · function

```
bool FFCPXMLFileNode::DoAccept(FFCPXMLNodeVisitor & NodeVisitor)
```

AST · строки 596–599

```
598 Возвращает NodeVisitor.VisitNode(StaticCastSharedRef<FFCPXMLFileNode>(AsShared()))
```

<a id="sym-1062647"></a>

## FFCPXMLAttribute::FFCPXMLAttribute

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 55 · function

```
FFCPXMLAttribute::FFCPXMLAttribute(const FString & InTag,const FString & InValue)
```

AST · строки 55–55

```
55 Инициализирует — : Tag(InTag), Value(InValue)
55 Пустое тело функции.
```

<a id="sym-1062648"></a>

## FFCPXMLAttribute::GetTag

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 58 · prototype

```
const FString & FFCPXMLAttribute::GetTag() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062590)

Комментарий исходника

```
Gets the tag of the attribute
```

<a id="sym-1062649"></a>

## FFCPXMLAttribute::GetValue

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 61 · prototype

```
const FString & FFCPXMLAttribute::GetValue() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062591)

Комментарий исходника

```
Gets the value of the attribute
```

<a id="sym-1062650"></a>

## FFCPXMLAttribute::GetValue

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 63 · prototype

```
bool FFCPXMLAttribute::GetValue(FString & OutValue) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062592)

Комментарий исходника

```
Gets the value of the node
```

<a id="sym-1062651"></a>

## FFCPXMLAttribute::GetValue

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 65 · prototype

```
bool FFCPXMLAttribute::GetValue(float & OutValue) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062593)

Комментарий исходника

```
Gets the value of the node
```

<a id="sym-1062652"></a>

## FFCPXMLAttribute::GetValue

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 67 · prototype

```
bool FFCPXMLAttribute::GetValue(int32 & OutValue) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062594)

Комментарий исходника

```
Gets the value of the node
```

<a id="sym-1062653"></a>

## FFCPXMLAttribute::GetValue

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 69 · prototype

```
bool FFCPXMLAttribute::GetValue(bool & OutValue) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062595)

Комментарий исходника

```
Gets the value of the node
```

<a id="sym-1062654"></a>

## FFCPXMLNode::FFCPXMLNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 86 · prototype

```
FFCPXMLNode::FFCPXMLNode(const FString InTag,TSharedPtr<FFCPXMLNode> InParent,TSharedPtr<FFCPXMLFile> InFile)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062596)

Комментарий исходника

```
Constructor
```

<a id="sym-1062655"></a>

## FFCPXMLNode::~FFCPXMLNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 89 · prototype

```
FFCPXMLNode::~FFCPXMLNode()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1062656"></a>

## FFCPXMLNode::FFCPXMLNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 94 · function

```
FFCPXMLNode::FFCPXMLNode()
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-1062657"></a>

## FFCPXMLNode::FFCPXMLNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 97 · function

```
FFCPXMLNode::FFCPXMLNode(const FFCPXMLNode & rhs)
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1062658"></a>

## FFCPXMLNode::CreateFFCPXMLNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 101 · prototype

```
TSharedRef<FFCPXMLNode> FFCPXMLNode::CreateFFCPXMLNode(FString tag,TSharedPtr<FFCPXMLNode> InParent,TSharedPtr<FFCPXMLFile> InFile)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062628)

Комментарий исходника

```
Factory method to create new FCPXMLNode based on xml tag.
```

<a id="sym-1062659"></a>

## FFCPXMLNode::CopyFrom

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 104 · prototype

```
void FFCPXMLNode::CopyFrom(FXmlNode * InNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062599)

Комментарий исходника

```
Recursive copy of data from XmlNode to this node
```

<a id="sym-1062660"></a>

## FFCPXMLNode::GetXmlBuffer

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 107 · prototype

```
void FFCPXMLNode::GetXmlBuffer(const FString & Indent,FString & Output) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062600)

Комментарий исходника

```
Write data from this node into an Xml string
```

<a id="sym-1062661"></a>

## FFCPXMLNode::Accept

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 113 · prototype

```
bool FFCPXMLNode::Accept(FFCPXMLNodeVisitor & NodeVisitor)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062597)

Комментарий исходника

```
Calls the appropriate visit method for a given visitor node.
@param	NodeVisitor				Visitor object
```

<a id="sym-1062662"></a>

## FFCPXMLNode::VisitChildren

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 120 · prototype

```
bool FFCPXMLNode::VisitChildren(FFCPXMLNodeVisitor & NodeVisitor,bool VisitRefNodeChildren=false)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062598)

Комментарий исходника

```
Visits the children of this node.
@param	NodeVisitor				Visitor object
@param    VisitRefIdChildren      When true, node will traverse refId node elements if they do not exist in current node
```

<a id="sym-1062663"></a>

## FFCPXMLNode::GetTag

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 125 · prototype

```
const FString & FFCPXMLNode::GetTag() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062601)

Комментарий исходника

```
Gets the tag of the node
```

<a id="sym-1062664"></a>

## FFCPXMLNode::GetContent

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 128 · prototype

```
const FString & FFCPXMLNode::GetContent() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062602)

Комментарий исходника

```
Gets the value of the node
```

<a id="sym-1062665"></a>

## FFCPXMLNode::GetContent

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 130 · prototype

```
bool FFCPXMLNode::GetContent(FString & OutValue) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062603)

Комментарий исходника

```
Gets the value of the node
```

<a id="sym-1062666"></a>

## FFCPXMLNode::GetContent

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 132 · prototype

```
bool FFCPXMLNode::GetContent(float & OutValue) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062604)

Комментарий исходника

```
Gets the value of the node
```

<a id="sym-1062667"></a>

## FFCPXMLNode::GetContent

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 134 · prototype

```
bool FFCPXMLNode::GetContent(int32 & OutValue) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062605)

Комментарий исходника

```
Gets the value of the node
```

<a id="sym-1062668"></a>

## FFCPXMLNode::GetContent

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 136 · prototype

```
bool FFCPXMLNode::GetContent(bool & OutValue) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062606)

Комментарий исходника

```
Gets the value of the node
```

<a id="sym-1062669"></a>

## FFCPXMLNode::SetContent

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 139 · prototype

```
void FFCPXMLNode::SetContent(const FString & InContent)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062607)

Комментарий исходника

```
Sets the new value of the node
```

<a id="sym-1062670"></a>

## FFCPXMLNode::SetContent

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 141 · prototype

```
void FFCPXMLNode::SetContent(float InContent)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062608)

Комментарий исходника

```
Sets the new value of the node
```

<a id="sym-1062671"></a>

## FFCPXMLNode::SetContent

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 143 · prototype

```
void FFCPXMLNode::SetContent(int32 InContent)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062609)

Комментарий исходника

```
Sets the new value of the node
```

<a id="sym-1062672"></a>

## FFCPXMLNode::SetContent

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 145 · prototype

```
void FFCPXMLNode::SetContent(bool InContent)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062610)

Комментарий исходника

```
Sets the new value of the node
```

<a id="sym-1062673"></a>

## FFCPXMLNode::SetContent

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 148 · function

```
void FFCPXMLNode::SetContent(const TCHAR * InContent)
```

AST · строки 148–152

```
151 Вызывает SetContent(FString(InContent))
```

<a id="sym-1062674"></a>

## FFCPXMLNode::GetChildNodes

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 155 · prototype

```
const TArray<TSharedRef<FFCPXMLNode>> & FFCPXMLNode::GetChildNodes() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062611)

Комментарий исходника

```
Gets a list of child nodes
```

<a id="sym-1062675"></a>

## FFCPXMLNode::GetChildCount

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 157 · function

```
uint32 FFCPXMLNode::GetChildCount()
```

Возвращает результат Children.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает Children.Num()
```

<a id="sym-1062676"></a>

## FFCPXMLNode::AppendChildNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 160 · prototype

```
void FFCPXMLNode::AppendChildNode(TSharedRef<FFCPXMLNode> InNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062621)

Комментарий исходника

```
Appends input node to children nodes
```

<a id="sym-1062677"></a>

## FFCPXMLNode::CreateChildNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 162 · prototype

```
TSharedRef<FFCPXMLNode> FFCPXMLNode::CreateChildNode(const FString & InTag)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062622)

Комментарий исходника

```
Creates a child node with the given tag and appends node to children.
```

<a id="sym-1062678"></a>

## FFCPXMLNode::GetChildValue

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 166 · prototype

```
bool FFCPXMLNode::GetChildValue(const FString & InElement,T & OutValue,ENodeInherit CheckInherit=ENodeInherit::CheckInherit,ENodeReference CheckRefIds=ENodeReference::CheckReferences) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062696)

Комментарий исходника

```
Retrieves child content, returning false if not found.
```

<a id="sym-1062679"></a>

## FFCPXMLNode::GetChildSubValue

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 170 · prototype

```
bool FFCPXMLNode::GetChildSubValue(const FString & InElement,const FString & InSubElement,T & OutValue,ENodeInherit CheckInherit=ENodeInherit::CheckInherit,ENodeReference CheckRefIds=ENodeReference::CheckReferences) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062697)

Комментарий исходника

```
Retrieves child content, returning false if not found.
```

<a id="sym-1062680"></a>

## FFCPXMLNode::GetChildNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 173 · prototype

```
TSharedPtr<FFCPXMLNode> FFCPXMLNode::GetChildNode(const FString & InElement,ENodeInherit CheckInherit=ENodeInherit::CheckInherit,ENodeReference CheckRefIds=ENodeReference::CheckReferences) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062612)

Комментарий исходника

```
Retrieves child node, checking references and inheritance if specified.
```

<a id="sym-1062681"></a>

## FFCPXMLNode::GetChildNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 176 · prototype

```
TSharedPtr<FFCPXMLNode> FFCPXMLNode::GetChildNode(const FString & InElement,const FString & InSubElement,ENodeInherit CheckInherit=ENodeInherit::CheckInherit,ENodeReference CheckRefIds=ENodeReference::CheckReferences) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062613)

Комментарий исходника

```
Retrieves child node, checking references and inheritance if specified.
```

<a id="sym-1062682"></a>

## FFCPXMLNode::AddAttribute

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 179 · prototype

```
void FFCPXMLNode::AddAttribute(const FString & InTag,const FString & InValue)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062623)

Комментарий исходника

```
Adds an attribute
```

<a id="sym-1062683"></a>

## FFCPXMLNode::GetAttributes

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 185 · prototype

```
const TArray<FFCPXMLAttribute> & FFCPXMLNode::GetAttributes() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062624)

Комментарий исходника

```
Gets all of the attributes in this node
@return	List of attributes in this node
```

<a id="sym-1062684"></a>

## FFCPXMLNode::GetAttribute

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 188 · prototype

```
bool FFCPXMLNode::GetAttribute(const FString & InTag,FFCPXMLAttribute & OutAttr) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062625)

Комментарий исходника

```
Gets an attribute that corresponds with the passed-in tag
```

<a id="sym-1062685"></a>

## FFCPXMLNode::GetAttributeValue

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 192 · prototype

```
bool FFCPXMLNode::GetAttributeValue(const FString & InTag,T & OutValue) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062698)

Комментарий исходника

```
Retrieves attribute value, returning false if not found.
```

<a id="sym-1062686"></a>

## FFCPXMLNode::AddReference

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 196 · prototype

```
bool FFCPXMLNode::AddReference(const FString & InElement,const FString & InId,TSharedPtr<FFCPXMLNode> InNode)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062626)

Комментарий исходника

```
Adds reference to file's reference map if it does not already exist
```

<a id="sym-1062687"></a>

## FFCPXMLNode::GetReference

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 199 · prototype

```
TSharedPtr<FFCPXMLNode> FFCPXMLNode::GetReference(const FString & InElement,const FString & InId) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062627)

Комментарий исходника

```
Gets reference from file's reference map
```

<a id="sym-1062688"></a>

## FFCPXMLNode::GetChildNodeOnly

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 219 · prototype

```
TSharedPtr<FFCPXMLNode> FFCPXMLNode::GetChildNodeOnly(const FString & InElement) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062614)

Комментарий исходника

```
Retrieves child node without checking references and inheritance.
```

<a id="sym-1062689"></a>

## FFCPXMLNode::GetChildNodeOnly

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 221 · prototype

```
TSharedPtr<FFCPXMLNode> FFCPXMLNode::GetChildNodeOnly(const FString & InElement,const FString & InSubElement) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062615)

Комментарий исходника

```
Retrieves child node without checking references and inheritance.
```

<a id="sym-1062690"></a>

## FFCPXMLNode::GetChildNodeReference

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 223 · prototype

```
TSharedPtr<FFCPXMLNode> FFCPXMLNode::GetChildNodeReference(const FString & InElement) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062617)

Комментарий исходника

```
Retrieves child node from a reference, if it exists.
```

<a id="sym-1062691"></a>

## FFCPXMLNode::GetChildNodeReference

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 225 · prototype

```
TSharedPtr<FFCPXMLNode> FFCPXMLNode::GetChildNodeReference(const FString & InElement,const FString & InSubElement) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062618)

Комментарий исходника

```
Retrieves child node from a reference, if it exists.
```

<a id="sym-1062692"></a>

## FFCPXMLNode::GetChildNodeInherit

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 227 · prototype

```
TSharedPtr<FFCPXMLNode> FFCPXMLNode::GetChildNodeInherit(const FString & InElement) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062619)

Комментарий исходника

```
Retrieves child node via inheritance, if it exists.
```

<a id="sym-1062693"></a>

## FFCPXMLNode::GetChildNodeInherit

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 229 · prototype

```
TSharedPtr<FFCPXMLNode> FFCPXMLNode::GetChildNodeInherit(const FString & InElement,const FString & InSubElement) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062620)

Комментарий исходника

```
Retrieves child node via inheritance, if it exists.
```

<a id="sym-1062694"></a>

## FFCPXMLNode::GetReferenceNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 232 · prototype

```
TSharedPtr<FFCPXMLNode> FFCPXMLNode::GetReferenceNode() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062616)

Комментарий исходника

```
Retrieves corresponding reference node, if it exists.
```

<a id="sym-1062695"></a>

## FFCPXMLNode::DoAccept

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 235 · prototype

```
bool FFCPXMLNode::DoAccept(FFCPXMLNodeVisitor & NodeVisitor)
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1062696"></a>

## FFCPXMLNode::GetChildValue

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 240 · function

```
bool FFCPXMLNode::GetChildValue(const FString & InElement,T & OutValue,ENodeInherit CheckInherit,ENodeReference CheckRefIds) const
```

AST · строки 240–249

```
242 Объявляет — TSharedPtr<FFCPXMLNode> Node = GetChildNode(InElement, CheckInherit, CheckRefIds);
243 Если (Node.IsValid())
245   Возвращает Node->GetContent(OutValue)
248 Возвращает false
```

<a id="sym-1062697"></a>

## FFCPXMLNode::GetChildSubValue

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 253 · function

```
bool FFCPXMLNode::GetChildSubValue(const FString & InElement,const FString & InSubElement,T & OutValue,ENodeInherit CheckInherit,ENodeReference CheckRefIds) const
```

AST · строки 253–262

```
255 Объявляет — TSharedPtr<FFCPXMLNode> Node = GetChildNode(InElement, InSubElement, CheckInherit, CheckRefIds);
256 Если (Node.IsValid())
258   Возвращает Node->GetContent(OutValue)
261 Возвращает false
```

<a id="sym-1062698"></a>

## FFCPXMLNode::GetAttributeValue

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 265 · function

```
bool FFCPXMLNode::GetAttributeValue(const FString & InTag,T & OutValue) const
```

AST · строки 265–275

```
267 Перебор — for (const FFCPXMLAttribute& Attr : Attributes)
269   Если (Attr.GetTag() == InTag)
271     Возвращает Attr.GetValue(OutValue)
274 Возвращает false
```

<a id="sym-1062699"></a>

## FFCPXMLBasicNode::FFCPXMLBasicNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 282 · prototype

```
FFCPXMLBasicNode::FFCPXMLBasicNode(FString InTag,TSharedPtr<FFCPXMLNode> InParent,TSharedPtr<FFCPXMLFile> InFile)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062629)

Комментарий исходника

```
Constructor
```

<a id="sym-1062700"></a>

## FFCPXMLBasicNode::DoAccept

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 286 · prototype

```
bool FFCPXMLBasicNode::DoAccept(FFCPXMLNodeVisitor & NodeVisitor)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062630)

Комментарий исходника

```
Accepts a node visitor object
```

<a id="sym-1062701"></a>

## FFCPXMLXmemlNode::FFCPXMLXmemlNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 294 · prototype

```
FFCPXMLXmemlNode::FFCPXMLXmemlNode(TSharedPtr<FFCPXMLNode> InParent,TSharedPtr<FFCPXMLFile> InFile)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062631)

Комментарий исходника

```
Constructor
```

<a id="sym-1062702"></a>

## FFCPXMLXmemlNode::DoAccept

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 298 · prototype

```
bool FFCPXMLXmemlNode::DoAccept(FFCPXMLNodeVisitor & NodeVisitor)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062632)

Комментарий исходника

```
Accepts a node visitor object
```

<a id="sym-1062703"></a>

## FFCPXMLSequenceNode::FFCPXMLSequenceNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 306 · prototype

```
FFCPXMLSequenceNode::FFCPXMLSequenceNode(TSharedPtr<FFCPXMLNode> InParent,TSharedPtr<FFCPXMLFile> InFile)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062633)

Комментарий исходника

```
Constructor
```

<a id="sym-1062704"></a>

## FFCPXMLSequenceNode::DoAccept

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 310 · prototype

```
bool FFCPXMLSequenceNode::DoAccept(FFCPXMLNodeVisitor & NodeVisitor)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062634)

Комментарий исходника

```
Accepts a node visitor object
```

<a id="sym-1062705"></a>

## FFCPXMLVideoNode::FFCPXMLVideoNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 318 · prototype

```
FFCPXMLVideoNode::FFCPXMLVideoNode(TSharedPtr<FFCPXMLNode> InParent,TSharedPtr<FFCPXMLFile> InFile)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062635)

Комментарий исходника

```
Constructor
```

<a id="sym-1062706"></a>

## FFCPXMLVideoNode::DoAccept

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 322 · prototype

```
bool FFCPXMLVideoNode::DoAccept(FFCPXMLNodeVisitor & NodeVisitor)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062636)

Комментарий исходника

```
Accepts a node visitor object
```

<a id="sym-1062707"></a>

## FFCPXMLAudioNode::FFCPXMLAudioNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 330 · prototype

```
FFCPXMLAudioNode::FFCPXMLAudioNode(TSharedPtr<FFCPXMLNode> InParent,TSharedPtr<FFCPXMLFile> InFile)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062637)

Комментарий исходника

```
Constructor
```

<a id="sym-1062708"></a>

## FFCPXMLAudioNode::DoAccept

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 334 · prototype

```
bool FFCPXMLAudioNode::DoAccept(FFCPXMLNodeVisitor & NodeVisitor)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062638)

Комментарий исходника

```
Accepts a node visitor object
```

<a id="sym-1062709"></a>

## FFCPXMLTrackNode::FFCPXMLTrackNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 342 · prototype

```
FFCPXMLTrackNode::FFCPXMLTrackNode(TSharedPtr<FFCPXMLNode> InParent,TSharedPtr<FFCPXMLFile> InFile)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062643)

Комментарий исходника

```
Constructor
```

<a id="sym-1062710"></a>

## FFCPXMLTrackNode::DoAccept

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 346 · prototype

```
bool FFCPXMLTrackNode::DoAccept(FFCPXMLNodeVisitor & NodeVisitor)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062644)

Комментарий исходника

```
Accepts a node visitor object
```

<a id="sym-1062711"></a>

## FFCPXMLClipNode::FFCPXMLClipNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 354 · prototype

```
FFCPXMLClipNode::FFCPXMLClipNode(TSharedPtr<FFCPXMLNode> InParent,TSharedPtr<FFCPXMLFile> InFile)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062639)

Комментарий исходника

```
Constructor
```

<a id="sym-1062712"></a>

## FFCPXMLClipNode::DoAccept

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 358 · prototype

```
bool FFCPXMLClipNode::DoAccept(FFCPXMLNodeVisitor & NodeVisitor)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062640)

Комментарий исходника

```
Accepts a node visitor object
```

<a id="sym-1062713"></a>

## FFCPXMLClipItemNode::FFCPXMLClipItemNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 366 · prototype

```
FFCPXMLClipItemNode::FFCPXMLClipItemNode(TSharedPtr<FFCPXMLNode> InParent,TSharedPtr<FFCPXMLFile> InFile)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062641)

Комментарий исходника

```
Constructor
```

<a id="sym-1062714"></a>

## FFCPXMLClipItemNode::DoAccept

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 370 · prototype

```
bool FFCPXMLClipItemNode::DoAccept(FFCPXMLNodeVisitor & NodeVisitor)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062642)

Комментарий исходника

```
Accepts a node visitor object
```

<a id="sym-1062715"></a>

## FFCPXMLFileNode::FFCPXMLFileNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 378 · prototype

```
FFCPXMLFileNode::FFCPXMLFileNode(TSharedPtr<FFCPXMLNode> InParent,TSharedPtr<FFCPXMLFile> InFile)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062645)

Комментарий исходника

```
Constructor
```

<a id="sym-1062716"></a>

## FFCPXMLFileNode::DoAccept

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 382 · prototype

```
bool FFCPXMLFileNode::DoAccept(FFCPXMLNodeVisitor & NodeVisitor)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062646)

Комментарий исходника

```
Accepts a node visitor object
```

<a id="sym-1062717"></a>

## FFCPXMLNodeVisitor::FFCPXMLNodeVisitor

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 394 · function

```
FFCPXMLNodeVisitor::FFCPXMLNodeVisitor()
```

AST · строки 394–394

```
394 Пустое тело функции.
```

<a id="sym-1062718"></a>

## FFCPXMLNodeVisitor::~FFCPXMLNodeVisitor

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 396 · prototype

```
FFCPXMLNodeVisitor::~FFCPXMLNodeVisitor()
```

Явное объявление · строки 396–396

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1062719"></a>

## FFCPXMLNodeVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 400 · prototype

```
bool FFCPXMLNodeVisitor::VisitNode(TSharedRef<FFCPXMLBasicNode> Node)
```

Явное объявление · строки 400–400

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1062720"></a>

## FFCPXMLNodeVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 402 · prototype

```
bool FFCPXMLNodeVisitor::VisitNode(TSharedRef<FFCPXMLXmemlNode> Node)
```

Явное объявление · строки 402–402

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1062721"></a>

## FFCPXMLNodeVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 404 · prototype

```
bool FFCPXMLNodeVisitor::VisitNode(TSharedRef<FFCPXMLSequenceNode> Node)
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1062722"></a>

## FFCPXMLNodeVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 406 · prototype

```
bool FFCPXMLNodeVisitor::VisitNode(TSharedRef<FFCPXMLVideoNode> Node)
```

Явное объявление · строки 406–406

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1062723"></a>

## FFCPXMLNodeVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 408 · prototype

```
bool FFCPXMLNodeVisitor::VisitNode(TSharedRef<FFCPXMLAudioNode> Node)
```

Явное объявление · строки 408–408

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1062724"></a>

## FFCPXMLNodeVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 410 · prototype

```
bool FFCPXMLNodeVisitor::VisitNode(TSharedRef<FFCPXMLTrackNode> Node)
```

Явное объявление · строки 410–410

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1062725"></a>

## FFCPXMLNodeVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 412 · prototype

```
bool FFCPXMLNodeVisitor::VisitNode(TSharedRef<FFCPXMLClipNode> Node)
```

Явное объявление · строки 412–412

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1062726"></a>

## FFCPXMLNodeVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 414 · prototype

```
bool FFCPXMLNodeVisitor::VisitNode(TSharedRef<FFCPXMLClipItemNode> Node)
```

Явное объявление · строки 414–414

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1062727"></a>

## FFCPXMLNodeVisitor::VisitNode

Source/Editor/MovieSceneTools/Private/FCPXML/FCPXMLNode.h, строка 416 · prototype

```
bool FFCPXMLNodeVisitor::VisitNode(TSharedRef<FFCPXMLFileNode> Node)
```

Явное объявление · строки 416–416

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1062728"></a>

## FFrameNumberDetailsCustomization::CustomizeChildren

Source/Editor/MovieSceneTools/Private/FrameNumberDetailsCustomization.cpp, строка 16 · function

```
void FFrameNumberDetailsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 16–91

```
18 Объявляет — using namespace UE::Sequencer;
21 Объявляет — const FString& MetaUIMinString = PropertyHandle->GetMetaData(TEXT("UIMin"));
22 Объявляет — const FString& MetaUIMaxString = PropertyHandle->GetMetaData(TEXT("UIMax"));
24 Записывает в UIClampMin значение TNumericLimits<int32>::Lowest()
25 Записывает в UIClampMax значение TNumericLimits<int32>::Max()
27 Если (!MetaUIMinString.IsEmpty())
29   Вызывает TTypeFromString<int32>::FromString(UIClampMin, *MetaUIMinString)
32 Если (!MetaUIMaxString.IsEmpty())
34   Вызывает TTypeFromString<int32>::FromString(UIClampMax, *MetaUIMaxString)
37 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
38 Если (NumericTypeInterface == nullptr && Sequencer)
41   Объявляет — int32 BestScore = MIN_int32;
42   Перебор — for (TSharedRef<FSequencerNumericTypeInterface> Interface : Sequencer->GetNumericTypeInterfaces())
44     Объявляет — const int32 Score = Interface->GetRelevancyScore(*Sequencer, PropertyHandle);
45     Если (Score > BestScore)
47       Записывает в BestScore значение Score
48       Записывает в NumericTypeInterface значение Interface->Interface
53 Объявляет — TMap<FName, TSharedRef<IPropertyHandle>> CustomizedProperties;
55 Объявляет — uint32 NumChildren = 0;
56 Вызывает PropertyHandle->GetNumChildren(NumChildren)
59 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
61   Объявляет — TSharedRef<IPropertyHandle> ChildHandle = PropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
62   Вызывает CustomizedProperties.Add(ChildHandle->GetProperty()->GetFName(), ChildHandle)
65 Записывает в FrameNumberProperty значение CustomizedProperties.FindChecked(GET_MEMBER_NAME_CHECKED(FFrameNumber, Value))
67 Операция — ChildBuilder.AddCustomRow(LOCTEXT("TimeLabel", "Time")) .NameContent() [ SNew(STextBlock) .Text(PropertyHandle->GetPropertyDisplayName()) .ToolTipText(PropertyHandle->GetToolTipText()) .Font(CustomizationUtils.GetRegularFont()) ] .ValueContent() [ SNew(SBox) .VAlign(VAlign_Fill) [ SNew(SEditableTextBox) .Text(this, &FFrameNumberDetailsCustomization::OnGetTimeText) .ToolTipText(this, &FFrameNumberDetailsCustomization::OnGetTimeToolTipText) .OnTextCommitted(this, &FFrameNumberDetailsCustomization::OnTimeTextCommitted) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(false) .RevertTextOnEscape(true) .Font(IDetailLayoutBuilder::GetDetailFont()) .Padding(FMargin(8.0f, 4.0f, 8.0f, 4.0f)) ] ]
```

<a id="sym-1062729"></a>

## FFrameNumberDetailsCustomization::OnGetTimeText

Source/Editor/MovieSceneTools/Private/FrameNumberDetailsCustomization.cpp, строка 93 · function

```
FText FFrameNumberDetailsCustomization::OnGetTimeText() const
```

AST · строки 93–108

```
95 Если (!NumericTypeInterface.IsValid())
97   Возвращает FText()
100 Объявляет — int32 CurrentValue = 0.0;
101 Объявляет — FPropertyAccess::Result Result = FrameNumberProperty->GetValue(CurrentValue);
103 Если (Result == FPropertyAccess::MultipleValues)
105   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
107 Возвращает FText::FromString(NumericTypeInterface->ToString(CurrentValue))
```

<a id="sym-1062730"></a>

## FFrameNumberDetailsCustomization::OnGetTimeToolTipText

Source/Editor/MovieSceneTools/Private/FrameNumberDetailsCustomization.cpp, строка 110 · function

```
FText FFrameNumberDetailsCustomization::OnGetTimeToolTipText() const
```

AST · строки 110–126

```
112 Объявляет — const FText ToolTipText = LOCTEXT("TimeLabelWithDetailsTooltip", "Time field which takes timecode, frames and seconds formats (current: {0}).");
114 Объявляет — int32 CurrentValue = 0;
115 Объявляет — FPropertyAccess::Result Result = FrameNumberProperty->GetValue(CurrentValue);
116 Если (Result == FPropertyAccess::MultipleValues)
118   Возвращает FText::Format(ToolTipText, LOCTEXT("MultipleValues", "Multiple Values"))
123 Объявляет — FFrameTime DisplayTime = FFrameTime::FromDecimal(CurrentValue);
124 Объявляет — FString DisplayTimeString = FString::Printf(TEXT("%d ticks"), DisplayTime.GetFrame().Value);
125 Возвращает FText::Format(ToolTipText, FText::FromString(DisplayTimeString))
```

<a id="sym-1062731"></a>

## FFrameNumberDetailsCustomization::OnTimeTextCommitted

Source/Editor/MovieSceneTools/Private/FrameNumberDetailsCustomization.cpp, строка 128 · function

```
void FFrameNumberDetailsCustomization::OnTimeTextCommitted(const FText & InText,ETextCommit::Type CommitInfo)
```

AST · строки 128–149

```
130 Если (!NumericTypeInterface.IsValid())
132   Завершает вызов без значения
135 Объявляет — TArray<FString> PerObjectValueStrs;
136 Вызывает FrameNumberProperty->GetPerObjectValues(PerObjectValueStrs)
138 Перебор — for (FString& ValueStr : PerObjectValueStrs)
140   Объявляет — int32 ExistingValue = FCString::Atoi(*ValueStr);
141   Объявляет — TOptional<double> TickResolution = NumericTypeInterface->FromString(InText.ToString(), ExistingValue);
142   Если (TickResolution.IsSet())
144     Объявляет — double ClampedValue = FMath::Clamp(TickResolution.GetValue(), (double)UIClampMin, (double)UIClampMax);
145     Записывает в ValueStr значение FString::FromInt((int32)ClampedValue)
148 Вызывает FrameNumberProperty->SetPerObjectValues(PerObjectValueStrs)
```

<a id="sym-1062732"></a>

## IMovieSceneAnimMixerBakeProvider::GetModularFeatureName

Source/Editor/MovieSceneTools/Private/IMovieSceneAnimMixerBakeProvider.cpp, строка 5 · function

```
FName IMovieSceneAnimMixerBakeProvider::GetModularFeatureName()
```

AST · строки 5–9

```
7 Объявляет — static FName FeatureName(TEXT("MovieSceneAnimMixerBakeProvider"));
8 Возвращает FeatureName
```

<a id="sym-1062733"></a>

## IMovieSceneAnimMixerItemMenuProvider::IMovieSceneAnimMixerItemMenuProvider

Source/Editor/MovieSceneTools/Private/IMovieSceneAnimMixerItemMenuProvider.cpp, строка 5 · function

```
IMovieSceneAnimMixerItemMenuProvider::IMovieSceneAnimMixerItemMenuProvider()
```

AST · строки 5–8

```
6 Пустое тело функции.
```

<a id="sym-1062734"></a>

## IMovieSceneAnimMixerItemMenuProvider::~IMovieSceneAnimMixerItemMenuProvider

Source/Editor/MovieSceneTools/Private/IMovieSceneAnimMixerItemMenuProvider.cpp, строка 10 · function

```
IMovieSceneAnimMixerItemMenuProvider::~IMovieSceneAnimMixerItemMenuProvider()
```

AST · строки 10–10

```
10 Пустое тело функции.
```

<a id="sym-1062735"></a>

## IMovieSceneAnimMixerItemMenuProvider::GetModularFeatureName

Source/Editor/MovieSceneTools/Private/IMovieSceneAnimMixerItemMenuProvider.cpp, строка 12 · function

```
FName IMovieSceneAnimMixerItemMenuProvider::GetModularFeatureName()
```

AST · строки 12–16

```
14 Объявляет — static FName FeatureName = FName(TEXT("MovieSceneAnimMixerItemProvider"));
15 Возвращает FeatureName
```

<a id="sym-1062736"></a>

## IMovieSceneAnimMixerTargetMenuProvider::GetModularFeatureName

Source/Editor/MovieSceneTools/Private/IMovieSceneAnimMixerTargetMenuProvider.cpp, строка 5 · function

```
FName IMovieSceneAnimMixerTargetMenuProvider::GetModularFeatureName()
```

AST · строки 5–9

```
7 Объявляет — static FName FeatureName(TEXT("MovieSceneAnimMixerTargetProvider"));
8 Возвращает FeatureName
```

<a id="sym-1062737"></a>

## IMovieSceneAnimSequenceBakeScope::GetModularFeatureName

Source/Editor/MovieSceneTools/Private/IMovieSceneAnimSequenceBakeScope.cpp, строка 5 · function

```
FName IMovieSceneAnimSequenceBakeScope::GetModularFeatureName()
```

AST · строки 5–9

```
7 Объявляет — static const FName Name(TEXT("MovieSceneAnimSequenceBakeScope"));
8 Возвращает Name
```

<a id="sym-1062738"></a>

## IMovieSceneLinkedAnimTrackProvider::GetModularFeatureName

Source/Editor/MovieSceneTools/Private/IMovieSceneLinkedAnimTrackProvider.cpp, строка 5 · function

```
FName IMovieSceneLinkedAnimTrackProvider::GetModularFeatureName()
```

AST · строки 5–9

```
7 Объявляет — static FName FeatureName = FName(TEXT("MovieSceneLinkedAnimTrackProvider"));
8 Возвращает FeatureName
```

<a id="sym-1062739"></a>

## EnsureFullyPreloaded

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 34 · function

```
void EnsureFullyPreloaded(UObject * Object)
```

AST · строки 34–69

```
36 Если (!Object)
38   Завершает вызов без значения
41 Вызывает Object->ConditionalPreload()
45 Если (FLinkerLoad* Linker = Object->GetLinker())
47   Вызывает check(Object->HasAnyFlags(RF_LoadCompleted))
50 Объявляет — TArray<UObject*> ObjectReferences;
51 Вызывает FReferenceFinder(ObjectReferences, nullptr, false, true, false, true).FindReferences(Object)
53 Перебор — for (UObject* Reference : ObjectReferences)
55   Вызывает check(Reference)
57   Объявляет — const bool bIsMovieSceneType = Reference->IsA<UMovieSceneSequence>() || Reference->IsA<UMovieScene>() || Reference->IsA<UMovieSceneTrack>() || Reference->IsA<UMovieSceneSection>() ;
64   Если (bIsMovieSceneType)
66     Вызывает EnsureFullyPreloaded(Reference)
```

<a id="sym-1062740"></a>

## FKCHandler_GetSequenceBinding::FKCHandler_GetSequenceBinding

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 74 · function

```
FKCHandler_GetSequenceBinding::FKCHandler_GetSequenceBinding(FKismetCompilerContext & InCompilerContext)
```

AST · строки 74–77

```
75 Инициализирует — : FNodeHandlingFunctor(InCompilerContext)
76 Пустое тело функции.
```

<a id="sym-1062741"></a>

## FKCHandler_GetSequenceBinding::RegisterNets

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 79 · function

```
void FKCHandler_GetSequenceBinding::RegisterNets(FKismetFunctionContext & Context,UEdGraphNode * Node)
```

AST · строки 79–94

```
81 Объявляет — UK2Node_GetSequenceBinding* BindingNode = CastChecked<UK2Node_GetSequenceBinding>(Node);
83 Перебор — for (UEdGraphPin* Pin : BindingNode->GetAllPins())
85   Если (Pin->Direction == EGPD_Output && Pin->LinkedTo.Num())
87     Объявляет — FBPTerminal* Term = RegisterLiteral(Context, Pin);
90     Объявляет — FMovieSceneObjectBindingID* BindingPtr = &BindingNode->Binding;
91     Вызывает FMovieSceneObjectBindingID::StaticStruct()->ExportText(Term->Name, BindingPtr, BindingPtr, nullptr, 0, nullptr)
```

<a id="sym-1062742"></a>

## UK2Node_GetSequenceBinding::SetSequence

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 97 · function

```
void UK2Node_GetSequenceBinding::SetSequence(UMovieSceneSequence * InSequence)
```

Выполняет присваивание SourceMovieSequence из InSequence. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 97–100

```
99 Записывает в SourceMovieSequence значение InSequence
```

<a id="sym-1062743"></a>

## UK2Node_GetSequenceBinding::Serialize

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 102 · function

```
void UK2Node_GetSequenceBinding::Serialize(FArchive & Ar)
```

AST · строки 102–117

```
104 Вызывает Super::Serialize(Ar)
106 Объявляет — const bool bConvertSoftToHardReference = Ar.IsLoading() && ((Ar.GetPortFlags() & PPF_Duplicate) == 0) && !SourceSequence_DEPRECATED.IsNull() ;
112 Если (bConvertSoftToHardReference)
114   Записывает в SourceMovieSequence значение Cast<UMovieSceneSequence>(SourceSequence_DEPRECATED.TryLoad())
115   Вызывает SourceSequence_DEPRECATED.Reset()
```

<a id="sym-1062744"></a>

## UK2Node_GetSequenceBinding::ValidateNodeDuringCompilation

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 119 · function

```
void UK2Node_GetSequenceBinding::ValidateNodeDuringCompilation(FCompilerResultsLog & MessageLog) const
```

AST · строки 119–134

```
121 Вызывает Super::ValidateNodeDuringCompilation(MessageLog)
123 Объявляет — UMovieScene* MovieScene = GetObjectMovieScene();
124 Если (!MovieScene)
126   Объявляет — const FText MessageText = LOCTEXT("InvalidSequenceBinding_NoSequence", "Invalid sequence binding specified on node @@ (could not find sequence).");
127   Вызывает MessageLog.Warning(*MessageText.ToString(), this)
129 Иначе
129   Если (!MovieScene->FindPossessable(Binding.GetGuid()) && !MovieScene->FindSpawnable(Binding.GetGuid()))
131     Объявляет — const FText MessageText = LOCTEXT("InvalidSequenceBinding_Unresolved", "Invalid sequence binding specified on node @@.");
132     Вызывает MessageLog.Warning(*MessageText.ToString(), this)
```

<a id="sym-1062745"></a>

## UK2Node_GetSequenceBinding::AllocateDefaultPins

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 136 · function

```
void UK2Node_GetSequenceBinding::AllocateDefaultPins()
```

AST · строки 136–145

```
138 Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Object, UMovieSceneSequence::StaticClass(), SequencePinName)
141 Объявляет — UEdGraphPin* ResultPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Struct, FMovieSceneObjectBindingID::StaticStruct(), UEdGraphSchema_K2::PN_ReturnValue);
142 Записывает в ResultPin->PinFriendlyName значение LOCTEXT("SequenceBindingOutput", "Binding")
144 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-1062746"></a>

## UK2Node_GetSequenceBinding::PostPlacedNewNode

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 147 · function

```
void UK2Node_GetSequenceBinding::PostPlacedNewNode()
```

AST · строки 147–155

```
150 Если (UMovieSceneSequence* OuterSequence = GetTypedOuter<UMovieSceneSequence>())
152   Записывает в SourceMovieSequence значение OuterSequence
154 Вызывает Super::PostPlacedNewNode()
```

<a id="sym-1062747"></a>

## UK2Node_GetSequenceBinding::GetObjectMovieScene

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 157 · function

```
UMovieScene * UK2Node_GetSequenceBinding::GetObjectMovieScene() const
```

AST · строки 157–223

```
159 Если (SourceMovieSequence && Binding.IsValid())
161   Объявляет — FMovieSceneSequenceID SequenceID = Binding.GetRelativeSequenceID();
162   Если (SequenceID == MovieSceneSequenceID::Root)
165     Возвращает SourceMovieSequence->GetMovieScene()
167   Иначе
169     Объявляет — bool bHierarchyIsValid = true;
172     Объявляет — FMovieSceneSequenceID CurrentSequenceID = SequenceID;
173     Цикл с условием — while (CurrentSequenceID != MovieSceneSequenceID::Root)
175       Объявляет — const FMovieSceneSubSequenceData* SubData = SequenceHierarchyCache.FindSubData(CurrentSequenceID);
176       Объявляет — const UMovieSceneSequence* SubSequence = SubData ? SubData->GetSequence() : nullptr;
178       Если (!SubSequence || SubSequence->GetSignature() != SequenceSignatureCache.FindRef(CurrentSequenceID))
180         Записывает в bHierarchyIsValid значение false
181         Выходит из ближайшего цикла или switch — break;
184       Объявляет — const FMovieSceneSequenceHierarchyNode* Node = SequenceHierarchyCache.FindNode(CurrentSequenceID);
185       Если (!Node)
187         Записывает в bHierarchyIsValid значение false
188         Выходит из ближайшего цикла или switch — break;
191       Записывает в CurrentSequenceID значение Node->ParentID
195     Если (!bHierarchyIsValid)
198       Вызывает SequenceSignatureCache.Reset()
199       Записывает в SequenceHierarchyCache значение FMovieSceneSequenceHierarchy()
201       Вызывает UMovieSceneCompiledDataManager::CompileHierarchy(SourceMovieSequence, &SequenceHierarchyCache, EMovieSceneServerClientMask::All)
203       Перебор — for (const TTuple<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& Pair : SequenceHierarchyCache.AllSubSequenceData())
205         Объявляет — const UMovieSceneSequence* SubSequence = Pair.Value.GetSequence();
206         Если (ensure(SubSequence))
208           Вызывает SequenceSignatureCache.Add(Pair.Key, SubSequence->GetSignature())
213     Объявляет — UMovieScene* MovieScene = nullptr;
214     Если (const FMovieSceneSubSequenceData* SubData = SequenceHierarchyCache.FindSubData(SequenceID))
216       Объявляет — UMovieSceneSequence* SubSequence = SubData->GetSequence();
217       Возвращает SubSequence ? SubSequence->GetMovieScene() : nullptr
222 Возвращает nullptr
```

<a id="sym-1062748"></a>

## UK2Node_GetSequenceBinding::CreateNodeHandler

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 225 · function

```
FNodeHandlingFunctor * UK2Node_GetSequenceBinding::CreateNodeHandler(FKismetCompilerContext & CompilerContext) const
```

AST · строки 225–228

```
227 Возвращает new FKCHandler_GetSequenceBinding(CompilerContext)
```

<a id="sym-1062749"></a>

## UK2Node_GetSequenceBinding::PreloadRequiredAssets

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 230 · function

```
void UK2Node_GetSequenceBinding::PreloadRequiredAssets()
```

Передаёт управление EnsureFullyPreloaded с аргументами SourceMovieSequence. Сам вызов записан как отдельная инструкция.

AST · строки 230–233

```
232 Вызывает EnsureFullyPreloaded(SourceMovieSequence)
```

<a id="sym-1062750"></a>

## UK2Node_GetSequenceBinding::GetSequenceName

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 235 · function

```
FText UK2Node_GetSequenceBinding::GetSequenceName() const
```

AST · строки 235–238

```
237 Возвращает SourceMovieSequence ? FText::FromName(SourceMovieSequence->GetFName()) : LOCTEXT("NoSequence", "No Sequence")
```

<a id="sym-1062751"></a>

## UK2Node_GetSequenceBinding::GetBindingName

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 240 · function

```
FText UK2Node_GetSequenceBinding::GetBindingName() const
```

AST · строки 240–244

```
242 Объявляет — UMovieScene* MovieScene = GetObjectMovieScene();
243 Возвращает MovieScene ? MovieScene->GetObjectDisplayName(Binding.GetGuid()) : FText()
```

<a id="sym-1062752"></a>

## UK2Node_GetSequenceBinding::GetNodeTitle

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 246 · function

```
FText UK2Node_GetSequenceBinding::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 246–251

```
248 Объявляет — FText BindingName = GetBindingName();
250 Возвращает BindingName.IsEmpty() ? LOCTEXT("NodeTitle", "Get Sequence Binding") : FText::Format(LOCTEXT("NodeTitle_Format", "Get Sequence Binding ({0})"), BindingName)
```

<a id="sym-1062753"></a>

## UK2Node_GetSequenceBinding::GetTooltipText

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 253 · function

```
FText UK2Node_GetSequenceBinding::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeTooltip", "Access an identifier for any object binding within a sequence". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает LOCTEXT("NodeTooltip", "Access an identifier for any object binding within a sequence")
```

<a id="sym-1062754"></a>

## UK2Node_GetSequenceBinding::GetMenuCategory

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 258 · function

```
FText UK2Node_GetSequenceBinding::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "NodeCategory", "Sequencer|Player|Bindings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает LOCTEXT("NodeCategory", "Sequencer|Player|Bindings")
```

<a id="sym-1062755"></a>

## UK2Node_GetSequenceBinding::GetIconAndTint

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 263 · function

```
FSlateIcon UK2Node_GetSequenceBinding::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 263–267

```
265 Объявляет — static FSlateIcon Icon(FAppStyle::GetAppStyleSetName(), "GraphEditor.GetSequenceBinding");
266 Возвращает Icon
```

<a id="sym-1062756"></a>

## UK2Node_GetSequenceBinding::GetNodeContextMenuActions

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 269 · function

```
void UK2Node_GetSequenceBinding::GetNodeContextMenuActions(UToolMenu * Menu,UGraphNodeContextMenuContext * Context) const
```

AST · строки 269–299

```
271 Вызывает Super::GetNodeContextMenuActions(Menu, Context)
273 Если (!Context->bIsDebugging)
275   Объявляет — FToolMenuSection& Section = Menu->AddSection("K2NodeGetSequenceBinding", LOCTEXT("ThisNodeHeader", "This Node"));
276   Если (!Context->Pin)
278     Вызывает Section.AddSubMenu( "SetSequence", LOCTEXT("SetSequence_Text", "Sequence"), LOCTEXT("SetSequence_ToolTip", "Sets the sequence to get a binding from"), FNewToolMenuDelegate::CreateLambda([this](UToolMenu* SubMenu) { TArray<const UClass*> AllowedClasses({ UMovieSceneSequence::StaticClass() }); TSharedRef<SWidget> MenuContent = PropertyCustomizationHelpers::MakeAssetPickerWithMenu( FAssetData(SourceMovieSequence), true /* bAllowClear */, AllowedClasses, PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses(AllowedClasses), FOnShouldFilterAsset(), FOnAssetSelected::CreateUObject(const_cast<UK2Node_GetSequenceBinding*>(this), &UK2Node_GetSequenceBinding::SetSequence), FSimpleDelegate()); SubMenu->AddMenuEntry("Section", FToolMenuEntry::InitWidget("Widget", MenuContent, FText::GetEmpty(), false)); }))
```

<a id="sym-1062757"></a>

## UK2Node_GetSequenceBinding::GetNodeContextMenuActions::__anon7532e9da0102

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 283 · function

```
UK2Node_GetSequenceBinding::GetNodeContextMenuActions::__anon7532e9da0102(UToolMenu* SubMenu)
```

Лямбда AST · строки 283–296

```
282 Захват лямбды — [this]
284 Объявляет — TArray<const UClass*> AllowedClasses({ UMovieSceneSequence::StaticClass() });
286 Объявляет — TSharedRef<SWidget> MenuContent = PropertyCustomizationHelpers::MakeAssetPickerWithMenu( FAssetData(SourceMovieSequence), true /* bAllowClear */, AllowedClasses, PropertyCustomizationHelpers::GetNewAssetFactoriesForClasses(AllowedClasses), FOnShouldFilterAsset(), FOnAssetSelected::CreateUObject(const_cast<UK2Node_GetSequenceBinding*>(this), &UK2Node_GetSequenceBinding::SetSequence), FSimpleDelegate());
295 Вызывает SubMenu->AddMenuEntry("Section", FToolMenuEntry::InitWidget("Widget", MenuContent, FText::GetEmpty(), false))
```

<a id="sym-1062758"></a>

## UK2Node_GetSequenceBinding::SetSequence

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 301 · function

```
void UK2Node_GetSequenceBinding::SetSequence(const FAssetData & InAssetData)
```

AST · строки 301–309

```
303 Вызывает FSlateApplication::Get().DismissAllMenus()
305 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetSequence", "Set Sequence"));
306 Вызывает Modify()
308 Записывает в SourceMovieSequence значение Cast<UMovieSceneSequence>(InAssetData.GetAsset())
```

<a id="sym-1062759"></a>

## UK2Node_GetSequenceBinding::GetMenuActions

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 311 · function

```
void UK2Node_GetSequenceBinding::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 311–320

```
313 Объявляет — UClass* ActionKey = GetClass();
314 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
316   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
317   Вызывает check(NodeSpawner != nullptr)
318   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-1062760"></a>

## UK2Node_GetSequenceBinding::CreateVisualWidget

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 322 · function

```
TSharedPtr<SGraphNode> UK2Node_GetSequenceBinding::CreateVisualWidget()
```

AST с фрагментами · строки 322–573

```
324 Операция — class SGraphNodeGetSequenceBinding : public SGraphNode, FMovieSceneObjectBindingIDPicker { public: SLATE_BEGIN_ARGS(SGraphNodeGetSequenceBinding){} SLATE_END_ARGS() SGraphNodeGetSequenceBinding() : FMovieSceneObjectBindingIDPicker(MovieSceneSequenceID::Root, nullptr) {} void Construct(const FArguments& InArgs, UK2Node_GetSequenceBinding* InNode) { bNeedsUpdate = false; GraphNode = InNode; Initialize(); UpdateGraphNode(); } virtual void Tick( const FGeometry& AllottedGeometry, const double InCurrentTime, const float InDeltaTime ) { UK2Node_GetSequenceBinding* Node = CastChecked<UK2Node_GetSequenceBinding>(GraphNode); if (bNeedsUpdate || Node->SourceMovieSequence != LastSequence.Get()) { Initialize(); UpdateGraphNode(); bNeedsUpdate = false; } LastSequence = Node->SourceMovieSequence; SGraphNode::Tick(AllottedGeometry, InCurrentTime, InDeltaTime); } virtual void CreateStandardPinWidget(UEdGraphPin* Pin) override { if (Pin->PinName == SequencePinName) { CreateDetailsPickers(); } else { SGraphNode::CreateStandardPinWidget(Pin); } } void OnAssetSelectedFromPicker(const FAssetData& AssetData) { CastChecked<UK2Node_GetSequenceBinding>(GraphNode)->SetSequence(AssetData); Initialize(); UpdateGraphNode(); } FText GetAssetName() const { return CastChecked<UK2Node_GetSequenceBinding>(GraphNode)->GetSequenceName(); } TSharedRef<SWidget> GenerateAssetPicker() { FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser")); FAssetPickerConfig AssetPickerConfig; AssetPickerConfig.Filter.ClassPaths.Add(UMovieSceneSequence::StaticClass()->GetClassPathName()); AssetPickerConfig.bAllowNullSelection = true; AssetPickerConfig.Filter.bRecursiveClasses = true; AssetPickerConfig.OnAssetSelected = FOnAssetSelected::CreateSP(this, &SGraphNodeGetSequenceBinding::OnAssetSelectedFromPicker); AssetPickerConfig.InitialAssetViewType = EAssetViewType::List; AssetPickerConfig.bAllowDragging = false; return SNew(SBox) .HeightOverride(300) .WidthOverride(300) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("Menu.Background") ) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ]; } FReply UseSelectedAsset() { UMovieSceneSequence* Sequence = Cast<UMovieSceneSequence>(GEditor->GetSelectedObjects()->GetTop(UMovieSceneSequence::StaticClass())); if (Sequence) { CastChecked<UK2Node_GetSequenceBinding>(GraphNode)->SetSequence(Sequence); Initialize(); UpdateGraphNode(); } return FReply::Handled(); } FReply BrowseToAsset() { UMovieSceneSequence* Sequence = CastChecked<UK2Node_GetSequenceBinding>(GraphNode)->SourceMovieSequence; if (Sequence) { TArray<UObject*> Objects{ Sequence }; GEditor->SyncBrowserToObjects(Objects); } return FReply::Handled(); } void CreateDetailsPickers() { LeftNodeBox->AddSlot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(Settings->GetInputPinPadding()) [ SNew(SHorizontalBox) // Asset Combo +SHorizontalBox::Slot() .AutoWidth() .Padding(2,0) .MaxWidth(200.0f) [ SNew(SComboButton) .ButtonStyle( FAppStyle::Get(), "PropertyEditor.AssetComboStyle" ) .ForegroundColor(this, &SGraphNodeGetSequenceBinding::OnGetComboForeground) .ButtonColorAndOpacity(this, &SGraphNodeGetSequenceBinding::OnGetWidgetBackground) .ContentPadding(FMargin(2,2,2,1)) .MenuPlacement(MenuPlacement_BelowAnchor) .ButtonContent() [ SNew(STextBlock) .ColorAndOpacity(this, &SGraphNodeGetSequenceBinding::OnGetComboForeground) .TextStyle( FAppStyle::Get(), "PropertyEditor.AssetClass" ) .Font( FAppStyle::GetFontStyle( "PropertyWindow.NormalFont" ) ) .Text( this, &SGraphNodeGetSequenceBinding::GetAssetName ) ] .OnGetMenuContent(this, &SGraphNodeGetSequenceBinding::GenerateAssetPicker) ] // Use button +SHorizontalBox::Slot() .AutoWidth() .Padding(1,0) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .OnClicked(this, &SGraphNodeGetSequenceBinding::UseSelectedAsset) .ButtonColorAndOpacity(this, &SGraphNodeGetSequenceBinding::OnGetWidgetBackground) .ContentPadding(1.f) .ToolTipText(LOCTEXT("GraphNodeGetSequenceBinding_Use_Tooltip", "Use asset browser selection")) [ SNew(SImage) .ColorAndOpacity(this, &SGraphNodeGetSequenceBinding::OnGetWidgetForeground) .Image( FAppStyle::GetBrush(TEXT("Icons.CircleArrowLeft")) ) ] ] // Browse button +SHorizontalBox::Slot() .AutoWidth() .Padding(1,0) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .OnClicked(this, &SGraphNodeGetSequenceBinding::BrowseToAsset) .ButtonColorAndOpacity(this, &SGraphNodeGetSequenceBinding::OnGetWidgetBackground) .ContentPadding(0) .ToolTipText(LOCTEXT("GraphNodeGetSequenceBinding_Browse_Tooltip", "Browse")) [ SNew(SImage) .ColorAndOpacity(this, &SGraphNodeGetSequenceBinding::OnGetWidgetForeground) .Image( FAppStyle::GetBrush(TEXT("Icons.Search")) ) ] ] ]; LeftNodeBox->AddSlot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(Settings->GetInputPinPadding()) [ SNew(SBox) .MaxDesiredWidth(200.0f) .Padding(FMargin(2,0)) [ SNew(SComboButton) .ButtonStyle( FAppStyle::Get(), "PropertyEditor.AssetComboStyle" ) .ToolTipText(this, &SGraphNodeGetSequenceBinding::GetToolTipText) .ForegroundColor(this, &SGraphNodeGetSequenceBinding::OnGetComboForeground) .ButtonColorAndOpacity(this, &SGraphNodeGetSequenceBinding::OnGetWidgetBackground) .ContentPadding(FMargin(2,2,2,1)) .MenuPlacement(MenuPlacement_BelowAnchor) .ButtonContent() [ GetCurrentItemWidget( SNew(STextBlock) .TextStyle( FAppStyle::Get(), "PropertyEditor.AssetClass" ) .Font( FAppStyle::GetFontStyle( "PropertyWindow.NormalFont" ) ) .ColorAndOpacity(this, &SGraphNodeGetSequenceBinding::OnGetComboForeground) ) ] .OnGetMenuContent(this, &SGraphNodeGetSequenceBinding::GetPickerMenu) ] ]; } private: virtual void SetCurrentValue(const FMovieSceneObjectBindingID& InBindingId) override { const FScopedTransaction Transaction(LOCTEXT("SetBindng", "Set Binding")); GraphNode->Modify(); CastChecked<UK2Node_GetSequenceBinding>(GraphNode)->Binding = InBindingId; bNeedsUpdate = true; } virtual FMovieSceneObjectBindingID GetCurrentValue() const override { return CastChecked<UK2Node_GetSequenceBinding>(GraphNode)->Binding; } virtual UMovieSceneSequence* GetSequence() const override { return CastChecked<UK2Node_GetSequenceBinding>(GraphNode)->SourceMovieSequence; } FSlateColor OnGetComboForeground() const { return FSlateColor( FLinearColor( 1.f, 1.f, 1.f, IsHovered() ? 1.f : 0.6f ) ); } FSlateColor OnGetWidgetForeground() const { return FSlateColor( FLinearColor( 1.f, 1.f, 1.f, IsHovered() ? 1.f : 0.15f ) ); } FSlateColor OnGetWidgetBackground() const { return FSlateColor( FLinearColor( 1.f, 1.f, 1.f, IsHovered() ? 0.8f : 0.4f ) ); } private: TWeakObjectPtr<UMovieSceneSequence> LastSequence; bool bNeedsUpdate; }
572 Возвращает SNew(SGraphNodeGetSequenceBinding, this)
```

<a id="sym-1062761"></a>

## UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::SLATE_BEGIN_ARGS

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 327 · function

```
UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::SLATE_BEGIN_ARGS(SGraphNodeGetSequenceBinding)
```

AST · строки 327–327

```
327 Пустое тело функции.
```

<a id="sym-1062762"></a>

## UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::SGraphNodeGetSequenceBinding

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 330 · function

```
SLATE_END_ARGS () UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::SGraphNodeGetSequenceBinding()
```

AST · строки 330–332

```
331 Инициализирует — : FMovieSceneObjectBindingIDPicker(MovieSceneSequenceID::Root, nullptr)
332 Пустое тело функции.
```

<a id="sym-1062763"></a>

## UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::Construct

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 334 · function

```
void UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::Construct(const FArguments & InArgs,UK2Node_GetSequenceBinding * InNode)
```

AST · строки 334–340

```
336 Записывает в bNeedsUpdate значение false
337 Записывает в GraphNode значение InNode
338 Вызывает Initialize()
339 Вызывает UpdateGraphNode()
```

<a id="sym-1062764"></a>

## UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::Tick

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 342 · function

```
void UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 342–357

```
344 Объявляет — UK2Node_GetSequenceBinding* Node = CastChecked<UK2Node_GetSequenceBinding>(GraphNode);
346 Если (bNeedsUpdate || Node->SourceMovieSequence != LastSequence.Get())
348   Вызывает Initialize()
349   Вызывает UpdateGraphNode()
351   Записывает в bNeedsUpdate значение false
354 Записывает в LastSequence значение Node->SourceMovieSequence
356 Вызывает SGraphNode::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
```

<a id="sym-1062765"></a>

## UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::CreateStandardPinWidget

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 359 · function

```
void UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::CreateStandardPinWidget(UEdGraphPin * Pin)
```

AST · строки 359–369

```
361 Если (Pin->PinName == SequencePinName)
363   Вызывает CreateDetailsPickers()
365 Иначе
367   Вызывает SGraphNode::CreateStandardPinWidget(Pin)
```

<a id="sym-1062766"></a>

## UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::OnAssetSelectedFromPicker

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 371 · function

```
void UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::OnAssetSelectedFromPicker(const FAssetData & AssetData)
```

AST · строки 371–376

```
373 Вызывает CastChecked<UK2Node_GetSequenceBinding>(GraphNode)->SetSequence(AssetData)
374 Вызывает Initialize()
375 Вызывает UpdateGraphNode()
```

<a id="sym-1062767"></a>

## UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::GetAssetName

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 378 · function

```
FText UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::GetAssetName() const
```

AST · строки 378–381

```
380 Возвращает CastChecked<UK2Node_GetSequenceBinding>(GraphNode)->GetSequenceName()
```

<a id="sym-1062768"></a>

## UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::GenerateAssetPicker

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 383 · function

```
TSharedRef<SWidget> UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::GenerateAssetPicker()
```

AST · строки 383–405

```
385 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::Get().LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
387 Объявляет — FAssetPickerConfig AssetPickerConfig;
388 Вызывает AssetPickerConfig.Filter.ClassPaths.Add(UMovieSceneSequence::StaticClass()->GetClassPathName())
389 Записывает в AssetPickerConfig.bAllowNullSelection значение true
390 Записывает в AssetPickerConfig.Filter.bRecursiveClasses значение true
391 Записывает в AssetPickerConfig.OnAssetSelected значение FOnAssetSelected::CreateSP(this, &SGraphNodeGetSequenceBinding::OnAssetSelectedFromPicker)
392 Записывает в AssetPickerConfig.InitialAssetViewType значение EAssetViewType::List
393 Записывает в AssetPickerConfig.bAllowDragging значение false
395 Возвращает SNew(SBox) .HeightOverride(300) .WidthOverride(300) [ SNew(SBorder) .BorderImage( FAppStyle::GetBrush("Menu.Background") ) [ ContentBrowserModule.Get().CreateAssetPicker(AssetPickerConfig) ] ]
```

<a id="sym-1062769"></a>

## UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::UseSelectedAsset

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 407 · function

```
FReply UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::UseSelectedAsset()
```

AST · строки 407–417

```
409 Объявляет — UMovieSceneSequence* Sequence = Cast<UMovieSceneSequence>(GEditor->GetSelectedObjects()->GetTop(UMovieSceneSequence::StaticClass()));
410 Если (Sequence)
412   Вызывает CastChecked<UK2Node_GetSequenceBinding>(GraphNode)->SetSequence(Sequence)
413   Вызывает Initialize()
414   Вызывает UpdateGraphNode()
416 Возвращает FReply::Handled()
```

<a id="sym-1062770"></a>

## UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::BrowseToAsset

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 419 · function

```
FReply UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::BrowseToAsset()
```

AST · строки 419–428

```
421 Объявляет — UMovieSceneSequence* Sequence = CastChecked<UK2Node_GetSequenceBinding>(GraphNode)->SourceMovieSequence;
422 Если (Sequence)
424   Объявляет — TArray<UObject*> Objects{ Sequence };
425   Вызывает GEditor->SyncBrowserToObjects(Objects)
427 Возвращает FReply::Handled()
```

<a id="sym-1062771"></a>

## UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::CreateDetailsPickers

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 430 · function

```
void UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::CreateDetailsPickers()
```

AST · строки 430–531

```
432 Операция — LeftNodeBox->AddSlot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(Settings->GetInputPinPadding()) [ SNew(SHorizontalBox) // Asset Combo +SHorizontalBox::Slot() .AutoWidth() .Padding(2,0) .MaxWidth(200.0f) [ SNew(SComboButton) .ButtonStyle( FAppStyle::Get(), "PropertyEditor.AssetComboStyle" ) .ForegroundColor(this, &SGraphNodeGetSequenceBinding::OnGetComboForeground) .ButtonColorAndOpacity(this, &SGraphNodeGetSequenceBinding::OnGetWidgetBackground) .ContentPadding(FMargin(2,2,2,1)) .MenuPlacement(MenuPlacement_BelowAnchor) .ButtonContent() [ SNew(STextBlock) .ColorAndOpacity(this, &SGraphNodeGetSequenceBinding::OnGetComboForeground) .TextStyle( FAppStyle::Get(), "PropertyEditor.AssetClass" ) .Font( FAppStyle::GetFontStyle( "PropertyWindow.NormalFont" ) ) .Text( this, &SGraphNodeGetSequenceBinding::GetAssetName ) ] .OnGetMenuContent(this, &SGraphNodeGetSequenceBinding::GenerateAssetPicker) ] // Use button +SHorizontalBox::Slot() .AutoWidth() .Padding(1,0) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .OnClicked(this, &SGraphNodeGetSequenceBinding::UseSelectedAsset) .ButtonColorAndOpacity(this, &SGraphNodeGetSequenceBinding::OnGetWidgetBackground) .ContentPadding(1.f) .ToolTipText(LOCTEXT("GraphNodeGetSequenceBinding_Use_Tooltip", "Use asset browser selection")) [ SNew(SImage) .ColorAndOpacity(this, &SGraphNodeGetSequenceBinding::OnGetWidgetForeground) .Image( FAppStyle::GetBrush(TEXT("Icons.CircleArrowLeft")) ) ] ] // Browse button +SHorizontalBox::Slot() .AutoWidth() .Padding(1,0) .VAlign(VAlign_Center) [ SNew(SButton) .ButtonStyle( FAppStyle::Get(), "NoBorder" ) .OnClicked(this, &SGraphNodeGetSequenceBinding::BrowseToAsset) .ButtonColorAndOpacity(this, &SGraphNodeGetSequenceBinding::OnGetWidgetBackground) .ContentPadding(0) .ToolTipText(LOCTEXT("GraphNodeGetSequenceBinding_Browse_Tooltip", "Browse")) [ SNew(SImage) .ColorAndOpacity(this, &SGraphNodeGetSequenceBinding::OnGetWidgetForeground) .Image( FAppStyle::GetBrush(TEXT("Icons.Search")) ) ] ] ]
502 Операция — LeftNodeBox->AddSlot() .AutoHeight() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(Settings->GetInputPinPadding()) [ SNew(SBox) .MaxDesiredWidth(200.0f) .Padding(FMargin(2,0)) [ SNew(SComboButton) .ButtonStyle( FAppStyle::Get(), "PropertyEditor.AssetComboStyle" ) .ToolTipText(this, &SGraphNodeGetSequenceBinding::GetToolTipText) .ForegroundColor(this, &SGraphNodeGetSequenceBinding::OnGetComboForeground) .ButtonColorAndOpacity(this, &SGraphNodeGetSequenceBinding::OnGetWidgetBackground) .ContentPadding(FMargin(2,2,2,1)) .MenuPlacement(MenuPlacement_BelowAnchor) .ButtonContent() [ GetCurrentItemWidget( SNew(STextBlock) .TextStyle( FAppStyle::Get(), "PropertyEditor.AssetClass" ) .Font( FAppStyle::GetFontStyle( "PropertyWindow.NormalFont" ) ) .ColorAndOpacity(this, &SGraphNodeGetSequenceBinding::OnGetComboForeground) ) ] .OnGetMenuContent(this, &SGraphNodeGetSequenceBinding::GetPickerMenu) ] ]
```

<a id="sym-1062772"></a>

## UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::SetCurrentValue

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 535 · function

```
void UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::SetCurrentValue(const FMovieSceneObjectBindingID & InBindingId)
```

AST · строки 535–542

```
537 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetBindng", "Set Binding"));
538 Вызывает GraphNode->Modify()
540 Записывает в CastChecked<UK2Node_GetSequenceBinding>(GraphNode)->Binding значение InBindingId
541 Записывает в bNeedsUpdate значение true
```

<a id="sym-1062773"></a>

## UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::GetCurrentValue

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 543 · function

```
FMovieSceneObjectBindingID UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::GetCurrentValue() const
```

AST · строки 543–546

```
545 Возвращает CastChecked<UK2Node_GetSequenceBinding>(GraphNode)->Binding
```

<a id="sym-1062774"></a>

## UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::GetSequence

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 547 · function

```
UMovieSceneSequence * UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::GetSequence() const
```

AST · строки 547–550

```
549 Возвращает CastChecked<UK2Node_GetSequenceBinding>(GraphNode)->SourceMovieSequence
```

<a id="sym-1062775"></a>

## UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::OnGetComboForeground

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 552 · function

```
FSlateColor UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::OnGetComboForeground() const
```

AST · строки 552–555

```
554 Возвращает FSlateColor( FLinearColor( 1.f, 1.f, 1.f, IsHovered() ? 1.f : 0.6f ) )
```

<a id="sym-1062776"></a>

## UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::OnGetWidgetForeground

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 557 · function

```
FSlateColor UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::OnGetWidgetForeground() const
```

AST · строки 557–560

```
559 Возвращает FSlateColor( FLinearColor( 1.f, 1.f, 1.f, IsHovered() ? 1.f : 0.15f ) )
```

<a id="sym-1062777"></a>

## UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::OnGetWidgetBackground

Source/Editor/MovieSceneTools/Private/K2Node_GetSequenceBinding.cpp, строка 562 · function

```
FSlateColor UK2Node_GetSequenceBinding::CreateVisualWidget::SGraphNodeGetSequenceBinding::OnGetWidgetBackground() const
```

AST · строки 562–565

```
564 Возвращает FSlateColor( FLinearColor( 1.f, 1.f, 1.f, IsHovered() ? 0.8f : 0.4f ) )
```

<a id="sym-1062778"></a>

## FLevelSequenceFBXInterop::FLevelSequenceFBXInterop

Source/Editor/MovieSceneTools/Private/LevelSequenceFBXInterop.cpp, строка 30 · function

```
FLevelSequenceFBXInterop::FLevelSequenceFBXInterop(TSharedRef<ISequencer> InSequencer)
```

AST · строки 30–33

```
31 Инициализирует — : WeakSequencer(InSequencer)
32 Пустое тело функции.
```

<a id="sym-1062779"></a>

## FLevelSequenceFBXInterop::ImportFBX

Source/Editor/MovieSceneTools/Private/LevelSequenceFBXInterop.cpp, строка 35 · function

```
void FLevelSequenceFBXInterop::ImportFBX()
```

AST · строки 35–62

```
37 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
38 Если (!Sequencer)
40   Завершает вызов без значения
43 Объявляет — using namespace UE::Sequencer;
45 Объявляет — TMap<FGuid, FString> ObjectBindingNameMap;
47 Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = Sequencer->GetViewModel();
48 Объявляет — TSharedPtr<FOutlinerViewModel> OutlinerViewModel = EditorViewModel->GetOutliner();
49 Объявляет — TParentFirstChildIterator<IObjectBindingExtension> ObjectBindingIt = OutlinerViewModel->GetRootItem()->GetDescendantsOfType<IObjectBindingExtension>();
53 Цикл — for ( ; ObjectBindingIt; ++ObjectBindingIt)
55   Объявляет — FGuid ObjectBinding = ObjectBindingIt->GetObjectGuid();
56   Вызывает ObjectBindingNameMap.Add(ObjectBinding, (*ObjectBindingIt).AsModel()->CastThisChecked<IOutlinerExtension>()->GetLabel().ToString())
58   Вызывает ObjectBindingIt.IgnoreCurrentChildren()
61 Вызывает MovieSceneToolHelpers::ImportFBXWithDialog(Sequencer->GetFocusedMovieSceneSequence(), *Sequencer, ObjectBindingNameMap, TOptional<bool>())
```

<a id="sym-1062780"></a>

## FLevelSequenceFBXInterop::ImportFBXOntoSelectedNodes

Source/Editor/MovieSceneTools/Private/LevelSequenceFBXInterop.cpp, строка 64 · function

```
void FLevelSequenceFBXInterop::ImportFBXOntoSelectedNodes()
```

AST · строки 64–85

```
66 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
67 Если (!Sequencer)
69   Завершает вызов без значения
72 Объявляет — using namespace UE::Sequencer;
75 Объявляет — TMap<FGuid, FString> ObjectBindingNameMap;
77 Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = Sequencer->GetViewModel();
78 Перебор — for (TViewModelPtr<FObjectBindingModel> ObjectBindingNode : EditorViewModel->GetSelection()->Outliner.Filter<FObjectBindingModel>())
80   Объявляет — FGuid ObjectBinding = ObjectBindingNode->GetObjectGuid();
81   Вызывает ObjectBindingNameMap.Add(ObjectBinding, ObjectBindingNode->GetLabel().ToString())
84 Вызывает MovieSceneToolHelpers::ImportFBXWithDialog(Sequencer->GetFocusedMovieSceneSequence(), *Sequencer, ObjectBindingNameMap, TOptional<bool>(false))
```

<a id="sym-1062781"></a>

## FLevelSequenceFBXInterop::ExportFBX

Source/Editor/MovieSceneTools/Private/LevelSequenceFBXInterop.cpp, строка 87 · function

```
void FLevelSequenceFBXInterop::ExportFBX()
```

AST · строки 87–220

```
89 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
90 Если (!Sequencer)
92   Завершает вызов без значения
95 Объявляет — using namespace UE::Sequencer;
97 Объявляет — TArray<UExporter*> Exporters;
98 Объявляет — TArray<FString> SaveFilenames;
99 Объявляет — IDesktopPlatform* DesktopPlatform = FDesktopPlatformModule::Get();
100 Объявляет — bool bExportFileNamePicked = false;
101 Если ( DesktopPlatform != NULL )
103   Объявляет — FString FileTypes = "FBX document (*.fbx)|*.fbx";
104   Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
105   Цикл — for (TObjectIterator<UClass> It; It; ++It)
107     Если (!It->IsChildOf(UExporter::StaticClass()) || It->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
109       Переходит к следующей итерации — continue;
112     Объявляет — UExporter* Default = It->GetDefaultObject<UExporter>();
113     Если (!Default->SupportsObject(Sequence))
115       Переходит к следующей итерации — continue;
118     Цикл — for (int32 i = 0; i < Default->FormatExtension.Num(); ++i)
121       Объявляет — const FString& FormatExtension = Default->FormatExtension[i].ToLower();
122       Объявляет — const FString& FormatDescription = Default->FormatDescription[i];
124       Если (FileTypes.Len() > 0)
126         Обновляет FileTypes операцией += с TEXT("|")
129       Обновляет FileTypes операцией += с FString::Printf(TEXT("%s (*.%s)|*.%s"), *FormatDescription, *FormatExtension, *FormatExtension)
132     Вызывает Exporters.Add(Default)
135   Записывает в bExportFileNamePicked значение DesktopPlatform->SaveFileDialog( FSlateApplication::Get().FindBestParentWindowHandleForDialogs(nullptr), LOCTEXT( "ExportLevelSequence", "Export Level Sequence" ).ToString(), *( FEditorDirectories::Get().GetLastDirectory( ELastDirectory::FBX ) ), TEXT( "" ), *FileTypes, EFileDialogFlags::None, SaveFilenames )
145 Если ( bExportFileNamePicked )
147   Объявляет — FString ExportFilename = SaveFilenames[0];
148   Вызывает FEditorDirectories::Get().SetLastDirectory( ELastDirectory::FBX, FPaths::GetPath( ExportFilename ) )
151   Вызывает FSequencerUtilities::SynchronizeExternalSelectionWithSequencerSelection(Sequencer.ToSharedRef())
154   Объявляет — TArray<FGuid> Bindings;
155   Объявляет — TArray<UMovieSceneTrack*> Tracks;
156   Объявляет — UMovieScene* MovieScene = Sequencer->GetFocusedMovieSceneSequence()->GetMovieScene();
157   Объявляет — TSharedPtr<FSequencerEditorViewModel> EditorViewModel = Sequencer->GetViewModel();
158   Перебор — for (FViewModelPtr Node : EditorViewModel->GetSelection()->Outliner)
160     Если (TViewModelPtr<IObjectBindingExtension> ObjectBindingNode = Node.ImplicitCast())
162       Вызывает Bindings.Add(ObjectBindingNode->GetObjectGuid())
164       Перебор — for (TViewModelPtr<IOutlinerExtension> DescendantNode : Node->GetDescendantsOfType<IOutlinerExtension>())
166         Если (!EditorViewModel->GetSelection()->Outliner.IsSelected(DescendantNode) && DescendantNode.AsModel()->IsA<IObjectBindingExtension>())
168           Объявляет — IObjectBindingExtension* DescendantObjectBindingNode = DescendantNode.AsModel()->CastThisChecked<IObjectBindingExtension>();
169           Вызывает Bindings.Add(DescendantObjectBindingNode->GetObjectGuid())
173     Иначе
173       Если (TViewModelPtr<ITrackExtension> TrackNode = Node.ImplicitCast())
175         Объявляет — UMovieSceneTrack* Track = TrackNode->GetTrack();
176         Если (Track && MovieScene->ContainsTrack(*Track))
178           Вызывает Tracks.Add(Track)
183   Объявляет — FString FileExtension = FPaths::GetExtension(ExportFilename);
184   Если (FileExtension == TEXT("fbx"))
186     Вызывает ExportFBXInternal(ExportFilename, Bindings, (Bindings.Num() + Tracks.Num()) > 0 ? Tracks : MovieScene->GetTracks())
188   Иначе
190     Перебор — for (UExporter* Exporter : Exporters)
192       Если (Exporter->FormatExtension.Contains(FileExtension))
194         Объявляет — USequencerExportTask* ExportTask = NewObject<USequencerExportTask>();
195         Объявляет — TStrongObjectPtr<USequencerExportTask> ExportTaskGuard(ExportTask);
196         Записывает в ExportTask->Object значение Sequencer->GetFocusedMovieSceneSequence()
197         Записывает в ExportTask->Exporter значение nullptr
198         Записывает в ExportTask->Filename значение ExportFilename
199         Записывает в ExportTask->bSelected значение false
200         Записывает в ExportTask->bReplaceIdentical значение true
201         Записывает в ExportTask->bPrompt значение false
202         Записывает в ExportTask->bUseFileArchive значение false
203         Записывает в ExportTask->bWriteEmptyFiles значение false
204         Записывает в ExportTask->bAutomated значение false
205         Записывает в ExportTask->Exporter значение NewObject<UExporter>(GetTransientPackage(), Exporter->GetClass())
207         Записывает в ExportTask->SequencerContext значение Sequencer->GetPlaybackContext()
209         Вызывает UExporter::RunAssetExportTask(ExportTask)
211         Записывает в ExportTask->Object значение nullptr
212         Записывает в ExportTask->Exporter значение nullptr
213         Записывает в ExportTask->SequencerContext значение nullptr
215         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1062782"></a>

## FLevelSequenceFBXInterop::ExportFBXInternal

Source/Editor/MovieSceneTools/Private/LevelSequenceFBXInterop.cpp, строка 222 · function

```
void FLevelSequenceFBXInterop::ExportFBXInternal(const FString & ExportFilename,const TArray<FGuid> & Bindings,const TArray<UMovieSceneTrack * > & Tracks)
```

AST · строки 222–277

```
224 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
225 Если (!Sequencer)
227   Завершает вызов без значения
230 Объявляет — UnFbx::FFbxExporter* Exporter = UnFbx::FFbxExporter::GetInstance();
232 Объявляет — bool ExportCancel = false;
233 Объявляет — bool ExportAll = false;
234 Вызывает Exporter->FillExportOptions(false, true, ExportFilename, ExportCancel, ExportAll)
235 Если (!ExportCancel)
237   Объявляет — UMovieSceneSequence* MovieSceneSequence = Sequencer->GetFocusedMovieSceneSequence();
238   Объявляет — UMovieSceneSequence* RootMovieSceneSequence = Sequencer->GetRootMovieSceneSequence();
239   Объявляет — UMovieScene* MovieScene = MovieSceneSequence->GetMovieScene();
240   Объявляет — UObject* PlaybackContext = Sequencer->GetPlaybackContext();
241   Объявляет — UWorld* World = PlaybackContext ? PlaybackContext->GetWorld() : nullptr;
242   Объявляет — FMovieSceneSequenceIDRef Template = Sequencer->GetFocusedTemplateID();
243   Объявляет — UnFbx::FFbxExporter::FLevelSequenceNodeNameAdapter NodeNameAdapter(MovieScene, Sequencer.Get(), Template);
246   Объявляет — FAllSpawnableRestoreState SpawnableRestoreState(Sequencer->GetSharedPlaybackState().ToSharedPtr());
247   Если (SpawnableRestoreState.bWasChanged)
250     Вызывает Sequencer->SetLocalTimeDirectly(UE::MovieScene::DiscreteInclusiveLower(FSequencerUtilities::GetTimeBounds(Sequencer.ToSharedRef())))
253   Объявляет — FMovieSceneSequenceTransform RootToLocalTransform = Sequencer->GetFocusedMovieSceneSequenceTransform();
254   Объявляет — FAnimExportSequenceParameters AESP;
255   Записывает в AESP.Player значение Sequencer.Get()
256   Записывает в AESP.RootToLocalTransform значение RootToLocalTransform
257   Записывает в AESP.MovieSceneSequence значение MovieSceneSequence
258   Записывает в AESP.RootMovieSceneSequence значение RootMovieSceneSequence
259   Если (MovieSceneToolHelpers::ExportFBX(World, AESP, Bindings, Tracks, NodeNameAdapter, Template, ExportFilename))
261     Объявляет — FNotificationInfo Info(NSLOCTEXT("Sequencer", "ExportFBXSucceeded", "FBX Export Succeeded."));
262     Записывает в Info.Hyperlink значение FSimpleDelegate::CreateStatic([](FString InFilename) { FPlatformProcess::ExploreFolder(*InFilename); }, ExportFilename)
263     Записывает в Info.HyperlinkText значение FText::FromString(ExportFilename)
264     Записывает в Info.ExpireDuration значение 5.0f
265     Вызывает FSlateNotificationManager::Get().AddNotification(Info)->SetCompletionState(SNotificationItem::CS_Success)
267   Иначе
269     Объявляет — FNotificationInfo Info(NSLOCTEXT("Sequencer", "ExportFBXFailed", "FBX Export Failed."));
270     Записывает в Info.ExpireDuration значение 5.0f
271     Вызывает FSlateNotificationManager::Get().AddNotification(Info)->SetCompletionState(SNotificationItem::CS_Fail)
275   Вызывает Sequencer->ForceEvaluate()
```

<a id="sym-1062783"></a>

## FLevelSequenceFBXInterop::ExportFBXInternal::__anonc54faf360102

Source/Editor/MovieSceneTools/Private/LevelSequenceFBXInterop.cpp, строка 262 · function

```
FLevelSequenceFBXInterop::ExportFBXInternal::__anonc54faf360102(FString InFilename)
```

Лямбда AST · строки 262–262

```
262 Захват лямбды — []
262 Вызывает FPlatformProcess::ExploreFolder(*InFilename)
```

<a id="sym-1062784"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/MovieSceneTools/Private/MVVM/MovieSceneToolsViewModelTypeIDs.cpp, строка 18 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FCameraCutTrackModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

Комментарий исходника

```
Model types
```

<a id="sym-1062785"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/MovieSceneTools/Private/MVVM/MovieSceneToolsViewModelTypeIDs.cpp, строка 19 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FCinematicShotTrackModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1062786"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/MovieSceneTools/Private/MVVM/MovieSceneToolsViewModelTypeIDs.cpp, строка 20 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FBindingLifetimeTrackModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1062787"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/MovieSceneTools/Private/MVVM/MovieSceneToolsViewModelTypeIDs.cpp, строка 21 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FTimeWarpChannelModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1062788"></a>

## UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE

Source/Editor/MovieSceneTools/Private/MVVM/MovieSceneToolsViewModelTypeIDs.cpp, строка 22 · prototype

```
UE::Sequencer::UE_SEQUENCER_DEFINE_CASTABLE(FScalingAnchorsModel)
```

[Одноимённые определения макроса](macros.md#macro-1980)

<a id="sym-1062789"></a>

## UE::Sequencer::FBindingLifetimeTrackModel::CreateTrackModel

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/BindingLifetimeTrackModel.cpp, строка 14 · function

```
TSharedPtr<FTrackModel> UE::Sequencer::FBindingLifetimeTrackModel::CreateTrackModel(UMovieSceneTrack * Track)
```

AST · строки 14–21

```
16 Если (UMovieSceneBindingLifetimeTrack* BindingLifetimeTrack = Cast<UMovieSceneBindingLifetimeTrack>(Track))
18   Возвращает MakeShared<FBindingLifetimeTrackModel>(BindingLifetimeTrack)
20 Возвращает nullptr
```

<a id="sym-1062790"></a>

## UE::Sequencer::FBindingLifetimeTrackModel::FBindingLifetimeTrackModel

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/BindingLifetimeTrackModel.cpp, строка 23 · function

```
UE::Sequencer::FBindingLifetimeTrackModel::FBindingLifetimeTrackModel(UMovieSceneBindingLifetimeTrack * Track)
```

AST · строки 23–26

```
24 Инициализирует — : FTrackModel(Track)
25 Пустое тело функции.
```

<a id="sym-1062791"></a>

## UE::Sequencer::FBindingLifetimeTrackModel::OnConstruct

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/BindingLifetimeTrackModel.cpp, строка 28 · function

```
void UE::Sequencer::FBindingLifetimeTrackModel::OnConstruct()
```

AST · строки 28–32

```
30 Вызывает FTrackModel::OnConstruct()
31 Вызывает RecalculateInverseLifetimeRange()
```

<a id="sym-1062792"></a>

## UE::Sequencer::FBindingLifetimeTrackModel::RecalculateInverseLifetimeRange

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/BindingLifetimeTrackModel.cpp, строка 34 · function

```
void UE::Sequencer::FBindingLifetimeTrackModel::RecalculateInverseLifetimeRange()
```

AST · строки 34–40

```
36 Объявляет — TArray<FFrameNumberRange> SectionRanges;
37 Вызывает Algo::Transform(GetSectionModels().IterateSubList<FSectionModel>(), SectionRanges, [](const TViewModelPtr<FSectionModel>& Item) { return Item->GetRange(); })
39 Записывает в InverseLifetimeRange значение UMovieSceneBindingLifetimeTrack::CalculateInverseLifetimeRange(SectionRanges)
```

<a id="sym-1062793"></a>

## UE::Sequencer::FBindingLifetimeTrackModel::RecalculateInverseLifetimeRange::__anon5b30c0770102

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/BindingLifetimeTrackModel.cpp, строка 37 · function

```
UE::Sequencer::FBindingLifetimeTrackModel::RecalculateInverseLifetimeRange::__anon5b30c0770102(const TViewModelPtr<FSectionModel>& Item)
```

Лямбда AST · строки 37–37

```
37 Захват лямбды — []
37 Возвращает Item->GetRange()
```

<a id="sym-1062794"></a>

## UE::Sequencer::FBindingLifetimeTrackModel::GetSortingKey

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/BindingLifetimeTrackModel.cpp, строка 42 · function

```
FSortingKey UE::Sequencer::FBindingLifetimeTrackModel::GetSortingKey() const
```

AST · строки 42–50

```
44 Объявляет — FSortingKey SortingKey;
45 Если (UMovieSceneTrack* Track = GetTrack())
47   Записывает в SortingKey.CustomOrder значение Track->GetSortingOrder()
49 Возвращает SortingKey.PrioritizeBy(4)
```

<a id="sym-1062795"></a>

## UE::Sequencer::FBindingLifetimeTrackModel::OnDeferredModifyFlush

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/BindingLifetimeTrackModel.cpp, строка 52 · function

```
void UE::Sequencer::FBindingLifetimeTrackModel::OnDeferredModifyFlush()
```

AST · строки 52–59

```
55 Вызывает FTrackModel::OnDeferredModifyFlush()
58 Вызывает RecalculateInverseLifetimeRange()
```

<a id="sym-1062796"></a>

## UE::Sequencer::FCameraCutTrackModel::CreateTrackModel

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/CameraCutTrackModel.cpp, строка 14 · function

```
TSharedPtr<FTrackModel> UE::Sequencer::FCameraCutTrackModel::CreateTrackModel(UMovieSceneTrack * Track)
```

AST · строки 14–21

```
16 Если (UMovieSceneCameraCutTrack* CameraCutTrack = Cast<UMovieSceneCameraCutTrack>(Track))
18   Возвращает MakeShared<FCameraCutTrackModel>(CameraCutTrack)
20 Возвращает nullptr
```

<a id="sym-1062797"></a>

## UE::Sequencer::FCameraCutTrackModel::FCameraCutTrackModel

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/CameraCutTrackModel.cpp, строка 23 · function

```
UE::Sequencer::FCameraCutTrackModel::FCameraCutTrackModel(UMovieSceneCameraCutTrack * Track)
```

AST · строки 23–26

```
24 Инициализирует — : FTrackModel(Track)
25 Пустое тело функции.
```

<a id="sym-1062798"></a>

## UE::Sequencer::FCameraCutTrackModel::GetSortingKey

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/CameraCutTrackModel.cpp, строка 28 · function

```
FSortingKey UE::Sequencer::FCameraCutTrackModel::GetSortingKey() const
```

AST · строки 28–36

```
30 Объявляет — FSortingKey SortingKey;
31 Если (UMovieSceneTrack* Track = GetTrack())
33   Записывает в SortingKey.CustomOrder значение Track->GetSortingOrder()
35 Возвращает SortingKey.PrioritizeBy(4)
```

<a id="sym-1062799"></a>

## UE::Sequencer::FCameraCutTrackModel::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/CameraCutTrackModel.h, строка 26 · prototype

```
UE::Sequencer::FCameraCutTrackModel::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FCameraCutTrackModel,FTrackModel)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1062800"></a>

## UE::Sequencer::FCameraCutTrackModel::CreateTrackModel

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/CameraCutTrackModel.h, строка 28 · prototype

```
UE_API TSharedPtr<FTrackModel> UE::Sequencer::FCameraCutTrackModel::CreateTrackModel(UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062796)

<a id="sym-1062801"></a>

## UE::Sequencer::FCameraCutTrackModel::FCameraCutTrackModel

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/CameraCutTrackModel.h, строка 30 · prototype

```
UE_API UE::Sequencer::FCameraCutTrackModel::FCameraCutTrackModel(UMovieSceneCameraCutTrack * Track)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062797)

<a id="sym-1062802"></a>

## UE::Sequencer::FCameraCutTrackModel::GetSortingKey

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/CameraCutTrackModel.h, строка 32 · prototype

```
UE_API FSortingKey UE::Sequencer::FCameraCutTrackModel::GetSortingKey() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062798)

<a id="sym-1062803"></a>

## UE::Sequencer::FCinematicShotTrackModel::CreateTrackModel

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/CinematicShotTrackModel.cpp, строка 14 · function

```
TSharedPtr<FTrackModel> UE::Sequencer::FCinematicShotTrackModel::CreateTrackModel(UMovieSceneTrack * Track)
```

AST · строки 14–21

```
16 Если (UMovieSceneCinematicShotTrack* CinematicShotTrack = Cast<UMovieSceneCinematicShotTrack>(Track))
18   Возвращает MakeShared<FCinematicShotTrackModel>(CinematicShotTrack)
20 Возвращает nullptr
```

<a id="sym-1062804"></a>

## UE::Sequencer::FCinematicShotTrackModel::FCinematicShotTrackModel

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/CinematicShotTrackModel.cpp, строка 23 · function

```
UE::Sequencer::FCinematicShotTrackModel::FCinematicShotTrackModel(UMovieSceneCinematicShotTrack * Track)
```

AST · строки 23–26

```
24 Инициализирует — : FTrackModel(Track)
25 Пустое тело функции.
```

<a id="sym-1062805"></a>

## UE::Sequencer::FCinematicShotTrackModel::GetSortingKey

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/CinematicShotTrackModel.cpp, строка 28 · function

```
FSortingKey UE::Sequencer::FCinematicShotTrackModel::GetSortingKey() const
```

AST · строки 28–36

```
30 Объявляет — FSortingKey SortingKey;
31 Если (UMovieSceneTrack* Track = GetTrack())
33   Записывает в SortingKey.CustomOrder значение Track->GetSortingOrder()
35 Возвращает SortingKey.PrioritizeBy(5)
```

<a id="sym-1062806"></a>

## UE::Sequencer::FCinematicShotTrackModel::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/CinematicShotTrackModel.h, строка 26 · prototype

```
UE::Sequencer::FCinematicShotTrackModel::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FCinematicShotTrackModel,FTrackModel)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1062807"></a>

## UE::Sequencer::FCinematicShotTrackModel::CreateTrackModel

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/CinematicShotTrackModel.h, строка 28 · prototype

```
UE_API TSharedPtr<FTrackModel> UE::Sequencer::FCinematicShotTrackModel::CreateTrackModel(UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062803)

<a id="sym-1062808"></a>

## UE::Sequencer::FCinematicShotTrackModel::FCinematicShotTrackModel

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/CinematicShotTrackModel.h, строка 30 · prototype

```
UE_API UE::Sequencer::FCinematicShotTrackModel::FCinematicShotTrackModel(UMovieSceneCinematicShotTrack * Track)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062804)

<a id="sym-1062809"></a>

## UE::Sequencer::FCinematicShotTrackModel::GetSortingKey

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/CinematicShotTrackModel.h, строка 32 · prototype

```
UE_API FSortingKey UE::Sequencer::FCinematicShotTrackModel::GetSortingKey() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062805)

<a id="sym-1062810"></a>

## UE::Sequencer::FScalingAnchorsModel::InitializeObject

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/ScalingAnchorsModel.cpp, строка 27 · function

```
void UE::Sequencer::FScalingAnchorsModel::InitializeObject(TWeakObjectPtr<> InWeakObject)
```

AST · строки 27–39

```
29 Записывает в WeakAnchors значение CastChecked<UMovieSceneScalingAnchors>(InWeakObject.Get())
31 Объявляет — FToolMenuOwnerScoped OwnerScoped(this);
33 Объявляет — UToolMenu* ToolMenu = UToolMenus::Get()->ExtendMenu("Sequencer.SectionContextMenu");
34 Вызывает ToolMenu->AddDynamicSection( NAME_None, FNewToolMenuDelegate::CreateSP(this, &FScalingAnchorsModel::ExtendSectionMenu), FToolMenuInsert(NAME_None, EToolMenuInsertType::After) )
```

<a id="sym-1062811"></a>

## UE::Sequencer::FScalingAnchorsModel::GetObject

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/ScalingAnchorsModel.cpp, строка 41 · function

```
UObject * UE::Sequencer::FScalingAnchorsModel::GetObject() const
```

Возвращает результат WeakAnchors.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает WeakAnchors.Get()
```

<a id="sym-1062812"></a>

## UE::Sequencer::FScalingAnchorsModel::ExtendSectionMenu

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/ScalingAnchorsModel.cpp, строка 46 · function

```
void UE::Sequencer::FScalingAnchorsModel::ExtendSectionMenu(UToolMenu * InMenu)
```

AST · строки 46–68

```
48 Объявляет — USequencerToolMenuContext* ContextObject = InMenu->FindContext<USequencerToolMenuContext>();
49 Объявляет — TWeakPtr<ISequencer> WeakSequencer = ContextObject ? ContextObject->WeakSequencer : nullptr;
50 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
52 Если (!Sequencer || Sequencer->GetViewModel()->GetRootModel() != FViewModelPtr(FindAncestorOfType<FSequenceModel>()))
54   Завершает вызов без значения
57 Объявляет — FToolMenuSection& ScalingSection = InMenu->AddSection(TEXT("Scaling"));
59 Вызывает ScalingSection.AddMenuEntry( NAME_None, NSLOCTEXT("FScalingAnchorsModel", "CreateScalingGroup", "Create Scaling Group"), FText(), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FScalingAnchorsModel::CreateScalingGroup, WeakSequencer) ) )
```

<a id="sym-1062813"></a>

## UE::Sequencer::FScalingAnchorsModel::CreateScalingGroup

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/ScalingAnchorsModel.cpp, строка 70 · function

```
void UE::Sequencer::FScalingAnchorsModel::CreateScalingGroup(TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 70–85

```
72 Объявляет — UMovieSceneScalingAnchors* Anchors = WeakAnchors.Get();
73 Объявляет — TSharedPtr<ISequencer> Sequencer = InWeakSequencer.Pin();
75 Если (Sequencer && Anchors)
77   Объявляет — FGuid NewGuid = FGuid::NewGuid();
79   Объявляет — FMovieSceneAnchorsScalingGroup& Group = Anchors->GetOrCreateScalingGroup(NewGuid);
80   Перебор — for (TSharedPtr<FSectionModel> Section : Sequencer->GetViewModel()->GetSelection()->TrackArea.Filter<FSectionModel>())
82     Вызывает Group.Sections.Add(Section->GetSection())
```

<a id="sym-1062814"></a>

## UE::Sequencer::FScalingAnchorsModel::UpdateViewSpaces

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/ScalingAnchorsModel.cpp, строка 87 · function

```
void UE::Sequencer::FScalingAnchorsModel::UpdateViewSpaces(FTrackAreaViewModel & TrackAreaViewModel)
```

AST · строки 87–205

```
89 Объявляет — using namespace UE::MovieScene;
91 Объявляет — FSectionModelStorageExtension* SectionModelStorage = TrackAreaViewModel.GetEditor()->GetRootModel()->CastDynamic<FSectionModelStorageExtension>();
93 Объявляет — UMovieSceneScalingAnchors* Anchors = WeakAnchors.Get();
94 Если (Anchors)
96   Операция — class FAnchorsSpace : public FTrackAreaViewSpace { public: FAnchorsSpace(TWeakObjectPtr<UMovieSceneScalingAnchors> InWeakAnchors, TWeakPtr<ISequencer> InWeakSequencer) : WeakAnchors(InWeakAnchors) , WeakSequencer(InWeakSequencer) { } #if 0 UMovieSceneTimeWarpGetter* FindTimeWarp() const { UMovieSceneEntitySystemLinker* Linker = WeakLinker.Get(); if (!Linker || AnchorEntity.IsEmpty() || !AnchorEntity.IsValid(Linker->EntityManager)) { TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin(); if (!Sequencer) { WeakLinker = nullptr; AnchorEntity = FEntityHandle(); return nullptr; } FMovieSceneRootEvaluationTemplateInstance& Root = Sequencer->GetEvaluationTemplate(); Linker = Root.GetEntitySystemLinker(); const FSequenceInstance* SequenceInstance = Root.FindInstance(Sequencer->GetFocusedTemplateID()); if (SequenceInstance) { FMovieSceneEntityID Entity = SequenceInstance->FindEntity(WeakAnchors.Get(), UMovieSceneScalingAnchors::DefaultTimeWarpEntityID); if (Entity) { AnchorEntity = Linker->EntityManager.GetEntityHandle(Entity); WeakLinker = Linker; } } } if (AnchorEntity.IsValid(Linker->EntityManager)) { TOptionalComponentReader<TObjectPtr<UMovieSceneTimeWarpGetter>> TimeWarp = Linker->EntityManager.ReadComponent(AnchorEntity.GetEntityID(), FBuiltInComponentTypes::Get()->TimeWarp); return TimeWarp ? *TimeWarp : TObjectPtr<UMovieSceneTimeWarpGetter>(); } return nullptr; } #endif virtual double SourceToView(double SourceTime) const { using namespace UE::MovieScene; UMovieSceneScalingAnchors* Anchors = WeakAnchors.Get(); UMovieSceneTimeWarpGetter* DefaultTimeWarp = Anchors; if (!DefaultTimeWarp) { return SourceTime; } FFrameRate TickResolution = Anchors->GetTypedOuter<UMovieScene>()->GetTickResolution(); TOptional<FFrameTime> Time = DefaultTimeWarp->InverseRemapTimeCycled(SourceTime * TickResolution, 0, FInverseTransformTimeParams()); return Time ? Time.GetValue() / TickResolution : SourceTime; } virtual double ViewToSource(double ViewTime) const { UMovieSceneScalingAnchors* Anchors = WeakAnchors.Get(); UMovieSceneTimeWarpGetter* DefaultTimeWarp = Anchors; if (!DefaultTimeWarp) { return ViewTime; } FFrameRate TickResolution = Anchors->GetTypedOuter<UMovieScene>()->GetTickResolution(); return DefaultTimeWarp->RemapTime(ViewTime * TickResolution) / TickResolution; } mutable TWeakObjectPtr<UMovieSceneEntitySystemLinker> WeakLinker; TWeakObjectPtr<UMovieSceneScalingAnchors> WeakAnchors; TWeakPtr<ISequencer> WeakSequencer; mutable FEntityHandle AnchorEntity; }
179   Объявляет — TSharedPtr<ISequencer> Sequencer = TrackAreaViewModel.GetEditor()->CastThis<FSequencerEditorViewModel>()->GetSequencer();
180   Объявляет — TSharedPtr<FTrackAreaViewSpace> DefaultViewSpace = MakeShared<FAnchorsSpace>(WeakAnchors, Sequencer);
181   Вызывает TrackAreaViewModel.AddViewSpace(FGuid(), DefaultViewSpace)
183   Ветка препроцессора — #if 0
184     Если (SectionModelStorage)
186       Перебор — for (const TPair<FGuid, FMovieSceneAnchorsScalingGroup>& Pair : Anchors->GetScalingGroups())
189         Объявляет — TSharedPtr<FTrackAreaViewSpace> NewViewSpace = MakeShared<FAnchorsSpace>(WeakAnchors, Sequencer);
190         Вызывает TrackAreaViewModel.AddViewSpace(Pair.Key, NewViewSpace)
192         Перебор — for (TObjectPtr<UMovieSceneSection> Section : Pair.Value.Sections)
194           Объявляет — TSharedPtr<FSectionModel> SectionModel = SectionModelStorage->FindModelForSection(Section);
195           Если (SectionModel)
197             Объявляет — FViewSpaceClientExtensionShim& ViewSpaceExt = SectionModel->AddDynamicExtension<FViewSpaceClientExtensionShim>(Pair.Key);
198             Вызывает ViewSpaceExt.SetViewSpaceID(Pair.Key)
```

<a id="sym-1062815"></a>

## UE::Sequencer::FScalingAnchorsModel::UpdateViewSpaces::FAnchorsSpace::FAnchorsSpace

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/ScalingAnchorsModel.cpp, строка 99 · function

```
UE::Sequencer::FScalingAnchorsModel::UpdateViewSpaces::FAnchorsSpace::FAnchorsSpace(TWeakObjectPtr<UMovieSceneScalingAnchors> InWeakAnchors,TWeakPtr<ISequencer> InWeakSequencer)
```

AST · строки 99–103

```
100 Инициализирует — : WeakAnchors(InWeakAnchors) , WeakSequencer(InWeakSequencer)
102 Пустое тело функции.
```

<a id="sym-1062816"></a>

## UE::Sequencer::FScalingAnchorsModel::UpdateViewSpaces::FAnchorsSpace::SourceToView

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/ScalingAnchorsModel.cpp, строка 143 · function

```
double UE::Sequencer::FScalingAnchorsModel::UpdateViewSpaces::FAnchorsSpace::SourceToView(double SourceTime) const
```

AST · строки 143–158

```
145 Объявляет — using namespace UE::MovieScene;
147 Объявляет — UMovieSceneScalingAnchors* Anchors = WeakAnchors.Get();
148 Объявляет — UMovieSceneTimeWarpGetter* DefaultTimeWarp = Anchors;
149 Если (!DefaultTimeWarp)
151   Возвращает SourceTime
154 Объявляет — FFrameRate TickResolution = Anchors->GetTypedOuter<UMovieScene>()->GetTickResolution();
156 Объявляет — TOptional<FFrameTime> Time = DefaultTimeWarp->InverseRemapTimeCycled(SourceTime * TickResolution, 0, FInverseTransformTimeParams());
157 Возвращает Time ? Time.GetValue() / TickResolution : SourceTime
```

<a id="sym-1062817"></a>

## UE::Sequencer::FScalingAnchorsModel::UpdateViewSpaces::FAnchorsSpace::ViewToSource

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/ScalingAnchorsModel.cpp, строка 160 · function

```
double UE::Sequencer::FScalingAnchorsModel::UpdateViewSpaces::FAnchorsSpace::ViewToSource(double ViewTime) const
```

AST · строки 160–170

```
162 Объявляет — UMovieSceneScalingAnchors* Anchors = WeakAnchors.Get();
163 Объявляет — UMovieSceneTimeWarpGetter* DefaultTimeWarp = Anchors;
164 Если (!DefaultTimeWarp)
166   Возвращает ViewTime
168 Объявляет — FFrameRate TickResolution = Anchors->GetTypedOuter<UMovieScene>()->GetTickResolution();
169 Возвращает DefaultTimeWarp->RemapTime(ViewTime * TickResolution) / TickResolution
```

<a id="sym-1062818"></a>

## UE::Sequencer::FScalingAnchorsModel::UE_SEQUENCER_DECLARE_CASTABLE_API

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/ScalingAnchorsModel.h, строка 29 · prototype

```
UE::Sequencer::FScalingAnchorsModel::UE_SEQUENCER_DECLARE_CASTABLE_API(UE_API,FScalingAnchorsModel,FViewModel,IObjectModelExtension,ITrackAreaViewSpaceProviderExtension)
```

[Одноимённые определения макроса](macros.md#macro-1977)

<a id="sym-1062819"></a>

## UE::Sequencer::FScalingAnchorsModel::InitializeObject

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/ScalingAnchorsModel.h, строка 32 · prototype

```
UE_API void UE::Sequencer::FScalingAnchorsModel::InitializeObject(TWeakObjectPtr<> InWeakObject)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062810)

Комментарий исходника

```
~ Begin IObjectModelExtension
```

<a id="sym-1062820"></a>

## UE::Sequencer::FScalingAnchorsModel::GetObject

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/ScalingAnchorsModel.h, строка 33 · prototype

```
UE_API UObject * UE::Sequencer::FScalingAnchorsModel::GetObject() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062811)

<a id="sym-1062821"></a>

## UE::Sequencer::FScalingAnchorsModel::UpdateViewSpaces

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/ScalingAnchorsModel.h, строка 37 · prototype

```
UE_API void UE::Sequencer::FScalingAnchorsModel::UpdateViewSpaces(FTrackAreaViewModel & TrackAreaViewModel)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062814)

Комментарий исходника

```
~ Begin ITrackAreaViewSpaceProviderExtension
```

<a id="sym-1062822"></a>

## UE::Sequencer::FScalingAnchorsModel::ExtendSectionMenu

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/ScalingAnchorsModel.h, строка 42 · prototype

```
UE_API void UE::Sequencer::FScalingAnchorsModel::ExtendSectionMenu(UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062812)

<a id="sym-1062823"></a>

## UE::Sequencer::FScalingAnchorsModel::CreateScalingGroup

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/ScalingAnchorsModel.h, строка 43 · prototype

```
UE_API void UE::Sequencer::FScalingAnchorsModel::CreateScalingGroup(TWeakPtr<ISequencer> InWeakSequencer)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062813)

<a id="sym-1062824"></a>

## UE::Sequencer::FTimeWarpChannelModel::FTimeWarpChannelModel

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/TimeWarpChannelModel.cpp, строка 19 · function

```
UE::Sequencer::FTimeWarpChannelModel::FTimeWarpChannelModel(FName InChannelName,TWeakPtr<ISequencerSection> InSection,FMovieSceneChannelHandle InChannel)
```

AST · строки 19–21

```
20 Инициализирует — : FChannelModel(InChannelName, InSection, InChannel)
21 Пустое тело функции.
```

<a id="sym-1062825"></a>

## UE::Sequencer::FTimeWarpChannelModel::CreateOutlinerViewForColumn

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/TimeWarpChannelModel.cpp, строка 24 · function

```
TSharedPtr<SWidget> UE::Sequencer::FTimeWarpChannelModel::CreateOutlinerViewForColumn(const FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

AST · строки 24–38

```
26 Объявляет — TViewModelPtr<IOutlinerExtension> OutlinerItem = GetLinkedOutlinerItem();
28 Если (InColumnName == FCommonOutlinerNames::Add)
30   Возвращает MakeButton( LOCTEXT("ChangeTimeWarpToolTip", "Change Time Warp to utilize a different curve type"), FAppStyle::GetBrush("Sequencer.Outliner.Indicators.TimeWarp"), FOnGetContent::CreateSP(this, &FTimeWarpChannelModel::BuildReplaceTimeWarpSubMenu), OutlinerItem.AsModel())
37 Возвращает nullptr
```

<a id="sym-1062826"></a>

## UE::Sequencer::FTimeWarpChannelModel::BuildContextMenu

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/TimeWarpChannelModel.cpp, строка 41 · function

```
void UE::Sequencer::FTimeWarpChannelModel::BuildContextMenu(FMenuBuilder & MenuBuilder,TViewModelPtr<FChannelGroupOutlinerModel> GroupOwner)
```

AST · строки 41–52

```
43 Объявляет — TViewModelPtr<ITrackExtension> Track = GetLinkedOutlinerItem().AsModel()->FindAncestorOfType<ITrackExtension>();
44 Если (Track)
46   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("ReplaceTimeWarp", "Replace With"), FText(), FNewMenuDelegate::CreateSP(this, &FTimeWarpChannelModel::PopulateReplaceTimeWarpSubMenu) )
```

<a id="sym-1062827"></a>

## UE::Sequencer::FTimeWarpChannelModel::BuildReplaceTimeWarpSubMenu

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/TimeWarpChannelModel.cpp, строка 55 · function

```
TSharedRef<SWidget> UE::Sequencer::FTimeWarpChannelModel::BuildReplaceTimeWarpSubMenu()
```

AST · строки 55–60

```
57 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
58 Вызывает PopulateReplaceTimeWarpSubMenu(MenuBuilder)
59 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1062828"></a>

## UE::Sequencer::FTimeWarpChannelModel::PopulateReplaceTimeWarpSubMenu

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/TimeWarpChannelModel.cpp, строка 63 · function

```
void UE::Sequencer::FTimeWarpChannelModel::PopulateReplaceTimeWarpSubMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 63–70

```
65 Объявляет — TViewModelPtr<ISectionOwnerExtension> SectionOwner = GetLinkedOutlinerItem().AsModel()->FindAncestorOfType<ISectionOwnerExtension>();
66 Если (SectionOwner)
68   Вызывает FSequencerUtilities::PopulateTimeWarpChannelSubMenu(MenuBuilder, SectionOwner.AsWeak())
```

<a id="sym-1062829"></a>

## UE::Sequencer::FTimeWarpChannelModel::UE_SEQUENCER_DECLARE_CASTABLE

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/TimeWarpChannelModel.h, строка 21 · prototype

```
UE::Sequencer::FTimeWarpChannelModel::UE_SEQUENCER_DECLARE_CASTABLE(FTimeWarpChannelModel,FChannelModel)
```

[Одноимённые определения макроса](macros.md#macro-1976)

<a id="sym-1062830"></a>

## UE::Sequencer::FTimeWarpChannelModel::FTimeWarpChannelModel

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/TimeWarpChannelModel.h, строка 23 · prototype

```
UE::Sequencer::FTimeWarpChannelModel::FTimeWarpChannelModel(FName InChannelName,TWeakPtr<ISequencerSection> InSection,FMovieSceneChannelHandle InChannel)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062824)

<a id="sym-1062831"></a>

## UE::Sequencer::FTimeWarpChannelModel::CreateOutlinerViewForColumn

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/TimeWarpChannelModel.h, строка 26 · prototype

```
TSharedPtr<SWidget> UE::Sequencer::FTimeWarpChannelModel::CreateOutlinerViewForColumn(const FCreateOutlinerViewParams & InParams,const FName & InColumnName)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062825)

Комментарий исходника

```
~ Begin FChannelModel API
```

<a id="sym-1062832"></a>

## UE::Sequencer::FTimeWarpChannelModel::BuildContextMenu

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/TimeWarpChannelModel.h, строка 27 · prototype

```
void UE::Sequencer::FTimeWarpChannelModel::BuildContextMenu(FMenuBuilder & MenuBuilder,TViewModelPtr<FChannelGroupOutlinerModel> GroupOwner)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062826)

<a id="sym-1062833"></a>

## UE::Sequencer::FTimeWarpChannelModel::BuildReplaceTimeWarpSubMenu

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/TimeWarpChannelModel.h, строка 32 · prototype

```
TSharedRef<SWidget> UE::Sequencer::FTimeWarpChannelModel::BuildReplaceTimeWarpSubMenu()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062827)

<a id="sym-1062834"></a>

## UE::Sequencer::FTimeWarpChannelModel::PopulateReplaceTimeWarpSubMenu

Source/Editor/MovieSceneTools/Private/MVVM/ViewModels/TimeWarpChannelModel.h, строка 33 · prototype

```
void UE::Sequencer::FTimeWarpChannelModel::PopulateReplaceTimeWarpSubMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062828)

<a id="sym-1062835"></a>

## FAlphaBlendPropertyCustomization::SetAlphaBlendOption

Source/Editor/MovieSceneTools/Private/MovieSceneAlphaBlendOptionCustomization.cpp, строка 25 · function

```
void FAlphaBlendPropertyCustomization::SetAlphaBlendOption(const EAlphaBlendOption NewBlendOption)
```

AST · строки 25–43

```
27 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("AlphaBlendCustomization", "SetBlendMode", "Set Blend Mode"));
29 Вызывает TypeProperty->NotifyPreChange()
31 Объявляет — TArray<void*> RawData;
32 Вызывает TypeProperty->AccessRawData(RawData)
34 Перебор — for (void* Ptr : RawData)
36   Записывает в *((EAlphaBlendOption*)Ptr) значение NewBlendOption
39 Вызывает ButtonContent->SetType(ConvertToEasingType(NewBlendOption))
41 Вызывает TypeProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
42 Вызывает TypeProperty->NotifyFinishedChangingProperties()
```

<a id="sym-1062836"></a>

## FAlphaBlendPropertyCustomization::GetAlphaBlendOption

Source/Editor/MovieSceneTools/Private/MovieSceneAlphaBlendOptionCustomization.cpp, строка 45 · function

```
EAlphaBlendOption FAlphaBlendPropertyCustomization::GetAlphaBlendOption() const
```

AST · строки 45–59

```
47 Если (TypeProperty)
49   Объявляет — TArray<void*> RawData;
50   Вызывает TypeProperty->AccessRawData(RawData)
52   Если (RawData.Num() > 0)
54     Возвращает *((EAlphaBlendOption*)RawData[0])
58 Возвращает EAlphaBlendOption::Linear
```

<a id="sym-1062837"></a>

## FAlphaBlendPropertyCustomization::CustomizeChildren

Source/Editor/MovieSceneTools/Private/MovieSceneAlphaBlendOptionCustomization.cpp, строка 61 · function

```
void FAlphaBlendPropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 61–108

```
63 Записывает в TypeProperty значение StructPropertyHandle
66 Объявляет — TSet<EMovieSceneBuiltInEasing> FilterExclude;
67 Вызывает FilterExclude.Add(EMovieSceneBuiltInEasing::SinIn)
68 Вызывает FilterExclude.Add(EMovieSceneBuiltInEasing::SinOut)
69 Вызывает FilterExclude.Add(EMovieSceneBuiltInEasing::QuadIn)
70 Вызывает FilterExclude.Add(EMovieSceneBuiltInEasing::QuadOut)
71 Вызывает FilterExclude.Add(EMovieSceneBuiltInEasing::CubicIn)
72 Вызывает FilterExclude.Add(EMovieSceneBuiltInEasing::CubicOut)
73 Вызывает FilterExclude.Add(EMovieSceneBuiltInEasing::QuartIn)
74 Вызывает FilterExclude.Add(EMovieSceneBuiltInEasing::QuartOut)
75 Вызывает FilterExclude.Add(EMovieSceneBuiltInEasing::QuintIn)
76 Вызывает FilterExclude.Add(EMovieSceneBuiltInEasing::QuintOut)
78 Записывает в ButtonContent значение SNew(SBuiltInFunctionVisualizerWithText, ConvertToEasingType(FAlphaBlendPropertyCustomization::GetAlphaBlendOption()))
80 Объявляет — TSharedRef<SComboButton> ComboBox = SNew(SComboButton) .ToolTipText(StructPropertyHandle->GetToolTipText()) // Show the currently used curve type inside the combo box .ButtonContent() [ ButtonContent.ToSharedRef() ] // The grid of curve widgets, that appears after clicking the combo box .MenuContent() [ SNew(SEasingFunctionGridWidget) .FilterExclude(FilterExclude) .OnTypeChanged(this, &FAlphaBlendPropertyCustomization::SetType) ];
95 Объявляет — FDetailWidgetRow& Row = ChildBuilder.AddCustomRow(FText::GetEmpty()) .NameContent() [ SNew(STextBlock) .Text(StructPropertyHandle->GetPropertyDisplayName()) .ToolTipText(StructPropertyHandle->GetToolTipText()) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() .VAlign(VAlign_Center) [ ComboBox ];
```

<a id="sym-1062838"></a>

## FAlphaBlendPropertyCustomization::SetType

Source/Editor/MovieSceneTools/Private/MovieSceneAlphaBlendOptionCustomization.cpp, строка 110 · function

```
void FAlphaBlendPropertyCustomization::SetType(EMovieSceneBuiltInEasing NewType)
```

AST · строки 110–113

```
112 Вызывает SetAlphaBlendOption(ConvertFromEasingType(NewType))
```

<a id="sym-1062839"></a>

## FAlphaBlendPropertyCustomization::ConvertToEasingType

Source/Editor/MovieSceneTools/Private/MovieSceneAlphaBlendOptionCustomization.cpp, строка 115 · function

```
EMovieSceneBuiltInEasing FAlphaBlendPropertyCustomization::ConvertToEasingType(EAlphaBlendOption in) const
```

AST · строки 115–137

```
117 Выбор ветви — switch (in)
119   Ветка EAlphaBlendOption::Linear
119     Возвращает EMovieSceneBuiltInEasing::Linear
120   Ветка EAlphaBlendOption::Cubic
120     Возвращает EMovieSceneBuiltInEasing::Cubic
121   Ветка EAlphaBlendOption::CubicInOut
121     Возвращает EMovieSceneBuiltInEasing::CubicInOut
122   Ветка EAlphaBlendOption::HermiteCubic
122     Возвращает EMovieSceneBuiltInEasing::HermiteCubicInOut
123   Ветка EAlphaBlendOption::Sinusoidal
123     Возвращает EMovieSceneBuiltInEasing::SinInOut
124   Ветка EAlphaBlendOption::QuadraticInOut
124     Возвращает EMovieSceneBuiltInEasing::QuadInOut
125   Ветка EAlphaBlendOption::QuarticInOut
125     Возвращает EMovieSceneBuiltInEasing::QuartInOut
126   Ветка EAlphaBlendOption::QuinticInOut
126     Возвращает EMovieSceneBuiltInEasing::QuintInOut
127   Ветка EAlphaBlendOption::CircularIn
127     Возвращает EMovieSceneBuiltInEasing::CircIn
128   Ветка EAlphaBlendOption::CircularOut
128     Возвращает EMovieSceneBuiltInEasing::CircOut
129   Ветка EAlphaBlendOption::CircularInOut
129     Возвращает EMovieSceneBuiltInEasing::CircInOut
130   Ветка EAlphaBlendOption::ExpIn
130     Возвращает EMovieSceneBuiltInEasing::ExpoIn
131   Ветка EAlphaBlendOption::ExpOut
131     Возвращает EMovieSceneBuiltInEasing::ExpoOut
132   Ветка EAlphaBlendOption::ExpInOut
132     Возвращает EMovieSceneBuiltInEasing::ExpoInOut
133   Ветка EAlphaBlendOption::Custom
133     Возвращает EMovieSceneBuiltInEasing::Custom
136 Возвращает EMovieSceneBuiltInEasing::Linear
```

<a id="sym-1062840"></a>

## FAlphaBlendPropertyCustomization::ConvertFromEasingType

Source/Editor/MovieSceneTools/Private/MovieSceneAlphaBlendOptionCustomization.cpp, строка 139 · function

```
EAlphaBlendOption FAlphaBlendPropertyCustomization::ConvertFromEasingType(EMovieSceneBuiltInEasing in) const
```

AST · строки 139–161

```
141 Выбор ветви — switch (in)
143   Ветка EMovieSceneBuiltInEasing::Linear
143     Возвращает EAlphaBlendOption::Linear
144   Ветка EMovieSceneBuiltInEasing::Cubic
144     Возвращает EAlphaBlendOption::Cubic
145   Ветка EMovieSceneBuiltInEasing::CubicInOut
145     Возвращает EAlphaBlendOption::CubicInOut
146   Ветка EMovieSceneBuiltInEasing::HermiteCubicInOut
146     Возвращает EAlphaBlendOption::HermiteCubic
147   Ветка EMovieSceneBuiltInEasing::SinInOut
147     Возвращает EAlphaBlendOption::Sinusoidal
148   Ветка EMovieSceneBuiltInEasing::QuadInOut
148     Возвращает EAlphaBlendOption::QuadraticInOut
149   Ветка EMovieSceneBuiltInEasing::QuartInOut
149     Возвращает EAlphaBlendOption::QuarticInOut
150   Ветка EMovieSceneBuiltInEasing::QuintInOut
150     Возвращает EAlphaBlendOption::QuinticInOut
151   Ветка EMovieSceneBuiltInEasing::CircIn
151     Возвращает EAlphaBlendOption::CircularIn
152   Ветка EMovieSceneBuiltInEasing::CircOut
152     Возвращает EAlphaBlendOption::CircularOut
153   Ветка EMovieSceneBuiltInEasing::CircInOut
153     Возвращает EAlphaBlendOption::CircularInOut
154   Ветка EMovieSceneBuiltInEasing::ExpoIn
154     Возвращает EAlphaBlendOption::ExpIn
155   Ветка EMovieSceneBuiltInEasing::ExpoOut
155     Возвращает EAlphaBlendOption::ExpOut
156   Ветка EMovieSceneBuiltInEasing::ExpoInOut
156     Возвращает EAlphaBlendOption::ExpInOut
157   Ветка EMovieSceneBuiltInEasing::Custom
157     Возвращает EAlphaBlendOption::Custom
160 Возвращает EAlphaBlendOption::Linear
```

<a id="sym-1062841"></a>

## FAlphaBlendPropertyCustomization::~FAlphaBlendPropertyCustomization

Source/Editor/MovieSceneTools/Private/MovieSceneAlphaBlendOptionCustomization.h, строка 16 · prototype

```
FAlphaBlendPropertyCustomization::~FAlphaBlendPropertyCustomization()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1062842"></a>

## FAlphaBlendPropertyCustomization::CustomizeHeader

Source/Editor/MovieSceneTools/Private/MovieSceneAlphaBlendOptionCustomization.h, строка 18 · function

```
void FAlphaBlendPropertyCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1062843"></a>

## FAlphaBlendPropertyCustomization::CustomizeChildren

Source/Editor/MovieSceneTools/Private/MovieSceneAlphaBlendOptionCustomization.h, строка 19 · prototype

```
void FAlphaBlendPropertyCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062837)

<a id="sym-1062844"></a>

## FAlphaBlendPropertyCustomization::SetAlphaBlendOption

Source/Editor/MovieSceneTools/Private/MovieSceneAlphaBlendOptionCustomization.h, строка 21 · prototype

```
void FAlphaBlendPropertyCustomization::SetAlphaBlendOption(const EAlphaBlendOption NewBlendOption)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062835)

<a id="sym-1062845"></a>

## FAlphaBlendPropertyCustomization::GetAlphaBlendOption

Source/Editor/MovieSceneTools/Private/MovieSceneAlphaBlendOptionCustomization.h, строка 22 · prototype

```
EAlphaBlendOption FAlphaBlendPropertyCustomization::GetAlphaBlendOption() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062836)

<a id="sym-1062846"></a>

## FAlphaBlendPropertyCustomization::SetType

Source/Editor/MovieSceneTools/Private/MovieSceneAlphaBlendOptionCustomization.h, строка 25 · prototype

```
void FAlphaBlendPropertyCustomization::SetType(EMovieSceneBuiltInEasing NewType)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062838)

<a id="sym-1062847"></a>

## FAlphaBlendPropertyCustomization::ConvertToEasingType

Source/Editor/MovieSceneTools/Private/MovieSceneAlphaBlendOptionCustomization.h, строка 26 · prototype

```
EMovieSceneBuiltInEasing FAlphaBlendPropertyCustomization::ConvertToEasingType(EAlphaBlendOption In) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062839)

<a id="sym-1062848"></a>

## FAlphaBlendPropertyCustomization::ConvertFromEasingType

Source/Editor/MovieSceneTools/Private/MovieSceneAlphaBlendOptionCustomization.h, строка 27 · prototype

```
EAlphaBlendOption FAlphaBlendPropertyCustomization::ConvertFromEasingType(EMovieSceneBuiltInEasing In) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062840)

<a id="sym-1062849"></a>

## FMovieSceneBuiltInEasingFunctionCustomization::CustomizeDetails

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionCustomization.cpp, строка 55 · function

```
void FMovieSceneBuiltInEasingFunctionCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 55–72

```
57 Записывает в TypeProperty значение DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UMovieSceneBuiltInEasingFunction, Type))
59 Объявляет — TSet<EMovieSceneBuiltInEasing> FilterExclude;
60 Вызывает FilterExclude.Add(EMovieSceneBuiltInEasing::Custom)
61 Вызывает FilterExclude.Add(EMovieSceneBuiltInEasing::Cubic)
63 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory("Easing");
64 Вызывает DetailBuilder.HideProperty(TypeProperty)
65 Объявляет — FDetailWidgetRow& Row = Category.AddCustomRow(FText());
66 Операция — Row.WholeRowContent() [ SNew(SEasingFunctionGridWidget) .FilterExclude(FilterExclude) .OnTypeChanged(this, &FMovieSceneBuiltInEasingFunctionCustomization::SetType) ]
```

<a id="sym-1062850"></a>

## FMovieSceneBuiltInEasingFunctionCustomization::SetType

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionCustomization.cpp, строка 74 · function

```
void FMovieSceneBuiltInEasingFunctionCustomization::SetType(EMovieSceneBuiltInEasing NewType)
```

AST · строки 74–90

```
76 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("EasingFunctionCustomization", "SetEasingType", "Set Easing Type"));
78 Вызывает TypeProperty->NotifyPreChange()
80 Объявляет — TArray<void*> RawData;
81 Вызывает TypeProperty->AccessRawData(RawData)
83 Перебор — for (void* Ptr : RawData)
85   Записывает в *((EMovieSceneBuiltInEasing*)Ptr) значение NewType
88 Вызывает TypeProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
89 Вызывает TypeProperty->NotifyFinishedChangingProperties()
```

<a id="sym-1062851"></a>

## SBuiltInFunctionVisualizerWithText::Construct

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionCustomization.cpp, строка 94 · function

```
void SBuiltInFunctionVisualizerWithText::Construct(const FArguments & InArgs,EMovieSceneBuiltInEasing InValue)
```

AST · строки 94–129

```
96 Объявляет — const UEnum* EasingEnum = StaticEnum<EMovieSceneBuiltInEasing>();
97 Вызывает check(EasingEnum)
99 Записывает в FunctionVisualizer значение SNew(SBuiltInFunctionVisualizer, InValue)
100 Записывает в FunctionName значение SNew(STextBlock) .Font(IDetailLayoutBuilder::GetDetailFont()) .Text(EasingEnum->GetDisplayNameTextByValue((int64)InValue))
104 Операция — ChildSlot [ SNew(SVerticalBox) // Add curve + SVerticalBox::Slot() .HAlign(HAlign_Center) [ SNew(SBox) .WidthOverride(100.0f) .HeightOverride(50.0f) [ FunctionVisualizer.ToSharedRef() ] ] // Add curve type name + SVerticalBox::Slot() .HAlign(HAlign_Center) .AutoHeight() .Padding(0.0f, 0.0f, 0.0f, 2.0f) [ FunctionName.ToSharedRef() ] ]
```

<a id="sym-1062852"></a>

## SBuiltInFunctionVisualizerWithText::SetType

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionCustomization.cpp, строка 131 · function

```
void SBuiltInFunctionVisualizerWithText::SetType(EMovieSceneBuiltInEasing InValue)
```

AST · строки 131–138

```
133 Вызывает FunctionVisualizer->SetType(InValue)
135 Объявляет — const UEnum* EasingEnum = StaticEnum<EMovieSceneBuiltInEasing>();
136 Вызывает check(EasingEnum)
137 Вызывает FunctionName->SetText(EasingEnum->GetDisplayNameTextByValue((int64)InValue))
```

<a id="sym-1062853"></a>

## FMovieSceneBuiltInEasingFunctionCustomization::CustomizeDetails

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionCustomization.h, строка 22 · prototype

```
void FMovieSceneBuiltInEasingFunctionCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062849)

<a id="sym-1062854"></a>

## FMovieSceneBuiltInEasingFunctionCustomization::SetType

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionCustomization.h, строка 24 · prototype

```
void FMovieSceneBuiltInEasingFunctionCustomization::SetType(EMovieSceneBuiltInEasing NewType)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062850)

<a id="sym-1062855"></a>

## SBuiltInFunctionVisualizerWithText::SLATE_BEGIN_ARGS

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionCustomization.h, строка 34 · function

```
SBuiltInFunctionVisualizerWithText::SLATE_BEGIN_ARGS(SBuiltInFunctionVisualizerWithText)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1062856"></a>

## SBuiltInFunctionVisualizerWithText::SLATE_END_ARGS

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionCustomization.h, строка 35 · prototype

```
SBuiltInFunctionVisualizerWithText::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1062857"></a>

## SBuiltInFunctionVisualizerWithText::SetType

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionCustomization.h, строка 38 · prototype

```
void SBuiltInFunctionVisualizerWithText::SetType(EMovieSceneBuiltInEasing InValue)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062852)

<a id="sym-1062858"></a>

## SEasingFunctionGridWidget::FindOrAddGroup

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionGridWidget.cpp, строка 55 · function

```
SEasingFunctionGridWidget::FGroup & SEasingFunctionGridWidget::FindOrAddGroup(TArray<FGroup> & Groups,const FString & GroupName)
```

Границы Ctags · строки 55–68

```
57 Цикл — for (int32 Index = Groups.Num() - 1; Index >= 0; --Index)
59   Если (Groups[Index].GroupName == GroupName)
61     Возвращает Groups[Index]
65 Вызывает Groups.Emplace()
66 Записывает в Groups.Last().GroupName значение GroupName
67 Возвращает Groups.Last()
```

<a id="sym-1062859"></a>

## SEasingFunctionGridWidget::ConstructGroups

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionGridWidget.cpp, строка 70 · function

```
TArray<SEasingFunctionGridWidget::FGroup> SEasingFunctionGridWidget::ConstructGroups(const TSet<EMovieSceneBuiltInEasing> & FilterExclude)
```

AST с фрагментами · строки 70–89

```
72 Объявляет — const UEnum* EasingEnum = StaticEnum<EMovieSceneBuiltInEasing>();
73 Операция — check(EasingEnum) TArray<FGroup> Groups
77 Цикл — for (int32 NameIndex = 0; NameIndex < EasingEnum->NumEnums() - 1; ++NameIndex)
79   Объявляет — const FString& Grouping = EasingEnum->GetMetaData(TEXT("Grouping"), NameIndex);
80   Объявляет — EMovieSceneBuiltInEasing Value = (EMovieSceneBuiltInEasing)EasingEnum->GetValueByIndex(NameIndex);
82   Если (FilterExclude.IsEmpty() || FilterExclude.Find(Value) == nullptr)
84     Вызывает FindOrAddGroup(Groups, Grouping).Values.Add(Value)
88 Возвращает Groups
```

<a id="sym-1062860"></a>

## SEasingFunctionGridWidget::OnTypeButtonClicked

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionGridWidget.cpp, строка 91 · function

```
FReply SEasingFunctionGridWidget::OnTypeButtonClicked(EMovieSceneBuiltInEasing type)
```

AST · строки 91–95

```
93 Вызывает OnClickedDelegate.ExecuteIfBound(type)
94 Возвращает FReply::Handled()
```

<a id="sym-1062861"></a>

## SEasingFunctionGridWidget::Construct

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionGridWidget.cpp, строка 97 · function

```
void SEasingFunctionGridWidget::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 97–147

```
99 Записывает в FilterExcludeAttribute значение InArgs._FilterExclude
100 Записывает в OnClickedDelegate значение InArgs._OnTypeChanged
102 Объявляет — const UEnum* EasingEnum = StaticEnum<EMovieSceneBuiltInEasing>();
103 Операция — check(EasingEnum) TArray<FGroup> Groups = ConstructGroups(FilterExcludeAttribute.Get())
107 Объявляет — TSharedRef<SGridPanel> Grid = SNew(SGridPanel);
109 Объявляет — int32 RowIndex = 0;
110 Перебор — for (const FGroup& Group : Groups)
112   Цикл — for (int32 ColumnIndex = 0; ColumnIndex < Group.Values.Num(); ++ColumnIndex)
114     Объявляет — EMovieSceneBuiltInEasing Value = Group.Values[ColumnIndex];
116     Операция — Grid->AddSlot(ColumnIndex, RowIndex) [ SNew(SButton) .HAlign(HAlign_Center) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &SEasingFunctionGridWidget::OnTypeButtonClicked, Value) [ SNew(SBox) .WidthOverride(100.f) .HeightOverride(50.f) [ SNew(SBuiltInFunctionVisualizer, Value) ] ] ]
132     Операция — Grid->AddSlot(ColumnIndex, RowIndex + 1) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(EasingEnum->GetDisplayNameTextByValue((int64)Value)) ]
140   Обновляет RowIndex операцией += с 2
143 Операция — ChildSlot [ Grid ]
```

<a id="sym-1062862"></a>

## DECLARE_DELEGATE_OneParam

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionGridWidget.h, строка 17 · prototype

```
DECLARE_DELEGATE_OneParam(FEasingFunctionGridWidget_OnClicked,EMovieSceneBuiltInEasing)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FEasingFunctionGridWidget_OnClicked,EMovieSceneBuiltInEasing). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1062863"></a>

## SEasingFunctionGridWidget::SLATE_BEGIN_ARGS

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionGridWidget.h, строка 26 · function

```
SEasingFunctionGridWidget::SLATE_BEGIN_ARGS(SEasingFunctionGridWidget)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1062864"></a>

## SEasingFunctionGridWidget::SLATE_ATTRIBUTE

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionGridWidget.h, строка 29 · prototype

```
SEasingFunctionGridWidget::SLATE_ATTRIBUTE(TSet<EMovieSceneBuiltInEasing>,FilterExclude)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The easing curve filter containing all curve types that should be excluded.In case the filter is empty, all curve types will be shown.
```

<a id="sym-1062865"></a>

## SEasingFunctionGridWidget::FindOrAddGroup

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionGridWidget.h, строка 43 · prototype

```
FGroup & SEasingFunctionGridWidget::FindOrAddGroup(TArray<FGroup> & Groups,const FString & GroupName)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062858)

<a id="sym-1062866"></a>

## SEasingFunctionGridWidget::ConstructGroups

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionGridWidget.h, строка 44 · prototype

```
TArray<FGroup> SEasingFunctionGridWidget::ConstructGroups(const TSet<EMovieSceneBuiltInEasing> & FilterExclude)
```

Реализация для этой записи пока не установлена.

<a id="sym-1062867"></a>

## SEasingFunctionGridWidget::OnTypeButtonClicked

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionGridWidget.h, строка 46 · prototype

```
FReply SEasingFunctionGridWidget::OnTypeButtonClicked(EMovieSceneBuiltInEasing type)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062860)

<a id="sym-1062868"></a>

## SBuiltInFunctionVisualizer::SetType

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionVisualizer.cpp, строка 54 · function

```
void SBuiltInFunctionVisualizer::SetType(EMovieSceneBuiltInEasing InValue)
```

AST · строки 54–73

```
56 Записывает в InterpValue значение FVector2D::ZeroVector
58 Объявляет — UMovieSceneBuiltInEasingFunction* DefaultObject = GetMutableDefault<UMovieSceneBuiltInEasingFunction>();
59 Объявляет — EMovieSceneBuiltInEasing DefaultType = DefaultObject->Type;
61 Записывает в DefaultObject->Type значение InValue
63 Вызывает Samples.Reset()
64 Объявляет — float Interp = 0.f;
65 Цикл с условием — while (Interp <= 1.f)
67   Вызывает Samples.Add(FVector2D(Interp, DefaultObject->Evaluate(Interp)))
68   Обновляет Interp операцией += с 0.01f
71 Записывает в DefaultObject->Type значение DefaultType
72 Записывает в EasingType значение InValue
```

<a id="sym-1062869"></a>

## SBuiltInFunctionVisualizer::Construct

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionVisualizer.cpp, строка 75 · function

```
void SBuiltInFunctionVisualizer::Construct(const FArguments & InArgs,EMovieSceneBuiltInEasing InValue)
```

AST · строки 75–83

```
77 Вызывает SetType(InValue)
79 Операция — ChildSlot [ SNew(SOverlay) ]
```

<a id="sym-1062870"></a>

## SBuiltInFunctionVisualizer::OnMouseEnter

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionVisualizer.cpp, строка 85 · function

```
void SBuiltInFunctionVisualizer::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 85–92

```
87 Если (!TimerHandle.IsValid())
89   Записывает в MouseOverTime значение FSlateApplication::Get().GetCurrentTime()
90   Записывает в TimerHandle значение RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SBuiltInFunctionVisualizer::TickInterp))
```

<a id="sym-1062871"></a>

## SBuiltInFunctionVisualizer::OnMouseLeave

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionVisualizer.cpp, строка 94 · function

```
void SBuiltInFunctionVisualizer::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 94–102

```
96 Если (TimerHandle.IsValid())
98   Записывает в InterpValue значение FVector2D::ZeroVector
99   Вызывает UnRegisterActiveTimer(TimerHandle.ToSharedRef())
100   Записывает в TimerHandle значение nullptr
```

<a id="sym-1062872"></a>

## SBuiltInFunctionVisualizer::TickInterp

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionVisualizer.cpp, строка 104 · function

```
EActiveTimerReturnType SBuiltInFunctionVisualizer::TickInterp(const double InCurrentTime,const float InDeltaTime)
```

AST · строки 104–120

```
106 Объявляет — static float InterpInPad = .25f, InterpOutPad = .5f;
108 Объявляет — float TotalInterpTime = InterpInPad + AnimationDuration + InterpOutPad;
109 Записывает в InterpValue.X значение FMath::Clamp((FMath::Fmod(float(InCurrentTime - MouseOverTime), TotalInterpTime) - InterpInPad) / AnimationDuration, 0.f, 1.f)
111 Объявляет — UMovieSceneBuiltInEasingFunction* DefaultObject = GetMutableDefault<UMovieSceneBuiltInEasingFunction>();
113 Объявляет — EMovieSceneBuiltInEasing DefaultType = DefaultObject->Type;
114 Записывает в DefaultObject->Type значение EasingType
116 Записывает в InterpValue.Y значение DefaultObject->Evaluate(InterpValue.X)
117 Записывает в DefaultObject->Type значение DefaultType
119 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1062873"></a>

## SBuiltInFunctionVisualizer::OnPaint

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionVisualizer.cpp, строка 122 · function

```
int32 SBuiltInFunctionVisualizer::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyClippingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 122–167

```
124 Объявляет — float VerticalPad = 0.2f;
125 Объявляет — FVector2D InverseVerticalSize(AllottedGeometry.Size.X, -AllottedGeometry.Size.Y);
127 Объявляет — const float VerticalBottom = AllottedGeometry.Size.Y - AllottedGeometry.Size.Y * VerticalPad * .5f;
128 Объявляет — const float CurveHeight = AllottedGeometry.Size.Y * (1.f - VerticalPad);
129 Объявляет — const float CurveWidth = AllottedGeometry.Size.X - 5.f;
131 Объявляет — TArray<FVector2D> Points;
132 Перебор — for (FVector2D Sample : Samples)
134   Объявляет — FVector2D Offset(5.f, VerticalBottom);
135   Вызывает Points.Add(Offset + FVector2D( CurveWidth * Sample.X, -CurveHeight * Sample.Y ))
141 Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), Points, ESlateDrawEffect::None)
148 Если (TimerHandle.IsValid())
150   Объявляет — FVector2D PointOffset(0.f, VerticalBottom - CurveHeight * InterpValue.Y - 4.f);
152   Объявляет — static const FSlateBrush* InterpPointBrush = FAppStyle::GetBrush("Sequencer.InterpLine");
153   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.MakeChild( FVector2D(AllottedGeometry.Size.X, 7.f), FSlateLayoutTransform(PointOffset) ).ToPaintGeometry(), InterpPointBrush, ESlateDrawEffect::None, FLinearColor::Green )
166 Возвращает LayerId + 1
```

<a id="sym-1062874"></a>

## SBuiltInFunctionVisualizer::SLATE_BEGIN_ARGS

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionVisualizer.h, строка 21 · function

```
SBuiltInFunctionVisualizer::SLATE_BEGIN_ARGS(SBuiltInFunctionVisualizer)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1062875"></a>

## SBuiltInFunctionVisualizer::SLATE_END_ARGS

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionVisualizer.h, строка 22 · prototype

```
SBuiltInFunctionVisualizer::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1062876"></a>

## SBuiltInFunctionVisualizer::~SBuiltInFunctionVisualizer

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionVisualizer.h, строка 24 · prototype

```
SBuiltInFunctionVisualizer::~SBuiltInFunctionVisualizer()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1062877"></a>

## SBuiltInFunctionVisualizer::Construct

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionVisualizer.h, строка 26 · prototype

```
void SBuiltInFunctionVisualizer::Construct(const FArguments & InArgs,EMovieSceneBuiltInEasing InValue)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062869)

<a id="sym-1062878"></a>

## SBuiltInFunctionVisualizer::SetType

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionVisualizer.h, строка 28 · prototype

```
void SBuiltInFunctionVisualizer::SetType(EMovieSceneBuiltInEasing InValue)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062868)

<a id="sym-1062879"></a>

## SBuiltInFunctionVisualizer::SetAnimationDuration

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionVisualizer.h, строка 29 · function

```
void SBuiltInFunctionVisualizer::SetAnimationDuration(float TimeInSeconds)
```

Выполняет присваивание AnimationDuration из TimeInSeconds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–29

```
29 Записывает в AnimationDuration значение TimeInSeconds
```

<a id="sym-1062880"></a>

## SBuiltInFunctionVisualizer::OnMouseEnter

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionVisualizer.h, строка 32 · prototype

```
void SBuiltInFunctionVisualizer::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062870)

<a id="sym-1062881"></a>

## SBuiltInFunctionVisualizer::OnMouseLeave

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionVisualizer.h, строка 33 · prototype

```
void SBuiltInFunctionVisualizer::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062871)

<a id="sym-1062882"></a>

## SBuiltInFunctionVisualizer::TickInterp

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionVisualizer.h, строка 35 · prototype

```
EActiveTimerReturnType SBuiltInFunctionVisualizer::TickInterp(const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062872)

<a id="sym-1062883"></a>

## SBuiltInFunctionVisualizer::OnPaint

Source/Editor/MovieSceneTools/Private/MovieSceneBuiltInEasingFunctionVisualizer.h, строка 37 · prototype

```
int32 SBuiltInFunctionVisualizer::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyClippingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062873)

<a id="sym-1062884"></a>

## UE::MovieScene::FCVarOverridesPropertyTypeCustomization::MakeInstance

Source/Editor/MovieSceneTools/Private/MovieSceneCVarOverridesPropertyTypeCustomization.cpp, строка 27 · function

```
TSharedRef<IPropertyTypeCustomization> UE::MovieScene::FCVarOverridesPropertyTypeCustomization::MakeInstance()
```

AST · строки 27–30

```
29 Возвращает MakeShared<FCVarOverridesPropertyTypeCustomization>()
```

<a id="sym-1062885"></a>

## UE::MovieScene::FCVarOverridesPropertyTypeCustomization::CustomizeHeader

Source/Editor/MovieSceneTools/Private/MovieSceneCVarOverridesPropertyTypeCustomization.cpp, строка 32 · function

```
void UE::MovieScene::FCVarOverridesPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 32–55

```
34 Записывает в PropertyHandle значение StructPropertyHandle
36 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MaxDesiredWidth(TOptional<float>()) [ SNew(SBox) .MinDesiredHeight(150.f) [ SNew(SMultiLineEditableText) .TextStyle(FAppStyle::Get(), "DetailsView.CategoryTextStyle") .OnTextCommitted(this, &FCVarOverridesPropertyTypeCustomization::OnCVarsCommitted) .OnTextChanged(this, &FCVarOverridesPropertyTypeCustomization::OnCVarsChanged) .Text(this, &FCVarOverridesPropertyTypeCustomization::GetCVarText) .HintText(LOCTEXT("CVarSectionHint", "Add CVar values")) ] ]
```

<a id="sym-1062886"></a>

## UE::MovieScene::FCVarOverridesPropertyTypeCustomization::OnCVarsCommitted

Source/Editor/MovieSceneTools/Private/MovieSceneCVarOverridesPropertyTypeCustomization.cpp, строка 57 · function

```
void UE::MovieScene::FCVarOverridesPropertyTypeCustomization::OnCVarsCommitted(const FText & NewText,ETextCommit::Type)
```

Передаёт управление OnCVarsChanged с аргументами NewText. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает OnCVarsChanged(NewText)
```

<a id="sym-1062887"></a>

## UE::MovieScene::FCVarOverridesPropertyTypeCustomization::OnCVarsChanged

Source/Editor/MovieSceneTools/Private/MovieSceneCVarOverridesPropertyTypeCustomization.cpp, строка 62 · function

```
void UE::MovieScene::FCVarOverridesPropertyTypeCustomization::OnCVarsChanged(const FText & NewText)
```

AST · строки 62–78

```
64 Объявляет — FString NewValue = NewText.ToString();
66 Вызывает PropertyHandle->NotifyPreChange()
68 Объявляет — TArray<void*> RawPtrs;
69 Вызывает PropertyHandle->AccessRawData(RawPtrs)
71 Перебор — for (void* Ptr : RawPtrs)
73   Вызывает static_cast<FMovieSceneCVarOverrides*>(Ptr)->SetFromString(NewValue)
76 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
77 Вызывает PropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-1062888"></a>

## UE::MovieScene::FCVarOverridesPropertyTypeCustomization::GetCVarText

Source/Editor/MovieSceneTools/Private/MovieSceneCVarOverridesPropertyTypeCustomization.cpp, строка 80 · function

```
FText UE::MovieScene::FCVarOverridesPropertyTypeCustomization::GetCVarText() const
```

AST · строки 80–96

```
82 Объявляет — TArray<const void*> RawPtrs;
83 Вызывает PropertyHandle->AccessRawData(RawPtrs)
85 Если (RawPtrs.Num() == 0)
87   Возвращает FText()
90 Если (RawPtrs.Num() == 1)
92   Возвращает FText::FromString(static_cast<const FMovieSceneCVarOverrides*>(RawPtrs[0])->GetString())
95 Возвращает LOCTEXT("Multiple Values", "<<Multiple Values>>")
```

<a id="sym-1062889"></a>

## UE::MovieScene::FCVarOverridesPropertyTypeCustomization::MakeInstance

Source/Editor/MovieSceneTools/Private/MovieSceneCVarOverridesPropertyTypeCustomization.h, строка 21 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::MovieScene::FCVarOverridesPropertyTypeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062884)

<a id="sym-1062890"></a>

## UE::MovieScene::FCVarOverridesPropertyTypeCustomization::CustomizeHeader

Source/Editor/MovieSceneTools/Private/MovieSceneCVarOverridesPropertyTypeCustomization.h, строка 23 · prototype

```
void UE::MovieScene::FCVarOverridesPropertyTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062885)

<a id="sym-1062891"></a>

## UE::MovieScene::FCVarOverridesPropertyTypeCustomization::CustomizeChildren

Source/Editor/MovieSceneTools/Private/MovieSceneCVarOverridesPropertyTypeCustomization.h, строка 24 · function

```
void UE::MovieScene::FCVarOverridesPropertyTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1062892"></a>

## UE::MovieScene::FCVarOverridesPropertyTypeCustomization::OnCVarsCommitted

Source/Editor/MovieSceneTools/Private/MovieSceneCVarOverridesPropertyTypeCustomization.h, строка 28 · prototype

```
void UE::MovieScene::FCVarOverridesPropertyTypeCustomization::OnCVarsCommitted(const FText & NewText,ETextCommit::Type)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062886)

<a id="sym-1062893"></a>

## UE::MovieScene::FCVarOverridesPropertyTypeCustomization::OnCVarsChanged

Source/Editor/MovieSceneTools/Private/MovieSceneCVarOverridesPropertyTypeCustomization.h, строка 29 · prototype

```
void UE::MovieScene::FCVarOverridesPropertyTypeCustomization::OnCVarsChanged(const FText & NewText)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062887)

<a id="sym-1062894"></a>

## UE::MovieScene::FCVarOverridesPropertyTypeCustomization::GetCVarText

Source/Editor/MovieSceneTools/Private/MovieSceneCVarOverridesPropertyTypeCustomization.h, строка 30 · prototype

```
FText UE::MovieScene::FCVarOverridesPropertyTypeCustomization::GetCVarText() const
```

[Разбор связанной реализации](symbols-1063.md#sym-1062888)

<a id="sym-1062895"></a>

## UE::Sequencer::MakeRejectAnyIncompatibleReturnValuesFilter

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 53 · function

```
TFunction<bool (const FBlueprintActionFilter & Filter,FBlueprintActionInfo & BlueprintAction)> UE::Sequencer::MakeRejectAnyIncompatibleReturnValuesFilter(FProperty * ReturnProperty)
```

AST · строки 53–85

```
55 Если (!ReturnProperty)
57   Возвращает [](const FBlueprintActionFilter& Filter, FBlueprintActionInfo& BlueprintAction) { return false; }
60 Объявляет — FStructProperty* ReturnStructProperty = CastField<FStructProperty>(ReturnProperty);
61 Объявляет — FObjectPropertyBase* ReturnObjectProperty = CastField<FObjectPropertyBase>(ReturnProperty);
62 Объявляет — FBoolProperty* ReturnBoolProperty = CastField<FBoolProperty>(ReturnProperty);
63 Объявляет — auto RejectAnyIncompatibleReturnValues = [=](const FBlueprintActionFilter& Filter, FBlueprintActionInfo& BlueprintAction) { const UFunction* Function = BlueprintAction.GetAssociatedFunction(); const FProperty* FunctionReturnProperty = Function->GetReturnProperty(); if (ReturnProperty->SameType(FunctionReturnProperty)) { if (ReturnStructProperty && ReturnStructProperty->Struct == CastField<FStructProperty>(FunctionReturnProperty)->Struct) { return false; } else if (ReturnObjectProperty && ReturnObjectProperty->PropertyClass == CastField<FObjectPropertyBase>(FunctionReturnProperty)->PropertyClass) { return false; } else if (ReturnBoolProperty) { return false; } } return true; };
84 Возвращает RejectAnyIncompatibleReturnValues
```

<a id="sym-1062896"></a>

## UE::Sequencer::MakeRejectAnyIncompatibleReturnValuesFilter::__anon9e1f0d9d0102

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 57 · function

```
UE::Sequencer::MakeRejectAnyIncompatibleReturnValuesFilter::__anon9e1f0d9d0102(const FBlueprintActionFilter& Filter, FBlueprintActionInfo& BlueprintAction)
```

Лямбда AST · строки 57–57

```
57 Захват лямбды — []
57 Возвращает false
```

<a id="sym-1062897"></a>

## UE::Sequencer::MakeRejectAnyIncompatibleReturnValuesFilter::__anon9e1f0d9d0202

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 64 · function

```
UE::Sequencer::MakeRejectAnyIncompatibleReturnValuesFilter::__anon9e1f0d9d0202(const FBlueprintActionFilter& Filter, FBlueprintActionInfo& BlueprintAction)
```

Лямбда AST · строки 64–83

```
63 Захват лямбды — [=]
65 Объявляет — const UFunction* Function = BlueprintAction.GetAssociatedFunction();
66 Объявляет — const FProperty* FunctionReturnProperty = Function->GetReturnProperty();
67 Если (ReturnProperty->SameType(FunctionReturnProperty))
69   Если (ReturnStructProperty && ReturnStructProperty->Struct == CastField<FStructProperty>(FunctionReturnProperty)->Struct)
71     Возвращает false
73   Иначе
73     Если (ReturnObjectProperty && ReturnObjectProperty->PropertyClass == CastField<FObjectPropertyBase>(FunctionReturnProperty)->PropertyClass)
75       Возвращает false
77     Иначе
77       Если (ReturnBoolProperty)
79         Возвращает false
82 Возвращает true
```

<a id="sym-1062898"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::CustomizeHeader

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 89 · function

```
void FMovieSceneDirectorBlueprintEndpointCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 89–91

```
90 Пустое тело функции.
```

<a id="sym-1062899"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::CustomizeChildren

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 93 · function

```
void FMovieSceneDirectorBlueprintEndpointCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 93–393

```
95 Записывает в PropertyHandle значение InPropertyHandle
96 Записывает в PropertyUtilities значение CustomizationUtils.GetPropertyUtilities()
98 Вызывает PropertyRawData.Empty()
99 Вызывает PropertyHandle->AccessRawData(PropertyRawData)
101 Операция — ChildBuilder.AddCustomRow(FText()) .NameContent() [ SNew(STextBlock) .Font(CustomizationUtils.GetRegularFont()) .Text(LOCTEXT("EndpointValueText", "Endpoint")) ] .ValueContent() .MinDesiredWidth(200.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FSlateColor::UseForeground()) .OnGetMenuContent(this, &FMovieSceneDirectorBlueprintEndpointCustomization::GetMenuContent) .CollapseMenuOnParentFocus(true) .ContentPadding(FMargin(4.f, 0.f)) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.f, 0.f, 4.f, 0.f)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(this, &FMovieSceneDirectorBlueprintEndpointCustomization::GetEndpointIcon) ] + SHorizontalBox::Slot() .Padding(FMargin(0.f, 0.f, 4.f, 0.f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(CustomizationUtils.GetRegularFont()) .Text(this, &FMovieSceneDirectorBlueprintEndpointCustomization::GetEndpointName) ] ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ PropertyCustomizationHelpers::MakeBrowseButton(FSimpleDelegate::CreateSP(this, &FMovieSceneDirectorBlueprintEndpointCustomization::NavigateToDefinition), LOCTEXT("NavigateToDefinition_Tip", "Navigate to this endpoint's definition")) ] ]
153 Объявляет — const bool bAnyBoundEndpoints = GetAllValidEndpoints().Num() != 0;
154 Если (bAnyBoundEndpoints)
156   Объявляет — FText CallInEditorText = LOCTEXT("CallInEditor_Label", "Call In Editor");
157   Объявляет — FText CallInEditorTooltip = LOCTEXT("CallInEditor_Tooltip", "When checked, this endpoint will be triggered in the Editor outside of PIE.\n\nBEWARE: ANY CHANGES MADE AS A RESULT OF THIS ENDPOINT BEING CALLED MAY END UP BEING SAVED IN THE CURRENT LEVEL OR ASSET.");
159   Операция — ChildBuilder.AddCustomRow(CallInEditorText) .NameContent() [ SNew(STextBlock) .Text(CallInEditorText) .ToolTipText(CallInEditorTooltip) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SCheckBox) .ToolTipText(CallInEditorTooltip) .IsChecked(this, &FMovieSceneDirectorBlueprintEndpointCustomization::GetCallInEditorCheckState) .OnCheckStateChanged(this, &FMovieSceneDirectorBlueprintEndpointCustomization::OnSetCallInEditorCheckState) ]
176 Объявляет — UK2Node* CommonEndpoint = GetCommonEndpoint();
177 Если (!CommonEndpoint)
179   Завершает вызов без значения
182 Объявляет — TArray<FWellKnownParameterCandidates> WellKnownParameterCandidates;
183 Вызывает GetWellKnownParameterCandidates(CommonEndpoint, WellKnownParameterCandidates)
184 Цикл — for (int32 ParamIndex = 0; ParamIndex < WellKnownParameterCandidates.Num(); ++ParamIndex)
186   Объявляет — const FWellKnownParameterCandidates& Candidates = WellKnownParameterCandidates[ParamIndex];
187   Объявляет — const FWellKnownParameterMetadata& ParamMetadata = Candidates.Metadata;
189   Если (!Candidates.bShowUnmatchedParameters && Candidates.CandidatePinNames.IsEmpty())
191     Переходит к следующей итерации — continue;
194   Операция — ChildBuilder.AddCustomRow(ParamMetadata.PickerLabel) .NameContent() [ SNew(STextBlock) .Text(ParamMetadata.PickerLabel) .ToolTipText(ParamMetadata.PickerTooltip) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SComboButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .ForegroundColor(FSlateColor::UseForeground()) .ToolTipText(ParamMetadata.PickerTooltip) .OnGetMenuContent(this, &FMovieSceneDirectorBlueprintEndpointCustomization::GetWellKnownParameterPinMenuContent, ParamIndex) .CollapseMenuOnParentFocus(true) .ContentPadding(FMargin(4.f, 0.f)) .ButtonContent() [ SNew(SBox) .HeightOverride(21.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(0.f, 0.f, 4.f, 0.f)) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(this, &FMovieSceneDirectorBlueprintEndpointCustomization::GetWellKnownParameterPinIcon, ParamIndex) ] + SHorizontalBox::Slot() .Padding(FMargin(0.f, 0.f, 4.f, 0.f)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Font(CustomizationUtils.GetRegularFont()) .Text(this, &FMovieSceneDirectorBlueprintEndpointCustomization::GetWellKnownParameterPinText, ParamIndex) ] ] ] ]
240 Объявляет — UFunction* CommonFunction = nullptr;
241 Объявляет — UBlueprint* Blueprint = CommonEndpoint->HasValidBlueprint() ? CommonEndpoint->GetBlueprint() : nullptr;
242 Если (Blueprint)
244   Если (UK2Node_Event* Event = Cast<UK2Node_Event>(CommonEndpoint))
246     Записывает в CommonFunction значение Blueprint->SkeletonGeneratedClass ? Blueprint->SkeletonGeneratedClass->FindFunctionByName(Event->GetFunctionName()) : nullptr
250   Иначе
250     Если (UK2Node_FunctionEntry* EndpointEntry = Cast<UK2Node_FunctionEntry>(CommonEndpoint))
252       Записывает в CommonFunction значение EndpointEntry->FindSignatureFunction()
254     Иначе
259   Вызывает Blueprint->OnCompiled().AddSP(this, &FMovieSceneDirectorBlueprintEndpointCustomization::OnBlueprintCompiled)
262 Если (CommonFunction)
264   Объявляет — IDetailCategoryBuilder& DetailCategoryBuilder = CreateNewCategoryForPayloadVariables() ? ChildBuilder.GetParentCategory() .GetParentLayout() .EditCategory("Payload", LOCTEXT("PayloadLabel", "Payload"), ECategoryPriority::Uncommon) : ChildBuilder.GetParentCategory();
270   Объявляет — bool bPayloadUpToDate = true;
272   Объявляет — TArray<UObject*> EditObjects;
273   Вызывает GetEditObjects(EditObjects)
275   Объявляет — FPayloadVariableMap PayloadVariables;
276   Объявляет — TArray<FName> WellKnownParameters;
277   Объявляет — TArray<FName, TInlineAllocator<8>> AllValidNames;
279   Объявляет — const FString* WorldContextParamName = CommonFunction->FindMetaData(FBlueprintMetadata::MD_WorldContext);
281   Цикл — for (int32 Index = 0; Index < PropertyRawData.Num(); ++Index)
283     Вызывает AllValidNames.Empty()
284     Вызывает PayloadVariables.Empty()
285     Вызывает WellKnownParameters.Empty()
287     Вызывает GetPayloadVariables(EditObjects[Index], PropertyRawData[Index], PayloadVariables)
288     Вызывает GetWellKnownParameterPinNames(EditObjects[Index], PropertyRawData[Index], WellKnownParameters)
290     Объявляет — TSharedPtr<FStructOnScope> StructData = MakeShared<FStructOnScope>(CommonFunction);
292     Вызывает StructData->SetPackage(Blueprint->GetPackage())
294     Перебор — for (FProperty* Field : TFieldRange<FProperty>(CommonFunction))
297       Если (Field->HasAnyPropertyFlags(CPF_OutParm | CPF_ReturnParm | CPF_ReferenceParm))
299         Переходит к следующей итерации — continue;
304       Если (WellKnownParameters.Contains(Field->GetFName()))
306         Переходит к следующей итерации — continue;
310       Если (WorldContextParamName && Field->GetName() == *WorldContextParamName)
312         Переходит к следующей итерации — continue;
315       Объявляет — const FMovieSceneDirectorBlueprintVariableValue* PayloadVariable = PayloadVariables.Find(Field->GetFName());
316       Если (PayloadVariable)
318         Вызывает AllValidNames.Add(Field->GetFName())
321         Объявляет — bool bImportSuccess = false;
322         Если (PayloadVariable->ObjectValue.IsValid())
324           Записывает в bImportSuccess значение FBlueprintEditorUtils::PropertyValueFromString(Field, PayloadVariable->ObjectValue.ToString(), StructData->GetStructMemory())
326         Если (!bImportSuccess)
328           Записывает в bImportSuccess значение FBlueprintEditorUtils::PropertyValueFromString(Field, *PayloadVariable->Value, StructData->GetStructMemory())
330         Если (!bImportSuccess)
335       Иначе
335         Если (UEdGraphPin* Pin = CommonEndpoint->FindPin(Field->GetFName(), EGPD_Output))
337           Объявляет — bool bImportSuccess = false;
338           Если (Pin->DefaultObject)
340             Записывает в bImportSuccess значение FBlueprintEditorUtils::PropertyValueFromString(Field, Pin->DefaultObject->GetPathName(), StructData->GetStructMemory())
342           Если (!bImportSuccess && !Pin->DefaultValue.IsEmpty())
344             Записывает в bImportSuccess значение FBlueprintEditorUtils::PropertyValueFromString(Field, Pin->DefaultValue, StructData->GetStructMemory())
346           Если (!bImportSuccess)
352       Объявляет — IDetailPropertyRow* ExternalRow = CreateNewCategoryForPayloadVariables() ? (DetailCategoryBuilder.AddExternalStructureProperty(StructData.ToSharedRef(), Field->GetFName(), EPropertyLocation::Default, FAddPropertyParams().ForceShowProperty())) : (ChildBuilder.AddExternalStructureProperty(StructData.ToSharedRef(), Field->GetFName(), FAddPropertyParams().ForceShowProperty()));
356       Объявляет — TSharedPtr<IPropertyHandle> LocalVariableProperty = ExternalRow->GetPropertyHandle();
357       Объявляет — FSimpleDelegate Delegate = FSimpleDelegate::CreateSP(this, &FMovieSceneDirectorBlueprintEndpointCustomization::OnPayloadVariableChanged, StructData.ToSharedRef(), LocalVariableProperty);
359       Вызывает LocalVariableProperty->SetOnPropertyValueChanged(Delegate)
360       Вызывает LocalVariableProperty->SetOnChildPropertyValueChanged(Delegate)
363     Обновляет bPayloadUpToDate операцией &= с (AllValidNames.Num() == PayloadVariables.Num())
366   Если (!bPayloadUpToDate)
368     Операция — (CreateNewCategoryForPayloadVariables() ? DetailCategoryBuilder.AddCustomRow(FText()) : ChildBuilder.AddCustomRow(FText())) .WholeRowContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(FMargin(5.f, 0.f, 5.f, 0.f)) .AutoWidth() [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Log.Warning") .Font(FAppStyle::GetFontStyle("FontAwesome.10")) .Text(FEditorFontGlyphs::Exclamation_Triangle) ] + SHorizontalBox::Slot() .Padding(FMargin(0.f, 0.f, 5.f, 0.f)) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), "Log.Warning") .Text(LOCTEXT("PayloadOutOfDateError", "Payload variables may be out-of-date. Please compile the blueprint.")) ] ]
```

<a id="sym-1062900"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::OnPayloadVariableChanged

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 395 · function

```
void FMovieSceneDirectorBlueprintEndpointCustomization::OnPayloadVariableChanged(TSharedRef<FStructOnScope> InStructData,TSharedPtr<IPropertyHandle> LocalVariableProperty)
```

AST · строки 395–464

```
398 Объявляет — FProperty* Property = LocalVariableProperty->GetProperty();
399 Если (!Property)
401   Завершает вызов без значения
404 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetPayloadValue", "Set payload value"));
406 Объявляет — bool bChangedAnything = false;
408 Объявляет — FString NewValueString;
410 Объявляет — const bool bSuccessfulTextExport = FBlueprintEditorUtils::PropertyValueToString(Property, InStructData->GetStructMemory(), NewValueString, nullptr);
411 Если (!bSuccessfulTextExport)
414   Завершает вызов без значения
417 Объявляет — TObjectPtr<UObject> NewValueObject;
418 Если (FPackageName::IsValidPath(NewValueString))
420   Записывает в NewValueObject значение FindObject<UObject>(nullptr, *NewValueString)
423 Ветка препроцессора — #if WITH_EDITORONLY_DATA
425   Цикл с условием — while (Cast<UObjectRedirector>(NewValueObject) != nullptr)
427     Записывает в NewValueObject значение Cast<UObjectRedirector>(NewValueObject)->DestinationObject
428     Если (NewValueObject)
430       Записывает в NewValueString значение NewValueObject->GetPathName()
435 Объявляет — FMovieSceneDirectorBlueprintVariableValue NewPayloadVariable{ NewValueObject, NewValueString };
437 Объявляет — TArray<UObject*> EditObjects;
438 Вызывает GetEditObjects(EditObjects)
440 Если (!ensure(PropertyRawData.Num() == EditObjects.Num()))
442   Завершает вызов без значения
445 Цикл — for (int32 Index = 0; Index < PropertyRawData.Num(); ++Index)
447   Обновляет bChangedAnything операцией |= с SetPayloadVariable(EditObjects[Index], PropertyRawData[Index], Property->GetFName(), NewPayloadVariable)
450 Если (bChangedAnything)
452   Объявляет — UK2Node* CommonEndpoint = GetCommonEndpoint();
454   Объявляет — UBlueprint* BP = (CommonEndpoint && CommonEndpoint->HasValidBlueprint()) ? CommonEndpoint->GetBlueprint() : nullptr;
455   Если (BP)
457     Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(BP)
460 Иначе
462   Вызывает Transaction.Cancel()
```

<a id="sym-1062901"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetCallInEditorCheckState

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 466 · function

```
ECheckBoxState FMovieSceneDirectorBlueprintEndpointCustomization::GetCallInEditorCheckState() const
```

AST · строки 466–491

```
468 Объявляет — ECheckBoxState CheckState = ECheckBoxState::Undetermined;
469 Перебор — for (UK2Node* Endpoint : GetAllValidEndpoints())
471   Объявляет — bool bCallInEditor = false;
472   Если (UK2Node_CustomEvent* CustomEvent = Cast<UK2Node_CustomEvent>(Endpoint))
474     Записывает в bCallInEditor значение CustomEvent->bCallInEditor
476   Иначе
476     Если (UK2Node_FunctionEntry* FunctionEntry = Cast<UK2Node_FunctionEntry>(Endpoint))
478       Записывает в bCallInEditor значение FunctionEntry->MetaData.bCallInEditor
481   Если (CheckState == ECheckBoxState::Undetermined)
483     Записывает в CheckState значение bCallInEditor ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
485   Иначе
485     Если (bCallInEditor != (CheckState == ECheckBoxState::Checked) )
487       Возвращает ECheckBoxState::Undetermined
490 Возвращает CheckState
```

<a id="sym-1062902"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::OnSetCallInEditorCheckState

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 493 · function

```
void FMovieSceneDirectorBlueprintEndpointCustomization::OnSetCallInEditorCheckState(ECheckBoxState NewCheckedState)
```

AST · строки 493–529

```
495 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetCallInEditor", "Set Call in Editor"));
497 Объявляет — const bool bCallInEditor = (NewCheckedState == ECheckBoxState::Checked);
499 Объявляет — TSet<UBlueprint*> Blueprints;
501 Перебор — for (UK2Node* Endpoint : GetAllValidEndpoints())
503   Если (UK2Node_CustomEvent* CustomEvent = Cast<UK2Node_CustomEvent>(Endpoint))
505     Вызывает CustomEvent->Modify()
506     Записывает в CustomEvent->bCallInEditor значение bCallInEditor
508     Если (CustomEvent->HasValidBlueprint())
510       Вызывает Blueprints.Add(CustomEvent->GetBlueprint())
513   Иначе
513     Если (UK2Node_FunctionEntry* FunctionEntry = Cast<UK2Node_FunctionEntry>(Endpoint))
515       Вызывает FunctionEntry->Modify()
516       Записывает в FunctionEntry->MetaData.bCallInEditor значение bCallInEditor
518       Если (FunctionEntry->HasValidBlueprint())
520         Вызывает Blueprints.Add(FunctionEntry->GetBlueprint())
525 Перебор — for (UBlueprint* Blueprint : Blueprints)
527   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(Blueprint)
```

<a id="sym-1062903"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::OnBlueprintCompiled

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 531 · function

```
void FMovieSceneDirectorBlueprintEndpointCustomization::OnBlueprintCompiled(UBlueprint *)
```

AST · строки 531–537

```
533 Если (PropertyUtilities.IsValid())
535   Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-1062904"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetCommonSequence

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 539 · function

```
UMovieSceneSequence * FMovieSceneDirectorBlueprintEndpointCustomization::GetCommonSequence() const
```

AST · строки 539–557

```
541 Объявляет — TArray<UObject*> EditObjects;
542 Вызывает GetEditObjects(EditObjects)
544 Объявляет — UMovieSceneSequence* CommonSequence = nullptr;
546 Перебор — for (UObject* Obj : EditObjects)
548   Объявляет — UMovieSceneSequence* ThisSequence = Obj ? Obj->GetTypedOuter<UMovieSceneSequence>() : nullptr;
549   Если (CommonSequence && CommonSequence != ThisSequence)
551     Возвращает nullptr
554   Записывает в CommonSequence значение ThisSequence
556 Возвращает CommonSequence
```

<a id="sym-1062905"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::IterateEndpoints

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 559 · function

```
void FMovieSceneDirectorBlueprintEndpointCustomization::IterateEndpoints(TFunctionRef<bool (UK2Node *)> Callback) const
```

AST · строки 559–580

```
561 Объявляет — TArray<UObject*> EditObjects;
562 Вызывает GetEditObjects(EditObjects)
564 Если (!ensure(PropertyRawData.Num() == EditObjects.Num()))
566   Завершает вызов без значения
569 Цикл — for (int32 Index = 0; Index < PropertyRawData.Num(); ++Index)
571   Объявляет — UK2Node* Endpoint = FindEndpoint(EditObjects[Index], PropertyRawData[Index]);
572   Если (Endpoint)
574     Если (!Callback(Endpoint))
576       Завершает вызов без значения
```

<a id="sym-1062906"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetAllValidEndpoints

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 582 · function

```
TArray<UK2Node * > FMovieSceneDirectorBlueprintEndpointCustomization::GetAllValidEndpoints() const
```

AST · строки 582–598

```
584 Объявляет — TArray<UK2Node*> Endpoints;
586 Вызывает IterateEndpoints( [&Endpoints](UK2Node* Endpoint) { if (Endpoint) { Endpoints.Add(Endpoint); } return true; } )
597 Возвращает Endpoints
```

<a id="sym-1062907"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetAllValidEndpoints::__anon9e1f0d9d0302

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 588 · function

```
FMovieSceneDirectorBlueprintEndpointCustomization::GetAllValidEndpoints::__anon9e1f0d9d0302(UK2Node* Endpoint)
```

Лямбда AST · строки 588–594

```
587 Захват лямбды — [&Endpoints]
589 Если (Endpoint)
591   Вызывает Endpoints.Add(Endpoint)
593 Возвращает true
```

<a id="sym-1062908"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetCommonEndpoint

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 600 · function

```
UK2Node * FMovieSceneDirectorBlueprintEndpointCustomization::GetCommonEndpoint() const
```

AST · строки 600–619

```
602 Объявляет — UK2Node* CommonEndpoint = nullptr;
604 Вызывает IterateEndpoints( [&CommonEndpoint](UK2Node* Endpoint) { if (CommonEndpoint && Endpoint != CommonEndpoint) { CommonEndpoint = nullptr; return false; } CommonEndpoint = Endpoint; return true; } )
618 Возвращает CommonEndpoint
```

<a id="sym-1062909"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetCommonEndpoint::__anon9e1f0d9d0402

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 606 · function

```
FMovieSceneDirectorBlueprintEndpointCustomization::GetCommonEndpoint::__anon9e1f0d9d0402(UK2Node* Endpoint)
```

Лямбда AST · строки 606–615

```
605 Захват лямбды — [&CommonEndpoint]
607 Если (CommonEndpoint && Endpoint != CommonEndpoint)
609   Записывает в CommonEndpoint значение nullptr
610   Возвращает false
613 Записывает в CommonEndpoint значение Endpoint
614 Возвращает true
```

<a id="sym-1062910"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetEditObjects

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 621 · function

```
void FMovieSceneDirectorBlueprintEndpointCustomization::GetEditObjects(TArray<UObject * > & OutObjects) const
```

AST · строки 621–627

```
623 Если (PropertyHandle.IsValid())
625   Вызывает PropertyHandle->GetOuterObjects(OutObjects)
```

<a id="sym-1062911"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetMenuContent

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 629 · function

```
TSharedRef<SWidget> FMovieSceneDirectorBlueprintEndpointCustomization::GetMenuContent()
```

AST · строки 629–678

```
631 Объявляет — FMenuBuilder MenuBuilder(true, nullptr, nullptr, true);
633 Объявляет — UMovieSceneSequence* Sequence = GetCommonSequence();
635 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CreateEndpoint_Text", "Create New Endpoint"), LOCTEXT("CreateEndpoint_Tooltip", "Creates a new endpoint in this sequence's blueprint."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.CreateEventBinding"), FUIAction( FExecuteAction::CreateSP(this, &FMovieSceneDirectorBlueprintEndpointCustomization::CreateEndpoint) ) )
644 Объявляет — const bool bAnyBoundEndpoints = GetAllValidEndpoints().Num() != 0;
645 Если (!bAnyBoundEndpoints && Sequence)
647   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("CreateQuickBinding_Text", "Quick Bind"), LOCTEXT("CreateQuickBinding_Tooltip", "Shows a list of functions on this object binding that can be bound directly to this endpoint."), FNewMenuDelegate::CreateSP(this, &FMovieSceneDirectorBlueprintEndpointCustomization::PopulateQuickBindSubMenu, Sequence, FOnQuickBindActionSelected::CreateSP(this, &FMovieSceneDirectorBlueprintEndpointCustomization::HandleQuickBindActionSelected)), false /* bInOpenSubMenuOnClick */, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.CreateQuickBinding"), false /* bInShouldWindowAfterMenuSelection */ )
656 Иначе
658   Вызывает MenuBuilder.AddSubMenu( LOCTEXT("Rebind_Text", "Rebind To"), LOCTEXT("Rebind_Text_Tooltip", "Rebinds this endpoint to a different function call or event node."), FNewMenuDelegate::CreateSP(this, &FMovieSceneDirectorBlueprintEndpointCustomization::PopulateRebindSubMenu, Sequence), false /* bInOpenSubMenuOnClick */, FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.CreateQuickBinding"), false /* bInShouldCloseWindowAfterMenuSelection */ )
667   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearEndpoint_Text", "Clear"), LOCTEXT("ClearEndpoint_Tooltip", "Unbinds this endpoint from its current binding."), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.ClearEventBinding"), FUIAction( FExecuteAction::CreateSP(this, &FMovieSceneDirectorBlueprintEndpointCustomization::ClearEndpoint) ) )
677 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1062912"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetWellKnownParameterPinMenuContent

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 680 · function

```
TSharedRef<SWidget> FMovieSceneDirectorBlueprintEndpointCustomization::GetWellKnownParameterPinMenuContent(int32 ParameterIndex)
```

AST · строки 680–724

```
682 Объявляет — UK2Node* CommonEndpoint = GetCommonEndpoint();
683 Если (!CommonEndpoint)
685   Возвращает SNew(STextBlock).Text(LOCTEXT("WellKnownParameterPinError_MultipleEndpoints", "Cannot choose a parameter pin with multiple endpoints selected"))
688 Объявляет — TArray<FWellKnownParameterCandidates> WellKnownParameters;
689 Вызывает GetWellKnownParameterCandidates(CommonEndpoint, WellKnownParameters)
690 Если (!WellKnownParameters.IsValidIndex(ParameterIndex) || WellKnownParameters[ParameterIndex].CandidatePinNames.IsEmpty())
693   Возвращает SNew(STextBlock).Text(LOCTEXT("WellKnownParameterPinError_NoPins", "No compatible pins were found."))
696 Объявляет — FMenuBuilder MenuBuilder(true, nullptr, nullptr, true);
697 Перебор — for (FName CandidatePinName : WellKnownParameters[ParameterIndex].CandidatePinNames)
699   Объявляет — FText PinText = FText::FromName(CandidatePinName);
700   Вызывает MenuBuilder.AddMenuEntry( PinText, FText::Format(LOCTEXT("SetWellKnownParameterPin_Tooltip", "When calling the endpoint, pass this parameter through pin {0}."), FText::FromName(CandidatePinName)), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FMovieSceneDirectorBlueprintEndpointCustomization::SetWellKnownParameterPinName, ParameterIndex, CandidatePinName), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FMovieSceneDirectorBlueprintEndpointCustomization::CompareWellKnownParameterPinName, ParameterIndex, CandidatePinName) ), NAME_None, EUserInterfaceActionType::RadioButton )
714 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ClearWellKnownParameterPin_Label", "Clear"), LOCTEXT("ClearWellKnownParameterPin_Tooltip", "Clears the parameter binding, meaning that this parameter won't be passed to the endpoint anymore."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &FMovieSceneDirectorBlueprintEndpointCustomization::SetWellKnownParameterPinName, ParameterIndex, FName()) ) )
723 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1062913"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::CompareWellKnownParameterPinName

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 726 · function

```
bool FMovieSceneDirectorBlueprintEndpointCustomization::CompareWellKnownParameterPinName(int32 ParameterIndex,FName InPinName) const
```

AST · строки 726–746

```
728 Объявляет — TArray<UObject*> EditObjects;
729 Вызывает GetEditObjects(EditObjects)
731 Вызывает check(EditObjects.Num() == PropertyRawData.Num())
733 Объявляет — TArray<FName> WellKnownParameters;
734 Цикл — for (int32 Index = 0; Index < PropertyRawData.Num(); ++Index)
736   Вызывает WellKnownParameters.Empty()
737   Вызывает GetWellKnownParameterPinNames(EditObjects[Index], PropertyRawData[Index], WellKnownParameters)
738   Если (WellKnownParameters.IsValidIndex(ParameterIndex) && WellKnownParameters[ParameterIndex] == InPinName)
741     Возвращает true
745 Возвращает false
```

<a id="sym-1062914"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::SetWellKnownParameterPinName

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 748 · function

```
void FMovieSceneDirectorBlueprintEndpointCustomization::SetWellKnownParameterPinName(int32 ParameterIndex,FName InNewBoundPinName)
```

AST · строки 748–789

```
750 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetWellKnownParameterPinTransaction", "Set Bound Object Pin"));
752 Если (PropertyHandle.IsValid())
754   Вызывает PropertyHandle->NotifyPreChange()
757 Объявляет — TArray<UObject*> EditObjects;
758 Вызывает GetEditObjects(EditObjects)
760 Вызывает check(EditObjects.Num() == PropertyRawData.Num())
762 Цикл — for (int32 Index = 0; Index < PropertyRawData.Num(); ++Index)
764   Вызывает EditObjects[Index]->Modify()
766   Объявляет — const bool bWasSet = SetWellKnownParameterPinName(EditObjects[Index], PropertyRawData[Index], ParameterIndex, InNewBoundPinName);
767   Вызывает ensureMsgf(bWasSet, TEXT("Trying to set bound pin %s for parameter %d but sub-class did not handle it."), *InNewBoundPinName.ToString(), ParameterIndex)
771 Если (PropertyHandle.IsValid())
774   Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
775   Вызывает PropertyHandle->NotifyFinishedChangingProperties()
778 Объявляет — FSequenceDataMap AllSequenceData;
779 Вызывает GatherSequenceData(AllSequenceData)
780 Перебор — for (const TPair<UMovieSceneSequence*, FSequenceData>& SequenceData : AllSequenceData)
782   Вызывает FKismetEditorUtilities::CompileBlueprint(SequenceData.Value.Blueprint)
785 Если (PropertyUtilities.IsValid())
787   Вызывает PropertyUtilities->ForceRefresh()
```

<a id="sym-1062915"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetWellKnownParameterPinIcon

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 791 · function

```
const FSlateBrush * FMovieSceneDirectorBlueprintEndpointCustomization::GetWellKnownParameterPinIcon(int32 ParameterIndex) const
```

AST · строки 791–800

```
793 Объявляет — const bool bIsUnbound = CompareWellKnownParameterPinName(ParameterIndex, NAME_None);
794 Если (bIsUnbound)
796   Возвращает nullptr
799 Возвращает FAppStyle::GetBrush("Graph.Pin.Disconnected_VarA")
```

<a id="sym-1062916"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetWellKnownParameterPinText

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 802 · function

```
FText FMovieSceneDirectorBlueprintEndpointCustomization::GetWellKnownParameterPinText(int32 ParameterIndex) const
```

AST · строки 802–831

```
804 Объявляет — TArray<UObject*> EditObjects;
805 Вызывает GetEditObjects(EditObjects)
807 Вызывает check(EditObjects.Num() == PropertyRawData.Num())
809 Объявляет — FName CommonPinName;
810 Объявляет — TArray<FName> WellKnownParameters;
812 Цикл — for (int32 Index = 0; Index < PropertyRawData.Num(); ++Index)
814   Вызывает WellKnownParameters.Empty()
815   Вызывает GetWellKnownParameterPinNames(EditObjects[Index], PropertyRawData[Index], WellKnownParameters)
816   Если (WellKnownParameters.IsValidIndex(ParameterIndex))
818     Объявляет — FName PinName = WellKnownParameters[ParameterIndex];
819     Если (CommonPinName == NAME_None)
821       Записывает в CommonPinName значение PinName
823     Иначе
823       Если (CommonPinName != PinName)
825         Возвращает LOCTEXT("MultiplePinValues", "Multiple Values")
830 Возвращает FText::FromName(CommonPinName)
```

<a id="sym-1062917"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::PopulateQuickBindSubMenu

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 833 · function

```
void FMovieSceneDirectorBlueprintEndpointCustomization::PopulateQuickBindSubMenu(FMenuBuilder & MenuBuilder,UMovieSceneSequence * Sequence,FOnQuickBindActionSelected InOnQuickBindActionSelected)
```

AST · строки 833–875

```
835 Объявляет — FMovieSceneSequenceEditor* SequenceEditor = FMovieSceneSequenceEditor::Find(Sequence);
836 Если (!SequenceEditor)
838   Завершает вызов без значения
841 Объявляет — UBlueprint* Blueprint = SequenceEditor->GetOrCreateDirectorBlueprint(Sequence);
842 Если (!Blueprint)
844   Завершает вызов без значения
847 Объявляет — FMovieSceneDirectorBlueprintEndpointDefinition EndpointDefinition = GenerateEndpointDefinition(Sequence);
849 Объявляет — TSharedRef<SGraphActionMenu> ActionMenu = SNew(SGraphActionMenu) .OnCreateCustomRowExpander_Static([](const FCustomExpanderData& Data) -> TSharedRef<SExpanderArrow> { return SNew(SExpanderArrow, Data.TableRow); }) .OnCollectAllActions(this, &FMovieSceneDirectorBlueprintEndpointCustomization::CollectQuickBindActions, Blueprint, EndpointDefinition) .OnActionSelected(FOnActionSelected::CreateLambda([this, Blueprint, EndpointDefinition, InOnQuickBindActionSelected](const TArray< TSharedPtr<FEdGraphSchemaAction> >& Actions, ESelectInfo::Type Type) { // We call the passed in delegate first as we may need to set something up before running the action InOnQuickBindActionSelected.ExecuteIfBound(Actions, Type, Blueprint, EndpointDefinition); }));
858 Вызывает ActionMenu->RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda( [FilterTextBox = ActionMenu->GetFilterTextBox()](double, float) { FSlateApplication::Get().SetKeyboardFocus(FilterTextBox); return EActiveTimerReturnType::Stop; } ))
866 Вызывает MenuBuilder.AddWidget( SNew(SBox) .WidthOverride(300.f) .MaxDesiredHeight(500.f) [ ActionMenu ], FText() )
```

<a id="sym-1062918"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::PopulateQuickBindSubMenu::__anon9e1f0d9d0502

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 850 · function

```
TSharedRef<SExpanderArrow> FMovieSceneDirectorBlueprintEndpointCustomization::PopulateQuickBindSubMenu::__anon9e1f0d9d0502(const FCustomExpanderData& Data)
```

Лямбда AST · строки 850–850

```
850 Захват лямбды — []
850 Возвращает SNew(SExpanderArrow, Data.TableRow)
```

<a id="sym-1062919"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::PopulateQuickBindSubMenu::__anon9e1f0d9d0602

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 853 · function

```
FMovieSceneDirectorBlueprintEndpointCustomization::PopulateQuickBindSubMenu::__anon9e1f0d9d0602(const TArray< TSharedPtr<FEdGraphSchemaAction> >& Actions, ESelectInfo::Type Type)
```

Лямбда AST · строки 853–856

```
852 Захват лямбды — [this, Blueprint, EndpointDefinition, InOnQuickBindActionSelected]
855 Вызывает InOnQuickBindActionSelected.ExecuteIfBound(Actions, Type, Blueprint, EndpointDefinition)
```

<a id="sym-1062920"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::PopulateQuickBindSubMenu::__anon9e1f0d9d0702

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 860 · function

```
FMovieSceneDirectorBlueprintEndpointCustomization::PopulateQuickBindSubMenu::__anon9e1f0d9d0702(double, float)
```

Лямбда AST · строки 860–863

```
859 Захват лямбды — [FilterTextBox = ActionMenu->GetFilterTextBox()]
861 Вызывает FSlateApplication::Get().SetKeyboardFocus(FilterTextBox)
862 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1062921"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::CollectQuickBindActions

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 877 · function

```
void FMovieSceneDirectorBlueprintEndpointCustomization::CollectQuickBindActions(FGraphActionListBuilderBase & OutAllActions,UBlueprint * Blueprint,FMovieSceneDirectorBlueprintEndpointDefinition EndpointDefinition)
```

AST · строки 877–963

```
880 Объявляет — auto RejectAnyNonFunctions = [](const FBlueprintActionFilter& Filter, FBlueprintActionInfo& BlueprintAction) { const UFunction* Function = BlueprintAction.GetAssociatedFunction(); return Function == nullptr; };
885 Объявляет — auto RejectAnyNonPureFunctions = [](const FBlueprintActionFilter& Filter, FBlueprintActionInfo& BlueprintAction) { const UFunction* Function = BlueprintAction.GetAssociatedFunction(); return Function == nullptr || Function->HasAnyFunctionFlags(FUNC_BlueprintPure); };
890 Объявляет — auto RejectAnyUnboundActions = [](const FBlueprintActionFilter& Filter, FBlueprintActionInfo& BlueprintAction) { return BlueprintAction.GetBindings().Num() <= 0; };
895 Объявляет — FProperty* ReturnProperty = EndpointDefinition.EndpointSignature ? EndpointDefinition.EndpointSignature->GetReturnProperty() : nullptr;
896 Объявляет — auto RejectAnyIncompatibleReturnValues = UE::Sequencer::MakeRejectAnyIncompatibleReturnValuesFilter(ReturnProperty);
898 Объявляет — FBlueprintActionMenuBuilder ContextMenuBuilder;
900 Если (EndpointDefinition.PossibleCallTargetClass)
903   Объявляет — FBlueprintActionFilter CallOnMemberFilter(FBlueprintActionFilter::BPFILTER_RejectGlobalFields | FBlueprintActionFilter::BPFILTER_RejectPermittedSubClasses);
904   Вызывает CallOnMemberFilter.PermittedNodeTypes.Add(UK2Node_CallFunction::StaticClass())
905   Вызывает CallOnMemberFilter.Context.Blueprints.Add(Blueprint)
907   Перебор — for (FObjectProperty* ObjectProperty : TFieldRange<FObjectProperty>(EndpointDefinition.PossibleCallTargetClass))
909     Если (ObjectProperty->HasAnyPropertyFlags(CPF_BlueprintVisible) && (ObjectProperty->HasMetaData(FBlueprintMetadata::MD_ExposeFunctionCategories) || FBlueprintEditorUtils::IsSCSComponentProperty(ObjectProperty)))
911       Вызывает CallOnMemberFilter.Context.SelectedObjects.Add(ObjectProperty)
912       Вызывает FBlueprintActionFilter::AddUnique(CallOnMemberFilter.TargetClasses, ObjectProperty->PropertyClass)
916   Вызывает FBlueprintActionFilter::AddUnique(CallOnMemberFilter.TargetClasses, EndpointDefinition.PossibleCallTargetClass)
922   Вызывает CallOnMemberFilter.AddRejectionTest(FBlueprintActionFilter::FRejectionTestDelegate::CreateStatic(RejectAnyNonPureFunctions))
924   Если (ReturnProperty)
926     Вызывает CallOnMemberFilter.AddRejectionTest(FBlueprintActionFilter::FRejectionTestDelegate::CreateLambda(RejectAnyIncompatibleReturnValues))
929   Вызывает ContextMenuBuilder.AddMenuSection(CallOnMemberFilter, FText::FromName(EndpointDefinition.PossibleCallTargetClass->GetFName()), 0)
934 Объявляет — FBlueprintActionFilter MenuFilter(FBlueprintActionFilter::BPFILTER_RejectGlobalFields | FBlueprintActionFilter::BPFILTER_RejectPermittedSubClasses);
936 Вызывает MenuFilter.PermittedNodeTypes.Add(UK2Node_CallFunction::StaticClass())
938 Вызывает MenuFilter.Context.Blueprints.Add(Blueprint)
939 Вызывает MenuFilter.Context.Graphs.Append(Blueprint->UbergraphPages)
940 Вызывает MenuFilter.Context.Graphs.Append(Blueprint->FunctionGraphs)
942 Если (Blueprint->SkeletonGeneratedClass)
944   Вызывает FBlueprintActionFilter::AddUnique(MenuFilter.TargetClasses, Blueprint->SkeletonGeneratedClass)
946 Вызывает MenuFilter.AddRejectionTest(FBlueprintActionFilter::FRejectionTestDelegate::CreateStatic(RejectAnyNonFunctions))
948 Если (ReturnProperty)
950   Вызывает MenuFilter.AddRejectionTest(FBlueprintActionFilter::FRejectionTestDelegate::CreateLambda(RejectAnyIncompatibleReturnValues))
953 Вызывает ContextMenuBuilder.AddMenuSection(MenuFilter, LOCTEXT("SequenceDirectorMenu", "This Sequence"), 0)
957 Вызывает OnCollectQuickBindActions(Blueprint, ContextMenuBuilder)
960 Вызывает ContextMenuBuilder.RebuildActionList()
962 Вызывает OutAllActions.Append(ContextMenuBuilder)
```

<a id="sym-1062922"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::CollectQuickBindActions::__anon9e1f0d9d0802

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 881 · function

```
FMovieSceneDirectorBlueprintEndpointCustomization::CollectQuickBindActions::__anon9e1f0d9d0802(const FBlueprintActionFilter& Filter, FBlueprintActionInfo& BlueprintAction)
```

Лямбда AST · строки 881–884

```
880 Захват лямбды — []
882 Объявляет — const UFunction* Function = BlueprintAction.GetAssociatedFunction();
883 Возвращает Function == nullptr
```

<a id="sym-1062923"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::CollectQuickBindActions::__anon9e1f0d9d0902

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 886 · function

```
FMovieSceneDirectorBlueprintEndpointCustomization::CollectQuickBindActions::__anon9e1f0d9d0902(const FBlueprintActionFilter& Filter, FBlueprintActionInfo& BlueprintAction)
```

Лямбда AST · строки 886–889

```
885 Захват лямбды — []
887 Объявляет — const UFunction* Function = BlueprintAction.GetAssociatedFunction();
888 Возвращает Function == nullptr || Function->HasAnyFunctionFlags(FUNC_BlueprintPure)
```

<a id="sym-1062924"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::CollectQuickBindActions::__anon9e1f0d9d0a02

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 891 · function

```
FMovieSceneDirectorBlueprintEndpointCustomization::CollectQuickBindActions::__anon9e1f0d9d0a02(const FBlueprintActionFilter& Filter, FBlueprintActionInfo& BlueprintAction)
```

Лямбда AST · строки 891–893

```
890 Захват лямбды — []
892 Возвращает BlueprintAction.GetBindings().Num() <= 0
```

<a id="sym-1062925"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::HandleQuickBindActionSelected

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 965 · function

```
void FMovieSceneDirectorBlueprintEndpointCustomization::HandleQuickBindActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedAction,ESelectInfo::Type InSelectionType,UBlueprint * Blueprint,FMovieSceneDirectorBlueprintEndpointDefinition EndpointDefinition)
```

AST · строки 965–1069

```
967 Если (InSelectionType != ESelectInfo::OnMouseClick && InSelectionType != ESelectInfo::OnKeyPress)
969   Завершает вызов без значения
972 Перебор — for (TSharedPtr<FEdGraphSchemaAction> Action : SelectedAction)
974   Если (Action->GetTypeId() == FBlueprintActionMenuItem::StaticGetTypeId())
976     Объявляет — const UBlueprintFunctionNodeSpawner* FunctionNodeSpawner = Cast<UBlueprintFunctionNodeSpawner>(static_cast<FBlueprintActionMenuItem*>(Action.Get())->GetRawAction());
977     Объявляет — const UFunction* FunctionToCall = FunctionNodeSpawner ? FunctionNodeSpawner->GetFunction() : nullptr;
979     Если (FunctionToCall)
981       Объявляет — UClass* OuterClass = CastChecked<UClass>(FunctionToCall->GetOuter());
982       Если (OuterClass->ClassGeneratedBy == Blueprint && Blueprint->SkeletonGeneratedClass)
985         Перебор — for (UEdGraph* Graph : Blueprint->UbergraphPages)
987           Перебор — for (UEdGraphNode* Node : Graph->Nodes)
989             Объявляет — UK2Node_CustomEvent* CustomEvent = Cast<UK2Node_CustomEvent>(Node);
990             Если (CustomEvent && Blueprint->SkeletonGeneratedClass->FindFunctionByName(CustomEvent->GetFunctionName()) == FunctionToCall)
993               Вызывает SetEndpoint(EndpointDefinition, CustomEvent, CustomEvent, EAutoCreatePayload::Variables)
994               Завершает вызов без значения
999         Перебор — for (UEdGraph* Graph : Blueprint->FunctionGraphs)
1001           Если (Blueprint->SkeletonGeneratedClass->FindFunctionByName(Graph->GetFName()) != FunctionToCall)
1003             Переходит к следующей итерации — continue;
1007           Перебор — for (UEdGraphNode* Node : Graph->Nodes)
1009             Объявляет — UK2Node_FunctionEntry* FunctionEntry = Cast<UK2Node_FunctionEntry>(Node);
1010             Если (FunctionEntry)
1012               Вызывает SetEndpoint(EndpointDefinition, FunctionEntry, FunctionEntry, EAutoCreatePayload::Variables)
1013               Завершает вызов без значения
1021   Если (Action)
1023     Вызывает Blueprint->Modify()
1024     Объявляет — UK2Node* NewEndpoint = FMovieSceneDirectorBlueprintUtils::CreateEndpoint(Blueprint, EndpointDefinition);
1026     Объявляет — UEdGraphPin* EndpointThenPin = NewEndpoint->FindPin(UEdGraphSchema_K2::PN_Then, EGPD_Output);
1027     Объявляет — UEdGraphPin* CallTargetPin = FMovieSceneDirectorBlueprintUtils::FindCallTargetPin(NewEndpoint, EndpointDefinition.PossibleCallTargetClass);
1029     Объявляет — FVector2f NodePosition(NewEndpoint->NodePosX + 400.f, NewEndpoint->NodePosY + 100.f);
1030     Объявляет — UEdGraphNode* NewNode = Action->PerformAction(NewEndpoint->GetGraph(), CallTargetPin ? CallTargetPin : EndpointThenPin, NodePosition);
1032     Если (NewNode)
1035       Объявляет — UEdGraphPin* NewNodeExecPin = NewNode->FindPin(UEdGraphSchema_K2::PN_Execute, EGPD_Input);
1036       Если (EndpointThenPin && NewNodeExecPin)
1038         Вызывает EndpointThenPin->MakeLinkTo(NewNodeExecPin)
1041       Объявляет — TArray<UK2Node_FunctionResult*> ResultNodes;
1042       Вызывает NewNode->GetGraph()->GetNodesOfClass(ResultNodes)
1043       Если (ResultNodes.Num() > 0)
1046         Записывает в ResultNodes[0]->NodePosX значение NodePosition.X + 400.f
1048         Объявляет — UEdGraphPin* NewNodeThenPin = NewNode->FindPin(UEdGraphSchema_K2::PN_Execute, EGPD_Input);
1049         Объявляет — UEdGraphPin* ResultExecPin = ResultNodes[0]->FindPin(UEdGraphSchema_K2::PN_Execute, EGPD_Input);
1050         Если (NewNodeThenPin && ResultExecPin)
1052           Вызывает NewNodeThenPin->MakeLinkTo(ResultExecPin)
1056         Объявляет — UEdGraphPin* OutputPin = ResultNodes[0]->FindPin(UEdGraphSchema_K2::PN_ReturnValue, EGPD_Input);
1057         Объявляет — UEdGraphPin* NewNodeReturnValuePin = NewNode->FindPin(UEdGraphSchema_K2::PN_ReturnValue, EGPD_Output);
1058         Если (OutputPin && NewNodeReturnValuePin)
1061           Вызывает NewNodeReturnValuePin->MakeLinkTo(OutputPin)
1066     Вызывает SetEndpoint(EndpointDefinition, NewEndpoint, Cast<UK2Node>(NewNode), EAutoCreatePayload::Pins | EAutoCreatePayload::Variables)
```

<a id="sym-1062926"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::SetPropertyHandle

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 1071 · function

```
void FMovieSceneDirectorBlueprintEndpointCustomization::SetPropertyHandle(TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 1071–1079

```
1073 Записывает в PropertyHandle значение InPropertyHandle
1074 Если (PropertyHandle.IsValid())
1076   Вызывает PropertyRawData.Empty()
1077   Вызывает PropertyHandle->AccessRawData(PropertyRawData)
```

<a id="sym-1062927"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::PopulateRebindSubMenu

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 1081 · function

```
void FMovieSceneDirectorBlueprintEndpointCustomization::PopulateRebindSubMenu(FMenuBuilder & MenuBuilder,UMovieSceneSequence * Sequence)
```

AST · строки 1081–1119

```
1083 Объявляет — FMovieSceneSequenceEditor* SequenceEditor = FMovieSceneSequenceEditor::Find(Sequence);
1084 Если (!SequenceEditor)
1086   Завершает вызов без значения
1089 Объявляет — UBlueprint* Blueprint = SequenceEditor->GetOrCreateDirectorBlueprint(Sequence);
1090 Если (!Blueprint)
1092   Завершает вызов без значения
1095 Объявляет — FMovieSceneDirectorBlueprintEndpointDefinition EndpointDefinition = GenerateEndpointDefinition(Sequence);
1097 Объявляет — TSharedRef<SGraphActionMenu> ActionMenu = SNew(SGraphActionMenu) .OnCreateCustomRowExpander_Static([](const FCustomExpanderData& Data) -> TSharedRef<SExpanderArrow> { return SNew(SExpanderArrow, Data.TableRow); }) .OnCollectAllActions(this, &FMovieSceneDirectorBlueprintEndpointCustomization::CollectAllRebindActions, Blueprint, EndpointDefinition) .OnActionSelected(this, &FMovieSceneDirectorBlueprintEndpointCustomization::HandleRebindActionSelected, Blueprint, EndpointDefinition);
1102 Вызывает ActionMenu->RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda( [FilterTextBox = ActionMenu->GetFilterTextBox()](double, float) { FSlateApplication::Get().SetKeyboardFocus(FilterTextBox); return EActiveTimerReturnType::Stop; } ))
1110 Вызывает MenuBuilder.AddWidget( SNew(SBox) .WidthOverride(300.f) .MaxDesiredHeight(500.f) [ ActionMenu ], FText() )
```

<a id="sym-1062928"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::PopulateRebindSubMenu::__anon9e1f0d9d0b02

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 1098 · function

```
TSharedRef<SExpanderArrow> FMovieSceneDirectorBlueprintEndpointCustomization::PopulateRebindSubMenu::__anon9e1f0d9d0b02(const FCustomExpanderData& Data)
```

Лямбда AST · строки 1098–1098

```
1098 Захват лямбды — []
1098 Возвращает SNew(SExpanderArrow, Data.TableRow)
```

<a id="sym-1062929"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::PopulateRebindSubMenu::__anon9e1f0d9d0c02

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 1104 · function

```
FMovieSceneDirectorBlueprintEndpointCustomization::PopulateRebindSubMenu::__anon9e1f0d9d0c02(double, float)
```

Лямбда AST · строки 1104–1107

```
1103 Захват лямбды — [FilterTextBox = ActionMenu->GetFilterTextBox()]
1105 Вызывает FSlateApplication::Get().SetKeyboardFocus(FilterTextBox)
1106 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1062930"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::CollectAllRebindActions

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 1121 · function

```
void FMovieSceneDirectorBlueprintEndpointCustomization::CollectAllRebindActions(FGraphActionListBuilderBase & OutAllActions,UBlueprint * Blueprint,FMovieSceneDirectorBlueprintEndpointDefinition EndpointDefinition)
```

AST · строки 1121–1171

```
1124 Объявляет — auto RejectAnyForeignFunctions = [](const FBlueprintActionFilter& Filter, FBlueprintActionInfo& BlueprintAction, UBlueprint* Blueprint) { const UBlueprintFunctionNodeSpawner* FunctionNodeSpawner = Cast<UBlueprintFunctionNodeSpawner>(BlueprintAction.NodeSpawner); const UFunction* FunctionToCall = FunctionNodeSpawner ? FunctionNodeSpawner->GetFunction() : nullptr; if (!FunctionToCall || FunctionToCall->HasAnyFunctionFlags(FUNC_BlueprintPure)) { return true; } UClass* OuterClass = CastChecked<UClass>(FunctionToCall->GetOuter()); return OuterClass->ClassGeneratedBy != Blueprint; };
1138 Объявляет — FProperty* ReturnProperty = EndpointDefinition.EndpointSignature ? EndpointDefinition.EndpointSignature->GetReturnProperty() : nullptr;
1139 Объявляет — auto RejectAnyIncompatibleReturnValues = UE::Sequencer::MakeRejectAnyIncompatibleReturnValuesFilter(ReturnProperty);
1141 Объявляет — FBlueprintActionMenuBuilder ContextMenuBuilder;
1144 Объявляет — FBlueprintActionFilter MenuFilter(FBlueprintActionFilter::BPFILTER_RejectGlobalFields | FBlueprintActionFilter::BPFILTER_RejectPermittedSubClasses);
1145 Вызывает MenuFilter.PermittedNodeTypes.Add(UK2Node_CallFunction::StaticClass())
1147 Вызывает MenuFilter.Context.Blueprints.Add(Blueprint)
1149 Вызывает MenuFilter.AddRejectionTest(FBlueprintActionFilter::FRejectionTestDelegate::CreateStatic(RejectAnyForeignFunctions, Blueprint))
1151 Если (ReturnProperty)
1153   Вызывает MenuFilter.AddRejectionTest(FBlueprintActionFilter::FRejectionTestDelegate::CreateLambda(RejectAnyIncompatibleReturnValues))
1156 Если (Blueprint->SkeletonGeneratedClass)
1158   Вызывает FBlueprintActionFilter::AddUnique(MenuFilter.TargetClasses, Blueprint->SkeletonGeneratedClass)
1161 Вызывает ContextMenuBuilder.AddMenuSection(MenuFilter, LOCTEXT("SequenceDirectorMenu", "This Sequence"), 0)
1165 Вызывает OnCollectAllRebindActions(Blueprint, ContextMenuBuilder)
1168 Вызывает ContextMenuBuilder.RebuildActionList()
1170 Вызывает OutAllActions.Append(ContextMenuBuilder)
```

<a id="sym-1062931"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::CollectAllRebindActions::__anon9e1f0d9d0d02

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 1125 · function

```
FMovieSceneDirectorBlueprintEndpointCustomization::CollectAllRebindActions::__anon9e1f0d9d0d02(const FBlueprintActionFilter& Filter, FBlueprintActionInfo& BlueprintAction, UBlueprint* Blueprint)
```

Лямбда AST · строки 1125–1136

```
1124 Захват лямбды — []
1126 Объявляет — const UBlueprintFunctionNodeSpawner* FunctionNodeSpawner = Cast<UBlueprintFunctionNodeSpawner>(BlueprintAction.NodeSpawner);
1127 Объявляет — const UFunction* FunctionToCall = FunctionNodeSpawner ? FunctionNodeSpawner->GetFunction() : nullptr;
1129 Если (!FunctionToCall || FunctionToCall->HasAnyFunctionFlags(FUNC_BlueprintPure))
1131   Возвращает true
1134 Объявляет — UClass* OuterClass = CastChecked<UClass>(FunctionToCall->GetOuter());
1135 Возвращает OuterClass->ClassGeneratedBy != Blueprint
```

<a id="sym-1062932"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::HandleRebindActionSelected

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 1173 · function

```
void FMovieSceneDirectorBlueprintEndpointCustomization::HandleRebindActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedAction,ESelectInfo::Type InSelectionType,UBlueprint * Blueprint,FMovieSceneDirectorBlueprintEndpointDefinition EndpointDefinition)
```

AST · строки 1173–1257

```
1175 Если (InSelectionType != ESelectInfo::OnMouseClick && InSelectionType != ESelectInfo::OnKeyPress)
1177   Завершает вызов без значения
1180 Если (!Blueprint->SkeletonGeneratedClass)
1182   Завершает вызов без значения
1185 Перебор — for (TSharedPtr<FEdGraphSchemaAction> Action : SelectedAction)
1187   Если (Action->GetTypeId() != FBlueprintActionMenuItem::StaticGetTypeId())
1189     Переходит к следующей итерации — continue;
1192   Объявляет — const UBlueprintFunctionNodeSpawner* FunctionNodeSpawner = Cast<UBlueprintFunctionNodeSpawner>(static_cast<FBlueprintActionMenuItem*>(Action.Get())->GetRawAction());
1193   Объявляет — const UFunction* FunctionToCall = FunctionNodeSpawner ? FunctionNodeSpawner->GetFunction() : nullptr;
1194   Если (!FunctionToCall)
1196     Переходит к следующей итерации — continue;
1200   Объявляет — FSequenceDataMap AllSequenceData;
1201   Вызывает GatherSequenceData(AllSequenceData)
1203   Перебор — for (const TPair<UMovieSceneSequence*, FSequenceData>& Pair : AllSequenceData)
1205     Объявляет — const bool bDidRebind = OnRebindEndpoint( Pair.Key, Pair.Value.Blueprint, Pair.Value.EditObjects, Pair.Value.RawData, EndpointDefinition, Action);
1208     Если (bDidRebind)
1210       Завершает вызов без значения
1215   Объявляет — UClass* OuterClass = CastChecked<UClass>(FunctionToCall->GetOuter());
1216   Если (OuterClass->ClassGeneratedBy != Blueprint)
1218     Переходит к следующей итерации — continue;
1222   Перебор — for (UEdGraph* Graph : Blueprint->UbergraphPages)
1224     Перебор — for (UEdGraphNode* Node : Graph->Nodes)
1226       Объявляет — UK2Node_CustomEvent* CustomEvent = Cast<UK2Node_CustomEvent>(Node);
1227       Если (CustomEvent && Blueprint->SkeletonGeneratedClass->FindFunctionByName(CustomEvent->GetFunctionName()) == FunctionToCall)
1230         Вызывает SetEndpoint(EndpointDefinition, CustomEvent, CustomEvent, EAutoCreatePayload::Variables)
1231         Завершает вызов без значения
1236   Перебор — for (UEdGraph* Graph : Blueprint->FunctionGraphs)
1238     Если (Blueprint->SkeletonGeneratedClass->FindFunctionByName(Graph->GetFName()) != FunctionToCall)
1240       Переходит к следующей итерации — continue;
1244     Перебор — for (UEdGraphNode* Node : Graph->Nodes)
1246       Объявляет — UK2Node_FunctionEntry* FunctionEntry = Cast<UK2Node_FunctionEntry>(Node);
1247       Если (FunctionEntry)
1249         Вызывает SetEndpoint(EndpointDefinition, FunctionEntry, FunctionEntry, EAutoCreatePayload::Variables)
1250         Завершает вызов без значения
1256 Вызывает ensureMsgf(false, TEXT("Unknown blueprint action type encountered for rebinding"))
```

<a id="sym-1062933"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetEndpointIcon

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 1259 · function

```
const FSlateBrush * FMovieSceneDirectorBlueprintEndpointCustomization::GetEndpointIcon() const
```

AST · строки 1259–1278

```
1261 Объявляет — UK2Node* CommonEndpoint = GetCommonEndpoint();
1263 Если (CommonEndpoint)
1265   Объявляет — FLinearColor Color;
1266   Объявляет — FSlateIcon EndpointIcon = CommonEndpoint->GetIconAndTint(Color);
1267   Возвращает EndpointIcon.GetIcon()
1269 Иначе
1271   Если (PropertyRawData.Num() > 1)
1273     Возвращает FAppStyle::GetBrush("Sequencer.MultipleEvents")
1277 Возвращает FAppStyle::GetBrush("Sequencer.UnboundEvent")
```

<a id="sym-1062934"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GetEndpointName

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 1280 · function

```
FText FMovieSceneDirectorBlueprintEndpointCustomization::GetEndpointName() const
```

AST · строки 1280–1297

```
1282 Объявляет — UEdGraphNode* CommonEndpoint = GetCommonEndpoint();
1284 Если (CommonEndpoint)
1286   Возвращает CommonEndpoint->GetNodeTitle(ENodeTitleType::MenuTitle)
1288 Иначе
1290   Если (PropertyRawData.Num() != 1)
1292     Возвращает LOCTEXT("MultipleValuesText", "Multiple Values")
1296 Возвращает LOCTEXT("UnboundText", "Unbound")
```

<a id="sym-1062935"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::GatherSequenceData

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 1299 · function

```
void FMovieSceneDirectorBlueprintEndpointCustomization::GatherSequenceData(FSequenceDataMap & AllSequenceData)
```

AST · строки 1299–1318

```
1301 Объявляет — TArray<UObject*> EditObjects;
1302 Вызывает GetEditObjects(EditObjects)
1304 Вызывает check(EditObjects.Num() == PropertyRawData.Num())
1306 Цикл — for (int32 Index = 0; Index < PropertyRawData.Num(); ++Index)
1308   Объявляет — UMovieSceneSequence* Sequence = EditObjects[Index]->GetTypedOuter<UMovieSceneSequence>();
1309   Объявляет — FMovieSceneSequenceEditor* SequenceEditor = FMovieSceneSequenceEditor::Find(Sequence);
1310   Объявляет — UBlueprint* SequenceDirectorBP = SequenceEditor ? SequenceEditor->GetOrCreateDirectorBlueprint(Sequence) : nullptr;
1312   Объявляет — FSequenceData& SequenceData = AllSequenceData.FindOrAdd(Sequence);
1313   Вызывает ensure(SequenceData.Blueprint == nullptr || SequenceData.Blueprint == SequenceDirectorBP)
1314   Записывает в SequenceData.Blueprint значение SequenceDirectorBP
1315   Вызывает SequenceData.EditObjects.Add(EditObjects[Index])
1316   Вызывает SequenceData.RawData.Add(PropertyRawData[Index])
```

<a id="sym-1062936"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::SetEndpoint

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 1320 · function

```
void FMovieSceneDirectorBlueprintEndpointCustomization::SetEndpoint(const FMovieSceneDirectorBlueprintEndpointDefinition & EndpointDefinition,UK2Node * NewEndpoint,UK2Node * PayloadTemplate,EAutoCreatePayload AutoCreatePayload)
```

AST · строки 1320–1485

```
1322 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetDirectorBlueprintEndpoint", "Set Director Blueprint Endpoint"));
1325 Объявляет — FSequenceDataMap AllSequenceData;
1326 Вызывает GatherSequenceData(AllSequenceData)
1330 Объявляет — UMovieSceneSequence* Sequence = nullptr;
1331 Объявляет — UBlueprint* Blueprint = (NewEndpoint && NewEndpoint->HasValidBlueprint()) ? NewEndpoint->GetBlueprint() : nullptr;
1332 Перебор — for (const TPair<UMovieSceneSequence*, FSequenceData>& Pair : AllSequenceData)
1334   Если (NewEndpoint == nullptr)
1336     Записывает в Blueprint значение Pair.Value.Blueprint
1338   Если (Sequence == nullptr)
1340     Записывает в Sequence значение Pair.Key
1343   Если (!ensureAlwaysMsgf( Pair.Value.Blueprint == Blueprint && Pair.Key == Sequence, TEXT("Attempting to assign an endpoint to objects with different Sequence Director Blueprints.")))
1347     Вызывает Transaction.Cancel()
1348     Завершает вызов без значения
1351   Вызывает Blueprint->Modify()
1354 Если (!ensure(Sequence))
1356   Вызывает Transaction.Cancel()
1357   Завершает вызов без значения
1360 Если (PropertyHandle.IsValid())
1362   Вызывает PropertyHandle->NotifyPreChange()
1365 Объявляет — UEdGraphPin* CallTargetPin = FMovieSceneDirectorBlueprintUtils::FindCallTargetPin(NewEndpoint, EndpointDefinition.PossibleCallTargetClass);
1368 Объявляет — TMap<FName, FMovieSceneDirectorBlueprintVariableValue> PayloadVariables;
1369 Если (PayloadTemplate && EnumHasAnyFlags(AutoCreatePayload, EAutoCreatePayload::Variables | EAutoCreatePayload::Pins))
1371   Объявляет — UFunction* PayloadTemplateFunction = nullptr;
1372   Если (UK2Node_Event* EventNode = Cast<UK2Node_Event>(PayloadTemplate))
1374     Записывает в PayloadTemplateFunction значение EventNode->FindEventSignatureFunction()
1376   Иначе
1376     Если (UK2Node_FunctionEntry* FunctionEntryNode = Cast<UK2Node_FunctionEntry>(PayloadTemplate))
1378       Записывает в PayloadTemplateFunction значение FunctionEntryNode->FindSignatureFunction()
1380     Иначе
1380       Если (UK2Node_CallFunction* CallFunctionNode = Cast<UK2Node_CallFunction>(PayloadTemplate))
1382         Записывает в PayloadTemplateFunction значение CallFunctionNode->GetTargetFunction()
1385   Объявляет — TSet<FName> NonPayloadPins;
1386   Если (PayloadTemplateFunction)
1388     Объявляет — const FString* WorldContextParamName = PayloadTemplateFunction->FindMetaData(FBlueprintMetadata::MD_WorldContext);
1389     Если (WorldContextParamName)
1391       Вызывает NonPayloadPins.Add(FName(*WorldContextParamName))
1395   Объявляет — UK2Node_EditablePinBase* EditableNode = Cast<UK2Node_EditablePinBase>(NewEndpoint);
1397   Перебор — for (UEdGraphPin* PayloadPin : PayloadTemplate->Pins)
1399     Если (PayloadPin != CallTargetPin && PayloadPin->LinkedTo.Num() == 0 && PayloadPin->Direction == EGPD_Input && PayloadPin->PinType.PinCategory != UEdGraphSchema_K2::PC_Exec && PayloadPin->PinName != UEdGraphSchema_K2::PN_Self && !NonPayloadPins.Contains(PayloadPin->PinName))
1407       Если (EnumHasAnyFlags(AutoCreatePayload, EAutoCreatePayload::Variables))
1409         Вызывает PayloadVariables.Add(PayloadPin->PinName, FMovieSceneDirectorBlueprintVariableValue{ PayloadPin->DefaultObject, PayloadPin->DefaultValue })
1413       Если (EditableNode && EnumHasAnyFlags(AutoCreatePayload, EAutoCreatePayload::Pins))
1416         Записывает в PayloadPin->PinType.bIsReference значение false
1418         Объявляет — UEdGraphPin* NewPin = EditableNode->CreateUserDefinedPin(PayloadPin->PinName, PayloadPin->PinType, EGPD_Output);
1419         Если (PayloadTemplate != NewEndpoint && NewPin)
1421           Вызывает NewPin->MakeLinkTo(PayloadPin)
1430 Объявляет — const FMovieSceneDirectorBlueprintVariableValue EmptyValue;
1431 Перебор — for (const TPair<UMovieSceneSequence*, FSequenceData>& Pair : AllSequenceData)
1433   Объявляет — const TArray<void*>& RawData = Pair.Value.RawData;
1434   Объявляет — const TArray<UObject*>& EditObjects = Pair.Value.EditObjects;
1436   Цикл — for (int32 Index = 0; Index < RawData.Num(); ++Index)
1438     Объявляет — FPayloadVariableMap OldPayloadVariables;
1439     Вызывает GetPayloadVariables(EditObjects[Index], RawData[Index], OldPayloadVariables)
1441     Перебор — for (const TPair<FName, FMovieSceneDirectorBlueprintVariableValue>& PayloadVar : PayloadVariables)
1443       Если (!OldPayloadVariables.Contains(PayloadVar.Key))
1445         Вызывает SetPayloadVariable(EditObjects[Index], RawData[Index], PayloadVar.Key, PayloadVar.Value)
1449     Перебор — for (const TPair<FName, FMovieSceneDirectorBlueprintVariableValue>& PayloadVar : OldPayloadVariables)
1451       Если (!PayloadVariables.Contains(PayloadVar.Key))
1453         Вызывает SetPayloadVariable(EditObjects[Index], RawData[Index], PayloadVar.Key, EmptyValue)
1458   Вызывает OnSetEndpoint(Sequence, Blueprint, EditObjects, RawData, EndpointDefinition, NewEndpoint)
1462 Если (PropertyHandle.IsValid())
1465   Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
1466   Вызывает PropertyHandle->NotifyFinishedChangingProperties()
1470 Если (Blueprint)
1472   Вызывает FKismetEditorUtilities::CompileBlueprint(Blueprint)
1476 Если (PropertyUtilities.IsValid())
1478   Вызывает PropertyUtilities->ForceRefresh()
1481 Если (NewEndpoint)
1483   Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(NewEndpoint, false)
```

<a id="sym-1062937"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::CreateEndpoint

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 1487 · function

```
void FMovieSceneDirectorBlueprintEndpointCustomization::CreateEndpoint()
```

AST · строки 1487–1578

```
1489 Операция — struct FSequenceData { TArray<void*> RawData; TArray<UObject*> EditObjects; }
1495 Объявляет — TSortedMap<UMovieSceneSequence*, FSequenceData> PerSequenceData;
1499 Объявляет — TArray<UObject*> EditObjects;
1500 Вызывает GetEditObjects(EditObjects)
1502 Вызывает check(PropertyRawData.Num() == EditObjects.Num())
1504 Цикл — for (int32 Index = 0; Index < PropertyRawData.Num(); ++Index)
1506   Объявляет — FSequenceData& SequenceData = PerSequenceData.FindOrAdd(EditObjects[Index]->GetTypedOuter<UMovieSceneSequence>());
1507   Вызывает SequenceData.RawData.Add(PropertyRawData[Index])
1508   Вызывает SequenceData.EditObjects.Add(EditObjects[Index])
1513 Объявляет — FScopedTransaction Transaction(LOCTEXT("CreateEndpoint", "Create Endpoint"));
1515 Если (PropertyHandle.IsValid())
1517   Вызывает PropertyHandle->NotifyPreChange()
1520 Объявляет — UK2Node* LastNewEndpoint = nullptr;
1521 Объявляет — TArray<UBlueprint*> BlueprintsToRecompile;
1523 Перебор — for (const TPair<UMovieSceneSequence*, FSequenceData>& SequencePair : PerSequenceData)
1525   Объявляет — FMovieSceneSequenceEditor* SequenceEditor = FMovieSceneSequenceEditor::Find(SequencePair.Key);
1526   Если (!SequenceEditor)
1528     Переходит к следующей итерации — continue;
1531   Объявляет — UBlueprint* SequenceDirectorBP = SequenceEditor->GetOrCreateDirectorBlueprint(SequencePair.Key);
1532   Если (!SequenceDirectorBP)
1534     Переходит к следующей итерации — continue;
1537   Объявляет — FMovieSceneDirectorBlueprintEndpointDefinition EndpointDefinition = GenerateEndpointDefinition(SequencePair.Key);
1539   Вызывает SequenceDirectorBP->Modify()
1540   Вызывает BlueprintsToRecompile.Add(SequenceDirectorBP)
1542   Объявляет — UK2Node* NewEndpoint = FMovieSceneDirectorBlueprintUtils::CreateEndpoint(SequenceDirectorBP, EndpointDefinition);
1543   Если (!NewEndpoint)
1545     Переходит к следующей итерации — continue;
1548   Вызывает OnCreateEndpoint(SequencePair.Key, SequenceDirectorBP, SequencePair.Value.EditObjects, SequencePair.Value.RawData, EndpointDefinition, NewEndpoint)
1550   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(SequenceDirectorBP)
1552   Записывает в LastNewEndpoint значение NewEndpoint
1555 Если (PropertyHandle.IsValid())
1558   Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
1559   Вызывает PropertyHandle->NotifyFinishedChangingProperties()
1563 Перебор — for (UBlueprint* Blueprint : BlueprintsToRecompile)
1565   Вызывает FKismetEditorUtilities::CompileBlueprint(Blueprint)
1568 Если (PropertyUtilities.IsValid())
1570   Вызывает PropertyUtilities->ForceRefresh()
1574 Если (LastNewEndpoint)
1576   Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(LastNewEndpoint, false)
```

<a id="sym-1062938"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::FindEndpoint

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 1580 · function

```
UK2Node * FMovieSceneDirectorBlueprintEndpointCustomization::FindEndpoint(UObject * EditObject,void * RawData) const
```

AST · строки 1580–1601

```
1582 Если (!EditObject || !RawData)
1584   Возвращает nullptr
1587 Объявляет — UMovieSceneSequence* Sequence = EditObject->GetTypedOuter<UMovieSceneSequence>();
1588 Объявляет — FMovieSceneSequenceEditor* SequenceEditor = FMovieSceneSequenceEditor::Find(Sequence);
1589 Если (!SequenceEditor)
1591   Возвращает nullptr
1594 Объявляет — UBlueprint* SequenceDirectorBP = SequenceEditor->FindDirectorBlueprint(Sequence);
1595 Если (!SequenceDirectorBP)
1597   Возвращает nullptr
1600 Возвращает FindEndpoint(Sequence, SequenceDirectorBP, EditObject, RawData)
```

<a id="sym-1062939"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::ClearEndpoint

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 1603 · function

```
void FMovieSceneDirectorBlueprintEndpointCustomization::ClearEndpoint()
```

AST · строки 1603–1607

```
1605 Объявляет — FMovieSceneDirectorBlueprintEndpointDefinition EmptyDefinition;
1606 Вызывает SetEndpoint(EmptyDefinition, nullptr, nullptr, EAutoCreatePayload::None)
```

<a id="sym-1062940"></a>

## FMovieSceneDirectorBlueprintEndpointCustomization::NavigateToDefinition

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintEndpointCustomization.cpp, строка 1609 · function

```
void FMovieSceneDirectorBlueprintEndpointCustomization::NavigateToDefinition()
```

AST · строки 1609–1616

```
1611 Объявляет — UEdGraphNode* CommonEndpoint = GetCommonEndpoint();
1612 Если (CommonEndpoint)
1614   Вызывает FKismetEditorUtilities::BringKismetToFocusAttentionOnObject(CommonEndpoint, false)
```

<a id="sym-1062941"></a>

## FMovieSceneDirectorBlueprintEndpointParameter::SanitizePinName

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintUtils.cpp, строка 29 · function

```
FString FMovieSceneDirectorBlueprintEndpointParameter::SanitizePinName(const FString & InPinName)
```

AST · строки 29–40

```
31 Объявляет — FString SanitizedPinName(InPinName);
32 Перебор — for (TCHAR& Char : SanitizedPinName)
34   Если (FCString::Strchr(INVALID_NAME_CHARACTERS, Char) != nullptr)
36     Записывает в Char значение '_'
39 Возвращает SanitizedPinName
```

<a id="sym-1062942"></a>

## FMovieSceneDirectorBlueprintUtils::CreateEndpoint

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintUtils.cpp, строка 42 · function

```
UK2Node * FMovieSceneDirectorBlueprintUtils::CreateEndpoint(UBlueprint * Blueprint,const FMovieSceneDirectorBlueprintEndpointDefinition & EndpointDefinition)
```

AST · строки 42–53

```
44 Выбор ветви — switch (EndpointDefinition.EndpointType)
46   Ветка EMovieSceneDirectorBlueprintEndpointType::Event
47     Возвращает CreateEventEndpoint(Blueprint, EndpointDefinition)
48   Ветка EMovieSceneDirectorBlueprintEndpointType::Function
49     Возвращает CreateFunctionEndpoint(Blueprint, EndpointDefinition)
50   Ветка default
51     Возвращает nullptr
```

<a id="sym-1062943"></a>

## FMovieSceneDirectorBlueprintUtils::CreateEventEndpoint

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintUtils.cpp, строка 55 · function

```
UK2Node_CustomEvent * FMovieSceneDirectorBlueprintUtils::CreateEventEndpoint(UBlueprint * Blueprint,const FMovieSceneDirectorBlueprintEndpointDefinition & EndpointDefinition)
```

AST · строки 55–92

```
58 Объявляет — UEdGraph* SequenceEventGraph = FindOrCreateEventGraph(Blueprint, EndpointDefinition.GraphName);
59 Объявляет — UK2Node_CustomEvent* CustomEventNode = NewObject<UK2Node_CustomEvent>(SequenceEventGraph);
61 Объявляет — FString EndpointName = FMovieSceneDirectorBlueprintEndpointParameter::SanitizePinName(EndpointDefinition.EndpointName);
62 Вызывает check(EndpointName.Len() != 0)
63 Записывает в CustomEventNode->CustomFunctionName значение FBlueprintEditorUtils::FindUniqueKismetName(Blueprint, EndpointName)
66 Записывает в CustomEventNode->bIsEditable значение true
69 Вызывает CustomEventNode->CreateNewGuid()
70 Вызывает CustomEventNode->PostPlacedNewNode()
71 Вызывает CustomEventNode->AllocateDefaultPins()
73 Объявляет — const FVector2D NewPosition = SequenceEventGraph->GetGoodPlaceForNewNode();
74 Записывает в CustomEventNode->NodePosX значение NewPosition.X
75 Записывает в CustomEventNode->NodePosY значение NewPosition.Y
78 Перебор — for (const FMovieSceneDirectorBlueprintEndpointParameter& ExtraPin : EndpointDefinition.ExtraPins)
80   Объявляет — FEdGraphPinType PinType;
81   Записывает в PinType.PinCategory значение ExtraPin.PinTypeCategory
82   Записывает в PinType.PinSubCategoryObject значение ExtraPin.PinTypeClass
83   Объявляет — FString PinName = FMovieSceneDirectorBlueprintEndpointParameter::SanitizePinName(ExtraPin.PinName);
84   Вызывает CustomEventNode->CreateUserDefinedPin(FName(PinName), PinType, ExtraPin.PinDirection)
87 Вызывает SequenceEventGraph->AddNode(CustomEventNode, false, false)
89 Вызывает FBlueprintEditorUtils::ValidateBlueprintChildVariables(Blueprint, CustomEventNode->CustomFunctionName)
90 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
91 Возвращает CustomEventNode
```

<a id="sym-1062944"></a>

## FMovieSceneDirectorBlueprintUtils::CreateFunctionEndpoint

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintUtils.cpp, строка 94 · function

```
UK2Node_FunctionEntry * FMovieSceneDirectorBlueprintUtils::CreateFunctionEndpoint(UBlueprint * Blueprint,const FMovieSceneDirectorBlueprintEndpointDefinition & EndpointDefinition)
```

AST · строки 94–122

```
97 Объявляет — FString EndpointName = FMovieSceneDirectorBlueprintEndpointParameter::SanitizePinName(EndpointDefinition.EndpointName);
98 Вызывает check(EndpointName.Len() != 0)
99 Объявляет — FName FuncGraphName = FBlueprintEditorUtils::FindUniqueKismetName(Blueprint, EndpointName);
100 Объявляет — UEdGraph* FuncGraph = FBlueprintEditorUtils::CreateNewGraph(Blueprint, FuncGraphName, UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass());
101 Объявляет — const bool bIsUserCreated = true;
102 Вызывает FBlueprintEditorUtils::AddFunctionGraph<UFunction>(Blueprint, FuncGraph, bIsUserCreated, EndpointDefinition.EndpointSignature)
105 Объявляет — TArray<UK2Node_FunctionEntry*> EntryNodes;
106 Вызывает FuncGraph->GetNodesOfClass(EntryNodes)
107 Вызывает check(EntryNodes.Num() == 1)
110 Перебор — for (const FMovieSceneDirectorBlueprintEndpointParameter& ExtraPin : EndpointDefinition.ExtraPins)
112   Объявляет — FEdGraphPinType PinType;
113   Записывает в PinType.PinCategory значение ExtraPin.PinTypeCategory
114   Записывает в PinType.PinSubCategoryObject значение ExtraPin.PinTypeClass
115   Объявляет — FString PinName = FMovieSceneDirectorBlueprintEndpointParameter::SanitizePinName(ExtraPin.PinName);
116   Вызывает EntryNodes[0]->CreateUserDefinedPin(FName(PinName), PinType, ExtraPin.PinDirection)
119 Вызывает FBlueprintEditorUtils::ValidateBlueprintChildVariables(Blueprint, EntryNodes[0]->CustomGeneratedFunctionName)
120 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(Blueprint)
121 Возвращает EntryNodes[0]
```

<a id="sym-1062945"></a>

## FMovieSceneDirectorBlueprintUtils::FindOrCreateEventGraph

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintUtils.cpp, строка 124 · function

```
UEdGraph * FMovieSceneDirectorBlueprintUtils::FindOrCreateEventGraph(UBlueprint * Blueprint,const FString & GraphName)
```

AST · строки 124–135

```
126 Объявляет — UEdGraph* SequenceEventGraph = FindObject<UEdGraph>(Blueprint, *GraphName);
127 Если (!SequenceEventGraph)
129   Записывает в SequenceEventGraph значение FBlueprintEditorUtils::CreateNewGraph(Blueprint, FName(GraphName), UEdGraph::StaticClass(), UEdGraphSchema_K2::StaticClass())
131   Записывает в SequenceEventGraph->GraphGuid значение FGuid::NewGuid()
132   Вызывает Blueprint->UbergraphPages.Add(SequenceEventGraph)
134 Возвращает SequenceEventGraph
```

<a id="sym-1062946"></a>

## FMovieSceneDirectorBlueprintUtils::GenerateEntryPoint

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintUtils.cpp, строка 137 · function

```
FMovieSceneDirectorBlueprintEntrypointResult FMovieSceneDirectorBlueprintUtils::GenerateEntryPoint(const FMovieSceneDirectorBlueprintEndpointCall & EndpointCall,FKismetCompilerContext * Compiler)
```

AST · строки 137–366

```
139 Вызывает check(Compiler && EndpointCall.Endpoint)
141 Объявляет — UEdGraphNode* Endpoint = EndpointCall.Endpoint;
142 Объявляет — UBlueprint* Blueprint = Compiler->Blueprint;
144 Объявляет — UFunction* EndpointFunction = nullptr;
148 Если (UK2Node_Event* Event = Cast<UK2Node_Event>(Endpoint))
150   Записывает в EndpointFunction значение Blueprint->SkeletonGeneratedClass ? Blueprint->SkeletonGeneratedClass->FindFunctionByName(Event->GetFunctionName()) : nullptr
152 Иначе
152   Если (UK2Node_FunctionEntry* EndpointEntry = Cast<UK2Node_FunctionEntry>(Endpoint))
154     Записывает в EndpointFunction значение EndpointEntry->FindSignatureFunction()
156   Иначе
158     Вызывает Compiler->MessageLog.Error(*LOCTEXT("InvalidEndpoint_Error", "Sequencer event is bound to an invalid endpoint node @@").ToString(), Endpoint)
162 Если (EndpointFunction == nullptr)
164   Возвращает FMovieSceneDirectorBlueprintEntrypointResult()
168 Объявляет — static FString DefaultEventEntryName = TEXT("SequenceEvent__ENTRYPOINT");
169 Объявляет — UEdGraph* EntryPointGraph = Compiler->SpawnIntermediateFunctionGraph(DefaultEventEntryName + Blueprint->GetName());
170 Вызывает check(EntryPointGraph->Nodes.Num() == 1)
172 Объявляет — const UEdGraphSchema* Schema = EntryPointGraph->GetSchema();
173 Объявляет — UK2Node_FunctionEntry* FunctionEntry = CastChecked<UK2Node_FunctionEntry>(EntryPointGraph->Nodes[0]);
175 Объявляет — FMovieSceneDirectorBlueprintEntrypointResult Result;
176 Записывает в Result.Entrypoint значение FunctionEntry
177 Записывает в Result.CompiledFunctionName значение FunctionEntry->GetGraph()->GetFName()
182 Объявляет — int32 ExtraFunctionFlags = ( FUNC_BlueprintEvent | FUNC_Public );
183 Вызывает FunctionEntry->AddExtraFlags(ExtraFunctionFlags)
184 Записывает в FunctionEntry->bIsEditable значение false
185 Записывает в FunctionEntry->MetaData.Category значение LOCTEXT("DefaultCategory", "Sequencer Event Endpoints")
186 Записывает в FunctionEntry->MetaData.bCallInEditor значение EndpointFunction->GetBoolMetaData(FBlueprintMetadata::MD_CallInEditor)
191 Объявляет — UK2Node_CallFunction* CallFunctionNode = NewObject<UK2Node_CallFunction>(EntryPointGraph);
193 Вызывает CallFunctionNode->CreateNewGuid()
194 Вызывает CallFunctionNode->PostPlacedNewNode()
196 Вызывает CallFunctionNode->FunctionReference.SetSelfMember(EndpointFunction->GetFName())
198 Вызывает CallFunctionNode->ReconstructNode()
200 Записывает в CallFunctionNode->NodePosX значение FunctionEntry->NodePosX + 400.f
201 Записывает в CallFunctionNode->NodePosY значение FunctionEntry->NodePosY - 16.f
203 Вызывает EntryPointGraph->AddNode(CallFunctionNode, false, false)
208 Объявляет — UK2Node_FunctionResult* ResultNode = nullptr;
209 Если (FProperty* ReturnParam = EndpointFunction->GetReturnProperty())
211   Записывает в ResultNode значение NewObject<UK2Node_FunctionResult>(EntryPointGraph)
213   Вызывает ResultNode->CreateNewGuid()
214   Вызывает ResultNode->PostPlacedNewNode()
216   Вызывает ResultNode->FunctionReference.SetSelfMember(EndpointFunction->GetFName())
218   Вызывает ResultNode->ReconstructNode()
220   Записывает в ResultNode->NodePosX значение CallFunctionNode->NodePosX + 400.f
221   Записывает в ResultNode->NodePosY значение CallFunctionNode->NodePosY - 16.f
223   Вызывает EntryPointGraph->AddNode(ResultNode, false, false)
228 Перебор — for (const FName& ExposedPinName : EndpointCall.ExposedPinNames)
230   Объявляет — UEdGraphPin* ExposedPin = CallFunctionNode->FindPin(ExposedPinName, EGPD_Input);
231   Если (ExposedPin)
233     Объявляет — UEdGraphPin* BoundParamPinInput = FunctionEntry->CreateUserDefinedPin(ExposedPin->PinName, ExposedPin->PinType, EGPD_Output, true);
234     Если (BoundParamPinInput)
236       Вызывает BoundParamPinInput->MakeLinkTo(ExposedPin)
246 Объявляет — UEdGraphPin* ThenPin = FunctionEntry->FindPin(UEdGraphSchema_K2::PN_Then, EGPD_Output);
247 Объявляет — UEdGraphPin* ExecPin = CallFunctionNode->FindPin(UEdGraphSchema_K2::PN_Execute, EGPD_Input);
249 Если (ensure(ThenPin && ExecPin))
251   Вызывает ThenPin->MakeLinkTo(ExecPin)
254 Если (ResultNode)
256   Объявляет — UEdGraphPin* CallResultPin = CallFunctionNode->FindPin(UEdGraphSchema_K2::PN_ReturnValue, EGPD_Output);
257   Объявляет — UEdGraphPin* OutputResultPin = ResultNode->FindPin(UEdGraphSchema_K2::PN_ReturnValue, EGPD_Input);
259   Если (ensure(CallResultPin && OutputResultPin))
261     Вызывает CallResultPin->MakeLinkTo(OutputResultPin)
264   Записывает в ThenPin значение CallFunctionNode->FindPin(UEdGraphSchema_K2::PN_Then, EGPD_Output)
265   Записывает в ExecPin значение ResultNode->FindPin(UEdGraphSchema_K2::PN_Execute, EGPD_Input)
267   Если (ensure(ThenPin && ExecPin))
269     Вызывает ThenPin->MakeLinkTo(ExecPin)
277 Объявляет — TArray<FName, TInlineAllocator<8>> ValidPinNames;
280 Цикл — for (int32 PinIndex = 0; PinIndex < CallFunctionNode->Pins.Num(); ++PinIndex)
283   Объявляет — UEdGraphPin* Pin = CallFunctionNode->Pins[PinIndex];
284   Если (Pin->Direction != EGPD_Input || Pin->PinName == UEdGraphSchema_K2::PN_Execute || Pin->PinName == UEdGraphSchema_K2::PN_Self || Pin->LinkedTo.Num() != 0)
286     Переходит к следующей итерации — continue;
289   Объявляет — UClass* PinObjectType = Cast<UClass>(Pin->PinType.PinSubCategoryObject.Get());
290   Объявляет — const bool bIsArrayPin = Pin->PinType.IsArray();
291   Объявляет — const bool bIsRawActorPin = Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Object && PinObjectType && PinObjectType->IsChildOf(AActor::StaticClass());
293   Если (!ensureMsgf(!bIsArrayPin, TEXT("Array parameters aren't supported")))
295     Переходит к следующей итерации — continue;
298   Объявляет — const FMovieSceneDirectorBlueprintVariableValue* PayloadVariable = EndpointCall.PayloadVariables.Find(Pin->PinName);
299   Если (!PayloadVariable)
301     Переходит к следующей итерации — continue;
304   Объявляет — bool bSuccess = false;
305   Если (bIsRawActorPin)
307     Записывает в bSuccess значение GenerateEntryPointRawActorParameter(Compiler, EntryPointGraph, Endpoint, CallFunctionNode, Pin, *PayloadVariable)
309   Иначе
311     Объявляет — bool bMarkAsModified = false;
312     Если (PayloadVariable->ObjectValue.IsValid())
314       Если (UObject* ResolvedObject = PayloadVariable->ObjectValue.ResolveObject())
316         Вызывает Schema->TrySetDefaultObject(*Pin, ResolvedObject, bMarkAsModified)
318       Иначе
320         Вызывает Schema->TrySetDefaultValue(*Pin, PayloadVariable->ObjectValue.ToString(), bMarkAsModified)
323     Иначе
323       Если (!PayloadVariable->Value.IsEmpty())
325         Вызывает Schema->TrySetDefaultValue(*Pin, PayloadVariable->Value, bMarkAsModified)
327     Записывает в bSuccess значение true
330   Если (bSuccess)
332     Вызывает ValidPinNames.Add(Pin->PinName)
337 Если (ValidPinNames.Num() != EndpointCall.PayloadVariables.Num())
339   Объявляет — const FText ErrorFmt = LOCTEXT("PayloadParameterRemoved", "Stale Sequencer endpoint payload parameter {0} has been removed.");
340   Цикл — for (auto It = EndpointCall.PayloadVariables.CreateConstIterator(); It; ++It)
342     Если (!ValidPinNames.Contains(It->Key))
344       Вызывает Compiler->MessageLog.Note(*FText::Format(ErrorFmt, FText::FromName(It->Key)).ToString())
345       Вызывает Result.StalePayloadVariables.Add(It->Key)
353 Если (EndpointCall.CustomizeEndpointCall.IsBound())
355   Объявляет — FMovieSceneCustomizeDirectorBlueprintEndpointCallParams Params;
356   Записывает в Params.FunctionGraph значение EntryPointGraph
357   Записывает в Params.FunctionEntryNode значение FunctionEntry
358   Записывает в Params.CallFunctionNode значение CallFunctionNode
359   Записывает в Params.FunctionResultNode значение ResultNode
360   Вызывает EndpointCall.CustomizeEndpointCall.Execute(Params)
365 Возвращает Result
```

<a id="sym-1062947"></a>

## FMovieSceneDirectorBlueprintUtils::GenerateEntryPointRawActorParameter

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintUtils.cpp, строка 368 · function

```
bool FMovieSceneDirectorBlueprintUtils::GenerateEntryPointRawActorParameter(FKismetCompilerContext * Compiler,UEdGraph * Graph,UEdGraphNode * Endpoint,UK2Node * OriginNode,UEdGraphPin * DestPin,const FMovieSceneDirectorBlueprintVariableValue & PayloadValue)
```

AST · строки 368–434

```
375 Объявляет — UK2Node_CallFunction* MakeSoftObjectPathNode = Compiler->SpawnIntermediateNode<UK2Node_CallFunction>(OriginNode, Graph);
376 Вызывает MakeSoftObjectPathNode->FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UKismetSystemLibrary, MakeSoftObjectPath), UKismetSystemLibrary::StaticClass())
377 Вызывает MakeSoftObjectPathNode->AllocateDefaultPins()
379 Объявляет — UK2Node_CallFunction* ConvertToSoftObjectRef = Compiler->SpawnIntermediateNode<UK2Node_CallFunction>(OriginNode, Graph);
380 Вызывает ConvertToSoftObjectRef->FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UKismetSystemLibrary, Conv_SoftObjPathToSoftObjRef), UKismetSystemLibrary::StaticClass())
381 Вызывает ConvertToSoftObjectRef->AllocateDefaultPins()
383 Объявляет — UK2Node_CallFunction* ConvertToObjectFunc = Compiler->SpawnIntermediateNode<UK2Node_CallFunction>(OriginNode, Graph);
384 Вызывает ConvertToObjectFunc->FunctionReference.SetExternalMember(GET_FUNCTION_NAME_CHECKED(UKismetSystemLibrary, Conv_SoftObjectReferenceToObject), UKismetSystemLibrary::StaticClass())
385 Вызывает ConvertToObjectFunc->AllocateDefaultPins()
387 Объявляет — UClass* PinObjectType = Cast<UClass>(DestPin->PinType.PinSubCategoryObject.Get());
389 Объявляет — UK2Node_DynamicCast* CastNode = Compiler->SpawnIntermediateNode<UK2Node_DynamicCast>(OriginNode, Graph);
390 Вызывает CastNode->SetPurity(true)
391 Записывает в CastNode->TargetType значение PinObjectType
392 Вызывает CastNode->AllocateDefaultPins()
394 Объявляет — UEdGraphPin* PathInput = MakeSoftObjectPathNode->FindPin(FName("PathString"));
395 Объявляет — UEdGraphPin* PathOutput = MakeSoftObjectPathNode->GetReturnValuePin();
396 Объявляет — UEdGraphPin* SoftRefInput = ConvertToSoftObjectRef->FindPin(FName("SoftObjectPath"));
397 Объявляет — UEdGraphPin* SoftRefOutput = ConvertToSoftObjectRef->GetReturnValuePin();
398 Объявляет — UEdGraphPin* ConvertInput = ConvertToObjectFunc->FindPin(FName("SoftObject"));
399 Объявляет — UEdGraphPin* ConvertOutput = ConvertToObjectFunc->GetReturnValuePin();
400 Объявляет — UEdGraphPin* CastInput = CastNode->GetCastSourcePin();
401 Объявляет — UEdGraphPin* CastOutput = CastNode->GetCastResultPin();
403 Если (!PathInput || !PathOutput || !SoftRefInput || !SoftRefOutput || !ConvertInput || !ConvertOutput || !CastInput || !CastOutput)
405   Вызывает Compiler->MessageLog.Error(*LOCTEXT("ActorFacadeError", "GenerateEntryPoint: Failed to generate soft-ptr facade for AActor payload property property @@. @@").ToString(), *DestPin->PinName.ToString(), Endpoint)
406   Возвращает false
409 Объявляет — const UEdGraphSchema* Schema = Graph->GetSchema();
412 Объявляет — const bool bMarkAsModified = false;
413 Если (PayloadValue.ObjectValue.IsValid())
415   Вызывает Schema->TrySetDefaultValue(*PathInput, PayloadValue.ObjectValue.ToString(), bMarkAsModified)
417 Иначе
417   Если (!PayloadValue.Value.IsEmpty())
419     Вызывает Schema->TrySetDefaultValue(*PathInput, PayloadValue.Value, bMarkAsModified)
422 Объявляет — bool bSuccess = true;
423 Обновляет bSuccess операцией &= с Schema->TryCreateConnection(PathOutput, SoftRefInput)
424 Обновляет bSuccess операцией &= с Schema->TryCreateConnection(SoftRefOutput, ConvertInput)
425 Обновляет bSuccess операцией &= с Schema->TryCreateConnection(ConvertOutput, CastInput)
426 Обновляет bSuccess операцией &= с Schema->TryCreateConnection(CastOutput, DestPin)
428 Если (!bSuccess)
430   Вызывает Compiler->MessageLog.Error(*LOCTEXT("ActorFacadeConnectionError", "GenerateEntryPoint: Failed to connect nodes for soft-ptr facade in AActor payload property @@. @@").ToString(), *DestPin->PinName.ToString(), Endpoint)
433 Возвращает bSuccess
```

<a id="sym-1062948"></a>

## FMovieSceneDirectorBlueprintUtils::FindCallTargetPin

Source/Editor/MovieSceneTools/Private/MovieSceneDirectorBlueprintUtils.cpp, строка 436 · function

```
UEdGraphPin * FMovieSceneDirectorBlueprintUtils::FindCallTargetPin(UK2Node * InEndpoint,UClass * CallTargetClass)
```

AST · строки 436–452

```
438 Если (!CallTargetClass)
440   Возвращает nullptr
443 Перебор — for (UEdGraphPin* Pin : InEndpoint->Pins)
445   Если (Pin->Direction == EGPD_Output && Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Object && Pin->PinType.PinSubCategoryObject == CallTargetClass)
447     Возвращает Pin
451 Возвращает nullptr
```

<a id="sym-1062949"></a>

## UMovieSceneDynamicBindingBlueprintExtension::BindTo

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingBlueprintExtension.cpp, строка 30 · function

```
void UMovieSceneDynamicBindingBlueprintExtension::BindTo(TWeakObjectPtr<UMovieSceneSequence> InMovieSceneSequence)
```

Передаёт управление WeakMovieSceneSequences.AddUnique с аргументами InMovieSceneSequence. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает WeakMovieSceneSequences.AddUnique(InMovieSceneSequence)
```

<a id="sym-1062950"></a>

## UMovieSceneDynamicBindingBlueprintExtension::Serialize

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingBlueprintExtension.cpp, строка 35 · function

```
void UMovieSceneDynamicBindingBlueprintExtension::Serialize(FArchive & Ar)
```

AST · строки 35–47

```
37 Вызывает Super::Serialize(Ar)
39 Если (Ar.IsLoading())
41   Если (WeakMovieSceneSequence_DEPRECATED.IsValid())
43     Вызывает WeakMovieSceneSequences.Add(WeakMovieSceneSequence_DEPRECATED)
44     Вызывает WeakMovieSceneSequence_DEPRECATED.Reset()
```

<a id="sym-1062951"></a>

## UMovieSceneDynamicBindingBlueprintExtension::PostLoad

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingBlueprintExtension.cpp, строка 49 · function

```
void UMovieSceneDynamicBindingBlueprintExtension::PostLoad()
```

AST · строки 49–53

```
51 Вызывает WeakMovieSceneSequences.Remove(nullptr)
52 Вызывает Super::PostLoad()
```

<a id="sym-1062952"></a>

## UMovieSceneDynamicBindingBlueprintExtension::HandlePreloadObjectsForCompilation

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingBlueprintExtension.cpp, строка 55 · function

```
void UMovieSceneDynamicBindingBlueprintExtension::HandlePreloadObjectsForCompilation(UBlueprint * OwningBlueprint)
```

AST · строки 55–68

```
57 Перебор — for (TWeakObjectPtr<UMovieSceneSequence> WeakMovieSceneSequence : WeakMovieSceneSequences)
59   Если (UMovieSceneSequence* MovieSceneSequence = WeakMovieSceneSequence.Get())
61     Вызывает UBlueprint::ForceLoad(MovieSceneSequence)
62     Если (UMovieScene* MovieScene = MovieSceneSequence->GetMovieScene())
64       Вызывает UBlueprint::ForceLoad(MovieScene)
```

<a id="sym-1062953"></a>

## UMovieSceneDynamicBindingBlueprintExtension::HandleGenerateFunctionGraphs

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingBlueprintExtension.cpp, строка 70 · function

```
void UMovieSceneDynamicBindingBlueprintExtension::HandleGenerateFunctionGraphs(FKismetCompilerContext * CompilerContext)
```

AST · строки 70–77

```
72 Перебор — for (TWeakObjectPtr<UMovieSceneSequence> WeakMovieSceneSequence : WeakMovieSceneSequences)
74   Объявляет — UMovieSceneSequence* MovieSceneSequence = WeakMovieSceneSequence.Get();
75   Вызывает HandleGenerateFunctionGraphs(CompilerContext, MovieSceneSequence)
```

<a id="sym-1062954"></a>

## UMovieSceneDynamicBindingBlueprintExtension::HandleGenerateFunctionGraphs

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingBlueprintExtension.cpp, строка 79 · function

```
void UMovieSceneDynamicBindingBlueprintExtension::HandleGenerateFunctionGraphs(FKismetCompilerContext * CompilerContext,UMovieSceneSequence * MovieSceneSequence)
```

AST · строки 79–173

```
81 Объявляет — UMovieScene* MovieScene = MovieSceneSequence ? MovieSceneSequence->GetMovieScene() : nullptr;
82 Если (!MovieScene)
84   Завершает вызов без значения
87 Вызывает ensureMsgf(!MovieScene->HasAnyFlags(RF_NeedLoad), TEXT("Attempting to generate entry point functions before a movie scene has been loaded"))
91 Объявляет — auto GenerateFunctionGraphs = [CompilerContext] (const FGuid& ObjectBinding, FMovieSceneDynamicBinding& DynamicBinding) { UEdGraphNode* Endpoint = Cast<UK2Node>(DynamicBinding.WeakEndpoint.Get()); if (Endpoint) { // Set up the endpoint call, with our payload variables. FMovieSceneDirectorBlueprintEndpointCall EndpointCall; EndpointCall.Endpoint = Endpoint; if (!DynamicBinding.ResolveParamsPinName.IsNone()) { EndpointCall.ExposedPinNames.Add(DynamicBinding.ResolveParamsPinName); } for (auto& Pair : DynamicBinding.PayloadVariables) { EndpointCall.PayloadVariables.Add(Pair.Key, FMovieSceneDirectorBlueprintVariableValue{ Pair.Value.ObjectValue, Pair.Value.Value }); } // Create the endpoint call, and clean-up stale payload variables. FMovieSceneDirectorBlueprintEntrypointResult EntrypointResult = FMovieSceneDirectorBlueprintUtils::GenerateEntryPoint(EndpointCall, CompilerContext); DynamicBinding.CompiledFunctionName = EntrypointResult.CompiledFunctionName; EntrypointResult.CleanUpStalePayloadVariables(DynamicBinding.PayloadVariables); } };
116 Вызывает FMovieSceneDynamicBindingUtils::IterateDynamicBindings(MovieScene, GenerateFunctionGraphs)
121 Объявляет — TWeakObjectPtr<UMovieSceneSequence> WeakMovieSceneSequence(MovieSceneSequence);
122 Объявляет — auto OnFunctionListGenerated = [WeakMovieSceneSequence](FKismetCompilerContext* CompilerContext) { UMovieSceneSequence* MovieSceneSequence = WeakMovieSceneSequence.Get(); UMovieScene* MovieScene = MovieSceneSequence ? MovieSceneSequence->GetMovieScene() : nullptr; if (!ensureMsgf(MovieSceneSequence, TEXT("A movie scene was garbage-collected while its director blueprint was being compiled!"))) { return; } UBlueprint* Blueprint = CompilerContext->Blueprint; if (!Blueprint->GeneratedClass) { return; } TArray<FMovieSceneDynamicBinding*> DynamicBindings; FMovieSceneDynamicBindingUtils::GatherDynamicBindings(MovieScene, DynamicBindings); for (FMovieSceneDynamicBinding* DynamicBinding : DynamicBindings) { // Set the pointer to the resolver function to invoke. if (DynamicBinding->CompiledFunctionName != NAME_None) { DynamicBinding->Function = Blueprint->GeneratedClass->FindFunctionByName(DynamicBinding->CompiledFunctionName); } else { DynamicBinding->Function = nullptr; } DynamicBinding->CompiledFunctionName = NAME_None; // Set the pointer to the resolve parameter field, if any. if (DynamicBinding->Function && !DynamicBinding->ResolveParamsPinName.IsNone()) { FProperty* ResolveParamsProp = DynamicBinding->Function->FindPropertyByName(DynamicBinding->ResolveParamsPinName); DynamicBinding->ResolveParamsProperty = ResolveParamsProp; } else { DynamicBinding->ResolveParamsProperty = nullptr; } } if (!Blueprint->bIsRegeneratingOnLoad) { MovieScene->MarkAsChanged(); MovieScene->MarkPackageDirty(); } };
172 Вызывает CompilerContext->OnFunctionListCompiled().AddLambda(OnFunctionListGenerated)
```

<a id="sym-1062955"></a>

## UMovieSceneDynamicBindingBlueprintExtension::HandleGenerateFunctionGraphs::__anond77f48240102

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingBlueprintExtension.cpp, строка 94 · function

```
UMovieSceneDynamicBindingBlueprintExtension::HandleGenerateFunctionGraphs::__anond77f48240102(const FGuid& ObjectBinding, FMovieSceneDynamicBinding& DynamicBinding)
```

Лямбда AST · строки 94–115

```
92 Захват лямбды — [CompilerContext]
95 Объявляет — UEdGraphNode* Endpoint = Cast<UK2Node>(DynamicBinding.WeakEndpoint.Get());
96 Если (Endpoint)
99   Объявляет — FMovieSceneDirectorBlueprintEndpointCall EndpointCall;
100   Записывает в EndpointCall.Endpoint значение Endpoint
101   Если (!DynamicBinding.ResolveParamsPinName.IsNone())
103     Вызывает EndpointCall.ExposedPinNames.Add(DynamicBinding.ResolveParamsPinName)
105   Перебор — for (auto& Pair : DynamicBinding.PayloadVariables)
107     Вызывает EndpointCall.PayloadVariables.Add(Pair.Key, FMovieSceneDirectorBlueprintVariableValue{ Pair.Value.ObjectValue, Pair.Value.Value })
111   Объявляет — FMovieSceneDirectorBlueprintEntrypointResult EntrypointResult = FMovieSceneDirectorBlueprintUtils::GenerateEntryPoint(EndpointCall, CompilerContext);
112   Записывает в DynamicBinding.CompiledFunctionName значение EntrypointResult.CompiledFunctionName
113   Вызывает EntrypointResult.CleanUpStalePayloadVariables(DynamicBinding.PayloadVariables)
```

<a id="sym-1062956"></a>

## UMovieSceneDynamicBindingBlueprintExtension::HandleGenerateFunctionGraphs::__anond77f48240202

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingBlueprintExtension.cpp, строка 123 · function

```
UMovieSceneDynamicBindingBlueprintExtension::HandleGenerateFunctionGraphs::__anond77f48240202(FKismetCompilerContext* CompilerContext)
```

Лямбда AST · строки 123–170

```
122 Захват лямбды — [WeakMovieSceneSequence]
124 Объявляет — UMovieSceneSequence* MovieSceneSequence = WeakMovieSceneSequence.Get();
125 Объявляет — UMovieScene* MovieScene = MovieSceneSequence ? MovieSceneSequence->GetMovieScene() : nullptr;
126 Если (!ensureMsgf(MovieSceneSequence, TEXT("A movie scene was garbage-collected while its director blueprint was being compiled!")))
128   Завершает вызов без значения
131 Объявляет — UBlueprint* Blueprint = CompilerContext->Blueprint;
132 Если (!Blueprint->GeneratedClass)
134   Завершает вызов без значения
137 Объявляет — TArray<FMovieSceneDynamicBinding*> DynamicBindings;
138 Вызывает FMovieSceneDynamicBindingUtils::GatherDynamicBindings(MovieScene, DynamicBindings)
139 Перебор — for (FMovieSceneDynamicBinding* DynamicBinding : DynamicBindings)
142   Если (DynamicBinding->CompiledFunctionName != NAME_None)
144     Записывает в DynamicBinding->Function значение Blueprint->GeneratedClass->FindFunctionByName(DynamicBinding->CompiledFunctionName)
146   Иначе
148     Записывает в DynamicBinding->Function значение nullptr
151   Записывает в DynamicBinding->CompiledFunctionName значение NAME_None
154   Если (DynamicBinding->Function && !DynamicBinding->ResolveParamsPinName.IsNone())
156     Объявляет — FProperty* ResolveParamsProp = DynamicBinding->Function->FindPropertyByName(DynamicBinding->ResolveParamsPinName);
157     Записывает в DynamicBinding->ResolveParamsProperty значение ResolveParamsProp
159   Иначе
161     Записывает в DynamicBinding->ResolveParamsProperty значение nullptr
165 Если (!Blueprint->bIsRegeneratingOnLoad)
167   Вызывает MovieScene->MarkAsChanged()
168   Вызывает MovieScene->MarkPackageDirty()
```

<a id="sym-1062957"></a>

## UMovieSceneDynamicBindingBlueprintExtension::BindTo

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingBlueprintExtension.h, строка 33 · prototype

```
void UMovieSceneDynamicBindingBlueprintExtension::BindTo(TWeakObjectPtr<UMovieSceneSequence> InMovieSceneSequence)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062949)

Комментарий исходника

```
Bind this extension to the given sequence. This may be called multiple times, but the extension
must only be bound to one sequence.
```

<a id="sym-1062958"></a>

## UMovieSceneDynamicBindingBlueprintExtension::Serialize

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingBlueprintExtension.h, строка 37 · prototype

```
void UMovieSceneDynamicBindingBlueprintExtension::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062950)

<a id="sym-1062959"></a>

## UMovieSceneDynamicBindingBlueprintExtension::PostLoad

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingBlueprintExtension.h, строка 38 · prototype

```
void UMovieSceneDynamicBindingBlueprintExtension::PostLoad()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062951)

<a id="sym-1062960"></a>

## UMovieSceneDynamicBindingBlueprintExtension::HandlePreloadObjectsForCompilation

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingBlueprintExtension.h, строка 40 · prototype

```
void UMovieSceneDynamicBindingBlueprintExtension::HandlePreloadObjectsForCompilation(UBlueprint * OwningBlueprint)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062952)

<a id="sym-1062961"></a>

## UMovieSceneDynamicBindingBlueprintExtension::HandleGenerateFunctionGraphs

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingBlueprintExtension.h, строка 41 · prototype

```
void UMovieSceneDynamicBindingBlueprintExtension::HandleGenerateFunctionGraphs(FKismetCompilerContext * CompilerContext)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062953)

<a id="sym-1062962"></a>

## UMovieSceneDynamicBindingBlueprintExtension::HandleGenerateFunctionGraphs

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingBlueprintExtension.h, строка 43 · prototype

```
void UMovieSceneDynamicBindingBlueprintExtension::HandleGenerateFunctionGraphs(FKismetCompilerContext * CompilerContext,UMovieSceneSequence * MovieSceneSequence)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062954)

<a id="sym-1062963"></a>

## FMovieSceneDynamicBindingCustomization::MakeInstance

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingCustomization.cpp, строка 30 · function

```
TSharedRef<IPropertyTypeCustomization> FMovieSceneDynamicBindingCustomization::MakeInstance()
```

AST · строки 30–34

```
32 Объявляет — TSharedRef<FMovieSceneDynamicBindingCustomization> Instance = MakeShared<FMovieSceneDynamicBindingCustomization>();
33 Возвращает Instance
```

<a id="sym-1062964"></a>

## FMovieSceneDynamicBindingCustomization::MakeInstance

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingCustomization.cpp, строка 36 · function

```
TSharedRef<IPropertyTypeCustomization> FMovieSceneDynamicBindingCustomization::MakeInstance(UMovieScene * InMovieScene,FGuid InObjectBinding,int32 InBindingIndex)
```

AST · строки 36–43

```
38 Объявляет — TSharedRef<FMovieSceneDynamicBindingCustomization> Instance = MakeShared<FMovieSceneDynamicBindingCustomization>();
39 Записывает в Instance->EditedMovieScene значение InMovieScene
40 Записывает в Instance->ObjectBinding значение InObjectBinding
41 Записывает в Instance->BindingIndex значение InBindingIndex
42 Возвращает Instance
```

<a id="sym-1062965"></a>

## FMovieSceneDynamicBindingCustomization::CustomizeChildren

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingCustomization.cpp, строка 45 · function

```
void FMovieSceneDynamicBindingCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 45–60

```
47 Вызывает FMovieSceneDirectorBlueprintEndpointCustomization::CustomizeChildren(InPropertyHandle, ChildBuilder, CustomizationUtils)
48 Объявляет — FStringView PropertyPath = InPropertyHandle->GetPropertyPath();
49 Записывает в BindingIndex значение 0
50 Если (PropertyPath.StartsWith(TEXT("Bindings[")))
52   Объявляет — int32 RightBounds;
53   Если (PropertyPath.FindChar(']', RightBounds))
55     Объявляет — FStringView BindingIndexStr = PropertyPath.Mid(9, RightBounds);
57     Записывает в BindingIndex значение FCString::Atoi(BindingIndexStr.GetData())
```

<a id="sym-1062966"></a>

## FMovieSceneDynamicBindingCustomization::GetPayloadVariables

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingCustomization.cpp, строка 62 · function

```
void FMovieSceneDynamicBindingCustomization::GetPayloadVariables(UObject * EditObject,void * RawData,FPayloadVariableMap & OutPayloadVariables) const
```

AST · строки 62–69

```
64 Объявляет — const FMovieSceneDynamicBinding* DynamicBinding = static_cast<FMovieSceneDynamicBinding*>(RawData);
65 Перебор — for (const TPair<FName, FMovieSceneDynamicBindingPayloadVariable>& Pair : DynamicBinding->PayloadVariables)
67   Вызывает OutPayloadVariables.Add(Pair.Key, FMovieSceneDirectorBlueprintVariableValue{ Pair.Value.ObjectValue, Pair.Value.Value })
```

<a id="sym-1062967"></a>

## FMovieSceneDynamicBindingCustomization::SetPayloadVariable

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingCustomization.cpp, строка 71 · function

```
bool FMovieSceneDynamicBindingCustomization::SetPayloadVariable(UObject * EditObject,void * RawData,FName FieldName,const FMovieSceneDirectorBlueprintVariableValue & NewVariableValue)
```

AST · строки 71–99

```
73 Объявляет — UMovieScene* MovieScene = Cast<UMovieScene>(EditObject);
74 Объявляет — FMovieSceneDynamicBinding* DynamicBinding = static_cast<FMovieSceneDynamicBinding*>(RawData);
75 Если (!MovieScene || !DynamicBinding)
77   Возвращает false
80 Вызывает MovieScene->Modify()
82 Если (!NewVariableValue.Value.IsEmpty())
84   Объявляет — FMovieSceneDynamicBindingPayloadVariable* PayloadVariable = DynamicBinding->PayloadVariables.Find(FieldName);
85   Если (!PayloadVariable)
87     Записывает в PayloadVariable значение &DynamicBinding->PayloadVariables.Add(FieldName)
90   Записывает в PayloadVariable->Value значение NewVariableValue.Value
91   Записывает в PayloadVariable->ObjectValue значение NewVariableValue.ObjectValue
93 Иначе
95   Вызывает DynamicBinding->PayloadVariables.Remove(FieldName)
98 Возвращает true
```

<a id="sym-1062968"></a>

## FMovieSceneDynamicBindingCustomization::FindEndpoint

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingCustomization.cpp, строка 101 · function

```
UK2Node * FMovieSceneDynamicBindingCustomization::FindEndpoint(UMovieSceneSequence * Sequence,UBlueprint * Blueprint,UObject * EditObject,void * RawData) const
```

AST · строки 101–109

```
103 Объявляет — FMovieSceneDynamicBinding* DynamicBinding = static_cast<FMovieSceneDynamicBinding*>(RawData);
104 Если (UK2Node* Node = Cast<UK2Node>(DynamicBinding->WeakEndpoint.Get()))
106   Возвращает Node
108 Возвращает nullptr
```

<a id="sym-1062969"></a>

## FMovieSceneDynamicBindingCustomization::GetWellKnownParameterPinNames

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingCustomization.cpp, строка 111 · function

```
void FMovieSceneDynamicBindingCustomization::GetWellKnownParameterPinNames(UObject * EditObject,void * RawData,TArray<FName> & OutWellKnownParameters) const
```

AST · строки 111–115

```
113 Объявляет — FMovieSceneDynamicBinding* DynamicBinding = static_cast<FMovieSceneDynamicBinding*>(RawData);
114 Вызывает OutWellKnownParameters.Add(DynamicBinding->ResolveParamsPinName)
```

<a id="sym-1062970"></a>

## FMovieSceneDynamicBindingCustomization::GetWellKnownParameterCandidates

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingCustomization.cpp, строка 117 · function

```
void FMovieSceneDynamicBindingCustomization::GetWellKnownParameterCandidates(UK2Node * Endpoint,TArray<FWellKnownParameterCandidates> & OutCandidates) const
```

AST · строки 117–140

```
119 Объявляет — FWellKnownParameterCandidates ResolveParamsCandidates;
120 Записывает в ResolveParamsCandidates.Metadata.PickerLabel значение LOCTEXT("ResolveParamsPin_Label", "Pass Resolve Params To")
121 Записывает в ResolveParamsCandidates.Metadata.PickerTooltip значение LOCTEXT("ResolveParamsPin_Tooltip", "Specifies a pin to pass the resolve parameters through when the binding is resolved.")
123 Перебор — for (UEdGraphPin* Pin : Endpoint->Pins)
126   Если (Pin->Direction != EGPD_Output)
128     Переходит к следующей итерации — continue;
132   Если (Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Struct && Pin->PinType.PinSubCategoryObject == FMovieSceneDynamicBindingResolveParams::StaticStruct())
135     Вызывает ResolveParamsCandidates.CandidatePinNames.Add(Pin->GetFName())
139 Вызывает OutCandidates.Add(ResolveParamsCandidates)
```

<a id="sym-1062971"></a>

## FMovieSceneDynamicBindingCustomization::SetWellKnownParameterPinName

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingCustomization.cpp, строка 142 · function

```
bool FMovieSceneDynamicBindingCustomization::SetWellKnownParameterPinName(UObject * EditObject,void * RawData,int32 ParameterIndex,FName BoundPinName)
```

AST · строки 142–152

```
144 Объявляет — FMovieSceneDynamicBinding* DynamicBinding = static_cast<FMovieSceneDynamicBinding*>(RawData);
145 Выбор ветви — switch (ParameterIndex)
147   Ветка 0
148     Записывает в DynamicBinding->ResolveParamsPinName значение BoundPinName
149     Возвращает true
151 Возвращает false
```

<a id="sym-1062972"></a>

## FMovieSceneDynamicBindingCustomization::GenerateEndpointDefinition

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingCustomization.cpp, строка 154 · function

```
FMovieSceneDirectorBlueprintEndpointDefinition FMovieSceneDynamicBindingCustomization::GenerateEndpointDefinition(UMovieSceneSequence * Sequence)
```

AST · строки 154–176

```
156 Объявляет — FMovieSceneDirectorBlueprintEndpointDefinition Definition;
157 Записывает в Definition.EndpointType значение EMovieSceneDirectorBlueprintEndpointType::Function
160 Объявляет — static const FName SampleResolveBindingFuncName("SampleResolveBinding");
161 Объявляет — UClass* EndpointUtilClass = UMovieSceneDynamicBindingEndpointUtil::StaticClass();
162 Записывает в Definition.EndpointSignature значение EndpointUtilClass->FindFunctionByName(SampleResolveBindingFuncName)
163 Вызывает check(Definition.EndpointSignature)
165 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
166 Если (FMovieScenePossessable* Possessable = MovieScene->FindPossessable(ObjectBinding))
168   Записывает в Definition.EndpointName значение Possessable->GetName() + "_DynamicBinding"
169   Если (BindingIndex > 0)
171     Обновляет Definition.EndpointName операцией += с "_" + FString::FromInt(BindingIndex)
175 Возвращает Definition
```

<a id="sym-1062973"></a>

## FMovieSceneDynamicBindingCustomization::OnCreateEndpoint

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingCustomization.cpp, строка 178 · function

```
void FMovieSceneDynamicBindingCustomization::OnCreateEndpoint(UMovieSceneSequence * Sequence,UBlueprint * Blueprint,const TArray<UObject * > EditObjects,const TArray<void * > RawData,const FMovieSceneDirectorBlueprintEndpointDefinition & EndpointDefinition,UK2Node * NewEndpoint)
```

AST · строки 178–202

```
180 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
182 Вызывает MovieScene->Modify()
184 Цикл — for (int32 Index = 0; Index < RawData.Num(); ++Index)
186   Вызывает ensureMsgf( Cast<UMovieScene>(EditObjects[Index]) == MovieScene, TEXT("Editing dynamic binding endpoint for a different sequence"))
190   Объявляет — FMovieSceneDynamicBinding* DynamicBinding = static_cast<FMovieSceneDynamicBinding*>(RawData[Index]);
193   Если (UK2Node_FunctionEntry* CallFunction = Cast<UK2Node_FunctionEntry>(NewEndpoint))
195     Записывает в CallFunction->MetaData.bCallInEditor значение true
198   Вызывает FMovieSceneDynamicBindingUtils::SetEndpoint(MovieScene, DynamicBinding, NewEndpoint)
201 Вызывает FMovieSceneDynamicBindingUtils::EnsureBlueprintExtensionCreated(Sequence, Blueprint)
```

<a id="sym-1062974"></a>

## FMovieSceneDynamicBindingCustomization::OnSetEndpoint

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingCustomization.cpp, строка 204 · function

```
void FMovieSceneDynamicBindingCustomization::OnSetEndpoint(UMovieSceneSequence * Sequence,UBlueprint * Blueprint,const TArray<UObject * > EditObjects,const TArray<void * > RawData,const FMovieSceneDirectorBlueprintEndpointDefinition & EndpointDefinition,UK2Node * NewEndpoint)
```

AST · строки 204–217

```
206 Вызывает check(EditObjects.Num() == RawData.Num())
208 Цикл — for (int32 Index = 0; Index < RawData.Num(); ++Index)
210   Объявляет — UMovieScene* MovieScene = Cast<UMovieScene>(EditObjects[Index]);
211   Объявляет — FMovieSceneDynamicBinding* DynamicBinding = static_cast<FMovieSceneDynamicBinding*>(RawData[Index]);
213   Вызывает FMovieSceneDynamicBindingUtils::SetEndpoint(MovieScene, DynamicBinding, NewEndpoint)
215   Вызывает FMovieSceneDynamicBindingUtils::EnsureBlueprintExtensionCreated(Sequence, Blueprint)
```

<a id="sym-1062975"></a>

## FMovieSceneDynamicBindingCustomization::GetEditObjects

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingCustomization.cpp, строка 219 · function

```
void FMovieSceneDynamicBindingCustomization::GetEditObjects(TArray<UObject * > & OutObjects) const
```

Передаёт управление OutObjects.Add с аргументами EditedMovieScene. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает OutObjects.Add(EditedMovieScene)
```

<a id="sym-1062976"></a>

## FMovieSceneDynamicBindingCustomization::OnCollectQuickBindActions

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingCustomization.cpp, строка 224 · function

```
void FMovieSceneDynamicBindingCustomization::OnCollectQuickBindActions(UBlueprint * Blueprint,FBlueprintActionMenuBuilder & MenuBuilder)
```

Передаёт управление CollectResolverLibraryBindActions с аргументами Blueprint, MenuBuilder, false. Сам вызов записан как отдельная инструкция.

AST · строки 224–227

```
226 Вызывает CollectResolverLibraryBindActions(Blueprint, MenuBuilder, false)
```

<a id="sym-1062977"></a>

## FMovieSceneDynamicBindingCustomization::CollectResolverLibraryBindActions

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingCustomization.cpp, строка 229 · function

```
void FMovieSceneDynamicBindingCustomization::CollectResolverLibraryBindActions(UBlueprint * Blueprint,FBlueprintActionMenuBuilder & MenuBuilder,bool bIsRebinding)
```

AST · строки 229–271

```
233 Если (bIsRebinding)
235   Завершает вызов без значения
240 Объявляет — FBlueprintActionFilter MenuFilter(FBlueprintActionFilter::BPFILTER_RejectGlobalFields | FBlueprintActionFilter::BPFILTER_RejectPermittedSubClasses);
241 Вызывает MenuFilter.PermittedNodeTypes.Add(UK2Node_CallFunction::StaticClass())
242 Вызывает MenuFilter.Context.Blueprints.Add(Blueprint)
249 Объявляет — const static FName SequencerBindingResolverLibraryMeta("SequencerBindingResolverLibrary");
250 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
252   Объявляет — UClass* CurrentClass = *ClassIt;
253   Если (CurrentClass->HasMetaData(SequencerBindingResolverLibraryMeta))
255     Вызывает FBlueprintActionFilter::Add(MenuFilter.TargetClasses, CurrentClass)
259 Объявляет — auto RejectAnyIncompatibleReturnValues = [](const FBlueprintActionFilter& Filter, FBlueprintActionInfo& BlueprintAction) { const UFunction* Function = BlueprintAction.GetAssociatedFunction(); const FStructProperty* FunctionReturnProperty = CastField<FStructProperty>(Function->GetReturnProperty()); return FunctionReturnProperty == nullptr || FunctionReturnProperty->Struct != FMovieSceneDynamicBindingResolveResult::StaticStruct(); };
268 Вызывает MenuFilter.AddRejectionTest(FBlueprintActionFilter::FRejectionTestDelegate::CreateLambda(RejectAnyIncompatibleReturnValues))
270 Вызывает MenuBuilder.AddMenuSection(MenuFilter, LOCTEXT("DynamicBindingCustomization", "Resolver Library"), 0)
```

<a id="sym-1062978"></a>

## FMovieSceneDynamicBindingCustomization::CollectResolverLibraryBindActions::__anon4777fa0b0102

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingCustomization.cpp, строка 260 · function

```
FMovieSceneDynamicBindingCustomization::CollectResolverLibraryBindActions::__anon4777fa0b0102(const FBlueprintActionFilter& Filter, FBlueprintActionInfo& BlueprintAction)
```

Лямбда AST · строки 260–266

```
259 Захват лямбды — []
261 Объявляет — const UFunction* Function = BlueprintAction.GetAssociatedFunction();
262 Объявляет — const FStructProperty* FunctionReturnProperty = CastField<FStructProperty>(Function->GetReturnProperty());
263 Возвращает FunctionReturnProperty == nullptr || FunctionReturnProperty->Struct != FMovieSceneDynamicBindingResolveResult::StaticStruct()
```

<a id="sym-1062979"></a>

## FMovieSceneDynamicBindingUtils::SetEndpoint

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingUtils.cpp, строка 12 · function

```
void FMovieSceneDynamicBindingUtils::SetEndpoint(UMovieScene * MovieScene,FMovieSceneDynamicBinding * DynamicBinding,UK2Node * NewEndpoint)
```

AST · строки 12–33

```
14 Объявляет — UK2Node* ExistingEndpoint = CastChecked<UK2Node>(DynamicBinding->WeakEndpoint.Get(), ECastCheckedType::NullAllowed);
15 Если (ExistingEndpoint)
17   Вызывает ExistingEndpoint->OnUserDefinedPinRenamed().RemoveAll(MovieScene)
20 Если (NewEndpoint)
22   Вызывает checkf( NewEndpoint->IsA<UK2Node_FunctionEntry>(), TEXT("Only functions are supported as dynamic binding endpoints"))
26   Вызывает NewEndpoint->OnUserDefinedPinRenamed().AddUObject(MovieScene, &UMovieScene::OnDynamicBindingUserDefinedPinRenamed)
27   Записывает в DynamicBinding->WeakEndpoint значение NewEndpoint
29 Иначе
31   Записывает в DynamicBinding->WeakEndpoint значение nullptr
```

<a id="sym-1062980"></a>

## FMovieSceneDynamicBindingUtils::EnsureBlueprintExtensionCreated

Source/Editor/MovieSceneTools/Private/MovieSceneDynamicBindingUtils.cpp, строка 35 · function

```
void FMovieSceneDynamicBindingUtils::EnsureBlueprintExtensionCreated(UMovieSceneSequence * MovieSceneSequence,UBlueprint * Blueprint)
```

AST · строки 35–57

```
37 Если (!Blueprint)
39   Завершает вызов без значения
42 Вызывает check(MovieSceneSequence)
44 Перебор — for (const TObjectPtr<UBlueprintExtension>& Extension : Blueprint->GetExtensions())
46   Объявляет — UMovieSceneDynamicBindingBlueprintExtension* DynamidBindingExtension = Cast<UMovieSceneDynamicBindingBlueprintExtension>(Extension);
47   Если (DynamidBindingExtension)
49     Вызывает DynamidBindingExtension->BindTo(MovieSceneSequence)
50     Завершает вызов без значения
54 Объявляет — UMovieSceneDynamicBindingBlueprintExtension* DynamidBindingExtension = NewObject<UMovieSceneDynamicBindingBlueprintExtension>(Blueprint);
55 Вызывает DynamidBindingExtension->BindTo(MovieSceneSequence)
56 Вызывает Blueprint->AddExtension(DynamidBindingExtension)
```

<a id="sym-1062981"></a>

## UMovieSceneEventBlueprintExtension::PostLoad

Source/Editor/MovieSceneTools/Private/MovieSceneEventBlueprintExtension.cpp, строка 26 · function

```
void UMovieSceneEventBlueprintExtension::PostLoad()
```

AST · строки 26–30

```
28 Вызывает EventSections.Remove(nullptr)
29 Вызывает Super::PostLoad()
```

<a id="sym-1062982"></a>

## UMovieSceneEventBlueprintExtension::HandlePreloadObjectsForCompilation

Source/Editor/MovieSceneTools/Private/MovieSceneEventBlueprintExtension.cpp, строка 32 · function

```
void UMovieSceneEventBlueprintExtension::HandlePreloadObjectsForCompilation(UBlueprint * OwningBlueprint)
```

AST · строки 32–41

```
34 Перебор — for (TWeakObjectPtr<UMovieSceneEventSectionBase> WeakEventSection : EventSections)
36   Если (UMovieSceneEventSectionBase* EventSection = WeakEventSection.Get())
38     Вызывает UBlueprint::ForceLoad(EventSection)
```

<a id="sym-1062983"></a>

## UMovieSceneEventBlueprintExtension::HandleGenerateFunctionGraphs

Source/Editor/MovieSceneTools/Private/MovieSceneEventBlueprintExtension.cpp, строка 43 · function

```
void UMovieSceneEventBlueprintExtension::HandleGenerateFunctionGraphs(FKismetCompilerContext * CompilerContext)
```

AST · строки 43–93

```
45 Перебор — for (TWeakObjectPtr<UMovieSceneEventSectionBase> WeakEventSection : EventSections)
47   Объявляет — UMovieSceneEventSectionBase* EventSection = WeakEventSection.Get();
48   Если (!EventSection)
50     Переходит к следующей итерации — continue;
53   Вызывает ensureMsgf(!EventSection->HasAnyFlags(RF_NeedLoad), TEXT("Attempting to generate entry point functions before an event section has been loaded"))
55   Вызывает EventSection->AttemptUpgrade()
57   Перебор — for (FMovieSceneEvent& EntryPoint : EventSection->GetAllEntryPoints())
59     Объявляет — UEdGraphNode* Endpoint = FMovieSceneEventUtils::FindEndpoint(&EntryPoint, EventSection, CompilerContext->Blueprint);
60     Если (Endpoint)
62       Объявляет — UK2Node_FunctionEntry* FunctionEntry = FMovieSceneEventUtils::GenerateEntryPoint(&EntryPoint, CompilerContext, Endpoint);
63       Если (FunctionEntry)
65         Записывает в EntryPoint.CompiledFunctionName значение FunctionEntry->GetGraph()->GetFName()
67       Иначе
69         Записывает в EntryPoint.CompiledFunctionName значение NAME_None
75   Объявляет — auto OnFunctionListGenerated = [WeakEventSection = MakeWeakObjectPtr(EventSection)](FKismetCompilerContext* CompilerContext) { UMovieSceneEventSectionBase* PinnedSection = WeakEventSection.Get(); if (ensureMsgf(PinnedSection, TEXT("Event section has been collected during blueprint compilation."))) { PinnedSection->OnPostCompile(CompilerContext->Blueprint); } };
84   Вызывает CompilerContext->OnFunctionListCompiled().AddLambda(OnFunctionListGenerated)
88 Если (!GIsTransacting)
```

<a id="sym-1062984"></a>

## UMovieSceneEventBlueprintExtension::HandleGenerateFunctionGraphs::__anonf0a7d4660102

Source/Editor/MovieSceneTools/Private/MovieSceneEventBlueprintExtension.cpp, строка 76 · function

```
UMovieSceneEventBlueprintExtension::HandleGenerateFunctionGraphs::__anonf0a7d4660102(FKismetCompilerContext* CompilerContext)
```

Лямбда AST · строки 76–82

```
75 Захват лямбды — [WeakEventSection = MakeWeakObjectPtr(EventSection)]
77 Объявляет — UMovieSceneEventSectionBase* PinnedSection = WeakEventSection.Get();
78 Если (ensureMsgf(PinnedSection, TEXT("Event section has been collected during blueprint compilation.")))
80   Вызывает PinnedSection->OnPostCompile(CompilerContext->Blueprint)
```

<a id="sym-1062985"></a>

## UMovieSceneEventBlueprintExtension::Add

Source/Editor/MovieSceneTools/Private/MovieSceneEventBlueprintExtension.h, строка 25 · function

```
void UMovieSceneEventBlueprintExtension::Add(TWeakObjectPtr<UMovieSceneEventSectionBase> EventSection)
```

Передаёт управление EventSections.AddUnique с аргументами EventSection. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает EventSections.AddUnique(EventSection)
```

<a id="sym-1062986"></a>

## UMovieSceneEventBlueprintExtension::PostLoad

Source/Editor/MovieSceneTools/Private/MovieSceneEventBlueprintExtension.h, строка 32 · prototype

```
void UMovieSceneEventBlueprintExtension::PostLoad()
```

[Разбор связанной реализации](symbols-1063.md#sym-1062981)

<a id="sym-1062987"></a>

## UMovieSceneEventBlueprintExtension::HandlePreloadObjectsForCompilation

Source/Editor/MovieSceneTools/Private/MovieSceneEventBlueprintExtension.h, строка 33 · prototype

```
void UMovieSceneEventBlueprintExtension::HandlePreloadObjectsForCompilation(UBlueprint * OwningBlueprint)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062982)

<a id="sym-1062988"></a>

## UMovieSceneEventBlueprintExtension::HandleGenerateFunctionGraphs

Source/Editor/MovieSceneTools/Private/MovieSceneEventBlueprintExtension.h, строка 34 · prototype

```
void UMovieSceneEventBlueprintExtension::HandleGenerateFunctionGraphs(FKismetCompilerContext * CompilerContext)
```

[Разбор связанной реализации](symbols-1063.md#sym-1062983)

<a id="sym-1062989"></a>

## FMovieSceneEventCustomization::MakeInstance

Source/Editor/MovieSceneTools/Private/MovieSceneEventCustomization.cpp, строка 24 · function

```
TSharedRef<IPropertyTypeCustomization> FMovieSceneEventCustomization::MakeInstance()
```

AST · строки 24–27

```
26 Возвращает MakeShared<FMovieSceneEventCustomization>()
```

<a id="sym-1062990"></a>

## FMovieSceneEventCustomization::MakeInstance

Source/Editor/MovieSceneTools/Private/MovieSceneEventCustomization.cpp, строка 29 · function

```
TSharedRef<IPropertyTypeCustomization> FMovieSceneEventCustomization::MakeInstance(UMovieSceneSection * InSection)
```

AST · строки 29–34

```
31 Объявляет — TSharedRef<FMovieSceneEventCustomization> Custo = MakeShared<FMovieSceneEventCustomization>();
32 Записывает в Custo->WeakExternalSection значение InSection
33 Возвращает Custo
```

<a id="sym-1062991"></a>

## FMovieSceneEventCustomization::GetEditObjects

Source/Editor/MovieSceneTools/Private/MovieSceneEventCustomization.cpp, строка 36 · function

```
void FMovieSceneEventCustomization::GetEditObjects(TArray<UObject * > & OutObjects) const
```

AST · строки 36–47

```
38 Объявляет — UMovieSceneEventSectionBase* ExternalSection = Cast<UMovieSceneEventSectionBase>(WeakExternalSection.Get());
39 Если (ExternalSection)
41   Вызывает OutObjects.Add(ExternalSection)
43 Иначе
45   Вызывает GetPropertyHandle()->GetOuterObjects(OutObjects)
```

<a id="sym-1062992"></a>

## FMovieSceneEventCustomization::GetPayloadVariables

Source/Editor/MovieSceneTools/Private/MovieSceneEventCustomization.cpp, строка 49 · function

```
void FMovieSceneEventCustomization::GetPayloadVariables(UObject * EditObject,void * RawData,FPayloadVariableMap & OutPayloadVariables) const
```

AST · строки 49–56

```
51 Объявляет — const FMovieSceneEvent* EntryPoint = static_cast<FMovieSceneEvent*>(RawData);
52 Перебор — for (const TPair<FName, FMovieSceneEventPayloadVariable>& Pair : EntryPoint->PayloadVariables)
54   Вызывает OutPayloadVariables.Add(Pair.Key, FMovieSceneDirectorBlueprintVariableValue{ Pair.Value.ObjectValue, Pair.Value.Value })
```

<a id="sym-1062993"></a>

## FMovieSceneEventCustomization::SetPayloadVariable

Source/Editor/MovieSceneTools/Private/MovieSceneEventCustomization.cpp, строка 58 · function

```
bool FMovieSceneEventCustomization::SetPayloadVariable(UObject * EditObject,void * RawData,FName FieldName,const FMovieSceneDirectorBlueprintVariableValue & NewVariableValue)
```

AST · строки 58–78

```
60 Объявляет — UMovieSceneEventSectionBase* EventSection = Cast<UMovieSceneEventSectionBase>(EditObject);
61 Объявляет — FMovieSceneEvent* EntryPoint = static_cast<FMovieSceneEvent*>(RawData);
62 Если (!EventSection || !EntryPoint)
64   Возвращает false
67 Вызывает EventSection->Modify()
69 Объявляет — FMovieSceneEventPayloadVariable* PayloadVariable = EntryPoint->PayloadVariables.Find(FieldName);
70 Если (!PayloadVariable)
72   Записывает в PayloadVariable значение &EntryPoint->PayloadVariables.Add(FieldName)
75 Записывает в PayloadVariable->Value значение NewVariableValue.Value
76 Записывает в PayloadVariable->ObjectValue значение NewVariableValue.ObjectValue
77 Возвращает true
```

<a id="sym-1062994"></a>

## FMovieSceneEventCustomization::FindEndpoint

Source/Editor/MovieSceneTools/Private/MovieSceneEventCustomization.cpp, строка 80 · function

```
UK2Node * FMovieSceneEventCustomization::FindEndpoint(UMovieSceneSequence * Sequence,UBlueprint * Blueprint,UObject * EditObject,void * RawData) const
```

AST · строки 80–89

```
82 Объявляет — UMovieSceneEventSectionBase* EventSection = Cast<UMovieSceneEventSectionBase>(EditObject);
83 Объявляет — FMovieSceneEvent* EntryPoint = static_cast<FMovieSceneEvent*>(RawData);
84 Если (EventSection && EntryPoint)
86   Возвращает FMovieSceneEventUtils::FindEndpoint(EntryPoint, EventSection, Blueprint)
88 Возвращает nullptr
```

<a id="sym-1062995"></a>

## FMovieSceneEventCustomization::GetWellKnownParameterPinNames

Source/Editor/MovieSceneTools/Private/MovieSceneEventCustomization.cpp, строка 91 · function

```
void FMovieSceneEventCustomization::GetWellKnownParameterPinNames(UObject * EditObject,void * RawData,TArray<FName> & OutWellKnownParameters) const
```

AST · строки 91–96

```
94 Объявляет — FMovieSceneEvent* EntryPoint = static_cast<FMovieSceneEvent*>(RawData);
95 Вызывает OutWellKnownParameters.Add(EntryPoint->BoundObjectPinName)
```

<a id="sym-1062996"></a>

## FMovieSceneEventCustomization::GetWellKnownParameterCandidates

Source/Editor/MovieSceneTools/Private/MovieSceneEventCustomization.cpp, строка 98 · function

```
void FMovieSceneEventCustomization::GetWellKnownParameterCandidates(UK2Node * Endpoint,TArray<FWellKnownParameterCandidates> & OutCandidates) const
```

AST · строки 98–115

```
100 Объявляет — FWellKnownParameterCandidates BoundObjectCandidates;
101 Записывает в BoundObjectCandidates.Metadata.PickerLabel значение LOCTEXT("BoundObjectPin_Label", "Pass Bound Object To")
102 Записывает в BoundObjectCandidates.Metadata.PickerTooltip значение LOCTEXT("BoundObjectPin_Tooltip", "Specifies a pin to pass the bound object(s) through when the event is triggered. Interface and object pins are both supported.")
104 Перебор — for (UEdGraphPin* Pin : Endpoint->Pins)
106   Если (Pin->Direction == EGPD_Output && (Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Object || Pin->PinType.PinCategory == UEdGraphSchema_K2::PC_Interface))
110     Вызывает BoundObjectCandidates.CandidatePinNames.Add(Pin->GetFName())
114 Вызывает OutCandidates.Add(BoundObjectCandidates)
```

<a id="sym-1062997"></a>

## FMovieSceneEventCustomization::SetWellKnownParameterPinName

Source/Editor/MovieSceneTools/Private/MovieSceneEventCustomization.cpp, строка 117 · function

```
bool FMovieSceneEventCustomization::SetWellKnownParameterPinName(UObject * EditObject,void * RawData,int32 ParameterIndex,FName BoundPinName)
```

AST · строки 117–126

```
119 Если (ensure(ParameterIndex == 0))
121   Объявляет — FMovieSceneEvent* EntryPoint = static_cast<FMovieSceneEvent*>(RawData);
122   Записывает в EntryPoint->BoundObjectPinName значение BoundPinName
123   Возвращает true
125 Возвращает false
```

<a id="sym-1062998"></a>

## FMovieSceneEventCustomization::GenerateEndpointDefinition

Source/Editor/MovieSceneTools/Private/MovieSceneEventCustomization.cpp, строка 128 · function

```
FMovieSceneDirectorBlueprintEndpointDefinition FMovieSceneEventCustomization::GenerateEndpointDefinition(UMovieSceneSequence * Sequence)
```

AST · строки 128–153

```
130 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
132 Объявляет — TOptional<FGuid> CommonObjectBindingID;
134 Объявляет — TArray<UObject*> EditObjects;
135 Вызывает GetEditObjects(EditObjects)
137 Перебор — for (UObject* Outer : EditObjects)
139   Объявляет — FGuid ThisBindingID;
140   Вызывает MovieScene->FindTrackBinding(*Outer->GetTypedOuter<UMovieSceneTrack>(), ThisBindingID)
142   Если (CommonObjectBindingID.IsSet() && CommonObjectBindingID != ThisBindingID)
144     Вызывает CommonObjectBindingID.Reset()
145     Выходит из ближайшего цикла или switch — break;
148   Записывает в CommonObjectBindingID значение ThisBindingID
152 Возвращает FMovieSceneEventUtils::GenerateEventDefinition(MovieScene, CommonObjectBindingID.Get(FGuid()))
```

<a id="sym-1062999"></a>

## FMovieSceneEventCustomization::OnCreateEndpoint

Source/Editor/MovieSceneTools/Private/MovieSceneEventCustomization.cpp, строка 155 · function

```
void FMovieSceneEventCustomization::OnCreateEndpoint(UMovieSceneSequence * Sequence,UBlueprint * Blueprint,const TArray<UObject * > EditObjects,const TArray<void * > RawData,const FMovieSceneDirectorBlueprintEndpointDefinition & EndpointDefinition,UK2Node * NewEndpoint)
```

AST · строки 155–190

```
157 Вызывает check(RawData.Num() == EditObjects.Num())
159 Операция — struct FSectionData { TArray<FMovieSceneEvent*> EntryPoints; }
164 Объявляет — TSortedMap<UMovieSceneEventSectionBase*, FSectionData> PerSectionData;
166 Цикл — for (int32 Index = 0; Index < RawData.Num(); ++Index)
168   Объявляет — UMovieSceneEventSectionBase* EventSection = Cast<UMovieSceneEventSectionBase>(EditObjects[Index]);
169   Объявляет — FMovieSceneEvent* EntryPoint = static_cast<FMovieSceneEvent*>(RawData[Index]);
171   Если (EventSection)
173     Объявляет — FSectionData& SectionData = PerSectionData.FindOrAdd(EventSection);
174     Вызывает SectionData.EntryPoints.Add(EntryPoint)
178 Объявляет — UEdGraphPin* BoundObjectPin = FMovieSceneDirectorBlueprintUtils::FindCallTargetPin(NewEndpoint, EndpointDefinition.PossibleCallTargetClass);
180 Перебор — for (const TPair<UMovieSceneEventSectionBase*, FSectionData>& SectionPair : PerSectionData)
182   Вызывает SectionPair.Key->Modify()
183   Вызывает FMovieSceneEventUtils::BindEventSectionToBlueprint(SectionPair.Key, Blueprint)
185   Перебор — for (FMovieSceneEvent* EntryPoint : SectionPair.Value.EntryPoints)
187     Вызывает FMovieSceneEventUtils::SetEndpoint(EntryPoint, SectionPair.Key, NewEndpoint, BoundObjectPin)
```

<a id="sym-1063000"></a>

## FMovieSceneEventCustomization::OnSetEndpoint

Source/Editor/MovieSceneTools/Private/MovieSceneEventCustomization.cpp, строка 192 · function

```
void FMovieSceneEventCustomization::OnSetEndpoint(UMovieSceneSequence * Sequence,UBlueprint * Blueprint,const TArray<UObject * > EditObjects,const TArray<void * > RawData,const FMovieSceneDirectorBlueprintEndpointDefinition & EndpointDefinition,UK2Node * NewEndpoint)
```

AST · строки 192–215

```
194 Вызывает check(EditObjects.Num() == RawData.Num())
196 Цикл — for (int32 Index = 0; Index < RawData.Num(); ++Index)
198   Объявляет — UMovieSceneEventSectionBase* EventSection = Cast<UMovieSceneEventSectionBase>(EditObjects[Index]);
199   Если (EventSection)
201     Вызывает EventSection->Modify()
202     Если (Blueprint)
204       Вызывает FMovieSceneEventUtils::BindEventSectionToBlueprint(EventSection, Blueprint)
208   Объявляет — FMovieSceneEvent* EntryPoint = static_cast<FMovieSceneEvent*>(RawData[Index]);
209   Если (EntryPoint)
211     Объявляет — UEdGraphPin* CallTargetPin = FMovieSceneDirectorBlueprintUtils::FindCallTargetPin(NewEndpoint, EndpointDefinition.PossibleCallTargetClass);
212     Вызывает FMovieSceneEventUtils::SetEndpoint(EntryPoint, EventSection, NewEndpoint, CallTargetPin)
```

