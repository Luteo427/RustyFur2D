# Записи 125001–126000

[По модулям](README.md) · [Предыдущий том](symbols-0125.md) · [Следующий том](symbols-0127.md)

<a id="sym-125001"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::SLATE_ARGUMENT

Plugins/Chooser/Source/ChooserEditor/Public/SPropertyAccessChainWidget.h, строка 29 · prototype

```
UE::ChooserEditor::SPropertyAccessChainWidget::SLATE_ARGUMENT(bool,AllowFunctions)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-125002"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::SLATE_EVENT

Plugins/Chooser/Source/ChooserEditor/Public/SPropertyAccessChainWidget.h, строка 30 · prototype

```
UE::ChooserEditor::SPropertyAccessChainWidget::SLATE_EVENT(FOnAddBinding,OnAddBinding)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-125003"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::SLATE_EVENT

Plugins/Chooser/Source/ChooserEditor/Public/SPropertyAccessChainWidget.h, строка 31 · prototype

```
UE::ChooserEditor::SPropertyAccessChainWidget::SLATE_EVENT(FPropertyAccessChainChanged,OnValueChanged)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-125004"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::SLATE_ATTRIBUTE

Plugins/Chooser/Source/ChooserEditor/Public/SPropertyAccessChainWidget.h, строка 32 · prototype

```
UE::ChooserEditor::SPropertyAccessChainWidget::SLATE_ATTRIBUTE(FChooserPropertyBinding *,PropertyBindingValue)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-125005"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::SLATE_END_ARGS

Plugins/Chooser/Source/ChooserEditor/Public/SPropertyAccessChainWidget.h, строка 34 · prototype

```
UE::ChooserEditor::SPropertyAccessChainWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-125006"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::~SPropertyAccessChainWidget

Plugins/Chooser/Source/ChooserEditor/Public/SPropertyAccessChainWidget.h, строка 37 · prototype

```
UE_API UE::ChooserEditor::SPropertyAccessChainWidget::~SPropertyAccessChainWidget()
```

[Разбор связанной реализации](symbols-0125.md#sym-124947)

<a id="sym-125007"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::SetPropertyBinding

Plugins/Chooser/Source/ChooserEditor/Public/SPropertyAccessChainWidget.h, строка 40 · prototype

```
UE_API void UE::ChooserEditor::SPropertyAccessChainWidget::SetPropertyBinding(IHasContextClass * HasContext,const TArray<FBindingChainElement> & InBindingChain,FChooserPropertyBinding & OutPropertyBinding)
```

[Разбор связанной реализации](symbols-0125.md#sym-124931)

Комментарий исходника

```
Assign result from Property Access Widget to an FChooserPropertyBinding (Helper for OnAddBinding implementations)
```

<a id="sym-125008"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget

Plugins/Chooser/Source/ChooserEditor/Public/SPropertyAccessChainWidget.h, строка 43 · prototype

```
UE_API TSharedRef<SWidget> UE::ChooserEditor::SPropertyAccessChainWidget::CreatePropertyAccessWidget()
```

[Разбор связанной реализации](symbols-0125.md#sym-124932)

<a id="sym-125009"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::UpdateWidget

Plugins/Chooser/Source/ChooserEditor/Public/SPropertyAccessChainWidget.h, строка 44 · prototype

```
UE_API void UE::ChooserEditor::SPropertyAccessChainWidget::UpdateWidget()
```

[Разбор связанной реализации](symbols-0125.md#sym-124944)

<a id="sym-125010"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::ContextClassChanged

Plugins/Chooser/Source/ChooserEditor/Public/SPropertyAccessChainWidget.h, строка 45 · prototype

```
UE_API void UE::ChooserEditor::SPropertyAccessChainWidget::ContextClassChanged()
```

[Разбор связанной реализации](symbols-0125.md#sym-124945)

<a id="sym-125011"></a>

## UE::ChooserEditor::SPropertyAccessChainWidget::ContextClassChangedHandle

Plugins/Chooser/Source/ChooserEditor/Public/SPropertyAccessChainWidget.h, строка 50 · prototype

```
UE_API FDelegateHandle UE::ChooserEditor::SPropertyAccessChainWidget::ContextClassChangedHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-125012"></a>

## UE::ChooserEditor::CreatePropertyAccessMenus

Plugins/Chooser/Source/ChooserEditor/Public/SPropertyAccessChainWidget.h, строка 58 · prototype

```
void UE::ChooserEditor::CreatePropertyAccessMenus(const FString & TypeFilter,FOnAddBinding OnAddBinding,const IHasContextClass * ContextClassOwner,FInstancedStruct * Parameter,FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0125.md#sym-124922)

<a id="sym-125013"></a>

## CreatePropertyAccessMenus

Plugins/Chooser/Source/ChooserEditor/Public/SPropertyAccessChainWidget.h, строка 65 · function

```
void CreatePropertyAccessMenus(const FString & TypeFilter,UObject * TransactionObject,const IHasContextClass * ContextClassOwner,FInstancedStruct * Parameter,FMenuBuilder & MenuBuilder,TFunction<void ()> BindingChanged)
```

AST · строки 65–93

```
67 Объявляет — FOnAddBinding OnAddBinding = FOnAddBinding::CreateLambda( [Parameter, TransactionObject, ContextClassOwner, BindingChanged](FName InPropertyName, const TArray<FBindingChainElement>& InBindingChain) { if (Parameter) { const FScopedTransaction Transaction(NSLOCTEXT("ContextPropertyWidget", "Change Property Binding", "Change Property Binding")); TransactionObject->Modify(true); if (!Parameter->GetPtr<PropertyType>()) { Parameter->InitializeAs(PropertyType::StaticStruct()); } PropertyType& Property = Parameter->GetMutable<PropertyType>(); UE::ChooserEditor::SPropertyAccessChainWidget::SetPropertyBinding(const_cast<IHasContextClass*>(ContextClassOwner), InBindingChain, Property.Binding); if (BindingChanged.IsSet()) { BindingChanged(); } } });
92 Вызывает UE::ChooserEditor::CreatePropertyAccessMenus(TypeFilter, OnAddBinding, ContextClassOwner, Parameter, MenuBuilder)
```

<a id="sym-125014"></a>

## CreatePropertyAccessMenus::__anonc5a59f560102

Plugins/Chooser/Source/ChooserEditor/Public/SPropertyAccessChainWidget.h, строка 69 · function

```
CreatePropertyAccessMenus::__anonc5a59f560102(FName InPropertyName, const TArray<FBindingChainElement>& InBindingChain)
```

Лямбда AST · строки 69–90

```
68 Захват лямбды — [Parameter, TransactionObject, ContextClassOwner, BindingChanged]
70 Если (Parameter)
72   Объявляет — const FScopedTransaction Transaction(NSLOCTEXT("ContextPropertyWidget", "Change Property Binding", "Change Property Binding"));
73   Вызывает TransactionObject->Modify(true)
75   Если (!Parameter->GetPtr<PropertyType>())
77     Вызывает Parameter->InitializeAs(PropertyType::StaticStruct())
80   Объявляет — PropertyType& Property = Parameter->GetMutable<PropertyType>();
82   Вызывает UE::ChooserEditor::SPropertyAccessChainWidget::SetPropertyBinding(const_cast<IHasContextClass*>(ContextClassOwner), InBindingChain, Property.Binding)
83   Если (BindingChanged.IsSet())
85     Вызывает BindingChanged()
```

<a id="sym-125015"></a>

## UAnimGraphNode_ChooserPlayer::UpdateContextData

Plugins/Chooser/Source/ChooserUncooked/Private/AnimGraphNode_ChooserPlayer.cpp, строка 18 · function

```
void UAnimGraphNode_ChooserPlayer::UpdateContextData()
```

AST · строки 18–32

```
20 Если (Node.ChooserContextDefinition.IsEmpty())
22   Вызывает Node.ChooserContextDefinition.SetNum(2)
23   Вызывает Node.ChooserContextDefinition[0].InitializeAs(FContextObjectTypeClass::StaticStruct())
24   Объявляет — FContextObjectTypeClass& ClassEntry = Node.ChooserContextDefinition[0].GetMutable<FContextObjectTypeClass>();
25   Записывает в ClassEntry.Class значение GetBlueprint()->GeneratedClass
26   Записывает в ClassEntry.Direction значение EContextObjectDirection::ReadWrite
27   Вызывает Node.ChooserContextDefinition[1].InitializeAs(FContextObjectTypeStruct::StaticStruct())
28   Объявляет — FContextObjectTypeStruct& StructEntry = Node.ChooserContextDefinition[1].GetMutable<FContextObjectTypeStruct>();
29   Записывает в StructEntry.Struct значение FChooserPlayerSettings::StaticStruct()
30   Записывает в ClassEntry.Direction значение EContextObjectDirection::ReadWrite
```

<a id="sym-125016"></a>

## UAnimGraphNode_ChooserPlayer::Serialize

Plugins/Chooser/Source/ChooserUncooked/Private/AnimGraphNode_ChooserPlayer.cpp, строка 34 · function

```
void UAnimGraphNode_ChooserPlayer::Serialize(FArchive & Ar)
```

AST · строки 34–50

```
37 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
38 Если (Ar.IsLoading())
40   Объявляет — const int32 CustomVersion = Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID);
41   Если (CustomVersion < FFortniteMainBranchObjectVersion::ChangeDefaultAlphaBlendType)
45     Записывает в Node.DefaultSettings.BlendOption значение EAlphaBlendOption::Linear
49 Вызывает Super::Serialize(Ar)
```

<a id="sym-125017"></a>

## UAnimGraphNode_ChooserPlayer::PostPlacedNewNode

Plugins/Chooser/Source/ChooserUncooked/Private/AnimGraphNode_ChooserPlayer.cpp, строка 52 · function

```
void UAnimGraphNode_ChooserPlayer::PostPlacedNewNode()
```

AST · строки 52–56

```
54 Вызывает Super::PostPlacedNewNode()
55 Вызывает UpdateContextData()
```

<a id="sym-125018"></a>

## UAnimGraphNode_ChooserPlayer::PostPasteNode

Plugins/Chooser/Source/ChooserUncooked/Private/AnimGraphNode_ChooserPlayer.cpp, строка 58 · function

```
void UAnimGraphNode_ChooserPlayer::PostPasteNode()
```

AST · строки 58–63

```
60 Вызывает Super::PostPasteNode()
61 Вызывает Node.ChooserContextDefinition.Empty()
62 Вызывает UpdateContextData()
```

<a id="sym-125019"></a>

## UAnimGraphNode_ChooserPlayer::GetNodeTitleColor

Plugins/Chooser/Source/ChooserUncooked/Private/AnimGraphNode_ChooserPlayer.cpp, строка 65 · function

```
FLinearColor UAnimGraphNode_ChooserPlayer::GetNodeTitleColor() const
```

Возвращает результат FLinearColor с аргументами 0.10f, 0.60f, 0.12f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает FLinearColor(0.10f, 0.60f, 0.12f)
```

<a id="sym-125020"></a>

## UAnimGraphNode_ChooserPlayer::GetTooltipText

Plugins/Chooser/Source/ChooserUncooked/Private/AnimGraphNode_ChooserPlayer.cpp, строка 70 · function

```
FText UAnimGraphNode_ChooserPlayer::GetTooltipText() const
```

Возвращает результат LOCTEXT с аргументами "NodeToolTip", "Selects Animation Assets using a Chooser, and plays them with an underlying BlendStack.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает LOCTEXT("NodeToolTip", "Selects Animation Assets using a Chooser, and plays them with an underlying BlendStack.")
```

<a id="sym-125021"></a>

## UAnimGraphNode_ChooserPlayer::GetNodeTitle

Plugins/Chooser/Source/ChooserUncooked/Private/AnimGraphNode_ChooserPlayer.cpp, строка 75 · function

```
FText UAnimGraphNode_ChooserPlayer::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 75–84

```
77 Если (Node.Chooser.IsValid())
79   Объявляет — FString Name;
80   Вызывает Node.Chooser.Get<FObjectChooserBase>().GetDebugName(Name)
81   Возвращает FText::Format(LOCTEXT("EvaluateChooser2_TitleWithChooser", "Chooser Player: {0}"), {FText::FromString(Name)})
83 Возвращает LOCTEXT("NodeTitle", "Chooser Player")
```

<a id="sym-125022"></a>

## UAnimGraphNode_ChooserPlayer::GetMenuCategory

Plugins/Chooser/Source/ChooserUncooked/Private/AnimGraphNode_ChooserPlayer.cpp, строка 86 · function

```
FText UAnimGraphNode_ChooserPlayer::GetMenuCategory() const
```

Возвращает результат LOCTEXT с аргументами "NodeCategory", "Animation|Sequences". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает LOCTEXT("NodeCategory", "Animation|Sequences")
```

<a id="sym-125023"></a>

## UAnimGraphNode_ChooserPlayer::ValidateAnimNodeDuringCompilation

Plugins/Chooser/Source/ChooserUncooked/Private/AnimGraphNode_ChooserPlayer.cpp, строка 91 · function

```
void UAnimGraphNode_ChooserPlayer::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

AST · строки 91–110

```
93 Вызывает Super::ValidateAnimNodeDuringCompilation(ForSkeleton, MessageLog)
95 Если (FObjectChooserBase* ChooserBase = Node.Chooser.GetMutablePtr<FObjectChooserBase>())
97   Вызывает ChooserBase->Compile(this, true)
98   Объявляет — FText Message;
99   Если (ChooserBase->HasCompileErrors(Message))
101     Объявляет — FText NodeMessage = FText::Format(LOCTEXT("error in node", "{0} in @@"), Message);
102     Вызывает MessageLog.Error(*NodeMessage.ToString(), this)
105 Иначе
107   Вызывает MessageLog.Error(TEXT("No Chooser set in @@"), this)
```

<a id="sym-125024"></a>

## UAnimGraphNode_ChooserPlayer::CustomizeDetails

Plugins/Chooser/Source/ChooserUncooked/Private/AnimGraphNode_ChooserPlayer.cpp, строка 112 · function

```
void UAnimGraphNode_ChooserPlayer::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 112–120

```
114 Вызывает Super::CustomizeDetails(DetailBuilder)
116 Если (!UE::Anim::IPoseSearchProvider::IsAvailable())
118   Вызывает DetailBuilder.HideCategory(TEXT("PoseMatching"))
```

<a id="sym-125025"></a>

## UAnimGraphNode_ChooserPlayer::GetOutputLinkAttributes

Plugins/Chooser/Source/ChooserUncooked/Private/AnimGraphNode_ChooserPlayer.cpp, строка 122 · function

```
void UAnimGraphNode_ChooserPlayer::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

AST · строки 122–131

```
124 Вызывает OutAttributes.Add(UE::Anim::FAttributes::Curves)
125 Вызывает OutAttributes.Add(UE::Anim::FAttributes::Attributes)
127 Если (UE::Anim::IAnimRootMotionProvider::Get())
129   Вызывает OutAttributes.Add(UE::Anim::IAnimRootMotionProvider::AttributeName)
```

<a id="sym-125026"></a>

## UE::Chooser::FChooserUncookedModule::StartupModule

Plugins/Chooser/Source/ChooserUncooked/Private/ChooserUncookedModule.cpp, строка 9 · function

```
void UE::Chooser::FChooserUncookedModule::StartupModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-125027"></a>

## UE::Chooser::FChooserUncookedModule::ShutdownModule

Plugins/Chooser/Source/ChooserUncooked/Private/ChooserUncookedModule.cpp, строка 13 · function

```
void UE::Chooser::FChooserUncookedModule::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-125028"></a>

## IMPLEMENT_MODULE

Plugins/Chooser/Source/ChooserUncooked/Private/ChooserUncookedModule.cpp, строка 19 · prototype

```
IMPLEMENT_MODULE(UE::Chooser::FChooserUncookedModule,ChooserUncooked)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-125029"></a>

## UE::Chooser::FChooserUncookedModule::StartupModule

Plugins/Chooser/Source/ChooserUncooked/Private/ChooserUncookedModule.h, строка 14 · prototype

```
void UE::Chooser::FChooserUncookedModule::StartupModule()
```

[Разбор связанной реализации](symbols-0126.md#sym-125026)

<a id="sym-125030"></a>

## UE::Chooser::FChooserUncookedModule::ShutdownModule

Plugins/Chooser/Source/ChooserUncooked/Private/ChooserUncookedModule.h, строка 15 · prototype

```
void UE::Chooser::FChooserUncookedModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0126.md#sym-125027)

<a id="sym-125031"></a>

## UK2Node_EvaluateChooser::UK2Node_EvaluateChooser

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 41 · function

```
UK2Node_EvaluateChooser::UK2Node_EvaluateChooser(const FObjectInitializer & ObjectInitializer)
```

AST · строки 41–45

```
42 Инициализирует — : Super(ObjectInitializer)
44 Записывает в NodeTooltip значение LOCTEXT("NodeTooltip", "Evaluates an Chooser Table, and returns the resulting Object or Objects.")
```

<a id="sym-125032"></a>

## UK2Node_EvaluateChooser::UnregisterChooserCallback

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 47 · function

```
void UK2Node_EvaluateChooser::UnregisterChooserCallback()
```

AST · строки 47–54

```
49 Если (CurrentCallbackChooser)
51   Вызывает CurrentCallbackChooser->OnOutputObjectTypeChanged.RemoveAll(this)
52   Записывает в CurrentCallbackChooser значение nullptr
```

<a id="sym-125033"></a>

## UK2Node_EvaluateChooser::BeginDestroy

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 56 · function

```
void UK2Node_EvaluateChooser::BeginDestroy()
```

AST · строки 56–61

```
58 Вызывает UnregisterChooserCallback()
60 Вызывает Super::BeginDestroy()
```

<a id="sym-125034"></a>

## UK2Node_EvaluateChooser::PostEditUndo

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 63 · function

```
void UK2Node_EvaluateChooser::PostEditUndo()
```

AST · строки 63–67

```
65 Вызывает Super::PostEditUndo()
66 Вызывает ChooserChanged()
```

<a id="sym-125035"></a>

## UK2Node_EvaluateChooser::DestroyNode

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 69 · function

```
void UK2Node_EvaluateChooser::DestroyNode()
```

AST · строки 69–73

```
71 Вызывает UnregisterChooserCallback()
72 Вызывает Super::DestroyNode()
```

<a id="sym-125036"></a>

## UK2Node_EvaluateChooser::ChooserChanged

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 76 · function

```
void UK2Node_EvaluateChooser::ChooserChanged()
```

AST · строки 76–91

```
78 Если (Chooser != CurrentCallbackChooser)
80   Вызывает UnregisterChooserCallback()
82   Если (Chooser)
84     Вызывает Chooser->OnOutputObjectTypeChanged.AddUObject(this, &UK2Node_EvaluateChooser::ResultTypeChanged)
87   Записывает в CurrentCallbackChooser значение Chooser
89   Вызывает AllocateDefaultPins()
```

<a id="sym-125037"></a>

## UK2Node_EvaluateChooser::ResultTypeChanged

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 93 · function

```
void UK2Node_EvaluateChooser::ResultTypeChanged(const UClass *)
```

Передаёт управление AllocateDefaultPins без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает AllocateDefaultPins()
```

<a id="sym-125038"></a>

## UK2Node_EvaluateChooser::PreloadRequiredAssets

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 98 · function

```
void UK2Node_EvaluateChooser::PreloadRequiredAssets()
```

AST · строки 98–106

```
100 Если (Chooser)
102   Вызывает Chooser->ConditionalPreload()
105 Вызывает Super::PreloadRequiredAssets()
```

<a id="sym-125039"></a>

## UK2Node_EvaluateChooser::AllocateDefaultPins

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 108 · function

```
void UK2Node_EvaluateChooser::AllocateDefaultPins()
```

AST · строки 108–132

```
110 Вызывает Super::AllocateDefaultPins()
112 Объявляет — UClass* ChooserResultType = UObject::StaticClass();
114 Если (Chooser && Chooser->OutputObjectType)
116   Записывает в ChooserResultType значение Chooser->OutputObjectType
119 Если (UEdGraphPin* ResultPin = FindPin(TEXT("Result"), EGPD_Output))
121   Записывает в ResultPin->PinType.PinSubCategoryObject значение ChooserResultType
122   Записывает в ResultPin->PinType.ContainerType значение (Mode == EEvaluateChooserMode::AllResults) ? EPinContainerType::Array : EPinContainerType::None
124 Иначе
126   Объявляет — UEdGraphNode::FCreatePinParams PinParams;
127   Записывает в PinParams.ContainerType значение (Mode == EEvaluateChooserMode::AllResults) ? EPinContainerType::Array : EPinContainerType::None
128   Записывает в PinParams.ValueTerminalType.TerminalCategory значение UEdGraphSchema_K2::PC_Object
130   Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Object, ChooserResultType, TEXT("Result"), PinParams)
```

<a id="sym-125040"></a>

## UK2Node_EvaluateChooser::GetNodeTitle

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 134 · function

```
FText UK2Node_EvaluateChooser::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 134–137

```
136 Возвращает LOCTEXT("EvaluateChooser_Title", "Evaluate Chooser (Deprecated)")
```

<a id="sym-125041"></a>

## UK2Node_EvaluateChooser::GetPinDisplayName

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 139 · function

```
FText UK2Node_EvaluateChooser::GetPinDisplayName(const UEdGraphPin * Pin) const
```

Возвращает результат FText::FromName с аргументами Pin->PinName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает FText::FromName(Pin->PinName)
```

<a id="sym-125042"></a>

## UK2Node_EvaluateChooser::PostEditChangeProperty

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 144 · function

```
void UK2Node_EvaluateChooser::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 144–158

```
146 Если (PropertyChangedEvent.Property != nullptr)
148   Если (PropertyChangedEvent.Property->GetName() == "Chooser")
150     Вызывает ChooserChanged()
152   Если (PropertyChangedEvent.Property->GetName() == "Mode")
154     Вызывает AllocateDefaultPins()
157 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-125043"></a>

## UK2Node_EvaluateChooser::PostLoad

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 160 · function

```
void UK2Node_EvaluateChooser::PostLoad()
```

AST · строки 160–164

```
162 Вызывает Super::PostLoad()
163 Вызывает ChooserChanged()
```

<a id="sym-125044"></a>

## UK2Node_EvaluateChooser::PinConnectionListChanged

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 166 · function

```
void UK2Node_EvaluateChooser::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 166–172

```
169 Вызывает Modify()
171 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-125045"></a>

## UK2Node_EvaluateChooser::PinDefaultValueChanged

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 174 · function

```
void UK2Node_EvaluateChooser::PinDefaultValueChanged(UEdGraphPin * Pin)
```

Передаёт управление Super::PinDefaultValueChanged с аргументами Pin. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает Super::PinDefaultValueChanged(Pin)
```

<a id="sym-125046"></a>

## UK2Node_EvaluateChooser::PinTypeChanged

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 179 · function

```
void UK2Node_EvaluateChooser::PinTypeChanged(UEdGraphPin * Pin)
```

Передаёт управление Super::PinTypeChanged с аргументами Pin. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает Super::PinTypeChanged(Pin)
```

<a id="sym-125047"></a>

## UK2Node_EvaluateChooser::GetTooltipText

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 184 · function

```
FText UK2Node_EvaluateChooser::GetTooltipText() const
```

AST · строки 184–187

```
186 Возвращает NodeTooltip
```

<a id="sym-125048"></a>

## UK2Node_EvaluateChooser::PostReconstructNode

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 189 · function

```
void UK2Node_EvaluateChooser::PostReconstructNode()
```

Передаёт управление Super::PostReconstructNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 189–192

```
191 Вызывает Super::PostReconstructNode()
```

<a id="sym-125049"></a>

## UK2Node_EvaluateChooser::ExpandNode

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 194 · function

```
void UK2Node_EvaluateChooser::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 194–235

```
196 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
198 Объявляет — UEdGraphPin* ResultPin = FindPinChecked(TEXT("Result"));
199 Если (ResultPin->HasAnyConnections())
201   Объявляет — UK2Node_CallFunction* CallFunction = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
202   Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(CallFunction, this)
204   Если (Mode == EEvaluateChooserMode::AllResults)
206     Вызывает CallFunction->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, EvaluateChooserMulti)))
208   Иначе
210     Вызывает CallFunction->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, EvaluateChooser)))
212   Вызывает CallFunction->AllocateDefaultPins()
214   Объявляет — UK2Node_Self* SelfNode = CompilerContext.SpawnIntermediateNode<UK2Node_Self>(this, SourceGraph);
215   Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(SelfNode, this)
216   Вызывает SelfNode->AllocateDefaultPins()
218   Вызывает SelfNode->FindPin(TEXT("self"))->MakeLinkTo(CallFunction->FindPin(TEXT("ContextObject")))
220   Объявляет — UEdGraphPin* ChooserTablePin = CallFunction->FindPin(TEXT("ChooserTable"));
221   Вызывает CallFunction->GetSchema()->TrySetDefaultObject(*ChooserTablePin, Chooser)
223   Объявляет — UEdGraphPin* OutputPin = CallFunction->GetReturnValuePin();
225   Если (Chooser && Chooser->OutputObjectType)
227     Объявляет — UEdGraphPin* OutputClassPin = CallFunction->FindPin(TEXT("ObjectClass"));
228     Вызывает CallFunction->GetSchema()->TrySetDefaultObject(*OutputClassPin, Chooser->OutputObjectType)
231   Вызывает CompilerContext.MovePinLinksToIntermediate(*ResultPin, *OutputPin)
234 Вызывает BreakAllNodeLinks()
```

<a id="sym-125050"></a>

## UK2Node_EvaluateChooser::DoPinsMatchForReconstruction

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 237 · function

```
UK2Node::ERedirectType UK2Node_EvaluateChooser::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

AST · строки 237–280

```
239 Объявляет — ERedirectType RedirectType = ERedirectType_None;
242 Если (NewPin->PinName.ToString().Equals(OldPin->PinName.ToString(), ESearchCase::CaseSensitive))
245   Объявляет — UEdGraph* OuterGraph = GetGraph();
246   Если ( OuterGraph && OuterGraph->Schema )
248     Объявляет — const UEdGraphSchema_K2* K2Schema = Cast<const UEdGraphSchema_K2>(GetSchema());
249     Если ( !K2Schema || K2Schema->IsSelfPin(*NewPin) || K2Schema->ArePinTypesCompatible(OldPin->PinType, NewPin->PinType) )
251       Записывает в RedirectType значение ERedirectType_Name
253     Иначе
255       Записывает в RedirectType значение ERedirectType_None
259 Иначе
262   Если (UK2Node* Node = Cast<UK2Node>(NewPin->GetOwningNode()))
265     Объявляет — TArray<FString> OldPinNames;
266     Вызывает GetRedirectPinNames(*OldPin, OldPinNames)
268     Объявляет — FName NewPinName;
269     Записывает в RedirectType значение ShouldRedirectParam(OldPinNames, /*out*/ NewPinName, Node)
272     Если ((RedirectType != ERedirectType_None) && (!NewPin->PinName.ToString().Equals(NewPinName.ToString(), ESearchCase::CaseSensitive)))
274       Записывает в RedirectType значение ERedirectType_None
279 Возвращает RedirectType
```

<a id="sym-125051"></a>

## UK2Node_EvaluateChooser::IsConnectionDisallowed

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 282 · function

```
bool UK2Node_EvaluateChooser::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

Возвращает результат Super::IsConnectionDisallowed с аргументами MyPin, OtherPin, OutReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–285

```
284 Возвращает Super::IsConnectionDisallowed(MyPin, OtherPin, OutReason)
```

<a id="sym-125052"></a>

## UK2Node_EvaluateChooser::GetMenuActions

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 287 · function

```
void UK2Node_EvaluateChooser::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 287–305

```
293 Объявляет — UClass* ActionKey = GetClass();
298 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
300   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
301   Вызывает check(NodeSpawner != nullptr)
303   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-125053"></a>

## UK2Node_EvaluateChooser::GetMenuCategory

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 307 · function

```
FText UK2Node_EvaluateChooser::GetMenuCategory() const
```

Возвращает результат FEditorCategoryUtils::GetCommonCategory с аргументами FCommonEditorCategory::Animation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–310

```
309 Возвращает FEditorCategoryUtils::GetCommonCategory(FCommonEditorCategory::Animation)
```

<a id="sym-125054"></a>

## UK2Node_EvaluateChooser2::UK2Node_EvaluateChooser2

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 317 · function

```
UK2Node_EvaluateChooser2::UK2Node_EvaluateChooser2(const FObjectInitializer & ObjectInitializer)
```

AST · строки 317–321

```
318 Инициализирует — : Super(ObjectInitializer)
320 Записывает в NodeTooltip значение LOCTEXT("EvaluateChooser2Tooltip", "Evaluates an Chooser Table, and returns the resulting Object or Objects.")
```

<a id="sym-125055"></a>

## UK2Node_EvaluateChooser2::UnregisterChooserCallback

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 323 · function

```
void UK2Node_EvaluateChooser2::UnregisterChooserCallback()
```

AST · строки 323–331

```
325 Если (CurrentCallbackChooser)
327   Вызывает CurrentCallbackChooser->OnOutputObjectTypeChanged.RemoveAll(this)
328   Вызывает CurrentCallbackChooser->OnContextClassChanged.RemoveAll(this)
329   Записывает в CurrentCallbackChooser значение nullptr
```

<a id="sym-125056"></a>

## UK2Node_EvaluateChooser2::BeginDestroy

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 333 · function

```
void UK2Node_EvaluateChooser2::BeginDestroy()
```

AST · строки 333–338

```
335 Вызывает UnregisterChooserCallback()
337 Вызывает Super::BeginDestroy()
```

<a id="sym-125057"></a>

## UK2Node_EvaluateChooser2::PostEditUndo

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 340 · function

```
void UK2Node_EvaluateChooser2::PostEditUndo()
```

AST · строки 340–344

```
342 Вызывает Super::PostEditUndo()
343 Вызывает ChooserChanged()
```

<a id="sym-125058"></a>

## UK2Node_EvaluateChooser2::DestroyNode

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 346 · function

```
void UK2Node_EvaluateChooser2::DestroyNode()
```

AST · строки 346–350

```
348 Вызывает UnregisterChooserCallback()
349 Вызывает Super::DestroyNode()
```

<a id="sym-125059"></a>

## UK2Node_EvaluateChooser2::ChooserChanged

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 353 · function

```
void UK2Node_EvaluateChooser2::ChooserChanged()
```

AST · строки 353–381

```
355 Если (Chooser != CurrentCallbackChooser)
357   Вызывает UnregisterChooserCallback()
359   Записывает в bShowModeSetting значение false
361   Если (Chooser)
363     Вызывает Chooser->OnOutputObjectTypeChanged.AddUObject(this, &UK2Node_EvaluateChooser2::ResultTypeChanged)
364     Вызывает Chooser->OnContextClassChanged.AddUObject(this, &UK2Node::ReconstructNode)
366     Если (Chooser->ResultType != EObjectChooserResultType::NoPrimaryResult)
368       Записывает в bShowModeSetting значение true
370     Иначе
373       Записывает в Mode значение EEvaluateChooserMode::FirstResult
377   Записывает в CurrentCallbackChooser значение Chooser
379   Вызывает ReconstructNode()
```

<a id="sym-125060"></a>

## UK2Node_EvaluateChooser2::ResultTypeChanged

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 383 · function

```
void UK2Node_EvaluateChooser2::ResultTypeChanged(const UClass *)
```

Передаёт управление AllocateDefaultPins без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 383–386

```
385 Вызывает AllocateDefaultPins()
```

<a id="sym-125061"></a>

## UK2Node_EvaluateChooser2::PreloadRequiredAssets

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 388 · function

```
void UK2Node_EvaluateChooser2::PreloadRequiredAssets()
```

AST · строки 388–396

```
390 Если (Chooser)
392   Вызывает Chooser->ConditionalPreload()
395 Вызывает Super::PreloadRequiredAssets()
```

<a id="sym-125062"></a>

## UK2Node_EvaluateChooser2::AllocateDefaultPins

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 398 · function

```
void UK2Node_EvaluateChooser2::AllocateDefaultPins()
```

AST · строки 398–533

```
400 Вызывает Super::AllocateDefaultPins()
402 Если (!FindPin(UEdGraphSchema_K2::PN_Execute, EGPD_Input))
405   Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
408 Если (!FindPin(UEdGraphSchema_K2::PN_Execute, EGPD_Output))
411   Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
414 Если (Chooser)
419   Объявляет — FCreatePinParams StructContextPinCreationParams;
420   Записывает в StructContextPinCreationParams.bIsReference значение true
422   Перебор — for (FInstancedStruct& ContextDataEntry : Chooser->ContextData)
424     Если (ContextDataEntry.IsValid())
426       Объявляет — const UScriptStruct* EntryType = ContextDataEntry.GetScriptStruct();
427       Если (EntryType == FContextObjectTypeClass::StaticStruct())
429         Объявляет — const FContextObjectTypeClass& ClassContext = ContextDataEntry.Get<FContextObjectTypeClass>();
430         Если (UEdGraphPin* Pin = FindPin(ClassContext.Class.GetFName(), EGPD_Input))
432           Записывает в Pin->PinType.PinSubCategoryObject значение ClassContext.Class
434         Иначе
436           Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Object, ClassContext.Class, ClassContext.Class.GetFName())
439       Иначе
439         Если (EntryType == FContextObjectTypeStruct::StaticStruct())
441           Объявляет — const FContextObjectTypeStruct& StructContext = ContextDataEntry.Get<FContextObjectTypeStruct>();
443           Если (StructContext.Direction == EContextObjectDirection::Read || StructContext.Direction == EContextObjectDirection::ReadWrite)
445             Если (UEdGraphPin* Pin = FindPin(StructContext.Struct.GetFName(), EGPD_Input))
447               Записывает в Pin->PinType.PinSubCategoryObject значение StructContext.Struct
449             Иначе
451               Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Struct, StructContext.Struct, StructContext.Struct.GetFName(), StructContextPinCreationParams)
455           Если (StructContext.Direction == EContextObjectDirection::Write || StructContext.Direction == EContextObjectDirection::ReadWrite)
457             Объявляет — const bool bArrayOutput = StructOutputMode == EEvaluateChooserStructOutputMode::Default && Mode == EEvaluateChooserMode::AllResults;
458             Если (UEdGraphPin* Pin = FindPin(StructContext.Struct.GetFName(), EGPD_Output))
460               Записывает в Pin->PinType.PinSubCategoryObject значение StructContext.Struct
461               Записывает в Pin->PinType.ContainerType значение bArrayOutput ? EPinContainerType::Array : EPinContainerType::None
463             Иначе
465               Объявляет — UEdGraphNode::FCreatePinParams PinParams;
466               Записывает в PinParams.ContainerType значение bArrayOutput ? EPinContainerType::Array : EPinContainerType::None
467               Записывает в PinParams.ValueTerminalType.TerminalCategory значение UEdGraphSchema_K2::PC_Struct
469               Вызывает CreatePin(EGPD_Output, PinParams.ValueTerminalType.TerminalCategory, StructContext.Struct, StructContext.Struct.GetFName(), PinParams)
473           Если (StructContext.Direction == EContextObjectDirection::Read)
476             Если (UEdGraphPin* Pin = FindPin(StructContext.Struct.GetFName(), EGPD_Output))
478               Вызывает RemovePin(Pin)
482           Если (StructContext.Direction == EContextObjectDirection::Write)
485             Если (UEdGraphPin* Pin = FindPin(StructContext.Struct.GetFName(), EGPD_Input))
487               Вызывает RemovePin(Pin)
494   Объявляет — UEdGraphPin* ResultPin = FindPin(TEXT("Result"), EGPD_Output);
495   Если (Chooser->ResultType == EObjectChooserResultType::NoPrimaryResult)
498     Если (ResultPin)
500       Вызывает RemovePin(ResultPin)
503   Иначе
505     Объявляет — UClass* ResultType = UObject::StaticClass();
506     Объявляет — bool bResultIsClass = false;
507     Если (Chooser->OutputObjectType)
509       Записывает в ResultType значение Chooser->OutputObjectType
511       Записывает в bResultIsClass значение Chooser->ResultType == EObjectChooserResultType::ClassResult && (Mode != EEvaluateChooserMode::AllResults)
514     Если (ResultPin)
516       Записывает в ResultPin->PinType.PinCategory значение bReturnSoftObjectReference ? UEdGraphSchema_K2::PC_SoftObject : bResultIsClass ? UEdGraphSchema_K2::PC_Class : UEdGraphSchema_K2::PC_Object
519       Записывает в ResultPin->PinType.PinSubCategoryObject значение ResultType
520       Записывает в ResultPin->PinType.ContainerType значение (Mode == EEvaluateChooserMode::AllResults) ? EPinContainerType::Array : EPinContainerType::None
522     Иначе
524       Объявляет — UEdGraphNode::FCreatePinParams PinParams;
525       Записывает в PinParams.ContainerType значение (Mode == EEvaluateChooserMode::AllResults) ? EPinContainerType::Array : EPinContainerType::None
526       Записывает в PinParams.ValueTerminalType.TerminalCategory значение bReturnSoftObjectReference ? UEdGraphSchema_K2::PC_SoftObject : bResultIsClass ? UEdGraphSchema_K2::PC_Class : UEdGraphSchema_K2::PC_Object
529       Вызывает CreatePin(EGPD_Output, PinParams.ValueTerminalType.TerminalCategory, ResultType, TEXT("Result"), PinParams)
```

<a id="sym-125063"></a>

## UK2Node_EvaluateChooser2::GetNodeTitle

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 535 · function

```
FText UK2Node_EvaluateChooser2::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 535–545

```
537 Если (Chooser)
539   Возвращает FText::Format(LOCTEXT("EvaluateChooser2_TitleWithChooser", "Evaluate Chooser: {0}"), {FText::FromString(Chooser->GetName())})
541 Иначе
543   Возвращает LOCTEXT("EvaluateChooser2_Title", "Evaluate Chooser")
```

<a id="sym-125064"></a>

## UK2Node_EvaluateChooser2::GetPinDisplayName

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 547 · function

```
FText UK2Node_EvaluateChooser2::GetPinDisplayName(const UEdGraphPin * Pin) const
```

AST · строки 547–554

```
549 Если (Pin->PinName == UEdGraphSchema_K2::PN_Execute)
551   Возвращает FText()
553 Возвращает FText::FromName(Pin->PinName)
```

<a id="sym-125065"></a>

## UK2Node_EvaluateChooser2::PostPlacedNewNode

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 556 · function

```
void UK2Node_EvaluateChooser2::PostPlacedNewNode()
```

Выполняет присваивание StructOutputMode из EEvaluateChooserStructOutputMode::Default. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 556–561

```
560 Записывает в StructOutputMode значение EEvaluateChooserStructOutputMode::Default
```

<a id="sym-125066"></a>

## UK2Node_EvaluateChooser2::PostEditChangeProperty

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 563 · function

```
void UK2Node_EvaluateChooser2::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 563–576

```
565 Объявляет — FString PropertyName = PropertyChangedEvent.Property->GetName();
567 Если (PropertyName == "Chooser")
569   Вызывает ChooserChanged()
571 Если (PropertyName == "Mode" || PropertyName == "StructOutputMode" || PropertyName == "bReturnSoftObjectReference")
573   Вызывает ReconstructNode()
575 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-125067"></a>

## UK2Node_EvaluateChooser2::PostLoad

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 578 · function

```
void UK2Node_EvaluateChooser2::PostLoad()
```

AST · строки 578–601

```
580 Вызывает Super::PostLoad()
582 Записывает в bShowModeSetting значение false
584 Если (Chooser)
586   Вызывает Chooser->OnOutputObjectTypeChanged.AddUObject(this, &UK2Node_EvaluateChooser2::ResultTypeChanged)
587   Вызывает Chooser->OnContextClassChanged.AddUObject(this, &UK2Node::ReconstructNode)
589   Если (Chooser->ResultType != EObjectChooserResultType::NoPrimaryResult)
591     Записывает в bShowModeSetting значение true
593   Иначе
596     Записывает в Mode значение EEvaluateChooserMode::FirstResult
600 Записывает в CurrentCallbackChooser значение Chooser
```

<a id="sym-125068"></a>

## UK2Node_EvaluateChooser2::PinConnectionListChanged

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 603 · function

```
void UK2Node_EvaluateChooser2::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 603–608

```
605 Вызывает Modify()
607 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-125069"></a>

## UK2Node_EvaluateChooser2::PinDefaultValueChanged

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 610 · function

```
void UK2Node_EvaluateChooser2::PinDefaultValueChanged(UEdGraphPin * Pin)
```

Передаёт управление Super::PinDefaultValueChanged с аргументами Pin. Сам вызов записан как отдельная инструкция.

AST · строки 610–613

```
612 Вызывает Super::PinDefaultValueChanged(Pin)
```

<a id="sym-125070"></a>

## UK2Node_EvaluateChooser2::PinTypeChanged

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 615 · function

```
void UK2Node_EvaluateChooser2::PinTypeChanged(UEdGraphPin * Pin)
```

Передаёт управление Super::PinTypeChanged с аргументами Pin. Сам вызов записан как отдельная инструкция.

AST · строки 615–618

```
617 Вызывает Super::PinTypeChanged(Pin)
```

<a id="sym-125071"></a>

## UK2Node_EvaluateChooser2::GetTooltipText

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 620 · function

```
FText UK2Node_EvaluateChooser2::GetTooltipText() const
```

AST · строки 620–623

```
622 Возвращает NodeTooltip
```

<a id="sym-125072"></a>

## UK2Node_EvaluateChooser2::PostReconstructNode

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 625 · function

```
void UK2Node_EvaluateChooser2::PostReconstructNode()
```

Передаёт управление Super::PostReconstructNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 625–628

```
627 Вызывает Super::PostReconstructNode()
```

<a id="sym-125073"></a>

## UK2Node_EvaluateChooser2::ExpandNode

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 630 · function

```
void UK2Node_EvaluateChooser2::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 630–908

```
632 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
634 Объявляет — UEdGraphPin* ExecInput = GetExecPin();
635 Объявляет — UEdGraphPin* ExecOutput = GetPassThroughPin(ExecInput);
636 Объявляет — UEdGraphPin* ResultPin = FindPin(TEXT("Result"));
637 Вызывает ensure(Chooser == nullptr || ResultPin || Chooser->ResultType == EObjectChooserResultType::NoPrimaryResult)
639 Объявляет — UEdGraphPin* PreviousNodeExecOutput = nullptr;
641 Если (ExecInput->HasAnyConnections())
643   Объявляет — UK2Node_CallFunction* CallFunction = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
644   Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(CallFunction, this)
646   Если (bReturnSoftObjectReference)
648     Если (Mode == EEvaluateChooserMode::AllResults)
650       Вызывает CallFunction->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, EvaluateObjectChooserBaseMultiSoft)))
652     Иначе
654       Вызывает CallFunction->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, EvaluateObjectChooserBaseSoft)))
657   Иначе
659     Если (Mode == EEvaluateChooserMode::AllResults)
661       Вызывает CallFunction->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, EvaluateObjectChooserBaseMulti)))
663     Иначе
665       Вызывает CallFunction->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, EvaluateObjectChooserBase)))
668   Вызывает CallFunction->AllocateDefaultPins()
670   Объявляет — UK2Node_CallFunction* ContextStructNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
671   Вызывает ContextStructNode->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, MakeChooserEvaluationContext)))
672   Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(ContextStructNode, this)
673   Вызывает ContextStructNode->AllocateDefaultPins()
674   Вызывает CompilerContext.MovePinLinksToIntermediate(*ExecInput, *ContextStructNode->GetExecPin())
675   Объявляет — UEdGraphPin* ContextStructPin = ContextStructNode->GetReturnValuePin();
677   Вызывает ContextStructPin->MakeLinkTo(CallFunction->FindPin(FName("Context")))
678   Записывает в PreviousNodeExecOutput значение ContextStructNode->GetThenPin()
680   Объявляет — UK2Node_Self* SelfNode = CompilerContext.SpawnIntermediateNode<UK2Node_Self>(this, SourceGraph);
681   Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(SelfNode, this)
682   Вызывает SelfNode->AllocateDefaultPins()
683   Объявляет — UEdGraphPin* SelfPin = SelfNode->FindPin(TEXT("self"));
685   Объявляет — int OutputStructArrayIndex = 0;
687   Если (Chooser)
689     Объявляет — bool bFoundObject = false;
690     Объявляет — int ContextDataCount = Chooser->ContextData.Num();
691     Цикл — for(int ContextDataIndex = 0; ContextDataIndex < ContextDataCount; ContextDataIndex++)
693       Объявляет — FInstancedStruct& ContextDataEntry = Chooser->ContextData[ContextDataIndex];
694       Если (ContextDataEntry.IsValid())
696         Объявляет — const UScriptStruct* EntryType = ContextDataEntry.GetScriptStruct();
697         Если (EntryType == FContextObjectTypeClass::StaticStruct())
699           Записывает в bFoundObject значение true
700           Объявляет — const FContextObjectTypeClass& ClassContext = ContextDataEntry.Get<FContextObjectTypeClass>();
701           Если (ClassContext.Class)
703             Если (UEdGraphPin* Pin = FindPin(ClassContext.Class.GetFName(), EGPD_Input))
705               Объявляет — UK2Node_CallFunction* AddObjectFunction = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
706               Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(AddObjectFunction, this)
707               Вызывает AddObjectFunction->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, AddChooserObjectInput)))
708               Вызывает AddObjectFunction->AllocateDefaultPins()
709               Вызывает ContextStructPin->MakeLinkTo(AddObjectFunction->FindPin(FName("Context")))
711               Вызывает PreviousNodeExecOutput->MakeLinkTo(AddObjectFunction->GetExecPin())
712               Записывает в PreviousNodeExecOutput значение AddObjectFunction->GetThenPin()
714               Объявляет — UEdGraphPin* AddObjectPin = AddObjectFunction->FindPin(FName("Object"));
716               Если (Pin->HasAnyConnections())
718                 Вызывает CompilerContext.MovePinLinksToIntermediate(*Pin, *AddObjectPin)
720               Иначе
723                 Вызывает SelfPin->MakeLinkTo(AddObjectPin)
728         Иначе
728           Если (EntryType == FContextObjectTypeStruct::StaticStruct())
730             Объявляет — const FContextObjectTypeStruct& StructContext = ContextDataEntry.Get<FContextObjectTypeStruct>();
731             Если (StructContext.Struct)
733               Объявляет — UK2Node_CallFunction* AddStructFunction = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
734               Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(AddStructFunction, this)
736               Если (StructContext.Direction == EContextObjectDirection::Read || Mode == EEvaluateChooserMode::FirstResult || StructOutputMode == EEvaluateChooserStructOutputMode::SingleOutputStruct)
738                 Вызывает AddStructFunction->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, AddChooserStructInput)))
740               Иначе
742                 Вызывает AddStructFunction->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, AddChooserStructInputOutput)))
745               Вызывает AddStructFunction->AllocateDefaultPins()
746               Вызывает ContextStructPin->MakeLinkTo(AddStructFunction->FindPin(FName("Context")))
748               Вызывает PreviousNodeExecOutput->MakeLinkTo(AddStructFunction->GetExecPin())
749               Записывает в PreviousNodeExecOutput значение AddStructFunction->GetThenPin()
751               Объявляет — UEdGraphPin* AddStructPin = AddStructFunction->FindPin(FName("Value"));
753               Записывает в AddStructPin->PinType.PinCategory значение UEdGraphSchema_K2::PC_Struct
754               Записывает в AddStructPin->PinType.PinSubCategoryObject значение StructContext.Struct
756               Объявляет — bool bLinked = false;
757               Если (StructContext.Direction != EContextObjectDirection::Write)
759                 Если (UEdGraphPin* Pin = FindPin(StructContext.Struct.GetFName(), EGPD_Input))
761                   Если (Pin->HasAnyConnections())
763                     Вызывает CompilerContext.MovePinLinksToIntermediate(*Pin, *AddStructPin)
764                     Записывает в bLinked значение true
769               Если (!bLinked)
772                 Объявляет — UK2Node_MakeStruct* OutputStructNode = CompilerContext.SpawnIntermediateNode<UK2Node_MakeStruct>(this, SourceGraph);
773                 Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(OutputStructNode, this)
774                 Вызывает OutputStructNode->PostPlacedNewNode()
775                 Записывает в OutputStructNode->StructType значение static_cast<UScriptStruct*>(StructContext.Struct)
776                 Вызывает OutputStructNode->AllocateDefaultPins()
777                 Вызывает OutputStructNode->FindPin(StructContext.Struct->GetFName(), EGPD_Output)->MakeLinkTo(AddStructPin)
780               Если (StructContext.Direction != EContextObjectDirection::Read)
783                 Если (UEdGraphPin* Pin = FindPin(StructContext.Struct.GetFName(), EGPD_Output))
785                   Если (Pin->HasAnyConnections())
788                     Объявляет — UK2Node_CallFunction* GetStructFunction = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
789                     Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(GetStructFunction, this)
791                     Если (Mode == EEvaluateChooserMode::FirstResult || StructOutputMode == EEvaluateChooserStructOutputMode::SingleOutputStruct)
793                       Вызывает GetStructFunction->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, GetChooserStructOutput)))
794                       Вызывает GetStructFunction->AllocateDefaultPins()
795                       Записывает в GetStructFunction->FindPin(FName("Index"))->DefaultValue значение FString::FromInt(ContextDataIndex)
797                     Иначе
799                       Вызывает GetStructFunction->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, GetChooserStructOutputArray)))
800                       Вызывает GetStructFunction->AllocateDefaultPins()
801                       Записывает в GetStructFunction->FindPin(FName("Index"))->DefaultValue значение FString::FromInt(OutputStructArrayIndex)
804                     Вызывает ContextStructPin->MakeLinkTo(GetStructFunction->FindPin(FName("Context")))
805                     Объявляет — UEdGraphPin* ValuePin = GetStructFunction->FindPin(FName("Value"));
807                     Записывает в ValuePin->PinType.PinCategory значение UEdGraphSchema_K2::PC_Struct
808                     Записывает в ValuePin->PinType.PinSubCategoryObject значение StructContext.Struct
810                     Вызывает CompilerContext.MovePinLinksToIntermediate(*Pin, *ValuePin)
813                 Операция — OutputStructArrayIndex ++
820     Если (!bFoundObject)
823       Объявляет — UK2Node_CallFunction* AddObjectFunction = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
824       Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(AddObjectFunction, this)
825       Вызывает AddObjectFunction->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, AddChooserObjectInput)))
826       Вызывает AddObjectFunction->AllocateDefaultPins()
827       Вызывает ContextStructPin->MakeLinkTo(AddObjectFunction->FindPin(FName("Context")))
829       Вызывает PreviousNodeExecOutput->MakeLinkTo(AddObjectFunction->GetExecPin())
830       Записывает в PreviousNodeExecOutput значение AddObjectFunction->GetThenPin()
832       Объявляет — UEdGraphPin* AddObjectPin = AddObjectFunction->FindPin(FName("Object"));
833       Вызывает SelfPin->MakeLinkTo(AddObjectPin)
837     Если (PreviousNodeExecOutput)
839       Вызывает PreviousNodeExecOutput->MakeLinkTo(CallFunction->GetExecPin())
841     Иначе
843       Вызывает CompilerContext.MovePinLinksToIntermediate(*ExecInput, *CallFunction->GetExecPin())
846     Вызывает CompilerContext.MovePinLinksToIntermediate(*ExecOutput, *CallFunction->GetThenPin())
849   Объявляет — UK2Node_CallFunction* MakeEvaluateChooserFunction = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
850   Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(MakeEvaluateChooserFunction, this)
851   Вызывает MakeEvaluateChooserFunction->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, MakeEvaluateChooser)))
852   Вызывает MakeEvaluateChooserFunction->AllocateDefaultPins()
854   Объявляет — UEdGraphPin* ChooserTablePin = MakeEvaluateChooserFunction->FindPin(FName("Chooser"));
855   Вызывает CallFunction->GetSchema()->TrySetDefaultObject(*ChooserTablePin, Chooser)
857   Вызывает MakeEvaluateChooserFunction->GetReturnValuePin()->MakeLinkTo(CallFunction->FindPin(FName("ObjectChooser")))
859   Объявляет — UEdGraphPin* OutputPin = CallFunction->GetReturnValuePin();
861   Если (Chooser)
863     Если (Chooser->OutputObjectType)
865       Если (UEdGraphPin* OutputClassPin = CallFunction->FindPin(TEXT("ObjectClass")))
867         Вызывает CallFunction->GetSchema()->TrySetDefaultObject(*OutputClassPin, Chooser->OutputObjectType)
871     Если (UEdGraphPin* ResultIsClassPin = CallFunction->FindPin(TEXT("bResultIsClass")))
874       Вызывает CallFunction->GetSchema()->TrySetDefaultValue(*ResultIsClassPin, Chooser->ResultType == EObjectChooserResultType::ClassResult ? TEXT("true") : TEXT("false"))
877       Если (Chooser->ResultType == EObjectChooserResultType::ClassResult && Mode != EEvaluateChooserMode::AllResults)
880         Объявляет — UK2Node_CallFunction* CastToClass = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
881         Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(CastToClass, this)
883         Вызывает CastToClass->SetFromFunction(UKismetSystemLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UKismetSystemLibrary, Conv_ObjectToClass)))
884         Вызывает CastToClass->AllocateDefaultPins()
886         Если (UEdGraphPin* ClassPin = CastToClass->FindPin(TEXT("Class")))
888           Вызывает CastToClass->GetSchema()->TrySetDefaultObject(*ClassPin, Chooser->OutputObjectType)
891         Если (UEdGraphPin* ObjectPin = CastToClass->FindPin(FName("Object")))
893           Вызывает CallFunction->GetReturnValuePin()->MakeLinkTo(ObjectPin)
896         Записывает в OutputPin значение CastToClass->GetReturnValuePin()
901   Если (ResultPin)
903     Вызывает CompilerContext.MovePinLinksToIntermediate(*ResultPin, *OutputPin)
907 Вызывает BreakAllNodeLinks()
```

<a id="sym-125074"></a>

## UK2Node_EvaluateChooser2::DoPinsMatchForReconstruction

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 910 · function

```
UK2Node::ERedirectType UK2Node_EvaluateChooser2::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

AST · строки 910–953

```
912 Объявляет — ERedirectType RedirectType = ERedirectType_None;
915 Если (NewPin->PinName.ToString().Equals(OldPin->PinName.ToString(), ESearchCase::CaseSensitive))
918   Объявляет — UEdGraph* OuterGraph = GetGraph();
919   Если ( OuterGraph && OuterGraph->Schema )
921     Объявляет — const UEdGraphSchema_K2* K2Schema = Cast<const UEdGraphSchema_K2>(GetSchema());
922     Если ( !K2Schema || K2Schema->IsSelfPin(*NewPin) || K2Schema->ArePinTypesCompatible(OldPin->PinType, NewPin->PinType) )
924       Записывает в RedirectType значение ERedirectType_Name
926     Иначе
928       Записывает в RedirectType значение ERedirectType_None
932 Иначе
935   Если (UK2Node* Node = Cast<UK2Node>(NewPin->GetOwningNode()))
938     Объявляет — TArray<FString> OldPinNames;
939     Вызывает GetRedirectPinNames(*OldPin, OldPinNames)
941     Объявляет — FName NewPinName;
942     Записывает в RedirectType значение ShouldRedirectParam(OldPinNames, /*out*/ NewPinName, Node)
945     Если ((RedirectType != ERedirectType_None) && (!NewPin->PinName.ToString().Equals(NewPinName.ToString(), ESearchCase::CaseSensitive)))
947       Записывает в RedirectType значение ERedirectType_None
952 Возвращает RedirectType
```

<a id="sym-125075"></a>

## UK2Node_EvaluateChooser2::IsConnectionDisallowed

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 955 · function

```
bool UK2Node_EvaluateChooser2::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

Возвращает результат Super::IsConnectionDisallowed с аргументами MyPin, OtherPin, OutReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 955–958

```
957 Возвращает Super::IsConnectionDisallowed(MyPin, OtherPin, OutReason)
```

<a id="sym-125076"></a>

## UK2Node_EvaluateChooser2::GetMenuActions

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 960 · function

```
void UK2Node_EvaluateChooser2::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 960–978

```
966 Объявляет — UClass* ActionKey = GetClass();
971 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
973   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
974   Вызывает check(NodeSpawner != nullptr)
976   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-125077"></a>

## UK2Node_EvaluateChooser2::GetMenuCategory

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.cpp, строка 980 · function

```
FText UK2Node_EvaluateChooser2::GetMenuCategory() const
```

Возвращает результат FEditorCategoryUtils::GetCommonCategory с аргументами FCommonEditorCategory::Animation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 980–983

```
982 Возвращает FEditorCategoryUtils::GetCommonCategory(FCommonEditorCategory::Animation)
```

<a id="sym-125078"></a>

## UK2Node_EvaluateChooser::BeginDestroy

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 40 · prototype

```
void UK2Node_EvaluateChooser::BeginDestroy()
```

[Разбор связанной реализации](symbols-0126.md#sym-125033)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-125079"></a>

## UK2Node_EvaluateChooser::PostEditUndo

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 41 · prototype

```
void UK2Node_EvaluateChooser::PostEditUndo()
```

[Разбор связанной реализации](symbols-0126.md#sym-125034)

<a id="sym-125080"></a>

## UK2Node_EvaluateChooser::PostEditChangeProperty

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 42 · prototype

```
void UK2Node_EvaluateChooser::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0126.md#sym-125042)

<a id="sym-125081"></a>

## UK2Node_EvaluateChooser::PostLoad

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 43 · prototype

```
void UK2Node_EvaluateChooser::PostLoad()
```

[Разбор связанной реализации](symbols-0126.md#sym-125043)

<a id="sym-125082"></a>

## UK2Node_EvaluateChooser::AllocateDefaultPins

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 47 · prototype

```
void UK2Node_EvaluateChooser::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0126.md#sym-125039)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-125083"></a>

## UK2Node_EvaluateChooser::GetNodeTitle

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 48 · prototype

```
FText UK2Node_EvaluateChooser::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125040)

<a id="sym-125084"></a>

## UK2Node_EvaluateChooser::ShouldShowNodeProperties

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 49 · function

```
bool UK2Node_EvaluateChooser::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-125085"></a>

## UK2Node_EvaluateChooser::PinConnectionListChanged

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 50 · prototype

```
void UK2Node_EvaluateChooser::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0126.md#sym-125044)

<a id="sym-125086"></a>

## UK2Node_EvaluateChooser::PinDefaultValueChanged

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 51 · prototype

```
void UK2Node_EvaluateChooser::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0126.md#sym-125045)

<a id="sym-125087"></a>

## UK2Node_EvaluateChooser::PinTypeChanged

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 52 · prototype

```
void UK2Node_EvaluateChooser::PinTypeChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0126.md#sym-125046)

<a id="sym-125088"></a>

## UK2Node_EvaluateChooser::GetTooltipText

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 53 · prototype

```
FText UK2Node_EvaluateChooser::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125047)

<a id="sym-125089"></a>

## UK2Node_EvaluateChooser::GetPinDisplayName

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 54 · prototype

```
FText UK2Node_EvaluateChooser::GetPinDisplayName(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125041)

<a id="sym-125090"></a>

## UK2Node_EvaluateChooser::IsNodePure

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 58 · function

```
bool UK2Node_EvaluateChooser::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 58–58

```
58 Возвращает true
```

<a id="sym-125091"></a>

## UK2Node_EvaluateChooser::NodeCausesStructuralBlueprintChange

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 59 · function

```
bool UK2Node_EvaluateChooser::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 59–59

```
59 Возвращает true
```

<a id="sym-125092"></a>

## UK2Node_EvaluateChooser::PostReconstructNode

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 60 · prototype

```
void UK2Node_EvaluateChooser::PostReconstructNode()
```

[Разбор связанной реализации](symbols-0126.md#sym-125048)

<a id="sym-125093"></a>

## UK2Node_EvaluateChooser::ExpandNode

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 61 · prototype

```
void UK2Node_EvaluateChooser::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0126.md#sym-125049)

<a id="sym-125094"></a>

## UK2Node_EvaluateChooser::DoPinsMatchForReconstruction

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 62 · prototype

```
ERedirectType UK2Node_EvaluateChooser::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125050)

<a id="sym-125095"></a>

## UK2Node_EvaluateChooser::IsConnectionDisallowed

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 63 · prototype

```
bool UK2Node_EvaluateChooser::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125051)

<a id="sym-125096"></a>

## UK2Node_EvaluateChooser::GetMenuActions

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 64 · prototype

```
void UK2Node_EvaluateChooser::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125052)

<a id="sym-125097"></a>

## UK2Node_EvaluateChooser::GetMenuCategory

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 65 · prototype

```
FText UK2Node_EvaluateChooser::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125053)

<a id="sym-125098"></a>

## UK2Node_EvaluateChooser::GetNodeRefreshPriority

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 66 · function

```
int32 UK2Node_EvaluateChooser::GetNodeRefreshPriority() const
```

AST · строки 66–66

```
66 Возвращает EBaseNodeRefreshPriority::Low_UsesDependentWildcard
```

<a id="sym-125099"></a>

## UK2Node_EvaluateChooser::PreloadRequiredAssets

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 67 · prototype

```
void UK2Node_EvaluateChooser::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-0126.md#sym-125038)

<a id="sym-125100"></a>

## UK2Node_EvaluateChooser::DestroyNode

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 69 · prototype

```
void UK2Node_EvaluateChooser::DestroyNode()
```

[Разбор связанной реализации](symbols-0126.md#sym-125035)

<a id="sym-125101"></a>

## UK2Node_EvaluateChooser::ChooserChanged

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 74 · prototype

```
void UK2Node_EvaluateChooser::ChooserChanged()
```

[Разбор связанной реализации](symbols-0126.md#sym-125036)

<a id="sym-125102"></a>

## UK2Node_EvaluateChooser::ResultTypeChanged

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 75 · prototype

```
void UK2Node_EvaluateChooser::ResultTypeChanged(const UClass *)
```

[Разбор связанной реализации](symbols-0126.md#sym-125037)

<a id="sym-125103"></a>

## UK2Node_EvaluateChooser::UnregisterChooserCallback

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 76 · prototype

```
void UK2Node_EvaluateChooser::UnregisterChooserCallback()
```

[Разбор связанной реализации](symbols-0126.md#sym-125032)

<a id="sym-125104"></a>

## UK2Node_EvaluateChooser2::BeginDestroy

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 98 · prototype

```
void UK2Node_EvaluateChooser2::BeginDestroy()
```

[Разбор связанной реализации](symbols-0126.md#sym-125056)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-125105"></a>

## UK2Node_EvaluateChooser2::PostEditUndo

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 99 · prototype

```
void UK2Node_EvaluateChooser2::PostEditUndo()
```

[Разбор связанной реализации](symbols-0126.md#sym-125057)

<a id="sym-125106"></a>

## UK2Node_EvaluateChooser2::PostEditChangeProperty

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 100 · prototype

```
void UK2Node_EvaluateChooser2::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0126.md#sym-125066)

<a id="sym-125107"></a>

## UK2Node_EvaluateChooser2::PostLoad

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 101 · prototype

```
void UK2Node_EvaluateChooser2::PostLoad()
```

[Разбор связанной реализации](symbols-0126.md#sym-125067)

<a id="sym-125108"></a>

## UK2Node_EvaluateChooser2::AllocateDefaultPins

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 105 · prototype

```
void UK2Node_EvaluateChooser2::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0126.md#sym-125062)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-125109"></a>

## UK2Node_EvaluateChooser2::GetNodeTitle

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 106 · prototype

```
FText UK2Node_EvaluateChooser2::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125063)

<a id="sym-125110"></a>

## UK2Node_EvaluateChooser2::ShouldShowNodeProperties

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 107 · function

```
bool UK2Node_EvaluateChooser2::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 107–107

```
107 Возвращает true
```

<a id="sym-125111"></a>

## UK2Node_EvaluateChooser2::PinConnectionListChanged

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 108 · prototype

```
void UK2Node_EvaluateChooser2::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0126.md#sym-125068)

<a id="sym-125112"></a>

## UK2Node_EvaluateChooser2::PinDefaultValueChanged

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 109 · prototype

```
void UK2Node_EvaluateChooser2::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0126.md#sym-125069)

<a id="sym-125113"></a>

## UK2Node_EvaluateChooser2::PinTypeChanged

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 110 · prototype

```
void UK2Node_EvaluateChooser2::PinTypeChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0126.md#sym-125070)

<a id="sym-125114"></a>

## UK2Node_EvaluateChooser2::GetTooltipText

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 111 · prototype

```
FText UK2Node_EvaluateChooser2::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125071)

<a id="sym-125115"></a>

## UK2Node_EvaluateChooser2::GetPinDisplayName

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 112 · prototype

```
FText UK2Node_EvaluateChooser2::GetPinDisplayName(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125064)

<a id="sym-125116"></a>

## UK2Node_EvaluateChooser2::PostPlacedNewNode

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 113 · prototype

```
void UK2Node_EvaluateChooser2::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-0126.md#sym-125065)

<a id="sym-125117"></a>

## UK2Node_EvaluateChooser2::IsNodePure

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 117 · function

```
bool UK2Node_EvaluateChooser2::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 117–117

```
117 Возвращает false
```

<a id="sym-125118"></a>

## UK2Node_EvaluateChooser2::NodeCausesStructuralBlueprintChange

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 118 · function

```
bool UK2Node_EvaluateChooser2::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 118–118

```
118 Возвращает true
```

<a id="sym-125119"></a>

## UK2Node_EvaluateChooser2::PostReconstructNode

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 119 · prototype

```
void UK2Node_EvaluateChooser2::PostReconstructNode()
```

[Разбор связанной реализации](symbols-0126.md#sym-125072)

<a id="sym-125120"></a>

## UK2Node_EvaluateChooser2::ExpandNode

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 120 · prototype

```
void UK2Node_EvaluateChooser2::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0126.md#sym-125073)

<a id="sym-125121"></a>

## UK2Node_EvaluateChooser2::DoPinsMatchForReconstruction

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 121 · prototype

```
ERedirectType UK2Node_EvaluateChooser2::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125074)

<a id="sym-125122"></a>

## UK2Node_EvaluateChooser2::IsConnectionDisallowed

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 122 · prototype

```
bool UK2Node_EvaluateChooser2::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125075)

<a id="sym-125123"></a>

## UK2Node_EvaluateChooser2::GetMenuActions

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 123 · prototype

```
void UK2Node_EvaluateChooser2::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125076)

<a id="sym-125124"></a>

## UK2Node_EvaluateChooser2::GetMenuCategory

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 124 · prototype

```
FText UK2Node_EvaluateChooser2::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125077)

<a id="sym-125125"></a>

## UK2Node_EvaluateChooser2::GetNodeRefreshPriority

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 125 · function

```
int32 UK2Node_EvaluateChooser2::GetNodeRefreshPriority() const
```

AST · строки 125–125

```
125 Возвращает EBaseNodeRefreshPriority::Low_UsesDependentWildcard
```

<a id="sym-125126"></a>

## UK2Node_EvaluateChooser2::PreloadRequiredAssets

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 126 · prototype

```
void UK2Node_EvaluateChooser2::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-0126.md#sym-125061)

<a id="sym-125127"></a>

## UK2Node_EvaluateChooser2::DestroyNode

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 128 · prototype

```
void UK2Node_EvaluateChooser2::DestroyNode()
```

[Разбор связанной реализации](symbols-0126.md#sym-125058)

<a id="sym-125128"></a>

## UK2Node_EvaluateChooser2::ChooserChanged

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 133 · prototype

```
void UK2Node_EvaluateChooser2::ChooserChanged()
```

[Разбор связанной реализации](symbols-0126.md#sym-125059)

<a id="sym-125129"></a>

## UK2Node_EvaluateChooser2::ResultTypeChanged

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 134 · prototype

```
void UK2Node_EvaluateChooser2::ResultTypeChanged(const UClass *)
```

[Разбор связанной реализации](symbols-0126.md#sym-125060)

<a id="sym-125130"></a>

## UK2Node_EvaluateChooser2::UnregisterChooserCallback

Plugins/Chooser/Source/ChooserUncooked/Private/EvaluateChooserNode.h, строка 135 · prototype

```
void UK2Node_EvaluateChooser2::UnregisterChooserCallback()
```

[Разбор связанной реализации](symbols-0126.md#sym-125055)

<a id="sym-125131"></a>

## UK2Node_GetChooserContextParameters::UK2Node_GetChooserContextParameters

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.cpp, строка 42 · function

```
UK2Node_GetChooserContextParameters::UK2Node_GetChooserContextParameters(const FObjectInitializer & ObjectInitializer)
```

AST · строки 42–46

```
43 Инициализирует — : Super(ObjectInitializer)
45 Записывает в NodeTooltip значение LOCTEXT("GetChooserParametersNodeTooltip", "Returns all chooser parameters from a ChooserEvaluationContext struct reference.")
```

<a id="sym-125132"></a>

## UK2Node_GetChooserContextParameters::UnregisterCallback

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.cpp, строка 48 · function

```
void UK2Node_GetChooserContextParameters::UnregisterCallback()
```

AST · строки 48–55

```
50 Если (CurrentCallbackObject)
52   Вызывает CurrentCallbackObject->OnContextClassChanged.RemoveAll(this)
53   Записывает в CurrentCallbackObject значение nullptr
```

<a id="sym-125133"></a>

## UK2Node_GetChooserContextParameters::BeginDestroy

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.cpp, строка 57 · function

```
void UK2Node_GetChooserContextParameters::BeginDestroy()
```

AST · строки 57–61

```
59 Вызывает UnregisterCallback()
60 Вызывает Super::BeginDestroy()
```

<a id="sym-125134"></a>

## UK2Node_GetChooserContextParameters::PostEditUndo

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.cpp, строка 63 · function

```
void UK2Node_GetChooserContextParameters::PostEditUndo()
```

AST · строки 63–67

```
65 Вызывает Super::PostEditUndo()
66 Вызывает ChooserSignatureChanged()
```

<a id="sym-125135"></a>

## UK2Node_GetChooserContextParameters::DestroyNode

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.cpp, строка 69 · function

```
void UK2Node_GetChooserContextParameters::DestroyNode()
```

AST · строки 69–73

```
71 Вызывает UnregisterCallback()
72 Вызывает Super::DestroyNode()
```

<a id="sym-125136"></a>

## UK2Node_GetChooserContextParameters::ChooserSignatureChanged

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.cpp, строка 76 · function

```
void UK2Node_GetChooserContextParameters::ChooserSignatureChanged()
```

AST · строки 76–91

```
78 Если (ChooserSignature != CurrentCallbackObject)
80   Вызывает UnregisterCallback()
82   Если (ChooserSignature)
84     Вызывает ChooserSignature->OnContextClassChanged.AddUObject(this, &UK2Node::ReconstructNode)
87   Записывает в CurrentCallbackObject значение ChooserSignature
89   Вызывает ReconstructNode()
```

<a id="sym-125137"></a>

## UK2Node_GetChooserContextParameters::PreloadRequiredAssets

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.cpp, строка 93 · function

```
void UK2Node_GetChooserContextParameters::PreloadRequiredAssets()
```

AST · строки 93–101

```
95 Если (ChooserSignature)
97   Вызывает ChooserSignature->ConditionalPreload()
100 Вызывает Super::PreloadRequiredAssets()
```

<a id="sym-125138"></a>

## UK2Node_GetChooserContextParameters::AllocateDefaultPins

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.cpp, строка 103 · function

```
void UK2Node_GetChooserContextParameters::AllocateDefaultPins()
```

AST · строки 103–154

```
105 Вызывает Super::AllocateDefaultPins()
107 Объявляет — FName ContextPinName("Context");
108 Если (!FindPin(ContextPinName, EGPD_Input))
111   Объявляет — FCreatePinParams StructContextPinCreationParams;
112   Записывает в StructContextPinCreationParams.bIsReference значение true
113   Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Struct, FChooserEvaluationContext::StaticStruct(), ContextPinName, StructContextPinCreationParams)
116 Если (ChooserSignature)
118   Объявляет — FCreatePinParams StructContextPinCreationParams;
119   Записывает в StructContextPinCreationParams.bIsReference значение true
121   Перебор — for (FInstancedStruct& ContextDataEntry : ChooserSignature->ContextData)
123     Если (ContextDataEntry.IsValid())
125       Объявляет — const UScriptStruct* EntryType = ContextDataEntry.GetScriptStruct();
126       Если (EntryType == FContextObjectTypeClass::StaticStruct())
128         Объявляет — const FContextObjectTypeClass& ClassContext = ContextDataEntry.Get<FContextObjectTypeClass>();
129         Если (UEdGraphPin* Pin = FindPin(ClassContext.Class.GetFName(), EGPD_Output))
131           Записывает в Pin->PinType.PinSubCategoryObject значение ClassContext.Class
133         Иначе
135           Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Object, ClassContext.Class, ClassContext.Class.GetFName())
138       Иначе
138         Если (EntryType == FContextObjectTypeStruct::StaticStruct())
140           Объявляет — const FContextObjectTypeStruct& StructContext = ContextDataEntry.Get<FContextObjectTypeStruct>();
142           Если (UEdGraphPin* Pin = FindPin(StructContext.Struct.GetFName(), EGPD_Output))
144             Записывает в Pin->PinType.PinSubCategoryObject значение StructContext.Struct
146           Иначе
148             Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Struct, StructContext.Struct, StructContext.Struct.GetFName(), StructContextPinCreationParams)
```

<a id="sym-125139"></a>

## UK2Node_GetChooserContextParameters::GetNodeTitle

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.cpp, строка 156 · function

```
FText UK2Node_GetChooserContextParameters::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

Возвращает результат LOCTEXT с аргументами "GetChooserContextParametersTitle", "Get Chooser Context Parameters". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–159

```
158 Возвращает LOCTEXT("GetChooserContextParametersTitle", "Get Chooser Context Parameters")
```

<a id="sym-125140"></a>

## UK2Node_GetChooserContextParameters::GetPinDisplayName

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.cpp, строка 161 · function

```
FText UK2Node_GetChooserContextParameters::GetPinDisplayName(const UEdGraphPin * Pin) const
```

AST · строки 161–168

```
163 Если (Pin->PinName == UEdGraphSchema_K2::PN_Execute)
165   Возвращает FText()
167 Возвращает FText::FromName(Pin->PinName)
```

<a id="sym-125141"></a>

## UK2Node_GetChooserContextParameters::PostEditChangeProperty

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.cpp, строка 170 · function

```
void UK2Node_GetChooserContextParameters::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 170–177

```
172 Если (PropertyChangedEvent.Property->GetName() == "ChooserSignature")
174   Вызывает ChooserSignatureChanged()
176 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-125142"></a>

## UK2Node_GetChooserContextParameters::PostLoad

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.cpp, строка 179 · function

```
void UK2Node_GetChooserContextParameters::PostLoad()
```

AST · строки 179–189

```
181 Вызывает Super::PostLoad()
183 Если (ChooserSignature)
185   Вызывает ChooserSignature->OnContextClassChanged.AddUObject(this, &UK2Node::ReconstructNode)
188 Записывает в CurrentCallbackObject значение ChooserSignature
```

<a id="sym-125143"></a>

## UK2Node_GetChooserContextParameters::PinConnectionListChanged

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.cpp, строка 191 · function

```
void UK2Node_GetChooserContextParameters::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 191–196

```
193 Вызывает Modify()
195 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-125144"></a>

## UK2Node_GetChooserContextParameters::PinDefaultValueChanged

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.cpp, строка 198 · function

```
void UK2Node_GetChooserContextParameters::PinDefaultValueChanged(UEdGraphPin * Pin)
```

Передаёт управление Super::PinDefaultValueChanged с аргументами Pin. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает Super::PinDefaultValueChanged(Pin)
```

<a id="sym-125145"></a>

## UK2Node_GetChooserContextParameters::PinTypeChanged

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.cpp, строка 203 · function

```
void UK2Node_GetChooserContextParameters::PinTypeChanged(UEdGraphPin * Pin)
```

Передаёт управление Super::PinTypeChanged с аргументами Pin. Сам вызов записан как отдельная инструкция.

AST · строки 203–206

```
205 Вызывает Super::PinTypeChanged(Pin)
```

<a id="sym-125146"></a>

## UK2Node_GetChooserContextParameters::GetTooltipText

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.cpp, строка 208 · function

```
FText UK2Node_GetChooserContextParameters::GetTooltipText() const
```

AST · строки 208–211

```
210 Возвращает NodeTooltip
```

<a id="sym-125147"></a>

## UK2Node_GetChooserContextParameters::PostReconstructNode

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.cpp, строка 213 · function

```
void UK2Node_GetChooserContextParameters::PostReconstructNode()
```

Передаёт управление Super::PostReconstructNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 213–216

```
215 Вызывает Super::PostReconstructNode()
```

<a id="sym-125148"></a>

## UK2Node_GetChooserContextParameters::ExpandNode

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.cpp, строка 218 · function

```
void UK2Node_GetChooserContextParameters::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 218–305

```
220 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
222 Объявляет — UEdGraphPin* ContextPin = FindPin(TEXT("Context"));
223 Вызывает check(ContextPin)
225 Если (ChooserSignature)
227   Объявляет — int ContextDataCount = ChooserSignature->ContextData.Num();
228   Цикл — for(int ContextDataIndex = 0; ContextDataIndex < ContextDataCount; ContextDataIndex++)
230     Объявляет — FInstancedStruct& ContextDataEntry = ChooserSignature->ContextData[ContextDataIndex];
231     Если (ContextDataEntry.IsValid())
233       Объявляет — const UScriptStruct* EntryType = ContextDataEntry.GetScriptStruct();
234       Если (EntryType == FContextObjectTypeClass::StaticStruct())
236         Объявляет — const FContextObjectTypeClass& ClassContext = ContextDataEntry.Get<FContextObjectTypeClass>();
237         Если (ClassContext.Class)
239           Если (UEdGraphPin* Pin = FindPin(ClassContext.Class.GetFName(), EGPD_Output))
241             Если (Pin->HasAnyConnections())
245               Объявляет — UK2Node_CallFunction* GetParameterFunction = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
246               Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(GetParameterFunction, this)
248               Вызывает GetParameterFunction->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, GetChooserObjectInput)))
249               Вызывает GetParameterFunction->AllocateDefaultPins()
250               Записывает в GetParameterFunction->FindPin(FName("Index"))->DefaultValue значение FString::FromInt(ContextDataIndex)
252               Объявляет — UEdGraphPin* ParameterContextPin = GetParameterFunction->FindPin(FName("Context"));
253               Вызывает CompilerContext.CopyPinLinksToIntermediate(*ContextPin, *ParameterContextPin)
255               Если (UEdGraphPin* OutputClassPin = GetParameterFunction->FindPin(TEXT("ObjectClass")))
258                 Вызывает GetParameterFunction->GetSchema()->TrySetDefaultObject(*OutputClassPin, ClassContext.Class)
261               Объявляет — UEdGraphPin* ValuePin = GetParameterFunction->GetReturnValuePin();
263               Вызывает CompilerContext.MovePinLinksToIntermediate(*Pin, *ValuePin)
268       Иначе
268         Если (EntryType == FContextObjectTypeStruct::StaticStruct())
270           Объявляет — const FContextObjectTypeStruct& StructContext = ContextDataEntry.Get<FContextObjectTypeStruct>();
271           Если (StructContext.Struct)
273             Если (UEdGraphPin* Pin = FindPin(StructContext.Struct.GetFName(), EGPD_Output))
275               Если (Pin->HasAnyConnections())
279                 Объявляет — UK2Node_CallFunction* GetStructFunction = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
280                 Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(GetStructFunction, this)
282                 Вызывает GetStructFunction->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, GetChooserStructOutput)))
283                 Вызывает GetStructFunction->AllocateDefaultPins()
284                 Записывает в GetStructFunction->FindPin(FName("Index"))->DefaultValue значение FString::FromInt(ContextDataIndex)
286                 Объявляет — UEdGraphPin* StructContextPin = GetStructFunction->FindPin(FName("Context"));
287                 Вызывает CompilerContext.CopyPinLinksToIntermediate(*ContextPin, *StructContextPin)
289                 Объявляет — UEdGraphPin* ValuePin = GetStructFunction->FindPin(FName("Value"));
291                 Записывает в ValuePin->PinType.PinCategory значение UEdGraphSchema_K2::PC_Struct
292                 Записывает в ValuePin->PinType.PinSubCategoryObject значение StructContext.Struct
294                 Вызывает CompilerContext.MovePinLinksToIntermediate(*Pin, *ValuePin)
304 Вызывает BreakAllNodeLinks()
```

<a id="sym-125149"></a>

## UK2Node_GetChooserContextParameters::DoPinsMatchForReconstruction

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.cpp, строка 307 · function

```
UK2Node::ERedirectType UK2Node_GetChooserContextParameters::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

AST · строки 307–350

```
309 Объявляет — ERedirectType RedirectType = ERedirectType_None;
312 Если (NewPin->PinName.ToString().Equals(OldPin->PinName.ToString(), ESearchCase::CaseSensitive))
315   Объявляет — UEdGraph* OuterGraph = GetGraph();
316   Если ( OuterGraph && OuterGraph->Schema )
318     Объявляет — const UEdGraphSchema_K2* K2Schema = Cast<const UEdGraphSchema_K2>(GetSchema());
319     Если ( !K2Schema || K2Schema->IsSelfPin(*NewPin) || K2Schema->ArePinTypesCompatible(OldPin->PinType, NewPin->PinType) )
321       Записывает в RedirectType значение ERedirectType_Name
323     Иначе
325       Записывает в RedirectType значение ERedirectType_None
329 Иначе
332   Если (UK2Node* Node = Cast<UK2Node>(NewPin->GetOwningNode()))
335     Объявляет — TArray<FString> OldPinNames;
336     Вызывает GetRedirectPinNames(*OldPin, OldPinNames)
338     Объявляет — FName NewPinName;
339     Записывает в RedirectType значение ShouldRedirectParam(OldPinNames, /*out*/ NewPinName, Node)
342     Если ((RedirectType != ERedirectType_None) && (!NewPin->PinName.ToString().Equals(NewPinName.ToString(), ESearchCase::CaseSensitive)))
344       Записывает в RedirectType значение ERedirectType_None
349 Возвращает RedirectType
```

<a id="sym-125150"></a>

## UK2Node_GetChooserContextParameters::IsConnectionDisallowed

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.cpp, строка 352 · function

```
bool UK2Node_GetChooserContextParameters::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

Возвращает результат Super::IsConnectionDisallowed с аргументами MyPin, OtherPin, OutReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 352–355

```
354 Возвращает Super::IsConnectionDisallowed(MyPin, OtherPin, OutReason)
```

<a id="sym-125151"></a>

## UK2Node_GetChooserContextParameters::GetMenuActions

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.cpp, строка 357 · function

```
void UK2Node_GetChooserContextParameters::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 357–375

```
363 Объявляет — UClass* ActionKey = GetClass();
368 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
370   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
371   Вызывает check(NodeSpawner != nullptr)
373   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-125152"></a>

## UK2Node_GetChooserContextParameters::GetMenuCategory

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.cpp, строка 377 · function

```
FText UK2Node_GetChooserContextParameters::GetMenuCategory() const
```

Возвращает результат FEditorCategoryUtils::GetCommonCategory с аргументами FCommonEditorCategory::Animation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–380

```
379 Возвращает FEditorCategoryUtils::GetCommonCategory(FCommonEditorCategory::Animation)
```

<a id="sym-125153"></a>

## UK2Node_GetChooserContextParameters::BeginDestroy

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.h, строка 27 · prototype

```
void UK2Node_GetChooserContextParameters::BeginDestroy()
```

[Разбор связанной реализации](symbols-0126.md#sym-125133)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-125154"></a>

## UK2Node_GetChooserContextParameters::PostEditUndo

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.h, строка 28 · prototype

```
void UK2Node_GetChooserContextParameters::PostEditUndo()
```

[Разбор связанной реализации](symbols-0126.md#sym-125134)

<a id="sym-125155"></a>

## UK2Node_GetChooserContextParameters::PostEditChangeProperty

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.h, строка 29 · prototype

```
void UK2Node_GetChooserContextParameters::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0126.md#sym-125141)

<a id="sym-125156"></a>

## UK2Node_GetChooserContextParameters::PostLoad

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.h, строка 30 · prototype

```
void UK2Node_GetChooserContextParameters::PostLoad()
```

[Разбор связанной реализации](symbols-0126.md#sym-125142)

<a id="sym-125157"></a>

## UK2Node_GetChooserContextParameters::AllocateDefaultPins

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.h, строка 34 · prototype

```
void UK2Node_GetChooserContextParameters::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0126.md#sym-125138)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-125158"></a>

## UK2Node_GetChooserContextParameters::GetNodeTitle

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.h, строка 35 · prototype

```
FText UK2Node_GetChooserContextParameters::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125139)

<a id="sym-125159"></a>

## UK2Node_GetChooserContextParameters::ShouldShowNodeProperties

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.h, строка 36 · function

```
bool UK2Node_GetChooserContextParameters::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-125160"></a>

## UK2Node_GetChooserContextParameters::PinConnectionListChanged

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.h, строка 37 · prototype

```
void UK2Node_GetChooserContextParameters::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0126.md#sym-125143)

<a id="sym-125161"></a>

## UK2Node_GetChooserContextParameters::PinDefaultValueChanged

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.h, строка 38 · prototype

```
void UK2Node_GetChooserContextParameters::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0126.md#sym-125144)

<a id="sym-125162"></a>

## UK2Node_GetChooserContextParameters::PinTypeChanged

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.h, строка 39 · prototype

```
void UK2Node_GetChooserContextParameters::PinTypeChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0126.md#sym-125145)

<a id="sym-125163"></a>

## UK2Node_GetChooserContextParameters::GetTooltipText

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.h, строка 40 · prototype

```
FText UK2Node_GetChooserContextParameters::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125146)

<a id="sym-125164"></a>

## UK2Node_GetChooserContextParameters::GetPinDisplayName

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.h, строка 41 · prototype

```
FText UK2Node_GetChooserContextParameters::GetPinDisplayName(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125140)

<a id="sym-125165"></a>

## UK2Node_GetChooserContextParameters::IsNodePure

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.h, строка 45 · function

```
bool UK2Node_GetChooserContextParameters::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-125166"></a>

## UK2Node_GetChooserContextParameters::NodeCausesStructuralBlueprintChange

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.h, строка 46 · function

```
bool UK2Node_GetChooserContextParameters::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-125167"></a>

## UK2Node_GetChooserContextParameters::PostReconstructNode

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.h, строка 47 · prototype

```
void UK2Node_GetChooserContextParameters::PostReconstructNode()
```

[Разбор связанной реализации](symbols-0126.md#sym-125147)

<a id="sym-125168"></a>

## UK2Node_GetChooserContextParameters::ExpandNode

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.h, строка 48 · prototype

```
void UK2Node_GetChooserContextParameters::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0126.md#sym-125148)

<a id="sym-125169"></a>

## UK2Node_GetChooserContextParameters::DoPinsMatchForReconstruction

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.h, строка 49 · prototype

```
ERedirectType UK2Node_GetChooserContextParameters::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125149)

<a id="sym-125170"></a>

## UK2Node_GetChooserContextParameters::IsConnectionDisallowed

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.h, строка 50 · prototype

```
bool UK2Node_GetChooserContextParameters::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125150)

<a id="sym-125171"></a>

## UK2Node_GetChooserContextParameters::GetMenuActions

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.h, строка 51 · prototype

```
void UK2Node_GetChooserContextParameters::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125151)

<a id="sym-125172"></a>

## UK2Node_GetChooserContextParameters::GetMenuCategory

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.h, строка 52 · prototype

```
FText UK2Node_GetChooserContextParameters::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125152)

<a id="sym-125173"></a>

## UK2Node_GetChooserContextParameters::GetNodeRefreshPriority

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.h, строка 53 · function

```
int32 UK2Node_GetChooserContextParameters::GetNodeRefreshPriority() const
```

AST · строки 53–53

```
53 Возвращает EBaseNodeRefreshPriority::Low_UsesDependentWildcard
```

<a id="sym-125174"></a>

## UK2Node_GetChooserContextParameters::PreloadRequiredAssets

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.h, строка 54 · prototype

```
void UK2Node_GetChooserContextParameters::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-0126.md#sym-125137)

<a id="sym-125175"></a>

## UK2Node_GetChooserContextParameters::DestroyNode

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.h, строка 56 · prototype

```
void UK2Node_GetChooserContextParameters::DestroyNode()
```

[Разбор связанной реализации](symbols-0126.md#sym-125135)

<a id="sym-125176"></a>

## UK2Node_GetChooserContextParameters::ChooserSignatureChanged

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.h, строка 60 · prototype

```
void UK2Node_GetChooserContextParameters::ChooserSignatureChanged()
```

[Разбор связанной реализации](symbols-0126.md#sym-125136)

<a id="sym-125177"></a>

## UK2Node_GetChooserContextParameters::UnregisterCallback

Plugins/Chooser/Source/ChooserUncooked/Private/GetChooserContextParametersNode.h, строка 61 · prototype

```
void UK2Node_GetChooserContextParameters::UnregisterCallback()
```

[Разбор связанной реализации](symbols-0126.md#sym-125132)

<a id="sym-125178"></a>

## UAnimGraphNode_ChooserPlayer::Serialize

Plugins/Chooser/Source/ChooserUncooked/Public/AnimGraphNode_ChooserPlayer.h, строка 21 · prototype

```
void UAnimGraphNode_ChooserPlayer::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0126.md#sym-125016)

Комментарий исходника

```
UObject interface
```

<a id="sym-125179"></a>

## UAnimGraphNode_ChooserPlayer::GetContextData

Plugins/Chooser/Source/ChooserUncooked/Public/AnimGraphNode_ChooserPlayer.h, строка 28 · function

```
TConstArrayView<FInstancedStruct> UAnimGraphNode_ChooserPlayer::GetContextData() const
```

AST · строки 28–28

```
28 Возвращает Node.ChooserContextDefinition
```

<a id="sym-125180"></a>

## UAnimGraphNode_ChooserPlayer::PostPlacedNewNode

Plugins/Chooser/Source/ChooserUncooked/Public/AnimGraphNode_ChooserPlayer.h, строка 32 · prototype

```
void UAnimGraphNode_ChooserPlayer::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-0126.md#sym-125017)

Комментарий исходника

```
UEdGraphNode interface
```

<a id="sym-125181"></a>

## UAnimGraphNode_ChooserPlayer::PostPasteNode

Plugins/Chooser/Source/ChooserUncooked/Public/AnimGraphNode_ChooserPlayer.h, строка 33 · prototype

```
void UAnimGraphNode_ChooserPlayer::PostPasteNode()
```

[Разбор связанной реализации](symbols-0126.md#sym-125018)

<a id="sym-125182"></a>

## UAnimGraphNode_ChooserPlayer::GetNodeTitleColor

Plugins/Chooser/Source/ChooserUncooked/Public/AnimGraphNode_ChooserPlayer.h, строка 34 · prototype

```
FLinearColor UAnimGraphNode_ChooserPlayer::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125019)

<a id="sym-125183"></a>

## UAnimGraphNode_ChooserPlayer::GetTooltipText

Plugins/Chooser/Source/ChooserUncooked/Public/AnimGraphNode_ChooserPlayer.h, строка 35 · prototype

```
FText UAnimGraphNode_ChooserPlayer::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125020)

<a id="sym-125184"></a>

## UAnimGraphNode_ChooserPlayer::GetNodeTitle

Plugins/Chooser/Source/ChooserUncooked/Public/AnimGraphNode_ChooserPlayer.h, строка 36 · prototype

```
FText UAnimGraphNode_ChooserPlayer::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125021)

<a id="sym-125185"></a>

## UAnimGraphNode_ChooserPlayer::GetMenuCategory

Plugins/Chooser/Source/ChooserUncooked/Public/AnimGraphNode_ChooserPlayer.h, строка 37 · prototype

```
FText UAnimGraphNode_ChooserPlayer::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125022)

<a id="sym-125186"></a>

## UAnimGraphNode_ChooserPlayer::ValidateAnimNodeDuringCompilation

Plugins/Chooser/Source/ChooserUncooked/Public/AnimGraphNode_ChooserPlayer.h, строка 38 · prototype

```
void UAnimGraphNode_ChooserPlayer::ValidateAnimNodeDuringCompilation(USkeleton * ForSkeleton,FCompilerResultsLog & MessageLog)
```

[Разбор связанной реализации](symbols-0126.md#sym-125023)

<a id="sym-125187"></a>

## UAnimGraphNode_ChooserPlayer::GetBlendStackNode

Plugins/Chooser/Source/ChooserUncooked/Public/AnimGraphNode_ChooserPlayer.h, строка 41 · function

```
FAnimNode_BlendStack_Standalone * UAnimGraphNode_ChooserPlayer::GetBlendStackNode() const
```

AST · строки 41–41

```
41 Возвращает (FAnimNode_BlendStack_Standalone*)(&Node)
```

<a id="sym-125188"></a>

## UAnimGraphNode_ChooserPlayer::CustomizeDetails

Plugins/Chooser/Source/ChooserUncooked/Public/AnimGraphNode_ChooserPlayer.h, строка 44 · prototype

```
void UAnimGraphNode_ChooserPlayer::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0126.md#sym-125024)

Комментарий исходника

```
UAnimGraphNode_Base interface
```

<a id="sym-125189"></a>

## UAnimGraphNode_ChooserPlayer::GetOutputLinkAttributes

Plugins/Chooser/Source/ChooserUncooked/Public/AnimGraphNode_ChooserPlayer.h, строка 45 · prototype

```
void UAnimGraphNode_ChooserPlayer::GetOutputLinkAttributes(FNodeAttributeArray & OutAttributes) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125025)

<a id="sym-125190"></a>

## UAnimGraphNode_ChooserPlayer::UpdateContextData

Plugins/Chooser/Source/ChooserUncooked/Public/AnimGraphNode_ChooserPlayer.h, строка 50 · prototype

```
void UAnimGraphNode_ChooserPlayer::UpdateContextData()
```

[Разбор связанной реализации](symbols-0126.md#sym-125015)

<a id="sym-125191"></a>

## FProxyTableContextProperty::GetValue

Plugins/Chooser/Source/ProxyTable/Internal/LookupProxy.h, строка 25 · prototype

```
UE_API bool FProxyTableContextProperty::GetValue(FChooserEvaluationContext & Context,const UProxyTable * & OutResult) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125210)

<a id="sym-125192"></a>

## FProxyTableContextProperty::CHOOSER_PARAMETER_BOILERPLATE

Plugins/Chooser/Source/ProxyTable/Internal/LookupProxy.h, строка 27 · prototype

```
FProxyTableContextProperty::CHOOSER_PARAMETER_BOILERPLATE()
```

[Одноимённые определения макроса](macros.md#macro-186)

<a id="sym-125193"></a>

## FLookupProxy::ChooseMulti

Plugins/Chooser/Source/ProxyTable/Internal/LookupProxy.h, строка 34 · prototype

```
UE_API EIteratorStatus FLookupProxy::ChooseMulti(FChooserEvaluationContext & Context,FObjectChooserIteratorCallback Callback) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125204)

<a id="sym-125194"></a>

## FLookupProxy::ChooseObject

Plugins/Chooser/Source/ProxyTable/Internal/LookupProxy.h, строка 35 · prototype

```
UE_API UObject * FLookupProxy::ChooseObject(FChooserEvaluationContext & Context) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125205)

<a id="sym-125195"></a>

## FLookupProxy::FLookupProxy

Plugins/Chooser/Source/ProxyTable/Internal/LookupProxy.h, строка 37 · prototype

```
UE_API FLookupProxy::FLookupProxy()
```

[Разбор связанной реализации](symbols-0126.md#sym-125203)

<a id="sym-125196"></a>

## FLookupProxy::Compile

Plugins/Chooser/Source/ProxyTable/Internal/LookupProxy.h, строка 39 · prototype

```
UE_API void FLookupProxy::Compile(IHasContextClass * HasContext,bool bForce)
```

[Разбор связанной реализации](symbols-0126.md#sym-125211)

<a id="sym-125197"></a>

## FLookupProxy::HasCompileErrors

Plugins/Chooser/Source/ProxyTable/Internal/LookupProxy.h, строка 40 · prototype

```
UE_API bool FLookupProxy::HasCompileErrors(FText & Message)
```

[Разбор связанной реализации](symbols-0126.md#sym-125212)

<a id="sym-125198"></a>

## FLookupProxy::GetDebugName

Plugins/Chooser/Source/ProxyTable/Internal/LookupProxy.h, строка 42 · prototype

```
UE_API void FLookupProxy::GetDebugName(FString & OutName) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125213)

<a id="sym-125199"></a>

## FLookupProxyWithOverrideTable::ChooseMulti

Plugins/Chooser/Source/ProxyTable/Internal/LookupProxy.h, строка 57 · prototype

```
UE_API EIteratorStatus FLookupProxyWithOverrideTable::ChooseMulti(FChooserEvaluationContext & ContextData,FObjectChooserSoftObjectIteratorCallback Callback) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125208)

<a id="sym-125200"></a>

## FLookupProxyWithOverrideTable::ChooseMulti

Plugins/Chooser/Source/ProxyTable/Internal/LookupProxy.h, строка 58 · prototype

```
UE_API EIteratorStatus FLookupProxyWithOverrideTable::ChooseMulti(FChooserEvaluationContext & Context,FObjectChooserIteratorCallback Callback) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125209)

<a id="sym-125201"></a>

## FLookupProxyWithOverrideTable::ChooseObject

Plugins/Chooser/Source/ProxyTable/Internal/LookupProxy.h, строка 59 · prototype

```
UE_API UObject * FLookupProxyWithOverrideTable::ChooseObject(FChooserEvaluationContext & Context) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125206)

<a id="sym-125202"></a>

## FLookupProxyWithOverrideTable::ChooseObject

Plugins/Chooser/Source/ProxyTable/Internal/LookupProxy.h, строка 60 · prototype

```
UE_API void FLookupProxyWithOverrideTable::ChooseObject(FChooserEvaluationContext & Context,TSoftObjectPtr<UObject> & Result) const
```

Реализация для этой записи пока не установлена.

<a id="sym-125203"></a>

## FLookupProxy::FLookupProxy

Plugins/Chooser/Source/ProxyTable/Private/LookupProxy.cpp, строка 9 · function

```
FLookupProxy::FLookupProxy()
```

AST · строки 9–12

```
11 Вызывает ProxyTable.InitializeAs(FProxyTableContextProperty::StaticStruct())
```

<a id="sym-125204"></a>

## FLookupProxy::ChooseMulti

Plugins/Chooser/Source/ProxyTable/Private/LookupProxy.cpp, строка 14 · function

```
FObjectChooserBase::EIteratorStatus FLookupProxy::ChooseMulti(FChooserEvaluationContext & Context,FObjectChooserIteratorCallback Callback) const
```

AST · строки 14–35

```
16 Если (Proxy)
18   Вызывает VALIDATE_CHOOSER_CONTEXT(Proxy, Proxy->ContextData, Context)
20   Если (const FChooserParameterProxyTableBase* ProxyTableParameter = ProxyTable.GetPtr<FChooserParameterProxyTableBase>())
22     Объявляет — const UProxyTable* Table = nullptr;
23     Если (ProxyTableParameter->GetValue(Context, Table))
25       Если (Table)
27         Возвращает Table->FindProxyObjectMulti(Proxy->Guid, Context, Callback)
32   Возвращает Proxy->FindProxyObjectMulti(Context, Callback)
34 Возвращает FObjectChooserBase::EIteratorStatus::Failed
```

<a id="sym-125205"></a>

## FLookupProxy::ChooseObject

Plugins/Chooser/Source/ProxyTable/Private/LookupProxy.cpp, строка 37 · function

```
UObject * FLookupProxy::ChooseObject(FChooserEvaluationContext & Context) const
```

AST · строки 37–57

```
39 Если (Proxy)
41   Вызывает VALIDATE_CHOOSER_CONTEXT(Proxy, Proxy->ContextData, Context)
42   Если (const FChooserParameterProxyTableBase* ProxyTableParameter = ProxyTable.GetPtr<FChooserParameterProxyTableBase>())
44     Объявляет — const UProxyTable* Table = nullptr;
45     Если (ProxyTableParameter->GetValue(Context, Table))
47       Если (Table)
49         Возвращает Table->FindProxyObject(Proxy->Guid, Context)
54   Возвращает Proxy->FindProxyObject(Context)
56 Возвращает nullptr
```

<a id="sym-125206"></a>

## FLookupProxyWithOverrideTable::ChooseObject

Plugins/Chooser/Source/ProxyTable/Private/LookupProxy.cpp, строка 59 · function

```
UObject * FLookupProxyWithOverrideTable::ChooseObject(FChooserEvaluationContext & Context) const
```

AST · строки 59–66

```
61 Если (Proxy && OverrideProxyTable)
63   Возвращает OverrideProxyTable->FindProxyObject(Proxy->Guid, Context)
65 Возвращает nullptr
```

<a id="sym-125207"></a>

## FLookupProxyWithOverrideTable::ChooseObject

Plugins/Chooser/Source/ProxyTable/Private/LookupProxy.cpp, строка 68 · function

```
void FLookupProxyWithOverrideTable::ChooseObject(FChooserEvaluationContext & Context,TSoftObjectPtr<> & Result) const
```

AST · строки 68–74

```
70 Если (Proxy && OverrideProxyTable)
72   Вызывает OverrideProxyTable->FindProxyObject(Proxy->Guid, Context, Result)
```

<a id="sym-125208"></a>

## FLookupProxyWithOverrideTable::ChooseMulti

Plugins/Chooser/Source/ProxyTable/Private/LookupProxy.cpp, строка 76 · function

```
FObjectChooserBase::EIteratorStatus FLookupProxyWithOverrideTable::ChooseMulti(FChooserEvaluationContext & Context,FObjectChooserSoftObjectIteratorCallback Callback) const
```

AST · строки 76–84

```
79 Если (Proxy && OverrideProxyTable)
81   Возвращает OverrideProxyTable->FindProxyObjectMulti(Proxy->Guid, Context, Callback)
83 Возвращает FObjectChooserBase::EIteratorStatus::Failed
```

<a id="sym-125209"></a>

## FLookupProxyWithOverrideTable::ChooseMulti

Plugins/Chooser/Source/ProxyTable/Private/LookupProxy.cpp, строка 86 · function

```
FObjectChooserBase::EIteratorStatus FLookupProxyWithOverrideTable::ChooseMulti(FChooserEvaluationContext & Context,FObjectChooserIteratorCallback Callback) const
```

AST · строки 86–93

```
88 Если (Proxy && OverrideProxyTable)
90   Возвращает OverrideProxyTable->FindProxyObjectMulti(Proxy->Guid, Context, Callback)
92 Возвращает FObjectChooserBase::EIteratorStatus::Failed
```

<a id="sym-125210"></a>

## FProxyTableContextProperty::GetValue

Plugins/Chooser/Source/ProxyTable/Private/LookupProxy.cpp, строка 95 · function

```
bool FProxyTableContextProperty::GetValue(FChooserEvaluationContext & Context,const UProxyTable * & OutResult) const
```

AST · строки 95–107

```
97 Объявляет — UProxyTable** ProxyTableReference;
98 Если (Binding.GetValuePtr(Context, ProxyTableReference))
100   Записывает в OutResult значение *ProxyTableReference
101   Возвращает true
103 Иначе
105   Возвращает false
```

<a id="sym-125211"></a>

## FLookupProxy::Compile

Plugins/Chooser/Source/ProxyTable/Private/LookupProxy.cpp, строка 109 · function

```
void FLookupProxy::Compile(IHasContextClass * HasContext,bool bForce)
```

AST · строки 109–119

```
111 Если (Proxy)
113   Если (FChooserParameterBase* ProxyTableParam = ProxyTable.GetMutablePtr<FChooserParameterBase>())
116     Вызывает ProxyTableParam->Compile(HasContext, bForce)
```

<a id="sym-125212"></a>

## FLookupProxy::HasCompileErrors

Plugins/Chooser/Source/ProxyTable/Private/LookupProxy.cpp, строка 121 · function

```
bool FLookupProxy::HasCompileErrors(FText & Message)
```

AST · строки 121–149

```
123 Если (Proxy)
125   Если (FChooserParameterBase* ProxyTableParam = ProxyTable.GetMutablePtr<FChooserParameterBase>())
127     Объявляет — FText BindingMessage;
128     Если (ProxyTableParam->HasCompileErrors(BindingMessage))
130       Записывает в Message значение FText::Format(NSLOCTEXT("LookupProxy", "LookupProxyBinding", "LookupProxy: ProxyTable Reference - {0}"), BindingMessage)
131       Возвращает true
133     Иначе
135       Возвращает false
138   Иначе
140     Записывает в Message значение NSLOCTEXT("LookupProxy", "NoParameter", "LookupProxy: No Proxy Table parameter bound")
141     Возвращает true
144 Иначе
146   Записывает в Message значение NSLOCTEXT("LookupProxy", "NoProxy", "LookupProxy: Proxy Asset is not set")
147   Возвращает true
```

<a id="sym-125213"></a>

## FLookupProxy::GetDebugName

Plugins/Chooser/Source/ProxyTable/Private/LookupProxy.cpp, строка 152 · function

```
void FLookupProxy::GetDebugName(FString & OutName) const
```

AST · строки 152–158

```
154 Если (Proxy)
156   Записывает в OutName значение Proxy.GetName()
```

<a id="sym-125214"></a>

## UProxyAsset::GetAssetRegistryTags

Plugins/Chooser/Source/ProxyTable/Private/ProxyAsset.cpp, строка 14 · function

```
void UProxyAsset::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 14–24

```
16 Объявляет — FString ResultTypeName;
17 Если (Type)
19   Записывает в ResultTypeName значение Type.GetName()
21 Вызывает Context.AddTag(FAssetRegistryTag(TypeTagName, ResultTypeName, FAssetRegistryTag::TT_Alphabetical))
23 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-125215"></a>

## UProxyAsset::PostEditUndo

Plugins/Chooser/Source/ProxyTable/Private/ProxyAsset.cpp, строка 27 · function

```
void UProxyAsset::PostEditUndo()
```

AST · строки 27–39

```
29 Вызывает UObject::PostEditUndo()
31 Если (CachedPreviousType != Type || CachedPreviousResultType != ResultType)
33   Вызывает OnTypeChanged.Broadcast(Type)
34   Записывает в CachedPreviousType значение Type
35   Записывает в CachedPreviousResultType значение ResultType
38 Вызывает OnContextClassChanged.Broadcast()
```

<a id="sym-125216"></a>

## UProxyAsset::PostEditChangeProperty

Plugins/Chooser/Source/ProxyTable/Private/ProxyAsset.cpp, строка 41 · function

```
void UProxyAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 41–67

```
43 Вызывает UObject::PostEditChangeProperty(PropertyChangedEvent)
45 Объявляет — static FName TypeName = "Type";
46 Объявляет — static FName ResultTypeName = "ResultType";
47 Если (PropertyChangedEvent.Property->GetName() == TypeName)
49   Если (CachedPreviousType != Type)
51     Вызывает OnTypeChanged.Broadcast(Type)
53   Записывает в CachedPreviousType значение Type
55 Иначе
55   Если (PropertyChangedEvent.Property->GetName() == ResultTypeName)
57     Если (CachedPreviousResultType != ResultType)
59       Вызывает OnTypeChanged.Broadcast(Type)
60       Записывает в CachedPreviousResultType значение ResultType
63   Иначе
65     Вызывает OnContextClassChanged.Broadcast()
```

<a id="sym-125217"></a>

## UProxyAsset::Serialize

Plugins/Chooser/Source/ProxyTable/Private/ProxyAsset.cpp, строка 76 · function

```
void UProxyAsset::Serialize(FArchive & Ar)
```

AST · строки 76–101

```
78 Вызывает Super::Serialize(Ar)
80 Ветка препроцессора — #if WITH_EDITORONLY_DATA
81   Если (Ar.IsLoading())
83     Если (ContextClass_DEPRECATED)
85       Вызывает ContextData.SetNum(1)
86       Вызывает ContextData[0].InitializeAs<FContextObjectTypeClass>()
87       Объявляет — FContextObjectTypeClass& Context = ContextData[0].GetMutable<FContextObjectTypeClass>();
88       Записывает в Context.Class значение ContextClass_DEPRECATED
89       Записывает в Context.Direction значение EContextObjectDirection::ReadWrite
90       Записывает в ContextClass_DEPRECATED значение nullptr
93     Если (!Guid.IsValid())
96       Записывает в Guid.A значение GetTypeHash(GetName())
97       Записывает в Guid.B значение GetTypeHash(GetPackage()->GetPathName())
```

<a id="sym-125218"></a>

## UProxyAsset::PostLoad

Plugins/Chooser/Source/ProxyTable/Private/ProxyAsset.cpp, строка 103 · function

```
void UProxyAsset::PostLoad()
```

AST · строки 103–111

```
105 Вызывает Super::PostLoad()
107 Ветка препроцессора — #if WITH_EDITOR
108   Записывает в CachedPreviousType значение Type
109   Записывает в CachedPreviousResultType значение ResultType
```

<a id="sym-125219"></a>

## UProxyAsset::PostDuplicate

Plugins/Chooser/Source/ProxyTable/Private/ProxyAsset.cpp, строка 113 · function

```
void UProxyAsset::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 113–121

```
115 Вызывает UObject::PostDuplicate(DuplicateMode)
116 Если (DuplicateMode == EDuplicateMode::Normal)
119   Записывает в Guid значение FGuid::NewGuid()
```

<a id="sym-125220"></a>

## UProxyAsset::UProxyAsset

Plugins/Chooser/Source/ProxyTable/Private/ProxyAsset.cpp, строка 125 · function

```
UProxyAsset::UProxyAsset(const FObjectInitializer & Initializer)
```

AST · строки 125–128

```
126 Инициализирует — : Super(Initializer)
127 Пустое тело функции.
```

<a id="sym-125221"></a>

## UProxyAsset::FindProxyObject

Plugins/Chooser/Source/ProxyTable/Private/ProxyAsset.cpp, строка 130 · function

```
UObject * UProxyAsset::FindProxyObject(FChooserEvaluationContext & Context) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 130–133

```
132 Возвращает nullptr
```

<a id="sym-125222"></a>

## UProxyAsset::FindProxyObjectMulti

Plugins/Chooser/Source/ProxyTable/Private/ProxyAsset.cpp, строка 135 · function

```
FObjectChooserBase::EIteratorStatus UProxyAsset::FindProxyObjectMulti(FChooserEvaluationContext & Context,FObjectChooserBase::FObjectChooserIteratorCallback Callback) const
```

AST · строки 135–138

```
137 Возвращает FObjectChooserBase::EIteratorStatus::Failed
```

<a id="sym-125223"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Chooser/Source/ProxyTable/Private/ProxyTable.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogProxyTable,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-125224"></a>

## FProxyEntry::GetGuid

Plugins/Chooser/Source/ProxyTable/Private/ProxyTable.cpp, строка 19 · function

```
const FGuid FProxyEntry::GetGuid() const
```

AST · строки 19–35

```
21 Если (Proxy)
23   Возвращает Proxy->Guid
25 Иначе
28   Объявляет — FGuid Guid;
29   Если (Key != NAME_None)
31     Записывает в Guid.A значение GetTypeHash(WriteToString<128>(Key).ToView())
33   Возвращает Guid
```

<a id="sym-125225"></a>

## FProxyEntry::operator ==

Plugins/Chooser/Source/ProxyTable/Private/ProxyTable.cpp, строка 38 · function

```
bool FProxyEntry::operator ==(const FProxyEntry & Other) const
```

AST · строки 38–41

```
40 Возвращает GetGuid() == Other.GetGuid()
```

<a id="sym-125226"></a>

## FProxyEntry::operator <

Plugins/Chooser/Source/ProxyTable/Private/ProxyTable.cpp, строка 44 · function

```
bool FProxyEntry::operator <(const FProxyEntry & Other) const
```

AST · строки 44–47

```
46 Возвращает GetGuid() < Other.GetGuid()
```

<a id="sym-125227"></a>

## BuildRuntimeDataRecursive

Plugins/Chooser/Source/ProxyTable/Private/ProxyTable.cpp, строка 52 · function

```
void BuildRuntimeDataRecursive(UProxyTable * RootTable,UProxyTable * Table,TArray<FProxyEntry> & OutEntriesArray,TArray<TWeakObjectPtr<UProxyTable>> & OutDependencies)
```

AST · строки 52–106

```
54 Если (Table == nullptr)
56   Завершает вызов без значения
59 Если (Table != RootTable)
61   Вызывает OutDependencies.Add(Table)
64 Перебор — for (const FProxyEntry& Entry : Table->Entries)
66   Если (Entry.Proxy)
68     Вызывает Entry.Proxy->ConditionalPostLoad()
71   Объявляет — int32 FoundIndex = OutEntriesArray.Find(Entry);
72   Если (FoundIndex == INDEX_NONE)
74     Вызывает OutEntriesArray.Add(Entry)
76   Иначе
79     Если (Entry.Proxy && OutEntriesArray[FoundIndex].Proxy)
81       Если (Entry.Proxy != OutEntriesArray[FoundIndex].Proxy)
83         Вызывает UE_LOGF(LogProxyTable, Error, "Proxy Assets %ls, and %ls have the same Guid. They may have been duplicated outside the editor.", *Entry.Proxy.GetName(), *OutEntriesArray[FoundIndex].Proxy.GetName())
87     Иначе
90       Если (Entry.Key != OutEntriesArray[FoundIndex].Key)
92         Вызывает UE_LOGF(LogProxyTable, Error, "Proxy Key %ls, and %ls have the same Hash.", *Entry.Key.ToString(), *OutEntriesArray[FoundIndex].Key.ToString())
99 Перебор — for (const TObjectPtr<UProxyTable>& ParentTable : Table->InheritEntriesFrom)
101   Если (!OutDependencies.Contains(ParentTable))
103     Вызывает BuildRuntimeDataRecursive(RootTable, ParentTable, OutEntriesArray, OutDependencies)
```

<a id="sym-125228"></a>

## UProxyTable::BuildRuntimeData

Plugins/Chooser/Source/ProxyTable/Private/ProxyTable.cpp, строка 108 · function

```
void UProxyTable::BuildRuntimeData()
```

AST · строки 108–153

```
111 Перебор — for (TWeakObjectPtr<UProxyTable> Dependency : TableDependencies)
113   Если (Dependency.IsValid())
115     Вызывает Dependency->OnProxyTableChanged.RemoveAll(this)
118 Вызывает TableDependencies.Empty()
119 Вызывает ProxyDependencies.Empty()
121 Объявляет — TArray<FProxyEntry> RuntimeEntries;
122 Вызывает BuildRuntimeDataRecursive(this, this, RuntimeEntries, TableDependencies)
125 Вызывает RuntimeEntries.StableSort()
128 Объявляет — int EntryCount = RuntimeEntries.Num();
130 Вызывает Keys.Empty(EntryCount)
131 Вызывает RuntimeValues.Empty()
133 Перебор — for(const FProxyEntry& Entry : RuntimeEntries)
135   Вызывает Keys.Add(Entry.GetGuid())
136   Вызывает RuntimeValues.Add({Entry.Proxy, Entry.ValueStruct, Entry.OutputStructData})
140 Перебор — for (TWeakObjectPtr<UProxyTable> Dependency : TableDependencies)
142   Вызывает Dependency->OnProxyTableChanged.AddUObject(this, &UProxyTable::BuildRuntimeData)
146 Перебор — for(const FProxyEntry& Entry : RuntimeEntries)
148   Если (Entry.Proxy)
150     Вызывает ProxyDependencies.Add(Entry.Proxy)
```

<a id="sym-125229"></a>

## UProxyTable::PostTransacted

Plugins/Chooser/Source/ProxyTable/Private/ProxyTable.cpp, строка 155 · function

```
void UProxyTable::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 155–160

```
157 Вызывает UObject::PostTransacted(TransactionEvent)
158 Вызывает BuildRuntimeData()
159 Вызывает OnProxyTableChanged.Broadcast()
```

<a id="sym-125230"></a>

## UProxyTable::PostLoad

Plugins/Chooser/Source/ProxyTable/Private/ProxyTable.cpp, строка 164 · function

```
void UProxyTable::PostLoad()
```

AST · строки 164–204

```
166 Вызывает Super::PostLoad()
167 Ветка препроцессора — #if WITH_EDITORONLY_DATA
168   Если (!GetPackage()->HasAnyPackageFlags(PKG_Cooked))
170     Вызывает BuildRuntimeData()
175 Перебор — for (FRuntimeProxyValue& Entry : RuntimeValues)
178   Если (Entry.ProxyAsset)
180     Если (FObjectChooserBase* Result = Entry.Value.GetMutablePtr<FObjectChooserBase>())
183       Вызывает Result->Compile(Entry.ProxyAsset, false)
187     Перебор — for (FProxyStructOutput& StructOutput : Entry.OutputStructData)
189       Вызывает StructOutput.Binding.Compile(Entry.ProxyAsset)
190       Ветка препроцессора — #if WITH_EDITORONLY_DATA
191         Если (!StructOutput.Binding.CompileMessage.IsEmpty())
193           Вызывает UE_LOGF(LogChooser, Error, "ProxyTable Struct Output Compile Error (%ls - %ls): %ls.", *GetName(), *Entry.ProxyAsset.GetName(), *StructOutput.Binding.CompileMessage.ToString())
198   Иначе
200     Вызывает UE_LOGF(LogChooser, Display, "ProxyTable has an entry with no ProxyAsset assigned (%ls)", *GetName())
```

<a id="sym-125231"></a>

## UProxyTable::BeginDestroy

Plugins/Chooser/Source/ProxyTable/Private/ProxyTable.cpp, строка 207 · function

```
void UProxyTable::BeginDestroy()
```

AST · строки 207–214

```
209 Вызывает RuntimeValues.Empty()
210 Ветка препроцессора — #if WITH_EDITORONLY_DATA
211   Вызывает Entries.Empty()
213 Вызывает Super::BeginDestroy()
```

<a id="sym-125232"></a>

## OutputStructData

Plugins/Chooser/Source/ProxyTable/Private/ProxyTable.cpp, строка 216 · function

```
void OutputStructData(const UProxyTable * ProxyTable,const FRuntimeProxyValue & EntryValueData,FChooserEvaluationContext & Context)
```

AST · строки 216–238

```
218 Перебор — for (const FProxyStructOutput& StructOutput : EntryValueData.OutputStructData)
220   Вызывает VALIDATE_CHOOSER_CONTEXT(EntryValueData.ProxyAsset, EntryValueData.ProxyAsset->ContextData, Context)
223   Объявляет — void* TargetData = nullptr;
224   Объявляет — const UStruct* StructType = nullptr;
225   Если (StructOutput.Binding.GetStructPtr(Context, TargetData, StructType))
227     Если (StructType == StructOutput.Value.GetScriptStruct())
229       Вызывает StructOutput.Value.GetScriptStruct()->CopyScriptStruct(TargetData, StructOutput.Value.GetMemory())
231     Иначе
233       Вызывает UE_LOGF(LogChooser, Warning, "Proxy Table %ls Struct Output Type mismatch for Proxy Asset: %ls", ToCStr(ProxyTable->GetName()), ToCStr(EntryValueData.ProxyAsset->GetName()))
```

<a id="sym-125233"></a>

## UProxyTable::FindProxyObject

Plugins/Chooser/Source/ProxyTable/Private/ProxyTable.cpp, строка 240 · function

```
UObject * UProxyTable::FindProxyObject(const FGuid & Key,FChooserEvaluationContext & Context) const
```

AST · строки 240–258

```
242 Объявляет — const int FoundIndex = Algo::BinarySearch(Keys, Key);
243 Если (FoundIndex != INDEX_NONE)
245   Объявляет — const FRuntimeProxyValue& EntryValueData = RuntimeValues[FoundIndex];
247   Вызывает OutputStructData(this, EntryValueData, Context)
249   Если (const FObjectChooserBase *EntryValue = EntryValueData.Value.GetPtr<const FObjectChooserBase>())
251     Возвращает EntryValue->ChooseObject(Context)
254   Возвращает nullptr
257 Возвращает nullptr
```

<a id="sym-125234"></a>

## UProxyTable::FindProxyObject

Plugins/Chooser/Source/ProxyTable/Private/ProxyTable.cpp, строка 260 · function

```
void UProxyTable::FindProxyObject(const FGuid & Key,FChooserEvaluationContext & Context,TSoftObjectPtr<UObject> & Result) const
```

AST · строки 260–274

```
262 Объявляет — const int FoundIndex = Algo::BinarySearch(Keys, Key);
263 Если (FoundIndex != INDEX_NONE)
265   Объявляет — const FRuntimeProxyValue& EntryValueData = RuntimeValues[FoundIndex];
267   Вызывает OutputStructData(this, EntryValueData, Context)
269   Если (const FObjectChooserBase *EntryValue = EntryValueData.Value.GetPtr<const FObjectChooserBase>())
271     Вызывает EntryValue->ChooseObject(Context, Result)
```

<a id="sym-125235"></a>

## UProxyTable::FindProxyObjectMulti

Plugins/Chooser/Source/ProxyTable/Private/ProxyTable.cpp, строка 276 · function

```
FObjectChooserBase::EIteratorStatus UProxyTable::FindProxyObjectMulti(const FGuid & Key,FChooserEvaluationContext & Context,FObjectChooserBase::FObjectChooserSoftObjectIteratorCallback Callback) const
```

AST · строки 276–294

```
278 Объявляет — const int FoundIndex = Algo::BinarySearch(Keys, Key);
279 Если (FoundIndex != INDEX_NONE)
281   Объявляет — const FRuntimeProxyValue& EntryValueData = RuntimeValues[FoundIndex];
283   Вызывает OutputStructData(this, EntryValueData, Context)
285   Если (const FObjectChooserBase *EntryValue = EntryValueData.Value.GetPtr<const FObjectChooserBase>())
287     Возвращает EntryValue->ChooseMulti(Context, Callback)
290   Возвращает FObjectChooserBase::EIteratorStatus::Failed
293 Возвращает FObjectChooserBase::EIteratorStatus::Failed
```

<a id="sym-125236"></a>

## UProxyTable::FindProxyObjectMulti

Plugins/Chooser/Source/ProxyTable/Private/ProxyTable.cpp, строка 296 · function

```
FObjectChooserBase::EIteratorStatus UProxyTable::FindProxyObjectMulti(const FGuid & Key,FChooserEvaluationContext & Context,FObjectChooserBase::FObjectChooserIteratorCallback Callback) const
```

AST · строки 296–314

```
298 Объявляет — const int FoundIndex = Algo::BinarySearch(Keys, Key);
299 Если (FoundIndex != INDEX_NONE)
301   Объявляет — const FRuntimeProxyValue& EntryValueData = RuntimeValues[FoundIndex];
303   Вызывает OutputStructData(this, EntryValueData, Context)
305   Если (const FObjectChooserBase *EntryValue = EntryValueData.Value.GetPtr<const FObjectChooserBase>())
307     Возвращает EntryValue->ChooseMulti(Context, Callback)
310   Возвращает FObjectChooserBase::EIteratorStatus::Failed
313 Возвращает FObjectChooserBase::EIteratorStatus::Failed
```

<a id="sym-125237"></a>

## UProxyTable::IterateProxyObjects

Plugins/Chooser/Source/ProxyTable/Private/ProxyTable.cpp, строка 316 · function

```
FObjectChooserBase::EIteratorStatus UProxyTable::IterateProxyObjects(const FGuid & Key,FChooserEvaluationContext & Context,FObjectChooserBase::FObjectChooserIteratorCallback Callback) const
```

AST · строки 316–329

```
318 Объявляет — const int FoundIndex = Algo::BinarySearch(Keys, Key);
319 Если (FoundIndex != INDEX_NONE)
321   Объявляет — const FRuntimeProxyValue& EntryValueData = RuntimeValues[FoundIndex];
322   Объявляет — const FObjectChooserBase& EntryValue = EntryValueData.Value.Get<const FObjectChooserBase>();
324   Объявляет — FObjectChooserBase::EIteratorStatus Result = EntryValue.IterateObjects(Context, Callback);
325   Возвращает Result
328 Возвращает FObjectChooserBase::EIteratorStatus::Failed
```

<a id="sym-125238"></a>

## UProxyTable::IterateProxyObjects

Plugins/Chooser/Source/ProxyTable/Private/ProxyTable.cpp, строка 331 · function

```
FObjectChooserBase::EIteratorStatus UProxyTable::IterateProxyObjects(const FGuid & Key,FObjectChooserBase::FObjectChooserIteratorCallback Callback) const
```

AST · строки 331–335

```
333 Объявляет — FChooserEvaluationContext Context;
334 Возвращает IterateProxyObjects(Key, Context, Callback)
```

<a id="sym-125239"></a>

## UProxyTable::UProxyTable

Plugins/Chooser/Source/ProxyTable/Private/ProxyTable.cpp, строка 337 · function

```
UProxyTable::UProxyTable(const FObjectInitializer & Initializer)
```

AST · строки 337–341

```
338 Инициализирует — :Super(Initializer)
339 Пустое тело функции.
```

<a id="sym-125240"></a>

## UProxyTableFunctionLibrary::EvaluateProxyAsset

Plugins/Chooser/Source/ProxyTable/Private/ProxyTableFunctionLibrary.cpp, строка 13 · function

```
UObject * UProxyTableFunctionLibrary::EvaluateProxyAsset(const UObject * ContextObject,const UProxyAsset * Proxy,TSubclassOf<UObject> ObjectClass)
```

AST · строки 13–28

```
15 Объявляет — UObject* Result = nullptr;
16 Если (Proxy)
18   Объявляет — FChooserEvaluationContext Context(const_cast<UObject*>(ContextObject));
20   Записывает в Result значение Proxy->FindProxyObject(Context)
21   Если (ObjectClass && Result && !Result->IsA(ObjectClass))
23     Возвращает nullptr
26 Возвращает Result
```

<a id="sym-125241"></a>

## UProxyTableFunctionLibrary::EvaluateProxyTable

Plugins/Chooser/Source/ProxyTable/Private/ProxyTableFunctionLibrary.cpp, строка 31 · function

```
UObject * UProxyTableFunctionLibrary::EvaluateProxyTable(const UObject * ContextObject,const UProxyTable * ProxyTable,FName Key)
```

AST · строки 31–45

```
33 Если (ProxyTable)
35   Объявляет — FGuid Guid;
36   Записывает в Guid.A значение GetTypeHash(WriteToString<128>(Key).ToView())
37   Объявляет — FChooserEvaluationContext Context(const_cast<UObject*>(ContextObject));
38   Если (UObject* Value = ProxyTable->FindProxyObject(Guid, Context))
40     Возвращает Value
44 Возвращает nullptr
```

<a id="sym-125242"></a>

## UProxyTableFunctionLibrary::MakeLookupProxy

Plugins/Chooser/Source/ProxyTable/Private/ProxyTableFunctionLibrary.cpp, строка 48 · function

```
FInstancedStruct UProxyTableFunctionLibrary::MakeLookupProxy(UProxyAsset * Proxy)
```

AST · строки 48–54

```
50 Объявляет — FInstancedStruct Struct;
51 Вызывает Struct.InitializeAs(FLookupProxy::StaticStruct())
52 Записывает в Struct.GetMutable<FLookupProxy>().Proxy значение Proxy
53 Возвращает Struct
```

<a id="sym-125243"></a>

## UProxyTableFunctionLibrary::MakeLookupProxyWithOverrideTable

Plugins/Chooser/Source/ProxyTable/Private/ProxyTableFunctionLibrary.cpp, строка 56 · function

```
FInstancedStruct UProxyTableFunctionLibrary::MakeLookupProxyWithOverrideTable(UProxyAsset * Proxy,UProxyTable * ProxyTable)
```

AST · строки 56–64

```
58 Объявляет — FInstancedStruct Struct;
59 Вызывает Struct.InitializeAs(FLookupProxyWithOverrideTable::StaticStruct())
60 Объявляет — FLookupProxyWithOverrideTable& Data = Struct.GetMutable<FLookupProxyWithOverrideTable>();
61 Записывает в Data.Proxy значение Proxy
62 Записывает в Data.OverrideProxyTable значение ProxyTable
63 Возвращает Struct
```

<a id="sym-125244"></a>

## UProxyTableFunctionLibrary::GetProxyTableEntries

Plugins/Chooser/Source/ProxyTable/Private/ProxyTableFunctionLibrary.cpp, строка 67 · function

```
TMap<UProxyAsset *,UObject * > UProxyTableFunctionLibrary::GetProxyTableEntries(const UProxyTable * ProxyTable)
```

AST · строки 67–95

```
69 Объявляет — TMap<UProxyAsset*, UObject*> Result;
70 Если (ProxyTable == nullptr)
72   Возвращает Result
75 Объявляет — const int32 NumEntries = FMath::Min(ProxyTable->Keys.Num(), ProxyTable->RuntimeValues.Num());
76 Цикл — for (int32 Index = 0; Index < NumEntries; Index++)
78   Объявляет — const FRuntimeProxyValue& RuntimeValue = ProxyTable->RuntimeValues[Index];
79   Объявляет — UProxyAsset* ProxyAsset = RuntimeValue.ProxyAsset.Get();
80   Если (ProxyAsset == nullptr)
82     Переходит к следующей итерации — continue;
85   Объявляет — UObject* Value = nullptr;
86   Если (const FObjectChooserBase* Chooser = RuntimeValue.Value.GetPtr<FObjectChooserBase>())
88     Записывает в Value значение Chooser->GetReferencedObject()
91   Вызывает Result.Add(ProxyAsset, Value)
94 Возвращает Result
```

<a id="sym-125245"></a>

## IMPLEMENT_MODULE

Plugins/Chooser/Source/ProxyTable/Private/ProxyTableModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,ProxyTable)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-125246"></a>

## IChooserParameterProxyTable::ConvertToInstancedStruct

Plugins/Chooser/Source/ProxyTable/Public/IChooserParameterProxyTable.h, строка 24 · function

```
void IChooserParameterProxyTable::ConvertToInstancedStruct(FInstancedStruct & OutInstancedStruct) const
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-125247"></a>

## FChooserParameterProxyTableBase::GetValue

Plugins/Chooser/Source/ProxyTable/Public/IChooserParameterProxyTable.h, строка 34 · function

```
bool FChooserParameterProxyTableBase::GetValue(FChooserEvaluationContext & Context,const UProxyTable * & OutResult) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-125248"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Chooser/Source/ProxyTable/Public/ProxyAsset.h, строка 12 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FProxyTypeChanged,const UClass * OutputObjectType)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FProxyTypeChanged,const UClass * OutputObjectType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-125249"></a>

## UProxyAsset::UProxyAsset

Plugins/Chooser/Source/ProxyTable/Public/ProxyAsset.h, строка 22 · function

```
UProxyAsset::UProxyAsset()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-125250"></a>

## UProxyAsset::GetAssetRegistryTags

Plugins/Chooser/Source/ProxyTable/Public/ProxyAsset.h, строка 24 · prototype

```
void UProxyAsset::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125214)

<a id="sym-125251"></a>

## UProxyAsset::PostEditUndo

Plugins/Chooser/Source/ProxyTable/Public/ProxyAsset.h, строка 30 · prototype

```
void UProxyAsset::PostEditUndo()
```

[Разбор связанной реализации](symbols-0126.md#sym-125215)

<a id="sym-125252"></a>

## UProxyAsset::PostEditChangeProperty

Plugins/Chooser/Source/ProxyTable/Public/ProxyAsset.h, строка 31 · prototype

```
void UProxyAsset::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0126.md#sym-125216)

<a id="sym-125253"></a>

## UProxyAsset::GetContextData

Plugins/Chooser/Source/ProxyTable/Public/ProxyAsset.h, строка 50 · function

```
TConstArrayView<FInstancedStruct> UProxyAsset::GetContextData() const
```

AST · строки 50–50

```
50 Возвращает ContextData
```

<a id="sym-125254"></a>

## UProxyAsset::GetContextOwnerName

Plugins/Chooser/Source/ProxyTable/Public/ProxyAsset.h, строка 51 · function

```
FString UProxyAsset::GetContextOwnerName() const
```

Возвращает результат GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает GetName()
```

<a id="sym-125255"></a>

## UProxyAsset::GetContextOwnerAsset

Plugins/Chooser/Source/ProxyTable/Public/ProxyAsset.h, строка 52 · function

```
UObject * UProxyAsset::GetContextOwnerAsset()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 52–52

```
52 Возвращает this
```

<a id="sym-125256"></a>

## UProxyAsset::FindProxyObject

Plugins/Chooser/Source/ProxyTable/Public/ProxyAsset.h, строка 54 · prototype

```
UObject * UProxyAsset::FindProxyObject(struct FChooserEvaluationContext & Context) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125221)

<a id="sym-125257"></a>

## UProxyAsset::FindProxyObjectMulti

Plugins/Chooser/Source/ProxyTable/Public/ProxyAsset.h, строка 55 · prototype

```
FObjectChooserBase::EIteratorStatus UProxyAsset::FindProxyObjectMulti(FChooserEvaluationContext & Context,FObjectChooserBase::FObjectChooserIteratorCallback Callback) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125222)

<a id="sym-125258"></a>

## UProxyAsset::Serialize

Plugins/Chooser/Source/ProxyTable/Public/ProxyAsset.h, строка 61 · prototype

```
void UProxyAsset::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0126.md#sym-125217)

<a id="sym-125259"></a>

## UProxyAsset::PostLoad

Plugins/Chooser/Source/ProxyTable/Public/ProxyAsset.h, строка 62 · prototype

```
void UProxyAsset::PostLoad()
```

[Разбор связанной реализации](symbols-0126.md#sym-125218)

<a id="sym-125260"></a>

## UProxyAsset::PostDuplicate

Plugins/Chooser/Source/ProxyTable/Public/ProxyAsset.h, строка 63 · prototype

```
void UProxyAsset::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0126.md#sym-125219)

<a id="sym-125261"></a>

## FProxyEntry::operator ==

Plugins/Chooser/Source/ProxyTable/Public/ProxyTable.h, строка 31 · prototype

```
UE_API bool FProxyEntry::operator ==(const FProxyEntry & Other) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125225)

<a id="sym-125262"></a>

## FProxyEntry::operator <

Plugins/Chooser/Source/ProxyTable/Public/ProxyTable.h, строка 32 · prototype

```
UE_API bool FProxyEntry::operator <(const FProxyEntry & Other) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125226)

<a id="sym-125263"></a>

## FProxyEntry::GetGuid

Plugins/Chooser/Source/ProxyTable/Public/ProxyTable.h, строка 47 · prototype

```
UE_API const FGuid FProxyEntry::GetGuid() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125224)

<a id="sym-125264"></a>

## GetTypeHash

Plugins/Chooser/Source/ProxyTable/Public/ProxyTable.h, строка 51 · function

```
uint32 GetTypeHash(const FProxyEntry & Entry)
```

AST · строки 51–51

```
51 Возвращает GetTypeHash(Entry.GetGuid())
```

<a id="sym-125265"></a>

## DECLARE_MULTICAST_DELEGATE

Plugins/Chooser/Source/ProxyTable/Public/ProxyTable.h, строка 54 · prototype

```
DECLARE_MULTICAST_DELEGATE(FProxyTableChanged)
```

Явное объявление · строки 54–54

```
Объявляет многоадресный делегат. Аргументы объявления — (FProxyTableChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-125266"></a>

## UProxyTable::UProxyTable

Plugins/Chooser/Source/ProxyTable/Public/ProxyTable.h, строка 79 · function

```
UProxyTable::UProxyTable()
```

AST · строки 79–79

```
79 Пустое тело функции.
```

<a id="sym-125267"></a>

## UProxyTable::BeginDestroy

Plugins/Chooser/Source/ProxyTable/Public/ProxyTable.h, строка 80 · prototype

```
UE_API void UProxyTable::BeginDestroy()
```

[Разбор связанной реализации](symbols-0126.md#sym-125231)

<a id="sym-125268"></a>

## UProxyTable::FindProxyObjectMulti

Plugins/Chooser/Source/ProxyTable/Public/ProxyTable.h, строка 88 · prototype

```
UE_API FObjectChooserBase::EIteratorStatus UProxyTable::FindProxyObjectMulti(const FGuid & Key,FChooserEvaluationContext & Context,FObjectChooserBase::FObjectChooserIteratorCallback Callback) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125236)

<a id="sym-125269"></a>

## UProxyTable::FindProxyObject

Plugins/Chooser/Source/ProxyTable/Public/ProxyTable.h, строка 89 · prototype

```
UE_API UObject * UProxyTable::FindProxyObject(const FGuid & Key,FChooserEvaluationContext & Context) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125233)

<a id="sym-125270"></a>

## UProxyTable::FindProxyObject

Plugins/Chooser/Source/ProxyTable/Public/ProxyTable.h, строка 90 · prototype

```
void UProxyTable::FindProxyObject(const FGuid & Key,FChooserEvaluationContext & Context,TSoftObjectPtr<UObject> & Result) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125234)

<a id="sym-125271"></a>

## UProxyTable::FindProxyObjectMulti

Plugins/Chooser/Source/ProxyTable/Public/ProxyTable.h, строка 91 · prototype

```
FObjectChooserBase::EIteratorStatus UProxyTable::FindProxyObjectMulti(const FGuid & Key,FChooserEvaluationContext & Context,FObjectChooserBase::FObjectChooserSoftObjectIteratorCallback Callback) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125235)

<a id="sym-125272"></a>

## UProxyTable::IterateProxyObjects

Plugins/Chooser/Source/ProxyTable/Public/ProxyTable.h, строка 93 · prototype

```
UE_API FObjectChooserBase::EIteratorStatus UProxyTable::IterateProxyObjects(const FGuid & Key,FChooserEvaluationContext & Context,FObjectChooserBase::FObjectChooserIteratorCallback Callback) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125237)

<a id="sym-125273"></a>

## UProxyTable::IterateProxyObjects

Plugins/Chooser/Source/ProxyTable/Public/ProxyTable.h, строка 94 · prototype

```
UE_API FObjectChooserBase::EIteratorStatus UProxyTable::IterateProxyObjects(const FGuid & Key,FObjectChooserBase::FObjectChooserIteratorCallback Callback) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125238)

<a id="sym-125274"></a>

## UProxyTable::PostLoad

Plugins/Chooser/Source/ProxyTable/Public/ProxyTable.h, строка 96 · prototype

```
UE_API void UProxyTable::PostLoad()
```

[Разбор связанной реализации](symbols-0126.md#sym-125230)

<a id="sym-125275"></a>

## UProxyTable::PostTransacted

Plugins/Chooser/Source/ProxyTable/Public/ProxyTable.h, строка 107 · prototype

```
UE_API void UProxyTable::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

[Разбор связанной реализации](symbols-0126.md#sym-125229)

<a id="sym-125276"></a>

## UProxyTable::BuildRuntimeData

Plugins/Chooser/Source/ProxyTable/Public/ProxyTable.h, строка 109 · prototype

```
UE_API void UProxyTable::BuildRuntimeData()
```

[Разбор связанной реализации](symbols-0126.md#sym-125228)

<a id="sym-125277"></a>

## UProxyTableFunctionLibrary::EvaluateProxyTable

Plugins/Chooser/Source/ProxyTable/Public/ProxyTableFunctionLibrary.h, строка 29 · prototype

```
UE_API UObject * UProxyTableFunctionLibrary::EvaluateProxyTable(const UObject * ContextObject,const UProxyTable * ProxyTable,FName Key)
```

[Разбор связанной реализации](symbols-0126.md#sym-125241)

Комментарий исходника

```
Temporary backwards compatibility function!  please switch to EvaluateProxyAsset

@param ContextObject			(in) An Object from which the parameters to the Chooser Table will be read
@param ProxyTable				(in) The ProxyTable asset
@param Key					(in) The Key from the ProxyTable asset
```

<a id="sym-125278"></a>

## UProxyTableFunctionLibrary::EvaluateProxyAsset

Plugins/Chooser/Source/ProxyTable/Public/ProxyTableFunctionLibrary.h, строка 39 · prototype

```
UE_API UObject * UProxyTableFunctionLibrary::EvaluateProxyAsset(const UObject * ContextObject,const UProxyAsset * Proxy,TSubclassOf<UObject> ObjectClass)
```

[Разбор связанной реализации](symbols-0126.md#sym-125240)

Комментарий исходника

```
Resolve a proxy asset and return the selected UObject, or null

@param ContextObject			(in) An Object from which the Proxy Table will be read, and parameters to any nested Chooser Tables that need to evaluate
@param ProxyAsset				(in) The ProxyAsset asset
@param ObjectClass			(in) Expected type of result objects
```

<a id="sym-125279"></a>

## UProxyTableFunctionLibrary::MakeLookupProxy

Plugins/Chooser/Source/ProxyTable/Public/ProxyTableFunctionLibrary.h, строка 47 · prototype

```
UE_API FInstancedStruct UProxyTableFunctionLibrary::MakeLookupProxy(UProxyAsset * Proxy)
```

[Разбор связанной реализации](symbols-0126.md#sym-125242)

Комментарий исходника

```
Create a LookupProxy struct

@param Chooser				(in) the ChooserTable asset to evaluate
```

<a id="sym-125280"></a>

## UProxyTableFunctionLibrary::MakeLookupProxyWithOverrideTable

Plugins/Chooser/Source/ProxyTable/Public/ProxyTableFunctionLibrary.h, строка 50 · prototype

```
UE_API FInstancedStruct UProxyTableFunctionLibrary::MakeLookupProxyWithOverrideTable(UProxyAsset * Proxy,UProxyTable * ProxyTable)
```

[Разбор связанной реализации](symbols-0126.md#sym-125243)

<a id="sym-125281"></a>

## UProxyTableFunctionLibrary::GetProxyTableEntries

Plugins/Chooser/Source/ProxyTable/Public/ProxyTableFunctionLibrary.h, строка 61 · prototype

```
UE_API TMap<UProxyAsset *,UObject * > UProxyTableFunctionLibrary::GetProxyTableEntries(const UProxyTable * ProxyTable)
```

[Разбор связанной реализации](symbols-0126.md#sym-125244)

Комментарий исходника

```
Get all entries in a ProxyTable as a map from ProxyAsset to its resolved UObject value.
Editor-only: uses editor-only APIs (GetReferencedObject) that are not available in cooked builds.

@param ProxyTable				(in) The ProxyTable asset to read entries from
@return Map of ProxyAsset to resolved UObject value
```

<a id="sym-125282"></a>

## UAssetDefinition_ProxyAsset::OpenAssets

Plugins/Chooser/Source/ProxyTableEditor/Private/AssetDefinition_ProxyAsset.cpp, строка 15 · function

```
EAssetCommandResult UAssetDefinition_ProxyAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 15–21

```
17 Объявляет — TArray<UObject*> Objects = OpenArgs.LoadObjects<UObject>();
18 Вызывает FSimpleAssetEditor::CreateEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Objects)
20 Возвращает EAssetCommandResult::Handled
```

<a id="sym-125283"></a>

## UAssetDefinition_ProxyAsset::GetThumbnailBrush

Plugins/Chooser/Source/ProxyTableEditor/Private/AssetDefinition_ProxyAsset.cpp, строка 23 · function

```
const FSlateBrush * UAssetDefinition_ProxyAsset::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 23–35

```
25 Объявляет — FString ProxyType;
26 Если (InAssetData.GetTagValue<FString>(UProxyAsset::TypeTagName, ProxyType))
28   Если (ProxyType.Contains("AnimSequence"))
30     Возвращает UE::ProxyTableEditor::FProxyTableEditorStyle::Get().GetBrush("ProxyTableEditor.ProxyAnimSequenceIconLarge")
34 Возвращает UE::ProxyTableEditor::FProxyTableEditorStyle::Get().GetBrush("ProxyTableEditor.ProxyAssetIconLarge")
```

<a id="sym-125284"></a>

## UAssetDefinition_ProxyAsset::GetIconBrush

Plugins/Chooser/Source/ProxyTableEditor/Private/AssetDefinition_ProxyAsset.cpp, строка 37 · function

```
const FSlateBrush * UAssetDefinition_ProxyAsset::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 37–40

```
39 Возвращает UE::ProxyTableEditor::FProxyTableEditorStyle::Get().GetBrush("ProxyTableEditor.ProxyAssetIconLarge")
```

<a id="sym-125285"></a>

## UAssetDefinition_ProxyAsset::GetAssetDisplayName

Plugins/Chooser/Source/ProxyTableEditor/Private/AssetDefinition_ProxyAsset.h, строка 17 · function

```
FText UAssetDefinition_ProxyAsset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_ProxyAsset", "Proxy Asset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_ProxyAsset", "Proxy Asset")
```

<a id="sym-125286"></a>

## UAssetDefinition_ProxyAsset::GetAssetColor

Plugins/Chooser/Source/ProxyTableEditor/Private/AssetDefinition_ProxyAsset.h, строка 18 · function

```
FLinearColor UAssetDefinition_ProxyAsset::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(128,128,64))
```

<a id="sym-125287"></a>

## UAssetDefinition_ProxyAsset::GetAssetClass

Plugins/Chooser/Source/ProxyTableEditor/Private/AssetDefinition_ProxyAsset.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ProxyAsset::GetAssetClass() const
```

Возвращает результат UProxyAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UProxyAsset::StaticClass()
```

<a id="sym-125288"></a>

## UAssetDefinition_ProxyAsset::GetAssetCategories

Plugins/Chooser/Source/ProxyTableEditor/Private/AssetDefinition_ProxyAsset.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ProxyAsset::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Misc) };
23 Возвращает Categories
```

<a id="sym-125289"></a>

## UAssetDefinition_ProxyAsset::OpenAssets

Plugins/Chooser/Source/ProxyTableEditor/Private/AssetDefinition_ProxyAsset.h, строка 25 · prototype

```
EAssetCommandResult UAssetDefinition_ProxyAsset::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125282)

<a id="sym-125290"></a>

## UAssetDefinition_ProxyAsset::GetIconBrush

Plugins/Chooser/Source/ProxyTableEditor/Private/AssetDefinition_ProxyAsset.h, строка 27 · prototype

```
const FSlateBrush * UAssetDefinition_ProxyAsset::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125284)

<a id="sym-125291"></a>

## UAssetDefinition_ProxyAsset::GetThumbnailBrush

Plugins/Chooser/Source/ProxyTableEditor/Private/AssetDefinition_ProxyAsset.h, строка 28 · prototype

```
const FSlateBrush * UAssetDefinition_ProxyAsset::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125283)

<a id="sym-125292"></a>

## UAssetDefinition_ProxyTable::OpenAssets

Plugins/Chooser/Source/ProxyTableEditor/Private/AssetDefinition_ProxyTable.cpp, строка 13 · function

```
EAssetCommandResult UAssetDefinition_ProxyTable::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 13–23

```
15 Объявляет — TArray<UObject*> Objects = OpenArgs.LoadObjects<UObject>();
17 Перебор — for (UObject* Object : Objects)
19   Вызывает UE::ProxyTableEditor::FProxyTableEditor::CreateEditor(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, Object)
22 Возвращает EAssetCommandResult::Handled
```

<a id="sym-125293"></a>

## UAssetDefinition_ProxyTable::GetThumbnailBrush

Plugins/Chooser/Source/ProxyTableEditor/Private/AssetDefinition_ProxyTable.cpp, строка 24 · function

```
const FSlateBrush * UAssetDefinition_ProxyTable::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 24–27

```
26 Возвращает UE::ProxyTableEditor::FProxyTableEditorStyle::Get().GetBrush("ProxyTableEditor.ProxyTableIconLarge")
```

<a id="sym-125294"></a>

## UAssetDefinition_ProxyTable::GetIconBrush

Plugins/Chooser/Source/ProxyTableEditor/Private/AssetDefinition_ProxyTable.cpp, строка 29 · function

```
const FSlateBrush * UAssetDefinition_ProxyTable::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

AST · строки 29–32

```
31 Возвращает UE::ProxyTableEditor::FProxyTableEditorStyle::Get().GetBrush("ProxyTableEditor.ProxyTableIconLarge")
```

<a id="sym-125295"></a>

## UAssetDefinition_ProxyTable::GetAssetDisplayName

Plugins/Chooser/Source/ProxyTableEditor/Private/AssetDefinition_ProxyTable.h, строка 17 · function

```
FText UAssetDefinition_ProxyTable::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_ProxyTable", "Proxy Table". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_ProxyTable", "Proxy Table")
```

<a id="sym-125296"></a>

## UAssetDefinition_ProxyTable::GetAssetColor

Plugins/Chooser/Source/ProxyTableEditor/Private/AssetDefinition_ProxyTable.h, строка 18 · function

```
FLinearColor UAssetDefinition_ProxyTable::GetAssetColor() const
```

AST · строки 18–18

```
18 Возвращает FLinearColor(FColor(128,128,64))
```

<a id="sym-125297"></a>

## UAssetDefinition_ProxyTable::GetAssetClass

Plugins/Chooser/Source/ProxyTableEditor/Private/AssetDefinition_ProxyTable.h, строка 19 · function

```
TSoftClassPtr<UObject> UAssetDefinition_ProxyTable::GetAssetClass() const
```

Возвращает результат UProxyTable::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает UProxyTable::StaticClass()
```

<a id="sym-125298"></a>

## UAssetDefinition_ProxyTable::GetAssetCategories

Plugins/Chooser/Source/ProxyTableEditor/Private/AssetDefinition_ProxyTable.h, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_ProxyTable::GetAssetCategories() const
```

AST · строки 20–24

```
22 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Misc) };
23 Возвращает Categories
```

<a id="sym-125299"></a>

## UAssetDefinition_ProxyTable::OpenAssets

Plugins/Chooser/Source/ProxyTableEditor/Private/AssetDefinition_ProxyTable.h, строка 25 · prototype

```
EAssetCommandResult UAssetDefinition_ProxyTable::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125292)

<a id="sym-125300"></a>

## UAssetDefinition_ProxyTable::GetIconBrush

Plugins/Chooser/Source/ProxyTableEditor/Private/AssetDefinition_ProxyTable.h, строка 27 · prototype

```
const FSlateBrush * UAssetDefinition_ProxyTable::GetIconBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125294)

<a id="sym-125301"></a>

## UAssetDefinition_ProxyTable::GetThumbnailBrush

Plugins/Chooser/Source/ProxyTableEditor/Private/AssetDefinition_ProxyTable.h, строка 28 · prototype

```
const FSlateBrush * UAssetDefinition_ProxyTable::GetThumbnailBrush(const FAssetData & InAssetData,const FName InClassName) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125293)

<a id="sym-125302"></a>

## UProxyAssetFactory::UProxyAssetFactory

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyAssetFactory.cpp, строка 8 · function

```
UProxyAssetFactory::UProxyAssetFactory()
```

AST · строки 8–13

```
10 Записывает в bCreateNew значение true
11 Записывает в bEditAfterNew значение true
12 Записывает в SupportedClass значение UProxyAsset::StaticClass()
```

<a id="sym-125303"></a>

## UProxyAssetFactory::ConfigureProperties

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyAssetFactory.cpp, строка 15 · function

```
bool UProxyAssetFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–18

```
17 Возвращает true
```

<a id="sym-125304"></a>

## UProxyAssetFactory::FactoryCreateNew

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyAssetFactory.cpp, строка 20 · function

```
UObject * UProxyAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

AST · строки 20–25

```
22 Объявляет — UProxyAsset* Asset = NewObject<UProxyAsset>(InParent, Class, Name, Flags | RF_Public | RF_Standalone | RF_Transactional | RF_LoadCompleted);
23 Записывает в Asset->Guid значение FGuid::NewGuid()
24 Возвращает Asset
```

<a id="sym-125305"></a>

## UProxyAssetFactory::UProxyAssetFactory

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyAssetFactory.h, строка 14 · prototype

```
UProxyAssetFactory::UProxyAssetFactory()
```

[Разбор связанной реализации](symbols-0126.md#sym-125302)

<a id="sym-125306"></a>

## UProxyAssetFactory::ConfigureProperties

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyAssetFactory.h, строка 16 · prototype

```
bool UProxyAssetFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0126.md#sym-125303)

<a id="sym-125307"></a>

## UProxyAssetFactory::FactoryCreateNew

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyAssetFactory.h, строка 17 · prototype

```
UObject * UProxyAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

[Разбор связанной реализации](symbols-0126.md#sym-125304)

<a id="sym-125308"></a>

## UProxyAssetFactory::FactoryCreateNew

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyAssetFactory.h, строка 18 · function

```
UObject * UProxyAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

Возвращает результат FactoryCreateNew с аргументами Class, InParent, Name, Flags, Context, Warn, NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает FactoryCreateNew(Class, InParent, Name, Flags, Context, Warn, NAME_None)
```

<a id="sym-125309"></a>

## UProxyAssetFactory::GetNewAssetThumbnailOverride

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyAssetFactory.h, строка 23 · function

```
FName UProxyAssetFactory::GetNewAssetThumbnailOverride() const
```

AST · строки 23–23

```
23 Возвращает "ProxyTableEditor.ProxyAssetIconLarge"
```

<a id="sym-125310"></a>

## UE::ProxyTableEditor::FProxyRowDetails::FProxyRowDetails

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 56 · function

```
UE::ProxyTableEditor::FProxyRowDetails::FProxyRowDetails()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-125311"></a>

## UE::ProxyTableEditor::FProxyRowDetails::~FProxyRowDetails

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 57 · function

```
UE::ProxyTableEditor::FProxyRowDetails::~FProxyRowDetails()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-125312"></a>

## UE::ProxyTableEditor::FProxyRowDetails::MakeInstance

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 59 · function

```
TSharedRef<IDetailCustomization> UE::ProxyTableEditor::FProxyRowDetails::MakeInstance()
```

AST · строки 59–62

```
61 Возвращает MakeShareable( new FProxyRowDetails() )
```

<a id="sym-125313"></a>

## UE::ProxyTableEditor::FProxyRowDetails::CustomizeDetails

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 65 · prototype

```
void UE::ProxyTableEditor::FProxyRowDetails::CustomizeDetails(class IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0126.md#sym-125314)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-125314"></a>

## UE::ProxyTableEditor::FProxyRowDetails::CustomizeDetails

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 69 · function

```
void UE::ProxyTableEditor::FProxyRowDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 69–91

```
71 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
72 Вызывает DetailBuilder.GetObjectsBeingCustomized(Objects)
74 Объявляет — UProxyRowDetails* Row = Cast<UProxyRowDetails>(Objects[0]);
75 Объявляет — UProxyTable* ProxyTable = Row->ProxyTable;
77 Если (ProxyTable->Entries.IsValidIndex(Row->Row))
79   Объявляет — IDetailCategoryBuilder& PropertiesCategory = DetailBuilder.EditCategory("Row Properties");
81   Объявляет — TSharedPtr<IPropertyHandle> ProxyTableProperty = DetailBuilder.GetProperty("ProxyTable", Row->StaticClass());
82   Вызывает DetailBuilder.HideProperty(ProxyTableProperty)
84   Объявляет — TSharedPtr<IPropertyHandle> EntriesArrayProperty = ProxyTableProperty->GetChildHandle("Entries");
85   Объявляет — TSharedPtr<IPropertyHandle> CurrentEntryProperty = EntriesArrayProperty->AsArray()->GetElement(Row->Row);
86   Объявляет — IDetailPropertyRow& NewEntryProperty = PropertiesCategory.AddProperty(CurrentEntryProperty);
87   Вызывает NewEntryProperty.DisplayName(LOCTEXT("Entry","Selected Entry"))
88   Вызывает NewEntryProperty.ShowPropertyButtons(false)
89   Вызывает NewEntryProperty.ShouldAutoExpand(true)
```

<a id="sym-125315"></a>

## UE::ProxyTableEditor::FProxyTableEditor::RegisterTabSpawners

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 93 · function

```
void UE::ProxyTableEditor::FProxyTableEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 93–108

```
95 Записывает в WorkspaceMenuCategory значение InTabManager->AddLocalWorkspaceMenuCategory(LOCTEXT("WorkspaceMenu_GenericAssetEditor", "Asset Editor"))
97 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
99 Вызывает InTabManager->RegisterTabSpawner( PropertiesTabId, FOnSpawnTab::CreateSP(this, &FProxyTableEditor::SpawnPropertiesTab) ) .SetDisplayName( LOCTEXT("PropertiesTab", "Details") ) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon("EditorStyle", "LevelEditor.Tabs.Details"))
104 Вызывает InTabManager->RegisterTabSpawner( TableTabId, FOnSpawnTab::CreateSP(this, &FProxyTableEditor::SpawnTableTab) ) .SetDisplayName( LOCTEXT("TableTab", "Proxy Table") ) .SetGroup(WorkspaceMenuCategory.ToSharedRef()) .SetIcon(FSlateIcon("EditorStyle", "LevelEditor.Tabs.Details"))
```

<a id="sym-125316"></a>

## UE::ProxyTableEditor::FProxyTableEditor::UnregisterTabSpawners

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 110 · function

```
void UE::ProxyTableEditor::FProxyTableEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

AST · строки 110–116

```
112 Вызывает FAssetEditorToolkit::UnregisterTabSpawners(InTabManager)
114 Вызывает InTabManager->UnregisterTabSpawner( TableTabId )
115 Вызывает InTabManager->UnregisterTabSpawner( PropertiesTabId )
```

<a id="sym-125317"></a>

## UE::ProxyTableEditor::FProxyTableEditor::~FProxyTableEditor

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 120 · function

```
UE::ProxyTableEditor::FProxyTableEditor::~FProxyTableEditor()
```

AST · строки 120–129

```
122 Вызывает ClearSelectedRows()
124 Вызывает GEditor->GetEditorSubsystem<UImportSubsystem>()->OnAssetPostImport.RemoveAll(this)
125 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
126 Вызывает FCoreUObjectDelegates::OnObjectTransacted.RemoveAll(this)
128 Вызывает DetailsView.Reset()
```

<a id="sym-125318"></a>

## UE::ProxyTableEditor::FProxyTableEditor::RegisterToolbar

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 131 · function

```
void UE::ProxyTableEditor::FProxyTableEditor::RegisterToolbar()
```

AST · строки 131–157

```
133 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
134 Объявляет — UToolMenu* ToolBar;
135 Объявляет — FName ParentName;
136 Объявляет — const FName MenuName = GetToolMenuToolbarName(ParentName);
137 Если (ToolMenus->IsMenuRegistered(MenuName))
139   Записывает в ToolBar значение ToolMenus->ExtendMenu(MenuName)
141 Иначе
143   Записывает в ToolBar значение UToolMenus::Get()->RegisterMenu(MenuName, ParentName, EMultiBoxType::ToolBar)
146 Объявляет — const FProxyTableEditorCommands& Commands = FProxyTableEditorCommands::Get();
147 Объявляет — FToolMenuInsert InsertAfterAssetSection("Asset", EToolMenuInsertType::After);
149 Объявляет — FToolMenuSection& Section = ToolBar->AddSection("Proxy Table", TAttribute<FText>(), InsertAfterAssetSection);
150 Вызывает Section.AddEntry(FToolMenuEntry::InitToolBarButton( Commands.EditTableSettings, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon("EditorStyle", "FullBlueprintEditor.EditGlobalOptions")))
```

<a id="sym-125319"></a>

## UE::ProxyTableEditor::FProxyTableEditor::BindCommands

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 159 · function

```
void UE::ProxyTableEditor::FProxyTableEditor::BindCommands()
```

AST · строки 159–166

```
161 Объявляет — const FProxyTableEditorCommands& Commands = FProxyTableEditorCommands::Get();
163 Вызывает ToolkitCommands->MapAction( Commands.EditTableSettings, FExecuteAction::CreateSP(this, &FProxyTableEditor::SelectRootProperties))
```

<a id="sym-125320"></a>

## UE::ProxyTableEditor::FProxyTableEditor::InitEditor

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 168 · function

```
void UE::ProxyTableEditor::FProxyTableEditor::InitEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,const TArray<UObject * > & ObjectsToEdit,FGetDetailsViewObjects GetDetailsViewObjects)
```

AST · строки 168–210

```
170 Записывает в EditingObjects значение ObjectsToEdit
171 Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddSP(this, &FProxyTableEditor::OnObjectsReplaced)
172 Вызывает FCoreUObjectDelegates::OnObjectTransacted.AddSP(this, &FProxyTableEditor::OnObjectTransacted)
174 Объявляет — FPropertyEditorModule& PropertyEditorModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>( "PropertyEditor" );
175 Объявляет — FDetailsViewArgs DetailsViewArgs;
176 Записывает в DetailsViewArgs.NotifyHook значение this
177 Записывает в DetailsViewArgs.NameAreaSettings значение FDetailsViewArgs::HideNameArea
178 Записывает в DetailsView значение PropertyEditorModule.CreateDetailView( DetailsViewArgs )
179 Объявляет — const TSharedRef<FTabManager::FLayout> StandaloneDefaultLayout = FTabManager::NewLayout( "Standalone_ProxyTableEditor_Layout_v1" ) ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.7f) ->AddTab( TableTabId, ETabState::OpenedTab ) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.3f) ->AddTab( PropertiesTabId, ETabState::OpenedTab ) ) ) );
201 Объявляет — const bool bCreateDefaultStandaloneMenu = true;
202 Объявляет — const bool bCreateDefaultToolbar = true;
203 Вызывает FAssetEditorToolkit::InitAssetEditor( Mode, InitToolkitHost, FProxyTableEditor::ProxyEditorAppIdentifier, StandaloneDefaultLayout, bCreateDefaultStandaloneMenu, bCreateDefaultToolbar, ObjectsToEdit )
205 Вызывает BindCommands()
206 Вызывает RegenerateMenusAndToolbars()
207 Вызывает RegisterToolbar()
209 Вызывает SelectRootProperties()
```

<a id="sym-125321"></a>

## UE::ProxyTableEditor::FProxyTableEditor::GetToolkitFName

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 212 · function

```
FName UE::ProxyTableEditor::FProxyTableEditor::GetToolkitFName() const
```

AST · строки 212–215

```
214 Возвращает ToolkitFName
```

<a id="sym-125322"></a>

## UE::ProxyTableEditor::FProxyTableEditor::GetBaseToolkitName

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 217 · function

```
FText UE::ProxyTableEditor::FProxyTableEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "AppLabel", "Proxy Table Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает LOCTEXT("AppLabel", "Proxy Table Editor")
```

<a id="sym-125323"></a>

## UE::ProxyTableEditor::FProxyTableEditor::PostUndo

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 222 · function

```
void UE::ProxyTableEditor::FProxyTableEditor::PostUndo(bool bSuccess)
```

Передаёт управление UpdateTableRows без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает UpdateTableRows()
```

<a id="sym-125324"></a>

## UE::ProxyTableEditor::FProxyTableEditor::PostRedo

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 227 · function

```
void UE::ProxyTableEditor::FProxyTableEditor::PostRedo(bool bSuccess)
```

Передаёт управление UpdateTableRows без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 227–230

```
229 Вызывает UpdateTableRows()
```

<a id="sym-125325"></a>

## UE::ProxyTableEditor::FProxyTableEditor::NotifyPreChange

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 233 · function

```
void UE::ProxyTableEditor::FProxyTableEditor::NotifyPreChange(FProperty * PropertyAboutToChange)
```

AST · строки 233–235

```
234 Пустое тело функции.
```

<a id="sym-125326"></a>

## UE::ProxyTableEditor::FProxyTableEditor::NotifyPostChange

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 237 · function

```
void UE::ProxyTableEditor::FProxyTableEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

Передаёт управление UpdateTableRows без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 237–241

```
240 Вызывает UpdateTableRows()
```

<a id="sym-125327"></a>

## UE::ProxyTableEditor::FProxyTableEditor::GetToolkitName

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 244 · function

```
FText UE::ProxyTableEditor::FProxyTableEditor::GetToolkitName() const
```

AST · строки 244–293

```
246 Объявляет — const auto& EditingObjs = GetEditingObjects();
248 Вызывает check( EditingObjs.Num() > 0 )
250 Объявляет — FFormatNamedArguments Args;
251 Вызывает Args.Add( TEXT("ToolkitName"), GetBaseToolkitName() )
253 Если ( EditingObjs.Num() == 1 )
255   Объявляет — const UObject* EditingObject = EditingObjs[ 0 ];
256   Возвращает FText::FromString(EditingObject->GetName())
258 Иначе
260   Объявляет — UClass* SharedBaseClass = nullptr;
261   Цикл — for( int32 x = 0; x < EditingObjs.Num(); ++x )
263     Объявляет — UObject* Obj = EditingObjs[ x ];
264     Вызывает check( Obj )
266     Объявляет — UClass* ObjClass = Cast<UClass>(Obj);
267     Если (ObjClass == nullptr)
269       Записывает в ObjClass значение Obj->GetClass()
271     Вызывает check( ObjClass )
274     Если ( SharedBaseClass == nullptr )
276       Записывает в SharedBaseClass значение ObjClass
281     Цикл с условием — while( !ObjClass->IsChildOf( SharedBaseClass ) )
283       Записывает в SharedBaseClass значение SharedBaseClass->GetSuperClass()
287   Вызывает check(SharedBaseClass)
289   Вызывает Args.Add( TEXT("NumberOfObjects"), EditingObjs.Num() )
290   Вызывает Args.Add( TEXT("ClassName"), FText::FromString( SharedBaseClass->GetName() ) )
291   Возвращает FText::Format( LOCTEXT("ToolkitTitle_EditingMultiple", "{NumberOfObjects} {ClassName} - {ToolkitName}"), Args )
```

<a id="sym-125328"></a>

## UE::ProxyTableEditor::FProxyTableEditor::GetToolkitToolTipText

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 295 · function

```
FText UE::ProxyTableEditor::FProxyTableEditor::GetToolkitToolTipText() const
```

AST · строки 295–344

```
297 Объявляет — const auto& EditingObjs = GetEditingObjects();
299 Вызывает check( EditingObjs.Num() > 0 )
301 Объявляет — FFormatNamedArguments Args;
302 Вызывает Args.Add( TEXT("ToolkitName"), GetBaseToolkitName() )
304 Если ( EditingObjs.Num() == 1 )
306   Объявляет — const UObject* EditingObject = EditingObjs[ 0 ];
307   Возвращает FAssetEditorToolkit::GetToolTipTextForObject(EditingObject)
309 Иначе
311   Объявляет — UClass* SharedBaseClass = NULL;
312   Цикл — for( int32 x = 0; x < EditingObjs.Num(); ++x )
314     Объявляет — UObject* Obj = EditingObjs[ x ];
315     Вызывает check( Obj )
317     Объявляет — UClass* ObjClass = Cast<UClass>(Obj);
318     Если (ObjClass == nullptr)
320       Записывает в ObjClass значение Obj->GetClass()
322     Вызывает check( ObjClass )
325     Если ( SharedBaseClass == nullptr )
327       Записывает в SharedBaseClass значение ObjClass
332     Цикл с условием — while( !ObjClass->IsChildOf( SharedBaseClass ) )
334       Записывает в SharedBaseClass значение SharedBaseClass->GetSuperClass()
338   Вызывает check(SharedBaseClass)
340   Вызывает Args.Add( TEXT("NumberOfObjects"), EditingObjs.Num() )
341   Вызывает Args.Add( TEXT("ClassName"), FText::FromString( SharedBaseClass->GetName() ) )
342   Возвращает FText::Format( LOCTEXT("ToolkitTitle_EditingMultipleToolTip", "{NumberOfObjects} {ClassName} - {ToolkitName}"), Args )
```

<a id="sym-125329"></a>

## UE::ProxyTableEditor::FProxyTableEditor::GetWorldCentricTabColorScale

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 346 · function

```
FLinearColor UE::ProxyTableEditor::FProxyTableEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами  0.5f, 0.0f, 0.0f, 0.5f . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–349

```
348 Возвращает FLinearColor( 0.5f, 0.0f, 0.0f, 0.5f )
```

<a id="sym-125330"></a>

## UE::ProxyTableEditor::FProxyTableEditor::SetPropertyVisibilityDelegate

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 351 · function

```
void UE::ProxyTableEditor::FProxyTableEditor::SetPropertyVisibilityDelegate(FIsPropertyVisible InVisibilityDelegate)
```

AST · строки 351–355

```
353 Вызывает DetailsView->SetIsPropertyVisibleDelegate(InVisibilityDelegate)
354 Вызывает DetailsView->ForceRefresh()
```

<a id="sym-125331"></a>

## UE::ProxyTableEditor::FProxyTableEditor::SetPropertyEditingEnabledDelegate

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 357 · function

```
void UE::ProxyTableEditor::FProxyTableEditor::SetPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled InPropertyEditingDelegate)
```

AST · строки 357–361

```
359 Вызывает DetailsView->SetIsPropertyEditingEnabledDelegate(InPropertyEditingDelegate)
360 Вызывает DetailsView->ForceRefresh()
```

<a id="sym-125332"></a>

## UE::ProxyTableEditor::FProxyTableEditor::SpawnPropertiesTab

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 363 · function

```
TSharedRef<SDockTab> UE::ProxyTableEditor::FProxyTableEditor::SpawnPropertiesTab(const FSpawnTabArgs & Args)
```

AST · строки 363–374

```
365 Вызывает check( Args.GetTabId() == PropertiesTabId )
367 Возвращает SNew(SDockTab) .Label( LOCTEXT("GenericDetailsTitle", "Details") ) .TabColorScale( GetTabColorScale() ) .OnCanCloseTab_Lambda([]() { return false; }) [ DetailsView.ToSharedRef() ]
```

<a id="sym-125333"></a>

## UE::ProxyTableEditor::FProxyTableEditor::SpawnPropertiesTab::__anon0f3fd7440102

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 370 · function

```
UE::ProxyTableEditor::FProxyTableEditor::SpawnPropertiesTab::__anon0f3fd7440102()
```

Лямбда AST · строки 370–370

```
370 Захват лямбды — []
370 Возвращает false
```

<a id="sym-125334"></a>

## UE::ProxyTableEditor::FProxyRowDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 380 · prototype

```
UE::ProxyTableEditor::FProxyRowDragDropOp::DRAG_DROP_OPERATOR_TYPE(FWidgetTemplateDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-125335"></a>

## UE::ProxyTableEditor::FProxyRowDragDropOp::New

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 385 · function

```
TSharedRef<FProxyRowDragDropOp> UE::ProxyTableEditor::FProxyRowDragDropOp::New(TSharedPtr<FProxyTableEditor::FProxyTableRow> InRow)
```

AST · строки 385–395

```
387 Объявляет — TSharedRef<FProxyRowDragDropOp> Operation = MakeShareable(new FProxyRowDragDropOp());
388 Записывает в Operation->Row значение InRow
389 Записывает в Operation->DefaultHoverText значение LOCTEXT("Proxy Row", "Proxy Row")
390 Записывает в Operation->CurrentHoverText значение Operation->DefaultHoverText
392 Вызывает Operation->Construct()
394 Возвращает Operation
```

<a id="sym-125336"></a>

## UE::ProxyTableEditor::SProxyRowHandle::SLATE_BEGIN_ARGS

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 401 · function

```
UE::ProxyTableEditor::SProxyRowHandle::SLATE_BEGIN_ARGS(SProxyRowHandle)
```

AST · строки 401–402

```
402 Пустое тело функции.
```

<a id="sym-125337"></a>

## UE::ProxyTableEditor::SProxyRowHandle::SLATE_ARGUMENT

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 403 · function

```
UE::ProxyTableEditor::SProxyRowHandle::SLATE_ARGUMENT(FProxyTableEditor *,Editor)
```

Границы Ctags · строки 403–420

```
409 Записывает в ProxyEditor значение InArgs._Editor
410 Записывает в Row значение InArgs._Row
412 Операция — ChildSlot [ SNew(SBox) .Padding(0.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .WidthOverride(16.0f) [ SNew(SImage) .Image(FCoreStyle::Get().GetBrush("VerticalBoxDragIndicatorShort")) ] ]
```

<a id="sym-125338"></a>

## UE::ProxyTableEditor::SProxyRowHandle::OnMouseButtonDown

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 422 · function

```
FReply UE::ProxyTableEditor::SProxyRowHandle::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 422–426

```
424 Вызывает ProxyEditor->SelectRow(Row)
425 Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
```

<a id="sym-125339"></a>

## UE::ProxyTableEditor::SProxyRowHandle::OnDragDetected

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 428 · function

```
FReply UE::ProxyTableEditor::SProxyRowHandle::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 428–435

```
431 Вызывает ProxyEditor->ClearSelectedRows()
433 Объявляет — TSharedRef<FProxyRowDragDropOp> DragDropOp = FProxyRowDragDropOp::New(Row);
434 Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
```

<a id="sym-125340"></a>

## UE::ProxyTableEditor::SProxyTableRow::SLATE_BEGIN_ARGS

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 446 · function

```
UE::ProxyTableEditor::SProxyTableRow::SLATE_BEGIN_ARGS(SProxyTableRow)
```

AST · строки 446–446

```
446 Пустое тело функции.
```

<a id="sym-125341"></a>

## UE::ProxyTableEditor::SProxyTableRow::SLATE_ARGUMENT

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 448 · prototype

```
UE::ProxyTableEditor::SProxyTableRow::SLATE_ARGUMENT(TSharedPtr<FProxyTableEditor::FProxyTableRow>,Entry)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The list item for this row
```

<a id="sym-125342"></a>

## UE::ProxyTableEditor::SProxyTableRow::Construct

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 455 · function

```
void UE::ProxyTableEditor::SProxyTableRow::Construct(const FArguments & Args,const TSharedRef<STableViewBase> & OwnerTableView)
```

AST · строки 455–464

```
457 Записывает в Row значение Args._Entry
458 Записывает в Editor значение Args._Editor
460 Вызывает SMultiColumnTableRow<TSharedPtr<FProxyTableEditor::FProxyTableRow>>::Construct( FSuperRowType::FArguments(), OwnerTableView )
```

<a id="sym-125343"></a>

## UE::ProxyTableEditor::SProxyTableRow::GenerateWidgetForColumn

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 467 · function

```
TSharedRef<SWidget> UE::ProxyTableEditor::SProxyTableRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 467–586

```
469 Объявляет — static FName Handles = "Handles";
470 Объявляет — static FName Key = "Key";
471 Объявляет — static FName OldKey = "OldKey";
472 Объявляет — static FName Value = "Value";
474 Если (Row->RowIndex >=0)
476   Если (ColumnName == Handles)
479     Возвращает SNew(SProxyRowHandle).Row(Row).Editor(Editor)
481   Иначе
481     Если (ColumnName == Value)
483       Объявляет — UClass* ObjectType = nullptr;
484       Если (Row->ProxyTable->Entries[Row->RowIndex].Proxy)
486         Записывает в ObjectType значение Row->ProxyTable->Entries[Row->RowIndex].Proxy->Type
488       Объявляет — bool bReadOnly = Row->ProxyTable != Editor->GetProxyTable();
489       Объявляет — TSharedPtr<SWidget> ResultWidget = ChooserEditor::FObjectChooserWidgetFactories::CreateWidget( bReadOnly, Row->ProxyTable, FObjectChooserBase::StaticStruct(), Row->ProxyTable->Entries[Row->RowIndex].ValueStruct.GetMutableMemory(), Row->ProxyTable->Entries[Row->RowIndex].ValueStruct.GetScriptStruct(), ObjectType, FOnStructPicked::CreateLambda([this](const UScriptStruct* ChosenStruct) { { const FScopedTransaction Transaction(LOCTEXT("Change Value Type", "Change Value Type")); Row->ProxyTable->Modify(true); Row->ProxyTable->Entries[Row->RowIndex].ValueStruct.InitializeAs(ChosenStruct); } ChooserEditor::FObjectChooserWidgetFactories::CreateWidget(false, Row->ProxyTable, FObjectChooserBase::StaticStruct(), Row->ProxyTable->Entries[Row->RowIndex].ValueStruct.GetMutableMemory(), Row->ProxyTable->Entries[Row->RowIndex].ValueStruct.GetScriptStruct(), Row->ProxyTable->Entries[Row->RowIndex].Proxy ? Row->ProxyTable->Entries[Row->RowIndex].Proxy->Type.Get() : UObject::StaticClass(), FOnStructPicked(), &CacheBorder); }), &CacheBorder );
510       Возвращает SNew(SOverlay) + SOverlay::Slot() [ ResultWidget.ToSharedRef() ] + SOverlay::Slot().VAlign(VAlign_Bottom) [ SNew(SSeparator).SeparatorImage(FCoreStyle::Get().GetBrush("FocusRectangle")) .Visibility_Lambda([this]() { return bDragActive && !bDropAbove ? EVisibility::Visible : EVisibility::Hidden; }) ] + SOverlay::Slot().VAlign(VAlign_Top) [ SNew(SSeparator).SeparatorImage(FCoreStyle::Get().GetBrush("FocusRectangle")) .Visibility_Lambda([this]() { return bDragActive && bDropAbove ? EVisibility::Visible : EVisibility::Hidden; }) ]
526     Иначе
526       Если (ColumnName == OldKey)
528         Объявляет — bool bReadOnly = Row->ProxyTable != Editor->GetProxyTable();
529         Возвращает SNew(SEditableTextBox) .IsEnabled(!bReadOnly) .Text_Lambda([this](){ return Row->ProxyTable->Entries.Num() > Row->RowIndex ? FText::FromName(Row->ProxyTable->Entries[Row->RowIndex].Key) : FText();}) .OnTextCommitted_Lambda([this](const FText& Text, ETextCommit::Type CommitType) { if (Row->ProxyTable->Entries.Num() > Row->RowIndex) { Row->ProxyTable->Entries[Row->RowIndex].Key = FName(Text.ToString()); } })
540       Иначе
540         Если (ColumnName == Key)
542           Объявляет — bool bReadOnly = Row->ProxyTable != Editor->GetProxyTable();
543           Возвращает SNew(SObjectPropertyEntryBox).IsEnabled(!bReadOnly) .AllowedClass(UProxyAsset::StaticClass()) .ObjectPath_Lambda([this]() { return Row->ProxyTable->Entries.Num() > Row->RowIndex ? Row->ProxyTable->Entries[Row->RowIndex].Proxy.GetPath() : FString(); }) .OnObjectChanged_Lambda([this](const FAssetData& AssetData) { if (Row->ProxyTable->Entries.Num() > Row->RowIndex) { const FScopedTransaction Transaction(LOCTEXT("Edit Proxy Asset", "Edit Proxy Asset")); Row->ProxyTable->Modify(true); Row->ProxyTable->Entries[Row->RowIndex].Proxy = Cast<UProxyAsset>(AssetData.GetAsset()); // ideally just need to rebuild the widget for the "Value" to update the UObject type filtering. // For now just trigger a full refresh Editor->UpdateTableRows(); } })
564 Иначе
567   Если (Row->RowIndex == SpecialIndex_AddRow)
570     Если (ColumnName == Value)
572       Возвращает SNew(SOverlay) + SOverlay::Slot() [ Editor->GetCreateRowComboButton().ToSharedRef() ] + SOverlay::Slot().VAlign(VAlign_Top) [ SNew(SSeparator).SeparatorImage(FCoreStyle::Get().GetBrush("FocusRectangle")) .Visibility_Lambda([this]() { return bDragActive ? EVisibility::Visible : EVisibility::Hidden; }) ]
585 Возвращает SNullWidget::NullWidget
```

<a id="sym-125344"></a>

## UE::ProxyTableEditor::SProxyTableRow::GenerateWidgetForColumn::__anon0f3fd7440202

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 495 · function

```
UE::ProxyTableEditor::SProxyTableRow::GenerateWidgetForColumn::__anon0f3fd7440202(const UScriptStruct* ChosenStruct)
```

Лямбда AST · строки 495–506

```
494 Захват лямбды — [this]
497 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Change Value Type", "Change Value Type"));
498 Вызывает Row->ProxyTable->Modify(true)
499 Вызывает Row->ProxyTable->Entries[Row->RowIndex].ValueStruct.InitializeAs(ChosenStruct)
501 Вызывает ChooserEditor::FObjectChooserWidgetFactories::CreateWidget(false, Row->ProxyTable, FObjectChooserBase::StaticStruct(), Row->ProxyTable->Entries[Row->RowIndex].ValueStruct.GetMutableMemory(), Row->ProxyTable->Entries[Row->RowIndex].ValueStruct.GetScriptStruct(), Row->ProxyTable->Entries[Row->RowIndex].Proxy ? Row->ProxyTable->Entries[Row->RowIndex].Proxy->Type.Get() : UObject::StaticClass(), FOnStructPicked(), &CacheBorder)
```

<a id="sym-125345"></a>

## UE::ProxyTableEditor::SProxyTableRow::GenerateWidgetForColumn::__anon0f3fd7440302

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 518 · function

```
UE::ProxyTableEditor::SProxyTableRow::GenerateWidgetForColumn::__anon0f3fd7440302()
```

Лямбда AST · строки 518–518

```
518 Захват лямбды — [this]
518 Возвращает bDragActive && !bDropAbove ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-125346"></a>

## UE::ProxyTableEditor::SProxyTableRow::GenerateWidgetForColumn::__anon0f3fd7440402

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 523 · function

```
UE::ProxyTableEditor::SProxyTableRow::GenerateWidgetForColumn::__anon0f3fd7440402()
```

Лямбда AST · строки 523–523

```
523 Захват лямбды — [this]
523 Возвращает bDragActive && bDropAbove ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-125347"></a>

## UE::ProxyTableEditor::SProxyTableRow::GenerateWidgetForColumn::__anon0f3fd7440502

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 531 · function

```
UE::ProxyTableEditor::SProxyTableRow::GenerateWidgetForColumn::__anon0f3fd7440502()
```

Лямбда AST · строки 531–531

```
531 Захват лямбды — [this]
531 Возвращает Row->ProxyTable->Entries.Num() > Row->RowIndex ? FText::FromName(Row->ProxyTable->Entries[Row->RowIndex].Key) : FText()
```

<a id="sym-125348"></a>

## UE::ProxyTableEditor::SProxyTableRow::GenerateWidgetForColumn::__anon0f3fd7440602

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 533 · function

```
UE::ProxyTableEditor::SProxyTableRow::GenerateWidgetForColumn::__anon0f3fd7440602(const FText& Text, ETextCommit::Type CommitType)
```

Лямбда AST · строки 533–538

```
532 Захват лямбды — [this]
534 Если (Row->ProxyTable->Entries.Num() > Row->RowIndex)
536   Записывает в Row->ProxyTable->Entries[Row->RowIndex].Key значение FName(Text.ToString())
```

<a id="sym-125349"></a>

## UE::ProxyTableEditor::SProxyTableRow::GenerateWidgetForColumn::__anon0f3fd7440702

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 546 · function

```
UE::ProxyTableEditor::SProxyTableRow::GenerateWidgetForColumn::__anon0f3fd7440702()
```

Лямбда AST · строки 546–548

```
545 Захват лямбды — [this]
547 Возвращает Row->ProxyTable->Entries.Num() > Row->RowIndex ? Row->ProxyTable->Entries[Row->RowIndex].Proxy.GetPath() : FString()
```

<a id="sym-125350"></a>

## UE::ProxyTableEditor::SProxyTableRow::GenerateWidgetForColumn::__anon0f3fd7440802

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 550 · function

```
UE::ProxyTableEditor::SProxyTableRow::GenerateWidgetForColumn::__anon0f3fd7440802(const FAssetData& AssetData)
```

Лямбда AST · строки 550–561

```
549 Захват лямбды — [this]
551 Если (Row->ProxyTable->Entries.Num() > Row->RowIndex)
553   Объявляет — const FScopedTransaction Transaction(LOCTEXT("Edit Proxy Asset", "Edit Proxy Asset"));
554   Вызывает Row->ProxyTable->Modify(true)
555   Записывает в Row->ProxyTable->Entries[Row->RowIndex].Proxy значение Cast<UProxyAsset>(AssetData.GetAsset())
559   Вызывает Editor->UpdateTableRows()
```

<a id="sym-125351"></a>

## UE::ProxyTableEditor::SProxyTableRow::GenerateWidgetForColumn::__anon0f3fd7440902

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 580 · function

```
UE::ProxyTableEditor::SProxyTableRow::GenerateWidgetForColumn::__anon0f3fd7440902()
```

Лямбда AST · строки 580–580

```
580 Захват лямбды — [this]
580 Возвращает bDragActive ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-125352"></a>

## UE::ProxyTableEditor::SProxyTableRow::OnDragEnter

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 589 · function

```
void UE::ProxyTableEditor::SProxyTableRow::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 589–600

```
591 Если (TSharedPtr<FProxyRowDragDropOp> Operation = DragDropEvent.GetOperationAs<FProxyRowDragDropOp>())
593   Если (Row->ProxyTable == Editor->GetProxyTable())
595     Записывает в bDragActive значение true
596     Объявляет — float Center = MyGeometry.Position.Y + MyGeometry.Size.Y;
597     Записывает в bDropAbove значение DragDropEvent.GetScreenSpacePosition().Y < Center
```

<a id="sym-125353"></a>

## UE::ProxyTableEditor::SProxyTableRow::OnDragLeave

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 601 · function

```
void UE::ProxyTableEditor::SProxyTableRow::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

Выполняет присваивание bDragActive из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 601–604

```
603 Записывает в bDragActive значение false
```

<a id="sym-125354"></a>

## UE::ProxyTableEditor::SProxyTableRow::OnDragOver

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 606 · function

```
FReply UE::ProxyTableEditor::SProxyTableRow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 606–618

```
608 Если (Row->ProxyTable == Editor->GetProxyTable())
610   Если (TSharedPtr<FProxyRowDragDropOp> Operation = DragDropEvent.GetOperationAs<FProxyRowDragDropOp>())
612     Объявляет — float Center = MyGeometry.AbsolutePosition.Y + MyGeometry.Size.Y/2;
613     Записывает в bDropAbove значение DragDropEvent.GetScreenSpacePosition().Y < Center
614     Возвращает FReply::Handled()
617 Возвращает FReply::Unhandled()
```

<a id="sym-125355"></a>

## UE::ProxyTableEditor::SProxyTableRow::OnDrop

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 620 · function

```
FReply UE::ProxyTableEditor::SProxyTableRow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 620–655

```
622 Если (TSharedPtr<FProxyRowDragDropOp> Operation = DragDropEvent.GetOperationAs<FProxyRowDragDropOp>())
624   Если (Row->ProxyTable == Editor->GetProxyTable())
626     Объявляет — int InsertIndex = Row->RowIndex;
627     Если (InsertIndex < 0)
629       Записывает в InsertIndex значение Editor->GetProxyTable()->Entries.Num()
631     Иначе
633       Если (!bDropAbove)
635         Операция — InsertIndex++
639     Если (Row->ProxyTable == Operation->Row->ProxyTable)
642       Объявляет — int NewIndex = Editor->MoveRow(Operation->Row->RowIndex, InsertIndex);
643       Вызывает Editor->SelectRow(NewIndex)
644       Возвращает FReply::Handled()
646     Иначе
648       Вызывает Editor->InsertEntry(Operation->Row->ProxyTable->Entries[Operation->Row->RowIndex], InsertIndex)
649       Вызывает Editor->SelectRow(InsertIndex)
650       Возвращает FReply::Handled()
654 Возвращает FReply::Unhandled()
```

<a id="sym-125356"></a>

## UE::ProxyTableEditor::FProxyTableEditor::GenerateTableRow

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 666 · function

```
TSharedRef<ITableRow> UE::ProxyTableEditor::FProxyTableEditor::GenerateTableRow(TSharedPtr<FProxyTableRow> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 666–697

```
668 Объявляет — UProxyTable* ProxyTable = Cast<UProxyTable>(EditingObjects[0]);
670 Если (InItem->RowIndex == SProxyTableRow::SpecialIndex_InheritedFrom)
672   Возвращает SNew(STableRow<TSharedRef<FProxyTableRow>>, OwnerTable) [ SNew(SHorizontalBox) + SHorizontalBox::Slot().AutoWidth() [ SNew(STextBlock) .Text(InItem->Children.Num() > 0 ? LOCTEXT("Inherited from ", "Inherited from ") : LOCTEXT("No rows inherited from ", "No rows inherited from ") ) ] + SHorizontalBox::Slot().AutoWidth() [ SNew(SHyperlink) .Text(FText::FromString(InItem->ProxyTable->GetName())) .OnNavigate_Lambda([InItem]() { AssetViewUtils::OpenEditorForAsset(InItem->ProxyTable); }) ] ]
691 Иначе
693   Возвращает SNew(SProxyTableRow, OwnerTable) .Entry(InItem).Editor(this)
```

<a id="sym-125357"></a>

## UE::ProxyTableEditor::FProxyTableEditor::GenerateTableRow::__anon0f3fd7440a02

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 685 · function

```
UE::ProxyTableEditor::FProxyTableEditor::GenerateTableRow::__anon0f3fd7440a02()
```

Лямбда AST · строки 685–687

```
684 Захват лямбды — [InItem]
686 Вызывает AssetViewUtils::OpenEditorForAsset(InItem->ProxyTable)
```

<a id="sym-125358"></a>

## UE::ProxyTableEditor::FProxyTableEditor::SelectRootProperties

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 699 · function

```
void UE::ProxyTableEditor::FProxyTableEditor::SelectRootProperties()
```

AST · строки 699–706

```
701 Если ( DetailsView.IsValid() )
704   Вызывает DetailsView->SetObjects( EditingObjects )
```

<a id="sym-125359"></a>

## UE::ProxyTableEditor::FProxyTableEditor::DeleteSelectedRows

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 708 · function

```
void UE::ProxyTableEditor::FProxyTableEditor::DeleteSelectedRows()
```

AST · строки 708–733

```
710 Объявляет — UProxyTable* ProxyTable = Cast<UProxyTable>(EditingObjects[0]);
712 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Delete Row Transaction", "Delete Row"));
713 Вызывает ProxyTable->Modify(true)
716 Объявляет — TArray<uint32> RowsToDelete;
717 Перебор — for(auto& SelectedRow:SelectedRows)
719   Если (ProxyTable->Entries.IsValidIndex(SelectedRow->Row))
721     Вызывает RowsToDelete.Add(SelectedRow->Row)
725 Вызывает RowsToDelete.Sort([](int32 A, int32 B){ return A>B; })
726 Перебор — for(uint32 RowIndex : RowsToDelete)
728   Вызывает ProxyTable->Entries.RemoveAt(RowIndex)
731 Вызывает ClearSelectedRows()
732 Вызывает UpdateTableRows()
```

<a id="sym-125360"></a>

## UE::ProxyTableEditor::FProxyTableEditor::DeleteSelectedRows::__anon0f3fd7440b02

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 725 · function

```
UE::ProxyTableEditor::FProxyTableEditor::DeleteSelectedRows::__anon0f3fd7440b02(int32 A, int32 B)
```

Лямбда AST · строки 725–725

```
725 Захват лямбды — []
725 Возвращает A>B
```

<a id="sym-125361"></a>

## UE::ProxyTableEditor::FProxyTableEditor::ClearSelectedRows

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 736 · function

```
void UE::ProxyTableEditor::FProxyTableEditor::ClearSelectedRows()
```

AST · строки 736–745

```
738 Перебор — for(UObject* SelectedRow : SelectedRows)
740   Вызывает SelectedRow->RemoveFromRoot()
742 Вызывает SelectedRows.SetNum(0)
743 Вызывает TableView->ClearSelection()
744 Вызывает SelectRootProperties()
```

<a id="sym-125362"></a>

## UE::ProxyTableEditor::FProxyTableEditor::SelectRow

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 747 · function

```
void UE::ProxyTableEditor::FProxyTableEditor::SelectRow(TSharedPtr<FProxyTableRow> Row)
```

AST · строки 747–754

```
749 Если (!TableView->IsItemSelected(Row))
751   Вызывает TableView->ClearSelection()
752   Вызывает TableView->SetItemSelection(Row, true, ESelectInfo::OnMouseClick)
```

<a id="sym-125363"></a>

## UE::ProxyTableEditor::FProxyTableEditor::InsertEntry

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 756 · function

```
void UE::ProxyTableEditor::FProxyTableEditor::InsertEntry(FProxyEntry & Entry,int RowIndex)
```

AST · строки 756–770

```
758 Объявляет — UProxyTable* Table = Cast<UProxyTable>(EditingObjects[0]);
759 Записывает в RowIndex значение FMath::Min(RowIndex,Table->Entries.Num())
761 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Move Row", "Move Row"));
763 Вызывает Table->Modify(true)
765 Записывает в RowIndex значение FMath::Clamp(RowIndex, 0, Table->Entries.Num())
767 Вызывает Table->Entries.Insert(Entry, RowIndex)
769 Вызывает UpdateTableRows()
```

<a id="sym-125364"></a>

## UE::ProxyTableEditor::FProxyTableEditor::MoveRow

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 772 · function

```
int UE::ProxyTableEditor::FProxyTableEditor::MoveRow(int SourceRowIndex,int TargetRowIndex)
```

AST · строки 772–791

```
774 Объявляет — UProxyTable* Table = Cast<UProxyTable>(EditingObjects[0]);
775 Записывает в TargetRowIndex значение FMath::Min(TargetRowIndex,Table->Entries.Num())
777 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Move Row", "Move Row"));
779 Вызывает Table->Modify(true)
781 Объявляет — FProxyEntry Entry = Table->Entries[SourceRowIndex];
782 Вызывает Table->Entries.RemoveAt(SourceRowIndex)
783 Если (SourceRowIndex < TargetRowIndex)
785   Операция — TargetRowIndex--
787 Вызывает Table->Entries.Insert(Entry, TargetRowIndex)
789 Вызывает UpdateTableRows()
790 Возвращает TargetRowIndex
```

<a id="sym-125365"></a>

## UE::ProxyTableEditor::FProxyTableEditor::TreeViewExpansionChanged

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 793 · function

```
void UE::ProxyTableEditor::FProxyTableEditor::TreeViewExpansionChanged(TSharedPtr<FProxyTableEditor::FProxyTableRow> InItem,bool bShouldBeExpanded)
```

AST · строки 793–799

```
795 Если (InItem->RowIndex == SProxyTableRow::SpecialIndex_InheritedFrom)
797   Вызывает ImportedTablesExpansionState.Add(InItem->ProxyTable, bShouldBeExpanded)
```

<a id="sym-125366"></a>

## UE::ProxyTableEditor::FProxyTableEditor::UpdateTableColumns

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 802 · function

```
void UE::ProxyTableEditor::FProxyTableEditor::UpdateTableColumns()
```

AST · строки 802–831

```
804 Вызывает HeaderRow->ClearColumns()
805 Вызывает HeaderRow->AddColumn(SHeaderRow::Column("Handles") .DefaultLabel(FText()) .ManualWidth(30))
809 Вызывает HeaderRow->AddColumn(SHeaderRow::Column("Key") .DefaultLabel(LOCTEXT("KeyColumnName", "Proxy")) .ManualWidth(500))
828 Вызывает HeaderRow->AddColumn(SHeaderRow::Column("Value") .DefaultLabel(LOCTEXT("ValueColumnName", "Value")) .ManualWidth(500))
```

<a id="sym-125367"></a>

## UE::ProxyTableEditor::FProxyTableEditor::SpawnTableTab

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 833 · function

```
TSharedRef<SDockTab> UE::ProxyTableEditor::FProxyTableEditor::SpawnTableTab(const FSpawnTabArgs & Args)
```

AST · строки 833–933

```
835 Вызывает check( Args.GetTabId() == TableTabId )
837 Объявляет — UProxyTable* ProxyTable = Cast<UProxyTable>(EditingObjects[0]);
839 Записывает в CreateRowComboButton значение SNew(SComboButton) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .ButtonContent() [ SNew(STextBlock).Text(LOCTEXT("AddRow", "+ Add Row")) ] .OnGetMenuContent_Lambda([this]() { FStructViewerInitializationOptions Options; Options.StructFilter = MakeShared<ChooserEditor::FStructFilter>(FObjectChooserBase::StaticStruct()); Options.NameTypeToDisplay = EStructViewerNameTypeToDisplay::DisplayName; TSharedRef<SWidget> Widget = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer").CreateStructViewer(Options, FOnStructPicked::CreateLambda([this](const UScriptStruct* ChosenStruct) { CreateRowComboButton->SetIsOpen(false); UProxyTable* ProxyTable = Cast<UProxyTable>(EditingObjects[0]); const FScopedTransaction Transaction(LOCTEXT("Add Row Transaction", "Add Row")); ProxyTable->Modify(true); ProxyTable->Entries.SetNum(ProxyTable->Entries.Num()+1); ProxyTable->Entries.Last().ValueStruct.InitializeAs(ChosenStruct); UpdateTableRows(); })); return Widget; })
866 Записывает в HeaderRow значение SNew(SHeaderRow)
868 Записывает в TableView значение SNew(STreeView<TSharedPtr<FProxyTableRow>>) .TreeItemsSource(&TableRows) .OnExpansionChanged(this, &FProxyTableEditor::TreeViewExpansionChanged) .OnGetChildren_Lambda( [] (TSharedPtr<FProxyTableRow> Row, TArray<TSharedPtr<FProxyTableRow>>& OutChildren) { OutChildren = Row->Children; }) .OnKeyDownHandler_Lambda([this](const FGeometry&, const FKeyEvent& Event) { if ( Event.GetKey() == EKeys::Delete) { UProxyTable* ProxyTable = GetProxyTable(); DeleteSelectedRows(); return FReply::Handled(); } return FReply::Unhandled(); }) .OnSelectionChanged_Lambda([this](TSharedPtr<FProxyTableRow> SelectedItem, ESelectInfo::Type SelectInfo) { if (SelectedItem) { for (UObject* SelectedRow : SelectedRows) { SelectedRow->RemoveFromRoot(); } SelectedRows.SetNum(0); UProxyTable* ProxyTable = Cast<UProxyTable>(EditingObjects[0]); // Get the list of objects to edit the details of TObjectPtr<UProxyRowDetails> Selection = NewObject<UProxyRowDetails>(); Selection->ProxyTable = ProxyTable; Selection->Row = SelectedItem->RowIndex; Selection->AddToRoot(); SelectedRows.Add(Selection); TArray<UObject*> DetailsObjects; for(auto& Item : SelectedRows) { DetailsObjects.Add(Item.Get()); } if( DetailsView.IsValid() ) { // Make sure details window is pointing to our object DetailsView->SetObjects( DetailsObjects ); } } }) .OnGenerateRow_Raw(this, &FProxyTableEditor::GenerateTableRow) .HeaderRow(HeaderRow)
919 Вызывает UpdateTableColumns()
920 Вызывает UpdateTableRows()
922 Возвращает SNew(SDockTab) .Label( LOCTEXT("ProxtTableTitle", "Proxy Table") ) .TabColorScale( GetTabColorScale() ) .OnCanCloseTab_Lambda([]() { return false; }) [ SNew(SScrollBox).Orientation(Orient_Horizontal) + SScrollBox::Slot() [ TableView.ToSharedRef() ] ]
```

<a id="sym-125368"></a>

## UE::ProxyTableEditor::FProxyTableEditor::SpawnTableTab::__anon0f3fd7440c02

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 846 · function

```
UE::ProxyTableEditor::FProxyTableEditor::SpawnTableTab::__anon0f3fd7440c02()
```

Лямбда AST · строки 846–864

```
845 Захват лямбды — [this]
847 Объявляет — FStructViewerInitializationOptions Options;
848 Записывает в Options.StructFilter значение MakeShared<ChooserEditor::FStructFilter>(FObjectChooserBase::StaticStruct())
849 Записывает в Options.NameTypeToDisplay значение EStructViewerNameTypeToDisplay::DisplayName
851 Объявляет — TSharedRef<SWidget> Widget = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer").CreateStructViewer(Options, FOnStructPicked::CreateLambda([this](const UScriptStruct* ChosenStruct) { CreateRowComboButton->SetIsOpen(false); UProxyTable* ProxyTable = Cast<UProxyTable>(EditingObjects[0]); const FScopedTransaction Transaction(LOCTEXT("Add Row Transaction", "Add Row")); ProxyTable->Modify(true); ProxyTable->Entries.SetNum(ProxyTable->Entries.Num()+1); ProxyTable->Entries.Last().ValueStruct.InitializeAs(ChosenStruct); UpdateTableRows(); }));
863 Возвращает Widget
```

<a id="sym-125369"></a>

## UE::ProxyTableEditor::FProxyTableEditor::SpawnTableTab::__anon0f3fd7440c02::__anon0f3fd7440d02

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 852 · function

```
UE::ProxyTableEditor::FProxyTableEditor::SpawnTableTab::__anon0f3fd7440c02::__anon0f3fd7440d02(const UScriptStruct* ChosenStruct)
```

Лямбда AST · строки 852–861

```
851 Захват лямбды — [this]
853 Вызывает CreateRowComboButton->SetIsOpen(false)
854 Объявляет — UProxyTable* ProxyTable = Cast<UProxyTable>(EditingObjects[0]);
855 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Add Row Transaction", "Add Row"));
856 Вызывает ProxyTable->Modify(true)
858 Вызывает ProxyTable->Entries.SetNum(ProxyTable->Entries.Num()+1)
859 Вызывает ProxyTable->Entries.Last().ValueStruct.InitializeAs(ChosenStruct)
860 Вызывает UpdateTableRows()
```

<a id="sym-125370"></a>

## UE::ProxyTableEditor::FProxyTableEditor::SpawnTableTab::__anon0f3fd7440e02

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 872 · function

```
UE::ProxyTableEditor::FProxyTableEditor::SpawnTableTab::__anon0f3fd7440e02(TSharedPtr<FProxyTableRow> Row, TArray<TSharedPtr<FProxyTableRow>>& OutChildren)
```

Лямбда AST · строки 872–874

```
871 Захват лямбды — []
873 Записывает в OutChildren значение Row->Children
```

<a id="sym-125371"></a>

## UE::ProxyTableEditor::FProxyTableEditor::SpawnTableTab::__anon0f3fd7440f02

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 876 · function

```
UE::ProxyTableEditor::FProxyTableEditor::SpawnTableTab::__anon0f3fd7440f02(const FGeometry&, const FKeyEvent& Event)
```

Лямбда AST · строки 876–884

```
875 Захват лямбды — [this]
877 Если ( Event.GetKey() == EKeys::Delete)
879   Объявляет — UProxyTable* ProxyTable = GetProxyTable();
880   Вызывает DeleteSelectedRows()
881   Возвращает FReply::Handled()
883 Возвращает FReply::Unhandled()
```

<a id="sym-125372"></a>

## UE::ProxyTableEditor::FProxyTableEditor::SpawnTableTab::__anon0f3fd7441002

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 886 · function

```
UE::ProxyTableEditor::FProxyTableEditor::SpawnTableTab::__anon0f3fd7441002(TSharedPtr<FProxyTableRow> SelectedItem, ESelectInfo::Type SelectInfo)
```

Лямбда AST · строки 886–914

```
885 Захват лямбды — [this]
887 Если (SelectedItem)
889   Перебор — for (UObject* SelectedRow : SelectedRows)
891     Вызывает SelectedRow->RemoveFromRoot()
893   Вызывает SelectedRows.SetNum(0)
894   Объявляет — UProxyTable* ProxyTable = Cast<UProxyTable>(EditingObjects[0]);
896   Объявляет — TObjectPtr<UProxyRowDetails> Selection = NewObject<UProxyRowDetails>();
897   Записывает в Selection->ProxyTable значение ProxyTable
898   Записывает в Selection->Row значение SelectedItem->RowIndex
899   Вызывает Selection->AddToRoot()
900   Вызывает SelectedRows.Add(Selection)
902   Объявляет — TArray<UObject*> DetailsObjects;
903   Перебор — for(auto& Item : SelectedRows)
905     Вызывает DetailsObjects.Add(Item.Get())
908   Если ( DetailsView.IsValid() )
911     Вызывает DetailsView->SetObjects( DetailsObjects )
```

<a id="sym-125373"></a>

## UE::ProxyTableEditor::FProxyTableEditor::SpawnTableTab::__anon0f3fd7441102

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 925 · function

```
UE::ProxyTableEditor::FProxyTableEditor::SpawnTableTab::__anon0f3fd7441102()
```

Лямбда AST · строки 925–925

```
925 Захват лямбды — []
925 Возвращает false
```

<a id="sym-125374"></a>

## UE::ProxyTableEditor::FProxyTableEditor::AddInheritedRows

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 935 · function

```
void UE::ProxyTableEditor::FProxyTableEditor::AddInheritedRows(UProxyTable * ProxyTable)
```

AST · строки 935–969

```
937 Если (ProxyTable == nullptr || ReferencedProxyTables.Find(ProxyTable))
939   Завершает вызов без значения
943 Вызывает ReferencedProxyTables.Add(ProxyTable)
946 Объявляет — TSharedPtr<FProxyTableRow> ParentTableRow = MakeShared<FProxyTableRow>(SProxyTableRow::SpecialIndex_InheritedFrom, ProxyTable);
947 Вызывает TableRows.Add(ParentTableRow)
949 Объявляет — bool* CachedExpansionState = ImportedTablesExpansionState.Find(ProxyTable);
950 Объявляет — bool Expansion = CachedExpansionState ? *CachedExpansionState : true;
951 Вызывает TableView->SetItemExpansion(ParentTableRow, Expansion)
953 Объявляет — int NumRows = TableRows.Num();
954 Цикл — for(int i =0; i<ProxyTable->Entries.Num(); i++)
957   Если (!ReferencedProxyEntries.Find(ProxyTable->Entries[i]))
959     Вызывает ParentTableRow->Children.Add(MakeShared<FProxyTableRow>(i, ProxyTable))
960     Вызывает ReferencedProxyEntries.Add(ProxyTable->Entries[i])
965 Перебор — for(UProxyTable* InheritedTable : ProxyTable->InheritEntriesFrom)
967   Вызывает AddInheritedRows(InheritedTable)
```

<a id="sym-125375"></a>

## UE::ProxyTableEditor::FProxyTableEditor::UpdateTableRows

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 971 · function

```
void UE::ProxyTableEditor::FProxyTableEditor::UpdateTableRows()
```

AST · строки 971–1002

```
973 Объявляет — UProxyTable* ProxyTable = Cast<UProxyTable>(EditingObjects[0]);
975 Вызывает TableRows.SetNum(0)
976 Вызывает ReferencedProxyEntries.Empty(ReferencedProxyEntries.Num())
977 Вызывает ReferencedProxyTables.Empty(ReferencedProxyTables.Num())
980 Цикл — for(int i =0; i<ProxyTable->Entries.Num(); i++)
982   Вызывает TableRows.Add(MakeShared<FProxyTableRow>(i, ProxyTable))
983   Вызывает ReferencedProxyEntries.Add(ProxyTable->Entries[i])
987 Вызывает TableRows.Add(MakeShared<FProxyTableRow>(SProxyTableRow::SpecialIndex_AddRow, ProxyTable))
989 Если (ProxyTable->InheritEntriesFrom.Num()>0)
992   Перебор — for(UProxyTable* InheritedTable : ProxyTable->InheritEntriesFrom)
994     Вызывает AddInheritedRows(InheritedTable)
998 Если (TableView.IsValid())
1000   Вызывает TableView->RebuildList()
```

<a id="sym-125376"></a>

## UE::ProxyTableEditor::FProxyTableEditor::OnObjectTransacted

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 1004 · function

```
void UE::ProxyTableEditor::FProxyTableEditor::OnObjectTransacted(UObject * InObject,const FTransactionObjectEvent & InTransactionObjectEvent)
```

AST · строки 1004–1013

```
1006 Если (UProxyTable* ModifiedProxyTable = Cast<UProxyTable>(InObject))
1008   Если (ReferencedProxyTables.Contains(ModifiedProxyTable))
1010     Вызывает UpdateTableRows()
```

<a id="sym-125377"></a>

## UE::ProxyTableEditor::FProxyTableEditor::OnObjectsReplaced

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 1015 · function

```
void UE::ProxyTableEditor::FProxyTableEditor::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 1015–1036

```
1017 Объявляет — bool bChangedAny = false;
1020 Цикл — for (int32 i = 0; i < EditingObjects.Num(); i++)
1022   Объявляет — UObject* SourceObject = EditingObjects[i];
1023   Объявляет — UObject* ReplacedObject = ReplacementMap.FindRef(SourceObject);
1025   Если (ReplacedObject && ReplacedObject != SourceObject)
1027     Записывает в EditingObjects[i] значение ReplacedObject
1028     Записывает в bChangedAny значение true
1032 Если (bChangedAny)
1034   Вызывает DetailsView->SetObjects(EditingObjects)
```

<a id="sym-125378"></a>

## UE::ProxyTableEditor::FProxyTableEditor::GetWorldCentricTabPrefix

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 1038 · function

```
FString UE::ProxyTableEditor::FProxyTableEditor::GetWorldCentricTabPrefix() const
```

AST · строки 1038–1041

```
1040 Возвращает LOCTEXT("WorldCentricTabPrefix", "Generic Asset ").ToString()
```

<a id="sym-125379"></a>

## UE::ProxyTableEditor::FProxyTableEditor::CreateEditor

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 1043 · function

```
TSharedRef<FProxyTableEditor> UE::ProxyTableEditor::FProxyTableEditor::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit,FGetDetailsViewObjects GetDetailsViewObjects)
```

AST · строки 1043–1052

```
1045 Объявляет — TSharedRef< FProxyTableEditor > NewEditor( new FProxyTableEditor() );
1047 Объявляет — TArray<UObject*> ObjectsToEdit;
1048 Вызывает ObjectsToEdit.Add( ObjectToEdit )
1049 Вызывает NewEditor->InitEditor( Mode, InitToolkitHost, ObjectsToEdit, GetDetailsViewObjects )
1051 Возвращает NewEditor
```

<a id="sym-125380"></a>

## UE::ProxyTableEditor::FProxyTableEditor::CreateEditor

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 1054 · function

```
TSharedRef<FProxyTableEditor> UE::ProxyTableEditor::FProxyTableEditor::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,const TArray<UObject * > & ObjectsToEdit,FGetDetailsViewObjects GetDetailsViewObjects)
```

AST · строки 1054–1059

```
1056 Объявляет — TSharedRef< FProxyTableEditor > NewEditor( new FProxyTableEditor() );
1057 Вызывает NewEditor->InitEditor( Mode, InitToolkitHost, ObjectsToEdit, GetDetailsViewObjects )
1058 Возвращает NewEditor
```

<a id="sym-125381"></a>

## UE::ProxyTableEditor::CreateProxyTablePropertyWidget

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 1064 · function

```
TSharedRef<SWidget> UE::ProxyTableEditor::CreateProxyTablePropertyWidget(bool bReadOnly,UObject * TransactionObject,void * Value,UClass * ResultBaseClass,UE::ChooserEditor::FChooserWidgetValueChanged ValueChanged)
```

AST · строки 1064–1073

```
1066 Объявляет — IHasContextClass* HasContextClass = Cast<IHasContextClass>(TransactionObject);
1068 Объявляет — FProxyTableContextProperty* ContextProperty = reinterpret_cast<FProxyTableContextProperty*>(Value);
1070 Возвращает SNew(UE::ChooserEditor::SPropertyAccessChainWidget).ContextClassOwner(HasContextClass).AllowFunctions(false).BindingColor("ClassPinTypeColor").TypeFilter("UProxyTable*") .PropertyBindingValue(&ContextProperty->Binding) .OnValueChanged(ValueChanged)
```

<a id="sym-125382"></a>

## UE::ProxyTableEditor::CreateLookupProxyWidget

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 1075 · function

```
TSharedRef<SWidget> UE::ProxyTableEditor::CreateLookupProxyWidget(bool bReadOnly,UObject * TransactionObject,void * Value,UClass * ResultBaseClass,ChooserEditor::FChooserWidgetValueChanged ValueChanged)
```

AST · строки 1075–1120

```
1077 Объявляет — FLookupProxy* LookupProxy = static_cast<FLookupProxy*>(Value);
1079 Объявляет — TSharedPtr<SWidget> ProxyTableWidget = UE::ChooserEditor::FObjectChooserWidgetFactories::CreateWidget(false, TransactionObject, LookupProxy->ProxyTable.GetMutableMemory(),LookupProxy->ProxyTable.GetScriptStruct(), ResultBaseClass);
1082 Объявляет — TSharedRef<SWidget> ProxyAssetWidget =SNew(SObjectPropertyEntryBox) .IsEnabled(!bReadOnly) .AllowedClass(UProxyAsset::StaticClass()) .DisplayBrowse(false) .DisplayUseSelected(false) .ObjectPath_Lambda([LookupProxy](){ return LookupProxy->Proxy.GetPath();}) .OnShouldFilterAsset_Lambda([ResultBaseClass](const FAssetData& AssetData) { if (ResultBaseClass == nullptr) { return false; } if (AssetData.IsInstanceOf(UProxyAsset::StaticClass())) { if (UProxyAsset* Proxy = Cast<UProxyAsset>(AssetData.GetAsset())) { return !(Proxy->Type && Proxy->Type->IsChildOf(ResultBaseClass)); } } return true; }) .OnObjectChanged_Lambda([TransactionObject, LookupProxy, ValueChanged](const FAssetData& AssetData) { const FScopedTransaction Transaction(LOCTEXT("Edit Chooser", "Edit Chooser")); TransactionObject->Modify(true); LookupProxy->Proxy = Cast<UProxyAsset>(AssetData.GetAsset()); ValueChanged.ExecuteIfBound(); });
1111 Возвращает SNew(SHorizontalBox) +SHorizontalBox::Slot() [ ProxyTableWidget ? ProxyTableWidget.ToSharedRef() : SNullWidget::NullWidget ] +SHorizontalBox::Slot() [ ProxyAssetWidget ]
```

<a id="sym-125383"></a>

## UE::ProxyTableEditor::CreateLookupProxyWidget::__anon0f3fd7441202

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 1087 · function

```
UE::ProxyTableEditor::CreateLookupProxyWidget::__anon0f3fd7441202()
```

Лямбда AST · строки 1087–1087

```
1087 Захват лямбды — [LookupProxy]
1087 Возвращает LookupProxy->Proxy.GetPath()
```

<a id="sym-125384"></a>

## UE::ProxyTableEditor::CreateLookupProxyWidget::__anon0f3fd7441302

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 1089 · function

```
UE::ProxyTableEditor::CreateLookupProxyWidget::__anon0f3fd7441302(const FAssetData& AssetData)
```

Лямбда AST · строки 1089–1102

```
1088 Захват лямбды — [ResultBaseClass]
1090 Если (ResultBaseClass == nullptr)
1092   Возвращает false
1094 Если (AssetData.IsInstanceOf(UProxyAsset::StaticClass()))
1096   Если (UProxyAsset* Proxy = Cast<UProxyAsset>(AssetData.GetAsset()))
1098     Возвращает !(Proxy->Type && Proxy->Type->IsChildOf(ResultBaseClass))
1101 Возвращает true
```

<a id="sym-125385"></a>

## UE::ProxyTableEditor::CreateLookupProxyWidget::__anon0f3fd7441402

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 1104 · function

```
UE::ProxyTableEditor::CreateLookupProxyWidget::__anon0f3fd7441402(const FAssetData& AssetData)
```

Лямбда AST · строки 1104–1109

```
1103 Захват лямбды — [TransactionObject, LookupProxy, ValueChanged]
1105 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Edit Chooser", "Edit Chooser"));
1106 Вызывает TransactionObject->Modify(true)
1107 Записывает в LookupProxy->Proxy значение Cast<UProxyAsset>(AssetData.GetAsset())
1108 Вызывает ValueChanged.ExecuteIfBound()
```

<a id="sym-125386"></a>

## UE::ProxyTableEditor::FProxyTableEditor::RegisterWidgets

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.cpp, строка 1122 · function

```
void UE::ProxyTableEditor::FProxyTableEditor::RegisterWidgets()
```

AST · строки 1122–1129

```
1124 Вызывает UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterWidgetCreator(FLookupProxy::StaticStruct(), CreateLookupProxyWidget)
1125 Вызывает UE::ChooserEditor::FObjectChooserWidgetFactories::RegisterWidgetCreator(FProxyTableContextProperty::StaticStruct(), CreateProxyTablePropertyWidget)
1127 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
1128 Вызывает PropertyModule.RegisterCustomClassLayout("ProxyRowDetails", FOnGetDetailCustomizationInstance::CreateStatic(&FProxyRowDetails::MakeInstance))
```

<a id="sym-125387"></a>

## UE::ProxyTableEditor::FProxyTableEditor::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 38 · prototype

```
UE::ProxyTableEditor::FProxyTableEditor::DECLARE_DELEGATE_RetVal_OneParam(TArray<UObject * >,FGetDetailsViewObjects,const TArray<UObject * > &)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (TArray<UObject * >,FGetDetailsViewObjects,const TArray<UObject * > &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-125388"></a>

## UE::ProxyTableEditor::FProxyTableEditor::RegisterTabSpawners

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 40 · prototype

```
void UE::ProxyTableEditor::FProxyTableEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0126.md#sym-125315)

<a id="sym-125389"></a>

## UE::ProxyTableEditor::FProxyTableEditor::UnregisterTabSpawners

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 41 · prototype

```
void UE::ProxyTableEditor::FProxyTableEditor::UnregisterTabSpawners(const TSharedRef<class FTabManager> & TabManager)
```

[Разбор связанной реализации](symbols-0126.md#sym-125316)

<a id="sym-125390"></a>

## UE::ProxyTableEditor::FProxyTableEditor::InitEditor

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 52 · prototype

```
void UE::ProxyTableEditor::FProxyTableEditor::InitEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,const TArray<UObject * > & ObjectsToEdit,FGetDetailsViewObjects GetDetailsViewObjects)
```

[Разбор связанной реализации](symbols-0126.md#sym-125320)

Комментарий исходника

```
Edits the specified asset object

@param	Mode					Asset editing mode for this editor (standalone or world-centric)
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	ObjectsToEdit			The object to edit
@param	GetDetailsViewObjects	If bound, a delegate to get the array of objects to use in the details view; uses ObjectsToEdit if not bound
```

<a id="sym-125391"></a>

## UE::ProxyTableEditor::FProxyTableEditor::~FProxyTableEditor

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 55 · prototype

```
UE::ProxyTableEditor::FProxyTableEditor::~FProxyTableEditor()
```

[Разбор связанной реализации](symbols-0126.md#sym-125317)

Комментарий исходника

```
Destructor
```

<a id="sym-125392"></a>

## UE::ProxyTableEditor::FProxyTableEditor::GetToolkitFName

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 58 · prototype

```
FName UE::ProxyTableEditor::FProxyTableEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125321)

Комментарий исходника

```
IToolkit interface
```

<a id="sym-125393"></a>

## UE::ProxyTableEditor::FProxyTableEditor::GetBaseToolkitName

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 59 · prototype

```
FText UE::ProxyTableEditor::FProxyTableEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125322)

<a id="sym-125394"></a>

## UE::ProxyTableEditor::FProxyTableEditor::GetToolkitName

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 60 · prototype

```
FText UE::ProxyTableEditor::FProxyTableEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125327)

<a id="sym-125395"></a>

## UE::ProxyTableEditor::FProxyTableEditor::GetToolkitToolTipText

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 61 · prototype

```
FText UE::ProxyTableEditor::FProxyTableEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125328)

<a id="sym-125396"></a>

## UE::ProxyTableEditor::FProxyTableEditor::GetWorldCentricTabPrefix

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 62 · prototype

```
FString UE::ProxyTableEditor::FProxyTableEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125378)

<a id="sym-125397"></a>

## UE::ProxyTableEditor::FProxyTableEditor::GetWorldCentricTabColorScale

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 63 · prototype

```
FLinearColor UE::ProxyTableEditor::FProxyTableEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125329)

<a id="sym-125398"></a>

## UE::ProxyTableEditor::FProxyTableEditor::IsPrimaryEditor

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 64 · function

```
bool UE::ProxyTableEditor::FProxyTableEditor::IsPrimaryEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–64

```
64 Возвращает true
```

<a id="sym-125399"></a>

## UE::ProxyTableEditor::FProxyTableEditor::IsSimpleAssetEditor

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 65 · function

```
bool UE::ProxyTableEditor::FProxyTableEditor::IsSimpleAssetEditor() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–65

```
65 Возвращает false
```

<a id="sym-125400"></a>

## UE::ProxyTableEditor::FProxyTableEditor::PostUndo

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 68 · prototype

```
void UE::ProxyTableEditor::FProxyTableEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0126.md#sym-125323)

Комментарий исходника

```
FEditorUndoClient Interface
```

<a id="sym-125401"></a>

## UE::ProxyTableEditor::FProxyTableEditor::PostRedo

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 69 · prototype

```
void UE::ProxyTableEditor::FProxyTableEditor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0126.md#sym-125324)

<a id="sym-125402"></a>

## UE::ProxyTableEditor::FProxyTableEditor::NotifyPreChange

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 72 · prototype

```
void UE::ProxyTableEditor::FProxyTableEditor::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0126.md#sym-125325)

Комментарий исходника

```
Begin FNotifyHook Interface
```

<a id="sym-125403"></a>

## UE::ProxyTableEditor::FProxyTableEditor::NotifyPostChange

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 73 · prototype

```
void UE::ProxyTableEditor::FProxyTableEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0126.md#sym-125326)

<a id="sym-125404"></a>

## UE::ProxyTableEditor::FProxyTableEditor::GetProxyTable

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 75 · function

```
UProxyTable * UE::ProxyTableEditor::FProxyTableEditor::GetProxyTable()
```

AST · строки 75–75

```
75 Возвращает Cast<UProxyTable>(EditingObjects[0])
```

<a id="sym-125405"></a>

## UE::ProxyTableEditor::FProxyTableEditor::SetPropertyVisibilityDelegate

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 78 · prototype

```
void UE::ProxyTableEditor::FProxyTableEditor::SetPropertyVisibilityDelegate(FIsPropertyVisible InVisibilityDelegate)
```

[Разбор связанной реализации](symbols-0126.md#sym-125330)

Комментарий исходника

```
Used to show or hide certain properties
```

<a id="sym-125406"></a>

## UE::ProxyTableEditor::FProxyTableEditor::SetPropertyEditingEnabledDelegate

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 80 · prototype

```
void UE::ProxyTableEditor::FProxyTableEditor::SetPropertyEditingEnabledDelegate(FIsPropertyEditingEnabled InPropertyEditingDelegate)
```

[Разбор связанной реализации](symbols-0126.md#sym-125331)

Комментарий исходника

```
Can be used to disable the details view making it read-only
```

<a id="sym-125407"></a>

## UE::ProxyTableEditor::FProxyTableEditor::FProxyTableRow::FProxyTableRow

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 84 · function

```
UE::ProxyTableEditor::FProxyTableEditor::FProxyTableRow::FProxyTableRow(int32 InIndex,UProxyTable * InProxyTable)
```

AST · строки 84–88

```
84 Инициализирует — : ProxyTable(InProxyTable), RowIndex(InIndex)
87 Пустое тело функции.
```

<a id="sym-125408"></a>

## UE::ProxyTableEditor::FProxyTableEditor::UpdateTableColumns

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 95 · prototype

```
void UE::ProxyTableEditor::FProxyTableEditor::UpdateTableColumns()
```

[Разбор связанной реализации](symbols-0126.md#sym-125366)

<a id="sym-125409"></a>

## UE::ProxyTableEditor::FProxyTableEditor::UpdateTableRows

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 96 · prototype

```
void UE::ProxyTableEditor::FProxyTableEditor::UpdateTableRows()
```

[Разбор связанной реализации](symbols-0126.md#sym-125375)

<a id="sym-125410"></a>

## UE::ProxyTableEditor::FProxyTableEditor::MoveRow

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 97 · prototype

```
int UE::ProxyTableEditor::FProxyTableEditor::MoveRow(int SourceRowIndex,int TargetIndex)
```

[Разбор связанной реализации](symbols-0126.md#sym-125364)

<a id="sym-125411"></a>

## UE::ProxyTableEditor::FProxyTableEditor::InsertEntry

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 98 · prototype

```
void UE::ProxyTableEditor::FProxyTableEditor::InsertEntry(FProxyEntry & Entry,int RowIndex)
```

[Разбор связанной реализации](symbols-0126.md#sym-125363)

<a id="sym-125412"></a>

## UE::ProxyTableEditor::FProxyTableEditor::DeleteSelectedRows

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 99 · prototype

```
void UE::ProxyTableEditor::FProxyTableEditor::DeleteSelectedRows()
```

[Разбор связанной реализации](symbols-0126.md#sym-125359)

<a id="sym-125413"></a>

## UE::ProxyTableEditor::FProxyTableEditor::ClearSelectedRows

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 100 · prototype

```
void UE::ProxyTableEditor::FProxyTableEditor::ClearSelectedRows()
```

[Разбор связанной реализации](symbols-0126.md#sym-125361)

<a id="sym-125414"></a>

## UE::ProxyTableEditor::FProxyTableEditor::SelectRow

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 101 · function

```
void UE::ProxyTableEditor::FProxyTableEditor::SelectRow(int RowIndex)
```

AST · строки 101–101

```
101 Если (TableRows.IsValidIndex(RowIndex))
101   Вызывает SelectRow(TableRows[RowIndex])
```

<a id="sym-125415"></a>

## UE::ProxyTableEditor::FProxyTableEditor::SelectRow

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 102 · prototype

```
void UE::ProxyTableEditor::FProxyTableEditor::SelectRow(TSharedPtr<FProxyTableRow> Row)
```

[Разбор связанной реализации](symbols-0126.md#sym-125362)

<a id="sym-125416"></a>

## UE::ProxyTableEditor::FProxyTableEditor::AddInheritedRows

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 104 · prototype

```
void UE::ProxyTableEditor::FProxyTableEditor::AddInheritedRows(UProxyTable * ProxyTable)
```

[Разбор связанной реализации](symbols-0126.md#sym-125374)

<a id="sym-125417"></a>

## UE::ProxyTableEditor::FProxyTableEditor::SelectRootProperties

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 105 · prototype

```
void UE::ProxyTableEditor::FProxyTableEditor::SelectRootProperties()
```

[Разбор связанной реализации](symbols-0126.md#sym-125358)

<a id="sym-125418"></a>

## UE::ProxyTableEditor::FProxyTableEditor::RegisterToolbar

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 106 · prototype

```
void UE::ProxyTableEditor::FProxyTableEditor::RegisterToolbar()
```

[Разбор связанной реализации](symbols-0126.md#sym-125318)

<a id="sym-125419"></a>

## UE::ProxyTableEditor::FProxyTableEditor::BindCommands

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 107 · prototype

```
void UE::ProxyTableEditor::FProxyTableEditor::BindCommands()
```

[Разбор связанной реализации](symbols-0126.md#sym-125319)

<a id="sym-125420"></a>

## UE::ProxyTableEditor::FProxyTableEditor::SpawnPropertiesTab

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 110 · prototype

```
TSharedRef<SDockTab> UE::ProxyTableEditor::FProxyTableEditor::SpawnPropertiesTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0126.md#sym-125332)

Комментарий исходника

```
Create the properties tab and its content
```

<a id="sym-125421"></a>

## UE::ProxyTableEditor::FProxyTableEditor::SpawnTableTab

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 112 · prototype

```
TSharedRef<SDockTab> UE::ProxyTableEditor::FProxyTableEditor::SpawnTableTab(const FSpawnTabArgs & Args)
```

[Разбор связанной реализации](symbols-0126.md#sym-125367)

Комментарий исходника

```
Create the table tab and its content
```

<a id="sym-125422"></a>

## UE::ProxyTableEditor::FProxyTableEditor::GenerateTableRow

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 114 · prototype

```
TSharedRef<ITableRow> UE::ProxyTableEditor::FProxyTableEditor::GenerateTableRow(TSharedPtr<FProxyTableRow> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0126.md#sym-125356)

<a id="sym-125423"></a>

## UE::ProxyTableEditor::FProxyTableEditor::TreeViewExpansionChanged

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 115 · prototype

```
void UE::ProxyTableEditor::FProxyTableEditor::TreeViewExpansionChanged(TSharedPtr<FProxyTableEditor::FProxyTableRow> InItem,bool bShouldBeExpanded)
```

[Разбор связанной реализации](symbols-0126.md#sym-125365)

<a id="sym-125424"></a>

## UE::ProxyTableEditor::FProxyTableEditor::OnObjectsReplaced

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 118 · prototype

```
void UE::ProxyTableEditor::FProxyTableEditor::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-0126.md#sym-125377)

Комментарий исходника

```
Called when objects need to be swapped out for new versions, like after a blueprint recompile.
```

<a id="sym-125425"></a>

## UE::ProxyTableEditor::FProxyTableEditor::OnObjectTransacted

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 119 · prototype

```
void UE::ProxyTableEditor::FProxyTableEditor::OnObjectTransacted(UObject * InObject,const FTransactionObjectEvent & InTransactionObjectEvent)
```

[Разбор связанной реализации](symbols-0126.md#sym-125376)

<a id="sym-125426"></a>

## UE::ProxyTableEditor::FProxyTableEditor::GetCreateRowComboButton

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 149 · function

```
TSharedPtr<SComboButton> & UE::ProxyTableEditor::FProxyTableEditor::GetCreateRowComboButton()
```

Границы Ctags · строки 149–149

```
149 Возвращает CreateRowComboButton
```

<a id="sym-125427"></a>

## UE::ProxyTableEditor::FProxyTableEditor::CreateEditor

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 154 · prototype

```
TSharedRef<FProxyTableEditor> UE::ProxyTableEditor::FProxyTableEditor::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,UObject * ObjectToEdit,FGetDetailsViewObjects GetDetailsViewObjects=FGetDetailsViewObjects ())
```

[Разбор связанной реализации](symbols-0126.md#sym-125379)

<a id="sym-125428"></a>

## UE::ProxyTableEditor::FProxyTableEditor::CreateEditor

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 156 · prototype

```
TSharedRef<FProxyTableEditor> UE::ProxyTableEditor::FProxyTableEditor::CreateEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,const TArray<UObject * > & ObjectsToEdit,FGetDetailsViewObjects GetDetailsViewObjects=FGetDetailsViewObjects ())
```

[Разбор связанной реализации](symbols-0126.md#sym-125380)

<a id="sym-125429"></a>

## UE::ProxyTableEditor::FProxyTableEditor::RegisterWidgets

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditor.h, строка 158 · prototype

```
void UE::ProxyTableEditor::FProxyTableEditor::RegisterWidgets()
```

[Разбор связанной реализации](symbols-0126.md#sym-125386)

<a id="sym-125430"></a>

## FProxyTableEditorCommands::FProxyTableEditorCommands

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditorCommands.h, строка 15 · function

```
FProxyTableEditorCommands::FProxyTableEditorCommands()
```

AST · строки 15–18

```
16 Инициализирует — : TCommands<FProxyTableEditorCommands>("ProxyTableEditor", NSLOCTEXT("Contexts", "ProxyTableEditor", "Proxy Table Editor"), NAME_None, FAppStyle::GetAppStyleSetName())
17 Пустое тело функции.
```

<a id="sym-125431"></a>

## FProxyTableEditorCommands::RegisterCommands

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditorCommands.h, строка 23 · function

```
void FProxyTableEditorCommands::RegisterCommands()
```

Текст тела в диапазоне Ctags · строки 23–26

```
25 Строка реализации — UI_COMMAND(EditTableSettings, "Table Settings", "Edit the root properties of the ChooserTable asset.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-125432"></a>

## UE::ProxyTableEditor::FModule::StartupModule

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditorModule.cpp, строка 16 · function

```
void UE::ProxyTableEditor::FModule::StartupModule()
```

AST · строки 16–25

```
18 Вызывает FProxyTableEditorStyle::Initialize()
19 Вызывает FProxyTableEditor::RegisterWidgets()
21 Вызывает FProxyTableEditorCommands::Register()
23 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
24 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FProxyStructOutput::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<FStructOutputDataCustomization>(); }))
```

<a id="sym-125433"></a>

## UE::ProxyTableEditor::FModule::StartupModule::__anon42130aca0102

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditorModule.cpp, строка 24 · function

```
UE::ProxyTableEditor::FModule::StartupModule::__anon42130aca0102
```

Лямбда AST · строки 24–24

```
24 Захват лямбды — []
24 Возвращает MakeShared<FStructOutputDataCustomization>()
```

<a id="sym-125434"></a>

## UE::ProxyTableEditor::FModule::ShutdownModule

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditorModule.cpp, строка 27 · function

```
void UE::ProxyTableEditor::FModule::ShutdownModule()
```

AST · строки 27–41

```
29 Вызывает FProxyTableEditorCommands::Unregister()
31 Если (UObjectInitialized() && !IsEngineExitRequested())
34   Если (FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor"))
36     Вызывает PropertyModule->UnregisterCustomPropertyTypeLayout(FProxyStructOutput::StaticStruct()->GetFName())
40 Вызывает FProxyTableEditorStyle::Shutdown()
```

<a id="sym-125435"></a>

## IMPLEMENT_MODULE

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditorModule.cpp, строка 45 · prototype

```
IMPLEMENT_MODULE(UE::ProxyTableEditor::FModule,ProxyTableEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-125436"></a>

## UE::ProxyTableEditor::FModule::StartupModule

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditorModule.h, строка 14 · prototype

```
void UE::ProxyTableEditor::FModule::StartupModule()
```

[Разбор связанной реализации](symbols-0126.md#sym-125432)

<a id="sym-125437"></a>

## UE::ProxyTableEditor::FModule::ShutdownModule

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditorModule.h, строка 15 · prototype

```
void UE::ProxyTableEditor::FModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0126.md#sym-125434)

<a id="sym-125438"></a>

## UE::ProxyTableEditor::FProxyTableEditorStyle::FProxyTableEditorStyle

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditorStyle.cpp, строка 15 · function

```
UE::ProxyTableEditor::FProxyTableEditorStyle::FProxyTableEditorStyle()
```

AST · строки 15–31

```
15 Инициализирует — : FSlateStyleSet("ProxyTableEditorStyle")
18 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
19 Объявляет — const FVector2D Icon24x24(24.0f, 24.0f);
21 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Chooser/Content"))
22 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT(""))
25 Вызывает Set("ProxyTableEditor.ProxyAssetIconLarge", new IMAGE_BRUSH_SVG("ProxyAsset_64", Icon24x24))
27 Вызывает Set("ProxyTableEditor.ProxyAnimSequenceIconLarge", new IMAGE_BRUSH_SVG("ProxyAnimSequence_64", Icon24x24))
30 Вызывает Set("ProxyTableEditor.ProxyTableIconLarge", new IMAGE_BRUSH_SVG("ProxyTable_64", Icon24x24))
```

<a id="sym-125439"></a>

## UE::ProxyTableEditor::FProxyTableEditorStyle::Initialize

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditorStyle.cpp, строка 33 · function

```
void UE::ProxyTableEditor::FProxyTableEditorStyle::Initialize()
```

AST · строки 33–40

```
35 Если (!StyleInstance.IsValid())
37   Записывает в StyleInstance значение MakeShared<FProxyTableEditorStyle>()
38   Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleInstance)
```

<a id="sym-125440"></a>

## UE::ProxyTableEditor::FProxyTableEditorStyle::Shutdown

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditorStyle.cpp, строка 42 · function

```
void UE::ProxyTableEditor::FProxyTableEditorStyle::Shutdown()
```

AST · строки 42–47

```
44 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleInstance)
45 Вызывает ensure(StyleInstance.IsUnique())
46 Вызывает StyleInstance.Reset()
```

<a id="sym-125441"></a>

## UE::ProxyTableEditor::FProxyTableEditorStyle::Get

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditorStyle.cpp, строка 49 · function

```
const ISlateStyle & UE::ProxyTableEditor::FProxyTableEditorStyle::Get()
```

Границы Ctags · строки 49–52

```
51 Возвращает *StyleInstance
```

<a id="sym-125442"></a>

## UE::ProxyTableEditor::FProxyTableEditorStyle::FProxyTableEditorStyle

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditorStyle.h, строка 13 · prototype

```
UE::ProxyTableEditor::FProxyTableEditorStyle::FProxyTableEditorStyle()
```

[Разбор связанной реализации](symbols-0126.md#sym-125438)

<a id="sym-125443"></a>

## UE::ProxyTableEditor::FProxyTableEditorStyle::Initialize

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditorStyle.h, строка 14 · prototype

```
void UE::ProxyTableEditor::FProxyTableEditorStyle::Initialize()
```

[Разбор связанной реализации](symbols-0126.md#sym-125439)

<a id="sym-125444"></a>

## UE::ProxyTableEditor::FProxyTableEditorStyle::Shutdown

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditorStyle.h, строка 15 · prototype

```
void UE::ProxyTableEditor::FProxyTableEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0126.md#sym-125440)

<a id="sym-125445"></a>

## UE::ProxyTableEditor::FProxyTableEditorStyle::Get

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableEditorStyle.h, строка 17 · prototype

```
const ISlateStyle & UE::ProxyTableEditor::FProxyTableEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0126.md#sym-125441)

<a id="sym-125446"></a>

## UProxyTableFactory::UProxyTableFactory

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableFactory.cpp, строка 8 · function

```
UProxyTableFactory::UProxyTableFactory()
```

AST · строки 8–13

```
10 Записывает в bCreateNew значение true
11 Записывает в bEditAfterNew значение true
12 Записывает в SupportedClass значение UProxyTable::StaticClass()
```

<a id="sym-125447"></a>

## UProxyTableFactory::ConfigureProperties

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableFactory.cpp, строка 15 · function

```
bool UProxyTableFactory::ConfigureProperties()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–18

```
17 Возвращает true
```

<a id="sym-125448"></a>

## UProxyTableFactory::FactoryCreateNew

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableFactory.cpp, строка 20 · function

```
UObject * UProxyTableFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

AST · строки 20–23

```
22 Возвращает NewObject<UProxyTable>(InParent, Class, Name, Flags | RF_Public | RF_Standalone | RF_Transactional | RF_LoadCompleted)
```

<a id="sym-125449"></a>

## UProxyTableFactory::UProxyTableFactory

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableFactory.h, строка 14 · prototype

```
UProxyTableFactory::UProxyTableFactory()
```

[Разбор связанной реализации](symbols-0126.md#sym-125446)

<a id="sym-125450"></a>

## UProxyTableFactory::ConfigureProperties

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableFactory.h, строка 16 · prototype

```
bool UProxyTableFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0126.md#sym-125447)

<a id="sym-125451"></a>

## UProxyTableFactory::FactoryCreateNew

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableFactory.h, строка 17 · prototype

```
UObject * UProxyTableFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

[Разбор связанной реализации](symbols-0126.md#sym-125448)

<a id="sym-125452"></a>

## UProxyTableFactory::FactoryCreateNew

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableFactory.h, строка 18 · function

```
UObject * UProxyTableFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

Возвращает результат FactoryCreateNew с аргументами Class, InParent, Name, Flags, Context, Warn, NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает FactoryCreateNew(Class, InParent, Name, Flags, Context, Warn, NAME_None)
```

<a id="sym-125453"></a>

## UProxyTableFactory::GetNewAssetThumbnailOverride

Plugins/Chooser/Source/ProxyTableEditor/Private/ProxyTableFactory.h, строка 22 · function

```
FName UProxyTableFactory::GetNewAssetThumbnailOverride() const
```

AST · строки 22–22

```
22 Возвращает "ProxyTableEditor.ProxyTableIconLarge"
```

<a id="sym-125454"></a>

## UE::ProxyTableEditor::FStructOutputDataCustomization::CustomizeHeader

Plugins/Chooser/Source/ProxyTableEditor/Private/StructOutputDataCustomization.cpp, строка 25 · function

```
void UE::ProxyTableEditor::FStructOutputDataCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 25–185

```
27 Объявляет — FProperty* Property = PropertyHandle->GetProperty();
29 Объявляет — UClass* ContextClass = nullptr;
31 Объявляет — static FName ProxyPropertyName = "Proxy";
34 Объявляет — TSharedPtr<IPropertyUtilities> PropUtils = CustomizationUtils.GetPropertyUtilities();
36 Объявляет — IHasContextClass* HasContext = nullptr;
38 Если (TSharedPtr<IPropertyHandle> ArrayHandle = PropertyHandle->GetParentHandle())
41   Если (TSharedPtr<IPropertyHandle> ProxyEntryHandle = ArrayHandle->GetParentHandle())
44     Если (TSharedPtr<IPropertyHandle> ProxyHandle = ProxyEntryHandle->GetChildHandle(ProxyPropertyName))
46       Если (FProperty* ProxyProperty = ProxyHandle->GetProperty())
48         Если (FObjectProperty* ProxyObjectProperty = CastField<FObjectProperty>(ProxyProperty))
50           Объявляет — void* ValuePtr = nullptr;
51           Вызывает ProxyHandle->GetValueData(ValuePtr)
52           Объявляет — const TObjectPtr<UProxyAsset>& ProxyAssetReference = *reinterpret_cast<TObjectPtr<UProxyAsset>*>(ValuePtr);
54           Если (ProxyAssetReference)
57             Записывает в HasContext значение static_cast<IHasContextClass*>(ProxyAssetReference->GetInterfaceAddress(UHasContextClass::StaticClass()))
65 Объявляет — static const FName BindingName = "Binding";
66 Объявляет — TSharedPtr<IPropertyHandle> BindingHandle = PropertyHandle->GetChildHandle(BindingName);
68 Объявляет — static const FName ValueName = "Value";
69 Объявляет — TSharedPtr<IPropertyHandle> ValueHandle = PropertyHandle->GetChildHandle(ValueName);
71 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(UE::ChooserEditor::SPropertyAccessChainWidget).ContextClassOwner(HasContext).TypeFilter("struct").BindingColor("StructPinTypeColor").AllowFunctions(false) .PropertyBindingValue_Lambda([BindingHandle]() { void* data; BindingHandle->GetValueData(data); return reinterpret_cast<FChooserPropertyBinding*>(data); }) .OnAddBinding_Lambda([HasContext, ValueHandle, BindingHandle, PropUtils](FName InPropertyName, const TArray<FBindingChainElement>& InBindingChain) { TArray<UObject*> OuterObjects; BindingHandle->GetOuterObjects(OuterObjects); const FScopedTransaction Transaction(LOCTEXT("Change Property Binding", "Change Property Binding")); for (uint32 i=0; i<BindingHandle->GetNumOuterObjects(); i++) { // Set the binding void* ValuePtr = nullptr; BindingHandle->GetValueData(ValuePtr); FChooserPropertyBinding* PropertyValue = reinterpret_cast<FChooserPropertyBinding*>(ValuePtr); if (PropertyValue != nullptr) { BindingHandle->NotifyPreChange(); OuterObjects[i]->Modify(true); Chooser::CopyPropertyChain(InBindingChain, *PropertyValue); PropertyValue->Compile(HasContext); FChooserStructPropertyBinding* StructPropertyBinding = static_cast<FChooserStructPropertyBinding*>(PropertyValue); if (InBindingChain.Num() > 1) { FField* Property = InBindingChain.Last().Field.ToField(); if (const FStructProperty* StructProperty = CastField<const FStructProperty>(Property)) { StructPropertyBinding->StructType = StructProperty->Struct; StructPropertyBinding->DisplayName = StructProperty->GetDisplayNameText().ToString(); } } else if (InBindingChain.Num() ==1) { // directly bound to context struct int Index = InBindingChain[0].ArrayIndex; TConstArrayView<FInstancedStruct> ContextData = HasContext->GetContextData(); if (const FContextObjectTypeStruct* StructContextData = ContextData[Index].GetPtr<FContextObjectTypeStruct>()) { StructPropertyBinding->StructType = StructContextData->Struct; StructPropertyBinding->DisplayName = StructContextData->Struct->GetAuthoredName(); } } // reset the type of the FInstancedStruct storing the value ValueHandle->GetValueData(ValuePtr); FInstancedStruct* ValueStruct = reinterpret_cast<FInstancedStruct*>(ValuePtr); // begin Temporary data conversion codepath if (StructPropertyBinding->StructType == FChooserPlayerSettings::StaticStruct() && (ValueStruct->IsValid() && ValueStruct->GetScriptStruct()->GetName() == "ProxyPropPoseParams")) { const UScriptStruct* Struct = ValueStruct->GetScriptStruct(); const void* StructData = ValueStruct->GetMemory(); FDoubleProperty* FrameProperty = CastField<FDoubleProperty>(Struct->CustomFindProperty("Frame")); double Frame = 0.0; FrameProperty->GetValue_InContainer(StructData, &Frame); FBoolProperty* IsMirroredProperty = CastField<FBoolProperty>(Struct->CustomFindProperty("IsMirrored")); bool bIsMirrored = false; IsMirroredProperty->GetValue_InContainer(StructData, &bIsMirrored); FMapProperty* CurvesProperty = CastField<FMapProperty>(Struct->CustomFindProperty("Curves")); // copy Map TMap<FName,double> Map = *reinterpret_cast<const TMap<FName, double>*>(static_cast<const uint8*>(StructData) + CurvesProperty->GetOffset_ForInternal()); ValueStruct->InitializeAs(StructPropertyBinding->StructType); FChooserPlayerSettings* ChooserPlayerSettings = reinterpret_cast<FChooserPlayerSettings*>(ValueStruct->GetMutableMemory()); ChooserPlayerSettings->PlaybackRate = 0.0; ChooserPlayerSettings->StartTime = Frame / 30.0; ChooserPlayerSettings->bMirror = bIsMirrored; for (auto& pair : Map) { ChooserPlayerSettings->CurveOverrides.Values.Add(FAnimCurveOverride{pair.Key, (float)pair.Value}); } } else // END Temporary data conversion codepath if (ValueStruct->GetScriptStruct() != StructPropertyBinding->StructType) { ValueStruct->InitializeAs(StructPropertyBinding->StructType); if (PropUtils.IsValid()) { PropUtils->ForceRefresh(); } } BindingHandle->NotifyPostChange(EPropertyChangeType::ValueSet); ValueHandle->NotifyPostChange(EPropertyChangeType::ValueSet); } } }) ]
```

<a id="sym-125455"></a>

## UE::ProxyTableEditor::FStructOutputDataCustomization::CustomizeHeader::__anon2088587c0102

Plugins/Chooser/Source/ProxyTableEditor/Private/StructOutputDataCustomization.cpp, строка 80 · function

```
UE::ProxyTableEditor::FStructOutputDataCustomization::CustomizeHeader::__anon2088587c0102()
```

Лямбда AST · строки 80–84

```
79 Захват лямбды — [BindingHandle]
81 Объявляет — void* data;
82 Вызывает BindingHandle->GetValueData(data)
83 Возвращает reinterpret_cast<FChooserPropertyBinding*>(data)
```

<a id="sym-125456"></a>

## UE::ProxyTableEditor::FStructOutputDataCustomization::CustomizeHeader::__anon2088587c0202

Plugins/Chooser/Source/ProxyTableEditor/Private/StructOutputDataCustomization.cpp, строка 86 · function

```
UE::ProxyTableEditor::FStructOutputDataCustomization::CustomizeHeader::__anon2088587c0202(FName InPropertyName, const TArray<FBindingChainElement>& InBindingChain)
```

Лямбда AST · строки 86–183

```
85 Захват лямбды — [HasContext, ValueHandle, BindingHandle, PropUtils]
87 Объявляет — TArray<UObject*> OuterObjects;
88 Вызывает BindingHandle->GetOuterObjects(OuterObjects)
89 Объявляет — const FScopedTransaction Transaction(LOCTEXT("Change Property Binding", "Change Property Binding"));
91 Цикл — for (uint32 i=0; i<BindingHandle->GetNumOuterObjects(); i++)
94   Объявляет — void* ValuePtr = nullptr;
95   Вызывает BindingHandle->GetValueData(ValuePtr)
96   Объявляет — FChooserPropertyBinding* PropertyValue = reinterpret_cast<FChooserPropertyBinding*>(ValuePtr);
98   Если (PropertyValue != nullptr)
100     Вызывает BindingHandle->NotifyPreChange()
102     Вызывает OuterObjects[i]->Modify(true)
103     Вызывает Chooser::CopyPropertyChain(InBindingChain, *PropertyValue)
104     Вызывает PropertyValue->Compile(HasContext)
106     Объявляет — FChooserStructPropertyBinding* StructPropertyBinding = static_cast<FChooserStructPropertyBinding*>(PropertyValue);
108     Если (InBindingChain.Num() > 1)
110       Объявляет — FField* Property = InBindingChain.Last().Field.ToField();
111       Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(Property))
113         Записывает в StructPropertyBinding->StructType значение StructProperty->Struct
114         Записывает в StructPropertyBinding->DisplayName значение StructProperty->GetDisplayNameText().ToString()
117     Иначе
117       Если (InBindingChain.Num() ==1)
120         Объявляет — int Index = InBindingChain[0].ArrayIndex;
121         Объявляет — TConstArrayView<FInstancedStruct> ContextData = HasContext->GetContextData();
122         Если (const FContextObjectTypeStruct* StructContextData = ContextData[Index].GetPtr<FContextObjectTypeStruct>())
124           Записывает в StructPropertyBinding->StructType значение StructContextData->Struct
125           Записывает в StructPropertyBinding->DisplayName значение StructContextData->Struct->GetAuthoredName()
130     Вызывает ValueHandle->GetValueData(ValuePtr)
131     Объявляет — FInstancedStruct* ValueStruct = reinterpret_cast<FInstancedStruct*>(ValuePtr);
134     Если (StructPropertyBinding->StructType == FChooserPlayerSettings::StaticStruct() && (ValueStruct->IsValid() && ValueStruct->GetScriptStruct()->GetName() == "ProxyPropPoseParams"))
137       Объявляет — const UScriptStruct* Struct = ValueStruct->GetScriptStruct();
138       Объявляет — const void* StructData = ValueStruct->GetMemory();
140       Объявляет — FDoubleProperty* FrameProperty = CastField<FDoubleProperty>(Struct->CustomFindProperty("Frame"));
141       Объявляет — double Frame = 0.0;
142       Вызывает FrameProperty->GetValue_InContainer(StructData, &Frame)
144       Объявляет — FBoolProperty* IsMirroredProperty = CastField<FBoolProperty>(Struct->CustomFindProperty("IsMirrored"));
145       Объявляет — bool bIsMirrored = false;
146       Вызывает IsMirroredProperty->GetValue_InContainer(StructData, &bIsMirrored)
148       Объявляет — FMapProperty* CurvesProperty = CastField<FMapProperty>(Struct->CustomFindProperty("Curves"));
150       Объявляет — TMap<FName,double> Map = *reinterpret_cast<const TMap<FName, double>*>(static_cast<const uint8*>(StructData) + CurvesProperty->GetOffset_ForInternal());
152       Вызывает ValueStruct->InitializeAs(StructPropertyBinding->StructType)
154       Объявляет — FChooserPlayerSettings* ChooserPlayerSettings = reinterpret_cast<FChooserPlayerSettings*>(ValueStruct->GetMutableMemory());
156       Записывает в ChooserPlayerSettings->PlaybackRate значение 0.0
157       Записывает в ChooserPlayerSettings->StartTime значение Frame / 30.0
158       Записывает в ChooserPlayerSettings->bMirror значение bIsMirrored
160       Перебор — for (auto& pair : Map)
162         Вызывает ChooserPlayerSettings->CurveOverrides.Values.Add(FAnimCurveOverride{pair.Key, (float)pair.Value})
166     Иначе
168       Если (ValueStruct->GetScriptStruct() != StructPropertyBinding->StructType)
170         Вызывает ValueStruct->InitializeAs(StructPropertyBinding->StructType)
171         Если (PropUtils.IsValid())
173           Вызывает PropUtils->ForceRefresh()
178     Вызывает BindingHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
179     Вызывает ValueHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-125457"></a>

## UE::ProxyTableEditor::FStructOutputDataCustomization::CustomizeChildren

Plugins/Chooser/Source/ProxyTableEditor/Private/StructOutputDataCustomization.cpp, строка 187 · function

```
void UE::ProxyTableEditor::FStructOutputDataCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 187–204

```
189 Объявляет — static FName ValueName = "Value";
191 Объявляет — uint32 NumChildren = 0;
192 Вызывает StructPropertyHandle->GetNumChildren(NumChildren)
194 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
196   Объявляет — TSharedPtr<IPropertyHandle> CurrentProperty = StructPropertyHandle->GetChildHandle(ChildIndex);
197   Если (CurrentProperty->GetProperty()->GetFName() == ValueName)
200     Объявляет — TSharedRef<FInstancedStructDataDetails> DataDetails = MakeShared<FInstancedStructDataDetails>(CurrentProperty);
201     Вызывает ChildBuilder.AddCustomBuilder(DataDetails)
```

<a id="sym-125458"></a>

## UE::ProxyTableEditor::FStructOutputDataCustomization::FStructOutputDataCustomization

Plugins/Chooser/Source/ProxyTableEditor/Private/StructOutputDataCustomization.h, строка 13 · function

```
UE::ProxyTableEditor::FStructOutputDataCustomization::FStructOutputDataCustomization()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-125459"></a>

## UE::ProxyTableEditor::FStructOutputDataCustomization::CustomizeHeader

Plugins/Chooser/Source/ProxyTableEditor/Private/StructOutputDataCustomization.h, строка 16 · prototype

```
void UE::ProxyTableEditor::FStructOutputDataCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0126.md#sym-125454)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-125460"></a>

## UE::ProxyTableEditor::FStructOutputDataCustomization::CustomizeChildren

Plugins/Chooser/Source/ProxyTableEditor/Private/StructOutputDataCustomization.h, строка 17 · prototype

```
void UE::ProxyTableEditor::FStructOutputDataCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0126.md#sym-125457)

<a id="sym-125461"></a>

## UK2Node_EvaluateProxy::UK2Node_EvaluateProxy

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 42 · function

```
UK2Node_EvaluateProxy::UK2Node_EvaluateProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 42–46

```
43 Инициализирует — : Super(ObjectInitializer)
45 Записывает в NodeTooltip значение LOCTEXT("NodeTooltip", "Evaluates an Proxy Table, and returns the resulting Object or Objects.")
```

<a id="sym-125462"></a>

## UK2Node_EvaluateProxy::UnregisterProxyCallback

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 48 · function

```
void UK2Node_EvaluateProxy::UnregisterProxyCallback()
```

AST · строки 48–55

```
50 Если (CurrentCallbackProxy)
52   Вызывает CurrentCallbackProxy->OnTypeChanged.RemoveAll(this)
53   Записывает в CurrentCallbackProxy значение nullptr
```

<a id="sym-125463"></a>

## UK2Node_EvaluateProxy::BeginDestroy

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 57 · function

```
void UK2Node_EvaluateProxy::BeginDestroy()
```

AST · строки 57–62

```
59 Вызывает UnregisterProxyCallback()
61 Вызывает Super::BeginDestroy()
```

<a id="sym-125464"></a>

## UK2Node_EvaluateProxy::PostEditUndo

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 64 · function

```
void UK2Node_EvaluateProxy::PostEditUndo()
```

AST · строки 64–68

```
66 Вызывает Super::PostEditUndo()
67 Вызывает ProxyChanged()
```

<a id="sym-125465"></a>

## UK2Node_EvaluateProxy::DestroyNode

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 70 · function

```
void UK2Node_EvaluateProxy::DestroyNode()
```

AST · строки 70–74

```
72 Вызывает UnregisterProxyCallback()
73 Вызывает Super::DestroyNode()
```

<a id="sym-125466"></a>

## UK2Node_EvaluateProxy::ProxyChanged

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 76 · function

```
void UK2Node_EvaluateProxy::ProxyChanged()
```

AST · строки 76–91

```
78 Если (Proxy != CurrentCallbackProxy)
80   Вызывает UnregisterProxyCallback()
82   Если (Proxy)
84     Вызывает Proxy->OnTypeChanged.AddUObject(this, &UK2Node_EvaluateProxy::TypeChanged)
87   Записывает в CurrentCallbackProxy значение Proxy
89   Вызывает AllocateDefaultPins()
```

<a id="sym-125467"></a>

## UK2Node_EvaluateProxy::TypeChanged

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 93 · function

```
void UK2Node_EvaluateProxy::TypeChanged(const UClass *)
```

Передаёт управление AllocateDefaultPins без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает AllocateDefaultPins()
```

<a id="sym-125468"></a>

## UK2Node_EvaluateProxy::PreloadRequiredAssets

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 99 · function

```
void UK2Node_EvaluateProxy::PreloadRequiredAssets()
```

AST · строки 99–107

```
101 Если (Proxy)
103   Вызывает Proxy->ConditionalPreload()
106 Вызывает Super::PreloadRequiredAssets()
```

<a id="sym-125469"></a>

## UK2Node_EvaluateProxy::AllocateDefaultPins

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 109 · function

```
void UK2Node_EvaluateProxy::AllocateDefaultPins()
```

AST · строки 109–128

```
111 Вызывает Super::AllocateDefaultPins()
113 Объявляет — UClass* ProxyResultType = UObject::StaticClass();
115 Если (Proxy && Proxy->Type)
117   Записывает в ProxyResultType значение Proxy->Type
120 Если (UEdGraphPin* ResultPin = FindPin(TEXT("Result"), EGPD_Output))
122   Записывает в ResultPin->PinType.PinSubCategoryObject значение ProxyResultType
124 Иначе
126   Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Object, ProxyResultType, TEXT("Result"))
```

<a id="sym-125470"></a>

## UK2Node_EvaluateProxy::GetNodeTitle

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 130 · function

```
FText UK2Node_EvaluateProxy::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 130–133

```
132 Возвращает LOCTEXT("EvaluateProxy_Title", "Evaluate Proxy (Deprecated)")
```

<a id="sym-125471"></a>

## UK2Node_EvaluateProxy::GetPinDisplayName

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 135 · function

```
FText UK2Node_EvaluateProxy::GetPinDisplayName(const UEdGraphPin * Pin) const
```

Возвращает результат FText::FromName с аргументами Pin->PinName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает FText::FromName(Pin->PinName)
```

<a id="sym-125472"></a>

## UK2Node_EvaluateProxy::PostEditChangeProperty

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 140 · function

```
void UK2Node_EvaluateProxy::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 140–151

```
142 Если (PropertyChangedEvent.Property->GetName() == "Proxy")
144   Вызывает ProxyChanged()
146 Если (PropertyChangedEvent.Property->GetName() == "Mode")
148   Вызывает AllocateDefaultPins()
150 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-125473"></a>

## UK2Node_EvaluateProxy::PostLoad

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 153 · function

```
void UK2Node_EvaluateProxy::PostLoad()
```

AST · строки 153–157

```
155 Вызывает Super::PostLoad()
156 Вызывает ProxyChanged()
```

<a id="sym-125474"></a>

## UK2Node_EvaluateProxy::PinConnectionListChanged

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 159 · function

```
void UK2Node_EvaluateProxy::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 159–164

```
161 Вызывает Modify()
163 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-125475"></a>

## UK2Node_EvaluateProxy::PinDefaultValueChanged

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 166 · function

```
void UK2Node_EvaluateProxy::PinDefaultValueChanged(UEdGraphPin * Pin)
```

Передаёт управление Super::PinDefaultValueChanged с аргументами Pin. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает Super::PinDefaultValueChanged(Pin)
```

<a id="sym-125476"></a>

## UK2Node_EvaluateProxy::PinTypeChanged

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 171 · function

```
void UK2Node_EvaluateProxy::PinTypeChanged(UEdGraphPin * Pin)
```

Передаёт управление Super::PinTypeChanged с аргументами Pin. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает Super::PinTypeChanged(Pin)
```

<a id="sym-125477"></a>

## UK2Node_EvaluateProxy::GetTooltipText

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 176 · function

```
FText UK2Node_EvaluateProxy::GetTooltipText() const
```

AST · строки 176–179

```
178 Возвращает NodeTooltip
```

<a id="sym-125478"></a>

## UK2Node_EvaluateProxy::PostReconstructNode

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 181 · function

```
void UK2Node_EvaluateProxy::PostReconstructNode()
```

Передаёт управление Super::PostReconstructNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 181–184

```
183 Вызывает Super::PostReconstructNode()
```

<a id="sym-125479"></a>

## UK2Node_EvaluateProxy::ExpandNode

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 186 · function

```
void UK2Node_EvaluateProxy::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 186–220

```
188 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
190 Объявляет — UEdGraphPin* ResultPin = FindPinChecked(TEXT("Result"));
191 Если (ResultPin->HasAnyConnections())
193   Объявляет — UK2Node_CallFunction* CallFunction = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
194   Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(CallFunction, this)
196   Вызывает CallFunction->SetFromFunction(UProxyTableFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UProxyTableFunctionLibrary, EvaluateProxyAsset)))
197   Вызывает CallFunction->AllocateDefaultPins()
199   Объявляет — UK2Node_Self* SelfNode = CompilerContext.SpawnIntermediateNode<UK2Node_Self>(this, SourceGraph);
200   Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(SelfNode, this)
201   Вызывает SelfNode->AllocateDefaultPins()
203   Вызывает SelfNode->FindPin(TEXT("self"))->MakeLinkTo(CallFunction->FindPin(TEXT("ContextObject")))
205   Объявляет — UEdGraphPin* ProxyAssetPin = CallFunction->FindPin(TEXT("Proxy"));
206   Вызывает CallFunction->GetSchema()->TrySetDefaultObject(*ProxyAssetPin, Proxy)
208   Объявляет — UEdGraphPin* OutputPin = CallFunction->GetReturnValuePin();
210   Если (Proxy && Proxy->Type)
212     Объявляет — UEdGraphPin* OutputClassPin = CallFunction->FindPin(TEXT("ObjectClass"));
213     Вызывает CallFunction->GetSchema()->TrySetDefaultObject(*OutputClassPin, Proxy->Type)
216   Вызывает CompilerContext.MovePinLinksToIntermediate(*ResultPin, *OutputPin)
219 Вызывает BreakAllNodeLinks()
```

<a id="sym-125480"></a>

## UK2Node_EvaluateProxy::DoPinsMatchForReconstruction

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 222 · function

```
UK2Node::ERedirectType UK2Node_EvaluateProxy::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

AST · строки 222–265

```
224 Объявляет — ERedirectType RedirectType = ERedirectType_None;
227 Если (NewPin->PinName.ToString().Equals(OldPin->PinName.ToString(), ESearchCase::CaseSensitive))
230   Объявляет — UEdGraph* OuterGraph = GetGraph();
231   Если ( OuterGraph && OuterGraph->Schema )
233     Объявляет — const UEdGraphSchema_K2* K2Schema = Cast<const UEdGraphSchema_K2>(GetSchema());
234     Если ( !K2Schema || K2Schema->IsSelfPin(*NewPin) || K2Schema->ArePinTypesCompatible(OldPin->PinType, NewPin->PinType) )
236       Записывает в RedirectType значение ERedirectType_Name
238     Иначе
240       Записывает в RedirectType значение ERedirectType_None
244 Иначе
247   Если (UK2Node* Node = Cast<UK2Node>(NewPin->GetOwningNode()))
250     Объявляет — TArray<FString> OldPinNames;
251     Вызывает GetRedirectPinNames(*OldPin, OldPinNames)
253     Объявляет — FName NewPinName;
254     Записывает в RedirectType значение ShouldRedirectParam(OldPinNames, /*out*/ NewPinName, Node)
257     Если ((RedirectType != ERedirectType_None) && (!NewPin->PinName.ToString().Equals(NewPinName.ToString(), ESearchCase::CaseSensitive)))
259       Записывает в RedirectType значение ERedirectType_None
264 Возвращает RedirectType
```

<a id="sym-125481"></a>

## UK2Node_EvaluateProxy::IsConnectionDisallowed

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 267 · function

```
bool UK2Node_EvaluateProxy::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

Возвращает результат Super::IsConnectionDisallowed с аргументами MyPin, OtherPin, OutReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает Super::IsConnectionDisallowed(MyPin, OtherPin, OutReason)
```

<a id="sym-125482"></a>

## UK2Node_EvaluateProxy::GetMenuActions

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 272 · function

```
void UK2Node_EvaluateProxy::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 272–290

```
278 Объявляет — UClass* ActionKey = GetClass();
283 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
285   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
286   Вызывает check(NodeSpawner != nullptr)
288   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-125483"></a>

## UK2Node_EvaluateProxy::GetMenuCategory

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 292 · function

```
FText UK2Node_EvaluateProxy::GetMenuCategory() const
```

Возвращает результат FEditorCategoryUtils::GetCommonCategory с аргументами FCommonEditorCategory::Animation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–295

```
294 Возвращает FEditorCategoryUtils::GetCommonCategory(FCommonEditorCategory::Animation)
```

<a id="sym-125484"></a>

## UK2Node_EvaluateProxy2::UK2Node_EvaluateProxy2

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 303 · function

```
UK2Node_EvaluateProxy2::UK2Node_EvaluateProxy2(const FObjectInitializer & ObjectInitializer)
```

AST · строки 303–307

```
304 Инициализирует — : Super(ObjectInitializer)
306 Записывает в NodeTooltip значение LOCTEXT("EvaluateChooser2Tooltip", "Evaluates an Chooser Table, and returns the resulting Object or Objects.")
```

<a id="sym-125485"></a>

## UK2Node_EvaluateProxy2::UnregisterProxyCallback

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 309 · function

```
void UK2Node_EvaluateProxy2::UnregisterProxyCallback()
```

AST · строки 309–317

```
311 Если (CurrentCallbackProxy)
313   Вызывает CurrentCallbackProxy->OnTypeChanged.RemoveAll(this)
314   Вызывает CurrentCallbackProxy->OnContextClassChanged.RemoveAll(this)
315   Записывает в CurrentCallbackProxy значение nullptr
```

<a id="sym-125486"></a>

## UK2Node_EvaluateProxy2::BeginDestroy

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 319 · function

```
void UK2Node_EvaluateProxy2::BeginDestroy()
```

AST · строки 319–324

```
321 Вызывает UnregisterProxyCallback()
323 Вызывает Super::BeginDestroy()
```

<a id="sym-125487"></a>

## UK2Node_EvaluateProxy2::PostEditUndo

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 326 · function

```
void UK2Node_EvaluateProxy2::PostEditUndo()
```

AST · строки 326–330

```
328 Вызывает Super::PostEditUndo()
329 Вызывает ProxyChanged()
```

<a id="sym-125488"></a>

## UK2Node_EvaluateProxy2::DestroyNode

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 332 · function

```
void UK2Node_EvaluateProxy2::DestroyNode()
```

AST · строки 332–336

```
334 Вызывает UnregisterProxyCallback()
335 Вызывает Super::DestroyNode()
```

<a id="sym-125489"></a>

## UK2Node_EvaluateProxy2::ProxyChanged

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 339 · function

```
void UK2Node_EvaluateProxy2::ProxyChanged()
```

AST · строки 339–355

```
341 Если (Proxy != CurrentCallbackProxy)
343   Вызывает UnregisterProxyCallback()
345   Если (Proxy)
347     Вызывает Proxy->OnTypeChanged.AddUObject(this, &UK2Node_EvaluateProxy2::ResultTypeChanged)
348     Вызывает Proxy->OnContextClassChanged.AddUObject(this, &UK2Node::ReconstructNode)
351   Записывает в CurrentCallbackProxy значение Proxy
353   Вызывает ReconstructNode()
```

<a id="sym-125490"></a>

## UK2Node_EvaluateProxy2::ResultTypeChanged

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 357 · function

```
void UK2Node_EvaluateProxy2::ResultTypeChanged(const UClass *)
```

Передаёт управление AllocateDefaultPins без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 357–360

```
359 Вызывает AllocateDefaultPins()
```

<a id="sym-125491"></a>

## UK2Node_EvaluateProxy2::PreloadRequiredAssets

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 362 · function

```
void UK2Node_EvaluateProxy2::PreloadRequiredAssets()
```

AST · строки 362–370

```
364 Если (Proxy)
366   Вызывает Proxy->ConditionalPreload()
369 Вызывает Super::PreloadRequiredAssets()
```

<a id="sym-125492"></a>

## UK2Node_EvaluateProxy2::AllocateDefaultPins

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 372 · function

```
void UK2Node_EvaluateProxy2::AllocateDefaultPins()
```

AST · строки 372–500

```
374 Вызывает Super::AllocateDefaultPins()
376 Объявляет — UClass* ResultType = UObject::StaticClass();
378 Если (!FindPin(UEdGraphSchema_K2::PN_Execute, EGPD_Input))
381   Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
384 Если (!FindPin(UEdGraphSchema_K2::PN_Execute, EGPD_Output))
387   Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, UEdGraphSchema_K2::PN_Execute)
390 Если (Proxy)
395   Объявляет — FCreatePinParams StructContextPinCreationParams;
396   Записывает в StructContextPinCreationParams.bIsReference значение true
398   Перебор — for (FInstancedStruct& ContextDataEntry : Proxy->ContextData)
400     Если (ContextDataEntry.IsValid())
402       Объявляет — const UScriptStruct* EntryType = ContextDataEntry.GetScriptStruct();
403       Если (EntryType == FContextObjectTypeClass::StaticStruct())
405         Объявляет — const FContextObjectTypeClass& ClassContext = ContextDataEntry.Get<FContextObjectTypeClass>();
406         Если (UEdGraphPin* Pin = FindPin(ClassContext.Class.GetFName(), EGPD_Input))
408           Записывает в Pin->PinType.PinSubCategoryObject значение ClassContext.Class
410         Иначе
412           Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Object, ClassContext.Class, ClassContext.Class.GetFName())
415       Иначе
415         Если (EntryType == FContextObjectTypeStruct::StaticStruct())
417           Объявляет — const FContextObjectTypeStruct& StructContext = ContextDataEntry.Get<FContextObjectTypeStruct>();
419           Если (StructContext.Direction == EContextObjectDirection::Read || StructContext.Direction == EContextObjectDirection::ReadWrite)
421             Если (UEdGraphPin* Pin = FindPin(StructContext.Struct.GetFName(), EGPD_Input))
423               Записывает в Pin->PinType.PinSubCategoryObject значение StructContext.Struct
425             Иначе
427               Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Struct, StructContext.Struct, StructContext.Struct.GetFName(), StructContextPinCreationParams)
431           Если (StructContext.Direction == EContextObjectDirection::Write || StructContext.Direction == EContextObjectDirection::ReadWrite)
433             Объявляет — const bool bArrayOutput = StructOutputMode == EEvaluateProxyStructOutputMode::Default && Mode == EEvaluateProxyMode::AllResults;
434             Если (UEdGraphPin* Pin = FindPin(StructContext.Struct.GetFName(), EGPD_Output))
436               Записывает в Pin->PinType.PinSubCategoryObject значение StructContext.Struct
437               Записывает в Pin->PinType.ContainerType значение bArrayOutput ? EPinContainerType::Array : EPinContainerType::None
439             Иначе
441               Объявляет — UEdGraphNode::FCreatePinParams PinParams;
442               Записывает в PinParams.ContainerType значение bArrayOutput ? EPinContainerType::Array : EPinContainerType::None
443               Записывает в PinParams.ValueTerminalType.TerminalCategory значение UEdGraphSchema_K2::PC_Struct
445               Вызывает CreatePin(EGPD_Output, PinParams.ValueTerminalType.TerminalCategory, StructContext.Struct, StructContext.Struct.GetFName(), PinParams)
449           Если (StructContext.Direction == EContextObjectDirection::Read)
452             Если (UEdGraphPin* Pin = FindPin(StructContext.Struct.GetFName(), EGPD_Output))
454               Вызывает RemovePin(Pin)
458           Если (StructContext.Direction == EContextObjectDirection::Write)
461             Если (UEdGraphPin* Pin = FindPin(StructContext.Struct.GetFName(), EGPD_Input))
463               Вызывает RemovePin(Pin)
471 Объявляет — bool bResultIsClass = false;
472 Если (Proxy && Proxy->Type)
474   Записывает в ResultType значение Proxy->Type
476   Записывает в bResultIsClass значение Proxy->ResultType == EObjectChooserResultType::ClassResult && Mode != EEvaluateProxyMode::AllResults
479 Объявляет — static const FName ProxyTablePinName = "ProxyTable";
480 Если (FindPin(ProxyTablePinName, EGPD_Input) == nullptr)
482   Вызывает CreatePin(EGPD_Input, UEdGraphSchema_K2::PC_Object, UProxyTable::StaticClass(), ProxyTablePinName)
485 Если (UEdGraphPin* ResultPin = FindPin(TEXT("Result"), EGPD_Output))
487   Записывает в ResultPin->PinType.PinCategory значение bReturnSoftObjectReference ? UEdGraphSchema_K2::PC_SoftObject : bResultIsClass ? UEdGraphSchema_K2::PC_Class : UEdGraphSchema_K2::PC_Object
489   Записывает в ResultPin->PinType.PinSubCategoryObject значение ResultType
490   Записывает в ResultPin->PinType.ContainerType значение (Mode == EEvaluateProxyMode::AllResults) ? EPinContainerType::Array : EPinContainerType::None
492 Иначе
494   Объявляет — UEdGraphNode::FCreatePinParams PinParams;
495   Записывает в PinParams.ContainerType значение (Mode == EEvaluateProxyMode::AllResults) ? EPinContainerType::Array : EPinContainerType::None
496   Записывает в PinParams.ValueTerminalType.TerminalCategory значение bReturnSoftObjectReference ? UEdGraphSchema_K2::PC_SoftObject : bResultIsClass ? UEdGraphSchema_K2::PC_Class : UEdGraphSchema_K2::PC_Object
498   Вызывает CreatePin(EGPD_Output, PinParams.ValueTerminalType.TerminalCategory, ResultType, TEXT("Result"), PinParams)
```

<a id="sym-125493"></a>

## UK2Node_EvaluateProxy2::GetNodeTitle

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 502 · function

```
FText UK2Node_EvaluateProxy2::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 502–512

```
504 Если (Proxy)
506   Возвращает FText::Format(LOCTEXT("EvaluateProxy2_TitleWithProxy", "Evaluate Proxy: {0}"), {FText::FromString(Proxy->GetName())})
508 Иначе
510   Возвращает LOCTEXT("EvaluateProxy2_Title", "Evaluate Proxy")
```

<a id="sym-125494"></a>

## UK2Node_EvaluateProxy2::GetPinDisplayName

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 514 · function

```
FText UK2Node_EvaluateProxy2::GetPinDisplayName(const UEdGraphPin * Pin) const
```

AST · строки 514–521

```
516 Если (Pin->PinName == UEdGraphSchema_K2::PN_Execute)
518   Возвращает FText()
520 Возвращает FText::FromName(Pin->PinName)
```

<a id="sym-125495"></a>

## UK2Node_EvaluateProxy2::PostPlacedNewNode

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 523 · function

```
void UK2Node_EvaluateProxy2::PostPlacedNewNode()
```

Выполняет присваивание StructOutputMode из EEvaluateProxyStructOutputMode::Default. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 523–528

```
527 Записывает в StructOutputMode значение EEvaluateProxyStructOutputMode::Default
```

<a id="sym-125496"></a>

## UK2Node_EvaluateProxy2::PostEditChangeProperty

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 530 · function

```
void UK2Node_EvaluateProxy2::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 530–543

```
532 Объявляет — FString PropertyName = PropertyChangedEvent.Property->GetName();
534 Если (PropertyName == "Proxy")
536   Вызывает ProxyChanged()
538 Если (PropertyName == "Mode" || PropertyName == "StructOutputMode" || PropertyName == "bReturnSoftObjectReference")
540   Вызывает ReconstructNode()
542 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-125497"></a>

## UK2Node_EvaluateProxy2::PostLoad

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 545 · function

```
void UK2Node_EvaluateProxy2::PostLoad()
```

AST · строки 545–556

```
547 Вызывает Super::PostLoad()
549 Если (Proxy)
551   Вызывает Proxy->OnTypeChanged.AddUObject(this, &UK2Node_EvaluateProxy2::ResultTypeChanged)
552   Вызывает Proxy->OnContextClassChanged.AddUObject(this, &UK2Node::ReconstructNode)
555 Записывает в CurrentCallbackProxy значение Proxy
```

<a id="sym-125498"></a>

## UK2Node_EvaluateProxy2::PinConnectionListChanged

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 558 · function

```
void UK2Node_EvaluateProxy2::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 558–564

```
561 Вызывает Modify()
563 Вызывает FBlueprintEditorUtils::MarkBlueprintAsStructurallyModified(GetBlueprint())
```

<a id="sym-125499"></a>

## UK2Node_EvaluateProxy2::PinDefaultValueChanged

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 566 · function

```
void UK2Node_EvaluateProxy2::PinDefaultValueChanged(UEdGraphPin * Pin)
```

Передаёт управление Super::PinDefaultValueChanged с аргументами Pin. Сам вызов записан как отдельная инструкция.

AST · строки 566–569

```
568 Вызывает Super::PinDefaultValueChanged(Pin)
```

<a id="sym-125500"></a>

## UK2Node_EvaluateProxy2::PinTypeChanged

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 571 · function

```
void UK2Node_EvaluateProxy2::PinTypeChanged(UEdGraphPin * Pin)
```

Передаёт управление Super::PinTypeChanged с аргументами Pin. Сам вызов записан как отдельная инструкция.

AST · строки 571–574

```
573 Вызывает Super::PinTypeChanged(Pin)
```

<a id="sym-125501"></a>

## UK2Node_EvaluateProxy2::GetTooltipText

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 576 · function

```
FText UK2Node_EvaluateProxy2::GetTooltipText() const
```

AST · строки 576–579

```
578 Возвращает NodeTooltip
```

<a id="sym-125502"></a>

## UK2Node_EvaluateProxy2::PostReconstructNode

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 581 · function

```
void UK2Node_EvaluateProxy2::PostReconstructNode()
```

Передаёт управление Super::PostReconstructNode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 581–584

```
583 Вызывает Super::PostReconstructNode()
```

<a id="sym-125503"></a>

## UK2Node_EvaluateProxy2::ExpandNode

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 586 · function

```
void UK2Node_EvaluateProxy2::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 586–875

```
588 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
590 Объявляет — UEdGraphPin* ExecInput = GetExecPin();
591 Объявляет — UEdGraphPin* ExecOutput = GetPassThroughPin(ExecInput);
592 Объявляет — UEdGraphPin* ResultPin = FindPinChecked(TEXT("Result"));
594 Объявляет — UEdGraphPin* PreviousNodeExecOutput = nullptr;
596 Если (ExecInput->HasAnyConnections())
598   Объявляет — UK2Node_CallFunction* CallFunction = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
599   Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(CallFunction, this)
601   Если (bReturnSoftObjectReference)
603     Если (Mode == EEvaluateProxyMode::AllResults)
605       Вызывает CallFunction->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, EvaluateObjectChooserBaseMultiSoft)))
607     Иначе
609       Вызывает CallFunction->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, EvaluateObjectChooserBaseSoft)))
612   Иначе
614     Если (Mode == EEvaluateProxyMode::AllResults)
616       Вызывает CallFunction->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, EvaluateObjectChooserBaseMulti)))
618     Иначе
620       Вызывает CallFunction->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, EvaluateObjectChooserBase)))
623   Вызывает CallFunction->AllocateDefaultPins()
625   Объявляет — UK2Node_CallFunction* ContextStructNode = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
626   Вызывает ContextStructNode->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, MakeChooserEvaluationContext)))
627   Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(ContextStructNode, this)
628   Вызывает ContextStructNode->AllocateDefaultPins()
629   Вызывает CompilerContext.MovePinLinksToIntermediate(*ExecInput, *ContextStructNode->GetExecPin())
630   Объявляет — UEdGraphPin* ContextStructPin = ContextStructNode->GetReturnValuePin();
632   Вызывает ContextStructPin->MakeLinkTo(CallFunction->FindPin(FName("Context")))
633   Записывает в PreviousNodeExecOutput значение ContextStructNode->GetThenPin()
635   Объявляет — UK2Node_Self* SelfNode = CompilerContext.SpawnIntermediateNode<UK2Node_Self>(this, SourceGraph);
636   Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(SelfNode, this)
637   Вызывает SelfNode->AllocateDefaultPins()
638   Объявляет — UEdGraphPin* SelfPin = SelfNode->FindPin(TEXT("self"));
640   Объявляет — int OutputStructArrayIndex = 0;
642   Если (Proxy)
644     Объявляет — bool bFoundObject = false;
645     Объявляет — int ContextDataCount = Proxy->ContextData.Num();
646     Цикл — for(int ContextDataIndex = 0; ContextDataIndex < ContextDataCount; ContextDataIndex++)
648       Объявляет — FInstancedStruct& ContextDataEntry = Proxy->ContextData[ContextDataIndex];
649       Если (ContextDataEntry.IsValid())
651         Объявляет — const UScriptStruct* EntryType = ContextDataEntry.GetScriptStruct();
652         Если (EntryType == FContextObjectTypeClass::StaticStruct())
654           Записывает в bFoundObject значение true
655           Объявляет — const FContextObjectTypeClass& ClassContext = ContextDataEntry.Get<FContextObjectTypeClass>();
656           Если (ClassContext.Class)
658             Если (UEdGraphPin* Pin = FindPin(ClassContext.Class.GetFName(), EGPD_Input))
660               Объявляет — UK2Node_CallFunction* AddObjectFunction = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
661               Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(AddObjectFunction, this)
662               Вызывает AddObjectFunction->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, AddChooserObjectInput)))
663               Вызывает AddObjectFunction->AllocateDefaultPins()
664               Вызывает ContextStructPin->MakeLinkTo(AddObjectFunction->FindPin(FName("Context")))
666               Вызывает PreviousNodeExecOutput->MakeLinkTo(AddObjectFunction->GetExecPin())
667               Записывает в PreviousNodeExecOutput значение AddObjectFunction->GetThenPin()
669               Объявляет — UEdGraphPin* AddObjectPin = AddObjectFunction->FindPin(FName("Object"));
671               Если (Pin->HasAnyConnections())
673                 Вызывает CompilerContext.MovePinLinksToIntermediate(*Pin, *AddObjectPin)
675               Иначе
678                 Вызывает SelfPin->MakeLinkTo(AddObjectPin)
683         Иначе
683           Если (EntryType == FContextObjectTypeStruct::StaticStruct())
685             Объявляет — const FContextObjectTypeStruct& StructContext = ContextDataEntry.Get<FContextObjectTypeStruct>();
686             Если (StructContext.Struct)
688               Объявляет — UK2Node_CallFunction* AddStructFunction = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
689               Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(AddStructFunction, this)
691               Если (StructContext.Direction == EContextObjectDirection::Read || Mode == EEvaluateProxyMode::FirstResult || StructOutputMode == EEvaluateProxyStructOutputMode::SingleOutputStruct)
693                 Вызывает AddStructFunction->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, AddChooserStructInput)))
695               Иначе
697                 Вызывает AddStructFunction->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, AddChooserStructInputOutput)))
700               Вызывает AddStructFunction->AllocateDefaultPins()
701               Вызывает ContextStructPin->MakeLinkTo(AddStructFunction->FindPin(FName("Context")))
703               Вызывает PreviousNodeExecOutput->MakeLinkTo(AddStructFunction->GetExecPin())
704               Записывает в PreviousNodeExecOutput значение AddStructFunction->GetThenPin()
706               Объявляет — UEdGraphPin* AddStructPin = AddStructFunction->FindPin(FName("Value"));
708               Записывает в AddStructPin->PinType.PinCategory значение UEdGraphSchema_K2::PC_Struct
709               Записывает в AddStructPin->PinType.PinSubCategoryObject значение StructContext.Struct
711               Объявляет — bool bLinked = false;
712               Если (StructContext.Direction != EContextObjectDirection::Write)
714                 Если (UEdGraphPin* Pin = FindPin(StructContext.Struct.GetFName(), EGPD_Input))
716                   Если (Pin->HasAnyConnections())
718                     Вызывает CompilerContext.MovePinLinksToIntermediate(*Pin, *AddStructPin)
719                     Записывает в bLinked значение true
724               Если (!bLinked)
727                 Объявляет — UK2Node_MakeStruct* OutputStructNode = CompilerContext.SpawnIntermediateNode<UK2Node_MakeStruct>(this, SourceGraph);
728                 Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(OutputStructNode, this)
729                 Вызывает OutputStructNode->PostPlacedNewNode()
730                 Записывает в OutputStructNode->StructType значение static_cast<UScriptStruct*>(StructContext.Struct)
731                 Вызывает OutputStructNode->AllocateDefaultPins()
732                 Вызывает OutputStructNode->FindPin(StructContext.Struct->GetFName(), EGPD_Output)->MakeLinkTo(AddStructPin)
735               Если (StructContext.Direction != EContextObjectDirection::Read)
737                 Если (UEdGraphPin* Pin = FindPin(StructContext.Struct.GetFName(), EGPD_Output))
739                   Если (Pin->HasAnyConnections())
742                     Объявляет — UK2Node_CallFunction* GetStructFunction = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
743                     Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(GetStructFunction, this)
745                     Если (Mode == EEvaluateProxyMode::FirstResult || StructOutputMode == EEvaluateProxyStructOutputMode::SingleOutputStruct)
747                       Вызывает GetStructFunction->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, GetChooserStructOutput)))
748                       Вызывает GetStructFunction->AllocateDefaultPins()
749                       Записывает в GetStructFunction->FindPin(FName("Index"))->DefaultValue значение FString::FromInt(ContextDataIndex)
751                     Иначе
753                       Вызывает GetStructFunction->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, GetChooserStructOutputArray)))
754                       Вызывает GetStructFunction->AllocateDefaultPins()
755                       Записывает в GetStructFunction->FindPin(FName("Index"))->DefaultValue значение FString::FromInt(OutputStructArrayIndex)
758                     Вызывает ContextStructPin->MakeLinkTo(GetStructFunction->FindPin(FName("Context")))
759                     Объявляет — UEdGraphPin* ValuePin = GetStructFunction->FindPin(FName("Value"));
761                     Записывает в ValuePin->PinType.PinCategory значение UEdGraphSchema_K2::PC_Struct
762                     Записывает в ValuePin->PinType.PinSubCategoryObject значение StructContext.Struct
764                     Вызывает CompilerContext.MovePinLinksToIntermediate(*Pin, *ValuePin)
767                 Операция — OutputStructArrayIndex ++
774     Если (!bFoundObject)
777       Объявляет — UK2Node_CallFunction* AddObjectFunction = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
778       Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(AddObjectFunction, this)
779       Вызывает AddObjectFunction->SetFromFunction(UChooserFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UChooserFunctionLibrary, AddChooserObjectInput)))
780       Вызывает AddObjectFunction->AllocateDefaultPins()
781       Вызывает ContextStructPin->MakeLinkTo(AddObjectFunction->FindPin(FName("Context")))
783       Вызывает PreviousNodeExecOutput->MakeLinkTo(AddObjectFunction->GetExecPin())
784       Записывает в PreviousNodeExecOutput значение AddObjectFunction->GetThenPin()
786       Объявляет — UEdGraphPin* AddObjectPin = AddObjectFunction->FindPin(FName("Object"));
787       Вызывает SelfPin->MakeLinkTo(AddObjectPin)
791     Если (PreviousNodeExecOutput)
793       Вызывает PreviousNodeExecOutput->MakeLinkTo(CallFunction->GetExecPin())
795     Иначе
797       Вызывает CompilerContext.MovePinLinksToIntermediate(*ExecInput, *CallFunction->GetExecPin())
800     Вызывает CompilerContext.MovePinLinksToIntermediate(*ExecOutput, *CallFunction->GetThenPin())
803   Объявляет — UK2Node_CallFunction* MakeLookupProxyFunction = nullptr;
805   Объявляет — UEdGraphPin* OverrideTablePin = FindPinChecked(TEXT("ProxyTable"));
806   Если (OverrideTablePin->HasAnyConnections() || OverrideTablePin->DefaultObject)
808     Записывает в MakeLookupProxyFunction значение CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph)
809     Вызывает MakeLookupProxyFunction->SetFromFunction(UProxyTableFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UProxyTableFunctionLibrary, MakeLookupProxyWithOverrideTable)))
810     Вызывает MakeLookupProxyFunction->AllocateDefaultPins()
812     Объявляет — UEdGraphPin* TargetOverrideTablePin = MakeLookupProxyFunction->FindPinChecked(TEXT("ProxyTable"));
813     Вызывает CompilerContext.MovePinLinksToIntermediate(*OverrideTablePin, *TargetOverrideTablePin)
815   Иначе
817     Записывает в MakeLookupProxyFunction значение CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph)
818     Вызывает MakeLookupProxyFunction->SetFromFunction(UProxyTableFunctionLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UProxyTableFunctionLibrary, MakeLookupProxy)))
819     Вызывает MakeLookupProxyFunction->AllocateDefaultPins()
822   Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(MakeLookupProxyFunction, this)
824   Объявляет — UEdGraphPin* ProxyPin = MakeLookupProxyFunction->FindPin(FName("Proxy"));
825   Вызывает MakeLookupProxyFunction->GetSchema()->TrySetDefaultObject(*ProxyPin, Proxy)
827   Вызывает MakeLookupProxyFunction->GetReturnValuePin()->MakeLinkTo(CallFunction->FindPin(FName("ObjectChooser")))
829   Объявляет — UEdGraphPin* OutputPin = CallFunction->GetReturnValuePin();
831   Если (Proxy)
833     Если (Proxy->Type)
835       Если (UEdGraphPin* OutputClassPin = CallFunction->FindPin(TEXT("ObjectClass")))
837         Вызывает CallFunction->GetSchema()->TrySetDefaultObject(*OutputClassPin, Proxy->Type)
841     Если (UEdGraphPin* ResultIsClassPin = CallFunction->FindPin(TEXT("bResultIsClass")))
844       Вызывает CallFunction->GetSchema()->TrySetDefaultValue(*ResultIsClassPin, Proxy->ResultType == EObjectChooserResultType::ClassResult ? TEXT("true") : TEXT("false"))
847       Если (Proxy->ResultType == EObjectChooserResultType::ClassResult && Mode != EEvaluateProxyMode::AllResults)
850         Объявляет — UK2Node_CallFunction* CastToClass = CompilerContext.SpawnIntermediateNode<UK2Node_CallFunction>(this, SourceGraph);
851         Вызывает CompilerContext.MessageLog.NotifyIntermediateObjectCreation(CastToClass, this)
853         Вызывает CastToClass->SetFromFunction(UKismetSystemLibrary::StaticClass()->FindFunctionByName(GET_MEMBER_NAME_CHECKED(UKismetSystemLibrary, Conv_ObjectToClass)))
854         Вызывает CastToClass->AllocateDefaultPins()
856         Если (UEdGraphPin* ClassPin = CastToClass->FindPin(TEXT("Class")))
858           Вызывает CastToClass->GetSchema()->TrySetDefaultObject(*ClassPin, Proxy->Type)
861         Если (UEdGraphPin* ObjectPin = CastToClass->FindPin(FName("Object")))
863           Вызывает CallFunction->GetReturnValuePin()->MakeLinkTo(ObjectPin)
866         Записывает в OutputPin значение CastToClass->GetReturnValuePin()
871   Вызывает CompilerContext.MovePinLinksToIntermediate(*ResultPin, *OutputPin)
874 Вызывает BreakAllNodeLinks()
```

<a id="sym-125504"></a>

## UK2Node_EvaluateProxy2::DoPinsMatchForReconstruction

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 877 · function

```
UK2Node::ERedirectType UK2Node_EvaluateProxy2::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

AST · строки 877–920

```
879 Объявляет — ERedirectType RedirectType = ERedirectType_None;
882 Если (NewPin->PinName.ToString().Equals(OldPin->PinName.ToString(), ESearchCase::CaseSensitive))
885   Объявляет — UEdGraph* OuterGraph = GetGraph();
886   Если ( OuterGraph && OuterGraph->Schema )
888     Объявляет — const UEdGraphSchema_K2* K2Schema = Cast<const UEdGraphSchema_K2>(GetSchema());
889     Если ( !K2Schema || K2Schema->IsSelfPin(*NewPin) || K2Schema->ArePinTypesCompatible(OldPin->PinType, NewPin->PinType) )
891       Записывает в RedirectType значение ERedirectType_Name
893     Иначе
895       Записывает в RedirectType значение ERedirectType_None
899 Иначе
902   Если (UK2Node* Node = Cast<UK2Node>(NewPin->GetOwningNode()))
905     Объявляет — TArray<FString> OldPinNames;
906     Вызывает GetRedirectPinNames(*OldPin, OldPinNames)
908     Объявляет — FName NewPinName;
909     Записывает в RedirectType значение ShouldRedirectParam(OldPinNames, /*out*/ NewPinName, Node)
912     Если ((RedirectType != ERedirectType_None) && (!NewPin->PinName.ToString().Equals(NewPinName.ToString(), ESearchCase::CaseSensitive)))
914       Записывает в RedirectType значение ERedirectType_None
919 Возвращает RedirectType
```

<a id="sym-125505"></a>

## UK2Node_EvaluateProxy2::IsConnectionDisallowed

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 922 · function

```
bool UK2Node_EvaluateProxy2::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

Возвращает результат Super::IsConnectionDisallowed с аргументами MyPin, OtherPin, OutReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 922–925

```
924 Возвращает Super::IsConnectionDisallowed(MyPin, OtherPin, OutReason)
```

<a id="sym-125506"></a>

## UK2Node_EvaluateProxy2::GetMenuActions

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 927 · function

```
void UK2Node_EvaluateProxy2::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 927–945

```
933 Объявляет — UClass* ActionKey = GetClass();
938 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
940   Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
941   Вызывает check(NodeSpawner != nullptr)
943   Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-125507"></a>

## UK2Node_EvaluateProxy2::GetMenuCategory

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.cpp, строка 947 · function

```
FText UK2Node_EvaluateProxy2::GetMenuCategory() const
```

Возвращает результат FEditorCategoryUtils::GetCommonCategory с аргументами FCommonEditorCategory::Animation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 947–950

```
949 Возвращает FEditorCategoryUtils::GetCommonCategory(FCommonEditorCategory::Animation)
```

<a id="sym-125508"></a>

## UK2Node_EvaluateProxy::BeginDestroy

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 35 · prototype

```
void UK2Node_EvaluateProxy::BeginDestroy()
```

[Разбор связанной реализации](symbols-0126.md#sym-125463)

<a id="sym-125509"></a>

## UK2Node_EvaluateProxy::PostEditUndo

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 38 · prototype

```
void UK2Node_EvaluateProxy::PostEditUndo()
```

[Разбор связанной реализации](symbols-0126.md#sym-125464)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-125510"></a>

## UK2Node_EvaluateProxy::PostEditChangeProperty

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 39 · prototype

```
void UK2Node_EvaluateProxy::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0126.md#sym-125472)

<a id="sym-125511"></a>

## UK2Node_EvaluateProxy::PostLoad

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 40 · prototype

```
void UK2Node_EvaluateProxy::PostLoad()
```

[Разбор связанной реализации](symbols-0126.md#sym-125473)

<a id="sym-125512"></a>

## UK2Node_EvaluateProxy::AllocateDefaultPins

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 44 · prototype

```
void UK2Node_EvaluateProxy::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0126.md#sym-125469)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-125513"></a>

## UK2Node_EvaluateProxy::GetNodeTitle

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 45 · prototype

```
FText UK2Node_EvaluateProxy::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125470)

<a id="sym-125514"></a>

## UK2Node_EvaluateProxy::ShouldShowNodeProperties

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 46 · function

```
bool UK2Node_EvaluateProxy::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–46

```
46 Возвращает true
```

<a id="sym-125515"></a>

## UK2Node_EvaluateProxy::PinConnectionListChanged

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 47 · prototype

```
void UK2Node_EvaluateProxy::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0126.md#sym-125474)

<a id="sym-125516"></a>

## UK2Node_EvaluateProxy::PinDefaultValueChanged

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 48 · prototype

```
void UK2Node_EvaluateProxy::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0126.md#sym-125475)

<a id="sym-125517"></a>

## UK2Node_EvaluateProxy::PinTypeChanged

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 49 · prototype

```
void UK2Node_EvaluateProxy::PinTypeChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0126.md#sym-125476)

<a id="sym-125518"></a>

## UK2Node_EvaluateProxy::GetTooltipText

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 50 · prototype

```
FText UK2Node_EvaluateProxy::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125477)

<a id="sym-125519"></a>

## UK2Node_EvaluateProxy::GetPinDisplayName

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 51 · prototype

```
FText UK2Node_EvaluateProxy::GetPinDisplayName(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125471)

<a id="sym-125520"></a>

## UK2Node_EvaluateProxy::IsNodePure

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 55 · function

```
bool UK2Node_EvaluateProxy::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-125521"></a>

## UK2Node_EvaluateProxy::NodeCausesStructuralBlueprintChange

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 56 · function

```
bool UK2Node_EvaluateProxy::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 56–56

```
56 Возвращает true
```

<a id="sym-125522"></a>

## UK2Node_EvaluateProxy::PostReconstructNode

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 57 · prototype

```
void UK2Node_EvaluateProxy::PostReconstructNode()
```

[Разбор связанной реализации](symbols-0126.md#sym-125478)

<a id="sym-125523"></a>

## UK2Node_EvaluateProxy::ExpandNode

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 58 · prototype

```
void UK2Node_EvaluateProxy::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0126.md#sym-125479)

<a id="sym-125524"></a>

## UK2Node_EvaluateProxy::DoPinsMatchForReconstruction

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 59 · prototype

```
ERedirectType UK2Node_EvaluateProxy::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125480)

<a id="sym-125525"></a>

## UK2Node_EvaluateProxy::IsConnectionDisallowed

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 60 · prototype

```
bool UK2Node_EvaluateProxy::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125481)

<a id="sym-125526"></a>

## UK2Node_EvaluateProxy::GetMenuActions

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 61 · prototype

```
void UK2Node_EvaluateProxy::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125482)

<a id="sym-125527"></a>

## UK2Node_EvaluateProxy::GetMenuCategory

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 62 · prototype

```
FText UK2Node_EvaluateProxy::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125483)

<a id="sym-125528"></a>

## UK2Node_EvaluateProxy::GetNodeRefreshPriority

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 63 · function

```
int32 UK2Node_EvaluateProxy::GetNodeRefreshPriority() const
```

AST · строки 63–63

```
63 Возвращает EBaseNodeRefreshPriority::Low_UsesDependentWildcard
```

<a id="sym-125529"></a>

## UK2Node_EvaluateProxy::PreloadRequiredAssets

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 64 · prototype

```
void UK2Node_EvaluateProxy::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-0126.md#sym-125468)

<a id="sym-125530"></a>

## UK2Node_EvaluateProxy::DestroyNode

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 66 · prototype

```
void UK2Node_EvaluateProxy::DestroyNode()
```

[Разбор связанной реализации](symbols-0126.md#sym-125465)

<a id="sym-125531"></a>

## UK2Node_EvaluateProxy::ProxyChanged

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 71 · prototype

```
void UK2Node_EvaluateProxy::ProxyChanged()
```

[Разбор связанной реализации](symbols-0126.md#sym-125466)

<a id="sym-125532"></a>

## UK2Node_EvaluateProxy::TypeChanged

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 72 · prototype

```
void UK2Node_EvaluateProxy::TypeChanged(const UClass *)
```

[Разбор связанной реализации](symbols-0126.md#sym-125467)

<a id="sym-125533"></a>

## UK2Node_EvaluateProxy::UnregisterProxyCallback

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 73 · prototype

```
void UK2Node_EvaluateProxy::UnregisterProxyCallback()
```

[Разбор связанной реализации](symbols-0126.md#sym-125462)

<a id="sym-125534"></a>

## UK2Node_EvaluateProxy2::BeginDestroy

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 93 · prototype

```
void UK2Node_EvaluateProxy2::BeginDestroy()
```

[Разбор связанной реализации](symbols-0126.md#sym-125486)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-125535"></a>

## UK2Node_EvaluateProxy2::PostEditUndo

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 94 · prototype

```
void UK2Node_EvaluateProxy2::PostEditUndo()
```

[Разбор связанной реализации](symbols-0126.md#sym-125487)

<a id="sym-125536"></a>

## UK2Node_EvaluateProxy2::PostEditChangeProperty

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 95 · prototype

```
void UK2Node_EvaluateProxy2::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0126.md#sym-125496)

<a id="sym-125537"></a>

## UK2Node_EvaluateProxy2::PostLoad

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 96 · prototype

```
void UK2Node_EvaluateProxy2::PostLoad()
```

[Разбор связанной реализации](symbols-0126.md#sym-125497)

<a id="sym-125538"></a>

## UK2Node_EvaluateProxy2::AllocateDefaultPins

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 100 · prototype

```
void UK2Node_EvaluateProxy2::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0126.md#sym-125492)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-125539"></a>

## UK2Node_EvaluateProxy2::GetNodeTitle

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 101 · prototype

```
FText UK2Node_EvaluateProxy2::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125493)

<a id="sym-125540"></a>

## UK2Node_EvaluateProxy2::ShouldShowNodeProperties

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 102 · function

```
bool UK2Node_EvaluateProxy2::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 102–102

```
102 Возвращает true
```

<a id="sym-125541"></a>

## UK2Node_EvaluateProxy2::PinConnectionListChanged

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 103 · prototype

```
void UK2Node_EvaluateProxy2::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0126.md#sym-125498)

<a id="sym-125542"></a>

## UK2Node_EvaluateProxy2::PinDefaultValueChanged

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 104 · prototype

```
void UK2Node_EvaluateProxy2::PinDefaultValueChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0126.md#sym-125499)

<a id="sym-125543"></a>

## UK2Node_EvaluateProxy2::PinTypeChanged

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 105 · prototype

```
void UK2Node_EvaluateProxy2::PinTypeChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0126.md#sym-125500)

<a id="sym-125544"></a>

## UK2Node_EvaluateProxy2::GetTooltipText

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 106 · prototype

```
FText UK2Node_EvaluateProxy2::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125501)

<a id="sym-125545"></a>

## UK2Node_EvaluateProxy2::GetPinDisplayName

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 107 · prototype

```
FText UK2Node_EvaluateProxy2::GetPinDisplayName(const UEdGraphPin * Pin) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125494)

<a id="sym-125546"></a>

## UK2Node_EvaluateProxy2::PostPlacedNewNode

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 108 · prototype

```
void UK2Node_EvaluateProxy2::PostPlacedNewNode()
```

[Разбор связанной реализации](symbols-0126.md#sym-125495)

<a id="sym-125547"></a>

## UK2Node_EvaluateProxy2::IsNodePure

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 112 · function

```
bool UK2Node_EvaluateProxy2::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 112–112

```
112 Возвращает true
```

<a id="sym-125548"></a>

## UK2Node_EvaluateProxy2::NodeCausesStructuralBlueprintChange

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 113 · function

```
bool UK2Node_EvaluateProxy2::NodeCausesStructuralBlueprintChange() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 113–113

```
113 Возвращает true
```

<a id="sym-125549"></a>

## UK2Node_EvaluateProxy2::PostReconstructNode

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 114 · prototype

```
void UK2Node_EvaluateProxy2::PostReconstructNode()
```

[Разбор связанной реализации](symbols-0126.md#sym-125502)

<a id="sym-125550"></a>

## UK2Node_EvaluateProxy2::ExpandNode

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 115 · prototype

```
void UK2Node_EvaluateProxy2::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0126.md#sym-125503)

<a id="sym-125551"></a>

## UK2Node_EvaluateProxy2::DoPinsMatchForReconstruction

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 116 · prototype

```
ERedirectType UK2Node_EvaluateProxy2::DoPinsMatchForReconstruction(const UEdGraphPin * NewPin,int32 NewPinIndex,const UEdGraphPin * OldPin,int32 OldPinIndex) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125504)

<a id="sym-125552"></a>

## UK2Node_EvaluateProxy2::IsConnectionDisallowed

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 117 · prototype

```
bool UK2Node_EvaluateProxy2::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125505)

<a id="sym-125553"></a>

## UK2Node_EvaluateProxy2::GetMenuActions

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 118 · prototype

```
void UK2Node_EvaluateProxy2::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125506)

<a id="sym-125554"></a>

## UK2Node_EvaluateProxy2::GetMenuCategory

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 119 · prototype

```
FText UK2Node_EvaluateProxy2::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125507)

<a id="sym-125555"></a>

## UK2Node_EvaluateProxy2::GetNodeRefreshPriority

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 120 · function

```
int32 UK2Node_EvaluateProxy2::GetNodeRefreshPriority() const
```

AST · строки 120–120

```
120 Возвращает EBaseNodeRefreshPriority::Low_UsesDependentWildcard
```

<a id="sym-125556"></a>

## UK2Node_EvaluateProxy2::PreloadRequiredAssets

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 121 · prototype

```
void UK2Node_EvaluateProxy2::PreloadRequiredAssets()
```

[Разбор связанной реализации](symbols-0126.md#sym-125491)

<a id="sym-125557"></a>

## UK2Node_EvaluateProxy2::DestroyNode

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 123 · prototype

```
void UK2Node_EvaluateProxy2::DestroyNode()
```

[Разбор связанной реализации](symbols-0126.md#sym-125488)

<a id="sym-125558"></a>

## UK2Node_EvaluateProxy2::ProxyChanged

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 128 · prototype

```
void UK2Node_EvaluateProxy2::ProxyChanged()
```

[Разбор связанной реализации](symbols-0126.md#sym-125489)

<a id="sym-125559"></a>

## UK2Node_EvaluateProxy2::ResultTypeChanged

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 129 · prototype

```
void UK2Node_EvaluateProxy2::ResultTypeChanged(const UClass *)
```

[Разбор связанной реализации](symbols-0126.md#sym-125490)

<a id="sym-125560"></a>

## UK2Node_EvaluateProxy2::UnregisterProxyCallback

Plugins/Chooser/Source/ProxyTableUncooked/Private/EvaluateProxyNode.h, строка 130 · prototype

```
void UK2Node_EvaluateProxy2::UnregisterProxyCallback()
```

[Разбор связанной реализации](symbols-0126.md#sym-125485)

<a id="sym-125561"></a>

## UE::ProxyTable::FProxyTableUncookedModule::StartupModule

Plugins/Chooser/Source/ProxyTableUncooked/Private/ProxyTableUncookedModule.cpp, строка 9 · function

```
void UE::ProxyTable::FProxyTableUncookedModule::StartupModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-125562"></a>

## UE::ProxyTable::FProxyTableUncookedModule::ShutdownModule

Plugins/Chooser/Source/ProxyTableUncooked/Private/ProxyTableUncookedModule.cpp, строка 13 · function

```
void UE::ProxyTable::FProxyTableUncookedModule::ShutdownModule()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-125563"></a>

## IMPLEMENT_MODULE

Plugins/Chooser/Source/ProxyTableUncooked/Private/ProxyTableUncookedModule.cpp, строка 19 · prototype

```
IMPLEMENT_MODULE(UE::ProxyTable::FProxyTableUncookedModule,ProxyTableUncooked)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-125564"></a>

## UE::ProxyTable::FProxyTableUncookedModule::StartupModule

Plugins/Chooser/Source/ProxyTableUncooked/Private/ProxyTableUncookedModule.h, строка 14 · prototype

```
void UE::ProxyTable::FProxyTableUncookedModule::StartupModule()
```

[Разбор связанной реализации](symbols-0126.md#sym-125561)

<a id="sym-125565"></a>

## UE::ProxyTable::FProxyTableUncookedModule::ShutdownModule

Plugins/Chooser/Source/ProxyTableUncooked/Private/ProxyTableUncookedModule.h, строка 15 · prototype

```
void UE::ProxyTable::FProxyTableUncookedModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0126.md#sym-125562)

<a id="sym-125566"></a>

## UE::CmdLink::OnCmdLinkEnabledChanged

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 17 · prototype

```
void UE::CmdLink::OnCmdLinkEnabledChanged(IConsoleVariable * Var)
```

[Разбор связанной реализации](symbols-0126.md#sym-125568)

<a id="sym-125567"></a>

## UE::CmdLink::OnCmdLinkKeyChanged

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 25 · prototype

```
void UE::CmdLink::OnCmdLinkKeyChanged(IConsoleVariable * Var)
```

[Разбор связанной реализации](symbols-0126.md#sym-125569)

<a id="sym-125568"></a>

## UE::CmdLink::OnCmdLinkEnabledChanged

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 33 · function

```
void UE::CmdLink::OnCmdLinkEnabledChanged(IConsoleVariable * Var)
```

AST · строки 33–46

```
35 Если (FCmdLinkServerModule* Server = FCmdLinkServerModule::Get())
37   Если (bEnabled)
39     Вызывает Server->Enable()
41   Иначе
43     Вызывает Server->Disable()
```

<a id="sym-125569"></a>

## UE::CmdLink::OnCmdLinkKeyChanged

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 48 · function

```
void UE::CmdLink::OnCmdLinkKeyChanged(IConsoleVariable * Var)
```

AST · строки 48–54

```
50 Если (FCmdLinkServerModule* Server = FCmdLinkServerModule::Get())
52   Вызывает Server->OnKeyChanged(CLIPipeKey)
```

<a id="sym-125570"></a>

## FCmdLinkServerModule::FTickStateMachine::FTickStateMachine

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 66 · function

```
FCmdLinkServerModule::FTickStateMachine::FTickStateMachine(int32 inCurrentTask)
```

AST · строки 66–70

```
67 Инициализирует — : CurrentTask(inCurrentTask)
69 Записывает в Ticker значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FTickStateMachine::Tick))
```

<a id="sym-125571"></a>

## FCmdLinkServerModule::FTickStateMachine::~FTickStateMachine

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 72 · function

```
FCmdLinkServerModule::FTickStateMachine::~FTickStateMachine()
```

Передаёт управление FTSTicker::RemoveTicker с аргументами Ticker. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает FTSTicker::RemoveTicker(Ticker)
```

<a id="sym-125572"></a>

## FCmdLinkServerModule::FTickStateMachine::Emplace

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 77 · function

```
void FCmdLinkServerModule::FTickStateMachine::Emplace(int32 Key,TFunction<int32 (float)> && Task)
```

Передаёт управление Tasks.Emplace с аргументами Key, Task. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает Tasks.Emplace(Key, Task)
```

<a id="sym-125573"></a>

## FCmdLinkServerModule::FTickStateMachine::GetCurrentTask

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 82 · function

```
int32 FCmdLinkServerModule::FTickStateMachine::GetCurrentTask() const
```

AST · строки 82–85

```
84 Возвращает CurrentTask
```

<a id="sym-125574"></a>

## FCmdLinkServerModule::FTickStateMachine::Tick

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 88 · function

```
bool FCmdLinkServerModule::FTickStateMachine::Tick(float dt)
```

AST · строки 88–92

```
90 Записывает в CurrentTask значение Tasks[CurrentTask](dt)
91 Возвращает Tasks.Find(CurrentTask) != nullptr
```

<a id="sym-125575"></a>

## FCmdLinkServerModule::StartupModule

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 118 · function

```
void FCmdLinkServerModule::StartupModule()
```

AST · строки 118–151

```
121 Если (GIsBuildMachine)
123   Вызывает UE::CmdLink::CVarEnableCmdLink->Set(false, ECVF_SetByCode)
125 Если (FParse::Param(FCommandLine::Get(), TEXT("cmdlink")))
127   Вызывает UE::CmdLink::CVarEnableCmdLink->Set(true, ECVF_SetByCode)
130 Если (UE::CmdLink::bEnabled)
132   Вызывает Enable()
135 Вызывает UE::CmdLink::CVarEnableCmdLink->SetOnChangedCallback(FConsoleVariableDelegate::CreateStatic(UE::CmdLink::OnCmdLinkEnabledChanged))
137 Записывает в UE::CmdLink::GBeginAsyncCommand значение [](const FString& CommandName, const TArray<FString>& Params) { if (FCmdLinkServerModule* Module = FCmdLinkServerModule::Get()) { Module->BeginAsyncCommand(CommandName, Params); } }
144 Записывает в UE::CmdLink::GEndAsyncCommand значение [](const FString& CommandName, const TArray<FString>& Params) { if (FCmdLinkServerModule* Module = FCmdLinkServerModule::Get()) { Module->EndAsyncCommand(CommandName, Params); } }
```

<a id="sym-125576"></a>

## FCmdLinkServerModule::StartupModule::__anon08a2c1fa0102

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 138 · function

```
FCmdLinkServerModule::StartupModule::__anon08a2c1fa0102(const FString& CommandName, const TArray<FString>& Params)
```

Лямбда AST · строки 138–143

```
137 Захват лямбды — []
139 Если (FCmdLinkServerModule* Module = FCmdLinkServerModule::Get())
141   Вызывает Module->BeginAsyncCommand(CommandName, Params)
```

<a id="sym-125577"></a>

## FCmdLinkServerModule::StartupModule::__anon08a2c1fa0202

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 145 · function

```
FCmdLinkServerModule::StartupModule::__anon08a2c1fa0202(const FString& CommandName, const TArray<FString>& Params)
```

Лямбда AST · строки 145–150

```
144 Захват лямбды — []
146 Если (FCmdLinkServerModule* Module = FCmdLinkServerModule::Get())
148   Вызывает Module->EndAsyncCommand(CommandName, Params)
```

<a id="sym-125578"></a>

## FCmdLinkServerModule::ShutdownModule

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 153 · function

```
void FCmdLinkServerModule::ShutdownModule()
```

AST · строки 153–159

```
155 Если (UE::CmdLink::bEnabled)
157   Вызывает Disable()
```

<a id="sym-125579"></a>

## FCmdLinkServerModule::Enable

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 161 · function

```
void FCmdLinkServerModule::Enable()
```

AST · строки 161–168

```
163 Записывает в bEnabled значение true
164 Если (!StateMachine.IsValid())
166   Вызывает InitStateMachine()
```

<a id="sym-125580"></a>

## FCmdLinkServerModule::Disable

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 170 · function

```
void FCmdLinkServerModule::Disable()
```

AST · строки 170–178

```
172 Записывает в bEnabled значение false
173 Если (StateMachine.IsValid() && (StateMachine->GetCurrentTask() == BEGIN_CONNECT || StateMachine->GetCurrentTask() == AWAIT_CONNECT))
175   Вызывает OnPipeClosed()
176   Вызывает StateMachine.Reset()
```

<a id="sym-125581"></a>

## FCmdLinkServerModule::OnKeyChanged

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 180 · function

```
void FCmdLinkServerModule::OnKeyChanged(const FString & NewKey)
```

AST · строки 180–191

```
182 Если (StateMachine.IsValid() && (StateMachine->GetCurrentTask() == BEGIN_CONNECT || StateMachine->GetCurrentTask() == AWAIT_CONNECT))
184   Вызывает OnPipeClosed()
185   Вызывает StateMachine.Reset()
186   Если (bEnabled)
188     Вызывает InitStateMachine()
```

<a id="sym-125582"></a>

## FCmdLinkServerModule::BeginAsyncCommand

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 193 · function

```
void FCmdLinkServerModule::BeginAsyncCommand(const FString & CommandName,const TArray<FString> & Params)
```

AST · строки 193–220

```
195 Если (StateMachine->GetCurrentTask() != ETask::RUN_COMMAND)
197   Завершает вызов без значения
200 Если (CommandName != ArgV[1])
202   Завершает вызов без значения
206 Если (ArgV.Num() - 2 != Params.Num())
208   Завершает вызов без значения
211 Цикл — for (int ArgI = 0; ArgI < Params.Num(); ++ArgI)
213   Если (ArgV[ArgI + 2].Data != Params[ArgI])
215     Завершает вызов без значения
219 Записывает в bAwaitAsyncCommand значение true
```

<a id="sym-125583"></a>

## FCmdLinkServerModule::EndAsyncCommand

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 222 · function

```
void FCmdLinkServerModule::EndAsyncCommand(const FString & CommandName,const TArray<FString> & Params)
```

AST · строки 222–254

```
224 Если (!bAwaitAsyncCommand)
226   Завершает вызов без значения
229 Если (StateMachine->GetCurrentTask() != ETask::RUN_COMMAND && StateMachine->GetCurrentTask() != ETask::AWAIT_COMMAND)
231   Завершает вызов без значения
235 Если (CommandName != ArgV[1])
237   Завершает вызов без значения
240 Если (ArgV.Num() - 2 != Params.Num())
242   Завершает вызов без значения
245 Цикл — for (int ArgI = 0; ArgI < Params.Num(); ++ArgI)
247   Если (ArgV[ArgI + 2].Data != Params[ArgI])
249     Завершает вызов без значения
253 Записывает в bAwaitAsyncCommand значение false
```

<a id="sym-125584"></a>

## FCmdLinkServerModule::Read

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 256 · function

```
bool FCmdLinkServerModule::Read()
```

AST · строки 256–283

```
258 Если (ArgC == ArgV.Num())
260   Возвращает NamedPipe.ReadInt32(ArgC)
263 Если (ArgV.Num() < ArgC)
267   Вызывает ArgV.Reserve(ArgC)
269   Если (NextStringSize == 0)
271     Возвращает NamedPipe.ReadInt32(NextStringSize)
274   Вызывает ArgV.Emplace(NextStringSize)
275   Объявляет — const bool Result = NamedPipe.ReadBytes(NextStringSize, ArgV.Last());
276   Записывает в NextStringSize значение 0
278   Возвращает Result
281 Вызывает ensure(false)
282 Возвращает false
```

<a id="sym-125585"></a>

## FCmdLinkServerModule::Execute

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 285 · function

```
bool FCmdLinkServerModule::Execute(FString & Response)
```

AST · строки 285–322

```
288 Объявляет — FString Command;
289 Цикл — for (int Arg = 1; Arg < ArgV.Num(); ++Arg)
291   Обновляет Command операцией += с ArgV[Arg].Data
292   Если (Arg < ArgV.Num() - 1)
294     Обновляет Command операцией += с " "
297 Если (Command.IsEmpty())
300   Записывает в Command значение TEXT("help")
304 Объявляет — TArray<IConsoleCommandExecutor*> CommandExecutors = IModularFeatures::Get().GetModularFeatureImplementations<IConsoleCommandExecutor>(TEXT("ConsoleCommandExecutor"));
305 Перебор — for (IConsoleCommandExecutor* CommandExecutor : CommandExecutors)
307   Объявляет — FStringOutputDevice Ar;
308   Вызывает Ar.SetAutoEmitLineTerminator(true)
310   Вызывает GLog->AddOutputDevice(&Ar)
311   Объявляет — const bool bSuccess = CommandExecutor->Exec(*Command);
312   Вызывает GLog->RemoveOutputDevice(&Ar)
314   Если (bSuccess)
316     Записывает в Response значение Ar
317     Возвращает true
321 Возвращает false
```

<a id="sym-125586"></a>

## FCmdLinkServerModule::InitStateMachine

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 324 · function

```
void FCmdLinkServerModule::InitStateMachine()
```

AST · строки 324–497

```
336 Записывает в StateMachine значение MakeShared<FTickStateMachine>(BEGIN_CONNECT)
338 Вызывает StateMachine->Emplace(BEGIN_CONNECT, [this](float dt)->int32 { // if there's a key specified, include it in the name const FString PipeName = UE::CmdLink::CLIPipeKey == TEXT("None") ? TEXT("UnrealEngine-CLI") : TEXT("UnrealEngine-CLI-") + UE::CmdLink::CLIPipeKey; // Create the output pipe as a server... if (!NamedPipe.Create(FString::Printf(TEXT("\\\\.\\pipe\\%s"), *PipeName), true, true)) { return SLEEP_FOR_RECONNECT; // wait 5 seconds and try again } if (!NamedPipe.OpenConnection()) { UE_LOGF(LogEngine, Error, "Failed to open a connection on the CLI pipe"); return SLEEP_FOR_RECONNECT; // wait 5 seconds and try again } return AWAIT_CONNECT; })
355 Вызывает StateMachine->Emplace(SLEEP_FOR_RECONNECT, [this](float dt)->int32 { if (SleepConnectTimer <= 0.f) { SleepConnectTimer = 5.f; // wait for 5 seconds } SleepConnectTimer -= dt; if (SleepConnectTimer <= 0.f) { return (bEnabled) ? BEGIN_CONNECT : EXIT; } return SLEEP_FOR_RECONNECT; })
369 Вызывает StateMachine->Emplace(AWAIT_CONNECT, [this](float dt)->int32 { if (!NamedPipe.UpdateAsyncStatus()) { return OnPipeClosed(); } if (NamedPipe.IsReadyForRW()) { return BEGIN_READ; } return AWAIT_CONNECT; })
383 Вызывает StateMachine->Emplace(BEGIN_READ, [this](float dt)->int32 { if (!NamedPipe.UpdateAsyncStatus()) { return OnPipeClosed(); } if (NamedPipe.IsReadyForRW()) { if (!Read()) { return OnPipeClosed(); } return AWAIT_READ; } return BEGIN_READ; })
401 Вызывает StateMachine->Emplace(AWAIT_READ, [this](float dt)->int32 { if (!NamedPipe.UpdateAsyncStatus()) { return OnPipeClosed(); } if (NamedPipe.IsReadyForRW()) { if (ArgV.Num() < ArgC) { // we need to read more data return BEGIN_READ; } // success return RUN_COMMAND; } return AWAIT_READ; })
420 Вызывает StateMachine->Emplace(RUN_COMMAND, [this](float dt)->int32 { FString Response; const bool bSuccess = Execute(Response); const TStringConversion Result = StringCast<ANSICHAR>(*Response); // queue up response to the client if (Result.Length() == 0 && bSuccess == false) { const ANSICHAR Error[] = "Command failed or unrecognized"; const int32 Size = TCString<ANSICHAR>::Strlen(Error) + 1; PendingReply.Enqueue(TArray(reinterpret_cast<const uint8*>(&Size), sizeof(Size))); PendingReply.Enqueue(TArray(reinterpret_cast<const uint8*>(Error), Size)); } else { const int32 Size = Result.Length() + 1; PendingReply.Enqueue(TArray(reinterpret_cast<const uint8*>(&Size), sizeof(Size))); PendingReply.Enqueue(TArray(reinterpret_cast<const uint8*>(Result.Get()), Size)); } if (bAwaitAsyncCommand) { return AWAIT_COMMAND; } return REPLY; })
447 Вызывает StateMachine->Emplace(AWAIT_COMMAND, [this](float dt)->int32 { if (bAwaitAsyncCommand) { return AWAIT_COMMAND; } return REPLY; })
456 Вызывает StateMachine->Emplace(REPLY, [this](float dt)->int32 { if (!NamedPipe.UpdateAsyncStatus()) { return OnPipeClosed(); } if (NamedPipe.IsReadyForRW()) { TArray<uint8> Buffer; PendingReply.Dequeue(Buffer); if (!NamedPipe.WriteBytes(Buffer.Num(), Buffer.GetData())) { return OnPipeClosed(); } return AWAIT_REPLY; } return REPLY; })
477 Вызывает StateMachine->Emplace(AWAIT_REPLY, [this](float dt)->int32 { if (!NamedPipe.UpdateAsyncStatus()) { return OnPipeClosed(); } if (NamedPipe.IsReadyForRW()) { if (PendingReply.IsEmpty()) { // success! loop back and wait for the next message ArgV.Reset(); ArgC = 0; NextStringSize = 0; return BEGIN_READ; } return REPLY; } return AWAIT_REPLY; })
```

<a id="sym-125587"></a>

## FCmdLinkServerModule::InitStateMachine::__anon08a2c1fa0302

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 339 · function

```
int32 FCmdLinkServerModule::InitStateMachine::__anon08a2c1fa0302(float dt)
```

Лямбда AST · строки 339–353

```
338 Захват лямбды — [this]
341 Объявляет — const FString PipeName = UE::CmdLink::CLIPipeKey == TEXT("None") ? TEXT("UnrealEngine-CLI") : TEXT("UnrealEngine-CLI-") + UE::CmdLink::CLIPipeKey;
343 Если (!NamedPipe.Create(FString::Printf(TEXT("\\\\.\\pipe\\%s"), *PipeName), true, true))
345   Возвращает SLEEP_FOR_RECONNECT
347 Если (!NamedPipe.OpenConnection())
349   Вызывает UE_LOGF(LogEngine, Error, "Failed to open a connection on the CLI pipe")
350   Возвращает SLEEP_FOR_RECONNECT
352 Возвращает AWAIT_CONNECT
```

<a id="sym-125588"></a>

## FCmdLinkServerModule::InitStateMachine::__anon08a2c1fa0402

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 356 · function

```
int32 FCmdLinkServerModule::InitStateMachine::__anon08a2c1fa0402(float dt)
```

Лямбда AST · строки 356–367

```
355 Захват лямбды — [this]
357 Если (SleepConnectTimer <= 0.f)
359   Записывает в SleepConnectTimer значение 5.f
361 Обновляет SleepConnectTimer операцией -= с dt
362 Если (SleepConnectTimer <= 0.f)
364   Возвращает (bEnabled) ? BEGIN_CONNECT : EXIT
366 Возвращает SLEEP_FOR_RECONNECT
```

<a id="sym-125589"></a>

## FCmdLinkServerModule::InitStateMachine::__anon08a2c1fa0502

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 370 · function

```
int32 FCmdLinkServerModule::InitStateMachine::__anon08a2c1fa0502(float dt)
```

Лямбда AST · строки 370–381

```
369 Захват лямбды — [this]
371 Если (!NamedPipe.UpdateAsyncStatus())
373   Возвращает OnPipeClosed()
376 Если (NamedPipe.IsReadyForRW())
378   Возвращает BEGIN_READ
380 Возвращает AWAIT_CONNECT
```

<a id="sym-125590"></a>

## FCmdLinkServerModule::InitStateMachine::__anon08a2c1fa0602

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 384 · function

```
int32 FCmdLinkServerModule::InitStateMachine::__anon08a2c1fa0602(float dt)
```

Лямбда AST · строки 384–399

```
383 Захват лямбды — [this]
385 Если (!NamedPipe.UpdateAsyncStatus())
387   Возвращает OnPipeClosed()
390 Если (NamedPipe.IsReadyForRW())
392   Если (!Read())
394     Возвращает OnPipeClosed()
396   Возвращает AWAIT_READ
398 Возвращает BEGIN_READ
```

<a id="sym-125591"></a>

## FCmdLinkServerModule::InitStateMachine::__anon08a2c1fa0702

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 402 · function

```
int32 FCmdLinkServerModule::InitStateMachine::__anon08a2c1fa0702(float dt)
```

Лямбда AST · строки 402–418

```
401 Захват лямбды — [this]
403 Если (!NamedPipe.UpdateAsyncStatus())
405   Возвращает OnPipeClosed()
407 Если (NamedPipe.IsReadyForRW())
409   Если (ArgV.Num() < ArgC)
412     Возвращает BEGIN_READ
415   Возвращает RUN_COMMAND
417 Возвращает AWAIT_READ
```

<a id="sym-125592"></a>

## FCmdLinkServerModule::InitStateMachine::__anon08a2c1fa0802

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 421 · function

```
int32 FCmdLinkServerModule::InitStateMachine::__anon08a2c1fa0802(float dt)
```

Лямбда AST · строки 421–445

```
420 Захват лямбды — [this]
422 Объявляет — FString Response;
423 Объявляет — const bool bSuccess = Execute(Response);
424 Объявляет — const TStringConversion Result = StringCast<ANSICHAR>(*Response);
426 Если (Result.Length() == 0 && bSuccess == false)
428   Объявляет — const ANSICHAR Error[] = "Command failed or unrecognized";
429   Объявляет — const int32 Size = TCString<ANSICHAR>::Strlen(Error) + 1;
430   Вызывает PendingReply.Enqueue(TArray(reinterpret_cast<const uint8*>(&Size), sizeof(Size)))
431   Вызывает PendingReply.Enqueue(TArray(reinterpret_cast<const uint8*>(Error), Size))
433 Иначе
435   Объявляет — const int32 Size = Result.Length() + 1;
436   Вызывает PendingReply.Enqueue(TArray(reinterpret_cast<const uint8*>(&Size), sizeof(Size)))
437   Вызывает PendingReply.Enqueue(TArray(reinterpret_cast<const uint8*>(Result.Get()), Size))
440 Если (bAwaitAsyncCommand)
442   Возвращает AWAIT_COMMAND
444 Возвращает REPLY
```

<a id="sym-125593"></a>

## FCmdLinkServerModule::InitStateMachine::__anon08a2c1fa0902

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 448 · function

```
int32 FCmdLinkServerModule::InitStateMachine::__anon08a2c1fa0902(float dt)
```

Лямбда AST · строки 448–454

```
447 Захват лямбды — [this]
449 Если (bAwaitAsyncCommand)
451   Возвращает AWAIT_COMMAND
453 Возвращает REPLY
```

<a id="sym-125594"></a>

## FCmdLinkServerModule::InitStateMachine::__anon08a2c1fa0a02

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 457 · function

```
int32 FCmdLinkServerModule::InitStateMachine::__anon08a2c1fa0a02(float dt)
```

Лямбда AST · строки 457–475

```
456 Захват лямбды — [this]
459 Если (!NamedPipe.UpdateAsyncStatus())
461   Возвращает OnPipeClosed()
464 Если (NamedPipe.IsReadyForRW())
466   Объявляет — TArray<uint8> Buffer;
467   Вызывает PendingReply.Dequeue(Buffer)
468   Если (!NamedPipe.WriteBytes(Buffer.Num(), Buffer.GetData()))
470     Возвращает OnPipeClosed()
472   Возвращает AWAIT_REPLY
474 Возвращает REPLY
```

<a id="sym-125595"></a>

## FCmdLinkServerModule::InitStateMachine::__anon08a2c1fa0b02

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 478 · function

```
int32 FCmdLinkServerModule::InitStateMachine::__anon08a2c1fa0b02(float dt)
```

Лямбда AST · строки 478–496

```
477 Захват лямбды — [this]
479 Если (!NamedPipe.UpdateAsyncStatus())
481   Возвращает OnPipeClosed()
483 Если (NamedPipe.IsReadyForRW())
485   Если (PendingReply.IsEmpty())
488     Вызывает ArgV.Reset()
489     Записывает в ArgC значение 0
490     Записывает в NextStringSize значение 0
491     Возвращает BEGIN_READ
493   Возвращает REPLY
495 Возвращает AWAIT_REPLY
```

<a id="sym-125596"></a>

## FCmdLinkServerModule::OnPipeClosed

Plugins/CmdLinkServer/Source/CmdLinkServer/Private/CmdLinkServer.cpp, строка 499 · function

```
int32 FCmdLinkServerModule::OnPipeClosed()
```

AST · строки 499–508

```
502 Вызывает NamedPipe.Destroy()
503 Вызывает ArgV.Reset()
504 Записывает в ArgC значение 0
505 Записывает в NextStringSize значение 0
506 Вызывает PendingReply.Empty()
507 Возвращает (bEnabled) ? BEGIN_CONNECT : EXIT
```

<a id="sym-125597"></a>

## FCmdLinkServerModule::StartupModule

Plugins/CmdLinkServer/Source/CmdLinkServer/Public/CmdLinkServer.h, строка 14 · prototype

```
void FCmdLinkServerModule::StartupModule()
```

[Разбор связанной реализации](symbols-0126.md#sym-125575)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-125598"></a>

## FCmdLinkServerModule::ShutdownModule

Plugins/CmdLinkServer/Source/CmdLinkServer/Public/CmdLinkServer.h, строка 15 · prototype

```
void FCmdLinkServerModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0126.md#sym-125578)

<a id="sym-125599"></a>

## FCmdLinkServerModule::Enable

Plugins/CmdLinkServer/Source/CmdLinkServer/Public/CmdLinkServer.h, строка 16 · prototype

```
void FCmdLinkServerModule::Enable()
```

[Разбор связанной реализации](symbols-0126.md#sym-125579)

<a id="sym-125600"></a>

## FCmdLinkServerModule::Disable

Plugins/CmdLinkServer/Source/CmdLinkServer/Public/CmdLinkServer.h, строка 17 · prototype

```
void FCmdLinkServerModule::Disable()
```

[Разбор связанной реализации](symbols-0126.md#sym-125580)

<a id="sym-125601"></a>

## FCmdLinkServerModule::OnKeyChanged

Plugins/CmdLinkServer/Source/CmdLinkServer/Public/CmdLinkServer.h, строка 18 · prototype

```
void FCmdLinkServerModule::OnKeyChanged(const FString & NewKey)
```

[Разбор связанной реализации](symbols-0126.md#sym-125581)

<a id="sym-125602"></a>

## FCmdLinkServerModule::Get

Plugins/CmdLinkServer/Source/CmdLinkServer/Public/CmdLinkServer.h, строка 19 · function

```
FCmdLinkServerModule * FCmdLinkServerModule::Get()
```

AST · строки 19–22

```
21 Возвращает FModuleManager::GetModulePtr<FCmdLinkServerModule>("CmdLinkServer")
```

<a id="sym-125603"></a>

## FCmdLinkServerModule::BeginAsyncCommand

Plugins/CmdLinkServer/Source/CmdLinkServer/Public/CmdLinkServer.h, строка 26 · prototype

```
void FCmdLinkServerModule::BeginAsyncCommand(const FString & CommandName,const TArray<FString> & Params)
```

[Разбор связанной реализации](symbols-0126.md#sym-125582)

Комментарий исходника

```
call this from a command that will take more than one frame to complete
this forces the CmdLink to wait until EndAsyncCommand is called before shutting down
```

<a id="sym-125604"></a>

## FCmdLinkServerModule::EndAsyncCommand

Plugins/CmdLinkServer/Source/CmdLinkServer/Public/CmdLinkServer.h, строка 29 · prototype

```
void FCmdLinkServerModule::EndAsyncCommand(const FString & CommandName,const TArray<FString> & Params)
```

[Разбор связанной реализации](symbols-0126.md#sym-125583)

Комментарий исходника

```
call this at the end of a command that took more than one frame to complete
```

<a id="sym-125605"></a>

## FCmdLinkServerModule::Read

Plugins/CmdLinkServer/Source/CmdLinkServer/Public/CmdLinkServer.h, строка 31 · prototype

```
bool FCmdLinkServerModule::Read()
```

[Разбор связанной реализации](symbols-0126.md#sym-125584)

<a id="sym-125606"></a>

## FCmdLinkServerModule::Execute

Plugins/CmdLinkServer/Source/CmdLinkServer/Public/CmdLinkServer.h, строка 32 · prototype

```
bool FCmdLinkServerModule::Execute(FString & Response)
```

[Разбор связанной реализации](symbols-0126.md#sym-125585)

<a id="sym-125607"></a>

## FCmdLinkServerModule::InitStateMachine

Plugins/CmdLinkServer/Source/CmdLinkServer/Public/CmdLinkServer.h, строка 33 · prototype

```
void FCmdLinkServerModule::InitStateMachine()
```

[Разбор связанной реализации](symbols-0126.md#sym-125586)

<a id="sym-125608"></a>

## FCmdLinkServerModule::OnPipeClosed

Plugins/CmdLinkServer/Source/CmdLinkServer/Public/CmdLinkServer.h, строка 34 · prototype

```
int32 FCmdLinkServerModule::OnPipeClosed()
```

[Разбор связанной реализации](symbols-0126.md#sym-125596)

<a id="sym-125609"></a>

## FCmdLinkServerModule::FAnsiStringBuffer::FAnsiStringBuffer

Plugins/CmdLinkServer/Source/CmdLinkServer/Public/CmdLinkServer.h, строка 39 · function

```
FCmdLinkServerModule::FAnsiStringBuffer::FAnsiStringBuffer(int32 Size)
```

AST · строки 39–39

```
39 Инициализирует — : Data(new ANSICHAR[Size]{0})
39 Пустое тело функции.
```

<a id="sym-125610"></a>

## FCmdLinkServerModule::FAnsiStringBuffer::~FAnsiStringBuffer

Plugins/CmdLinkServer/Source/CmdLinkServer/Public/CmdLinkServer.h, строка 40 · function

```
FCmdLinkServerModule::FAnsiStringBuffer::~FAnsiStringBuffer()
```

AST · строки 40–40

```
40 Операция — delete [] Data
```

<a id="sym-125611"></a>

## FCmdLinkServerModule::FAnsiStringBuffer::operator FString

Plugins/CmdLinkServer/Source/CmdLinkServer/Public/CmdLinkServer.h, строка 41 · function

```
FCmdLinkServerModule::FAnsiStringBuffer::operator FString() const
```

Возвращает результат FString с аргументами Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 41–41

```
41 Возвращает FString(Data)
```

<a id="sym-125612"></a>

## FCmdLinkServerModule::FAnsiStringBuffer::operator ANSICHAR*

Plugins/CmdLinkServer/Source/CmdLinkServer/Public/CmdLinkServer.h, строка 42 · function

```
FCmdLinkServerModule::FAnsiStringBuffer::operator ANSICHAR*() const
```

Границы Ctags · строки 42–42

```
42 Возвращает Data
```

<a id="sym-125613"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Plugins/Compositing/Composite/Shaders/Private/CompositeBlur.usf, строка 13 · prototype

```
SCREEN_PASS_TEXTURE_VIEWPORT(Input)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-125614"></a>

## NormalDistribution1D

Plugins/Compositing/Composite/Shaders/Private/CompositeBlur.usf, строка 26 · function

```
float NormalDistribution1D(float X)
```

AST · строки 26–30

```
28 Объявляет — float X2 = PI * max(X, 0.0);
29 Возвращает exp(-0.5 * X2 * X2)
```

<a id="sym-125615"></a>

## ClampInputUV

Plugins/Compositing/Composite/Shaders/Private/CompositeBlur.usf, строка 32 · function

```
float2 ClampInputUV(float2 UV)
```

Возвращает результат clamp с аргументами UV, Input_UVViewportBilinearMin, Input_UVViewportBilinearMax. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает clamp(UV, Input_UVViewportBilinearMin, Input_UVViewportBilinearMax)
```

<a id="sym-125616"></a>

## SampleInputTexture

Plugins/Compositing/Composite/Shaders/Private/CompositeBlur.usf, строка 38 · function

```
float4 SampleInputTexture(float2 UV)
```

AST · строки 38–44

```
40 Объявляет — float4 Color = Input_Texture.SampleLevel(Input_Sampler, ClampInputUV(UV), 0.0);
41 Записывает в Color.a значение InvertAlpha(Color.a, bInvertedAlpha)
43 Возвращает Color
```

<a id="sym-125617"></a>

## GaussianBlur

Plugins/Compositing/Composite/Shaders/Private/CompositeBlur.usf, строка 46 · function

```
BLUR_TYPE GaussianBlur(float2 UV)
```

AST с фрагментами · строки 46–94

```
48 Объявляет — float2 Scale = Dir * Input_ViewportSizeInverse;
49 Объявляет — BLUR_TYPE Accum = (BLUR_TYPE)0;
50 Объявляет — float Total = 0.0;
51 Объявляет — float InvRadius = 1.0 / max(Radius, 1e-6);
54 Обновляет Accum операцией += с TO_BLUR_TYPE(SampleInputTexture(UV))
55 Обновляет Total операцией += с 1.0
58 Объявляет — int NumPairs = (int)floor(Radius / 2.0);
63 Объявляет — LOOP for (int Index = 0;
64 Операция — Index < NumPairs
64 Фрагмент с неоднозначным синтаксисом — ++Index)
67 Объявляет — float D1 = Radius - (Index * 2);
68 Объявляет — float D2 = D1 - 1.0f;
70 Объявляет — float W1 = NormalDistribution1D(D1 * InvRadius);
71 Объявляет — float W2 = NormalDistribution1D(D2 * InvRadius);
73 Объявляет — float CombinedWeight = W1 + W2;
74 Объявляет — float Offset = D1 - W2 / CombinedWeight;
75 Объявляет — float2 UVOffset = Scale * Offset;
77 Обновляет Accum операцией += с TO_BLUR_TYPE(SampleInputTexture(UV + UVOffset)) * CombinedWeight
78 Обновляет Accum операцией += с TO_BLUR_TYPE(SampleInputTexture(UV - UVOffset)) * CombinedWeight
79 Обновляет Total операцией += с CombinedWeight * 2.0
83 Если ((int)Radius % 2 != 0 && Radius >= 1.0)
85   Объявляет — float W = NormalDistribution1D(1.0 * InvRadius);
86   Объявляет — float2 UVOffset = Scale * 1.0;
88   Обновляет Accum операцией += с TO_BLUR_TYPE(SampleInputTexture(UV + UVOffset)) * W
89   Обновляет Accum операцией += с TO_BLUR_TYPE(SampleInputTexture(UV - UVOffset)) * W
90   Обновляет Total операцией += с W * 2.0
93 Возвращает Accum / max(Total, 1e-6)
```

<a id="sym-125618"></a>

## ColorCorrect

Plugins/Compositing/Composite/Shaders/Private/CompositeColorGrading.usf, строка 52 · function

```
float3 ColorCorrect(float3 WorkingColor,float4 ColorSaturation,float4 ColorContrast,float4 ColorGamma,float4 ColorGain,float4 ColorOffset)
```

AST · строки 52–65

```
59 Объявляет — float Luma = dot( WorkingColor, AP1_RGB2Y );
60 Записывает в WorkingColor значение max( 0, lerp( Luma.xxx, WorkingColor, ColorSaturation.xyz*ColorSaturation.w ) )
61 Записывает в WorkingColor значение pow( WorkingColor * (1.0 / 0.18), ColorContrast.xyz*ColorContrast.w ) * 0.18
62 Записывает в WorkingColor значение pow( WorkingColor, 1.0 / (ColorGamma.xyz*ColorGamma.w) )
63 Записывает в WorkingColor значение WorkingColor * (ColorGain.xyz * ColorGain.w) + (ColorOffset.xyz + ColorOffset.w)
64 Возвращает WorkingColor
```

<a id="sym-125619"></a>

## ColorCorrectAll

Plugins/Compositing/Composite/Shaders/Private/CompositeColorGrading.usf, строка 68 · function

```
float3 ColorCorrectAll(float3 WorkingColor)
```

AST · строки 68–103

```
70 Объявляет — float Luma = dot( WorkingColor, AP1_RGB2Y );
73 Объявляет — float3 CCColorShadows = ColorCorrect(WorkingColor, Shadows_Saturation*Global_Saturation, Shadows_Contrast*Global_Contrast, Shadows_Gamma*Global_Gamma, Shadows_Gain*Global_Gain, Shadows_Offset+Global_Offset);
79 Объявляет — float CCWeightShadows = 1- smoothstep(0, ShadowsMax, Luma);
82 Объявляет — float3 CCColorHighlights = ColorCorrect(WorkingColor, Highlights_Saturation*Global_Saturation, Highlights_Contrast*Global_Contrast, Highlights_Gamma*Global_Gamma, Highlights_Gain*Global_Gain, Highlights_Offset+Global_Offset);
88 Объявляет — float CCWeightHighlights = smoothstep(HighlightsMin, HighlightsMax, Luma);
91 Объявляет — float3 CCColorMidtones = ColorCorrect(WorkingColor, Midtones_Saturation*Global_Saturation, Midtones_Contrast*Global_Contrast, Midtones_Gamma*Global_Gamma, Midtones_Gain*Global_Gain, Midtones_Offset+Global_Offset);
97 Объявляет — float CCWeightMidtones = 1 - CCWeightShadows - CCWeightHighlights;
100 Объявляет — float3 WorkingColorSMH = CCColorShadows*CCWeightShadows + CCColorMidtones*CCWeightMidtones + CCColorHighlights*CCWeightHighlights;
102 Возвращает WorkingColorSMH
```

<a id="sym-125620"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyer.usf, строка 15 · prototype

```
Input SCREEN_PASS_TEXTURE_VIEWPORT(Output)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-125621"></a>

## UVToScreenPos

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyer.usf, строка 28 · function

```
float2 UVToScreenPos(float2 UV,float2 Extent)
```

AST · строки 28–31

```
30 Возвращает (UV * Extent - Input_ScreenPosToViewportBias) / Input_ScreenPosToViewportScale
```

<a id="sym-125622"></a>

## Output

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyer.usf, строка 34 · function

```
float4 Output(float4 Color)
```

AST · строки 34–53

```
37 Записывает в Color.a значение saturate(select(bInvertAlpha > 0, 1.0f - Color.a, Color.a))
39 Если (Visualization == 1)
42   Записывает в Color.a значение 1.0f
44 Иначе
44   Если (Visualization == 2)
47     Записывает в Color.rgb значение sRGBToLinear(Color.a)
48     Записывает в Color.a значение 1.0f
52 Возвращает Premultiply(Color)
```

<a id="sym-125623"></a>

## LuminanceSRGB

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 19 · function

```
float LuminanceSRGB(float3 InColor)
```

AST · строки 19–22

```
21 Возвращает dot(InColor, float3(0.2126390059, 0.7151686788, 0.0721923154))
```

<a id="sym-125624"></a>

## Linearstep

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 25 · function

```
float Linearstep(float Edge0,float Edge1,float X)
```

AST · строки 25–28

```
27 Возвращает saturate((X - Edge0) / (Edge1 - Edge0))
```

<a id="sym-125625"></a>

## Project

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 30 · function

```
float2 Project(float2 VecA,float2 VecB)
```

AST · строки 30–36

```
32 Объявляет — float AdotB = dot(VecA, VecB);
33 Объявляет — float BdotB = dot(VecB, VecB);
35 Возвращает select(BdotB < ZeroEpsilon, float2(0, 0), VecB * (AdotB / BdotB))
```

<a id="sym-125626"></a>

## ProjectClamped

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 39 · function

```
float2 ProjectClamped(float2 VecA,float2 VecB)
```

AST · строки 39–45

```
41 Объявляет — float AdotB = max(0.0f, dot(VecA, VecB));
42 Объявляет — float BdotB = dot(VecB, VecB);
44 Возвращает select(BdotB < ZeroEpsilon, float2(0, 0), VecB * (AdotB / BdotB))
```

<a id="sym-125627"></a>

## ProjectClamped

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 47 · function

```
float3 ProjectClamped(float3 VecA,float3 VecB)
```

AST · строки 47–53

```
49 Объявляет — float AdotB = max(0.0f, dot(VecA, VecB));
50 Объявляет — float BdotB = dot(VecB, VecB);
52 Возвращает select(BdotB < ZeroEpsilon, float3(0, 0, 0), VecB * (AdotB / BdotB))
```

<a id="sym-125628"></a>

## GetAngle

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 55 · function

```
float GetAngle(float2 A,float2 B)
```

AST · строки 55–58

```
57 Возвращает acos(dot(normalize(A), normalize(B)))
```

<a id="sym-125629"></a>

## Rotate2D

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 60 · function

```
float2 Rotate2D(float2 V,float Theta)
```

AST · строки 60–66

```
62 Объявляет — float S, C;
63 Вызывает sincos(Theta, S, C)
64 Возвращает float2(C*V.x - S*V.y, S*V.x + C*V.y)
```

<a id="sym-125630"></a>

## CIE_XYZ_to_Luv

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 70 · function

```
float3 CIE_XYZ_to_Luv(float3 XYZ)
```

AST · строки 70–95

```
72 Объявляет — const float Epsilon = 216.0f / 24389.0f;
73 Объявляет — const float Kappa = 24389.0f / 27.0f;
75 Объявляет — float L = select(XYZ[1] / XYZ_n[1] > Epsilon, 116 * pow(XYZ[1]/ XYZ_n[1], 1.0/3.0) - 16, Kappa * XYZ[1] / XYZ_n[1]);
77 Если (L < ZeroEpsilon)
79   Возвращает float3(0.0f, 0.0f, 0.0f)
82 Объявляет — float Denom = XYZ[0] + 15 * XYZ[1] + 3 * XYZ[2];
83 Объявляет — float Denom_n = XYZ_n[0] + 15 * XYZ_n[1] + 3 * XYZ_n[2];
85 Объявляет — float up = select(Denom > 0.0f, 4 * XYZ[0] / Denom, 0.0f);
86 Объявляет — float vp = select(Denom > 0.0f, 9 * XYZ[1] / Denom, 0.0f);
88 Объявляет — float u_n = 4 * XYZ_n[0] / Denom_n;
89 Объявляет — float v_n = 9 * XYZ_n[1] / Denom_n;
91 Объявляет — float u = 13 * L * (up - u_n);
92 Объявляет — float v = 13 * L * (vp - v_n);
94 Возвращает float3(L, u, v)
```

<a id="sym-125631"></a>

## CIE_Luv_to_XYZ

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 98 · function

```
float3 CIE_Luv_to_XYZ(float3 Luv)
```

AST · строки 98–127

```
100 Объявляет — const float Epsilon = 216.0f / 24389.0f;
101 Объявляет — const float Kappa = 24389.0f / 27.0f;
103 Объявляет — float L = Luv[0];
104 Объявляет — float u = Luv[1];
105 Объявляет — float v = Luv[2];
108 Если (L < ZeroEpsilon)
110   Возвращает float3(0.0f, 0.0f, 0.0f)
113 Объявляет — float Y_ratio = select(L > Kappa * Epsilon, pow((L + 16.0f) / 116.0f, 3.0f), L / Kappa);
114 Объявляет — float Y = Y_ratio * XYZ_n[1];
116 Объявляет — float Denom_n = XYZ_n[0] + 15.0f * XYZ_n[1] + 3.0f * XYZ_n[2];
117 Объявляет — float u_n = 4.0f * XYZ_n[0] / Denom_n;
118 Объявляет — float v_n = 9.0f * XYZ_n[1] / Denom_n;
120 Объявляет — float up = u / (13.0f * L) + u_n;
121 Объявляет — float vp = v / (13.0f * L) + v_n;
123 Объявляет — float X = Y * (9.0f * up) / (4.0f * vp);
124 Объявляет — float Z = Y * (12.0f - 3.0f * up - 20.0f * vp) / (4.0f * vp);
126 Возвращает float3(X, Y, Z)
```

<a id="sym-125632"></a>

## RGB_to_Luv

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 129 · function

```
float3 RGB_to_Luv(float3 InRGB)
```

AST · строки 129–132

```
131 Возвращает CIE_XYZ_to_Luv(LinearRGB_2_XYZ(InRGB))
```

<a id="sym-125633"></a>

## Luv_to_RGB

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 134 · function

```
float3 Luv_to_RGB(float3 InLuv)
```

AST · строки 134–137

```
136 Возвращает XYZ_2_LinearRGB(CIE_Luv_to_XYZ(InLuv))
```

<a id="sym-125634"></a>

## GreenDespillAvg

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 139 · function

```
float3 GreenDespillAvg(float3 Color)
```

AST · строки 139–148

```
141 Объявляет — float Avg = 0.5f * (Color.r + Color.b);
143 Возвращает float3( Color.r, select(Color.g > Avg, Avg, Color.g), Color.b )
```

<a id="sym-125635"></a>

## BlueDespillAvg

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 150 · function

```
float3 BlueDespillAvg(float3 Color)
```

AST · строки 150–159

```
152 Объявляет — float Avg = 0.5f * (Color.r + Color.g);
154 Возвращает float3( Color.r, Color.g, select(Color.b > Avg, Avg, Color.b) )
```

<a id="sym-125636"></a>

## Vignette

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 161 · function

```
float Vignette(float2 ScreenPos,float AspectRatio,float Intensity)
```

AST · строки 161–173

```
168 Объявляет — float2 VignetteCircleSpacePos = VignetteSpace(ScreenPos, VIGNETTE_TYPE_COSINE_FOURTH_LAW, AspectRatio);
169 Обновляет VignetteCircleSpacePos операцией *= с Intensity
170 Объявляет — float Tan2Angle = dot( VignetteCircleSpacePos, VignetteCircleSpacePos );
172 Возвращает Square( rcp( Tan2Angle + 1 ) )
```

<a id="sym-125637"></a>

## GreenScreenKeyer

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 175 · function

```
float4 GreenScreenKeyer(float4 Foreground,float3 Background,float RedWeight,float BlueWeight)
```

AST · строки 175–225

```
182 Объявляет — float wF = RedWeight * Foreground.r + BlueWeight * Foreground.b;
183 Объявляет — float wB = RedWeight * Background.r + BlueWeight * Background.b;
186 Объявляет — float Fg = Foreground.g - wF;
187 Объявляет — float Bg = Background.g - wB;
190 Объявляет — float InvBg = SafeRcp(Bg);
191 Объявляет — float GreenRatio = saturate(Fg * InvBg);
192 Объявляет — float Alpha = 1 - GreenRatio;
195 Объявляет — float3 DespillF = float3(Foreground.r, wF, Foreground.b);
196 Объявляет — float3 DespillB = float3(Background.r, wB, Background.b);
199 Объявляет — float3 MaskedB = DespillB * GreenRatio;
202 Объявляет — float3 Delta = Foreground.rgb - Background;
203 Объявляет — float Mg = Delta.g - (RedWeight * Delta.r + BlueWeight * Delta.b);
204 Обновляет MaskedB.g операцией += с saturate(Mg * InvBg * wB)
207 Объявляет — float3 Fill = DespillF - MaskedB;
210 Обновляет Fill.g операцией += с min(Fg, 0.0)
212 Записывает в Fill значение max(Fill, 0.0)
215 Записывает в Alpha значение max(Alpha, Fill.r)
217 Обновляет Alpha операцией *= с Foreground.a
219 Записывает в Alpha значение saturate(Alpha)
222 Обновляет Fill операцией *= с SafeRcp(Alpha)
224 Возвращает float4(Fill, Alpha)
```

<a id="sym-125638"></a>

## SwizzleRG

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 227 · function

```
float3 SwizzleRG(float3 InColor)
```

Возвращает результат float3 с аргументами InColor.g, InColor.r, InColor.b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает float3(InColor.g, InColor.r, InColor.b)
```

<a id="sym-125639"></a>

## SwizzleGB

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 232 · function

```
float3 SwizzleGB(float3 InColor)
```

Возвращает результат float3 с аргументами InColor.r, InColor.b, InColor.g. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает float3(InColor.r, InColor.b, InColor.g)
```

<a id="sym-125640"></a>

## SwizzleRG

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 237 · function

```
float4 SwizzleRG(float4 InColor)
```

Возвращает результат float4 с аргументами InColor.g, InColor.r, InColor.b, InColor.a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает float4(InColor.g, InColor.r, InColor.b, InColor.a)
```

<a id="sym-125641"></a>

## SwizzleGB

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 242 · function

```
float4 SwizzleGB(float4 InColor)
```

Возвращает результат float4 с аргументами InColor.r, InColor.b, InColor.g, InColor.a. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает float4(InColor.r, InColor.b, InColor.g, InColor.a)
```

<a id="sym-125642"></a>

## RedScreenKeyer

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 247 · function

```
float4 RedScreenKeyer(float4 Foreground,float3 Background,float GreenWeight,float BlueWeight)
```

AST · строки 247–255

```
249 Объявляет — float4 SwizzledForeground = SwizzleRG(Foreground);
250 Объявляет — float3 SizzledBackground = SwizzleRG(Background);
251 Объявляет — float4 Output = GreenScreenKeyer(SwizzledForeground, SizzledBackground, GreenWeight, BlueWeight);
252 Записывает в Output.rgb значение SwizzleRG(Output.rgb)
254 Возвращает Output
```

<a id="sym-125643"></a>

## BlueScreenKeyer

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 257 · function

```
float4 BlueScreenKeyer(float4 Foreground,float3 Background,float RedWeight,float GreenWeight)
```

AST · строки 257–265

```
259 Объявляет — float4 SwizzledForeground = SwizzleGB(Foreground);
260 Объявляет — float3 SizzledBackground = SwizzleGB(Background);
261 Объявляет — float4 Output = GreenScreenKeyer(SwizzledForeground, SizzledBackground, RedWeight, GreenWeight);
262 Записывает в Output.rgb значение SwizzleGB(Output.rgb)
264 Возвращает Output
```

<a id="sym-125644"></a>

## LuvDistanceKeyer

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 268 · function

```
float4 LuvDistanceKeyer(float3 Foreground_Luv,float3 Background_Luv,float MinDistance,float MaxDistance)
```

AST · строки 268–277

```
270 Объявляет — const float kDistanceScaleFactor_CIELUV = 2 * DeltaE_JND / Lstar_CIELUV;
271 Объявляет — float Delta = distance(Foreground_Luv.yz, Background_Luv.yz) * kDistanceScaleFactor_CIELUV;
273 Объявляет — float Alpha = Linearstep(MinDistance, MaxDistance, Delta);
276 Возвращает float4(Foreground_Luv, Alpha)
```

<a id="sym-125645"></a>

## LuvAngleKeyer

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 280 · function

```
float4 LuvAngleKeyer(float3 Foreground_Luv,float3 Background_Luv,float Acceptance,float Scale)
```

AST · строки 280–299

```
283 Объявляет — float AcceptanceAngle = 2 * PI * Acceptance;
286 Объявляет — float AxisAngle = atan2(Background_Luv.z, Background_Luv.y);
289 Объявляет — float2 Foreground_uvaa = Rotate2D(Foreground_Luv.yz, AxisAngle);
291 Объявляет — float X = Foreground_uvaa.x;
292 Объявляет — float Z_sub = abs(Foreground_uvaa.y) / tan(0.5 * AcceptanceAngle);
293 Объявляет — float Key = select(X < Z_sub, 0.0f, X - Z_sub);
295 Объявляет — float Alpha = saturate(1.0 - Lstar_CIELUV_Inv * Key * Scale);
298 Возвращает float4(Foreground_Luv, Alpha)
```

<a id="sym-125646"></a>

## Sort2

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 302 · function

```
void Sort2(inout float4 A,inout float4 B)
```

AST · строки 302–307

```
304 Объявляет — float4 Temp = A;
305 Записывает в A значение min(A, B)
306 Записывает в B значение max(Temp, B)
```

<a id="sym-125647"></a>

## Median9

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 310 · function

```
float4 Median9(float4 A0,float4 A1,float4 A2,float4 A3,float4 A4,float4 A5,float4 A6,float4 A7,float4 A8)
```

AST · строки 310–322

```
313 Вызывает Sort2(A0, A7)
313 Вызывает Sort2(A1, A2)
313 Вызывает Sort2(A3, A5)
313 Вызывает Sort2(A4, A8)
314 Вызывает Sort2(A0, A2)
314 Вызывает Sort2(A1, A5)
314 Вызывает Sort2(A3, A8)
314 Вызывает Sort2(A4, A7)
315 Вызывает Sort2(A0, A3)
315 Вызывает Sort2(A1, A4)
315 Вызывает Sort2(A2, A8)
315 Вызывает Sort2(A5, A7)
316 Вызывает Sort2(A3, A4)
316 Вызывает Sort2(A5, A6)
317 Вызывает Sort2(A2, A5)
317 Вызывает Sort2(A4, A6)
318 Вызывает Sort2(A2, A3)
318 Вызывает Sort2(A4, A5)
319 Вызывает Sort2(A3, A4)
321 Возвращает A4
```

<a id="sym-125648"></a>

## DenoiseMedianFilter9

Plugins/Compositing/Composite/Shaders/Private/CompositeColorKeyerCommon.ush, строка 325 · function

```
float4 DenoiseMedianFilter9(const float4 V[9])
```

Возвращает результат Median9 с аргументами V[0], V[1], V[2], V[3], V[4], V[5], V[6], V[7], V[8]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает Median9(V[0], V[1], V[2], V[3], V[4], V[5], V[6], V[7], V[8])
```

<a id="sym-125649"></a>

## SafeRcp

Plugins/Compositing/Composite/Shaders/Private/CompositeCommon.ush, строка 12 · function

```
float SafeRcp(float x)
```

AST · строки 12–15

```
14 Возвращает x > 0.0 ? rcp(x) : 0.0
```

<a id="sym-125650"></a>

## Unpremultiply

Plugins/Compositing/Composite/Shaders/Private/CompositeCommon.ush, строка 17 · function

```
float4 Unpremultiply(float4 InColor)
```

AST · строки 17–20

```
19 Возвращает float4(InColor.xyz * SafeRcp(InColor.w), InColor.w)
```

<a id="sym-125651"></a>

## Premultiply

Plugins/Compositing/Composite/Shaders/Private/CompositeCommon.ush, строка 22 · function

```
float4 Premultiply(float4 InColor)
```

Возвращает результат float4 с аргументами InColor.xyz * InColor.w, InColor.w. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает float4(InColor.xyz * InColor.w, InColor.w)
```

<a id="sym-125652"></a>

## InvertAlpha

Plugins/Compositing/Composite/Shaders/Private/CompositeCommon.ush, строка 27 · function

```
float InvertAlpha(float InAlpha,uint bInvertedAlpha)
```

Возвращает результат select с аргументами bInvertedAlpha > 0, 1.0 - InAlpha, InAlpha. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает select(bInvertedAlpha > 0, 1.0 - InAlpha, InAlpha)
```

<a id="sym-125653"></a>

## Decode

Plugins/Compositing/Composite/Shaders/Private/CompositeCommon.ush, строка 32 · function

```
float3 Decode(float3 InColor,uint InEncoding)
```

AST с фрагментами · строки 32–47

```
34 Объявляет — BRANCH if(InEncoding == ESourceEncoding_Gamma)
37 Возвращает pow(InColor, 2.2)
39 Объявляет — else if(InEncoding == ESourceEncoding_sRGB)
41 Возвращает sRGBToLinear(InColor)
43 Операция — else { return InColor; }
```

<a id="sym-125654"></a>

## Encode

Plugins/Compositing/Composite/Shaders/Private/CompositeCommon.ush, строка 49 · function

```
float3 Encode(float3 InColor,uint InEncoding)
```

AST с фрагментами · строки 49–64

```
51 Объявляет — BRANCH if(InEncoding == ESourceEncoding_Gamma)
54 Возвращает pow(InColor, 1.0 / 2.2)
56 Объявляет — else if(InEncoding == ESourceEncoding_sRGB)
58 Возвращает LinearToSrgb(InColor)
60 Операция — else { return InColor; }
```

<a id="sym-125655"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Plugins/Compositing/Composite/Shaders/Private/CompositeDenoise.usf, строка 22 · prototype

```
SCREEN_PASS_TEXTURE_VIEWPORT(Input)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-125656"></a>

## GetTileArrayIndexFromPixelOffset

Plugins/Compositing/Composite/Shaders/Private/CompositeDenoise.usf, строка 41 · function

```
uint GetTileArrayIndexFromPixelOffset(in uint2 GroupThreadId,in int2 PixelOffset)
```

AST · строки 41–45

```
43 Объявляет — uint2 TilePos = GroupThreadId + uint2(PixelOffset + FILTER_SIZE);
44 Возвращает TilePos.x + TilePos.y * (FILTER_SIZE * 2 + TILE_SIZE)
```

<a id="sym-125657"></a>

## SampleCachedColors

Plugins/Compositing/Composite/Shaders/Private/CompositeDenoise.usf, строка 47 · function

```
float4 SampleCachedColors(in uint2 GroupThreadId,int2 PixelOffset=int2 (0,0))
```

AST · строки 47–50

```
49 Возвращает SharedColor[GetTileArrayIndexFromPixelOffset(GroupThreadId, PixelOffset)]
```

<a id="sym-125658"></a>

## GroupMemoryBarrierWithGroupSync

Plugins/Compositing/Composite/Shaders/Private/CompositeDenoise.usf, строка 85 · prototype

```
GroupMemoryBarrierWithGroupSync()
```

[Одноимённые определения макроса](macros.md#macro-613)

<a id="sym-125659"></a>

## SCREEN_PASS_TEXTURE_VIEWPORT

Plugins/Compositing/Composite/Shaders/Private/CompositeDistortion.usf, строка 10 · prototype

```
Input SCREEN_PASS_TEXTURE_VIEWPORT(Output)
```

[Одноимённые определения макроса](macros.md#macro-1765)

<a id="sym-125660"></a>

## CalcInputUVs

Plugins/Compositing/Composite/Shaders/Private/CompositeDistortion.usf, строка 23 · function

```
float2 CalcInputUVs(float2 ViewportUV,float2 ViewportSize,float2 ViewportMin,float2 ExtentInverse,uint InDistortionUV)
```

AST с фрагментами · строки 23–36

```
25 Объявляет — BRANCH if(InDistortionUV == EDistortionUV_Distorted)
28 Записывает в ViewportUV значение ApplyLensDistortionOnViewportUV(DistortingDisplacementTexture, DistortingDisplacementSampler, ViewportUV)
30 Объявляет — else if(InDistortionUV == EDistortionUV_Undistorted)
32 Записывает в ViewportUV значение ApplyLensDistortionOnViewportUV(UndistortingDisplacementTexture, UndistortingDisplacementSampler, ViewportUV)
35 Возвращает (ViewportUV * ViewportSize + ViewportMin) * ExtentInverse
```

<a id="sym-125661"></a>

## INPUT_PASS_TEXTURE

Plugins/Compositing/Composite/Shaders/Private/CompositeMasking.usf, строка 16 · prototype

```
INPUT_PASS_TEXTURE(Input)
```

[Одноимённые определения макроса](macros.md#macro-687)

<a id="sym-125662"></a>

## INPUT_PASS_TEXTURE

Plugins/Compositing/Composite/Shaders/Private/CompositeMasking.usf, строка 17 · prototype

```
INPUT_PASS_TEXTURE(Mask)
```

[Одноимённые определения макроса](macros.md#macro-687)

<a id="sym-125663"></a>

## GetScreenPositionForProj

Plugins/Compositing/Composite/Shaders/Private/CompositeSingleLightShadow.usf, строка 24 · function

```
float2 GetScreenPositionForProj(in float2 ScreenPosition,in float SceneDepth)
```

Возвращает результат select с аргументами bIsPerspectiveProjection == 0, ScreenPosition, ScreenPosition * SceneDepth. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает select(bIsPerspectiveProjection == 0, ScreenPosition, ScreenPosition * SceneDepth)
```

<a id="sym-125664"></a>

## CalcWorldFromSceneDepth

Plugins/Compositing/Composite/Shaders/Private/CompositeSingleLightShadow.usf, строка 30 · function

```
float4 CalcWorldFromSceneDepth(in float2 UV,in float Depth)
```

AST · строки 30–37

```
32 Объявляет — float2 ScreenPosition = (UV - SceneDepthPositionScaleBias.wz) / SceneDepthPositionScaleBias.xy;
33 Объявляет — float4 HomogeneousWorldPosition = mul(float4(GetScreenPositionForProj(ScreenPosition, Depth), Depth, 1), SceneDepthScreenToWorld);
34 Объявляет — float3 WorldPosition = HomogeneousWorldPosition.xyz / HomogeneousWorldPosition.w;
36 Возвращает float4(WorldPosition, 1.0)
```

<a id="sym-125665"></a>

## ShadowDeviceZToSceneDepth

Plugins/Compositing/Composite/Shaders/Private/CompositeSingleLightShadow.usf, строка 40 · function

```
float ShadowDeviceZToSceneDepth(float DeviceZ)
```

AST · строки 40–43

```
42 Возвращает DeviceZ * ShadowInvDeviceZToWorldZ[0] + ShadowInvDeviceZToWorldZ[1] + 1.0f / (DeviceZ * ShadowInvDeviceZToWorldZ[2] - ShadowInvDeviceZToWorldZ[3])
```

<a id="sym-125666"></a>

## ManualPCF

Plugins/Compositing/Composite/Shaders/Private/CompositeSingleLightShadow.usf, строка 46 · function

```
float ManualPCF(in float4 ShadowPosition,in float NoL)
```

AST · строки 46–63

```
48 Объявляет — float SceneDepth = ShadowDeviceZToSceneDepth(ShadowPosition.z) - saturate(1 - NoL) * ShadowStrengthBias.y;
50 Объявляет — FPCFSamplerSettings Settings;
51 Записывает в Settings.ShadowDepthTexture значение ShadowDepthTexture
52 Записывает в Settings.ShadowDepthTextureSampler значение ShadowDepthTextureSampler
53 Записывает в Settings.ShadowBufferSize значение ShadowBufferSize
54 Записывает в Settings.TransitionScale значение 1.0
55 Записывает в Settings.SceneDepth значение SceneDepth
56 Записывает в Settings.bSubsurface значение false
57 Записывает в Settings.bTreatMaxDepthUnshadowed значение false
58 Записывает в Settings.DensityMulConstant значение 0
59 Записывает в Settings.ProjectionDepthBiasParameters значение 0
60 Объявляет — float Shadow = Manual5x5PCF(ShadowPosition.xy, Settings);
62 Возвращает Shadow
```

<a id="sym-125667"></a>

## UE::Composite::Private::GetAssetPath

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeDepthMeshComponent.cpp, строка 34 · function

```
FString UE::Composite::Private::GetAssetPath(UCompositeDepthMeshComponent & InCompositeDepthMesh)
```

AST · строки 34–41

```
36 Объявляет — FString Res_X = FString::FromInt(InCompositeDepthMesh.GridResolution.X);
37 Объявляет — FString Res_Y = FString::FromInt(InCompositeDepthMesh.GridResolution.Y);
38 Объявляет — FString AssetPath = FString::Printf(TEXT("/Game/_Composure/Generated/SM_Grid_%s_%s"), *Res_X, *Res_Y);
40 Возвращает AssetPath
```

<a id="sym-125668"></a>

## UE::Composite::Private::CreateStaticMeshAsset

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeDepthMeshComponent.cpp, строка 43 · function

```
UStaticMesh * UE::Composite::Private::CreateStaticMeshAsset(UE::Geometry::FDynamicMesh3 * Mesh,const FString & AssetPath)
```

AST · строки 43–73

```
45 Объявляет — UStaticMesh* NewStaticMesh = nullptr;
47 Объявляет — UE::AssetUtils::FStaticMeshAssetOptions AssetOptions;
49 Записывает в AssetOptions.NewAssetPath значение AssetPath
50 Записывает в AssetOptions.NumSourceModels значение 1
52 Записывает в AssetOptions.bEnableRecomputeNormals значение false
53 Записывает в AssetOptions.bEnableRecomputeTangents значение false
54 Записывает в AssetOptions.bGenerateNaniteEnabledMesh значение false
55 Записывает в AssetOptions.NaniteSettings.FallbackPercentTriangles значение 1.0
57 Записывает в AssetOptions.bCreatePhysicsBody значение true
58 Записывает в AssetOptions.CollisionType значение ECollisionTraceFlag::CTF_UseComplexAsSimple
60 Вызывает AssetOptions.SourceMeshes.DynamicMeshes.Add(Mesh)
62 Объявляет — UE::AssetUtils::FStaticMeshResults ResultData;
63 Объявляет — UE::AssetUtils::ECreateStaticMeshResult AssetResult = UE::AssetUtils::CreateStaticMeshAsset(AssetOptions, ResultData);
65 Если (AssetResult == UE::AssetUtils::ECreateStaticMeshResult::Ok)
67   Записывает в NewStaticMesh значение ResultData.StaticMesh
68   Вызывает NewStaticMesh->MarkPackageDirty()
69   Вызывает FAssetRegistryModule::AssetCreated(NewStaticMesh)
72 Возвращает NewStaticMesh
```

<a id="sym-125669"></a>

## UCompositeDepthMeshComponent::UCompositeDepthMeshComponent

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeDepthMeshComponent.cpp, строка 79 · function

```
UCompositeDepthMeshComponent::UCompositeDepthMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 79–104

```
80 Инициализирует — : UStaticMeshComponent(ObjectInitializer) , GridResolution{1920/2, 1080/2} , DepthTexture{}
84 Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinder<UMaterialInterface> DefaultDepthMaterial; FConstructorStatics() : DefaultDepthMaterial(TEXT("/Composite/Materials/M_CompositeDepthMesh_Lit_Masked.M_CompositeDepthMesh_Lit_Masked")) { } }
93 Объявляет — static FConstructorStatics ConstructorStatics;
94 Если (ensure(ConstructorStatics.DefaultDepthMaterial.Object != nullptr))
96   Вызывает SetMaterial(0, ConstructorStatics.DefaultDepthMaterial.Object)
99 Вызывает SetEnableGravity(false)
100 Вызывает SetGenerateOverlapEvents(false)
101 Вызывает SetCollisionEnabled(ECollisionEnabled::NoCollision)
102 Вызывает SetCastShadow(false)
103 Вызывает SetEvaluateWorldPositionOffset(true)
```

<a id="sym-125670"></a>

## UCompositeDepthMeshComponent::UCompositeDepthMeshComponent::FConstructorStatics::FConstructorStatics

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeDepthMeshComponent.cpp, строка 87 · function

```
UCompositeDepthMeshComponent::UCompositeDepthMeshComponent::FConstructorStatics::FConstructorStatics()
```

AST · строки 87–90

```
88 Инициализирует — : DefaultDepthMaterial(TEXT("/Composite/Materials/M_CompositeDepthMesh_Lit_Masked.M_CompositeDepthMesh_Lit_Masked"))
89 Пустое тело функции.
```

<a id="sym-125671"></a>

## UCompositeDepthMeshComponent::PostLoad

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeDepthMeshComponent.cpp, строка 106 · function

```
void UCompositeDepthMeshComponent::PostLoad()
```

AST · строки 106–129

```
108 Вызывает Super::PostLoad()
110 Если (!IsTemplate())
112   Объявляет — const bool bLegacyPreCDOFix = GetLinkerCustomVersion(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::CompositeDepthMeshDefaultRemovedFromCDO;
115   Если (bLegacyPreCDOFix && GetStaticMesh() == nullptr)
117     Объявляет — UStaticMesh* DefaultMesh = LoadObject<UStaticMesh>(nullptr, UE::Composite::Private::DefaultDepthMeshAssetPath);
118     Если (ensureMsgf(DefaultMesh, TEXT("Failed to load default composite depth mesh at %s"), UE::Composite::Private::DefaultDepthMeshAssetPath))
120       Вызывает SetStaticMesh(DefaultMesh)
125 Если (!HasAnyFlags(RF_ClassDefaultObject))
127   Вызывает UpdateMaterial()
```

<a id="sym-125672"></a>

## UCompositeDepthMeshComponent::OnComponentCreated

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeDepthMeshComponent.cpp, строка 131 · function

```
void UCompositeDepthMeshComponent::OnComponentCreated()
```

AST · строки 131–151

```
133 Вызывает Super::OnComponentCreated()
135 Если (IsTemplate())
137   Завершает вызов без значения
140 Если (GetStaticMesh() != nullptr)
143   Завершает вызов без значения
146 Объявляет — UStaticMesh* DefaultMesh = LoadObject<UStaticMesh>(nullptr, UE::Composite::Private::DefaultDepthMeshAssetPath);
147 Если (ensureMsgf(DefaultMesh, TEXT("Failed to load default composite depth mesh at %s"), UE::Composite::Private::DefaultDepthMeshAssetPath))
149   Вызывает SetStaticMesh(DefaultMesh)
```

<a id="sym-125673"></a>

## UCompositeDepthMeshComponent::OnRegister

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeDepthMeshComponent.cpp, строка 153 · function

```
void UCompositeDepthMeshComponent::OnRegister()
```

AST · строки 153–161

```
155 Вызывает Super::OnRegister()
157 Если (!HasAnyFlags(RF_ClassDefaultObject))
159   Вызывает UpdateMaterial()
```

<a id="sym-125674"></a>

## UCompositeDepthMeshComponent::OnUnregister

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeDepthMeshComponent.cpp, строка 163 · function

```
void UCompositeDepthMeshComponent::OnUnregister()
```

Передаёт управление Super::OnUnregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает Super::OnUnregister()
```

<a id="sym-125675"></a>

## UCompositeDepthMeshComponent::CalcBounds

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeDepthMeshComponent.cpp, строка 168 · function

```
FBoxSphereBounds UCompositeDepthMeshComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 168–172

```
170 Объявляет — const FVector Origin = LocalToWorld.TransformPosition(FVector::ZeroVector);
171 Возвращает FBoxSphereBounds(FBox::BuildAABB(Origin, FVector::One() * UE_LARGE_HALF_WORLD_MAX))
```

<a id="sym-125676"></a>

## UCompositeDepthMeshComponent::UpdateMaterial

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeDepthMeshComponent.cpp, строка 174 · function

```
void UCompositeDepthMeshComponent::UpdateMaterial()
```

AST · строки 174–207

```
176 Объявляет — UMaterialInterface* MaterialInterface = GetMaterial(0);
177 Если (!IsValid(MaterialInterface))
179   Завершает вызов без значения
182 Объявляет — TArray<FMaterialParameterInfo> ParameterInfo;
183 Объявляет — TArray<FGuid> ParameterIds;
184 Вызывает MaterialInterface->GetAllTextureParameterInfo(ParameterInfo, ParameterIds)
187 Объявляет — const bool bHasTextureParameter = ParameterInfo.ContainsByPredicate([](const FMaterialParameterInfo& ParamInfo) { return ParamInfo.Name.IsEqual(UE::Composite::Private::CompositeDepthTextureName); } );
193 Если (bHasTextureParameter)
195   Объявляет — UMaterialInstanceDynamic* MID = Cast<UMaterialInstanceDynamic>(MaterialInterface);
196   Если (!MID)
198     Записывает в MID значение CreateAndSetMaterialInstanceDynamic(0)
201   Если (ensureMsgf(MID, TEXT("Expected a material instance dynamic")))
203     Вызывает MID->SetTextureParameterValue(UE::Composite::Private::CompositeDepthTextureName, DepthTexture)
204     Вызывает MID->SetScalarParameterValue(UE::Composite::Private::CompositeScaleFactorName, ScaleFactor)
```

<a id="sym-125677"></a>

## UCompositeDepthMeshComponent::UpdateMaterial::__anone79b7c6d0102

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeDepthMeshComponent.cpp, строка 188 · function

```
UCompositeDepthMeshComponent::UpdateMaterial::__anone79b7c6d0102(const FMaterialParameterInfo& ParamInfo)
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — []
189 Возвращает ParamInfo.Name.IsEqual(UE::Composite::Private::CompositeDepthTextureName)
```

<a id="sym-125678"></a>

## UCompositeDepthMeshComponent::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeDepthMeshComponent.cpp, строка 210 · function

```
void UCompositeDepthMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 210–223

```
212 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
214 Объявляет — using namespace UE::Composite::Private;
216 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(ThisClass, GridResolution))
218   Вызывает GenerateGridMesh_Editor()
222 Вызывает UpdateMaterial()
```

<a id="sym-125679"></a>

## UCompositeDepthMeshComponent::PostTransacted

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeDepthMeshComponent.cpp, строка 225 · function

```
void UCompositeDepthMeshComponent::PostTransacted(const FTransactionObjectEvent & InTransactionEvent)
```

AST · строки 225–233

```
227 Вызывает Super::PostTransacted(InTransactionEvent)
229 Если (InTransactionEvent.HasPropertyChanges())
231   Вызывает UpdateMaterial()
```

<a id="sym-125680"></a>

## UCompositeDepthMeshComponent::GenerateGridMesh_Editor

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeDepthMeshComponent.cpp, строка 235 · function

```
void UCompositeDepthMeshComponent::GenerateGridMesh_Editor()
```

AST · строки 235–255

```
238 Объявляет — FString AssetPath = UE::Composite::Private::GetAssetPath(*this);
239 Объявляет — UStaticMesh* NewStaticMesh = Cast<UStaticMesh>(StaticLoadObject(UStaticMesh::StaticClass(), NULL, *AssetPath));
241 Если (!IsValid(NewStaticMesh))
243   Объявляет — UE::Geometry::FRectangleMeshGenerator RectGen;
244   Записывает в RectGen.Width значение 1
245   Записывает в RectGen.Height значение 1
246   Записывает в RectGen.WidthVertexCount значение GridResolution.X + 1
247   Записывает в RectGen.HeightVertexCount значение GridResolution.Y + 1
248   Записывает в RectGen.bSinglePolyGroup значение true
249   Объявляет — UE::Geometry::FDynamicMesh3 GridMesh(&RectGen.Generate());
251   Записывает в NewStaticMesh значение UE::Composite::Private::CreateStaticMeshAsset(&GridMesh, AssetPath)
254 Вызывает SetStaticMesh(NewStaticMesh)
```

<a id="sym-125681"></a>

## UCompositeMeshComponent::UCompositeMeshComponent

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeMeshComponent.cpp, строка 12 · function

```
UCompositeMeshComponent::UCompositeMeshComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–44

```
13 Инициализирует — : Super(ObjectInitializer)
15 Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinder<UStaticMesh> DefaultMesh; ConstructorHelpers::FObjectFinder<UMaterialInterface> DefaultLitMaskedMaterial; ConstructorHelpers::FObjectFinder<UMaterialInterface> DefaultUnlitAlphaCompositeMaterial; FConstructorStatics() : DefaultMesh(TEXT("/Composite/Meshes/SM_DefaultCompositeMesh.SM_DefaultCompositeMesh")) , DefaultLitMaskedMaterial(TEXT("/Composite/Materials/M_CompositeMesh_Lit_Masked.M_CompositeMesh_Lit_Masked")) , DefaultUnlitAlphaCompositeMaterial(TEXT("/Composite/Materials/M_CompositeMesh_Unlit_AlphaComposite.M_CompositeMesh_Unlit_AlphaComposite")) { } }
28 Объявляет — static FConstructorStatics ConstructorStatics;
29 Если (ensure(ConstructorStatics.DefaultMesh.Object != nullptr))
31   Вызывает SetStaticMesh(ConstructorStatics.DefaultMesh.Object)
32   Вызывает SetCastShadow(false)
35 Если (ensure(ConstructorStatics.DefaultLitMaskedMaterial.Object))
37   Записывает в DefaultLitMaskedMaterial значение ConstructorStatics.DefaultLitMaskedMaterial.Object
40 Если (ensure(ConstructorStatics.DefaultUnlitAlphaCompositeMaterial.Object))
42   Записывает в DefaultUnlitAlphaCompositeMaterial значение ConstructorStatics.DefaultUnlitAlphaCompositeMaterial.Object
```

<a id="sym-125682"></a>

## UCompositeMeshComponent::UCompositeMeshComponent::FConstructorStatics::FConstructorStatics

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeMeshComponent.cpp, строка 20 · function

```
UCompositeMeshComponent::UCompositeMeshComponent::FConstructorStatics::FConstructorStatics()
```

AST · строки 20–25

```
21 Инициализирует — : DefaultMesh(TEXT("/Composite/Meshes/SM_DefaultCompositeMesh.SM_DefaultCompositeMesh")) , DefaultLitMaskedMaterial(TEXT("/Composite/Materials/M_CompositeMesh_Lit_Masked.M_CompositeMesh_Lit_Masked")) , DefaultUnlitAlphaCompositeMaterial(TEXT("/Composite/Materials/M_CompositeMesh_Unlit_AlphaComposite.M_CompositeMesh_Unlit_AlphaComposite"))
24 Пустое тело функции.
```

<a id="sym-125683"></a>

## UCompositeMeshComponent::PostInitProperties

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeMeshComponent.cpp, строка 46 · function

```
void UCompositeMeshComponent::PostInitProperties()
```

Передаёт управление Super::PostInitProperties без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает Super::PostInitProperties()
```

<a id="sym-125684"></a>

## UCompositeMeshComponent::OnRegister

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeMeshComponent.cpp, строка 51 · function

```
void UCompositeMeshComponent::OnRegister()
```

Передаёт управление Super::OnRegister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает Super::OnRegister()
```

<a id="sym-125685"></a>

## UCompositeMeshComponent::PostDuplicate

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeMeshComponent.cpp, строка 56 · function

```
void UCompositeMeshComponent::PostDuplicate(bool bDuplicateForPIE)
```

Передаёт управление Super::PostDuplicate с аргументами bDuplicateForPIE. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает Super::PostDuplicate(bDuplicateForPIE)
```

<a id="sym-125686"></a>

## UCompositeMeshComponent::PostEditImport

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeMeshComponent.cpp, строка 61 · function

```
void UCompositeMeshComponent::PostEditImport()
```

Передаёт управление Super::PostEditImport без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает Super::PostEditImport()
```

<a id="sym-125687"></a>

## UCompositeMeshComponent::PostLoad

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeMeshComponent.cpp, строка 66 · function

```
void UCompositeMeshComponent::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает Super::PostLoad()
```

<a id="sym-125688"></a>

## UCompositeMeshComponent::OnUnregister

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeMeshComponent.cpp, строка 71 · function

```
void UCompositeMeshComponent::OnUnregister()
```

Передаёт управление Super::OnUnregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает Super::OnUnregister()
```

<a id="sym-125689"></a>

## UCompositeMeshComponent::SetMaterialType

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeMeshComponent.cpp, строка 76 · function

```
void UCompositeMeshComponent::SetMaterialType(ECompositeMeshMaterialType InMaterialType)
```

AST · строки 76–99

```
78 Записывает в MaterialType значение InMaterialType
80 Выбор ветви — switch (MaterialType)
82   Ветка ECompositeMeshMaterialType::DefaultLitMasked
83     Цикл — for (int32 ElementIndex = 0; ElementIndex < GetMaterials().Num(); ++ElementIndex)
85       Вызывает SetMaterial(ElementIndex, DefaultLitMaskedMaterial)
87     Выходит из ближайшего цикла или switch — break;
88   Ветка ECompositeMeshMaterialType::DefaultUnlitAlphaComposite
89     Цикл — for (int32 ElementIndex = 0; ElementIndex < GetMaterials().Num(); ++ElementIndex)
91       Вызывает SetMaterial(ElementIndex, DefaultUnlitAlphaCompositeMaterial)
93     Выходит из ближайшего цикла или switch — break;
94   Ветка ECompositeMeshMaterialType::Custom
95   Ветка default
97     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-125690"></a>

## UCompositeMeshComponent::CreateRenderState_Concurrent

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeMeshComponent.cpp, строка 101 · function

```
void UCompositeMeshComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

AST · строки 101–133

```
103 Вызывает Super::CreateRenderState_Concurrent(Context)
105 Объявляет — TWeakObjectPtr<UCompositeMeshComponent> WeakThis = this;
108 Вызывает AsyncTask(ENamedThreads::GameThread, [WeakThis = MoveTemp(WeakThis)]() { TStrongObjectPtr<UCompositeMeshComponent> CompositeMesh = WeakThis.Pin(); if (CompositeMesh.IsValid()) { UMaterialInterface* CurrentMaterial = CompositeMesh->GetMaterial(0); if (IsValid(CurrentMaterial)) { UMaterial* ParentMaterial = CurrentMaterial->GetBaseMaterial(); if (ParentMaterial == CompositeMesh->DefaultLitMaskedMaterial) { CompositeMesh->MaterialType = ECompositeMeshMaterialType::DefaultLitMasked; } else if (ParentMaterial == CompositeMesh->DefaultUnlitAlphaCompositeMaterial) { CompositeMesh->MaterialType = ECompositeMeshMaterialType::DefaultUnlitAlphaComposite; } else { CompositeMesh->MaterialType = ECompositeMeshMaterialType::Custom; } } } })
```

<a id="sym-125691"></a>

## UCompositeMeshComponent::CreateRenderState_Concurrent::__anon43ea37180102

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeMeshComponent.cpp, строка 109 · function

```
UCompositeMeshComponent::CreateRenderState_Concurrent::__anon43ea37180102()
```

Лямбда AST · строки 109–132

```
108 Захват лямбды — [WeakThis = MoveTemp(WeakThis)]
110 Объявляет — TStrongObjectPtr<UCompositeMeshComponent> CompositeMesh = WeakThis.Pin();
112 Если (CompositeMesh.IsValid())
114   Объявляет — UMaterialInterface* CurrentMaterial = CompositeMesh->GetMaterial(0);
115   Если (IsValid(CurrentMaterial))
117     Объявляет — UMaterial* ParentMaterial = CurrentMaterial->GetBaseMaterial();
118     Если (ParentMaterial == CompositeMesh->DefaultLitMaskedMaterial)
120       Записывает в CompositeMesh->MaterialType значение ECompositeMeshMaterialType::DefaultLitMasked
122     Иначе
122       Если (ParentMaterial == CompositeMesh->DefaultUnlitAlphaCompositeMaterial)
124         Записывает в CompositeMesh->MaterialType значение ECompositeMeshMaterialType::DefaultUnlitAlphaComposite
126       Иначе
128         Записывает в CompositeMesh->MaterialType значение ECompositeMeshMaterialType::Custom
```

<a id="sym-125692"></a>

## UCompositeMeshComponent::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeMeshComponent.cpp, строка 136 · function

```
void UCompositeMeshComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 136–146

```
138 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
140 Объявляет — const FName PropertyName = PropertyChangedEvent.GetMemberPropertyName();
142 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, MaterialType))
144   Вызывает SetMaterialType(MaterialType)
```

<a id="sym-125693"></a>

## UCompositePlateTexturePreviewComponent::GetEditorPreviewInfo

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositePlateTexturePreviewComponent.cpp, строка 22 · function

```
bool UCompositePlateTexturePreviewComponent::GetEditorPreviewInfo(float DeltaTime,FMinimalViewInfo & ViewOut)
```

AST · строки 22–36

```
24 Если (TStrongObjectPtr<UCompositeLayerPlate> PinnedPlate = PlateToPreview.Pin())
26   Если (UTexture* Texture = PinnedPlate->Texture)
30     Записывает в ViewOut.bConstrainAspectRatio значение true
31     Записывает в ViewOut.AspectRatio значение float(Texture->GetSurfaceWidth()) / float(Texture->GetSurfaceHeight())
35 Возвращает true
```

<a id="sym-125694"></a>

## UCompositePlateTexturePreviewComponent::GetCustomEditorPreviewWidget

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositePlateTexturePreviewComponent.cpp, строка 38 · function

```
TSharedPtr<SWidget> UCompositePlateTexturePreviewComponent::GetCustomEditorPreviewWidget()
```

AST · строки 38–71

```
40 Объявляет — TStrongObjectPtr<UCompositeLayerPlate> PinnedPlate = PlateToPreview.Pin();
41 Если (!PinnedPlate.IsValid())
43   Возвращает nullptr
46 Объявляет — UTexture* Texture = PinnedPlate->Texture;
47 Если (!Texture)
49   Возвращает nullptr
52 Объявляет — const int64 Width = Texture->GetSurfaceWidth();
53 Объявляет — const int64 Height = Texture->GetSurfaceHeight();
55 Если (!PreviewBrush.IsValid())
57   Записывает в PreviewBrush значение MakeShared<FSlateImageBrush>(Texture, FVector2D(Width, Height), FLinearColor::White, ESlateBrushTileType::Both)
59 Иначе
61   Вызывает PreviewBrush->SetResourceObject(Texture)
62   Вызывает PreviewBrush->SetImageSize(FVector2D(Width, Height))
65 Возвращает SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) [ SNew(SImage) .Image(PreviewBrush.Get()) ]
```

<a id="sym-125695"></a>

## UCompositePlateTexturePreviewComponent::ShowPreview

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositePlateTexturePreviewComponent.cpp, строка 73 · function

```
bool UCompositePlateTexturePreviewComponent::ShowPreview(TObjectPtr<UCompositePassColorKeyer> InRequestingKeyer)
```

AST · строки 73–113

```
75 Вызывает Activate()
77 Объявляет — UCompositeLayerPlate* Plate = InRequestingKeyer->GetTypedOuter<UCompositeLayerPlate>();
78 Если (!Plate)
80   Возвращает false
83 Объявляет — AActor* PlateOwner = Plate->GetTypedOuter<AActor>();
84 Если (!PlateOwner || PlateOwner != GetOwner())
86   Возвращает false
89 Если (!Plate->Texture)
91   Возвращает false
94 Если (FLevelEditorViewportClient* ViewportClient = GetActiveViewportClient())
96   Если (TSharedPtr<SLevelViewport> LevelViewport = StaticCastSharedPtr<SLevelViewport>(ViewportClient->GetEditorViewportWidget()))
98     Записывает в PlateToPreview значение Plate
99     Записывает в bShowPreview значение true
101     Если (ULevelEditorViewportSettings* ViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>())
103       Записывает в CachedCameraPreviewSize значение ViewportSettings->CameraPreviewSize
104       Записывает в ViewportSettings->CameraPreviewSize значение InRequestingKeyer->PlateTexturePreviewSize
107     Вызывает LevelViewport->SetActorAlwaysPreview(GetOwner(), true)
108     Возвращает true
112 Возвращает false
```

<a id="sym-125696"></a>

## UCompositePlateTexturePreviewComponent::HidePreview

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositePlateTexturePreviewComponent.cpp, строка 115 · function

```
void UCompositePlateTexturePreviewComponent::HidePreview()
```

AST · строки 115–139

```
117 Вызывает Deactivate()
119 Если (FLevelEditorViewportClient* ViewportClient = GetActiveViewportClient())
121   Если (TSharedPtr<SLevelViewport> LevelViewport = StaticCastSharedPtr<SLevelViewport>(ViewportClient->GetEditorViewportWidget()))
123     Вызывает LevelViewport->SetActorAlwaysPreview(GetOwner(), false)
127 Записывает в PlateToPreview значение nullptr
128 Записывает в bShowPreview значение false
130 Если (CachedCameraPreviewSize.IsSet())
132   Если (ULevelEditorViewportSettings* ViewportSettings = GetMutableDefault<ULevelEditorViewportSettings>())
134     Записывает в ViewportSettings->CameraPreviewSize значение CachedCameraPreviewSize.GetValue()
137   Вызывает CachedCameraPreviewSize.Reset()
```

<a id="sym-125697"></a>

## UCompositePlateTexturePreviewComponent::GetActiveViewportClient

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositePlateTexturePreviewComponent.cpp, строка 141 · function

```
FLevelEditorViewportClient * UCompositePlateTexturePreviewComponent::GetActiveViewportClient()
```

AST · строки 141–154

```
143 Если (const FViewport* ActiveViewport = GEditor ? GEditor->GetActiveViewport() : nullptr)
145   Перебор — for (FLevelEditorViewportClient* LevelViewportClient : GEditor->GetLevelViewportClients())
147     Если (LevelViewportClient->Viewport == ActiveViewport)
149       Возвращает LevelViewportClient
153 Возвращает nullptr
```

<a id="sym-125698"></a>

## UCompositePlateTexturePreviewComponent::GetEditorPreviewInfo

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositePlateTexturePreviewComponent.h, строка 26 · prototype

```
bool UCompositePlateTexturePreviewComponent::GetEditorPreviewInfo(float DeltaTime,FMinimalViewInfo & ViewOut)
```

[Разбор связанной реализации](symbols-0126.md#sym-125693)

Комментарий исходника

```
UActorComponent interface
```

<a id="sym-125699"></a>

## UCompositePlateTexturePreviewComponent::GetCustomEditorPreviewWidget

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositePlateTexturePreviewComponent.h, строка 27 · prototype

```
TSharedPtr<SWidget> UCompositePlateTexturePreviewComponent::GetCustomEditorPreviewWidget()
```

[Разбор связанной реализации](symbols-0126.md#sym-125694)

<a id="sym-125700"></a>

## UCompositePlateTexturePreviewComponent::ShowPreview

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositePlateTexturePreviewComponent.h, строка 35 · prototype

```
bool UCompositePlateTexturePreviewComponent::ShowPreview(TObjectPtr<UCompositePassColorKeyer> InRequestingKeyer)
```

[Разбор связанной реализации](symbols-0126.md#sym-125695)

Комментарий исходника

```
Displays the plate texture preview in the level editor's 'picture-in-picture'
@param InRequestingKeyer The keyer pass on the plate layer that is requesting the preview be displayed
@return true if the preview was started
```

<a id="sym-125701"></a>

## UCompositePlateTexturePreviewComponent::HidePreview

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositePlateTexturePreviewComponent.h, строка 38 · prototype

```
void UCompositePlateTexturePreviewComponent::HidePreview()
```

[Разбор связанной реализации](symbols-0126.md#sym-125696)

Комментарий исходника

```
Hides the plate texture preview
```

<a id="sym-125702"></a>

## UCompositePlateTexturePreviewComponent::IsPreviewActive

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositePlateTexturePreviewComponent.h, строка 41 · function

```
bool UCompositePlateTexturePreviewComponent::IsPreviewActive() const
```

AST · строки 41–41

```
41 Возвращает bShowPreview
```

<a id="sym-125703"></a>

## UCompositePlateTexturePreviewComponent::GetActiveViewportClient

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositePlateTexturePreviewComponent.h, строка 45 · prototype

```
FLevelEditorViewportClient * UCompositePlateTexturePreviewComponent::GetActiveViewportClient()
```

[Разбор связанной реализации](symbols-0126.md#sym-125697)

Комментарий исходника

```
Gets the active level editor viewport client from the level editor
```

<a id="sym-125704"></a>

## UCompositeSceneCapture2DComponent::UCompositeSceneCapture2DComponent

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeSceneCapture2DComponent.cpp, строка 13 · function

```
UCompositeSceneCapture2DComponent::UCompositeSceneCapture2DComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–58

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в PrimitiveRenderMode значение ESceneCapturePrimitiveRenderMode::PRM_UseShowOnlyList
19 Записывает в bCaptureEveryFrame значение false
20 Записывает в bAlwaysPersistRenderingState значение true
21 Записывает в bCaptureOnMovement значение false
23 Записывает в CaptureSource значение ESceneCaptureSource::SCS_FinalColorHDR
24 Записывает в bUseRayTracingIfEnabled значение true
25 Записывает в bMainViewFamily значение true
26 Записывает в bMainViewResolution значение false
27 Записывает в bMainViewCamera значение true
29 Записывает в bInheritMainViewCameraPostProcessSettings значение true
30 Записывает в bIgnoreScreenPercentage значение true
31 Записывает в bConsiderUnrenderedOpaquePixelAsFullyTranslucent значение true
32 Записывает в UnlitViewmode значение ESceneCaptureUnlitViewmode::CaptureOrCustomRenderPass
34 Записывает в PostProcessSettings.bOverride_ReflectionMethod значение true
35 Записывает в PostProcessSettings.ReflectionMethod значение EReflectionMethod::Lumen
36 Записывает в PostProcessSettings.bOverride_DynamicGlobalIlluminationMethod значение true
37 Записывает в PostProcessSettings.DynamicGlobalIlluminationMethod значение EDynamicGlobalIlluminationMethod::Lumen
38 Записывает в PostProcessSettings.bOverride_LumenFinalGatherScreenTraces значение true
39 Записывает в PostProcessSettings.LumenFinalGatherScreenTraces значение false
40 Записывает в PostProcessSettings.bOverride_LumenReflectionsScreenTraces значение true
41 Записывает в PostProcessSettings.LumenReflectionsScreenTraces значение false
43 Записывает в PostProcessSettings.bOverride_LumenRayLightingMode значение true
44 Записывает в PostProcessSettings.LumenRayLightingMode значение ELumenRayLightingModeOverride::HitLighting
46 Вызывает ShowFlags.SetDeferredAtmospherePass(false)
47 Вызывает ShowFlags.SetCloud(false)
48 Вызывает ShowFlags.SetAllowPrimitiveAlphaHoldout(false)
49 Вызывает ShowFlags.SetBloom(false)
50 Вызывает ShowFlags.SetEyeAdaptation(false)
51 Вызывает ShowFlags.SetLocalExposure(false)
52 Вызывает ShowFlags.SetPostProcessMaterial(false)
57 Вызывает ShowFlags.SetTemporalAA(true)
```

<a id="sym-125705"></a>

## UCompositeSceneCapture2DComponent::BeginDestroy

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeSceneCapture2DComponent.cpp, строка 60 · function

```
void UCompositeSceneCapture2DComponent::BeginDestroy()
```

AST · строки 60–65

```
62 Вызывает FCompositeRenderTargetPool::Get().ReleaseTarget(TextureTarget)
64 Вызывает Super::BeginDestroy()
```

<a id="sym-125706"></a>

## UCompositeSceneCapture2DComponent::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeSceneCapture2DComponent.cpp, строка 68 · function

```
void UCompositeSceneCapture2DComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление Super::PostEditChangeProperty с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-125707"></a>

## UCompositeSceneCapture2DComponent::GetViewOwner

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeSceneCapture2DComponent.cpp, строка 74 · function

```
const AActor * UCompositeSceneCapture2DComponent::GetViewOwner() const
```

AST · строки 74–84

```
77 Объявляет — ACompositeActor* CompositeActor = GetTypedOuter<ACompositeActor>();
78 Если (IsValid(CompositeActor))
80   Возвращает CompositeActor->GetCameraActor().Get()
83 Возвращает nullptr
```

<a id="sym-125708"></a>

## UCompositeShadowReflectionCatcherComponent::UCompositeShadowReflectionCatcherComponent

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeShadowReflectionCatcherComponent.cpp, строка 11 · function

```
UCompositeShadowReflectionCatcherComponent::UCompositeShadowReflectionCatcherComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–19

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в PrimitiveRenderMode значение ESceneCapturePrimitiveRenderMode::PRM_RenderScenePrimitives
16 Вызывает ShowFlags.SetAtmosphere(false)
17 Вызывает ShowFlags.SetGrain(false)
18 Вызывает ShowFlags.SetScreenSpaceReflections(false)
```

<a id="sym-125709"></a>

## UE::Composite::Private::ScreenToClipProjectionMatrix

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeViewProjectionComponent.cpp, строка 25 · function

```
FMatrix UE::Composite::Private::ScreenToClipProjectionMatrix(const FMatrix & InProjectionMatrix)
```

AST · строки 25–46

```
28 Объявляет — const bool bIsPerspectiveProjection = InProjectionMatrix.M[3][3] < 1.0f;
30 Если (bIsPerspectiveProjection)
32   Возвращает FMatrix( FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, InProjectionMatrix.M[2][2], 1.0f), FPlane(0, 0, InProjectionMatrix.M[3][2], 0.0f))
38 Иначе
40   Возвращает FMatrix( FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, InProjectionMatrix.M[2][2], 0.0f), FPlane(0, 0, InProjectionMatrix.M[3][2], 1.0f))
```

<a id="sym-125710"></a>

## UE::Composite::Private::InvertProjectionMatrix

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeViewProjectionComponent.cpp, строка 49 · function

```
const FMatrix UE::Composite::Private::InvertProjectionMatrix(const FMatrix & M)
```

AST · строки 49–89

```
51 Если (M.M[1][0] == 0.0f && M.M[3][0] == 0.0f && M.M[0][1] == 0.0f && M.M[3][1] == 0.0f && M.M[0][2] == 0.0f && M.M[1][2] == 0.0f && M.M[0][3] == 0.0f && M.M[1][3] == 0.0f && M.M[2][3] == 1.0f && M.M[3][3] == 0.0f)
71   Объявляет — double a = M.M[0][0];
72   Объявляет — double b = M.M[1][1];
73   Объявляет — double c = M.M[2][2];
74   Объявляет — double d = M.M[3][2];
75   Объявляет — double s = M.M[2][0];
76   Объявляет — double t = M.M[2][1];
78   Возвращает FMatrix( FPlane(1.0 / a, 0.0f, 0.0f, 0.0f), FPlane(0.0f, 1.0 / b, 0.0f, 0.0f), FPlane(0.0f, 0.0f, 0.0f, 1.0 / d), FPlane(-s / a, -t / b, 1.0f, -c / d) )
85 Иначе
87   Возвращает M.Inverse()
```

<a id="sym-125711"></a>

## UE::Composite::Private::UpdateMatrixParameters

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeViewProjectionComponent.cpp, строка 91 · function

```
bool UE::Composite::Private::UpdateMatrixParameters(UWorld * InWorld,UMaterialParameterCollectionInstance * InMaterialParameterCollectionInstance,const FName & MatrixParameterName,const FMatrix44f & InMatrix)
```

AST · строки 91–131

```
97 Если (!IsValid(InWorld) || !IsValid(InMaterialParameterCollectionInstance))
99   Возвращает false
102 Объявляет — const UMaterialParameterCollection* MPC = InMaterialParameterCollectionInstance->GetCollection();
104 Объявляет — int32 ParameterProjection = INDEX_NONE;
105 Цикл — for (int32 ParameterIndex = 0; ParameterIndex < MPC->VectorParameters.Num(); ParameterIndex++)
107   Объявляет — FName CurrentParameterName = MPC->VectorParameters[ParameterIndex].ParameterName;
108   Если (!CurrentParameterName.IsNone())
110     Если (CurrentParameterName == MatrixParameterName)
112       Записывает в ParameterProjection значение ParameterIndex
118 Если (ParameterProjection != INDEX_NONE && ParameterProjection + 4 <= MPC->VectorParameters.Num())
121   Объявляет — const FLinearColor* MatrixVectors = (const FLinearColor*)&InMatrix;
122   Цикл — for (int32 ElementIndex = 0; ElementIndex < 4; ElementIndex++)
124     Вызывает InMaterialParameterCollectionInstance->SetVectorParameterValue(MPC->VectorParameters[ParameterProjection + ElementIndex].ParameterName, MatrixVectors[ElementIndex])
127   Возвращает true
130 Возвращает false
```

<a id="sym-125712"></a>

## UCompositeViewProjectionComponent::UCompositeViewProjectionComponent

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeViewProjectionComponent.cpp, строка 136 · function

```
UCompositeViewProjectionComponent::UCompositeViewProjectionComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 136–151

```
137 Инициализирует — : Super(ObjectInitializer)
139 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialParameterCollection> DefaultMPC = TEXT("/Composite/Materials/MPC_Composite.MPC_Composite");
141 Записывает в MaterialParameterCollection значение DefaultMPC.Object
142 Записывает в ViewProjectionMatrixParameter значение TEXT("CameraViewProjectionMatrix")
143 Записывает в ClipToWorldMatrixParameter значение TEXT("CameraClipToWorldMatrix")
144 Записывает в ScreenToClipMatrixParameter значение TEXT("CameraScreenToClipMatrix")
146 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
147 Записывает в PrimaryComponentTick.bCanEverTick значение true
148 Записывает в PrimaryComponentTick.bTickEvenWhenPaused значение true
149 Записывает в bTickInEditor значение true
150 Записывает в bAutoActivate значение true
```

<a id="sym-125713"></a>

## UCompositeViewProjectionComponent::ForceUpdate

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeViewProjectionComponent.cpp, строка 153 · function

```
void UCompositeViewProjectionComponent::ForceUpdate()
```

Выполняет присваивание LastViewProjectionMatrix из FMatrix::Identity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 153–156

```
155 Записывает в LastViewProjectionMatrix значение FMatrix::Identity
```

<a id="sym-125714"></a>

## UCompositeViewProjectionComponent::GetCameraComponent

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeViewProjectionComponent.cpp, строка 158 · function

```
UCameraComponent * UCompositeViewProjectionComponent::GetCameraComponent() const
```

AST · строки 158–166

```
160 Если (CameraActor.IsValid())
162   Возвращает CameraActor->GetComponentByClass<UCameraComponent>()
165 Возвращает nullptr
```

<a id="sym-125715"></a>

## UCompositeViewProjectionComponent::SetCameraComponent

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeViewProjectionComponent.cpp, строка 168 · function

```
void UCompositeViewProjectionComponent::SetCameraComponent(UCameraComponent * InComponent)
```

AST · строки 168–173

```
170 Записывает в CameraActor значение IsValid(InComponent) ? InComponent->GetOwner() : nullptr
172 Вызывает ForceUpdate()
```

<a id="sym-125716"></a>

## UCompositeViewProjectionComponent::GetCameraActor

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeViewProjectionComponent.cpp, строка 175 · function

```
const TSoftObjectPtr<AActor> & UCompositeViewProjectionComponent::GetCameraActor()
```

Границы Ctags · строки 175–178

```
177 Возвращает CameraActor
```

<a id="sym-125717"></a>

## UCompositeViewProjectionComponent::SetCameraActor

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeViewProjectionComponent.cpp, строка 180 · function

```
void UCompositeViewProjectionComponent::SetCameraActor(const TSoftObjectPtr<AActor> & InActor)
```

AST · строки 180–188

```
182 Ветка препроцессора — #if WITH_EDITOR
183   Вызывает Modify()
185 Записывает в CameraActor значение InActor
187 Вызывает ForceUpdate()
```

<a id="sym-125718"></a>

## UCompositeViewProjectionComponent::InitDefaultCamera

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeViewProjectionComponent.cpp, строка 190 · function

```
void UCompositeViewProjectionComponent::InitDefaultCamera()
```

AST · строки 190–203

```
192 Объявляет — ACompositeActor* CompositeActor = GetTypedOuter<ACompositeActor>();
194 Если (IsValid(CompositeActor))
197   Вызывает SetCameraActor(CompositeActor->GetCameraActor())
199 Иначе
201   Вызывает SetCameraActor(GetOwner())
```

<a id="sym-125719"></a>

## UCompositeViewProjectionComponent::PostInitProperties

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeViewProjectionComponent.cpp, строка 205 · function

```
void UCompositeViewProjectionComponent::PostInitProperties()
```

Передаёт управление Super::PostInitProperties без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает Super::PostInitProperties()
```

<a id="sym-125720"></a>

## UCompositeViewProjectionComponent::OnRegister

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeViewProjectionComponent.cpp, строка 210 · function

```
void UCompositeViewProjectionComponent::OnRegister()
```

AST · строки 210–224

```
212 Вызывает Super::OnRegister()
214 Вызывает InitDefaultCamera()
223 Записывает в OnWorldPreSendAllEndOfFrameUpdatesHandle значение FWorldDelegates::OnWorldPreSendAllEndOfFrameUpdates.AddUObject(this, &UCompositeViewProjectionComponent::UpdateProjection)
```

<a id="sym-125721"></a>

## UCompositeViewProjectionComponent::PostDuplicate

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeViewProjectionComponent.cpp, строка 226 · function

```
void UCompositeViewProjectionComponent::PostDuplicate(bool bDuplicateForPIE)
```

AST · строки 226–231

```
228 Вызывает Super::PostDuplicate(bDuplicateForPIE)
230 Вызывает InitDefaultCamera()
```

<a id="sym-125722"></a>

## UCompositeViewProjectionComponent::PostEditImport

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeViewProjectionComponent.cpp, строка 233 · function

```
void UCompositeViewProjectionComponent::PostEditImport()
```

AST · строки 233–238

```
235 Вызывает Super::PostEditImport()
237 Вызывает InitDefaultCamera()
```

<a id="sym-125723"></a>

## UCompositeViewProjectionComponent::PostLoad

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeViewProjectionComponent.cpp, строка 240 · function

```
void UCompositeViewProjectionComponent::PostLoad()
```

AST с фрагментами · строки 240–260

```
242 Вызывает Super::PostLoad()
244 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
245 Ветка препроцессора — #if WITH_EDITORONLY_DATA
246   Если (GetLinkerCustomVersion(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::CompositeCameraReferenceRefactor)
248     Объявляет — const UCameraComponent* CameraComponent = Cast<UCameraComponent>(TargetCameraComponent_DEPRECATED.GetComponent(TargetCameraComponent_DEPRECATED.OtherActor.Get()));
250     Если (IsValid(CameraComponent))
252       Записывает в CameraActor значение CameraComponent->GetOwner()
255     Вызывает TargetCameraComponent_DEPRECATED.OverrideComponent.Reset()
256     Вызывает TargetCameraComponent_DEPRECATED.OtherActor.Reset()
259 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-125724"></a>

## UCompositeViewProjectionComponent::OnUnregister

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeViewProjectionComponent.cpp, строка 262 · function

```
void UCompositeViewProjectionComponent::OnUnregister()
```

AST · строки 262–267

```
264 Вызывает FWorldDelegates::OnWorldPreSendAllEndOfFrameUpdates.Remove(OnWorldPreSendAllEndOfFrameUpdatesHandle)
266 Вызывает Super::OnUnregister()
```

<a id="sym-125725"></a>

## UCompositeViewProjectionComponent::UpdateProjection

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeViewProjectionComponent.cpp, строка 269 · function

```
void UCompositeViewProjectionComponent::UpdateProjection(UWorld * InWorld) const
```

AST · строки 269–326

```
271 Объявляет — using namespace UE::Composite::Private;
273 Если (!IsValid(InWorld) || InWorld != GetWorld())
278   Завершает вызов без значения
281 Если (!bIsEnabled)
283   Завершает вызов без значения
286 Объявляет — const ACompositeActor* CompositeActor = GetTypedOuter<ACompositeActor>();
287 Если (IsValid(CompositeActor) && !CompositeActor->IsRendering())
290   Завершает вызов без значения
293 Объявляет — UMaterialParameterCollection* MPC = MaterialParameterCollection.Get();
294 Объявляет — UCameraComponent* CameraComponent = GetCameraComponent();
296 Если (IsValid(CameraComponent) && IsValid(MPC))
298   Объявляет — FMinimalViewInfo DesiredView;
299   Объявляет — FMatrix ViewMatrix, ProjectionMatrix, ViewProjectionMatrix;
301   Вызывает CameraComponent->GetCameraView(FApp::GetDeltaTime(), DesiredView)
303   Вызывает UGameplayStatics::GetViewProjectionMatrix(DesiredView, ViewMatrix, ProjectionMatrix, ViewProjectionMatrix)
305   Если (!LastViewProjectionMatrix.Equals(ViewProjectionMatrix))
307     Объявляет — bool bUpdateMPC = false;
308     Объявляет — UMaterialParameterCollectionInstance* InstanceMPC = InWorld->GetParameterCollectionInstance(MPC);
310     Обновляет bUpdateMPC операцией |= с UpdateMatrixParameters(InWorld, InstanceMPC, ViewProjectionMatrixParameter, FMatrix44f(ViewProjectionMatrix))
312     Объявляет — const FMatrix44f ClipToWorldMatrix{ InvertProjectionMatrix(ProjectionMatrix) * ViewMatrix.Inverse() };
313     Обновляет bUpdateMPC операцией |= с UpdateMatrixParameters(InWorld, InstanceMPC, ClipToWorldMatrixParameter, ClipToWorldMatrix)
315     Объявляет — const FMatrix44f ScreenToClipMatrix{ ScreenToClipProjectionMatrix(ProjectionMatrix) };
316     Обновляет bUpdateMPC операцией |= с UpdateMatrixParameters(InWorld, InstanceMPC, ScreenToClipMatrixParameter, ScreenToClipMatrix)
318     Если (bUpdateMPC)
320       Вызывает InstanceMPC->UpdateRenderState(false)
323     Записывает в LastViewProjectionMatrix значение ViewProjectionMatrix
```

<a id="sym-125726"></a>

## UCompositeViewProjectionComponent::TickComponent

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeViewProjectionComponent.cpp, строка 328 · function

```
void UCompositeViewProjectionComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 328–333

```
330 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
332 Вызывает MarkForNeededEndOfFrameUpdate()
```

<a id="sym-125727"></a>

## UCompositeViewProjectionComponent::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Private/Components/CompositeViewProjectionComponent.cpp, строка 336 · function

```
void UCompositeViewProjectionComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 336–342

```
339 Вызывает ForceUpdate()
341 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-125728"></a>

## UE::Composite::Private::GetViewModeIndices

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 58 · function

```
TSet<EViewModeIndex> UE::Composite::Private::GetViewModeIndices(ECompositeAllowedViewModes InMode)
```

AST · строки 58–71

```
60 Выбор ветви — switch (InMode)
62   Ветка ECompositeAllowedViewModes::Default
63     Возвращает { VMI_Lit, VMI_PathTracing, VMI_Unknown }
64   Ветка ECompositeAllowedViewModes::MediaProfileUnknown
65     Возвращает { VMI_Unknown }
66   Ветка default
67     Выходит из ближайшего цикла или switch — break;
70 Возвращает {}
```

<a id="sym-125729"></a>

## UE::Composite::Private::ResolveActiveViewportFilter

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 74 · function

```
TOptional<UE::CompositeCore::FActiveViewportFilter> UE::Composite::Private::ResolveActiveViewportFilter(const ACompositeActor & InActor)
```

AST · строки 74–95

```
76 Если (!InActor.bRestrictToActiveViewport)
78   Возвращает {}
81 Объявляет — UE::CompositeCore::FActiveViewportFilter Filter;
84 Записывает в Filter.TargetViewActor значение InActor.GetCameraActor().Get()
86 Ветка препроцессора — #if WITH_EDITOR
88   Если (GEditor != nullptr)
90     Записывает в Filter.TargetRenderTarget значение GEditor->GetActiveViewport()
94 Возвращает Filter
```

<a id="sym-125730"></a>

## UE::Composite::Private::FindSoloLayer

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 98 · function

```
TObjectPtr<UCompositeLayerBase> UE::Composite::Private::FindSoloLayer(TArrayView<const TObjectPtr<UCompositeLayerBase>> InLayers)
```

AST · строки 98–117

```
100 Объявляет — TObjectPtr<UCompositeLayerBase> SoloLayer;
103 Перебор — for (const TObjectPtr<UCompositeLayerBase>& Layer : InLayers)
105   Если (!IsValid(Layer) || !Layer->GetIsEnabled())
107     Переходит к следующей итерации — continue;
110   Если (Layer->bIsSolo)
112     Записывает в SoloLayer значение Layer
116 Возвращает SoloLayer
```

<a id="sym-125731"></a>

## UE::Composite::Private::RegisterLayers

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 124 · function

```
int32 UE::Composite::Private::RegisterLayers(FCompositeTraversalContext & Context,TArrayView<const TObjectPtr<UCompositeLayerBase>> InLayers,FSceneRenderingBulkObjectAllocator & InFrameAllocator,TArray<FCompositeCorePassProxy * > & OutProxies)
```

AST · строки 124–163

```
126 Объявляет — int32 LastLayerIndex = INDEX_NONE;
127 Объявляет — int32 BranchLayerIndex = INDEX_NONE;
128 Вызывает OutProxies.Reserve(InLayers.Num())
130 Перебор — for (const TObjectPtr<UCompositeLayerBase>& Layer : InLayers)
132   Если (!IsValid(Layer) || !Layer->GetIsActive())
134     Переходит к следующей итерации — continue;
137   Объявляет — UE::CompositeCore::FPassInputDecl LayerInputDecl;
138   Объявляет — FCompositeCorePassProxy* OutProxy = Layer->GetProxy(LayerInputDecl, Context, InFrameAllocator);
139   Если (OutProxy != nullptr)
141     Вызывает OutProxies.Add(OutProxy)
142     Записывает в Context.bIsFirstPass значение false
144     Объявляет — const int32 ProxyIndex = OutProxies.Num() - 1;
147     Если (Context.bNeedsSceneTextures)
149       Если (BranchLayerIndex == INDEX_NONE)
151         Записывает в BranchLayerIndex значение ProxyIndex
158     Записывает в LastLayerIndex значение ProxyIndex
162 Возвращает (BranchLayerIndex != INDEX_NONE) ? BranchLayerIndex : LastLayerIndex
```

<a id="sym-125732"></a>

## UE::Composite::Private::GatherFrameRenderWork

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 166 · function

```
UE::CompositeCore::FRenderWork UE::Composite::Private::GatherFrameRenderWork(const ACompositeActor & InCompositeActor,const TMap<TWeakObjectPtr<const UCompositePassBase>,FSceneCaptureComponentArray> & InSceneCapturesPerPass)
```

AST · строки 166–271

```
170 Если (InCompositeActor.GetCompositeLayers().IsEmpty())
172   Возвращает {}
175 Объявляет — UE::CompositeCore::FRenderWork RenderWork;
176 Объявляет — TArray<TObjectPtr<UCompositeLayerBase>> Layers;
178 Объявляет — TObjectPtr<UCompositeLayerBase> SoloLayer = FindSoloLayer(InCompositeActor.GetCompositeLayers());
179 Если (IsValid(SoloLayer))
181   Вызывает Layers.Add(SoloLayer)
183 Иначе
185   Записывает в Layers значение InCompositeActor.GetCompositeLayers()
187   Вызывает Algo::Reverse(Layers)
190 Объявляет — TArray<FCompositeCorePassProxy*> LayerProxies;
191 Объявляет — FCompositeTraversalContext Context;
192 Записывает в Context.bIsSolo значение (Layers.Num() == 1)
194 Объявляет — const int32 BranchLayerIndex = RegisterLayers(Context, Layers, *RenderWork.FrameAllocator, LayerProxies);
196 Если (LayerProxies.IsEmpty())
199   Возвращает {}
206 Записывает в RenderWork.PreprocessingPasses значение Context.PreprocessingPasses
208 Если (InCompositeActor.bEnableScreenSpaceReflections)
210   Объявляет — const int32 BranchSourceIndex = BranchLayerIndex - 1;
212   Объявляет — TArray<FCompositeCorePassProxy*> BranchedLayerProxies;
213   Записывает в Context.bIsFirstPass значение true
214   Вызывает RegisterLayers(Context, Layers, *RenderWork.FrameAllocator, BranchedLayerProxies)
217   Если (BranchedLayerProxies.IsValidIndex(BranchLayerIndex))
219     Вызывает BranchedLayerProxies.RemoveAt(0, BranchLayerIndex)
222   Если (ensureMsgf(!BranchedLayerProxies.IsEmpty(), TEXT("Unexpected empty branch proxy array.")) && LayerProxies.IsValidIndex(BranchSourceIndex))
226     Объявляет — const int32 NumInputs = BranchedLayerProxies[0]->GetNumDeclaredInputs();
227     Вызывает BranchedLayerProxies[0]->SetDeclaredInput(NumInputs-1, UE::CompositeCore::MakePassInput(LayerProxies[BranchSourceIndex]))
230   Вызывает RenderWork.FramePasses.Emplace(ISceneViewExtension::EPostProcessingPass::SSRInput, LayerProxies)
231   Вызывает RenderWork.FramePasses.Emplace(ISceneViewExtension::EPostProcessingPass::Tonemap, BranchedLayerProxies)
233 Иначе
235   Вызывает RenderWork.FramePasses.Emplace(ISceneViewExtension::EPostProcessingPass::Tonemap, LayerProxies)
238 Записывает в RenderWork.ExternalInputs значение Context.GetExternalTextures()
240 Выбор ветви — switch (InCompositeActor.MainRenderOutput)
242   Ветка ECompositeMainRenderOutputMode::FinalColorHDR
243     Записывает в RenderWork.MainRenderMode значение ESceneCaptureSource::SCS_FinalColorHDR
244     Выходит из ближайшего цикла или switch — break;
245   Ветка ECompositeMainRenderOutputMode::FinalToneCurveHDR
246     Записывает в RenderWork.MainRenderMode значение ESceneCaptureSource::SCS_FinalToneCurveHDR
247     Выходит из ближайшего цикла или switch — break;
248   Ветка default
249     Выходит из ближайшего цикла или switch — break;
252 Записывает в RenderWork.AllowedViewModes значение GetViewModeIndices(InCompositeActor.AllowedViewModes)
253 Записывает в RenderWork.ActiveViewportFilter значение ResolveActiveViewportFilter(InCompositeActor)
256 Вызывает RenderWork.SceneCapturesUpdateQueue.Reserve(InSceneCapturesPerPass.Num() * 2)
258 Перебор — for (const auto& Pair : InSceneCapturesPerPass)
260   Объявляет — const TWeakObjectPtr<const UCompositePassBase>& Pass = Pair.Key;
261   Если (Pass.IsValid() && Pass->GetIsActive())
263     Перебор — for (const TObjectPtr<UCompositeSceneCapture2DComponent>& SceneCapture : Pair.Value.Components)
265       Вызывает RenderWork.SceneCapturesUpdateQueue.Add(SceneCapture.Get())
270 Возвращает RenderWork
```

<a id="sym-125733"></a>

## ACompositeActor::ACompositeActor

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 276 · function

```
ACompositeActor::ACompositeActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 276–305

```
277 Инициализирует — : Super(ObjectInitializer) , ViewProjectionComponent{} , bIsActive{true} , bIsEnabled{true} , bEnableScreenSpaceReflections{true} , bOverridesViewUserFlags{true} , ViewUserFlags{1} , MainRenderOutput{ECompositeMainRenderOutputMode::Default} , AllowedViewModes{ECompositeAllowedViewModes::Default} , bRestrictToActiveViewport{false} , bIsModifyingAProperty{false}
289 Записывает в PrimaryActorTick.bCanEverTick значение true
290 Записывает в PrimaryActorTick.bTickEvenWhenPaused значение true
291 Записывает в PrimaryActorTick.TickGroup значение TG_PostUpdateWork
292 Записывает в PrimaryActorTick.bStartWithTickEnabled значение true
293 Записывает в bAllowTickBeforeBeginPlay значение true
295 Вызывает SetActorEnableCollision(false)
297 Записывает в RootComponent значение CreateDefaultSubobject<USceneComponent>(USceneComponent::GetDefaultSceneRootVariableName())
299 Записывает в ViewProjectionComponent значение CreateDefaultSubobject<UCompositeViewProjectionComponent>(TEXT("CameraViewProjectionComponent"))
300 Вызывает AddInstanceComponent(ViewProjectionComponent)
302 Ветка препроцессора — #if WITH_EDITOR
303   Записывает в PlatePreviewComponent значение CreateEditorOnlyDefaultSubobject<UCompositePlateTexturePreviewComponent>(TEXT("EditorPreviewComponent"))
```

<a id="sym-125734"></a>

## ACompositeActor::~ACompositeActor

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 308 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS ACompositeActor::~ACompositeActor()
```

Явное объявление · строки 308–308

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-125735"></a>

## ACompositeActor::PostLoad

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 311 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void ACompositeActor::PostLoad()
```

AST с фрагментами · строки 311–375

```
313 Вызывает Super::PostLoad()
315 Ветка препроцессора — #if WITH_EDITORONLY_DATA
320   Объявляет — const bool bHandleSceneCaptureRefactor = GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::CompositeActorSceneCaptureRefactor;
321   Объявляет — const bool bHandleDerivedSceneCaptureTypes = GetLinkerCustomVersion(FUE5ReleaseStreamObjectVersion::GUID) < FUE5ReleaseStreamObjectVersion::CompositePluginDerivedSceneCaptures;
323   Если (bHandleSceneCaptureRefactor || bHandleDerivedSceneCaptureTypes)
325     Объявляет — TArray<UActorComponent*> ActorComponents;
326     Вызывает GetComponents(ActorComponents)
328     Цикл — for (auto It = ActorComponents.CreateIterator(); It; ++It)
330       Если (USceneCaptureComponent2D* CaptureComponent = Cast<USceneCaptureComponent2D>(*It))
332         Объявляет — bool bDestroyComponent = false;
334         Если (bHandleSceneCaptureRefactor && CaptureComponent->IsA<UCompositeShadowReflectionCatcherComponent>())
336           Записывает в bDestroyComponent значение true
339         Если (bHandleDerivedSceneCaptureTypes && (CaptureComponent->GetClass() == USceneCaptureComponent2D::StaticClass()))
341           Записывает в bDestroyComponent значение true
344         Если (bDestroyComponent)
346           Вызывает RemoveInstanceComponent(CaptureComponent)
347           Вызывает CaptureComponent->UnregisterComponent()
348           Вызывает CaptureComponent->DestroyComponent()
354   Если (GetLinkerCustomVersion(FUE5MainStreamObjectVersion::GUID) < FUE5MainStreamObjectVersion::CompositeCameraReferenceRefactor)
356     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const UCameraComponent* CameraComponent = Cast<UCameraComponent>(Camera_DEPRECATED.GetComponent(Camera_DEPRECATED.OtherActor.Get()));
359     Если (IsValid(CameraComponent))
361       Записывает в CameraActor значение CameraComponent->GetOwner()
364     Вызывает Camera_DEPRECATED.OverrideComponent.Reset()
365     Вызывает Camera_DEPRECATED.OtherActor.Reset()
366     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
370 Если (VPRole.IsValid())
373   Вызывает SetIsActive(IsInVPRole())
```

<a id="sym-125736"></a>

## ACompositeActor::PreRegisterAllComponents

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 377 · function

```
void ACompositeActor::PreRegisterAllComponents()
```

AST · строки 377–385

```
379 Вызывает Super::PreRegisterAllComponents()
381 Если (UCompositeWorldSubsystem* Subsystem = UWorld::GetSubsystem<UCompositeWorldSubsystem>(GetWorld()))
383   Вызывает Subsystem->RegisterActor(this)
```

<a id="sym-125737"></a>

## ACompositeActor::PostRegisterAllComponents

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 387 · function

```
void ACompositeActor::PostRegisterAllComponents()
```

AST · строки 387–404

```
389 Объявляет — using namespace UE::Composite::Private;
391 Вызывает Super::PostRegisterAllComponents()
393 Ветка препроцессора — #if WITH_EDITOR
394   Если (IsTemplate() || bIsModifyingAProperty)
396     Завершает вызов без значения
400 Если (IsRendering())
402   Вызывает PropagateStateChange(ECompositeStateChangeType::Activate)
```

<a id="sym-125738"></a>

## ACompositeActor::UnregisterAllComponents

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 406 · function

```
void ACompositeActor::UnregisterAllComponents(bool bForReregister)
```

AST · строки 406–419

```
408 Объявляет — using namespace UE::Composite::Private;
410 Вызывает Super::UnregisterAllComponents(bForReregister)
412 Если (bForReregister || bIsModifyingAProperty)
414   Завершает вызов без значения
418 Вызывает PropagateStateChange(ECompositeStateChangeType::Release)
```

<a id="sym-125739"></a>

## ACompositeActor::PostUnregisterAllComponents

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 421 · function

```
void ACompositeActor::PostUnregisterAllComponents()
```

AST · строки 421–429

```
423 Вызывает Super::PostUnregisterAllComponents()
425 Если (UCompositeWorldSubsystem* Subsystem = UWorld::GetSubsystem<UCompositeWorldSubsystem>(GetWorld()))
427   Вызывает Subsystem->UnregisterActor(this)
```

<a id="sym-125740"></a>

## ACompositeActor::Tick

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 431 · function

```
void ACompositeActor::Tick(float DeltaTime)
```

AST · строки 431–470

```
433 Вызывает Super::Tick(DeltaTime)
435 Вызывает SCOPE_CYCLE_COUNTER(STAT_Composite_Actor_Tick)
437 Если (!IsRendering())
439   Завершает вызов без значения
444 Объявляет — const bool bThrottledTick = (GFrameCounter + GetUniqueID()) % 60 == 0;
446 Если (CameraSpawnableBinding.IsValid() && !CameraActor.IsValid() && bThrottledTick)
448   Если (AActor* ResolvedCamera = UE::Composite::TryResolveSpawnable(CameraSpawnableBinding, GetWorld()))
450     Записывает в CameraActor значение ResolvedCamera
452     Если (IsValid(ViewProjectionComponent))
454       Вызывает ViewProjectionComponent->SetCameraActor(CameraActor)
459 Если (UCompositeWorldSubsystem* Subsystem = UWorld::GetSubsystem<UCompositeWorldSubsystem>(GetWorld()))
461   Вызывает Subsystem->SetRenderWork(UE::Composite::Private::GatherFrameRenderWork(*this, SceneCapturesPerPass))
463   Объявляет — UE::CompositeCore::FBuiltInRenderPassOptions Options;
464   Если (bOverridesViewUserFlags)
466     Записывает в Options.ViewUserFlagsOverride значение ViewUserFlags
468   Вызывает Subsystem->SetBuiltInRenderPassOptions(Options)
```

<a id="sym-125741"></a>

## ACompositeActor::Destroyed

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 472 · function

```
void ACompositeActor::Destroyed()
```

AST · строки 472–484

```
474 Вызывает Super::Destroyed()
476 Перебор — for (TObjectPtr<UCompositeLayerBase>& Layer : CompositeLayers)
479   Если (Layer != nullptr)
481     Вызывает Layer->OnRemoved(this)
```

<a id="sym-125742"></a>

## ACompositeActor::PreDuplicateFromRoot

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 487 · function

```
void ACompositeActor::PreDuplicateFromRoot(FObjectDuplicationParameters & DupParams)
```

AST · строки 487–508

```
489 Вызывает Super::PreDuplicateFromRoot(DupParams)
498 Объявляет — TInlineComponentArray<USceneCaptureComponent2D*> SceneCaptureComponents(this);
499 Перебор — for (USceneCaptureComponent2D* CaptureComponent : SceneCaptureComponents)
501   Объявляет — FCompositeRenderTargetPool& Pool = FCompositeRenderTargetPool::Get();
503   Если (Pool.IsAssignedTarget(CaptureComponent->TextureTarget))
505     Вызывает Pool.ReleaseTarget(CaptureComponent->TextureTarget)
```

<a id="sym-125743"></a>

## ACompositeActor::PostDuplicate

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 510 · function

```
void ACompositeActor::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 510–521

```
512 Вызывает Super::PostDuplicate(DuplicateMode)
514 Если (DuplicateMode == EDuplicateMode::Normal)
517   Объявляет — FProperty* CompositeLayersProperty = FindFProperty<FProperty>(ACompositeActor::StaticClass(), GET_MEMBER_NAME_CHECKED(ACompositeActor, CompositeLayers));
518   Объявляет — FPropertyChangedEvent LayersChangedEvent(CompositeLayersProperty, EPropertyChangeType::ArrayAdd);
519   Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.Broadcast(this, LayersChangedEvent)
```

<a id="sym-125744"></a>

## ACompositeActor::PreEditChange

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 523 · function

```
void ACompositeActor::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 523–543

```
525 Объявляет — TOptional<TGuardValue<bool>> ModifyingPropertyGuard;
526 Если (!IsActorBeingDestroyed())
528   Если ((GEditor && GEditor->bIsSimulatingInEditor && GetWorld() != nullptr) || ReregisterComponentsWhenModified())
530     Если (PropertyAboutToChange)
532       Вызывает ModifyingPropertyGuard.Emplace(bIsModifyingAProperty, true)
537 Вызывает Super::PreEditChange(PropertyAboutToChange)
539 Если (PropertyAboutToChange && PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(ThisClass, CompositeLayers))
541   Записывает в PreEditCompositeLayers значение CompositeLayers
```

<a id="sym-125745"></a>

## ACompositeActor::PostEditChangeChainProperty

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 545 · function

```
void ACompositeActor::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

AST · строки 545–636

```
547 Объявляет — TGuardValue<bool> ModifyingPropertyGuard{ bIsModifyingAProperty, true };
549 Вызывает Super::PostEditChangeChainProperty(PropertyChangedChainEvent)
551 Объявляет — const FName PropertyName = PropertyChangedChainEvent.GetPropertyName();
553 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bIsActive))
555   Вызывает SetIsActive(bIsActive)
557 Иначе
557   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bIsEnabled))
559     Вызывает SetIsEnabled(bIsEnabled)
561   Иначе
561     Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, CompositeLayers))
564       Объявляет — bool bWasNestedContainerChanged = false;
565       Объявляет — FEditPropertyChain::TDoubleLinkedListNode* Node = PropertyChangedChainEvent.PropertyChain.GetActiveNode()->GetNextNode();
566       Цикл с условием — while (!bWasNestedContainerChanged && Node && Node->GetValue())
568         Записывает в bWasNestedContainerChanged значение Node->GetValue()->IsA<FArrayProperty>() || Node->GetValue()->IsA<FSetProperty>() || Node->GetValue()->IsA<FMapProperty>()
569         Записывает в Node значение Node->GetNextNode()
572       Если (!bWasNestedContainerChanged)
574         Объявляет — const int32 ArrayIndex = PropertyChangedChainEvent.GetArrayIndex(PropertyName.ToString());
576         Объявляет — int32 MainRenderIndex = INDEX_NONE;
578         Цикл — for (int32 Index =0; Index < CompositeLayers.Num(); ++Index)
580           Объявляет — const TObjectPtr<UCompositeLayerBase>& Layer = CompositeLayers[Index];
582           Если (!IsValid(Layer) || !Layer->GetIsEnabled())
584             Переходит к следующей итерации — continue;
587           Если (Layer->IsA(UCompositeLayerMainRender::StaticClass()))
589             Записывает в MainRenderIndex значение Index
593         Перебор — for (UCompositeLayerBase* PreEditCompositeLayer : PreEditCompositeLayers)
596           Если (PreEditCompositeLayer != nullptr)
598             Если (!CompositeLayers.Contains(PreEditCompositeLayer))
600               Вызывает PreEditCompositeLayer->OnRemoved(this)
605         Вызывает PreEditCompositeLayers.Reset()
607         Если (PropertyChangedChainEvent.PropertyChain.Num() <= 1)
609           Цикл — for (int32 Index = 0; Index < CompositeLayers.Num(); ++Index)
611             Если (UCompositeLayerPlate* PlateLayer = Cast<UCompositeLayerPlate>(CompositeLayers[Index]))
615               Вызывает PlateLayer->SetPlateMode(Index > MainRenderIndex ? ECompositePlateMode::CompositeMesh : ECompositePlateMode::Texture)
621     Иначе
621       Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, CameraActor))
625         Если (IsValid(ViewProjectionComponent))
627           Вызывает ViewProjectionComponent->SetCameraActor(CameraActor)
630         Вызывает DetectAndStoreSpawnableBinding(CameraActor.Get())
632       Иначе
632         Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, VPRole))
634           Вызывает SetVPRole(VPRole)
```

<a id="sym-125746"></a>

## ACompositeActor::PreEditUndo

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 638 · function

```
void ACompositeActor::PreEditUndo()
```

AST · строки 638–644

```
640 Вызывает Super::PreEditUndo()
642 Записывает в PreEditCompositeLayers значение CompositeLayers
643 Записывает в PreEditVPRole значение VPRole
```

<a id="sym-125747"></a>

## ACompositeActor::PostEditUndo

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 646 · function

```
void ACompositeActor::PostEditUndo()
```

AST · строки 646–687

```
648 Перебор — for (UCompositeLayerBase* PreEditCompositeLayer : PreEditCompositeLayers)
651   Если (PreEditCompositeLayer != nullptr)
653     Если (!CompositeLayers.Contains(PreEditCompositeLayer))
655       Вызывает PreEditCompositeLayer->OnRemoved(this)
660 Вызывает PreEditCompositeLayers.Reset()
664 Если (GetIsActive())
666   Если (UCompositeWorldSubsystem* Subsystem = UWorld::GetSubsystem<UCompositeWorldSubsystem>(GetWorld()))
668     Перебор — for (const TWeakObjectPtr<ACompositeActor> Actor : Subsystem->GetActors())
670       Объявляет — ACompositeActor* OtherActor = Actor.Get();
671       Если ((OtherActor != this) && IsValid(OtherActor) && OtherActor->GetIsActive())
673         Вызывает SetIsActive(false)
674         Выходит из ближайшего цикла или switch — break;
680 Если (PreEditVPRole != VPRole)
683   Вызывает SetVPRole(VPRole)
686 Вызывает Super::PostEditUndo()
```

<a id="sym-125748"></a>

## ACompositeActor::SetIsTemporarilyHiddenInEditor

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 689 · function

```
void ACompositeActor::SetIsTemporarilyHiddenInEditor(bool bIsHidden)
```

AST · строки 689–694

```
691 Вызывает Super::SetIsTemporarilyHiddenInEditor(bIsHidden)
693 Вызывает PropagateStateChange(IsRendering() ? ECompositeStateChangeType::Activate : ECompositeStateChangeType::Deactivate)
```

<a id="sym-125749"></a>

## ACompositeActor::ShouldTickIfViewportsOnly

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 696 · function

```
bool ACompositeActor::ShouldTickIfViewportsOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 696–699

```
698 Возвращает true
```

<a id="sym-125750"></a>

## ACompositeActor::GetIsActive

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 702 · function

```
bool ACompositeActor::GetIsActive() const
```

AST · строки 702–705

```
704 Возвращает bIsActive
```

<a id="sym-125751"></a>

## ACompositeActor::SetIsActive

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 707 · function

```
void ACompositeActor::SetIsActive(bool bInActive)
```

AST · строки 707–735

```
709 Записывает в bIsActive значение bInActive
712 Если (bIsActive)
714   Если (UCompositeWorldSubsystem* Subsystem = UWorld::GetSubsystem<UCompositeWorldSubsystem>(GetWorld()))
716     Перебор — for (const TWeakObjectPtr<ACompositeActor> WeakActor : Subsystem->GetActors())
718       Объявляет — ACompositeActor* Actor = WeakActor.Get();
719       Если (Actor && Actor != this)
721         Записывает в Actor->bIsActive значение false
722         Вызывает Actor->PropagateStateChange(ECompositeStateChangeType::Deactivate)
728 Вызывает PropagateStateChange(IsRendering() ? ECompositeStateChangeType::Activate : ECompositeStateChangeType::Deactivate)
731 Если (bIsActive && IsValid(ViewProjectionComponent))
733   Вызывает ViewProjectionComponent->ForceUpdate()
```

<a id="sym-125752"></a>

## ACompositeActor::GetIsEnabled

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 737 · function

```
bool ACompositeActor::GetIsEnabled() const
```

AST · строки 737–740

```
739 Возвращает bIsEnabled
```

<a id="sym-125753"></a>

## ACompositeActor::SetIsEnabled

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 742 · function

```
void ACompositeActor::SetIsEnabled(bool bInEnabled)
```

AST · строки 742–747

```
744 Записывает в bIsEnabled значение bInEnabled
746 Вызывает PropagateStateChange(IsRendering() ? ECompositeStateChangeType::Activate : ECompositeStateChangeType::Deactivate)
```

<a id="sym-125754"></a>

## ACompositeActor::GetCameraComponent

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 749 · function

```
UCameraComponent * ACompositeActor::GetCameraComponent() const
```

AST · строки 749–757

```
751 Если (CameraActor.IsValid())
753   Возвращает CameraActor->GetComponentByClass<UCameraComponent>()
756 Возвращает nullptr
```

<a id="sym-125755"></a>

## ACompositeActor::SetCameraComponent

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 759 · function

```
void ACompositeActor::SetCameraComponent(UCameraComponent * InComponent)
```

AST · строки 759–762

```
761 Вызывает SetCameraActor(InComponent ? InComponent->GetOwner() : nullptr)
```

<a id="sym-125756"></a>

## ACompositeActor::GetCameraActor

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 764 · function

```
const TSoftObjectPtr<AActor> & ACompositeActor::GetCameraActor() const
```

Границы Ctags · строки 764–767

```
766 Возвращает CameraActor
```

<a id="sym-125757"></a>

## ACompositeActor::SetCameraActor

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 769 · function

```
void ACompositeActor::SetCameraActor(const TSoftObjectPtr<AActor> & InActor)
```

AST · строки 769–793

```
772 Если (CameraActor.ToSoftObjectPath() == InActor.ToSoftObjectPath())
774   Завершает вызов без значения
777 Записывает в CameraActor значение InActor
779 Если (IsValid(ViewProjectionComponent))
781   Вызывает ViewProjectionComponent->SetCameraActor(InActor)
784 Если (AActor* Actor = CameraActor.Get())
786   Вызывает DetectAndStoreSpawnableBinding(Actor)
```

<a id="sym-125758"></a>

## ACompositeActor::ClearCameraActor

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 795 · function

```
void ACompositeActor::ClearCameraActor()
```

AST · строки 795–808

```
797 Ветка препроцессора — #if WITH_EDITOR
798   Вызывает Modify()
800 Вызывает CameraActor.Reset()
802 Если (IsValid(ViewProjectionComponent))
804   Вызывает ViewProjectionComponent->SetCameraActor(nullptr)
807 Вызывает DetectAndStoreSpawnableBinding(nullptr)
```

<a id="sym-125759"></a>

## ACompositeActor::GetCompositeLayers

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 810 · function

```
TArray<UCompositeLayerBase * > ACompositeActor::GetCompositeLayers()
```

AST · строки 810–813

```
812 Возвращает CompositeLayers
```

<a id="sym-125760"></a>

## ACompositeActor::GetCompositeLayers

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 815 · function

```
const TArray<TObjectPtr<UCompositeLayerBase>> & ACompositeActor::GetCompositeLayers() const
```

Границы Ctags · строки 815–818

```
817 Возвращает CompositeLayers
```

<a id="sym-125761"></a>

## ACompositeActor::SetCompositeLayers

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 820 · function

```
void ACompositeActor::SetCompositeLayers(TArray<UCompositeLayerBase * > InLayers)
```

AST · строки 820–834

```
822 Перебор — for (UCompositeLayerBase* PreviousLayer : CompositeLayers)
824   Если (PreviousLayer != nullptr)
826     Если (!InLayers.Contains(PreviousLayer))
828       Вызывает PreviousLayer->OnRemoved(this)
833 Записывает в CompositeLayers значение MoveTemp(InLayers)
```

<a id="sym-125762"></a>

## ACompositeActor::ShowPlatePreview

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 837 · function

```
bool ACompositeActor::ShowPlatePreview(TObjectPtr<class UCompositePassColorKeyer> InRequestingKeyer)
```

Возвращает результат PlatePreviewComponent->ShowPreview с аргументами InRequestingKeyer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 837–840

```
839 Возвращает PlatePreviewComponent->ShowPreview(InRequestingKeyer)
```

<a id="sym-125763"></a>

## ACompositeActor::HidePlatePreview

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 842 · function

```
void ACompositeActor::HidePlatePreview()
```

Передаёт управление PlatePreviewComponent->HidePreview без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 842–845

```
844 Вызывает PlatePreviewComponent->HidePreview()
```

<a id="sym-125764"></a>

## ACompositeActor::IsPlatePreviewActive

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 847 · function

```
bool ACompositeActor::IsPlatePreviewActive() const
```

Возвращает результат PlatePreviewComponent->IsPreviewActive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 847–850

```
849 Возвращает PlatePreviewComponent->IsPreviewActive()
```

<a id="sym-125765"></a>

## ACompositeActor::DetectAndStoreSpawnableBinding

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 853 · function

```
void ACompositeActor::DetectAndStoreSpawnableBinding(AActor * InActor)
```

AST · строки 853–856

```
855 Записывает в CameraSpawnableBinding значение UE::Composite::DetectSpawnableBinding(InActor, GetWorld())
```

<a id="sym-125766"></a>

## ACompositeActor::GetVPRole

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 858 · function

```
FGameplayTag ACompositeActor::GetVPRole() const
```

AST · строки 858–861

```
860 Возвращает VPRole
```

<a id="sym-125767"></a>

## ACompositeActor::SetVPRole

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 863 · function

```
void ACompositeActor::SetVPRole(FGameplayTag Value)
```

AST · строки 863–868

```
865 Записывает в VPRole значение Value
867 Вызывает SetIsActive(IsInVPRole())
```

<a id="sym-125768"></a>

## ACompositeActor::FindOrCreateSceneCapture

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 871 · function

```
UCompositeSceneCapture2DComponent * ACompositeActor::FindOrCreateSceneCapture(const UCompositePassBase * InPass,int32 InIndex,FName InBaseName)
```

AST · строки 871–914

```
873 Если (!ensureMsgf(InPass, TEXT("Expected non-null composite pass.")))
875   Возвращает nullptr
878 Если (!ensure(InIndex >= 0))
880   Возвращает nullptr
883 Если (!SceneCapturesPerPass.Contains(InPass))
885   Вызывает SceneCapturesPerPass.Add(InPass, FSceneCaptureComponentArray{})
888 Объявляет — TArray<TObjectPtr<UCompositeSceneCapture2DComponent>>& SceneCaptures = SceneCapturesPerPass[InPass].Components;
890 Если (SceneCaptures.IsValidIndex(InIndex) && IsValid(SceneCaptures[InIndex]))
892   Возвращает SceneCaptures[InIndex]
895 Объявляет — const FName UniqueName = MakeUniqueObjectName(this, UCompositeSceneCapture2DComponent::StaticClass(), InBaseName);
896 Объявляет — UCompositeSceneCapture2DComponent* Component = NewObject<UCompositeSceneCapture2DComponent>(this, UniqueName, RF_Transactional);
897 Вызывает Component->SetupAttachment(RootComponent)
898 Вызывает Component->RegisterComponent()
899 Вызывает Component->ComponentTags.Add(UE::Composite::DefaultCompositeTag)
900 Вызывает AddInstanceComponent(Component)
902 Объявляет — const int32 MinSize = InIndex + 1;
903 Если (SceneCaptures.Num() < MinSize)
905   Вызывает SceneCaptures.SetNumZeroed(MinSize)
907 Записывает в SceneCaptures[InIndex] значение Component
909 Ветка препроцессора — #if WITH_EDITOR
910   Вызывает FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor").BroadcastComponentsEdited()
913 Возвращает Component
```

<a id="sym-125769"></a>

## ACompositeActor::FindOrCreateSceneCapture

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 917 · function

```
UCompositeShadowReflectionCatcherComponent * ACompositeActor::FindOrCreateSceneCapture(const UCompositePassBase * InPass,int32 InIndex,FName InBaseName)
```

AST · строки 917–960

```
919 Если (!ensureMsgf(InPass, TEXT("Expected non-null composite pass.")))
921   Возвращает nullptr
924 Если (!ensure(InIndex >= 0))
926   Возвращает nullptr
929 Если (!SceneCapturesPerPass.Contains(InPass))
931   Вызывает SceneCapturesPerPass.Add(InPass, {})
934 Объявляет — TArray<TObjectPtr<UCompositeSceneCapture2DComponent>>& SceneCaptureArray = SceneCapturesPerPass[InPass].Components;
936 Если (SceneCaptureArray.IsValidIndex(InIndex) && IsValid(SceneCaptureArray[InIndex]))
938   Возвращает Cast<UCompositeShadowReflectionCatcherComponent>(SceneCaptureArray[InIndex])
941 Объявляет — const FName UniqueName = MakeUniqueObjectName(this, UCompositeShadowReflectionCatcherComponent::StaticClass(), InBaseName);
942 Объявляет — UCompositeShadowReflectionCatcherComponent* Component = NewObject<UCompositeShadowReflectionCatcherComponent>(this, UniqueName, RF_Transactional);
943 Вызывает Component->SetupAttachment(RootComponent)
944 Вызывает Component->RegisterComponent()
945 Вызывает Component->ComponentTags.Add(UE::Composite::DefaultCompositeTag)
946 Вызывает AddInstanceComponent(Component)
948 Объявляет — const int32 MinSize = InIndex + 1;
949 Если (SceneCaptureArray.Num() < MinSize)
951   Вызывает SceneCaptureArray.SetNumZeroed(MinSize)
953 Записывает в SceneCaptureArray[InIndex] значение Component
955 Ветка препроцессора — #if WITH_EDITOR
956   Вызывает FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor").BroadcastComponentsEdited()
959 Возвращает Component
```

<a id="sym-125770"></a>

## ACompositeActor::DestroySceneCaptures

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 962 · function

```
void ACompositeActor::DestroySceneCaptures(const UCompositePassBase * InPass)
```

AST · строки 962–996

```
964 Если (!ensureMsgf(InPass, TEXT("Expected non-null composite pass.")))
966   Завершает вызов без значения
969 Объявляет — bool bComponentRemoved = false;
971 Объявляет — FSceneCaptureComponentArray RemovedArray;
972 Если (SceneCapturesPerPass.RemoveAndCopyValue(InPass, RemovedArray))
974   Перебор — for (TObjectPtr<UCompositeSceneCapture2DComponent>& RemovedComponent : RemovedArray.Components)
976     Если (IsValid(RemovedComponent))
978       Вызывает RemoveInstanceComponent(RemovedComponent)
979       Вызывает RemovedComponent->UnregisterComponent()
980       Вызывает RemovedComponent->DestroyComponent()
982       Записывает в bComponentRemoved значение true
987 Ветка препроцессора — #if WITH_EDITOR
988   Если (bComponentRemoved)
990     Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
992       Вызывает LevelEditorModule->BroadcastComponentsEdited()
```

<a id="sym-125771"></a>

## ACompositeActor::IsRendering

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 998 · function

```
bool ACompositeActor::IsRendering() const
```

AST · строки 998–1016

```
1001 Объявляет — const UWorld* World = GetWorld();
1002 Если (IsValid(World) && World->IsGameWorld() && IsHidden())
1004   Возвращает false
1008 Ветка препроцессора — #if WITH_EDITOR
1009   Если (IsTemporarilyHiddenInEditor())
1011     Возвращает false
1015 Возвращает GetIsEnabled() && GetIsActive()
```

<a id="sym-125772"></a>

## ACompositeActor::IsInVPRole

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 1018 · function

```
bool ACompositeActor::IsInVPRole() const
```

AST · строки 1018–1025

```
1022 Объявляет — UVirtualProductionRolesSubsystem* VPRolesSubsystem = GEngine->GetEngineSubsystem<UVirtualProductionRolesSubsystem>();
1024 Возвращает !VPRole.IsValid() || (VPRolesSubsystem && VPRolesSubsystem->HasActiveRole(VPRole))
```

<a id="sym-125773"></a>

## ACompositeActor::PropagateStateChange

Plugins/Compositing/Composite/Source/Composite/Private/CompositeActor.cpp, строка 1027 · function

```
void ACompositeActor::PropagateStateChange(ECompositeStateChangeType ChangeType)
```

AST · строки 1027–1046

```
1029 Перебор — for (TObjectPtr<UCompositeLayerBase>& Layer : CompositeLayers)
1031   Если (IsValid(Layer))
1033     Вызывает Layer->OnRenderingStateChange(ChangeType)
1038 Если (ChangeType != ECompositeStateChangeType::Activate)
1040   Если (UCompositeWorldSubsystem* Subsystem = UWorld::GetSubsystem<UCompositeWorldSubsystem>(GetWorld()))
1042     Вызывает Subsystem->ResetRenderWork()
1043     Вызывает Subsystem->ResetBuiltInRenderPassOptions()
```

<a id="sym-125774"></a>

## UCompositeAssetUserData::PostEditChangeOwner

Plugins/Compositing/Composite/Source/Composite/Private/CompositeAssetUserData.cpp, строка 9 · function

```
void UCompositeAssetUserData::PostEditChangeOwner(const FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 9–15

```
11 Если (UPrimitiveComponent* Outer = GetTypedOuter<UPrimitiveComponent>())
13   Вызывает OnPostEditChangeOwner.ExecuteIfBound(*Outer)
```

<a id="sym-125775"></a>

## FCompositeCVarOverrideManager::Get

Plugins/Compositing/Composite/Source/Composite/Private/CompositeCVarOverrideManager.cpp, строка 18 · function

```
FCompositeCVarOverrideManager & FCompositeCVarOverrideManager::Get()
```

Границы Ctags · строки 18–23

```
20 Объявляет — static FCompositeCVarOverrideManager Instance;
22 Возвращает Instance
```

<a id="sym-125776"></a>

## FCompositeCVarOverrideManager::Override

Plugins/Compositing/Composite/Source/Composite/Private/CompositeCVarOverrideManager.cpp, строка 26 · function

```
void FCompositeCVarOverrideManager::Override(const TCHAR * CVarName,T NewValue)
```

AST · строки 26–53

```
28 Если (!GCompositeAllowCVarOverrides)
30   Завершает вызов без значения
33 Объявляет — IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(CVarName);
35 Если (!CVar)
37   Вызывает UE_LOGF(LogComposite, Warning, "Could not find CVar '%ls'", CVarName)
38   Завершает вызов без значения
41 Если (!OverrideCache.Contains(CVarName))
43   Объявляет — FCachedCVarData Data;
44   Записывает в Data.CVarPtr значение CVar
45   Записывает в Data.OriginalValue значение CVar->GetString()
47   Вызывает OverrideCache.Add(CVarName, Data)
50 Вызывает CVar->Set(NewValue, ECVF_SetByCode)
52 Вызывает UE_LOGF(LogComposite, Display, "Applying '%ls=%ls' override.", CVarName, *CVar->GetString())
```

<a id="sym-125777"></a>

## FCompositeCVarOverrideManager::Override

Plugins/Compositing/Composite/Source/Composite/Private/CompositeCVarOverrideManager.cpp, строка 55 · prototype

```
void FCompositeCVarOverrideManager::Override(const TCHAR * CVarName,float NewValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-125778"></a>

## FCompositeCVarOverrideManager::Override

Plugins/Compositing/Composite/Source/Composite/Private/CompositeCVarOverrideManager.cpp, строка 56 · prototype

```
void FCompositeCVarOverrideManager::Override(const TCHAR * CVarName,int32 NewValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-125779"></a>

## FCompositeCVarOverrideManager::Override

Plugins/Compositing/Composite/Source/Composite/Private/CompositeCVarOverrideManager.cpp, строка 57 · prototype

```
void FCompositeCVarOverrideManager::Override(const TCHAR * CVarName,bool NewValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-125780"></a>

## FCompositeCVarOverrideManager::Restore

Plugins/Compositing/Composite/Source/Composite/Private/CompositeCVarOverrideManager.cpp, строка 59 · function

```
void FCompositeCVarOverrideManager::Restore(const TCHAR * CVarName)
```

AST · строки 59–71

```
61 Объявляет — FCachedCVarData Data;
62 Если (OverrideCache.RemoveAndCopyValue(CVarName, Data))
64   Если (Data.CVarPtr)
66     Вызывает Data.CVarPtr->Set(*Data.OriginalValue, ECVF_SetByCode)
68     Вызывает UE_LOGF(LogComposite, Display, "Restored '%ls=%ls'", CVarName, *Data.CVarPtr->GetString())
```

<a id="sym-125781"></a>

## FCompositeCVarOverrideManager::RestoreAll

Plugins/Compositing/Composite/Source/Composite/Private/CompositeCVarOverrideManager.cpp, строка 73 · function

```
void FCompositeCVarOverrideManager::RestoreAll()
```

AST · строки 73–85

```
75 Цикл — for (auto It = OverrideCache.CreateIterator(); It; ++It)
77   Объявляет — FCachedCVarData& Data = It.Value();
78   Если (Data.CVarPtr)
80     Вызывает Data.CVarPtr->Set(*Data.OriginalValue, ECVF_SetByCode)
84 Вызывает OverrideCache.Empty()
```

<a id="sym-125782"></a>

## FCompositeCVarOverrideManager::PrintActiveOverrides

Plugins/Compositing/Composite/Source/Composite/Private/CompositeCVarOverrideManager.cpp, строка 87 · function

```
void FCompositeCVarOverrideManager::PrintActiveOverrides()
```

AST · строки 87–116

```
89 Если (OverrideCache.IsEmpty())
91   Вызывает UE_LOGF(LogComposite, Display, "No active overrides.")
92   Завершает вызов без значения
95 Вызывает UE_LOGF(LogComposite, Display, "=== Active Overrides (%d) ===", OverrideCache.Num())
97 Цикл — for (auto It = OverrideCache.CreateConstIterator(); It; ++It)
99   Объявляет — const FString& CVarName = It.Key();
100   Объявляет — const FCachedCVarData& Data = It.Value();
102   Объявляет — FString CurrentValue = TEXT("INVALID");
103   Если (Data.CVarPtr)
106     Записывает в CurrentValue значение Data.CVarPtr->GetString()
109   Вызывает UE_LOGF(LogComposite, Log, "  %ls : Original[%ls] -> Current[%ls]", *CVarName, *Data.OriginalValue, *CurrentValue)
115 Вызывает UE_LOGF(LogComposite, Display, "==================================================")
```

<a id="sym-125783"></a>

## FCompositeCVarOverrideManager::Get

Plugins/Compositing/Composite/Source/Composite/Private/CompositeCVarOverrideManager.h, строка 16 · prototype

```
FCompositeCVarOverrideManager & FCompositeCVarOverrideManager::Get()
```

[Разбор связанной реализации](symbols-0126.md#sym-125775)

Комментарий исходника

```
Singleton getter.
```

<a id="sym-125784"></a>

## FCompositeCVarOverrideManager::FCompositeCVarOverrideManager

Plugins/Compositing/Composite/Source/Composite/Private/CompositeCVarOverrideManager.h, строка 18 · prototype

```
FCompositeCVarOverrideManager::FCompositeCVarOverrideManager(const FCompositeCVarOverrideManager &)
```

Явное объявление · строки 18–18

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-125785"></a>

## FCompositeCVarOverrideManager::operator =

Plugins/Compositing/Composite/Source/Composite/Private/CompositeCVarOverrideManager.h, строка 19 · prototype

```
FCompositeCVarOverrideManager & FCompositeCVarOverrideManager::operator =(const FCompositeCVarOverrideManager &)
```

Явное объявление · строки 19–19

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-125786"></a>

## FCompositeCVarOverrideManager::Override

Plugins/Compositing/Composite/Source/Composite/Private/CompositeCVarOverrideManager.h, строка 23 · prototype

```
void FCompositeCVarOverrideManager::Override(const TCHAR * CVarName,T NewValue)
```

[Разбор связанной реализации](symbols-0126.md#sym-125776)

Комментарий исходника

```
Overrides a console variable with a new value.
```

<a id="sym-125787"></a>

## FCompositeCVarOverrideManager::Restore

Plugins/Compositing/Composite/Source/Composite/Private/CompositeCVarOverrideManager.h, строка 26 · prototype

```
void FCompositeCVarOverrideManager::Restore(const TCHAR * CVarName)
```

[Разбор связанной реализации](symbols-0126.md#sym-125780)

Комментарий исходника

```
Restore a specific console variable to its original cached value.
```

<a id="sym-125788"></a>

## FCompositeCVarOverrideManager::RestoreAll

Plugins/Compositing/Composite/Source/Composite/Private/CompositeCVarOverrideManager.h, строка 29 · prototype

```
void FCompositeCVarOverrideManager::RestoreAll()
```

[Разбор связанной реализации](symbols-0126.md#sym-125781)

Комментарий исходника

```
Restore all overrides to their original values.
```

<a id="sym-125789"></a>

## FCompositeCVarOverrideManager::PrintActiveOverrides

Plugins/Compositing/Composite/Source/Composite/Private/CompositeCVarOverrideManager.h, строка 32 · prototype

```
void FCompositeCVarOverrideManager::PrintActiveOverrides()
```

[Разбор связанной реализации](symbols-0126.md#sym-125782)

Комментарий исходника

```
Debug function to print all active overrides.
```

<a id="sym-125790"></a>

## FCompositeCVarOverrideManager::FCompositeCVarOverrideManager

Plugins/Compositing/Composite/Source/Composite/Private/CompositeCVarOverrideManager.h, строка 35 · prototype

```
FCompositeCVarOverrideManager::FCompositeCVarOverrideManager()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-125791"></a>

## FCompositeCVarOverrideManager::~FCompositeCVarOverrideManager

Plugins/Compositing/Composite/Source/Composite/Private/CompositeCVarOverrideManager.h, строка 36 · prototype

```
FCompositeCVarOverrideManager::~FCompositeCVarOverrideManager()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-125792"></a>

## ACompositeDepthMeshActor::ACompositeDepthMeshActor

Plugins/Compositing/Composite/Source/Composite/Private/CompositeDepthMeshActor.cpp, строка 7 · function

```
ACompositeDepthMeshActor::ACompositeDepthMeshActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–12

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в CompositeDepthMeshComponent значение CreateDefaultSubobject<UCompositeDepthMeshComponent>(TEXT("DefaultCompositeMeshComponent"))
11 Вызывает SetRootComponent(CompositeDepthMeshComponent)
```

<a id="sym-125793"></a>

## ACompositeDepthMeshActor::~ACompositeDepthMeshActor

Plugins/Compositing/Composite/Source/Composite/Private/CompositeDepthMeshActor.cpp, строка 14 · prototype

```
ACompositeDepthMeshActor::~ACompositeDepthMeshActor()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-125794"></a>

## ACompositeMeshActor::ACompositeMeshActor

Plugins/Compositing/Composite/Source/Composite/Private/CompositeMeshActor.cpp, строка 7 · function

```
ACompositeMeshActor::ACompositeMeshActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–12

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в CompositeMeshComponent значение CreateDefaultSubobject<UCompositeMeshComponent>(TEXT("DefaultCompositeMeshComponent"))
11 Вызывает SetRootComponent(CompositeMeshComponent)
```

<a id="sym-125795"></a>

## ACompositeMeshActor::~ACompositeMeshActor

Plugins/Compositing/Composite/Source/Composite/Private/CompositeMeshActor.cpp, строка 14 · prototype

```
ACompositeMeshActor::~ACompositeMeshActor()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-125796"></a>

## DEFINE_LOG_CATEGORY

Plugins/Compositing/Composite/Source/Composite/Private/CompositeModule.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogComposite)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-125797"></a>

## FCompositeModule::StartupModule

Plugins/Compositing/Composite/Source/Composite/Private/CompositeModule.cpp, строка 15 · function

```
void FCompositeModule::StartupModule()
```

AST · строки 15–21

```
17 Вызывает AddShaderSourceDirectoryMapping(TEXT("/Plugin/Composite"), FPaths::Combine(IPluginManager::Get().FindPlugin(TEXT("Composite"))->GetBaseDir(), TEXT("Shaders")))
19 Вызывает FCoreDelegates::OnEnginePreExit.AddRaw(this, &FCompositeModule::OnEnginePreExit)
20 Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.AddRaw(this, &FCompositeModule::OnAllModuleLoadingPhasesComplete)
```

<a id="sym-125798"></a>

## FCompositeModule::ShutdownModule

Plugins/Compositing/Composite/Source/Composite/Private/CompositeModule.cpp, строка 23 · function

```
void FCompositeModule::ShutdownModule()
```

AST · строки 23–27

```
25 Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.RemoveAll(this)
26 Вызывает FCoreDelegates::OnEnginePreExit.RemoveAll(this)
```

<a id="sym-125799"></a>

## FCompositeModule::OnAllModuleLoadingPhasesComplete

Plugins/Compositing/Composite/Source/Composite/Private/CompositeModule.cpp, строка 29 · function

```
void FCompositeModule::OnAllModuleLoadingPhasesComplete()
```

AST · строки 29–52

```
32 Объявляет — UConcertSyncConfig* SyncConfig = UConcertSyncConfig::Get();
33 Если (SyncConfig)
35   Объявляет — TArray<FSoftClassPath> IncludedPaths;
36   Вызывает IncludedPaths.Reserve(3)
38   Вызывает IncludedPaths.Add(FSoftClassPath(TEXT("/Script/Composite.CompositeAssetUserData")))
39   Вызывает IncludedPaths.Add(FSoftClassPath(TEXT("/Script/Composite.CompositePassBase")))
40   Вызывает IncludedPaths.Add(FSoftClassPath(TEXT("/Script/Composite.CompositeLayerBase")))
42   Объявляет — const FSoftClassPath OuterClassPath = FSoftClassPath(TEXT("/Script/Engine.World"));
44   Перебор — for (const FSoftClassPath& IncludedPath : IncludedPaths)
46     Объявляет — FTransactionClassFilter Filter;
47     Записывает в Filter.ObjectOuterClass значение OuterClassPath
48     Вызывает Filter.ObjectClasses.Add(IncludedPath)
49     Вызывает SyncConfig->IncludeObjectClassFilters.Add(Filter)
```

<a id="sym-125800"></a>

## FCompositeModule::OnEnginePreExit

Plugins/Compositing/Composite/Source/Composite/Private/CompositeModule.cpp, строка 54 · function

```
void FCompositeModule::OnEnginePreExit()
```

AST · строки 54–57

```
56 Вызывает FCompositeRenderTargetPool::Get().Empty()
```

<a id="sym-125801"></a>

## UE::Composite::Private::Release

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.cpp, строка 26 · function

```
void UE::Composite::Private::Release(TObjectPtr<UTextureRenderTarget2D> & InTarget)
```

AST · строки 26–35

```
28 Если (IsValid(InTarget))
30   Вызывает InTarget->ReleaseResource()
31   Вызывает InTarget->RemoveFromRoot()
32   Вызывает InTarget->MarkAsGarbage()
34 Записывает в InTarget значение nullptr
```

<a id="sym-125802"></a>

## FCompositeRenderTargetPool::Get

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.cpp, строка 40 · function

```
FCompositeRenderTargetPool & FCompositeRenderTargetPool::Get()
```

Границы Ctags · строки 40–45

```
42 Объявляет — static TUniquePtr<FCompositeRenderTargetPool> PoolInstance = MakeUnique<FCompositeRenderTargetPool>();
44 Возвращает *PoolInstance
```

<a id="sym-125803"></a>

## FCompositeRenderTargetPool::AcquireTarget

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.cpp, строка 47 · function

```
TObjectPtr<UTextureRenderTarget2D> FCompositeRenderTargetPool::AcquireTarget(const UObject * InAssignee,const FIntPoint & InSize,ETextureRenderTargetFormat InFormat)
```

AST · строки 47–91

```
49 Объявляет — TObjectPtr<UTextureRenderTarget2D> RenderTarget = nullptr;
51 Объявляет — FRenderTargetDesc Desc;
52 Записывает в Desc.Size значение InSize
53 Записывает в Desc.Format значение InFormat
54 Если (TArray<FPooledRenderTarget>* MatchedTargetsPtr = PooledTargets.Find(Desc))
56   Объявляет — TArray<FPooledRenderTarget>& MatchedTargets = *MatchedTargetsPtr;
58   Если (MatchedTargets.Num() > 0)
60     Записывает в RenderTarget значение MatchedTargets.Pop().Texture
62     Вызывает UE_LOGFMT(LogComposite, VeryVerbose, "Acquiring pooled render target: {Name}", RenderTarget->GetFName())
65   Если (MatchedTargets.IsEmpty())
67     Вызывает PooledTargets.Remove(Desc)
71 Если (!IsValid(RenderTarget))
73   Объявляет — const FName RTName = MakeUniqueObjectName(GetTransientPackage(), UTextureRenderTarget2D::StaticClass(), TEXT("CompositePooledRT"));
74   Записывает в RenderTarget значение NewObject<UTextureRenderTarget2D>(GetTransientPackage(), RTName, RF_Transient)
75   Записывает в RenderTarget->SizeX значение InSize.X
76   Записывает в RenderTarget->SizeY значение InSize.Y
77   Записывает в RenderTarget->RenderTargetFormat значение InFormat
78   Записывает в RenderTarget->bForceLinearGamma значение true
79   Записывает в RenderTarget->bSupportsUAV значение true
80   Записывает в RenderTarget->AddressX значение TA_Clamp
81   Записывает в RenderTarget->AddressY значение TA_Clamp
83   Вызывает RenderTarget->UpdateResource()
85   Вызывает UE_LOGFMT(LogComposite, VeryVerbose, "Creating render target: {Name}", RenderTarget->GetFName())
88 Вызывает AssignedTargets.Add(RenderTarget, InAssignee)
90 Возвращает RenderTarget
```

<a id="sym-125804"></a>

## FCompositeRenderTargetPool::ConditionalAcquireTarget

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.cpp, строка 93 · function

```
bool FCompositeRenderTargetPool::ConditionalAcquireTarget(const UObject * InAssignee,TObjectPtr<UTextureRenderTarget2D> & InOutTarget,const FIntPoint & InSize,ETextureRenderTargetFormat InFormat)
```

AST · строки 93–117

```
95 Если (InSize.X <= 0 || InSize.Y <= 0)
97   Вызывает UE_LOGFMT(LogComposite, Verbose, "Requested render target size of {0}x{1} is invalid.", InSize.X, InSize.Y)
98   Возвращает false
101 Если (IsValid(InOutTarget) && InOutTarget->SizeX == InSize.X && InOutTarget->SizeY == InSize.Y && InOutTarget->RenderTargetFormat == InFormat)
107   Возвращает false
111 Вызывает ReleaseTarget(InOutTarget)
114 Записывает в InOutTarget значение AcquireTarget(InAssignee, InSize, InFormat)
116 Возвращает true
```

<a id="sym-125805"></a>

## FCompositeRenderTargetPool::IsAssignedTarget

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.cpp, строка 119 · function

```
bool FCompositeRenderTargetPool::IsAssignedTarget(const TObjectPtr<UTextureRenderTarget2D> & InTarget) const
```

Возвращает результат AssignedTargets.Contains с аргументами InTarget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает AssignedTargets.Contains(InTarget)
```

<a id="sym-125806"></a>

## FCompositeRenderTargetPool::ReleaseTarget

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.cpp, строка 124 · function

```
void FCompositeRenderTargetPool::ReleaseTarget(TObjectPtr<UTextureRenderTarget2D> & InTarget)
```

AST · строки 124–144

```
126 Если (!IsValid(InTarget))
128   Завершает вызов без значения
131 Вызывает UE_LOGFMT(LogComposite, VeryVerbose, "Releasing render target: {Name}", InTarget->GetFName())
133 Если (AssignedTargets.Remove(InTarget) > 0)
135   Объявляет — const FRenderTargetDesc Desc{ FIntPoint(InTarget->SizeX, InTarget->SizeY), InTarget->RenderTargetFormat };
136   Вызывает PooledTargets.FindOrAdd(Desc).Push(InTarget)
138   Записывает в InTarget значение nullptr
140 Иначе
142   Вызывает UE_LOGF(LogComposite, Warning, "Attempting to release a render target that doesn't belong to this pool.")
```

<a id="sym-125807"></a>

## FCompositeRenderTargetPool::ReleaseAssigneeTargets

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.cpp, строка 146 · function

```
void FCompositeRenderTargetPool::ReleaseAssigneeTargets(UObject * InAssignee)
```

AST · строки 146–164

```
148 Если (!IsValid(InAssignee))
150   Завершает вызов без значения
153 Цикл — for (auto TargetIt = AssignedTargets.CreateIterator(); TargetIt; ++TargetIt)
155   Если (InAssignee == TargetIt->Value)
157     Объявляет — const TObjectPtr<UTextureRenderTarget2D>& RenderTarget = TargetIt->Key;
158     Объявляет — const FRenderTargetDesc Desc{ FIntPoint(RenderTarget->SizeX, RenderTarget->SizeY), RenderTarget->RenderTargetFormat };
159     Вызывает PooledTargets.FindOrAdd(Desc).Push(RenderTarget)
161     Вызывает TargetIt.RemoveCurrent()
```

<a id="sym-125808"></a>

## FCompositeRenderTargetPool::EmptyPool

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.cpp, строка 166 · function

```
void FCompositeRenderTargetPool::EmptyPool(bool bInForceCollectGarbage)
```

AST · строки 166–186

```
168 Вызывает UE_LOGF(LogComposite, VeryVerbose, "Empty pool.")
170 Цикл — for (auto DescIt = PooledTargets.CreateIterator(); DescIt; ++DescIt)
172   Цикл — for (auto TargetIt = DescIt->Value.CreateIterator(); TargetIt; ++TargetIt)
174     Вызывает UE::Composite::Private::Release(TargetIt->Texture)
176     Вызывает TargetIt.RemoveCurrent()
180 Вызывает PooledTargets.Empty()
182 Если (bInForceCollectGarbage)
184   Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
```

<a id="sym-125809"></a>

## FCompositeRenderTargetPool::Empty

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.cpp, строка 188 · function

```
void FCompositeRenderTargetPool::Empty()
```

AST · строки 188–203

```
190 Объявляет — constexpr bool bForceCollectGarbage = false;
191 Вызывает EmptyPool(bForceCollectGarbage)
193 Вызывает UE_LOGF(LogComposite, VeryVerbose, "Empty assigned render target.")
195 Цикл — for (auto TargetIt = AssignedTargets.CreateIterator(); TargetIt; ++TargetIt)
197   Вызывает UE::Composite::Private::Release(TargetIt->Key)
200 Вызывает AssignedTargets.Empty()
202 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
```

<a id="sym-125810"></a>

## FCompositeRenderTargetPool::Num

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.cpp, строка 205 · function

```
int32 FCompositeRenderTargetPool::Num() const
```

AST · строки 205–208

```
207 Возвращает PooledTargets.Num() + AssignedTargets.Num()
```

<a id="sym-125811"></a>

## FCompositeRenderTargetPool::AddReferencedObjects

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.cpp, строка 210 · function

```
void FCompositeRenderTargetPool::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 210–224

```
212 Цикл — for (auto DescIt = PooledTargets.CreateIterator(); DescIt; ++DescIt)
214   Перебор — for (FPooledRenderTarget& PooledTarget : DescIt->Value)
216     Вызывает Collector.AddReferencedObject(PooledTarget.Texture)
220 Цикл — for (auto TargetIt = AssignedTargets.CreateIterator(); TargetIt; ++TargetIt)
222   Вызывает Collector.AddReferencedObject(TargetIt->Key)
```

<a id="sym-125812"></a>

## FCompositeRenderTargetPool::GetReferencerName

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.cpp, строка 226 · function

```
FString FCompositeRenderTargetPool::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FCompositeRenderTargetPool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает TEXT("FCompositeRenderTargetPool")
```

<a id="sym-125813"></a>

## FCompositeRenderTargetPool::Tick

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.cpp, строка 232 · function

```
void FCompositeRenderTargetPool::Tick(float)
```

AST · строки 232–290

```
234 Объявляет — const int32 FramesUntilFlush = CVarCompositePoolFramesUntilFlush.GetValueOnGameThread();
239 Если (FramesUntilFlush > 0)
241   Объявляет — bool bHasRemovedTarget = false;
243   Цикл — for (auto DescIt = PooledTargets.CreateIterator(); DescIt; ++DescIt)
245     Цикл — for (auto TargetIt = DescIt->Value.CreateIterator(); TargetIt; ++TargetIt)
247       Если (TargetIt->StaleFrameCount >= FramesUntilFlush)
249         Объявляет — TObjectPtr<UTextureRenderTarget2D>& Target = TargetIt->Texture;
250         Вызывает UE_LOGFMT(LogComposite, Verbose, "Releasing stale pooled render target {Name}", Target->GetFName())
252         Вызывает UE::Composite::Private::Release(Target)
254         Вызывает TargetIt.RemoveCurrent()
256         Записывает в bHasRemovedTarget значение true
260     Если (DescIt->Value.IsEmpty())
262       Вызывает DescIt.RemoveCurrent()
266   Если (bHasRemovedTarget)
268     Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
272 Цикл — for (auto DescIt = PooledTargets.CreateIterator(); DescIt; ++DescIt)
274   Перебор — for (FPooledRenderTarget& PooledTarget : DescIt->Value)
276     Операция — ++PooledTarget.StaleFrameCount
280 Цикл — for (auto TargetIt = AssignedTargets.CreateIterator(); TargetIt; ++TargetIt)
282   Объявляет — const TWeakObjectPtr<const UObject>& Assignee = TargetIt->Value;
283   Если (!Assignee.IsValid())
285     Вызывает TargetIt.RemoveCurrent()
287     Вызывает UE_LOGF(LogComposite, Display, "Releasing assigned render target with invalid assignee object - possible leak?")
```

<a id="sym-125814"></a>

## FCompositeRenderTargetPool::IsTickable

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.cpp, строка 293 · function

```
bool FCompositeRenderTargetPool::IsTickable() const
```

AST · строки 293–296

```
295 Возвращает Num() > 0
```

<a id="sym-125815"></a>

## FCompositeRenderTargetPool::GetStatId

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.cpp, строка 299 · function

```
TStatId FCompositeRenderTargetPool::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FCompositeRenderTargetPool, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 299–302

```
301 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FCompositeRenderTargetPool, STATGROUP_Tickables)
```

<a id="sym-125816"></a>

## FCompositeRenderTargetPool::Get

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.h, строка 33 · prototype

```
FCompositeRenderTargetPool & FCompositeRenderTargetPool::Get()
```

[Разбор связанной реализации](symbols-0126.md#sym-125802)

Комментарий исходника

```
Static singleton pool getter.
```

<a id="sym-125817"></a>

## FCompositeRenderTargetPool::AcquireTarget

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.h, строка 43 · prototype

```
TObjectPtr<UTextureRenderTarget2D> FCompositeRenderTargetPool::AcquireTarget(const UObject * InAssignee,const FIntPoint & InSize,ETextureRenderTargetFormat InFormat=ETextureRenderTargetFormat::RTF_RGBA16f)
```

[Разбор связанной реализации](symbols-0126.md#sym-125803)

Комментарий исходника

```
Acquire new or recyled render target.

@param InAssignee Assignee object whose lifetime is to be paired with the transient render target. If the assignee is invalid, we automatically destroy the render target resource.
@param InSize Render target texture size.
@param InFormat Render target texture format.
@return Render target object.
```

<a id="sym-125818"></a>

## FCompositeRenderTargetPool::ConditionalAcquireTarget

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.h, строка 54 · prototype

```
bool FCompositeRenderTargetPool::ConditionalAcquireTarget(const UObject * InAssignee,TObjectPtr<UTextureRenderTarget2D> & InOutTarget,const FIntPoint & InSize,ETextureRenderTargetFormat InFormat=ETextureRenderTargetFormat::RTF_RGBA16f)
```

[Разбор связанной реализации](symbols-0126.md#sym-125804)

Комментарий исходника

```
Conditionally acquire new or recyled render target, only if the size & format are mismatched with the current render target.

@param InAssignee Assignee object whose lifetime is to be paired with the transient render target. If the assignee is invalid, we automatically destroy the render target resource.
@param InOutTarget Render target object to update.
@param InSize Render target texture size.
@param InFormat Render target texture format.
@return True if the render target object was updated.
```

<a id="sym-125819"></a>

## FCompositeRenderTargetPool::IsAssignedTarget

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.h, строка 57 · prototype

```
bool FCompositeRenderTargetPool::IsAssignedTarget(const TObjectPtr<UTextureRenderTarget2D> & InTarget) const
```

[Разбор связанной реализации](symbols-0126.md#sym-125805)

Комментарий исходника

```
Check if the render target was created by the pool and is currently assigned.
```

<a id="sym-125820"></a>

## FCompositeRenderTargetPool::ReleaseTarget

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.h, строка 63 · prototype

```
void FCompositeRenderTargetPool::ReleaseTarget(TObjectPtr<UTextureRenderTarget2D> & InTarget)
```

[Разбор связанной реализации](symbols-0126.md#sym-125806)

Комментарий исходника

```
Release a previously acquired render target, and return it into the pool (for 'Composite.Pool.FramesUntilFlush' number of frames).
@param InTarget Render target to release.
```

<a id="sym-125821"></a>

## FCompositeRenderTargetPool::ReleaseAssigneeTargets

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.h, строка 66 · prototype

```
void FCompositeRenderTargetPool::ReleaseAssigneeTargets(UObject * InAssignee)
```

[Разбор связанной реализации](symbols-0126.md#sym-125807)

Комментарий исходника

```
Release previously assigned render targets to specified UObject.
```

<a id="sym-125822"></a>

## FCompositeRenderTargetPool::EmptyPool

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.h, строка 69 · prototype

```
void FCompositeRenderTargetPool::EmptyPool(bool bInForceCollectGarbage=true)
```

[Разбор связанной реализации](symbols-0126.md#sym-125808)

Комментарий исходника

```
Destroy available pool render targets.
```

<a id="sym-125823"></a>

## FCompositeRenderTargetPool::Empty

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.h, строка 72 · prototype

```
void FCompositeRenderTargetPool::Empty()
```

[Разбор связанной реализации](symbols-0126.md#sym-125809)

Комментарий исходника

```
Destroy all render targets, both available & assigned.
```

<a id="sym-125824"></a>

## FCompositeRenderTargetPool::Num

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.h, строка 75 · prototype

```
int32 FCompositeRenderTargetPool::Num() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125810)

Комментарий исходника

```
Number of managed render targets, both available & assigned.
```

<a id="sym-125825"></a>

## FCompositeRenderTargetPool::AddReferencedObjects

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.h, строка 78 · prototype

```
void FCompositeRenderTargetPool::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0126.md#sym-125811)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-125826"></a>

## FCompositeRenderTargetPool::GetReferencerName

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.h, строка 79 · prototype

```
FString FCompositeRenderTargetPool::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125812)

<a id="sym-125827"></a>

## FCompositeRenderTargetPool::Tick

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.h, строка 84 · prototype

```
void FCompositeRenderTargetPool::Tick(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0126.md#sym-125813)

<a id="sym-125828"></a>

## FCompositeRenderTargetPool::IsTickable

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.h, строка 85 · prototype

```
bool FCompositeRenderTargetPool::IsTickable() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125814)

<a id="sym-125829"></a>

## FCompositeRenderTargetPool::GetStatId

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.h, строка 86 · prototype

```
TStatId FCompositeRenderTargetPool::GetStatId() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125815)

<a id="sym-125830"></a>

## FCompositeRenderTargetPool::FRenderTargetDesc::operator ==

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.h, строка 99 · function

```
bool FCompositeRenderTargetPool::FRenderTargetDesc::operator ==(const FRenderTargetDesc & Rhs) const
```

AST · строки 99–102

```
101 Возвращает Size == Rhs.Size && Format == Rhs.Format
```

<a id="sym-125831"></a>

## FCompositeRenderTargetPool::GetTypeHash

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.h, строка 104 · function

```
uint32 FCompositeRenderTargetPool::GetTypeHash(const FRenderTargetDesc & InTargetDesc)
```

AST · строки 104–107

```
106 Возвращает HashCombine(GetTypeHash(InTargetDesc.Size), GetTypeHash(InTargetDesc.Format))
```

<a id="sym-125832"></a>

## FCompositeRenderTargetPool::FPooledRenderTarget::FPooledRenderTarget

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.h, строка 113 · prototype

```
FCompositeRenderTargetPool::FPooledRenderTarget::FPooledRenderTarget()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-125833"></a>

## FCompositeRenderTargetPool::FPooledRenderTarget::FPooledRenderTarget

Plugins/Compositing/Composite/Source/Composite/Private/CompositeRenderTargetPool.h, строка 115 · function

```
FCompositeRenderTargetPool::FPooledRenderTarget::FPooledRenderTarget(TObjectPtr<UTextureRenderTarget2D> InTextureTarget)
```

AST · строки 115–117

```
116 Инициализирует — : Texture(MoveTemp(InTextureTarget))
117 Пустое тело функции.
```

<a id="sym-125834"></a>

## ACompositeSkySphereActor::ACompositeSkySphereActor

Plugins/Compositing/Composite/Source/Composite/Private/CompositeSkySphereActor.cpp, строка 18 · function

```
ACompositeSkySphereActor::ACompositeSkySphereActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–60

```
19 Инициализирует — : Super(ObjectInitializer)
21 Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinder<UStaticMesh> SkySphere; ConstructorHelpers::FObjectFinder<UMaterialInterface> SkySphere_Material; ConstructorHelpers::FObjectFinder<UTexture2D> DefaultTexture; FConstructorStatics() : SkySphere(TEXT("/Composite/Meshes/SM_CompositeSkySphere.SM_CompositeSkySphere")) , SkySphere_Material(TEXT("/Composite/Materials/M_CompositeSkySphere.M_CompositeSkySphere")) , DefaultTexture(TEXT("/Composite/Textures/T_Composite_SMPTE_Color_Bars_16x9.T_Composite_SMPTE_Color_Bars_16x9")) { } }
33 Объявляет — static FConstructorStatics ConstructorStatics;
35 Записывает в SkySphereComponent значение CreateDefaultSubobject<UStaticMeshComponent>(TEXT("SkySphereComponent"))
36 Вызывает SetRootComponent(SkySphereComponent)
37 Вызывает SkySphereComponent->SetCastShadow(false)
38 Вызывает SkySphereComponent->SetCollisionEnabled(ECollisionEnabled::NoCollision)
39 Вызывает SkySphereComponent->SetEnableGravity(false)
42 Вызывает SkySphereComponent->SetRelativeScale3D(FVector(1000.0f))
44 Если (ensure(ConstructorStatics.SkySphere.Object != nullptr))
46   Вызывает SkySphereComponent->SetStaticMesh(ConstructorStatics.SkySphere.Object)
49 Если (ConstructorStatics.SkySphere_Material.Object != nullptr)
51   Вызывает SkySphereComponent->SetMaterial(0, ConstructorStatics.SkySphere_Material.Object)
54 Записывает в Texture значение Cast<UTexture>(ConstructorStatics.DefaultTexture.Object)
56 Записывает в SkyLightComponent значение CreateDefaultSubobject<USkyLightComponent>(TEXT("SkyLightComponent"))
57 Вызывает SkyLightComponent->SetupAttachment(SkySphereComponent)
58 Записывает в SkyLightComponent->bRealTimeCapture значение true
59 Записывает в SkyLightComponent->bLowerHemisphereIsBlack значение false
```

<a id="sym-125835"></a>

## ACompositeSkySphereActor::ACompositeSkySphereActor::FConstructorStatics::FConstructorStatics

Plugins/Compositing/Composite/Source/Composite/Private/CompositeSkySphereActor.cpp, строка 26 · function

```
ACompositeSkySphereActor::ACompositeSkySphereActor::FConstructorStatics::FConstructorStatics()
```

AST · строки 26–31

```
27 Инициализирует — : SkySphere(TEXT("/Composite/Meshes/SM_CompositeSkySphere.SM_CompositeSkySphere")) , SkySphere_Material(TEXT("/Composite/Materials/M_CompositeSkySphere.M_CompositeSkySphere")) , DefaultTexture(TEXT("/Composite/Textures/T_Composite_SMPTE_Color_Bars_16x9.T_Composite_SMPTE_Color_Bars_16x9"))
30 Пустое тело функции.
```

<a id="sym-125836"></a>

## ACompositeSkySphereActor::~ACompositeSkySphereActor

Plugins/Compositing/Composite/Source/Composite/Private/CompositeSkySphereActor.cpp, строка 62 · prototype

```
ACompositeSkySphereActor::~ACompositeSkySphereActor()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-125837"></a>

## ACompositeSkySphereActor::OnConstruction

Plugins/Compositing/Composite/Source/Composite/Private/CompositeSkySphereActor.cpp, строка 64 · function

```
void ACompositeSkySphereActor::OnConstruction(const FTransform & Transform)
```

AST · строки 64–69

```
66 Вызывает Super::OnConstruction(Transform)
68 Вызывает UpdateMaterial()
```

<a id="sym-125838"></a>

## ACompositeSkySphereActor::PostLoad

Plugins/Compositing/Composite/Source/Composite/Private/CompositeSkySphereActor.cpp, строка 71 · function

```
void ACompositeSkySphereActor::PostLoad()
```

AST · строки 71–80

```
73 Вызывает Super::PostLoad()
75 Если (!HasAnyFlags(RF_ClassDefaultObject))
77   Вызывает UpdateMaterial()
78   Вызывает TryOpenMediaProfileSource()
```

<a id="sym-125839"></a>

## ACompositeSkySphereActor::EndPlay

Plugins/Compositing/Composite/Source/Composite/Private/CompositeSkySphereActor.cpp, строка 82 · function

```
void ACompositeSkySphereActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 82–86

```
84 Вызывает TryCloseMediaProfileSource()
85 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-125840"></a>

## ACompositeSkySphereActor::UpdateMaterial

Plugins/Compositing/Composite/Source/Composite/Private/CompositeSkySphereActor.cpp, строка 88 · function

```
void ACompositeSkySphereActor::UpdateMaterial()
```

AST · строки 88–110

```
90 Объявляет — UMaterialInterface* CurrentMaterial = SkySphereComponent->GetMaterial(0);
91 Если (CurrentMaterial == nullptr)
93   Завершает вызов без значения
96 Объявляет — UMaterialInstanceDynamic* MID = Cast<UMaterialInstanceDynamic>(CurrentMaterial);
97 Если (!MID)
99   Если (Texture == nullptr)
101     Завершает вызов без значения
103   Записывает в MID значение SkySphereComponent->CreateAndSetMaterialInstanceDynamic(0)
106 Если (ensure(MID != nullptr))
108   Вызывает MID->SetTextureParameterValue(TextureParameterName, Texture)
```

<a id="sym-125841"></a>

## ACompositeSkySphereActor::SetTexture

Plugins/Compositing/Composite/Source/Composite/Private/CompositeSkySphereActor.cpp, строка 112 · function

```
void ACompositeSkySphereActor::SetTexture(UTexture * InTexture)
```

AST · строки 112–118

```
114 Вызывает TryCloseMediaProfileSource()
115 Записывает в Texture значение InTexture
116 Вызывает UpdateMaterial()
117 Вызывает TryOpenMediaProfileSource()
```

<a id="sym-125842"></a>

## ACompositeSkySphereActor::TryOpenMediaProfileSource

Plugins/Compositing/Composite/Source/Composite/Private/CompositeSkySphereActor.cpp, строка 120 · function

```
void ACompositeSkySphereActor::TryOpenMediaProfileSource()
```

AST · строки 120–139

```
122 Объявляет — UMediaTexture* MediaTexture = Cast<UMediaTexture>(Texture);
123 Если (!MediaTexture)
125   Завершает вызов без значения
128 Объявляет — UMediaProfile* ActiveMediaProfile = IMediaProfileManager::Get().GetCurrentMediaProfile();
129 Если (!ActiveMediaProfile)
131   Завершает вызов без значения
134 Объявляет — int32 MediaSourceIndex = INDEX_NONE;
135 Если (ActiveMediaProfile->GetPlaybackManager()->IsValidSourceMediaTexture(MediaTexture, MediaSourceIndex))
137   Вызывает ActiveMediaProfile->GetPlaybackManager()->OpenSourceFromIndex(MediaSourceIndex, this)
```

<a id="sym-125843"></a>

## ACompositeSkySphereActor::TryCloseMediaProfileSource

Plugins/Compositing/Composite/Source/Composite/Private/CompositeSkySphereActor.cpp, строка 141 · function

```
void ACompositeSkySphereActor::TryCloseMediaProfileSource()
```

AST · строки 141–152

```
143 Объявляет — UMediaProfile* ActiveMediaProfile = IMediaProfileManager::Get().GetCurrentMediaProfile();
144 Если (!ActiveMediaProfile)
146   Завершает вызов без значения
149 Объявляет — UMediaProfilePlaybackManager::FCloseSourceArgs Args;
150 Записывает в Args.Consumer значение this
151 Вызывает ActiveMediaProfile->GetPlaybackManager()->CloseSourcesForConsumer(Args)
```

<a id="sym-125844"></a>

## ACompositeSkySphereActor::PreEditChange

Plugins/Compositing/Composite/Source/Composite/Private/CompositeSkySphereActor.cpp, строка 155 · function

```
void ACompositeSkySphereActor::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 155–164

```
157 Вызывает Super::PreEditChange(PropertyThatWillChange)
159 Если (PropertyThatWillChange && PropertyThatWillChange->GetFName() == GET_MEMBER_NAME_CHECKED(ACompositeSkySphereActor, Texture))
162   Вызывает TryCloseMediaProfileSource()
```

<a id="sym-125845"></a>

## ACompositeSkySphereActor::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Private/CompositeSkySphereActor.cpp, строка 166 · function

```
void ACompositeSkySphereActor::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 166–181

```
168 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
170 Объявляет — const FName PropertyName = PropertyChangedEvent.GetMemberPropertyName();
171 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ACompositeSkySphereActor, Texture) || PropertyName == GET_MEMBER_NAME_CHECKED(ACompositeSkySphereActor, TextureParameterName))
174   Вызывает UpdateMaterial()
177 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ACompositeSkySphereActor, Texture))
179   Вызывает TryOpenMediaProfileSource()
```

<a id="sym-125846"></a>

## UE::Composite::DetectSpawnableBinding

Plugins/Compositing/Composite/Source/Composite/Private/CompositeSpawnableBinding.cpp, строка 23 · function

```
FCompositeSpawnableBinding UE::Composite::DetectSpawnableBinding(AActor * InActor,UWorld * InWorld)
```

Границы Ctags · строки 23–96

```
25 Объявляет — FCompositeSpawnableBinding Result;
27 Если (!IsValid(InActor))
29   Возвращает Result
32 Ветка препроцессора — #if WITH_EDITOR
34   Перебор — for (TWeakPtr<ISequencer> WeakSequencer : FLevelEditorSequencerIntegration::Get().GetSequencers())
36     Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
37     Если (!Sequencer.IsValid() || !Sequencer->FindSharedPlaybackState())
39       Переходит к следующей итерации — continue;
43     Если (!InActor->HasAnyFlags(RF_Transient))
45       Переходит к следующей итерации — continue;
48     Объявляет — FGuid FoundGuid = Sequencer->FindObjectId(*InActor, Sequencer->GetFocusedTemplateID());
49     Если (!FoundGuid.IsValid())
51       Переходит к следующей итерации — continue;
54     Объявляет — ULevelSequence* RootLevelSequence = Cast<ULevelSequence>(Sequencer->GetRootMovieSceneSequence());
55     Если (RootLevelSequence)
57       Записывает в Result.BindingId значение FoundGuid
58       Записывает в Result.LevelSequence значение RootLevelSequence
59       Возвращает Result
65 Если (!IsValid(InWorld))
67   Возвращает Result
70 Цикл — for (TActorIterator<ALevelSequenceActor> It(InWorld); It; ++It)
72   Объявляет — ALevelSequenceActor* SequenceActor = *It;
73   Объявляет — ULevelSequencePlayer* Player = SequenceActor ? SequenceActor->GetSequencePlayer() : nullptr;
74   Если (!Player || !Player->FindSharedPlaybackState())
76     Переходит к следующей итерации — continue;
79   Объявляет — const FGuid FoundGuid = Player->FindObjectId(*InActor, FMovieSceneSequenceID());
80   Если (!FoundGuid.IsValid())
82     Переходит к следующей итерации — continue;
85   Объявляет — ULevelSequence* Sequence = SequenceActor->GetSequence();
86   Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
87   Если (MovieScene && MovieScene->FindSpawnable(FoundGuid))
89     Записывает в Result.BindingId значение FoundGuid
90     Записывает в Result.LevelSequence значение Sequence
91     Возвращает Result
95 Возвращает Result
```

<a id="sym-125847"></a>

## UE::Composite::TryResolveSpawnable

Plugins/Compositing/Composite/Source/Composite/Private/CompositeSpawnableBinding.cpp, строка 98 · function

```
AActor * UE::Composite::TryResolveSpawnable(const FCompositeSpawnableBinding & Binding,UWorld * InWorld)
```

Границы Ctags · строки 98–177

```
100 Если (!Binding.IsValid() || Binding.LevelSequence.IsNull())
102   Возвращает nullptr
105 Ветка препроцессора — #if WITH_EDITOR
107   Перебор — for (TWeakPtr<ISequencer> WeakSequencer : FLevelEditorSequencerIntegration::Get().GetSequencers())
109     Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
110     Если (!Sequencer.IsValid() || !Sequencer->FindSharedPlaybackState())
112       Переходит к следующей итерации — continue;
116     Объявляет — ULevelSequence* RootSequence = Cast<ULevelSequence>(Sequencer->GetRootMovieSceneSequence());
117     Если (RootSequence != Binding.LevelSequence.Get())
119       Переходит к следующей итерации — continue;
122     Объявляет — TArrayView<TWeakObjectPtr<>> BoundObjects = Sequencer->FindObjectsInCurrentSequence(Binding.BindingId);
123     Перебор — for (const TWeakObjectPtr<>& WeakObj : BoundObjects)
125       Если (AActor* Actor = Cast<AActor>(WeakObj.Get()))
127         Возвращает Actor
134 Если (!IsValid(InWorld))
136   Возвращает nullptr
139 Объявляет — ULevelSequence* TargetSequence = Binding.LevelSequence.Get();
140 Если (!TargetSequence)
142   Возвращает nullptr
145 Цикл — for (TActorIterator<ALevelSequenceActor> It(InWorld); It; ++It)
147   Объявляет — ALevelSequenceActor* SequenceActor = *It;
148   Если (!SequenceActor || SequenceActor->GetSequence() != TargetSequence)
150     Переходит к следующей итерации — continue;
153   Объявляет — ULevelSequencePlayer* Player = SequenceActor->GetSequencePlayer();
154   Если (!Player)
156     Переходит к следующей итерации — continue;
159   Объявляет — TSharedPtr<const UE::MovieScene::FSharedPlaybackState> PlaybackState = Player->FindSharedPlaybackState();
160   Если (!PlaybackState)
162     Переходит к следующей итерации — continue;
167   Перебор — for (const TWeakObjectPtr<>& WeakObj : Player->FindBoundObjects(Binding.BindingId, MovieSceneSequenceID::Root))
169     Если (AActor* Actor = Cast<AActor>(WeakObj.Get()))
171       Возвращает Actor
176 Возвращает nullptr
```

<a id="sym-125848"></a>

## FCompositeSpawnableBinding::IsValid

Plugins/Compositing/Composite/Source/Composite/Private/CompositeSpawnableBinding.cpp, строка 183 · function

```
bool FCompositeSpawnableBinding::IsValid() const
```

Возвращает результат BindingId.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–186

```
185 Возвращает BindingId.IsValid()
```

<a id="sym-125849"></a>

## FCompositeSpawnableBinding::Invalidate

Plugins/Compositing/Composite/Source/Composite/Private/CompositeSpawnableBinding.cpp, строка 188 · function

```
void FCompositeSpawnableBinding::Invalidate()
```

AST · строки 188–192

```
190 Вызывает BindingId.Invalidate()
191 Вызывает LevelSequence.Reset()
```

<a id="sym-125850"></a>

## FCompositeSpawnableBindings::HasBindingAt

Plugins/Compositing/Composite/Source/Composite/Private/CompositeSpawnableBinding.cpp, строка 198 · function

```
bool FCompositeSpawnableBindings::HasBindingAt(int32 Index) const
```

AST · строки 198–201

```
200 Возвращает Bindings.IsValidIndex(Index) && Bindings[Index].IsValid()
```

<a id="sym-125851"></a>

## FCompositeSpawnableBindings::TryResolveStale

Plugins/Compositing/Composite/Source/Composite/Private/CompositeSpawnableBinding.cpp, строка 203 · function

```
bool FCompositeSpawnableBindings::TryResolveStale(TArray<TSoftObjectPtr<AActor>> & Actors,UWorld * InWorld) const
```

AST · строки 203–221

```
205 Объявляет — bool bAnyResolved = false;
207 Объявляет — const int32 Count = FMath::Min(Actors.Num(), Bindings.Num());
208 Цикл — for (int32 i = 0; i < Count; ++i)
210   Если (!Actors[i].IsValid() && Bindings[i].IsValid())
212     Если (AActor* Resolved = UE::Composite::TryResolveSpawnable(Bindings[i], InWorld))
214       Записывает в Actors[i] значение Resolved
215       Записывает в bAnyResolved значение true
220 Возвращает bAnyResolved
```

<a id="sym-125852"></a>

## FCompositeSpawnableBindings::TickResolveStale

Plugins/Compositing/Composite/Source/Composite/Private/CompositeSpawnableBinding.cpp, строка 223 · function

```
bool FCompositeSpawnableBindings::TickResolveStale(TArray<TSoftObjectPtr<AActor>> & Actors,UWorld * InWorld,uint32 InstanceId) const
```

AST · строки 223–226

```
225 Возвращает ((GFrameCounter + InstanceId) % 60 == 0) && TryResolveStale(Actors, InWorld)
```

<a id="sym-125853"></a>

## FCompositeSpawnableBindings::CachePreEditState

Plugins/Compositing/Composite/Source/Composite/Private/CompositeSpawnableBinding.cpp, строка 228 · function

```
void FCompositeSpawnableBindings::CachePreEditState(TArrayView<const TSoftObjectPtr<AActor>> Actors)
```

AST · строки 228–243

```
234 Вызывает PreEditBindingsByPath.Empty(Actors.Num())
235 Объявляет — const int32 Count = FMath::Min(Actors.Num(), Bindings.Num());
236 Цикл — for (int32 i = 0; i < Count; ++i)
238   Если (Bindings[i].IsValid())
240     Вызывает PreEditBindingsByPath.Add(Actors[i].ToSoftObjectPath(), Bindings[i])
```

<a id="sym-125854"></a>

## FCompositeSpawnableBindings::SyncOnPropertyChange

Plugins/Compositing/Composite/Source/Composite/Private/CompositeSpawnableBinding.cpp, строка 245 · function

```
void FCompositeSpawnableBindings::SyncOnPropertyChange(TArrayView<TSoftObjectPtr<AActor>> NewActors,UWorld * InWorld)
```

AST · строки 245–272

```
247 Вызывает Bindings.SetNum(NewActors.Num())
248 Цикл — for (int32 i = 0; i < NewActors.Num(); ++i)
250   Объявляет — const FSoftObjectPath ActorPath = NewActors[i].ToSoftObjectPath();
252   Если (const FCompositeSpawnableBinding* Found = PreEditBindingsByPath.Find(ActorPath))
256     Записывает в Bindings[i] значение *Found
258   Иначе
258     Если (NewActors[i].IsValid())
261       Записывает в Bindings[i] значение UE::Composite::DetectSpawnableBinding(NewActors[i].Get(), InWorld)
263     Иначе
266       Вызывает Bindings[i].Invalidate()
271 Вызывает PreEditBindingsByPath.Reset()
```

<a id="sym-125855"></a>

## __anon44c3d8da0111::UpdateDependentPropertyInConfigFile

Plugins/Compositing/Composite/Source/Composite/Private/CompositeWorldSubsystem.cpp, строка 27 · function

```
void __anon44c3d8da0111::UpdateDependentPropertyInConfigFile(URendererSettings * RendererSettings,FProperty * RendererProperty)
```

AST · строки 27–63

```
29 Объявляет — const FString RelativePath = RendererSettings->GetDefaultConfigFilename();
30 Объявляет — const FString FullPath = FPaths::ConvertRelativePathToFull(RelativePath);
32 Объявляет — const bool bIsReadOnly = FPlatformFileManager::Get().GetPlatformFile().IsReadOnly(*FullPath);
33 Объявляет — bool bCheckedOutFromSourceControl = false;
35 Если (bIsReadOnly)
40   Если (ISourceControlModule::Get().IsEnabled())
42     Записывает в bCheckedOutFromSourceControl значение USourceControlHelpers::CheckOutOrAddFile(FullPath)
43     Если (!bCheckedOutFromSourceControl)
45       Вызывает UE_LOGF(LogComposite, Warning, "Could not check out '%ls' via source control: %ls", *FullPath, *USourceControlHelpers::LastErrorMsg().ToString())
49   Если (!bCheckedOutFromSourceControl)
51     Вызывает FPlatformFileManager::Get().GetPlatformFile().SetReadOnly(*FullPath, false)
55 Вызывает RendererSettings->UpdateSinglePropertyInConfigFile(RendererProperty, RelativePath)
59 Если (bIsReadOnly && !bCheckedOutFromSourceControl)
61   Вызывает FPlatformFileManager::Get().GetPlatformFile().SetReadOnly(*FullPath, true)
```

<a id="sym-125856"></a>

## UCompositeWorldSubsystem::PostInitialize

Plugins/Compositing/Composite/Source/Composite/Private/CompositeWorldSubsystem.cpp, строка 67 · function

```
void UCompositeWorldSubsystem::PostInitialize()
```

AST · строки 67–108

```
69 Вызывает Super::PostInitialize()
71 Объявляет — UVirtualProductionRolesSubsystem* VPRolesSubsystem = GEngine->GetEngineSubsystem<UVirtualProductionRolesSubsystem>();
72 Если (VPRolesSubsystem)
74   Объявляет — TWeakObjectPtr<UCompositeWorldSubsystem> WeakThis = this;
76   Записывает в RolesChangedDelegateHandle значение VPRolesSubsystem->OnRolesChanged().AddLambda([WeakThis](const TArray<FString>&) { TStrongObjectPtr<UCompositeWorldSubsystem> This = WeakThis.Pin(); if (!This.IsValid()) { return; } const UWorld* World = This->GetWorld(); if (!World) { return; } for (const TWeakObjectPtr<ACompositeActor>& Actor : This->CompositeActors) { ACompositeActor* CompositeActor = Actor.Get(); if (!CompositeActor) { continue; } const FGameplayTag Role = CompositeActor->GetVPRole(); if (Role.IsValid()) { // Update activation via setter when device role changes CompositeActor->SetVPRole(Role); } } } )
```

<a id="sym-125857"></a>

## UCompositeWorldSubsystem::PostInitialize::__anon44c3d8da0202

Plugins/Compositing/Composite/Source/Composite/Private/CompositeWorldSubsystem.cpp, строка 77 · function

```
UCompositeWorldSubsystem::PostInitialize::__anon44c3d8da0202(const TArray<FString>&)
```

Лямбда AST · строки 77–105

```
76 Захват лямбды — [WeakThis]
78 Объявляет — TStrongObjectPtr<UCompositeWorldSubsystem> This = WeakThis.Pin();
79 Если (!This.IsValid())
81   Завершает вызов без значения
84 Объявляет — const UWorld* World = This->GetWorld();
85 Если (!World)
87   Завершает вызов без значения
90 Перебор — for (const TWeakObjectPtr<ACompositeActor>& Actor : This->CompositeActors)
92   Объявляет — ACompositeActor* CompositeActor = Actor.Get();
93   Если (!CompositeActor)
95     Переходит к следующей итерации — continue;
98   Объявляет — const FGameplayTag Role = CompositeActor->GetVPRole();
99   Если (Role.IsValid())
102     Вызывает CompositeActor->SetVPRole(Role)
```

<a id="sym-125858"></a>

## UCompositeWorldSubsystem::PreDeinitialize

Plugins/Compositing/Composite/Source/Composite/Private/CompositeWorldSubsystem.cpp, строка 110 · function

```
void UCompositeWorldSubsystem::PreDeinitialize()
```

AST · строки 110–118

```
112 Вызывает Super::PreDeinitialize()
114 Если (UVirtualProductionRolesSubsystem* VPRolesSubsystem = GEngine->GetEngineSubsystem<UVirtualProductionRolesSubsystem>())
116   Вызывает VPRolesSubsystem->OnRolesChanged().Remove(RolesChangedDelegateHandle)
```

<a id="sym-125859"></a>

## UCompositeWorldSubsystem::RegisterActor

Plugins/Compositing/Composite/Source/Composite/Private/CompositeWorldSubsystem.cpp, строка 120 · function

```
void UCompositeWorldSubsystem::RegisterActor(TWeakObjectPtr<ACompositeActor> InActor)
```

AST · строки 120–128

```
122 Если (InActor.IsValid() && InActor->GetWorld() == GetWorld())
124   Вызывает CompositeActors.Add(InActor)
126   Вызывает ValidateCompositeActorSettings()
```

<a id="sym-125860"></a>

## UCompositeWorldSubsystem::UnregisterActor

Plugins/Compositing/Composite/Source/Composite/Private/CompositeWorldSubsystem.cpp, строка 130 · function

```
void UCompositeWorldSubsystem::UnregisterActor(TWeakObjectPtr<ACompositeActor> InActor)
```

Передаёт управление CompositeActors.Remove с аргументами InActor. Сам вызов записан как отдельная инструкция.

AST · строки 130–133

```
132 Вызывает CompositeActors.Remove(InActor)
```

<a id="sym-125861"></a>

## UCompositeWorldSubsystem::GetActors

Plugins/Compositing/Composite/Source/Composite/Private/CompositeWorldSubsystem.cpp, строка 135 · function

```
const TSet<TWeakObjectPtr<ACompositeActor>> & UCompositeWorldSubsystem::GetActors() const
```

Границы Ctags · строки 135–138

```
137 Возвращает CompositeActors
```

<a id="sym-125862"></a>

## UCompositeWorldSubsystem::IsCompositeActorSettingsValid

Plugins/Compositing/Composite/Source/Composite/Private/CompositeWorldSubsystem.cpp, строка 140 · function

```
bool UCompositeWorldSubsystem::IsCompositeActorSettingsValid()
```

AST · строки 140–147

```
142 Объявляет — static const auto CVarAutoExposure = IConsoleManager::Get().FindConsoleVariable(TEXT("r.DefaultFeature.AutoExposure"));
144 Объявляет — const bool bAutoExposureOff = CVarAutoExposure ? !CVarAutoExposure->GetBool() : false;
146 Возвращает bAutoExposureOff
```

<a id="sym-125863"></a>

## UCompositeWorldSubsystem::ValidateCompositeActorSettings

Plugins/Compositing/Composite/Source/Composite/Private/CompositeWorldSubsystem.cpp, строка 149 · function

```
void UCompositeWorldSubsystem::ValidateCompositeActorSettings()
```

AST · строки 149–161

```
151 Если (IsCompositeActorSettingsValid())
153   Завершает вызов без значения
156 Ветка препроцессора — #if WITH_EDITOR
157   Вызывает UE_CALL_ONCE([this] { CompositeActorSettingsNotification(); })
158   Ветка препроцессора — #else
159     Вызывает UE_CALL_ONCE([] { UE_LOGF(LogComposite, Warning, "Recommended Composite project setting is not set: disable \"Auto Exposure\"."); })
```

<a id="sym-125864"></a>

## UCompositeWorldSubsystem::ValidateCompositeActorSettings::__anon44c3d8da0302

Plugins/Compositing/Composite/Source/Composite/Private/CompositeWorldSubsystem.cpp, строка 157 · function

```
UCompositeWorldSubsystem::ValidateCompositeActorSettings::__anon44c3d8da0302
```

Лямбда AST · строки 157–157

```
157 Захват лямбды — [this]
157 Вызывает CompositeActorSettingsNotification()
```

<a id="sym-125865"></a>

## UCompositeWorldSubsystem::ValidateCompositeActorSettings::__anon44c3d8da0402

Plugins/Compositing/Composite/Source/Composite/Private/CompositeWorldSubsystem.cpp, строка 159 · function

```
UCompositeWorldSubsystem::ValidateCompositeActorSettings::__anon44c3d8da0402
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — []
159 Вызывает UE_LOGF(LogComposite, Warning, "Recommended Composite project setting is not set: disable \"Auto Exposure\".")
```

<a id="sym-125866"></a>

## UCompositeWorldSubsystem::CompositeActorSettingsNotification

Plugins/Compositing/Composite/Source/Composite/Private/CompositeWorldSubsystem.cpp, строка 164 · function

```
void UCompositeWorldSubsystem::CompositeActorSettingsNotification()
```

AST · строки 164–284

```
166 Объявляет — URendererSettings* RendererSettings = GetMutableDefault<URendererSettings>();
167 Вызывает check(RendererSettings)
169 Объявляет — const bool bAutoExposureNeedsUpdate = !!RendererSettings->bDefaultFeatureAutoExposure;
171 Если (!bAutoExposureNeedsUpdate)
173   Вызывает UE_LOGF(LogComposite, Warning, "Composite recommended settings are valid, but one or more console variables have been overridden.")
174   Завершает вызов без значения
177 Объявляет — const FText SubText = LOCTEXT("CompositeSettings_AutoExposure", "- Disable Auto Exposure");
178 Объявляет — const FText PromptText = LOCTEXT("CompositeSettings_RecommendedPrompt", "A project setting does not match the recommendation for Composure. Would you like to update it?");
179 Объявляет — const FText ConfirmText = LOCTEXT("CompositeSettings_Update", "Update");
180 Объявляет — const FText CancelText = LOCTEXT("CompositeSettings_NotNow", "Not Now");
182 Операция — struct FSuppressDialogOptions { static bool ShouldSuppressModal() { bool bSuppressNotification = false; GConfig->GetBool(TEXT("Composite"), TEXT("SuppressCompositeProjectSettingsNotification"), bSuppressNotification, GEditorPerProjectIni); return bSuppressNotification; } static ECheckBoxState GetDontAskAgainCheckBoxState() { return ShouldSuppressModal() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; } static void OnDontAskAgainCheckBoxStateChanged(ECheckBoxState NewState) { const bool bSuppressNotification = (NewState == ECheckBoxState::Checked); GConfig->SetBool(TEXT("Composite"), TEXT("SuppressCompositeProjectSettingsNotification"), bSuppressNotification, GEditorPerProjectIni); } }
203 Если (FSuppressDialogOptions::ShouldSuppressModal())
205   Завершает вызов без значения
208 Объявляет — FSimpleDelegate OnConfirmDelegate = FSimpleDelegate::CreateLambda( [WeakThis = MakeWeakObjectPtr(this), RendererSettings]() { if (IsValid(RendererSettings)) { if (!!RendererSettings->bDefaultFeatureAutoExposure) { FProperty* Property = RendererSettings->GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(URendererSettings, bDefaultFeatureAutoExposure)); RendererSettings->PreEditChange(Property); RendererSettings->bDefaultFeatureAutoExposure = 0; FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet, { RendererSettings }); RendererSettings->PostEditChangeProperty(PropertyChangedEvent); UpdateDependentPropertyInConfigFile(RendererSettings, Property); } } TStrongObjectPtr<UCompositeWorldSubsystem> Subsystem = WeakThis.Pin(); if (Subsystem.IsValid()) { TSharedPtr<SNotificationItem> NotificationItem = Subsystem->CompositeActorNotificationItem.Pin(); if (NotificationItem.IsValid()) { NotificationItem->SetCompletionState(SNotificationItem::CS_Success); NotificationItem->ExpireAndFadeout(); } Subsystem->CompositeActorNotificationItem.Reset(); } } );
241 Объявляет — FSimpleDelegate OnCancelDelegate = FSimpleDelegate::CreateLambda( [WeakThis = MakeWeakObjectPtr(this)]() { TStrongObjectPtr<UCompositeWorldSubsystem> Subsystem = WeakThis.Pin(); if (Subsystem.IsValid()) { TSharedPtr<SNotificationItem> NotificationItem = Subsystem->CompositeActorNotificationItem.Pin(); if (NotificationItem.IsValid()) { NotificationItem->SetCompletionState(SNotificationItem::CS_None); NotificationItem->ExpireAndFadeout(); } Subsystem->CompositeActorNotificationItem.Reset(); } } );
259 Объявляет — FNotificationInfo Info(PromptText);
260 Записывает в Info.SubText значение SubText
261 Записывает в Info.bFireAndForget значение false
262 Записывает в Info.bUseLargeFont значение false
263 Записывает в Info.bUseThrobber значение false
264 Записывает в Info.bUseSuccessFailIcons значение false
265 Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(ConfirmText, FText(), OnConfirmDelegate))
266 Вызывает Info.ButtonDetails.Add(FNotificationButtonInfo(CancelText, FText(), OnCancelDelegate))
268 Записывает в Info.CheckBoxState значение TAttribute<ECheckBoxState>::Create(&FSuppressDialogOptions::GetDontAskAgainCheckBoxState)
269 Записывает в Info.CheckBoxStateChanged значение FOnCheckStateChanged::CreateStatic(&FSuppressDialogOptions::OnDontAskAgainCheckBoxStateChanged)
270 Записывает в Info.CheckBoxText значение LOCTEXT("CompositeSettings_DontShowAgain", "Don't show this again")
272 Если (CompositeActorNotificationItem.IsValid())
274   Вызывает CompositeActorNotificationItem.Pin()->ExpireAndFadeout()
275   Вызывает CompositeActorNotificationItem.Reset()
278 Записывает в CompositeActorNotificationItem значение FSlateNotificationManager::Get().AddNotification(Info)
280 Если (CompositeActorNotificationItem.IsValid())
282   Вызывает CompositeActorNotificationItem.Pin()->SetCompletionState(SNotificationItem::CS_Pending)
```

<a id="sym-125867"></a>

## UCompositeWorldSubsystem::CompositeActorSettingsNotification::FSuppressDialogOptions::ShouldSuppressModal

Plugins/Compositing/Composite/Source/Composite/Private/CompositeWorldSubsystem.cpp, строка 184 · function

```
bool UCompositeWorldSubsystem::CompositeActorSettingsNotification::FSuppressDialogOptions::ShouldSuppressModal()
```

AST · строки 184–189

```
186 Объявляет — bool bSuppressNotification = false;
187 Вызывает GConfig->GetBool(TEXT("Composite"), TEXT("SuppressCompositeProjectSettingsNotification"), bSuppressNotification, GEditorPerProjectIni)
188 Возвращает bSuppressNotification
```

<a id="sym-125868"></a>

## UCompositeWorldSubsystem::CompositeActorSettingsNotification::FSuppressDialogOptions::GetDontAskAgainCheckBoxState

Plugins/Compositing/Composite/Source/Composite/Private/CompositeWorldSubsystem.cpp, строка 191 · function

```
ECheckBoxState UCompositeWorldSubsystem::CompositeActorSettingsNotification::FSuppressDialogOptions::GetDontAskAgainCheckBoxState()
```

AST · строки 191–194

```
193 Возвращает ShouldSuppressModal() ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-125869"></a>

## UCompositeWorldSubsystem::CompositeActorSettingsNotification::FSuppressDialogOptions::OnDontAskAgainCheckBoxStateChanged

Plugins/Compositing/Composite/Source/Composite/Private/CompositeWorldSubsystem.cpp, строка 196 · function

```
void UCompositeWorldSubsystem::CompositeActorSettingsNotification::FSuppressDialogOptions::OnDontAskAgainCheckBoxStateChanged(ECheckBoxState NewState)
```

AST · строки 196–200

```
198 Объявляет — const bool bSuppressNotification = (NewState == ECheckBoxState::Checked);
199 Вызывает GConfig->SetBool(TEXT("Composite"), TEXT("SuppressCompositeProjectSettingsNotification"), bSuppressNotification, GEditorPerProjectIni)
```

<a id="sym-125870"></a>

## UCompositeWorldSubsystem::CompositeActorSettingsNotification::__anon44c3d8da0502

Plugins/Compositing/Composite/Source/Composite/Private/CompositeWorldSubsystem.cpp, строка 210 · function

```
UCompositeWorldSubsystem::CompositeActorSettingsNotification::__anon44c3d8da0502()
```

Лямбда AST · строки 210–238

```
209 Захват лямбды — [WeakThis = MakeWeakObjectPtr(this), RendererSettings]
211 Если (IsValid(RendererSettings))
213   Если (!!RendererSettings->bDefaultFeatureAutoExposure)
215     Объявляет — FProperty* Property = RendererSettings->GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(URendererSettings, bDefaultFeatureAutoExposure));
216     Вызывает RendererSettings->PreEditChange(Property)
218     Записывает в RendererSettings->bDefaultFeatureAutoExposure значение 0
220     Объявляет — FPropertyChangedEvent PropertyChangedEvent(Property, EPropertyChangeType::ValueSet, { RendererSettings });
221     Вызывает RendererSettings->PostEditChangeProperty(PropertyChangedEvent)
222     Вызывает UpdateDependentPropertyInConfigFile(RendererSettings, Property)
226 Объявляет — TStrongObjectPtr<UCompositeWorldSubsystem> Subsystem = WeakThis.Pin();
227 Если (Subsystem.IsValid())
229   Объявляет — TSharedPtr<SNotificationItem> NotificationItem = Subsystem->CompositeActorNotificationItem.Pin();
230   Если (NotificationItem.IsValid())
232     Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_Success)
233     Вызывает NotificationItem->ExpireAndFadeout()
236   Вызывает Subsystem->CompositeActorNotificationItem.Reset()
```

<a id="sym-125871"></a>

## UCompositeWorldSubsystem::CompositeActorSettingsNotification::__anon44c3d8da0602

Plugins/Compositing/Composite/Source/Composite/Private/CompositeWorldSubsystem.cpp, строка 243 · function

```
UCompositeWorldSubsystem::CompositeActorSettingsNotification::__anon44c3d8da0602()
```

Лямбда AST · строки 243–256

```
242 Захват лямбды — [WeakThis = MakeWeakObjectPtr(this)]
244 Объявляет — TStrongObjectPtr<UCompositeWorldSubsystem> Subsystem = WeakThis.Pin();
245 Если (Subsystem.IsValid())
247   Объявляет — TSharedPtr<SNotificationItem> NotificationItem = Subsystem->CompositeActorNotificationItem.Pin();
248   Если (NotificationItem.IsValid())
250     Вызывает NotificationItem->SetCompletionState(SNotificationItem::CS_None)
251     Вызывает NotificationItem->ExpireAndFadeout()
254   Вызывает Subsystem->CompositeActorNotificationItem.Reset()
```

<a id="sym-125872"></a>

## UCompositeWorldSubsystem::PostInitialize

Plugins/Compositing/Composite/Source/Composite/Private/CompositeWorldSubsystem.h, строка 22 · prototype

```
void UCompositeWorldSubsystem::PostInitialize()
```

[Разбор связанной реализации](symbols-0126.md#sym-125856)

Комментарий исходника

```
Called once all UWorldSubsystems have been initialized
```

<a id="sym-125873"></a>

## UCompositeWorldSubsystem::PreDeinitialize

Plugins/Compositing/Composite/Source/Composite/Private/CompositeWorldSubsystem.h, строка 25 · prototype

```
void UCompositeWorldSubsystem::PreDeinitialize()
```

[Разбор связанной реализации](symbols-0126.md#sym-125858)

Комментарий исходника

```
Called once all UWorldSubsystems are about to be deinitialized
```

<a id="sym-125874"></a>

## UCompositeWorldSubsystem::RegisterActor

Plugins/Compositing/Composite/Source/Composite/Private/CompositeWorldSubsystem.h, строка 28 · prototype

```
void UCompositeWorldSubsystem::RegisterActor(TWeakObjectPtr<ACompositeActor> InActor)
```

[Разбор связанной реализации](symbols-0126.md#sym-125859)

Комментарий исходника

```
Register composite actor.
```

<a id="sym-125875"></a>

## UCompositeWorldSubsystem::UnregisterActor

Plugins/Compositing/Composite/Source/Composite/Private/CompositeWorldSubsystem.h, строка 31 · prototype

```
void UCompositeWorldSubsystem::UnregisterActor(TWeakObjectPtr<ACompositeActor> InActor)
```

[Разбор связанной реализации](symbols-0126.md#sym-125860)

Комментарий исходника

```
Unregister composite actor.
```

<a id="sym-125876"></a>

## UCompositeWorldSubsystem::GetActors

Plugins/Compositing/Composite/Source/Composite/Private/CompositeWorldSubsystem.h, строка 34 · prototype

```
const TSet<TWeakObjectPtr<ACompositeActor>> & UCompositeWorldSubsystem::GetActors() const
```

[Разбор связанной реализации](symbols-0126.md#sym-125861)

Комментарий исходника

```
Get all registered composite actors.
```

<a id="sym-125877"></a>

## UCompositeWorldSubsystem::IsCompositeActorSettingsValid

Plugins/Compositing/Composite/Source/Composite/Private/CompositeWorldSubsystem.h, строка 37 · prototype

```
bool UCompositeWorldSubsystem::IsCompositeActorSettingsValid()
```

[Разбор связанной реализации](symbols-0126.md#sym-125862)

Комментарий исходника

```
Whether the recommended project settings for Composite actors are set (auto exposure off, screen percentage manual @ 100).
```

<a id="sym-125878"></a>

## UCompositeWorldSubsystem::ValidateCompositeActorSettings

Plugins/Compositing/Composite/Source/Composite/Private/CompositeWorldSubsystem.h, строка 41 · prototype

```
void UCompositeWorldSubsystem::ValidateCompositeActorSettings()
```

[Разбор связанной реализации](symbols-0126.md#sym-125863)

Комментарий исходника

```
Once per editor session, surface a recommendation toast if Composite-actor project settings are not at recommended values.
```

<a id="sym-125879"></a>

## UCompositeWorldSubsystem::CompositeActorSettingsNotification

Plugins/Compositing/Composite/Source/Composite/Private/CompositeWorldSubsystem.h, строка 45 · prototype

```
void UCompositeWorldSubsystem::CompositeActorSettingsNotification()
```

[Разбор связанной реализации](symbols-0126.md#sym-125866)

Комментарий исходника

```
Shows the editor toast that offers to apply the recommended settings.
```

<a id="sym-125880"></a>

## UCompositeLayerBase::UCompositeLayerBase

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerBase.cpp, строка 10 · function

```
UCompositeLayerBase::UCompositeLayerBase(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-125881"></a>

## UCompositeLayerBase::~UCompositeLayerBase

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerBase.cpp, строка 16 · prototype

```
UCompositeLayerBase::~UCompositeLayerBase()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-125882"></a>

## UCompositeLayerBase::PostLoad

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerBase.cpp, строка 18 · function

```
void UCompositeLayerBase::PostLoad()
```

AST · строки 18–30

```
20 Вызывает Super::PostLoad()
22 Ветка препроцессора — #if WITH_EDITORONLY_DATA
23   Объявляет — const bool bDeprecatedNameMigration = GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::Composite_LayerNameDeprecation;
25   Если (bDeprecatedNameMigration && !Name_DEPRECATED.IsEmpty() && (DisplayName.IsEmpty() || DisplayName == GetClass()->GetName()))
27     Записывает в DisplayName значение Name_DEPRECATED
```

<a id="sym-125883"></a>

## UCompositeLayerBase::BeginDestroy

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerBase.cpp, строка 32 · function

```
void UCompositeLayerBase::BeginDestroy()
```

AST · строки 32–38

```
34 Вызывает Super::BeginDestroy()
36 Объявляет — constexpr bool bEnabled = false;
37 Вызывает RegisterEndOfFrameUpdate(bEnabled)
```

<a id="sym-125884"></a>

## UCompositeLayerBase::CanEditChange

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerBase.cpp, строка 41 · function

```
bool UCompositeLayerBase::CanEditChange(const FProperty * InProperty) const
```

AST · строки 41–56

```
43 Объявляет — bool bIsEditable = Super::CanEditChange(InProperty);
45 Если (bIsEditable && InProperty)
47   Объявляет — const FName PropertyName = InProperty->GetFName();
49   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, Operation))
51     Записывает в bIsEditable значение !bIsSolo
55 Возвращает bIsEditable
```

<a id="sym-125885"></a>

## UCompositeLayerBase::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerBase.cpp, строка 58 · function

```
void UCompositeLayerBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 58–76

```
60 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
62 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(ThisClass, bIsSolo))
64   Если (const ACompositeActor* CompositeActor = GetTypedOuter<ACompositeActor>())
66     Перебор — for (const TObjectPtr<UCompositeLayerBase>& CompositeLayer : CompositeActor->GetCompositeLayers())
68       Если (IsValid(CompositeLayer) && CompositeLayer != this)
70         Вызывает CompositeLayer->Modify()
71         Записывает в CompositeLayer->bIsSolo значение false
```

<a id="sym-125886"></a>

## UCompositeLayerBase::GetProxy

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerBase.cpp, строка 79 · function

```
FCompositeCorePassProxy * UCompositeLayerBase::GetProxy(const UE::CompositeCore::FPassInputDecl &,FCompositeTraversalContext &,FSceneRenderingBulkObjectAllocator &) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 79–85

```
84 Возвращает nullptr
```

<a id="sym-125887"></a>

## UCompositeLayerBase::UpdateSceneCaptureComponents

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerBase.cpp, строка 87 · function

```
void UCompositeLayerBase::UpdateSceneCaptureComponents(USceneCaptureComponent2D & SceneCaptureComponent,TArrayView<TSoftObjectPtr<AActor>> InActors)
```

AST · строки 87–116

```
89 Объявляет — auto UpdateComponentsFn = [InActors](TArray<TWeakObjectPtr<UPrimitiveComponent>>& InComponents) -> void { InComponents.Reset(InActors.Num()); for (const TSoftObjectPtr<AActor>& SoftActor : InActors) { if (const AActor* Actor = SoftActor.Get()) { for (UActorComponent* Component : Actor->GetComponents()) { if (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Component)) { InComponents.Add(PrimitiveComponent); } } } } };
108 Если (SceneCaptureComponent.PrimitiveRenderMode == ESceneCapturePrimitiveRenderMode::PRM_UseShowOnlyList)
110   Вызывает UpdateComponentsFn(SceneCaptureComponent.ShowOnlyComponents)
112 Иначе
114   Вызывает UpdateComponentsFn(SceneCaptureComponent.HiddenComponents)
```

<a id="sym-125888"></a>

## UCompositeLayerBase::UpdateSceneCaptureComponents::__anon08f5c49a0102

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerBase.cpp, строка 90 · function

```
void UCompositeLayerBase::UpdateSceneCaptureComponents::__anon08f5c49a0102(TArray<TWeakObjectPtr<UPrimitiveComponent>>& InComponents)
```

Лямбда AST · строки 90–106

```
89 Захват лямбды — [InActors]
91 Вызывает InComponents.Reset(InActors.Num())
93 Перебор — for (const TSoftObjectPtr<AActor>& SoftActor : InActors)
95   Если (const AActor* Actor = SoftActor.Get())
97     Перебор — for (UActorComponent* Component : Actor->GetComponents())
99       Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Component))
101         Вызывает InComponents.Add(PrimitiveComponent)
```

<a id="sym-125889"></a>

## UCompositeLayerBase::RegisterEndOfFrameUpdate

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerBase.cpp, строка 118 · function

```
void UCompositeLayerBase::RegisterEndOfFrameUpdate(bool bInEnabled)
```

AST · строки 118–135

```
120 Если (bInEnabled)
122   Если (!OnWorldPreSendAllEndOfFrameUpdatesHandle.IsValid())
124     Записывает в OnWorldPreSendAllEndOfFrameUpdatesHandle значение FWorldDelegates::OnWorldPreSendAllEndOfFrameUpdates.AddUObject(this, &UCompositeLayerBase::ConditionalOnEndOfFrameUpdate)
127 Иначе
129   Если (OnWorldPreSendAllEndOfFrameUpdatesHandle.IsValid())
131     Вызывает FWorldDelegates::OnWorldPreSendAllEndOfFrameUpdates.Remove(OnWorldPreSendAllEndOfFrameUpdatesHandle)
132     Вызывает OnWorldPreSendAllEndOfFrameUpdatesHandle.Reset()
```

<a id="sym-125890"></a>

## UCompositeLayerBase::AddChildPasses

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerBase.cpp, строка 137 · function

```
void UCompositeLayerBase::AddChildPasses(UE::CompositeCore::FPassInputDecl & InBasePassInput,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator,TArrayView<const TObjectPtr<UCompositePassBase>> InPasses) const
```

AST · строки 137–155

```
141 Цикл — for (int32 PassIndex = InPasses.Num() - 1; PassIndex >= 0; --PassIndex)
143   Объявляет — const TObjectPtr<UCompositePassBase>& SubPass = InPasses[PassIndex];
145   Если (IsValid(SubPass) && SubPass->GetIsActive())
147     Объявляет — FCompositeCorePassProxy* ChildPassProxy = SubPass->GetProxy(InBasePassInput, InContext, InFrameAllocator);
148     Если (ChildPassProxy != nullptr)
151       Вызывает InBasePassInput.Set<const FCompositeCorePassProxy*>(ChildPassProxy)
```

<a id="sym-125891"></a>

## UCompositeLayerBase::GetMergeOperation

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerBase.cpp, строка 157 · function

```
ECompositeCoreMergeOp UCompositeLayerBase::GetMergeOperation(const FCompositeTraversalContext & InContext) const
```

Выбирает возвращаемое выражение по условию InContext.bIsSolo. При истинном условии вычисляется ECompositeCoreMergeOp::None, при ложном — Operation.

AST · строки 157–160

```
159 Возвращает InContext.bIsSolo ? ECompositeCoreMergeOp::None : Operation
```

<a id="sym-125892"></a>

## UCompositeLayerBase::GetDefaultSecondInput

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerBase.cpp, строка 162 · function

```
UE::CompositeCore::FPassInputDecl UCompositeLayerBase::GetDefaultSecondInput(const FCompositeTraversalContext & InContext) const
```

AST · строки 162–175

```
164 Объявляет — using namespace UE::CompositeCore;
166 Если (InContext.bIsFirstPass)
169   Возвращает MakeExternalInput(ResourceId::BuiltInEmpty)
171 Иначе
173   Возвращает MakeInternalInput()
```

<a id="sym-125893"></a>

## UCompositeLayerBase::ConditionalOnEndOfFrameUpdate

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerBase.cpp, строка 177 · function

```
void UCompositeLayerBase::ConditionalOnEndOfFrameUpdate(UWorld * InWorld)
```

AST · строки 177–192

```
183 Если (GetIsEnabled())
185   Объявляет — ACompositeActor* CompositeActor = GetTypedOuter<ACompositeActor>();
187   Если (IsValid(CompositeActor) && CompositeActor->GetCompositeLayers().Contains(this))
189     Вызывает OnEndOfFrameUpdate(InWorld)
```

<a id="sym-125894"></a>

## UCompositeLayerMainRender::UCompositeLayerMainRender

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerMainRender.cpp, строка 7 · function

```
UCompositeLayerMainRender::UCompositeLayerMainRender(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в Operation значение ECompositeCoreMergeOp::Over
```

<a id="sym-125895"></a>

## UCompositeLayerMainRender::~UCompositeLayerMainRender

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerMainRender.cpp, строка 13 · prototype

```
UCompositeLayerMainRender::~UCompositeLayerMainRender()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-125896"></a>

## UCompositeLayerMainRender::GetProxy

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerMainRender.cpp, строка 15 · function

```
FCompositeCorePassProxy * UCompositeLayerMainRender::GetProxy(const UE::CompositeCore::FPassInputDecl &,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

AST · строки 15–35

```
17 Объявляет — using namespace UE::CompositeCore;
19 Объявляет — FPassInputDecl PassInput;
20 Объявляет — FPassInputDeclArray Inputs;
21 Вызывает Inputs.SetNum(FixedNumLayerInputs)
23 Объявляет — FPassInternalResourceDesc Desc0;
24 Записывает в Desc0.Index значение 0
25 Записывает в Desc0.bOriginalCopyBeforePasses значение true
26 Вызывает PassInput.Set<FPassInternalResourceDesc>(Desc0)
28 Вызывает AddChildPasses(PassInput, InContext, InFrameAllocator, LayerPasses)
30 Записывает в Inputs[0] значение PassInput
31 Записывает в Inputs[1] значение GetDefaultSecondInput(InContext)
33 Записывает в InContext.bNeedsSceneTextures значение true
34 Возвращает InFrameAllocator.Create<FMergePassProxy>(MoveTemp(Inputs), GetMergeOperation(InContext), TEXT("MainRender"), ELensDistortionHandling::Enabled, bUltimatteBlend)
```

<a id="sym-125897"></a>

## FCompositePlanarReflectionShader::DECLARE_GLOBAL_SHADER

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 25 · prototype

```
FCompositePlanarReflectionShader::DECLARE_GLOBAL_SHADER(FCompositePlanarReflectionShader)
```

[Одноимённые определения макроса](macros.md#macro-315)

<a id="sym-125898"></a>

## FCompositePlanarReflectionShader::SHADER_USE_PARAMETER_STRUCT

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 26 · prototype

```
FCompositePlanarReflectionShader::SHADER_USE_PARAMETER_STRUCT(FCompositePlanarReflectionShader,FGlobalShader)
```

[Одноимённые определения макроса](macros.md#macro-1794)

<a id="sym-125899"></a>

## UE::Composite::Private::GetPlanarReflectionCaptureSource

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 44 · function

```
ESceneCaptureSource UE::Composite::Private::GetPlanarReflectionCaptureSource(const ACompositeActor & CompositeActor,bool bCustomRenderPass)
```

AST · строки 44–54

```
46 Если (bCustomRenderPass)
48   Возвращает ESceneCaptureSource::SCS_SceneColorHDR
51 Возвращает CompositeActor.MainRenderOutput == ECompositeMainRenderOutputMode::FinalColorHDR ? ESceneCaptureSource::SCS_FinalColorHDR : ESceneCaptureSource::SCS_FinalToneCurveHDR
```

<a id="sym-125900"></a>

## UE::Composite::Private::GetActiveLevelEditorViewportClient

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 58 · function

```
FLevelEditorViewportClient * UE::Composite::Private::GetActiveLevelEditorViewportClient()
```

AST · строки 58–72

```
60 Если (const FViewport* ActiveViewport = GEditor ? GEditor->GetActiveViewport() : nullptr)
62   Перебор — for (FLevelEditorViewportClient* LevelViewportClient : GEditor->GetLevelViewportClients())
64     Если (LevelViewportClient && LevelViewportClient->Viewport == ActiveViewport)
66       Возвращает LevelViewportClient
71 Возвращает nullptr
```

<a id="sym-125901"></a>

## UE::Composite::Private::TryGetEditorViewportCameraView

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 78 · function

```
bool UE::Composite::Private::TryGetEditorViewportCameraView(ACompositeActor & CompositeActor,FMinimalViewInfo & OutViewInfo)
```

AST · строки 78–109

```
80 Объявляет — FLevelEditorViewportClient* ViewportClient = GetActiveLevelEditorViewportClient();
81 Если (!ViewportClient || !ViewportClient->IsPerspective())
83   Возвращает false
86 Объявляет — const AActor* CompositeCameraActor = CompositeActor.GetCameraActor().Get();
88 Если (ULevelEditorSubsystem* LevelEditorSubsystem = GEditor->GetEditorSubsystem<ULevelEditorSubsystem>())
90   Если (CompositeCameraActor && LevelEditorSubsystem->GetPilotLevelActor() == CompositeCameraActor)
92     Возвращает false
96 Записывает в OutViewInfo.Location значение ViewportClient->GetViewLocation()
97 Записывает в OutViewInfo.Rotation значение ViewportClient->GetViewRotation()
98 Записывает в OutViewInfo.FOV значение ViewportClient->ViewFOV
99 Записывает в OutViewInfo.ProjectionMode значение ECameraProjectionMode::Perspective
100 Записывает в OutViewInfo.bConstrainAspectRatio значение false
102 Если (ViewportClient->Viewport)
104   Объявляет — const FIntPoint ViewportSize = ViewportClient->Viewport->GetSizeXY();
105   Записывает в OutViewInfo.AspectRatio значение FMath::SafeDivide(static_cast<float>(ViewportSize.X), static_cast<float>(ViewportSize.Y))
108 Возвращает true
```

<a id="sym-125902"></a>

## UE::CompositeCore::FPlanarReflectionPassProxy::IMPLEMENT_COMPOSITE_PASS

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 122 · prototype

```
UE::CompositeCore::FPlanarReflectionPassProxy::IMPLEMENT_COMPOSITE_PASS(FPlanarReflectionPassProxy)
```

[Одноимённые определения макроса](macros.md#macro-631)

<a id="sym-125903"></a>

## UE::CompositeCore::FPlanarReflectionPassProxy::Add

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 126 · function

```
FPassTexture UE::CompositeCore::FPlanarReflectionPassProxy::Add(FRDGBuilder & GraphBuilder,const FSceneView & InView,const FPassInputArray & Inputs,const FPassContext & PassContext) const
```

AST · строки 126–162

```
128 Вызывает RDG_EVENT_SCOPE_STAT(GraphBuilder, FCompositePlanarReflection, "Composite.PlanarReflection")
130 Вызывает check(ValidateInputs(Inputs))
132 Объявляет — const FResourceMetadata& Metadata = Inputs[0].Metadata;
133 Объявляет — const FScreenPassTexture& Input = Inputs[0].Texture;
134 Объявляет — FScreenPassRenderTarget Output = Inputs.OverrideOutput;
136 Если (!Output.IsValid())
138   Записывает в Output значение CreateOutputRenderTarget(GraphBuilder, InView, PassContext.OutputViewRect, Input.Texture->Desc, TEXT("CompositePlanarReflection"))
141 Объявляет — FGlobalShaderMap* GlobalShaderMap = GetGlobalShaderMap(InView.GetFeatureLevel());
142 Объявляет — const FScreenPassTextureViewport Viewport(Output);
144 Объявляет — FCompositePlanarReflectionShader::FParameters* Parameters = GraphBuilder.AllocParameters<FCompositePlanarReflectionShader::FParameters>();
145 Записывает в Parameters->InputTexture значение Input.Texture
146 Записывает в Parameters->InputSampler значение TStaticSamplerState<SF_Bilinear>::GetRHI()
147 Записывает в Parameters->ReflectionStrength значение ReflectionStrength
148 Записывает в Parameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
150 Объявляет — TShaderMapRef<FCompositePlanarReflectionShader> PixelShader(GlobalShaderMap);
151 Вызывает AddDrawScreenPass( GraphBuilder, RDG_EVENT_NAME("Composite.PlanarReflection (%dx%d)", Viewport.Extent.X, Viewport.Extent.Y), InView, Viewport, Viewport, PixelShader, Parameters )
161 Возвращает FPassTexture{ MoveTemp(Output), Metadata }
```

<a id="sym-125904"></a>

## UCompositeLayerPlanarReflection::UCompositeLayerPlanarReflection

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 169 · function

```
UCompositeLayerPlanarReflection::UCompositeLayerPlanarReflection(const FObjectInitializer & ObjectInitializer)
```

AST · строки 169–183

```
170 Инициализирует — : Super(ObjectInitializer) , RenderTargetResolution{ FCompositeRenderTargetPool::DefaultSize / 2 } , ReflectionStrength{ 0.5f } , PlaneHeight{ 0.0f } , bCustomRenderPass{ false }
176 Записывает в Operation значение ECompositeCoreMergeOp::Screen
178 Если (!HasAnyFlags(RF_ClassDefaultObject))
180   Объявляет — constexpr bool bEnabled = true;
181   Вызывает RegisterEndOfFrameUpdate(bEnabled)
```

<a id="sym-125905"></a>

## UCompositeLayerPlanarReflection::~UCompositeLayerPlanarReflection

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 185 · prototype

```
UCompositeLayerPlanarReflection::~UCompositeLayerPlanarReflection()
```

Явное объявление · строки 185–185

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-125906"></a>

## UCompositeLayerPlanarReflection::OnRemoved

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 187 · function

```
void UCompositeLayerPlanarReflection::OnRemoved(ACompositeActor * LastOwner)
```

AST · строки 187–193

```
189 Если (LastOwner != nullptr)
191   Вызывает LastOwner->DestroySceneCaptures(this)
```

<a id="sym-125907"></a>

## UCompositeLayerPlanarReflection::BeginDestroy

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 195 · function

```
void UCompositeLayerPlanarReflection::BeginDestroy()
```

AST · строки 195–200

```
197 Вызывает Super::BeginDestroy()
199 Вызывает OnRemoved(GetTypedOuter<ACompositeActor>())
```

<a id="sym-125908"></a>

## UCompositeLayerPlanarReflection::PreEditChange

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 203 · function

```
void UCompositeLayerPlanarReflection::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 203–218

```
205 Вызывает Super::PreEditChange(PropertyAboutToChange)
207 Если (!PropertyAboutToChange)
209   Завершает вызов без значения
212 Объявляет — const FName PropertyName = PropertyAboutToChange->GetFName();
214 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, Actors))
216   Вызывает SpawnableBindings.CachePreEditState(Actors)
```

<a id="sym-125909"></a>

## UCompositeLayerPlanarReflection::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 220 · function

```
void UCompositeLayerPlanarReflection::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 220–243

```
222 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
224 Объявляет — const FName PropertyName = PropertyChangedEvent.GetMemberPropertyName();
226 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, Actors))
228   Вызывает SetActorsInternal(MoveTemp(Actors))
229   Вызывает SpawnableBindings.SyncOnPropertyChange(Actors, GetWorld())
231 Иначе
231   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bCustomRenderPass))
233     Вызывает SetCustomRenderPass(bCustomRenderPass)
235   Иначе
235     Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, RenderTargetResolution))
237       Вызывает SetRenderTargetResolution(RenderTargetResolution)
239     Иначе
239       Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, ReflectionStrength))
241         Вызывает SetReflectionStrength(ReflectionStrength)
```

<a id="sym-125910"></a>

## UCompositeLayerPlanarReflection::PostEditUndo

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 245 · function

```
void UCompositeLayerPlanarReflection::PostEditUndo()
```

AST · строки 245–256

```
247 Вызывает Super::PostEditUndo()
253 Вызывает SetActorsInternal(MoveTemp(Actors))
255 Вызывает SetCustomRenderPass(bCustomRenderPass)
```

<a id="sym-125911"></a>

## UCompositeLayerPlanarReflection::PostTransacted

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 258 · function

```
void UCompositeLayerPlanarReflection::PostTransacted(const FTransactionObjectEvent & TransactionEvent)
```

AST · строки 258–274

```
260 Вызывает Super::PostTransacted(TransactionEvent)
262 Если (TransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo && TransactionEvent.GetChangedProperties().Contains(GET_MEMBER_NAME_CHECKED(ThisClass, RenderTargetResolution)))
269   Если (UCompositeSceneCapture2DComponent* CaptureComponent = GetSceneCaptureComponent())
271     Вызывает FCompositeRenderTargetPool::Get().ReleaseAssigneeTargets(CaptureComponent)
```

<a id="sym-125912"></a>

## UCompositeLayerPlanarReflection::OnEndOfFrameUpdate

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 277 · function

```
void UCompositeLayerPlanarReflection::OnEndOfFrameUpdate(UWorld * InWorld)
```

AST · строки 277–293

```
279 Вызывает SpawnableBindings.TickResolveStale(Actors, InWorld, GetUniqueID())
286 Объявляет — USceneCaptureComponent2D* PlanarReflectionComponent = GetSceneCaptureComponent();
287 Если (IsValid(PlanarReflectionComponent))
289   Вызывает UpdateSceneCaptureComponents(*PlanarReflectionComponent, Actors)
291   Вызывает UpdatePlanarReflectionTransform(PlanarReflectionComponent)
```

<a id="sym-125913"></a>

## UCompositeLayerPlanarReflection::GetIsActive

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 295 · function

```
bool UCompositeLayerPlanarReflection::GetIsActive() const
```

AST · строки 295–301

```
297 Возвращает Super::GetIsActive() && IsValid(GetTypedOuter<ACompositeActor>()) && IsValid(GetSceneCaptureComponent()) && !Actors.IsEmpty()
```

<a id="sym-125914"></a>

## UCompositeLayerPlanarReflection::GetProxy

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 303 · function

```
FCompositeCorePassProxy * UCompositeLayerPlanarReflection::GetProxy(const UE::CompositeCore::FPassInputDecl &,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

AST · строки 303–333

```
305 Объявляет — using namespace UE::CompositeCore;
307 Объявляет — USceneCaptureComponent2D* CaptureComponent = GetSceneCaptureComponent();
309 Вызывает FCompositeRenderTargetPool::Get().ConditionalAcquireTarget(CaptureComponent, CaptureComponent->TextureTarget, RenderTargetResolution)
311 Объявляет — FResourceMetadata Metadata = {};
312 Записывает в Metadata.bInvertedAlpha значение true
313 Записывает в Metadata.bDistorted значение CaptureComponent->ShowFlags.LensDistortion
314 Записывает в Metadata.DebugName значение TEXT("CompositePlanarReflectionTex")
316 Объявляет — const ResourceId TexId = InContext.FindOrCreateExternalTexture(CaptureComponent->TextureTarget, Metadata);
318 Объявляет — FPassInputDecl PassInput;
319 Вызывает PassInput.Set<FPassExternalResourceDesc>({ TexId })
321 Объявляет — FPlanarReflectionPassProxy* PlanarReflectionProxy = InFrameAllocator.Create<FPlanarReflectionPassProxy>(FPassInputDeclArray{ PassInput });
322 Записывает в PlanarReflectionProxy->ReflectionStrength значение ReflectionStrength
323 Вызывает PassInput.Set<const FCompositeCorePassProxy*>(PlanarReflectionProxy)
325 Вызывает AddChildPasses(PassInput, InContext, InFrameAllocator, LayerPasses)
327 Объявляет — FPassInputDeclArray Inputs;
328 Вызывает Inputs.SetNum(FixedNumLayerInputs)
329 Записывает в Inputs[0] значение PassInput
330 Записывает в Inputs[1] значение GetDefaultSecondInput(InContext)
332 Возвращает InFrameAllocator.Create<FMergePassProxy>(MoveTemp(Inputs), GetMergeOperation(InContext), TEXT("PlanarReflection"), ELensDistortionHandling::Disabled)
```

<a id="sym-125915"></a>

## UCompositeLayerPlanarReflection::GetActors

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 335 · function

```
const TArray<TSoftObjectPtr<AActor>> UCompositeLayerPlanarReflection::GetActors() const
```

AST · строки 335–338

```
337 Возвращает Actors
```

<a id="sym-125916"></a>

## UCompositeLayerPlanarReflection::SetActors

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 340 · function

```
void UCompositeLayerPlanarReflection::SetActors(TArray<TSoftObjectPtr<AActor>> InActors)
```

AST · строки 340–345

```
342 Вызывает SpawnableBindings.CachePreEditState(Actors)
343 Вызывает SetActorsInternal(MoveTemp(InActors))
344 Вызывает SpawnableBindings.SyncOnPropertyChange(Actors, GetWorld())
```

<a id="sym-125917"></a>

## UCompositeLayerPlanarReflection::SetActorsInternal

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 347 · function

```
void UCompositeLayerPlanarReflection::SetActorsInternal(TArray<TSoftObjectPtr<AActor>> InActors)
```

AST · строки 347–356

```
349 Записывает в Actors значение MoveTemp(InActors)
351 Объявляет — USceneCaptureComponent2D* PlanarReflectionComponent = GetSceneCaptureComponent();
352 Если (IsValid(PlanarReflectionComponent))
354   Вызывает UpdateSceneCaptureComponents(*PlanarReflectionComponent, Actors)
```

<a id="sym-125918"></a>

## UCompositeLayerPlanarReflection::IsCustomRenderPass

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 358 · function

```
bool UCompositeLayerPlanarReflection::IsCustomRenderPass() const
```

AST · строки 358–361

```
360 Возвращает bCustomRenderPass
```

<a id="sym-125919"></a>

## UCompositeLayerPlanarReflection::SetCustomRenderPass

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 363 · function

```
void UCompositeLayerPlanarReflection::SetCustomRenderPass(bool bInIsFastRenderPass)
```

AST · строки 363–374

```
365 Записывает в bCustomRenderPass значение bInIsFastRenderPass
367 Объявляет — ACompositeActor* CompositeActor = GetTypedOuter<ACompositeActor>();
368 Объявляет — UCompositeSceneCapture2DComponent* PlanarReflectionComponent = GetSceneCaptureComponent();
369 Если (IsValid(CompositeActor) && IsValid(PlanarReflectionComponent))
371   Записывает в PlanarReflectionComponent->CaptureSource значение UE::Composite::Private::GetPlanarReflectionCaptureSource(*CompositeActor, bCustomRenderPass)
372   Записывает в PlanarReflectionComponent->bRenderInMainRenderer значение bCustomRenderPass
```

<a id="sym-125920"></a>

## UCompositeLayerPlanarReflection::SetRenderTargetResolution

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 376 · function

```
void UCompositeLayerPlanarReflection::SetRenderTargetResolution(FIntPoint InRenderTargetResolution)
```

AST · строки 376–380

```
378 Записывает в RenderTargetResolution.X значение FMath::Max(InRenderTargetResolution.X, 1)
379 Записывает в RenderTargetResolution.Y значение FMath::Max(InRenderTargetResolution.Y, 1)
```

<a id="sym-125921"></a>

## UCompositeLayerPlanarReflection::SetReflectionStrength

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 382 · function

```
void UCompositeLayerPlanarReflection::SetReflectionStrength(float InReflectionStrength)
```

AST · строки 382–385

```
384 Записывает в ReflectionStrength значение FMath::Clamp(InReflectionStrength, 0.0f, 1.0f)
```

<a id="sym-125922"></a>

## UCompositeLayerPlanarReflection::GetSceneCaptureComponent

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 387 · function

```
UCompositeSceneCapture2DComponent * UCompositeLayerPlanarReflection::GetSceneCaptureComponent() const
```

AST · строки 387–410

```
389 Объявляет — ACompositeActor* CompositeActor = GetTypedOuter<ACompositeActor>();
390 Если (IsValid(CompositeActor))
392   Объявляет — UCompositeSceneCapture2DComponent* CaptureComponent = CompositeActor->FindOrCreateSceneCapture<UCompositeSceneCapture2DComponent>(this);
393   Если (IsValid(CaptureComponent))
395     Записывает в CaptureComponent->CaptureSource значение UE::Composite::Private::GetPlanarReflectionCaptureSource(*CompositeActor, bCustomRenderPass)
396     Записывает в CaptureComponent->bRenderInMainRenderer значение bCustomRenderPass
397     Записывает в CaptureComponent->bMainViewCamera значение false
406   Возвращает CaptureComponent
409 Возвращает nullptr
```

<a id="sym-125923"></a>

## UCompositeLayerPlanarReflection::UpdatePlanarReflectionTransform

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlanarReflection.cpp, строка 412 · function

```
void UCompositeLayerPlanarReflection::UpdatePlanarReflectionTransform(USceneCaptureComponent2D * CaptureComponent)
```

AST · строки 412–472

```
414 Если (!CaptureComponent)
416   Завершает вызов без значения
419 Объявляет — ACompositeActor* CompositeActor = GetTypedOuter<ACompositeActor>();
420 Если (!CompositeActor)
422   Завершает вызов без значения
425 Объявляет — UCameraComponent* CameraComponent = CompositeActor->GetCameraComponent();
426 Объявляет — const UWorld* World = GetWorld();
428 Если (!World)
430   Завершает вызов без значения
433 Объявляет — FMinimalViewInfo ViewInfo;
434 Объявляет — bool bHasEditorViewportView = false;
436 Ветка препроцессора — #if WITH_EDITOR
438   Если (CompositeActor->AllowedViewModes != ECompositeAllowedViewModes::MediaProfileUnknown)
440     Записывает в bHasEditorViewportView значение UE::Composite::Private::TryGetEditorViewportCameraView(*CompositeActor, ViewInfo)
444 Если (!bHasEditorViewportView)
446   Если (!CameraComponent)
448     Завершает вызов без значения
451   Вызывает CameraComponent->GetCameraView(World->DeltaTimeSeconds, ViewInfo)
455 Объявляет — float DistanceAboveGround = ViewInfo.Location.Z - PlaneHeight;
456 Записывает в ViewInfo.Location.Z значение PlaneHeight - DistanceAboveGround
459 Записывает в ViewInfo.Rotation.Pitch значение -ViewInfo.Rotation.Pitch
460 Записывает в ViewInfo.Rotation.Roll значение -ViewInfo.Rotation.Roll
462 Вызывает CaptureComponent->SetCameraView(ViewInfo)
470 Записывает в CaptureComponent->bUseCustomProjectionMatrix значение true
471 Записывает в CaptureComponent->CustomProjectionMatrix значение ViewInfo.CalculateProjectionMatrix()
```

<a id="sym-125924"></a>

## UE::Composite::Private::SetCompositeMeshVisibility

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 47 · function

```
void UE::Composite::Private::SetCompositeMeshVisibility(UPrimitiveComponent & InPrimitive,bool bNewVisibility)
```

AST · строки 47–54

```
49 Если (InPrimitive.GetVisibleFlag() != bNewVisibility)
51   Вызывает InPrimitive.Modify()
52   Вызывает InPrimitive.SetVisibility(bNewVisibility)
```

<a id="sym-125925"></a>

## UE::Composite::Private::HandleRemovedCompositeMeshes

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 57 · function

```
void UE::Composite::Private::HandleRemovedCompositeMeshes(TConstArrayView<TSoftObjectPtr<AActor>> InPreEditMeshes,TConstArrayView<TSoftObjectPtr<AActor>> InPostEditMeshes,bool bInControlMeshVisibility)
```

AST · строки 57–84

```
59 Перебор — for (const TSoftObjectPtr<AActor>& PreEditMesh : InPreEditMeshes)
61   Если (!PreEditMesh.IsValid())
63     Переходит к следующей итерации — continue;
66   Если (!InPostEditMeshes.Contains(PreEditMesh))
68     Перебор — for (UActorComponent* Component : PreEditMesh->GetComponents())
70       Объявляет — UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Component);
72       Если (IsValid(PrimitiveComponent))
74         Вызывает PrimitiveComponent->RemoveUserDataOfClass(UCompositeAssetUserData::StaticClass())
76         Если (bInControlMeshVisibility)
78           Вызывает SetCompositeMeshVisibility(*PrimitiveComponent, true)
```

<a id="sym-125926"></a>

## UE::Composite::Private::RemoveCompositeAllAssetUserData

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 87 · function

```
void UE::Composite::Private::RemoveCompositeAllAssetUserData(TConstArrayView<TSoftObjectPtr<AActor>> InMeshes)
```

AST · строки 87–107

```
89 Перебор — for (const TSoftObjectPtr<AActor>& Mesh : InMeshes)
91   Если (!Mesh.IsValid())
93     Переходит к следующей итерации — continue;
96   Перебор — for (UActorComponent* Component : Mesh->GetComponents())
98     Если (UPrimitiveComponent* PrimitiveComponent = Cast<UPrimitiveComponent>(Component))
100       Если (IsValid(PrimitiveComponent))
102         Вызывает PrimitiveComponent->RemoveUserDataOfClass(UCompositeAssetUserData::StaticClass())
```

<a id="sym-125927"></a>

## UE::Composite::Private::FindPrimitiveReferences

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 109 · function

```
FCompositeMeshPrimitiveReference * UE::Composite::Private::FindPrimitiveReferences(TArray<FCompositeMeshPrimitiveReference> & PrimitiveReferences,const TSoftObjectPtr<AActor> & InActor)
```

AST · строки 109–115

```
111 Возвращает PrimitiveReferences.FindByPredicate([&InActor](const FCompositeMeshPrimitiveReference& Item) { return Item.CompositeMeshActor == InActor; })
```

<a id="sym-125928"></a>

## UE::Composite::Private::FindPrimitiveReferences::__anon6a7bc4350102

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 112 · function

```
UE::Composite::Private::FindPrimitiveReferences::__anon6a7bc4350102(const FCompositeMeshPrimitiveReference& Item)
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [&InActor]
113 Возвращает Item.CompositeMeshActor == InActor
```

<a id="sym-125929"></a>

## UE::Composite::Private::FindPrimitiveReferences

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 117 · function

```
const FCompositeMeshPrimitiveReference * UE::Composite::Private::FindPrimitiveReferences(const TArray<FCompositeMeshPrimitiveReference> & PrimitiveReferences,const TSoftObjectPtr<AActor> & InActor)
```

AST · строки 117–123

```
119 Возвращает PrimitiveReferences.FindByPredicate([&InActor](const FCompositeMeshPrimitiveReference& Item) { return Item.CompositeMeshActor == InActor; })
```

<a id="sym-125930"></a>

## UE::Composite::Private::FindPrimitiveReferences::__anon6a7bc4350202

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 120 · function

```
UE::Composite::Private::FindPrimitiveReferences::__anon6a7bc4350202(const FCompositeMeshPrimitiveReference& Item)
```

Лямбда AST · строки 120–122

```
119 Захват лямбды — [&InActor]
121 Возвращает Item.CompositeMeshActor == InActor
```

<a id="sym-125931"></a>

## UE::Composite::Private::CleanUpPrimitiveReference

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 125 · function

```
void UE::Composite::Private::CleanUpPrimitiveReference(FCompositeMeshPrimitiveReference & PrimitiveReference)
```

AST · строки 125–138

```
128 Если (!PrimitiveReference.CompositeMeshActor.IsValid())
130   Завершает вызов без значения
133 Объявляет — TInlineComponentArray<UPrimitiveComponent*> PrimComponents(PrimitiveReference.CompositeMeshActor.Get());
134 Вызывает PrimitiveReference.CompositeMeshPrimitives.RemoveAll([&PrimComponents](const TSoftObjectPtr<UPrimitiveComponent>& Primitive) { return !Primitive.IsValid() || !PrimComponents.Contains(Primitive.Get()); })
```

<a id="sym-125932"></a>

## UE::Composite::Private::CleanUpPrimitiveReference::__anon6a7bc4350302

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 135 · function

```
UE::Composite::Private::CleanUpPrimitiveReference::__anon6a7bc4350302(const TSoftObjectPtr<UPrimitiveComponent>& Primitive)
```

Лямбда AST · строки 135–137

```
134 Захват лямбды — [&PrimComponents]
136 Возвращает !Primitive.IsValid() || !PrimComponents.Contains(Primitive.Get())
```

<a id="sym-125933"></a>

## UE::Composite::Private::GetTextureSize

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 141 · function

```
FIntPoint UE::Composite::Private::GetTextureSize(const UTexture * InTexture)
```

AST · строки 141–167

```
143 Если (const UMediaTexture* MediaTexture = Cast<UMediaTexture>(InTexture))
145   Объявляет — const int32 Width = MediaTexture->GetWidth();
146   Объявляет — const int32 Height = MediaTexture->GetHeight();
148   Если (Width > 0 && Height > 0)
150     Возвращает FIntPoint(Width, Height)
153 Иначе
153   Если (const UTexture2D* Texture2D = Cast<UTexture2D>(InTexture))
155     Возвращает FIntPoint(Texture2D->GetSizeX(), Texture2D->GetSizeY())
157   Иначе
157     Если (const UTexture2DDynamic* Texture2DDynamic = Cast<UTexture2DDynamic>(InTexture))
159       Возвращает FIntPoint(Texture2DDynamic->SizeX, Texture2DDynamic->SizeY)
161     Иначе
161       Если (const UTextureRenderTarget2D* RenderTarget2D = Cast<UTextureRenderTarget2D>(InTexture))
163         Возвращает FIntPoint(RenderTarget2D->SizeX, RenderTarget2D->SizeY)
166 Возвращает FCompositeRenderTargetPool::DefaultSize
```

<a id="sym-125934"></a>

## UCompositeLayerPlate::UCompositeLayerPlate

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 172 · function

```
UCompositeLayerPlate::UCompositeLayerPlate(const FObjectInitializer & ObjectInitializer)
```

AST · строки 172–200

```
173 Инициализирует — : Super(ObjectInitializer)
175 Объявляет — static ConstructorHelpers::FObjectFinder<UTexture2D> DefaultMediaTexture = TEXT("/Composite/Textures/T_Composite_SMPTE_Color_Bars_16x9.T_Composite_SMPTE_Color_Bars_16x9");
177 Записывает в Texture значение Cast<UTexture>(DefaultMediaTexture.Object)
178 Записывает в bIsHoldoutEnabled значение true
179 Записывает в bControlMeshVisibility значение true
180 Записывает в PlateMode значение ECompositePlateMode::CompositeMesh
181 Записывает в Operation значение ECompositeCoreMergeOp::Over
184 Вызывает ScenePasses.Add(CreateDefaultSubobject<UCompositePassDistortion>(TEXT("CompositeUndistortScenePass")))
187 Записывает в OverscanPass значение CreateDefaultSubobject<UCompositePassTransform2D>(TEXT("CompositeOverscanPass"))
188 Записывает в OverscanPass->ScaleMode значение ECompositePassScaleMode::None
189 Записывает в OverscanPass->bRemoveOverscan значение true
191 Ветка препроцессора — #if WITH_EDITOR
193   Если (!HasAnyFlags(RF_ClassDefaultObject))
196     Вызывает FEditorDelegates::PreSaveWorldWithContext.AddUObject(this, &UCompositeLayerPlate::OnPreSaveWorld)
197     Вызывает FEditorDelegates::PostSaveWorldWithContext.AddUObject(this, &UCompositeLayerPlate::OnPostSaveWorld)
```

<a id="sym-125935"></a>

## UCompositeLayerPlate::~UCompositeLayerPlate

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 202 · prototype

```
UCompositeLayerPlate::~UCompositeLayerPlate()
```

Явное объявление · строки 202–202

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-125936"></a>

## UCompositeLayerPlate::SetIsEnabled

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 204 · function

```
void UCompositeLayerPlate::SetIsEnabled(bool bInEnabled)
```

AST · строки 204–209

```
206 Вызывает Super::SetIsEnabled(bInEnabled)
208 Вызывает PropagateStateChange(bInEnabled ? ECompositeStateChangeType::Activate : ECompositeStateChangeType::Deactivate, GetWorld())
```

<a id="sym-125937"></a>

## UCompositeLayerPlate::Tick

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 211 · function

```
void UCompositeLayerPlate::Tick(float DeltaTime)
```

AST · строки 211–259

```
213 Если (!IsRendering())
215   Завершает вызов без значения
218 Если (SpawnableBindings.TickResolveStale(CompositeMeshes, GetTickableGameObjectWorld(), GetUniqueID()))
220   Вызывает UpdateCompositeMeshes()
224 Вызывает TryRegisterCompositePrimitives(GetPrimitives())
227 Объявляет — const int32 NumValidMediaPasses = GetValidPassesNum(MediaPasses) + ((bRemoveOverscan && IsValid(OverscanPass) && OverscanPass->GetIsActive()) ? 1 : 0);
229 Объявляет — const int32 NumValidScenePasses = GetValidPassesNum(ScenePasses);
230 Объявляет — bool bPassesHaveChanged = false;
232 Если (NumValidMediaPasses != CachedValidMediaPasses)
234   Если (NumValidMediaPasses == 0)
236     Вызывает FCompositeRenderTargetPool::Get().ReleaseTarget(MediaRenderTarget)
239   Записывает в CachedValidMediaPasses значение NumValidMediaPasses
240   Записывает в bPassesHaveChanged значение true
243 Если (NumValidScenePasses != CachedValidScenePasses)
245   Если (NumValidScenePasses == 0)
247     Вызывает FCompositeRenderTargetPool::Get().ReleaseTarget(SceneRenderTarget)
250   Записывает в CachedValidScenePasses значение NumValidScenePasses
251   Записывает в bPassesHaveChanged значение true
254 Если (bPassesHaveChanged || bRebindRenderTarget)
256   Записывает в bRebindRenderTarget значение false
257   Вызывает UpdateCompositeMeshes()
```

<a id="sym-125938"></a>

## UCompositeLayerPlate::GetTickableTickType

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 261 · function

```
ETickableTickType UCompositeLayerPlate::GetTickableTickType() const
```

AST · строки 261–264

```
263 Возвращает HasAnyFlags(RF_ClassDefaultObject) ? ETickableTickType::Never : ETickableTickType::Conditional
```

<a id="sym-125939"></a>

## UCompositeLayerPlate::IsTickable

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 266 · function

```
bool UCompositeLayerPlate::IsTickable() const
```

AST · строки 266–272

```
268 Объявляет — ACompositeActor* CompositeActor = GetTypedOuter<ACompositeActor>();
271 Возвращает IsValid(CompositeActor) && !CompositeActor->HasAnyFlags(RF_ClassDefaultObject)
```

<a id="sym-125940"></a>

## UCompositeLayerPlate::GetTickableGameObjectWorld

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 274 · function

```
UWorld * UCompositeLayerPlate::GetTickableGameObjectWorld() const
```

Возвращает результат GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 274–277

```
276 Возвращает GetWorld()
```

<a id="sym-125941"></a>

## UCompositeLayerPlate::GetStatId

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 279 · function

```
TStatId UCompositeLayerPlate::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UCompositeLayerPlate, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 279–282

```
281 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UCompositeLayerPlate, STATGROUP_Tickables)
```

<a id="sym-125942"></a>

## UCompositeLayerPlate::PostLoad

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 284 · function

```
void UCompositeLayerPlate::PostLoad()
```

AST · строки 284–293

```
286 Вызывает Super::PostLoad()
288 Если (!HasAnyFlags(RF_ClassDefaultObject))
290   Вызывает UpdateCompositeMeshes()
291   Вызывает TryOpenMediaProfileSource()
```

<a id="sym-125943"></a>

## UCompositeLayerPlate::OnRemoved

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 295 · function

```
void UCompositeLayerPlate::OnRemoved(ACompositeActor * LastOwner)
```

AST · строки 295–303

```
297 Вызывает FCompositeRenderTargetPool::Get().ReleaseTarget(MediaRenderTarget)
298 Вызывает FCompositeRenderTargetPool::Get().ReleaseTarget(SceneRenderTarget)
300 Вызывает TryCloseMediaProfileSource()
302 Вызывает PropagateStateChange(ECompositeStateChangeType::Release, LastOwner ? LastOwner->GetWorld() : nullptr)
```

<a id="sym-125944"></a>

## UCompositeLayerPlate::OnRenderingStateChange

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 305 · function

```
void UCompositeLayerPlate::OnRenderingStateChange(ECompositeStateChangeType ChangeType)
```

AST · строки 305–308

```
307 Вызывает PropagateStateChange(ChangeType, GetWorld())
```

<a id="sym-125945"></a>

## UCompositeLayerPlate::BeginDestroy

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 310 · function

```
void UCompositeLayerPlate::BeginDestroy()
```

AST · строки 310–324

```
312 Вызывает Super::BeginDestroy()
314 Ветка препроцессора — #if WITH_EDITOR
316   Если (!HasAnyFlags(RF_ClassDefaultObject))
318     Вызывает FEditorDelegates::PreSaveWorldWithContext.RemoveAll(this)
319     Вызывает FEditorDelegates::PostSaveWorldWithContext.RemoveAll(this)
323 Вызывает OnRemoved(GetTypedOuter<ACompositeActor>())
```

<a id="sym-125946"></a>

## UCompositeLayerPlate::GetCompositeMeshes

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 326 · function

```
const TArray<TSoftObjectPtr<AActor>> UCompositeLayerPlate::GetCompositeMeshes() const
```

AST · строки 326–329

```
328 Возвращает CompositeMeshes
```

<a id="sym-125947"></a>

## UCompositeLayerPlate::SetCompositeMeshes

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 331 · function

```
void UCompositeLayerPlate::SetCompositeMeshes(TArray<TSoftObjectPtr<AActor>> InCompositeMeshes)
```

AST · строки 331–336

```
333 Вызывает SpawnableBindings.CachePreEditState(CompositeMeshes)
334 Вызывает SetCompositeMeshesInternal(MoveTemp(InCompositeMeshes))
335 Вызывает SpawnableBindings.SyncOnPropertyChange(CompositeMeshes, GetWorld())
```

<a id="sym-125948"></a>

## UCompositeLayerPlate::SetCompositeMeshesInternal

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 338 · function

```
void UCompositeLayerPlate::SetCompositeMeshesInternal(TArray<TSoftObjectPtr<AActor>> InCompositeMeshes)
```

AST · строки 338–355

```
341 Вызывает UE::Composite::Private::HandleRemovedCompositeMeshes(CompositeMeshes, InCompositeMeshes, bControlMeshVisibility)
343 Записывает в CompositeMeshes значение MoveTemp(InCompositeMeshes)
345 Вызывает CompositeMeshPrimitives.Empty()
346 Перебор — for (const TSoftObjectPtr<AActor>& Actor : CompositeMeshes)
348   Объявляет — FCompositeMeshPrimitiveReference NewPrimitiveReference;
349   Записывает в NewPrimitiveReference.CompositeMeshActor значение Actor
351   Вызывает CompositeMeshPrimitives.Add(NewPrimitiveReference)
354 Вызывает UpdateCompositeMeshes()
```

<a id="sym-125949"></a>

## UCompositeLayerPlate::SetPlateMode

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 357 · function

```
void UCompositeLayerPlate::SetPlateMode(ECompositePlateMode InPlateMode)
```

Выполняет присваивание PlateMode из InPlateMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 357–360

```
359 Записывает в PlateMode значение InPlateMode
```

<a id="sym-125950"></a>

## UCompositeLayerPlate::SetIsHoldoutEnabled

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 362 · function

```
void UCompositeLayerPlate::SetIsHoldoutEnabled(bool bInIsHoldoutEnabled)
```

AST · строки 362–370

```
364 Записывает в bIsHoldoutEnabled значение bInIsHoldoutEnabled
366 Если (!bIsHoldoutEnabled)
368   Вызывает UnregisterCompositePrimitives(GetPrimitives())
```

<a id="sym-125951"></a>

## UCompositeLayerPlate::SetControlMeshVisibility

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 372 · function

```
void UCompositeLayerPlate::SetControlMeshVisibility(bool bInControlMeshVisibility)
```

AST · строки 372–383

```
374 Записывает в bControlMeshVisibility значение bInControlMeshVisibility
376 Если (!bControlMeshVisibility)
378   Перебор — for (UPrimitiveComponent* Primitive : GetPrimitives())
380     Вызывает UE::Composite::Private::SetCompositeMeshVisibility(*Primitive, true)
```

<a id="sym-125952"></a>

## UCompositeLayerPlate::GetCompositeTexture

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 385 · function

```
UTexture * UCompositeLayerPlate::GetCompositeTexture() const
```

AST · строки 385–401

```
387 Если (CachedValidScenePasses > 0)
389   Возвращает GetOrCreateRenderTarget(SceneRenderTarget).Get()
391 Иначе
391   Если (CachedValidMediaPasses > 0)
393     Возвращает GetOrCreateRenderTarget(MediaRenderTarget).Get()
395   Иначе
395     Если (IsValid(Texture))
397       Возвращает Texture.Get()
400 Возвращает nullptr
```

<a id="sym-125953"></a>

## UCompositeLayerPlate::CanEditChange

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 404 · function

```
bool UCompositeLayerPlate::CanEditChange(const FProperty * InProperty) const
```

AST · строки 404–422

```
406 Объявляет — bool bIsEditable = Super::CanEditChange(InProperty);
408 Если (bIsEditable && InProperty)
410   Объявляет — const FName PropertyName = InProperty->GetFName();
412   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bIsHoldoutEnabled))
414     Если (CompositeMeshes.IsEmpty())
416       Записывает в bIsEditable значение false
421 Возвращает bIsEditable
```

<a id="sym-125954"></a>

## UCompositeLayerPlate::PreEditChange

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 424 · function

```
void UCompositeLayerPlate::PreEditChange(FProperty * PropertyThatWillChange)
```

AST · строки 424–446

```
426 Вызывает Super::PreEditChange(PropertyThatWillChange)
428 Если (!PropertyThatWillChange)
430   Завершает вызов без значения
433 Объявляет — const FName PropertyName = PropertyThatWillChange->GetFName();
435 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, CompositeMeshes))
437   Записывает в PreEditCompositeMeshes значение CompositeMeshes
438   Вызывает SpawnableBindings.CachePreEditState(CompositeMeshes)
440   Вызывает UnregisterCompositePrimitives(GetPrimitives())
442 Иначе
442   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, Texture))
444     Вызывает TryCloseMediaProfileSource()
```

<a id="sym-125955"></a>

## UCompositeLayerPlate::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 448 · function

```
void UCompositeLayerPlate::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 448–528

```
450 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
452 Объявляет — const FName PropertyName = PropertyChangedEvent.GetMemberPropertyName();
454 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bIsEnabled))
456   Вызывает SetIsEnabled(bIsEnabled)
458 Иначе
458   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, CompositeMeshes))
460     Объявляет — const bool bChangeWasRemoval = PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayRemove || PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayClear;
463     Если (bChangeWasRemoval)
465       Вызывает CompositeMeshPrimitives.RemoveAll([this](const FCompositeMeshPrimitiveReference& Item) { return !CompositeMeshes.Contains(Item.CompositeMeshActor); })
470       Вызывает UE::Composite::Private::HandleRemovedCompositeMeshes(PreEditCompositeMeshes, CompositeMeshes, bControlMeshVisibility)
472     Иначе
474       Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayAdd || PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet || PropertyChangedEvent.ChangeType == EPropertyChangeType::ResetToDefault)
478         Объявляет — const int32 AlteredIndex = PropertyChangedEvent.GetArrayIndex(PropertyName.ToString());
479         Если (CompositeMeshes.IsValidIndex(AlteredIndex))
481           Объявляет — TSoftObjectPtr<AActor>& NewCompositeMesh = CompositeMeshes[AlteredIndex];
483           Если (IsCompositeMeshActorAlreadyInUse(NewCompositeMesh))
485             Объявляет — FNotificationInfo NotifyInfo(LOCTEXT("CompositeMeshAlreadyInUse", "The composite mesh is already in use by another layer."));
486             Записывает в NotifyInfo.ExpireDuration значение 4.0f
487             Вызывает FSlateNotificationManager::Get().AddNotification(NotifyInfo)->SetCompletionState(SNotificationItem::CS_Fail)
489             Записывает в NewCompositeMesh значение nullptr
491           Иначе
493             Объявляет — FCompositeMeshPrimitiveReference* PrimitiveReference = UE::Composite::Private::FindPrimitiveReferences(CompositeMeshPrimitives, NewCompositeMesh);
494             Если (!PrimitiveReference)
496               Объявляет — FCompositeMeshPrimitiveReference NewPrimitiveReference;
497               Записывает в NewPrimitiveReference.CompositeMeshActor значение NewCompositeMesh
499               Вызывает CompositeMeshPrimitives.Add(NewPrimitiveReference)
506     Вызывает SpawnableBindings.SyncOnPropertyChange(CompositeMeshes, GetWorld())
509     Вызывает TryRegisterCompositePrimitives(GetPrimitives())
511     Вызывает PreEditCompositeMeshes.Reset()
513   Иначе
513     Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, Texture))
515       Вызывает TryOpenMediaProfileSource()
517     Иначе
517       Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bIsHoldoutEnabled))
519         Вызывает SetIsHoldoutEnabled(bIsHoldoutEnabled)
521       Иначе
521         Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bControlMeshVisibility))
523           Вызывает SetControlMeshVisibility(bControlMeshVisibility)
527 Вызывает UpdateCompositeMeshes()
```

<a id="sym-125956"></a>

## UCompositeLayerPlate::PostEditChangeProperty::__anon6a7bc4350402

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 466 · function

```
UCompositeLayerPlate::PostEditChangeProperty::__anon6a7bc4350402(const FCompositeMeshPrimitiveReference& Item)
```

Лямбда AST · строки 466–468

```
465 Захват лямбды — [this]
467 Возвращает !CompositeMeshes.Contains(Item.CompositeMeshActor)
```

<a id="sym-125957"></a>

## UCompositeLayerPlate::PostTransacted

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 530 · function

```
void UCompositeLayerPlate::PostTransacted(const FTransactionObjectEvent & InTransactionEvent)
```

AST · строки 530–562

```
532 Вызывает Super::PostTransacted(InTransactionEvent)
534 Если (InTransactionEvent.HasPropertyChanges())
536   Объявляет — const TArray<FName>& ChangedProperties = InTransactionEvent.GetChangedProperties();
538   Если ( ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(ThisClass, Texture)))
540     Если (InTransactionEvent.GetEventType() == ETransactionObjectEventType::UndoRedo)
545       Вызывает TryCloseMediaProfileSource()
546       Вызывает TryOpenMediaProfileSource()
552       Вызывает FCompositeRenderTargetPool::Get().ReleaseAssigneeTargets(this)
555     Вызывает UpdateCompositeMeshes()
557   Иначе
557     Если (ChangedProperties.Contains(GET_MEMBER_NAME_CHECKED(ThisClass, CompositeMeshes)))
559       Вызывает UpdateCompositeMeshes()
```

<a id="sym-125958"></a>

## UCompositeLayerPlate::FindLastValidPassIndex

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 566 · function

```
int32 UCompositeLayerPlate::FindLastValidPassIndex(TArrayView<const TObjectPtr<UCompositePassBase>> InPasses) const
```

AST · строки 566–582

```
568 Объявляет — int32 LastValidPassIndex = INDEX_NONE;
571 Цикл — for (int32 PassIndex = InPasses.Num() - 1; PassIndex >= 0; --PassIndex)
573   Объявляет — const TObjectPtr<UCompositePassBase>& Pass = InPasses[PassIndex];
575   Если (IsValid(Pass) && Pass->GetIsActive())
577     Записывает в LastValidPassIndex значение PassIndex
581 Возвращает LastValidPassIndex
```

<a id="sym-125959"></a>

## UCompositeLayerPlate::AddPreprocessingPasses

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 584 · function

```
UE::CompositeCore::ResourceId UCompositeLayerPlate::AddPreprocessingPasses(FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator,TArrayView<const TObjectPtr<UCompositePassBase>> InPasses,UE::CompositeCore::ResourceId TextureId,UE::CompositeCore::ResourceId OriginalTextureId,TFunction<TObjectPtr<UTextureRenderTarget2D> ()> GetRenderTargetFn) const
```

AST · строки 584–650

```
593 Объявляет — using namespace UE::CompositeCore;
595 Если (InPasses.IsEmpty())
597   Возвращает TextureId
600 Объявляет — ResourceId OutputTextureId = TextureId;
601 Объявляет — bool bIsFirstValidPass = true;
602 Объявляет — const int32 LastValidPassIndex = FindLastValidPassIndex(InPasses);
605 Цикл — for (int32 PassIndex = InPasses.Num() - 1; PassIndex >= 0; --PassIndex)
607   Объявляет — const TObjectPtr<UCompositePassBase>& Prepass = InPasses[PassIndex];
609   Если (!IsValid(Prepass) || !Prepass->GetIsActive())
611     Переходит к следующей итерации — continue;
614   Объявляет — FPassInputDecl PassInput;
616   Если (bIsFirstValidPass)
618     Записывает в PassInput значение MakeExternalInput(TextureId)
619     Записывает в bIsFirstValidPass значение false
621   Иначе
624     Записывает в PassInput значение MakeInternalInput()
627   Объявляет — FCompositeCorePassProxy* PrepassProxy = Prepass->GetProxy(PassInput, InContext, InFrameAllocator);
628   Если (PrepassProxy != nullptr)
630     Если (PassIndex == LastValidPassIndex)
632       Объявляет — FResourceMetadata Metadata = {};
633       Записывает в Metadata.bDistorted значение true
634       Записывает в Metadata.DebugName значение TEXT("CompositePlateTex")
635       Если (IsValid(Texture))
637         Записывает в Metadata.Filter значение (Texture->Filter == TF_Nearest) ? SF_Point : SF_Bilinear
640       Записывает в OutputTextureId значение InContext.FindOrCreateExternalTexture(GetRenderTargetFn(), Metadata)
642       Вызывает PrepassProxy->DeclarePrimaryOutputOverride(OutputTextureId)
645     Вызывает InContext.PreprocessingPasses.FindOrAdd(OriginalTextureId).Add(PrepassProxy)
649 Возвращает OutputTextureId
```

<a id="sym-125960"></a>

## UCompositeLayerPlate::GetProxy

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 652 · function

```
FCompositeCorePassProxy * UCompositeLayerPlate::GetProxy(const UE::CompositeCore::FPassInputDecl &,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

AST · строки 652–758

```
654 Объявляет — using namespace UE::CompositeCore;
655 Объявляет — using namespace UE::Composite::Private;
658 Объявляет — ResourceId TextureId = ResourceId::BuiltInEmpty;
660 Если (IsValid(Texture))
663   Объявляет — FResourceMetadata Metadata = {};
664   Записывает в Metadata.bDistorted значение true
665   Записывает в Metadata.DebugName значение TEXT("CompositePlateTex")
666   Записывает в Metadata.Filter значение (Texture->Filter == TF_Nearest) ? SF_Point : SF_Bilinear
668   Записывает в TextureId значение InContext.FindOrCreateExternalTexture(Texture, Metadata)
670   Объявляет — const ResourceId OriginalTextureId = TextureId;
672   Объявляет — const bool bImplicitOverscanRemoval = bRemoveOverscan && IsValid(OverscanPass) && OverscanPass->GetIsActive();
674   Объявляет — TGuardValue<bool> PreprocessingGuard(InContext.bIsPreprocessing, true);
676   Если (bImplicitOverscanRemoval)
680     Объявляет — TArray<TObjectPtr<UCompositePassBase>> AllMediaPasses;
681     Вызывает AllMediaPasses.Reserve(MediaPasses.Num() + 1)
682     Вызывает AllMediaPasses.Append(MediaPasses)
683     Вызывает AllMediaPasses.Add(OverscanPass)
685     Записывает в TextureId значение AddPreprocessingPasses(InContext, InFrameAllocator, AllMediaPasses, TextureId, OriginalTextureId, [this]() -> TObjectPtr<UTextureRenderTarget2D> { return GetOrCreateRenderTarget(MediaRenderTarget); } )
692   Иначе
695     Записывает в TextureId значение AddPreprocessingPasses(InContext, InFrameAllocator, MediaPasses, TextureId, OriginalTextureId, [this]() -> TObjectPtr<UTextureRenderTarget2D> { return GetOrCreateRenderTarget(MediaRenderTarget); } )
704   Вызывает AddPreprocessingPasses(InContext, InFrameAllocator, ScenePasses, TextureId, OriginalTextureId, [this]() -> TObjectPtr<UTextureRenderTarget2D> { return GetOrCreateRenderTarget(SceneRenderTarget); } )
712 Объявляет — const bool bActiveCompositeMeshes = GetValidPrimitivesNum() > 0;
714 Объявляет — FPassInputDecl PassInput;
716 Если (bActiveCompositeMeshes)
718   Выбор ветви — switch (PlateMode)
720     Ветка ECompositePlateMode::Texture
727       Объявляет — FTranslucencyPassProxy* AlphaPassProxy = InFrameAllocator.Create<FTranslucencyPassProxy>(FPassInputDeclArray{ MakeExternalInput(TextureId) });
728       Записывает в AlphaPassProxy->PremultOp значение ECompositeAlphaPremultiplication::Unpremultiply
729       Записывает в AlphaPassProxy->OverrideOutputAlpha значение ECompositeAlphaOverride::One
731       Записывает в PassInput значение MakePassInput(AlphaPassProxy)
733       Выходит из ближайшего цикла или switch — break;
735     Ветка ECompositePlateMode::CompositeMesh
737       Записывает в PassInput значение MakeExternalInput(ResourceId::BuiltInCRP)
738       Выходит из ближайшего цикла или switch — break;
740     Ветка default
741       Вызывает checkNoEntry()
742       Выходит из ближайшего цикла или switch — break;
745 Иначе
747   Записывает в PassInput значение MakeExternalInput(TextureId)
750 Вызывает AddChildPasses(PassInput, InContext, InFrameAllocator, LayerPasses)
752 Объявляет — FPassInputDeclArray Inputs;
753 Вызывает Inputs.SetNum(FixedNumLayerInputs)
754 Записывает в Inputs[0] значение PassInput
755 Записывает в Inputs[1] значение GetDefaultSecondInput(InContext)
757 Возвращает InFrameAllocator.Create<FMergePassProxy>(MoveTemp(Inputs), GetMergeOperation(InContext), TEXT("Plate"), ELensDistortionHandling::Enabled, bUltimatteBlend)
```

<a id="sym-125961"></a>

## UCompositeLayerPlate::GetProxy::__anon6a7bc4350502

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 687 · function

```
TObjectPtr<UTextureRenderTarget2D> UCompositeLayerPlate::GetProxy::__anon6a7bc4350502()
```

Лямбда AST · строки 687–689

```
686 Захват лямбды — [this]
688 Возвращает GetOrCreateRenderTarget(MediaRenderTarget)
```

<a id="sym-125962"></a>

## UCompositeLayerPlate::GetProxy::__anon6a7bc4350602

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 697 · function

```
TObjectPtr<UTextureRenderTarget2D> UCompositeLayerPlate::GetProxy::__anon6a7bc4350602()
```

Лямбда AST · строки 697–699

```
696 Захват лямбды — [this]
698 Возвращает GetOrCreateRenderTarget(MediaRenderTarget)
```

<a id="sym-125963"></a>

## UCompositeLayerPlate::GetProxy::__anon6a7bc4350702

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 706 · function

```
TObjectPtr<UTextureRenderTarget2D> UCompositeLayerPlate::GetProxy::__anon6a7bc4350702()
```

Лямбда AST · строки 706–708

```
705 Захват лямбды — [this]
707 Возвращает GetOrCreateRenderTarget(SceneRenderTarget)
```

<a id="sym-125964"></a>

## UCompositeLayerPlate::AppendIncludedPrimitivesForActor

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 760 · function

```
void UCompositeLayerPlate::AppendIncludedPrimitivesForActor(const TSoftObjectPtr<AActor> & InActor,TArray<UPrimitiveComponent * > & OutPrimitiveComponents) const
```

AST · строки 760–772

```
762 Если (const FCompositeMeshPrimitiveReference* PrimitiveReference = UE::Composite::Private::FindPrimitiveReferences(CompositeMeshPrimitives, InActor))
764   Перебор — for (const TSoftObjectPtr<UPrimitiveComponent>& PrimitiveComponent : PrimitiveReference->CompositeMeshPrimitives)
766     Если (PrimitiveComponent.IsValid())
768       Вызывает OutPrimitiveComponents.Add(PrimitiveComponent.Get())
```

<a id="sym-125965"></a>

## UCompositeLayerPlate::AppendPrimitivesForActor

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 774 · function

```
void UCompositeLayerPlate::AppendPrimitivesForActor(const TSoftObjectPtr<AActor> & InActor,TArray<UPrimitiveComponent * > & OutPrimitiveComponents) const
```

AST · строки 774–795

```
776 Объявляет — const int32 StartNum = OutPrimitiveComponents.Num();
777 Вызывает AppendIncludedPrimitivesForActor(InActor, OutPrimitiveComponents)
779 Если (OutPrimitiveComponents.Num() == StartNum)
782   Объявляет — const UCompositeCorePluginSettings* Settings = GetDefault<UCompositeCorePluginSettings>();
783   Вызывает check(Settings)
785   Объявляет — TInlineComponentArray<UPrimitiveComponent*> PrimComponents(InActor.Get());
787   Перебор — for (UPrimitiveComponent* PrimitiveComponent : PrimComponents)
789     Если (Settings->IsAllowedPrimitiveClass(PrimitiveComponent))
791       Вызывает OutPrimitiveComponents.Add(PrimitiveComponent)
```

<a id="sym-125966"></a>

## UCompositeLayerPlate::GetPrimitives

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 797 · function

```
TArray<UPrimitiveComponent * > UCompositeLayerPlate::GetPrimitives() const
```

AST · строки 797–812

```
799 Объявляет — TArray<UPrimitiveComponent*> OutPrimitiveComponents;
801 Перебор — for (const TSoftObjectPtr<AActor>& Actor : CompositeMeshes)
803   Если (!Actor.IsValid())
805     Переходит к следующей итерации — continue;
808   Вызывает AppendPrimitivesForActor(Actor, OutPrimitiveComponents)
811 Возвращает OutPrimitiveComponents
```

<a id="sym-125967"></a>

## UCompositeLayerPlate::GetPrimitivesForActor

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 814 · function

```
TArray<UPrimitiveComponent * > UCompositeLayerPlate::GetPrimitivesForActor(TSoftObjectPtr<AActor> InActor) const
```

AST · строки 814–824

```
816 Если (!InActor.IsValid() || !CompositeMeshes.Contains(InActor))
818   Возвращает TArray<UPrimitiveComponent*>()
821 Объявляет — TArray<UPrimitiveComponent*> OutPrimitiveComponents;
822 Вызывает AppendPrimitivesForActor(InActor, OutPrimitiveComponents)
823 Возвращает OutPrimitiveComponents
```

<a id="sym-125968"></a>

## UCompositeLayerPlate::GetIncludedPrimitivesForActor

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 826 · function

```
TArray<UPrimitiveComponent * > UCompositeLayerPlate::GetIncludedPrimitivesForActor(TSoftObjectPtr<AActor> InActor) const
```

AST · строки 826–836

```
828 Если (!InActor.IsValid() || !CompositeMeshes.Contains(InActor))
830   Возвращает TArray<UPrimitiveComponent*>()
833 Объявляет — TArray<UPrimitiveComponent*> OutPrimitiveComponents;
834 Вызывает AppendIncludedPrimitivesForActor(InActor, OutPrimitiveComponents)
835 Возвращает OutPrimitiveComponents
```

<a id="sym-125969"></a>

## UCompositeLayerPlate::SetPrimitiveIncluded

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 838 · function

```
void UCompositeLayerPlate::SetPrimitiveIncluded(UPrimitiveComponent * InPrimitive,bool bInIncluded)
```

AST · строки 838–917

```
840 Объявляет — AActor* PrimitiveOwner = InPrimitive->GetOwner();
841 Если (!CompositeMeshes.Contains(PrimitiveOwner))
843   Завершает вызов без значения
846 Объявляет — FCompositeMeshPrimitiveReference* PrimitiveReference = UE::Composite::Private::FindPrimitiveReferences(CompositeMeshPrimitives, PrimitiveOwner);
847 Если (!PrimitiveReference)
849   Объявляет — FCompositeMeshPrimitiveReference NewPrimitiveReference;
850   Записывает в NewPrimitiveReference.CompositeMeshActor значение PrimitiveOwner
852   Объявляет — const int32 Index = CompositeMeshPrimitives.Add(NewPrimitiveReference);
853   Записывает в PrimitiveReference значение &CompositeMeshPrimitives[Index]
856 Объявляет — const UCompositeCorePluginSettings* Settings = GetDefault<UCompositeCorePluginSettings>();
857 Вызывает check(Settings)
858 Если (!Settings->IsAllowedPrimitiveClass(InPrimitive))
860   Завершает вызов без значения
864 Если (bInIncluded && PrimitiveReference->CompositeMeshPrimitives.IsEmpty())
866   Объявляет — TArray<UPrimitiveComponent*> AllPrimitives = GetPrimitivesForActor(PrimitiveOwner);
867   Вызывает UnregisterCompositePrimitives(AllPrimitives)
868   Перебор — for (UPrimitiveComponent* Primitive : AllPrimitives)
870     Вызывает PrimitiveReference->CompositeMeshPrimitives.Remove(Primitive)
872     Вызывает Primitive->RemoveUserDataOfClass(UCompositeAssetUserData::StaticClass())
874     Если (bControlMeshVisibility)
876       Вызывает UE::Composite::Private::SetCompositeMeshVisibility(*Primitive, true)
881 Если (bInIncluded && !PrimitiveReference->CompositeMeshPrimitives.Contains(InPrimitive))
883   Вызывает PrimitiveReference->CompositeMeshPrimitives.Add(InPrimitive)
885   Объявляет — UCompositeAssetUserData* AssetUserData = NewObject<UCompositeAssetUserData>(InPrimitive);
886   Вызывает AssetUserData->OnPostEditChangeOwner.BindUObject(this, &UCompositeLayerPlate::UpdatePrimitiveComponent)
887   Вызывает InPrimitive->AddAssetUserData(AssetUserData)
888   Вызывает TryRegisterCompositePrimitives({ InPrimitive })
889   Вызывает UpdatePrimitiveComponent(*InPrimitive)
891 Иначе
891   Если (!bInIncluded && PrimitiveReference->CompositeMeshPrimitives.Contains(InPrimitive))
893     Вызывает UnregisterCompositePrimitives({ InPrimitive })
894     Вызывает PrimitiveReference->CompositeMeshPrimitives.Remove(InPrimitive)
896     Вызывает InPrimitive->RemoveUserDataOfClass(UCompositeAssetUserData::StaticClass())
898     Если (bControlMeshVisibility)
900       Вызывает UE::Composite::Private::SetCompositeMeshVisibility(*InPrimitive, true)
905 Если (!bInIncluded && PrimitiveReference->CompositeMeshPrimitives.IsEmpty())
907   Объявляет — TArray<UPrimitiveComponent*> AllPrimitives = GetPrimitivesForActor(PrimitiveOwner);
908   Вызывает TryRegisterCompositePrimitives(AllPrimitives)
909   Перебор — for (UPrimitiveComponent* Primitive : AllPrimitives)
911     Объявляет — UCompositeAssetUserData* AssetUserData = NewObject<UCompositeAssetUserData>(Primitive);
912     Вызывает AssetUserData->OnPostEditChangeOwner.BindUObject(this, &UCompositeLayerPlate::UpdatePrimitiveComponent)
913     Вызывает Primitive->AddAssetUserData(AssetUserData)
914     Вызывает UpdatePrimitiveComponent(*Primitive)
```

<a id="sym-125970"></a>

## UCompositeLayerPlate::GetValidPrimitivesNum

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 919 · function

```
int32 UCompositeLayerPlate::GetValidPrimitivesNum() const
```

AST · строки 919–961

```
921 Объявляет — const UCompositeCorePluginSettings* Settings = GetDefault<UCompositeCorePluginSettings>();
922 Вызывает check(Settings)
924 Объявляет — int32 Count = 0;
926 Перебор — for (const TSoftObjectPtr<AActor>& Actor : CompositeMeshes)
928   Если (!Actor.IsValid())
930     Переходит к следующей итерации — continue;
935   Объявляет — const FCompositeMeshPrimitiveReference* PrimitiveReference = UE::Composite::Private::FindPrimitiveReferences(CompositeMeshPrimitives, Actor);
936   Если (PrimitiveReference && !PrimitiveReference->CompositeMeshPrimitives.IsEmpty())
938     Перебор — for (const TSoftObjectPtr<UPrimitiveComponent>& PrimitiveComponent : PrimitiveReference->CompositeMeshPrimitives)
940       Если (Settings->IsAllowedPrimitiveClass(PrimitiveComponent.Get()))
942         Операция — ++Count
946   Иначе
948     Объявляет — TInlineComponentArray<UPrimitiveComponent*> PrimComponents(Actor.Get());
950     Перебор — for (UPrimitiveComponent* PrimitiveComponent : PrimComponents)
952       Если (Settings->IsAllowedPrimitiveClass(PrimitiveComponent))
954         Операция — ++Count
960 Возвращает Count
```

<a id="sym-125971"></a>

## UCompositeLayerPlate::GetValidPassesNum

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 963 · function

```
int32 UCompositeLayerPlate::GetValidPassesNum(TArrayView<const TObjectPtr<UCompositePassBase>> InPasses) const
```

AST · строки 963–978

```
965 Объявляет — int32 Count = 0;
967 Цикл — for (int32 Index = 0; Index < InPasses.Num(); ++Index)
969   Объявляет — const TObjectPtr<UCompositePassBase>& Pass = InPasses[Index];
971   Если (IsValid(Pass) && Pass->GetIsActive())
973     Операция — ++Count
977 Возвращает Count
```

<a id="sym-125972"></a>

## UCompositeLayerPlate::TryOpenMediaProfileSource

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 980 · function

```
void UCompositeLayerPlate::TryOpenMediaProfileSource()
```

AST · строки 980–999

```
982 Объявляет — UMediaTexture* MediaTexture = Cast<UMediaTexture>(Texture);
983 Если (!MediaTexture)
985   Завершает вызов без значения
988 Объявляет — UMediaProfile* ActiveMediaProfile = IMediaProfileManager::Get().GetCurrentMediaProfile();
989 Если (!ActiveMediaProfile)
991   Завершает вызов без значения
994 Объявляет — int32 MediaSourceIndex = INDEX_NONE;
995 Если (ActiveMediaProfile->GetPlaybackManager()->IsValidSourceMediaTexture(MediaTexture, MediaSourceIndex))
997   Вызывает ActiveMediaProfile->GetPlaybackManager()->OpenSourceFromIndex(MediaSourceIndex, this)
```

<a id="sym-125973"></a>

## UCompositeLayerPlate::TryCloseMediaProfileSource

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 1001 · function

```
void UCompositeLayerPlate::TryCloseMediaProfileSource()
```

AST · строки 1001–1013

```
1003 Объявляет — UMediaProfile* ActiveMediaProfile = IMediaProfileManager::Get().GetCurrentMediaProfile();
1004 Если (!ActiveMediaProfile)
1006   Завершает вызов без значения
1009 Объявляет — UMediaProfilePlaybackManager::FCloseSourceArgs Args;
1010 Записывает в Args.Consumer значение this
1012 Вызывает ActiveMediaProfile->GetPlaybackManager()->CloseSourcesForConsumer(Args)
```

<a id="sym-125974"></a>

## UCompositeLayerPlate::IsRendering

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 1015 · function

```
bool UCompositeLayerPlate::IsRendering() const
```

AST · строки 1015–1025

```
1017 Если (GetIsEnabled())
1019   Объявляет — const ACompositeActor* CompositeActor = GetTypedOuter<ACompositeActor>();
1021   Возвращает IsValid(CompositeActor) && CompositeActor->IsRendering()
1024 Возвращает false
```

<a id="sym-125975"></a>

## UCompositeLayerPlate::OnPreSaveWorld

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 1028 · function

```
void UCompositeLayerPlate::OnPreSaveWorld(UWorld * InWorld,FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 1028–1044

```
1032 Вызывает UE::Composite::Private::RemoveCompositeAllAssetUserData(CompositeMeshes)
1037 Записывает в PreSaveCompositeMeshPrimitives значение CompositeMeshPrimitives
1040 Перебор — for (FCompositeMeshPrimitiveReference& PrimitiveReference : CompositeMeshPrimitives)
1042   Вызывает UE::Composite::Private::CleanUpPrimitiveReference(PrimitiveReference)
```

<a id="sym-125976"></a>

## UCompositeLayerPlate::OnPostSaveWorld

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 1046 · function

```
void UCompositeLayerPlate::OnPostSaveWorld(UWorld * InWorld,FObjectPostSaveContext ObjectSaveContext)
```

AST · строки 1046–1053

```
1048 Записывает в CompositeMeshPrimitives значение PreSaveCompositeMeshPrimitives
1049 Вызывает PreSaveCompositeMeshPrimitives.Empty()
1051 Объявляет — constexpr bool bRegisterOnly = true;
1052 Вызывает UpdateCompositeMeshes(bRegisterOnly)
```

<a id="sym-125977"></a>

## UCompositeLayerPlate::OverrideTranslucencyConsoleVariables

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 1056 · function

```
void UCompositeLayerPlate::OverrideTranslucencyConsoleVariables(bool bOverride) const
```

AST · строки 1056–1083

```
1058 Объявляет — static TSet<const UCompositeLayerPlate*> ActiveOverrideLayer;
1060 Объявляет — const TCHAR* CVarAutoBeforeDOFName = TEXT("r.Translucency.AutoBeforeDOF");
1061 Объявляет — const TCHAR* CVarHoldoutLocationName = TEXT("r.Translucency.Holdout.Location");
1063 Если (bOverride)
1065   Если (ActiveOverrideLayer.IsEmpty())
1067     Вызывает FCompositeCVarOverrideManager::Get().Override(CVarAutoBeforeDOFName, -1.0f)
1068     Вызывает FCompositeCVarOverrideManager::Get().Override(CVarHoldoutLocationName, 1)
1071   Вызывает ActiveOverrideLayer.Add(this)
1073 Иначе
1075   Объявляет — const int32 NumRemoved = ActiveOverrideLayer.Remove(this);
1077   Если (NumRemoved > 0 && ActiveOverrideLayer.IsEmpty())
1079     Вызывает FCompositeCVarOverrideManager::Get().Restore(CVarAutoBeforeDOFName)
1080     Вызывает FCompositeCVarOverrideManager::Get().Restore(CVarHoldoutLocationName)
```

<a id="sym-125978"></a>

## UCompositeLayerPlate::HasAfterDOFTranslucentMaterial

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 1085 · function

```
bool UCompositeLayerPlate::HasAfterDOFTranslucentMaterial() const
```

AST · строки 1085–1107

```
1087 Объявляет — const TArray<UPrimitiveComponent*> Primitives = GetPrimitives();
1088 Перебор — for (const UPrimitiveComponent* Primitive : Primitives)
1090   Если (!IsValid(Primitive))
1092     Переходит к следующей итерации — continue;
1095   Объявляет — const int32 NumMaterials = Primitive->GetNumMaterials();
1096   Цикл — for (int32 ElementIndex = 0; ElementIndex < NumMaterials; ++ElementIndex)
1098     Объявляет — UMaterialInterface* MaterialInterface = Primitive->GetMaterial(ElementIndex);
1099     Если (IsValid(MaterialInterface) && IsUsingAfterDOFTranslucency(MaterialInterface))
1101       Возвращает true
1106 Возвращает false
```

<a id="sym-125979"></a>

## UCompositeLayerPlate::UpdateTranslucencyOverride

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 1109 · function

```
void UCompositeLayerPlate::UpdateTranslucencyOverride() const
```

AST · строки 1109–1113

```
1111 Объявляет — const bool bNeedsOverride = IsRendering() && HasAfterDOFTranslucentMaterial();
1112 Вызывает OverrideTranslucencyConsoleVariables(bNeedsOverride)
```

<a id="sym-125980"></a>

## UCompositeLayerPlate::IsUsingAfterDOFTranslucency

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 1115 · function

```
bool UCompositeLayerPlate::IsUsingAfterDOFTranslucency(UMaterialInterface * MaterialInterface) const
```

AST · строки 1115–1129

```
1117 Если (IsTranslucentBlendMode(*MaterialInterface))
1119   Если (FMaterialResource* Resource = MaterialInterface->GetMaterialResource(GMaxRHIShaderPlatform))
1121     Если (Resource->IsTranslucencyAfterDOFEnabled())
1123       Возвращает true
1128 Возвращает false
```

<a id="sym-125981"></a>

## UCompositeLayerPlate::TryRegisterCompositePrimitives

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 1131 · function

```
void UCompositeLayerPlate::TryRegisterCompositePrimitives(const TArray<UPrimitiveComponent * > & InPrimitives,const UWorld * SourceWorld) const
```

AST · строки 1131–1159

```
1133 Если (!IsRendering())
1135   Завершает вызов без значения
1138 Если (bIsHoldoutEnabled)
1140   Перебор — for (UPrimitiveComponent* Primitive : InPrimitives)
1142     Если (Primitive && !Primitive->bHoldout)
1144       Вызывает Primitive->Modify()
1145       Вызывает Primitive->SetHoldout(true)
1150 Если (PlateMode == ECompositePlateMode::CompositeMesh)
1152   Объявляет — UCompositeWorldSubsystem* Subsystem = UWorld::GetSubsystem<UCompositeWorldSubsystem>(SourceWorld ? SourceWorld : GetWorld());
1153   Если (Subsystem)
1156     Вызывает Subsystem->RegisterPrimitives(InPrimitives, ECompositeCoreHoldoutManagement::None)
```

<a id="sym-125982"></a>

## UCompositeLayerPlate::UnregisterCompositePrimitives

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 1161 · function

```
void UCompositeLayerPlate::UnregisterCompositePrimitives(const TArray<UPrimitiveComponent * > & InPrimitives,const UWorld * SourceWorld) const
```

AST · строки 1161–1179

```
1164 Перебор — for (UPrimitiveComponent* Primitive : InPrimitives)
1166   Если (Primitive && Primitive->bHoldout)
1168     Вызывает Primitive->Modify()
1169     Вызывает Primitive->SetHoldout(false)
1174 Объявляет — UCompositeWorldSubsystem* Subsystem = UWorld::GetSubsystem<UCompositeWorldSubsystem>(SourceWorld ? SourceWorld : GetWorld());
1175 Если (IsValid(Subsystem))
1177   Вызывает Subsystem->UnregisterPrimitives(InPrimitives, ECompositeCoreHoldoutManagement::None)
```

<a id="sym-125983"></a>

## UCompositeLayerPlate::UpdateCompositeMeshes

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 1181 · function

```
void UCompositeLayerPlate::UpdateCompositeMeshes(bool bRegisterOnly) const
```

AST · строки 1181–1209

```
1183 Перебор — for (const TSoftObjectPtr<AActor>& MeshActor : CompositeMeshes)
1185   Если (!MeshActor.IsValid())
1187     Переходит к следующей итерации — continue;
1190   Объявляет — TArray<UPrimitiveComponent*> Primitives = GetPrimitivesForActor(MeshActor);
1191   Перебор — for (UPrimitiveComponent* PrimitiveComponent : Primitives)
1194     Если (!PrimitiveComponent->HasAssetUserDataOfClass(UCompositeAssetUserData::StaticClass()))
1196       Объявляет — UCompositeAssetUserData* AssetUserData = NewObject<UCompositeAssetUserData>(PrimitiveComponent);
1197       Вызывает AssetUserData->OnPostEditChangeOwner.BindUObject(this, &UCompositeLayerPlate::UpdatePrimitiveComponent)
1198       Вызывает PrimitiveComponent->AddAssetUserData(AssetUserData)
1201     Если (!bRegisterOnly)
1203       Вызывает UpdatePrimitiveComponent(*PrimitiveComponent)
1208 Вызывает UpdateTranslucencyOverride()
```

<a id="sym-125984"></a>

## UCompositeLayerPlate::UpdatePrimitiveComponent

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 1211 · function

```
void UCompositeLayerPlate::UpdatePrimitiveComponent(UPrimitiveComponent & InPrimitiveComponent) const
```

AST · строки 1211–1254

```
1213 Цикл — for (int32 ElementIndex = 0; ElementIndex < InPrimitiveComponent.GetNumMaterials(); ++ElementIndex)
1215   Объявляет — UMaterialInterface* MaterialInterface = InPrimitiveComponent.GetMaterial(ElementIndex);
1217   Если (!IsValid(MaterialInterface))
1219     Переходит к следующей итерации — continue;
1222   Объявляет — TArray<FMaterialParameterInfo> ParameterInfo;
1223   Объявляет — TArray<FGuid> ParameterIds;
1224   Вызывает MaterialInterface->GetAllTextureParameterInfo(ParameterInfo, ParameterIds)
1227   Объявляет — const bool bHasTextureParameter = ParameterInfo.ContainsByPredicate([](const FMaterialParameterInfo& ParamInfo) { return ParamInfo.Name.IsEqual(CompositeTextureName); } );
1233   Если (bHasTextureParameter)
1235     Объявляет — UMaterialInstanceDynamic* MID = Cast<UMaterialInstanceDynamic>(MaterialInterface);
1237     Если (!MID)
1245       Записывает в MID значение InPrimitiveComponent.CreateAndSetMaterialInstanceDynamic(ElementIndex)
1248     Вызывает MID->SetScalarParameterValue(TEXT("UseCompositeProjection"), static_cast<float>(PlateMode == ECompositePlateMode::CompositeMesh))
1249     Вызывает MID->SetTextureParameterValue(TEXT("CompositeTexture"), GetCompositeTexture())
1253 Вызывает UpdateTranslucencyOverride()
```

<a id="sym-125985"></a>

## UCompositeLayerPlate::UpdatePrimitiveComponent::__anon6a7bc4350802

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 1228 · function

```
UCompositeLayerPlate::UpdatePrimitiveComponent::__anon6a7bc4350802(const FMaterialParameterInfo& ParamInfo)
```

Лямбда AST · строки 1228–1230

```
1227 Захват лямбды — []
1229 Возвращает ParamInfo.Name.IsEqual(CompositeTextureName)
```

<a id="sym-125986"></a>

## UCompositeLayerPlate::PropagateStateChange

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 1256 · function

```
void UCompositeLayerPlate::PropagateStateChange(ECompositeStateChangeType ChangeType,const UWorld * SourceWorld) const
```

AST · строки 1256–1319

```
1258 Если (ChangeType == ECompositeStateChangeType::Activate && IsRendering())
1260   Если (CompositeMeshes.IsEmpty())
1262     Завершает вызов без значения
1265   Объявляет — constexpr bool bRegisterOnly = true;
1266   Вызывает UpdateCompositeMeshes(bRegisterOnly)
1268   Объявляет — const TArray<UPrimitiveComponent*> Primitives = GetPrimitives();
1270   Если (bControlMeshVisibility)
1272     Перебор — for (UPrimitiveComponent* Primitive : Primitives)
1274       Вызывает UE::Composite::Private::SetCompositeMeshVisibility(*Primitive, true)
1279   Вызывает TryRegisterCompositePrimitives(Primitives, SourceWorld)
1281 Иначе
1283   Если (!CompositeMeshes.IsEmpty())
1285     Вызывает UE::Composite::Private::RemoveCompositeAllAssetUserData(CompositeMeshes)
1287     Объявляет — const TArray<UPrimitiveComponent*> Primitives = GetPrimitives();
1289     Вызывает UnregisterCompositePrimitives(Primitives, SourceWorld)
1291     Если (bControlMeshVisibility)
1293       Если (ChangeType == ECompositeStateChangeType::Release)
1295         Перебор — for (UPrimitiveComponent* Primitive : Primitives)
1297           Вызывает UE::Composite::Private::SetCompositeMeshVisibility(*Primitive, true)
1300       Иначе
1302         Объявляет — TSet<UPrimitiveComponent*> UsedPrimitives = GetPrimitivesUsedByOtherActors();
1304         Перебор — for (UPrimitiveComponent* Primitive : Primitives)
1307           Если (!UsedPrimitives.Contains(Primitive))
1309             Вызывает UE::Composite::Private::SetCompositeMeshVisibility(*Primitive, false)
1316   Объявляет — constexpr bool bOverride = false;
1317   Вызывает OverrideTranslucencyConsoleVariables(bOverride)
```

<a id="sym-125987"></a>

## UCompositeLayerPlate::IsCompositeMeshActorAlreadyInUse

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 1321 · function

```
bool UCompositeLayerPlate::IsCompositeMeshActorAlreadyInUse(TSoftObjectPtr<AActor> InCompositeMeshActor) const
```

AST · строки 1321–1342

```
1323 Объявляет — const ACompositeActor* CompositeActor = GetTypedOuter<ACompositeActor>();
1324 Если (!IsValid(CompositeActor))
1326   Возвращает false
1329 Перебор — for (const TObjectPtr<UCompositeLayerBase>& Layer : CompositeActor->GetCompositeLayers())
1331   Объявляет — const UCompositeLayerPlate* PlateLayer = Cast<UCompositeLayerPlate>(Layer.Get());
1332   Если (IsValid(PlateLayer) && PlateLayer != this)
1334     Если (PlateLayer->CompositeMeshes.Contains(InCompositeMeshActor))
1336       Возвращает true
1341 Возвращает false
```

<a id="sym-125988"></a>

## UCompositeLayerPlate::GetPrimitivesUsedByOtherActors

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 1344 · function

```
TSet<UPrimitiveComponent * > UCompositeLayerPlate::GetPrimitivesUsedByOtherActors() const
```

AST · строки 1344–1386

```
1349 Объявляет — TSet<UPrimitiveComponent*> Output;
1351 Если (const ACompositeActor* ThisActor = GetTypedOuter<ACompositeActor>())
1353   Если (UCompositeWorldSubsystem* Subsystem = UWorld::GetSubsystem<UCompositeWorldSubsystem>(GetWorld()))
1355     Перебор — for (const TWeakObjectPtr<ACompositeActor> WeakActor : Subsystem->GetActors())
1357       Объявляет — const ACompositeActor* OtherActor = WeakActor.Get();
1359       Если (!OtherActor || OtherActor == ThisActor || !OtherActor->IsRendering())
1361         Переходит к следующей итерации — continue;
1364       Перебор — for (const TObjectPtr<UCompositeLayerBase>& OtherLayer : OtherActor->GetCompositeLayers())
1366         Объявляет — const UCompositeLayerPlate* OtherPlateLayer = Cast<UCompositeLayerPlate>(OtherLayer.Get());
1368         Если (!OtherPlateLayer || !ensure(OtherPlateLayer != this) || !OtherPlateLayer->IsRendering())
1370           Переходит к следующей итерации — continue;
1373         Перебор — for (UPrimitiveComponent* OtherPrimitive : OtherPlateLayer->GetPrimitives())
1375           Если (OtherPrimitive)
1377             Вызывает Output.Add(OtherPrimitive)
1385 Возвращает Output
```

<a id="sym-125989"></a>

## UCompositeLayerPlate::GetOrCreateRenderTarget

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerPlate.cpp, строка 1388 · function

```
TObjectPtr<UTextureRenderTarget2D> UCompositeLayerPlate::GetOrCreateRenderTarget(TObjectPtr<UTextureRenderTarget2D> & InRenderTarget) const
```

AST · строки 1388–1407

```
1390 Объявляет — const FIntPoint TextureSize = UE::Composite::Private::GetTextureSize(Texture);
1392 Если (IsValid(InRenderTarget) && FIntPoint(InRenderTarget->SizeX, InRenderTarget->SizeY) != TextureSize)
1395   Вызывает FCompositeRenderTargetPool::Get().ReleaseTarget(InRenderTarget)
1398   Записывает в bRebindRenderTarget значение true
1401 Если (!IsValid(InRenderTarget))
1403   Вызывает FCompositeRenderTargetPool::Get().ConditionalAcquireTarget(this, InRenderTarget, TextureSize)
1406 Возвращает InRenderTarget
```

<a id="sym-125990"></a>

## UCompositeLayerProcessing::UCompositeLayerProcessing

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerProcessing.cpp, строка 7 · function

```
UCompositeLayerProcessing::UCompositeLayerProcessing(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в Operation значение ECompositeCoreMergeOp::None
```

<a id="sym-125991"></a>

## UCompositeLayerProcessing::~UCompositeLayerProcessing

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerProcessing.cpp, строка 13 · prototype

```
UCompositeLayerProcessing::~UCompositeLayerProcessing()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-125992"></a>

## UCompositeLayerProcessing::CanEditChange

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerProcessing.cpp, строка 16 · function

```
bool UCompositeLayerProcessing::CanEditChange(const FProperty * InProperty) const
```

AST · строки 16–35

```
18 Объявляет — bool bIsEditable = Super::CanEditChange(InProperty);
20 Если (bIsEditable && InProperty)
22   Объявляет — const FName PropertyName = InProperty->GetFName();
24   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bIsSolo))
26     Записывает в bIsEditable значение false
28   Иначе
28     Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, Operation))
30       Записывает в bIsEditable значение false
34 Возвращает bIsEditable
```

<a id="sym-125993"></a>

## UCompositeLayerProcessing::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerProcessing.cpp, строка 37 · function

```
void UCompositeLayerProcessing::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление Super::PostEditChangeProperty с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-125994"></a>

## UCompositeLayerProcessing::GetProxy

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerProcessing.cpp, строка 43 · function

```
FCompositeCorePassProxy * UCompositeLayerProcessing::GetProxy(const UE::CompositeCore::FPassInputDecl &,FCompositeTraversalContext & InContext,FSceneRenderingBulkObjectAllocator & InFrameAllocator) const
```

AST · строки 43–71

```
45 Объявляет — using namespace UE::CompositeCore;
48 Объявляет — FPassInputDecl BasePassInput = GetDefaultSecondInput(InContext);
49 Объявляет — FCompositeCorePassProxy* OutProxy = nullptr;
53 Цикл — for (int32 PassIndex = LayerPasses.Num() - 1; PassIndex >= 0; --PassIndex)
55   Объявляет — const TObjectPtr<UCompositePassBase>& Pass = LayerPasses[PassIndex];
57   Если (IsValid(Pass) && Pass->GetIsActive())
59     Объявляет — FCompositeCorePassProxy* PassProxy = Pass->GetProxy(BasePassInput, InContext, InFrameAllocator);
60     Если (PassProxy != nullptr)
62       Записывает в OutProxy значение PassProxy
65       Вызывает BasePassInput.Set<const FCompositeCorePassProxy*>(PassProxy)
70 Возвращает OutProxy
```

<a id="sym-125995"></a>

## UCompositeLayerSceneCapture::UCompositeLayerSceneCapture

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSceneCapture.cpp, строка 13 · function

```
UCompositeLayerSceneCapture::UCompositeLayerSceneCapture(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–26

```
14 Инициализирует — : Super(ObjectInitializer) , RenderTargetResolution{ FCompositeRenderTargetPool::DefaultSize } , bVisibleInSceneCaptureOnly{ true } // By default, registered meshes will no longer be visible in the main render , bCustomRenderPass{ false }
19 Записывает в Operation значение ECompositeCoreMergeOp::Over
21 Если (!HasAnyFlags(RF_ClassDefaultObject))
23   Объявляет — constexpr bool bEnabled = true;
24   Вызывает RegisterEndOfFrameUpdate(bEnabled)
```

<a id="sym-125996"></a>

## UCompositeLayerSceneCapture::~UCompositeLayerSceneCapture

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSceneCapture.cpp, строка 29 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UCompositeLayerSceneCapture::~UCompositeLayerSceneCapture()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-125997"></a>

## UCompositeLayerSceneCapture::OnRemoved

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSceneCapture.cpp, строка 32 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UCompositeLayerSceneCapture::OnRemoved(ACompositeActor * LastOwner)
```

AST · строки 32–41

```
35 Если (LastOwner != nullptr)
37   Вызывает LastOwner->DestroySceneCaptures(this)
40 Вызывает RestorePrimitiveVisibilityState()
```

<a id="sym-125998"></a>

## UCompositeLayerSceneCapture::BeginDestroy

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSceneCapture.cpp, строка 43 · function

```
void UCompositeLayerSceneCapture::BeginDestroy()
```

AST · строки 43–48

```
45 Вызывает Super::BeginDestroy()
47 Вызывает OnRemoved(GetTypedOuter<ACompositeActor>())
```

<a id="sym-125999"></a>

## UCompositeLayerSceneCapture::PreEditChange

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSceneCapture.cpp, строка 51 · function

```
void UCompositeLayerSceneCapture::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 51–67

```
53 Вызывает Super::PreEditChange(PropertyAboutToChange)
55 Если (!PropertyAboutToChange)
57   Завершает вызов без значения
60 Объявляет — const FName PropertyName = PropertyAboutToChange->GetFName();
62 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, Actors))
64   Вызывает RestorePrimitiveVisibilityState()
65   Вызывает SpawnableBindings.CachePreEditState(Actors)
```

<a id="sym-126000"></a>

## UCompositeLayerSceneCapture::PostEditChangeProperty

Plugins/Compositing/Composite/Source/Composite/Private/Layers/CompositeLayerSceneCapture.cpp, строка 69 · function

```
void UCompositeLayerSceneCapture::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 69–92

```
71 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
73 Объявляет — const FName PropertyName = PropertyChangedEvent.GetMemberPropertyName();
75 Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, Actors))
77   Вызывает SetActorsInternal(MoveTemp(Actors))
78   Вызывает SpawnableBindings.SyncOnPropertyChange(Actors, GetWorld())
80 Иначе
80   Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bCustomRenderPass))
82     Вызывает SetCustomRenderPass(bCustomRenderPass)
84   Иначе
84     Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, bVisibleInSceneCaptureOnly))
86       Вызывает SetVisibleInSceneCaptureOnly(bVisibleInSceneCaptureOnly)
88     Иначе
88       Если (PropertyName == GET_MEMBER_NAME_CHECKED(ThisClass, RenderTargetResolution))
90         Вызывает SetRenderTargetResolution(RenderTargetResolution)
```

