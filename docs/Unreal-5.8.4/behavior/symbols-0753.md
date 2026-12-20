# Записи 752001–753000

[По модулям](README.md) · [Предыдущий том](symbols-0752.md) · [Следующий том](symbols-0754.md)

<a id="sym-752001"></a>

## FStateTreeModule::HandlePreGC

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeModuleImpl.h, строка 42 · prototype

```
void FStateTreeModule::HandlePreGC()
```

[Разбор связанной реализации](symbols-0752.md#sym-751993)

<a id="sym-752002"></a>

## FStateTreeModule::HandlePostGC

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeModuleImpl.h, строка 43 · prototype

```
void FStateTreeModule::HandlePostGC()
```

[Разбор связанной реализации](symbols-0752.md#sym-751994)

<a id="sym-752003"></a>

## FStateTreeModule::GetStoreClient

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeModuleImpl.h, строка 50 · prototype

```
UE::Trace::FStoreClient * FStateTreeModule::GetStoreClient()
```

[Разбор связанной реализации](symbols-0752.md#sym-751979)

Комментарий исходника

```
Gets the store client.
```

<a id="sym-752004"></a>

## FStateTreeModule::GetDebugInfoProvider

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeModuleImpl.h, строка 60 · prototype

```
TNotNull<const IStateTreeDebugInfoProvider * > FStateTreeModule::GetDebugInfoProvider()
```

[Разбор связанной реализации](symbols-0752.md#sym-751980)

<a id="sym-752005"></a>

## FStateTreeModule::SetDebugInfoProvider

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeModuleImpl.h, строка 61 · prototype

```
void FStateTreeModule::SetDebugInfoProvider(TSharedPtr<IStateTreeDebugInfoProvider> InDebugInfoProvider)
```

[Разбор связанной реализации](symbols-0752.md#sym-751981)

<a id="sym-752006"></a>

## UE::StateTree::DescHelpers::GetOperatorText

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeNodeDescriptionHelpers.cpp, строка 14 · function

```
FText UE::StateTree::DescHelpers::GetOperatorText(const EComparisonOperator Operator,EStateTreeNodeFormatting Formatting)
```

AST · строки 14–58

```
16 Если (Formatting == EStateTreeNodeFormatting::RichText)
18   Выбор ветви — switch (Operator)
20     Ветка EComparisonOperator::Equal
21       Возвращает FText::FromString(TEXT("<s>==</>"))
22     Ветка EComparisonOperator::NotEqual
23       Возвращает FText::FromString(TEXT("<s>!=</>"))
24     Ветка EComparisonOperator::Less
25       Возвращает FText::FromString(TEXT("<s>&lt;</>"))
26     Ветка EComparisonOperator::LessOrEqual
27       Возвращает FText::FromString(TEXT("<s>&lt;=</>"))
28     Ветка EComparisonOperator::Greater
29       Возвращает FText::FromString(TEXT("<s>&gt;</>"))
30     Ветка EComparisonOperator::GreaterOrEqual
31       Возвращает FText::FromString(TEXT("<s>&gt;=</>"))
32     Ветка default
33       Выходит из ближайшего цикла или switch — break;
36 Иначе
38   Выбор ветви — switch (Operator)
40     Ветка EComparisonOperator::Equal
41       Возвращает FText::FromString(TEXT("=="))
42     Ветка EComparisonOperator::NotEqual
43       Возвращает FText::FromString(TEXT("!="))
44     Ветка EComparisonOperator::Less
45       Возвращает FText::FromString(TEXT("<"))
46     Ветка EComparisonOperator::LessOrEqual
47       Возвращает FText::FromString(TEXT("<="))
48     Ветка EComparisonOperator::Greater
49       Возвращает FText::FromString(TEXT(">"))
50     Ветка EComparisonOperator::GreaterOrEqual
51       Возвращает FText::FromString(TEXT(">="))
52     Ветка default
53       Выходит из ближайшего цикла или switch — break;
57 Возвращает FText::FromString(TEXT("??"))
```

<a id="sym-752007"></a>

## UE::StateTree::DescHelpers::GetOperatorText

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeNodeDescriptionHelpers.cpp, строка 61 · function

```
FText UE::StateTree::DescHelpers::GetOperatorText(const EGenericAICheck Operator,EStateTreeNodeFormatting Formatting)
```

AST с фрагментами · строки 61–66

```
63 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetOperatorText(UE::StateTree::Conditions::GenericAICheckToComparisonOperator(Operator), Formatting);
65 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-752008"></a>

## UE::StateTree::DescHelpers::GetInvertText

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeNodeDescriptionHelpers.cpp, строка 68 · function

```
FText UE::StateTree::DescHelpers::GetInvertText(bool bInvert,EStateTreeNodeFormatting Formatting)
```

AST · строки 68–83

```
70 Объявляет — FText InvertText = FText::GetEmpty();
71 Если (bInvert)
73   Если (Formatting == EStateTreeNodeFormatting::RichText)
75     Записывает в InvertText значение LOCTEXT("InvertRich", "<s>Not</>  ")
77   Иначе
79     Записывает в InvertText значение LOCTEXT("Invert", "Not  ")
82 Возвращает InvertText
```

<a id="sym-752009"></a>

## UE::StateTree::DescHelpers::GetBoolText

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeNodeDescriptionHelpers.cpp, строка 85 · function

```
FText UE::StateTree::DescHelpers::GetBoolText(bool bValue,EStateTreeNodeFormatting Formatting)
```

AST · строки 85–88

```
87 Возвращает bValue ? LOCTEXT("True", "True") : LOCTEXT("False", "False")
```

<a id="sym-752010"></a>

## UE::StateTree::DescHelpers::GetIntervalText

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeNodeDescriptionHelpers.cpp, строка 90 · function

```
FText UE::StateTree::DescHelpers::GetIntervalText(const FFloatInterval & Interval,EStateTreeNodeFormatting Formatting)
```

Возвращает результат GetIntervalText с аргументами Interval.Min, Interval.Max, Formatting. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–93

```
92 Возвращает GetIntervalText(Interval.Min, Interval.Max, Formatting)
```

<a id="sym-752011"></a>

## UE::StateTree::DescHelpers::GetIntervalText

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeNodeDescriptionHelpers.cpp, строка 95 · function

```
FText UE::StateTree::DescHelpers::GetIntervalText(float Min,float Max,EStateTreeNodeFormatting Formatting)
```

AST · строки 95–105

```
97 Объявляет — FNumberFormattingOptions Options;
98 Записывает в Options.MinimumFractionalDigits значение 1
99 Записывает в Options.MaximumFractionalDigits значение 2
101 Объявляет — FText MinValueText = FText::AsNumber(Min, &Options);
102 Объявляет — FText MaxValueText = FText::AsNumber(Max, &Options);
104 Возвращает GetIntervalText(MinValueText, MaxValueText, Formatting)
```

<a id="sym-752012"></a>

## UE::StateTree::DescHelpers::GetIntervalText

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeNodeDescriptionHelpers.cpp, строка 107 · function

```
FText UE::StateTree::DescHelpers::GetIntervalText(const FText & MinValueText,const FText & MaxValueText,EStateTreeNodeFormatting Formatting)
```

AST · строки 107–124

```
109 Объявляет — FText IntervalText;
110 Если (Formatting == EStateTreeNodeFormatting::RichText)
112   Записывает в IntervalText значение FText::FormatNamed(LOCTEXT("IntervalRich", "[{Min}<s>,</> {Max}]"), TEXT("Min"), MinValueText, TEXT("Max"), MaxValueText)
116 Иначе
118   Записывает в IntervalText значение FText::FormatNamed(LOCTEXT("Interval", "[{Min}, {Max}]"), TEXT("Min"), MinValueText, TEXT("Max"), MaxValueText)
123 Возвращает IntervalText
```

<a id="sym-752013"></a>

## UE::StateTree::DescHelpers::GetGameplayTagContainerAsText

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeNodeDescriptionHelpers.cpp, строка 126 · function

```
FText UE::StateTree::DescHelpers::GetGameplayTagContainerAsText(const FGameplayTagContainer & TagContainer,const int ApproxMaxLength)
```

AST · строки 126–158

```
128 Если (TagContainer.IsEmpty())
130   Возвращает LOCTEXT("Empty", "Empty")
133 Объявляет — FString Combined;
134 Перебор — for (const FGameplayTag& Tag : TagContainer)
136   Объявляет — FString TagString = Tag.ToString();
138   Если (Combined.Len() > 0)
140     Обновляет Combined операцией += с TEXT(", ")
143   Если ((Combined.Len() + TagString.Len()) > ApproxMaxLength)
146     Если (Combined.Len() == 0)
148       Обновляет Combined операцией += с TagString.Left(ApproxMaxLength)
150     Обновляет Combined операцией += с TEXT("...")
151     Выходит из ближайшего цикла или switch — break;
154   Обновляет Combined операцией += с TagString
157 Возвращает FText::FromString(Combined)
```

<a id="sym-752014"></a>

## UE::StateTree::DescHelpers::GetGameplayTagQueryAsText

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeNodeDescriptionHelpers.cpp, строка 160 · function

```
FText UE::StateTree::DescHelpers::GetGameplayTagQueryAsText(const FGameplayTagQuery & TagQuery,const int ApproxMaxLength)
```

AST · строки 160–176

```
163 Объявляет — FText QueryValue = LOCTEXT("Empty", "Empty");
164 Объявляет — constexpr int32 MaxDescLen = 120;
165 Объявляет — FString QueryDesc = TagQuery.GetDescription();
166 Если (!QueryDesc.IsEmpty())
168   Если (QueryDesc.Len() > MaxDescLen)
170     Записывает в QueryDesc значение QueryDesc.Left(MaxDescLen)
171     Обновляет QueryDesc операцией += с TEXT("...")
173   Записывает в QueryValue значение FText::FromString(QueryDesc)
175 Возвращает QueryValue
```

<a id="sym-752015"></a>

## UE::StateTree::DescHelpers::GetExactMatchText

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeNodeDescriptionHelpers.cpp, строка 178 · function

```
FText UE::StateTree::DescHelpers::GetExactMatchText(bool bExactMatch,EStateTreeNodeFormatting Formatting)
```

AST · строки 178–185

```
180 Если (Formatting == EStateTreeNodeFormatting::RichText)
182   Возвращает bExactMatch ? LOCTEXT("ExactlyRich", "<s>exactly</> ") : FText::GetEmpty()
184 Возвращает bExactMatch ? LOCTEXT("Exactly", "exactly ") : FText::GetEmpty()
```

<a id="sym-752016"></a>

## UE::StateTree::DescHelpers::GetText

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeNodeDescriptionHelpers.cpp, строка 187 · function

```
FText UE::StateTree::DescHelpers::GetText(const FVector & Value,EStateTreeNodeFormatting Formatting)
```

Возвращает результат Value.ToCompactText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает Value.ToCompactText()
```

<a id="sym-752017"></a>

## UE::StateTree::DescHelpers::GetText

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeNodeDescriptionHelpers.cpp, строка 192 · function

```
FText UE::StateTree::DescHelpers::GetText(float Value,EStateTreeNodeFormatting Formatting)
```

Возвращает результат FText::AsNumber с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает FText::AsNumber(Value)
```

<a id="sym-752018"></a>

## UE::StateTree::DescHelpers::GetText

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeNodeDescriptionHelpers.cpp, строка 197 · function

```
FText UE::StateTree::DescHelpers::GetText(int32 Value,EStateTreeNodeFormatting Formatting)
```

Возвращает результат FText::AsNumber с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает FText::AsNumber(Value)
```

<a id="sym-752019"></a>

## UE::StateTree::DescHelpers::GetText

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeNodeDescriptionHelpers.cpp, строка 202 · function

```
FText UE::StateTree::DescHelpers::GetText(const UObject * Value,EStateTreeNodeFormatting Formatting)
```

AST · строки 202–205

```
204 Возвращает FText::FromName(GetFNameSafe(Value))
```

<a id="sym-752020"></a>

## UE::StateTree::DescHelpers::GetMathOperationText

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeNodeDescriptionHelpers.cpp, строка 207 · function

```
FText UE::StateTree::DescHelpers::GetMathOperationText(const FText & OperationText,const FText & LeftValue,const FText & RightValue,EStateTreeNodeFormatting Formatting)
```

AST · строки 207–217

```
209 Объявляет — const FText Format = (Formatting == EStateTreeNodeFormatting::RichText) ? LOCTEXT("MathFuncRich", "({Left} <s>{Operation}</> {Right})") : LOCTEXT("MathFunc", "({Left} {Operation} {Right})");
213 Возвращает FText::FormatNamed(Format, TEXT("Left"), LeftValue, TEXT("Operation"), OperationText, TEXT("Right"), RightValue)
```

<a id="sym-752021"></a>

## UE::StateTree::DescHelpers::GetSingleParamFunctionText

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeNodeDescriptionHelpers.cpp, строка 219 · function

```
FText UE::StateTree::DescHelpers::GetSingleParamFunctionText(const FText & FunctionText,const FText & ParamText,EStateTreeNodeFormatting Formatting)
```

AST · строки 219–228

```
221 Объявляет — const FText Format = (Formatting == EStateTreeNodeFormatting::RichText) ? LOCTEXT("SingleParamFuncRich", "<s>{Function}</>({Input})") : LOCTEXT("SingleParamFunc", "{Function}({Input})");
225 Возвращает FText::FormatNamed(Format, TEXT("Function"), FunctionText, TEXT("Input"), ParamText)
```

<a id="sym-752022"></a>

## FStateTreeStrongTaskRef::FStateTreeStrongTaskRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeNodeRef.cpp, строка 11 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FStateTreeStrongTaskRef::FStateTreeStrongTaskRef(TStrongObjectPtr<const UStateTree> InStateTree,const FStateTreeTaskBase * InTask,FStateTreeIndex16 InNodeIndex,FGuid InNodeId)
```

AST · строки 11–17

```
12 Инициализирует — : StateTree(InStateTree) , Task(InTask) , NodeIndex(InNodeIndex) , NodeId(InNodeId)
16 Пустое тело функции.
```

<a id="sym-752023"></a>

## FStateTreeStrongTaskRef::GetStateTree

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeNodeRef.cpp, строка 27 · function

```
const UStateTree * FStateTreeStrongTaskRef::GetStateTree() const
```

AST · строки 27–30

```
29 Возвращает IsValid() ? StateTree.Get() : nullptr
```

<a id="sym-752024"></a>

## FStateTreeStrongTaskRef::GetTask

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeNodeRef.cpp, строка 32 · function

```
const FStateTreeTaskBase * FStateTreeStrongTaskRef::GetTask() const
```

AST · строки 32–35

```
34 Возвращает IsValid() ? Task : nullptr
```

<a id="sym-752025"></a>

## FStateTreeStrongTaskRef::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeNodeRef.cpp, строка 37 · function

```
bool FStateTreeStrongTaskRef::IsValid() const
```

AST · строки 37–48

```
39 Объявляет — bool bIsValid = Task != nullptr && StateTree.Get() != nullptr;
40 Ветка препроцессора — #if WITH_STATETREE_DEBUG
41   Если (bIsValid)
43     Записывает в bIsValid значение NodeId == StateTree->GetNodeIdFromIndex(NodeIndex)
44     Вызывает ensureMsgf(bIsValid, TEXT("The node id changed from the last use. Did the StateTree asset recompiled?"))
47 Возвращает bIsValid
```

<a id="sym-752026"></a>

## FStateTreeWeakTaskRef::FStateTreeWeakTaskRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeNodeRef.cpp, строка 50 · function

```
FStateTreeWeakTaskRef::FStateTreeWeakTaskRef(TNotNull<const UStateTree * > InStateTree,FStateTreeIndex16 InTaskIndex)
```

AST · строки 50–57

```
51 Инициализирует — : StateTree(InStateTree) , NodeIndex(InTaskIndex)
54 Ветка препроцессора — #if WITH_STATETREE_DEBUG
55   Записывает в NodeId значение InStateTree->GetNodeIdFromIndex(NodeIndex)
```

<a id="sym-752027"></a>

## FStateTreeWeakTaskRef::Pin

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeNodeRef.cpp, строка 59 · function

```
FStateTreeStrongTaskRef FStateTreeWeakTaskRef::Pin() const
```

AST · строки 59–76

```
61 Объявляет — TStrongObjectPtr<const UStateTree> StateTreePinned = StateTree.Pin();
62 Объявляет — const FStateTreeTaskBase* Task = nullptr;
63 Если (StateTreePinned && StateTreePinned->GetNodes().IsValidIndex(NodeIndex.AsInt32()))
65   Ветка препроцессора — #if WITH_STATETREE_DEBUG
66     Вызывает ensureMsgf(NodeId == StateTreePinned->GetNodeIdFromIndex(NodeIndex), TEXT("The node id changed from the last use. Did the StateTree asset recompiled?"))
68   Записывает в Task значение StateTreePinned->GetNodes()[NodeIndex.AsInt32()].GetPtr<const FStateTreeTaskBase>()
71 Ветка препроцессора — #if WITH_STATETREE_DEBUG
72   Возвращает Task ? FStateTreeStrongTaskRef(StateTreePinned, Task, NodeIndex, NodeId) : FStateTreeStrongTaskRef()
73   Ветка препроцессора — #else
74     Возвращает Task ? FStateTreeStrongTaskRef(StateTreePinned, Task, NodeIndex) : FStateTreeStrongTaskRef()
```

<a id="sym-752028"></a>

## UE::StateTree::AcceptTaskInstanceData

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 21 · function

```
bool UE::StateTree::AcceptTaskInstanceData(EStateTreeBindableStructSource Target)
```

AST · строки 21–27

```
24 Возвращает Target != EStateTreeBindableStructSource::StateParameter && Target != EStateTreeBindableStructSource::Condition && Target != EStateTreeBindableStructSource::Consideration
```

<a id="sym-752029"></a>

## UE::StateTree::GetDescAndPathAsString

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 29 · function

```
FString UE::StateTree::GetDescAndPathAsString(const FStateTreeBindableStructDesc & Desc,const FPropertyBindingPath & Path)
```

Возвращает результат PropertyBinding::GetDescriptorAndPathAsString с аргументами Desc, Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает PropertyBinding::GetDescriptorAndPathAsString(Desc, Path)
```

<a id="sym-752030"></a>

## UE::StateTree::GetUsageFromMetaData

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 35 · function

```
EStateTreePropertyUsage UE::StateTree::GetUsageFromMetaData(const FProperty * Property)
```

AST · строки 35–68

```
37 Объявляет — static const FName CategoryName(TEXT("Category"));
39 Если (Property == nullptr)
41   Возвращает EStateTreePropertyUsage::Invalid
44 Объявляет — const FString Category = Property->GetMetaData(CategoryName);
46 Если (Category == TEXT("Input"))
48   Возвращает EStateTreePropertyUsage::Input
50 Если (Category == TEXT("Inputs"))
52   Возвращает EStateTreePropertyUsage::Input
54 Если (Category == TEXT("Output"))
56   Возвращает EStateTreePropertyUsage::Output
58 Если (Category == TEXT("Outputs"))
60   Возвращает EStateTreePropertyUsage::Output
62 Если (Category == TEXT("Context"))
64   Возвращает EStateTreePropertyUsage::Context
67 Возвращает EStateTreePropertyUsage::Parameter
```

<a id="sym-752031"></a>

## UE::StateTree::GetStructSingleOutputProperty

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 70 · function

```
const FProperty * UE::StateTree::GetStructSingleOutputProperty(const UStruct & InStruct)
```

AST · строки 70–87

```
72 Объявляет — const FProperty* FuncOutputProperty = nullptr;
73 Цикл — for (TFieldIterator<FProperty> PropIt(&InStruct, EFieldIteratorFlags::IncludeSuper); PropIt; ++PropIt)
75   Если (GetUsageFromMetaData(*PropIt) == EStateTreePropertyUsage::Output)
77     Если (FuncOutputProperty)
79       Возвращает nullptr
82     Записывает в FuncOutputProperty значение *PropIt
86 Возвращает FuncOutputProperty
```

<a id="sym-752032"></a>

## UE::StateTree::Deprecation::ConvertEditorPath

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 96 · function

```
FPropertyBindingPath UE::StateTree::Deprecation::ConvertEditorPath(const FStateTreeEditorPropertyPath & InEditorPath)
```

AST · строки 96–112

```
98 Объявляет — FPropertyBindingPath Path;
99 Вызывает Path.SetStructID(InEditorPath.StructID)
101 Перебор — for (const FString& Segment : InEditorPath.Path)
103   Объявляет — const TCHAR* PropertyNamePtr = nullptr;
104   Объявляет — int32 PropertyNameLength = 0;
105   Объявляет — int32 ArrayIndex = INDEX_NONE;
106   Вызывает PropertyPathHelpers::FindFieldNameAndArrayIndex(Segment.Len(), *Segment, PropertyNameLength, &PropertyNamePtr, ArrayIndex)
107   Объявляет — FString PropertyNameString(PropertyNameLength, PropertyNamePtr);
108   Объявляет — const FName PropertyName(*PropertyNameString, FNAME_Find);
109   Вызывает Path.AddPathSegment(PropertyName, ArrayIndex)
111 Возвращает Path
```

<a id="sym-752033"></a>

## FStateTreePropertyPathBinding::PostSerialize

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 118 · function

```
void FStateTreePropertyPathBinding::PostSerialize(const FArchive & Ar)
```

AST · строки 118–133

```
120 Если (SourcePath_DEPRECATED.IsValid())
122   Записывает в SourcePropertyPath значение UE::StateTree::Deprecation::ConvertEditorPath(SourcePath_DEPRECATED)
123   Записывает в SourcePath_DEPRECATED.StructID значение FGuid()
124   Вызывает SourcePath_DEPRECATED.Path.Reset()
127 Если (TargetPath_DEPRECATED.IsValid())
129   Записывает в TargetPropertyPath значение UE::StateTree::Deprecation::ConvertEditorPath(TargetPath_DEPRECATED)
130   Записывает в TargetPath_DEPRECATED.StructID значение FGuid()
131   Вызывает TargetPath_DEPRECATED.Path.Reset()
```

<a id="sym-752034"></a>

## FStateTreeBindableStructDesc::ToString

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 141 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FString FStateTreeBindableStructDesc::ToString() const
```

AST · строки 141–155

```
143 Объявляет — TStringBuilder<256> Result;
145 Обновляет Result операцией += с *UEnum::GetDisplayValueAsText(DataSource).ToString()
146 Обновляет Result операцией += с TEXT(" '")
147 Ветка препроцессора — #if WITH_EDITORONLY_DATA
148   Обновляет Result операцией += с StatePath
149   Обновляет Result операцией += с TEXT("/")
151 Обновляет Result операцией += с Name.ToString()
152 Обновляет Result операцией += с TEXT("'")
154 Возвращает FString(Result)
```

<a id="sym-752035"></a>

## FStateTreePropertyBindings::FStateTreePropertyBindings

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 161 · function

```
FStateTreePropertyBindings::FStateTreePropertyBindings()
```

AST · строки 161–178

```
164 Записывает в PropertyReferenceStructType значение FStateTreeStructRef::StaticStruct()
167 Записывает в PropertyReferenceCopyFunc значение [](const FStructProperty& SourceStructProperty, uint8* SourceAddress, uint8* TargetAddress) { FStateTreeStructRef* Target = reinterpret_cast<FStateTreeStructRef*>(TargetAddress); Target->Set(FStructView(SourceStructProperty.Struct, SourceAddress)); }
174 Записывает в PropertyReferenceResetFunc значение [](uint8* TargetAddress) { reinterpret_cast<FStateTreeStructRef*>(TargetAddress)->Set(FStructView()); }
```

<a id="sym-752036"></a>

## FStateTreePropertyBindings::FStateTreePropertyBindings::__anon6d6cb4ce0102

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 168 · function

```
FStateTreePropertyBindings::FStateTreePropertyBindings::__anon6d6cb4ce0102(const FStructProperty& SourceStructProperty, uint8* SourceAddress, uint8* TargetAddress)
```

Лямбда AST · строки 168–171

```
167 Захват лямбды — []
169 Объявляет — FStateTreeStructRef* Target = reinterpret_cast<FStateTreeStructRef*>(TargetAddress);
170 Вызывает Target->Set(FStructView(SourceStructProperty.Struct, SourceAddress))
```

<a id="sym-752037"></a>

## FStateTreePropertyBindings::FStateTreePropertyBindings::__anon6d6cb4ce0202

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 175 · function

```
FStateTreePropertyBindings::FStateTreePropertyBindings::__anon6d6cb4ce0202(uint8* TargetAddress)
```

Лямбда AST · строки 175–177

```
174 Захват лямбды — []
176 Вызывает reinterpret_cast<FStateTreeStructRef*>(TargetAddress)->Set(FStructView())
```

<a id="sym-752038"></a>

## FStateTreePropertyBindings::OnReset

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 180 · function

```
void FStateTreePropertyBindings::OnReset()
```

AST · строки 180–186

```
182 Вызывает SourceStructs.Reset()
183 Вызывает PropertyPathBindings.Reset()
184 Вызывает PropertyAccesses.Reset()
185 Вызывает PropertyReferencePaths.Reset()
```

<a id="sym-752039"></a>

## FStateTreePropertyBindings::GetNumBindableStructDescriptors

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 188 · function

```
int32 FStateTreePropertyBindings::GetNumBindableStructDescriptors() const
```

Возвращает результат SourceStructs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает SourceStructs.Num()
```

<a id="sym-752040"></a>

## FStateTreePropertyBindings::GetBindableStructDescriptorFromHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 193 · function

```
const FPropertyBindingBindableStructDescriptor * FStateTreePropertyBindings::GetBindableStructDescriptorFromHandle(const FConstStructView InSourceHandleView) const
```

AST · строки 193–197

```
195 Вызывает check(InSourceHandleView.GetScriptStruct() == FStateTreeDataHandle::StaticStruct())
196 Возвращает GetBindableStructDescriptorFromHandle(InSourceHandleView.Get<const FStateTreeDataHandle>())
```

<a id="sym-752041"></a>

## FStateTreePropertyBindings::GetBindableStructDescriptorFromHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 199 · function

```
const FPropertyBindingBindableStructDescriptor * FStateTreePropertyBindings::GetBindableStructDescriptorFromHandle(FStateTreeDataHandle InSourceHandle) const
```

AST · строки 199–205

```
201 Возвращает SourceStructs.FindByPredicate([SourceDataHandle = InSourceHandle](const FStateTreeBindableStructDesc& Desc) { return Desc.DataHandle == SourceDataHandle; })
```

<a id="sym-752042"></a>

## FStateTreePropertyBindings::GetBindableStructDescriptorFromHandle::__anon6d6cb4ce0302

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 202 · function

```
FStateTreePropertyBindings::GetBindableStructDescriptorFromHandle::__anon6d6cb4ce0302(const FStateTreeBindableStructDesc& Desc)
```

Лямбда AST · строки 202–204

```
201 Захват лямбды — [SourceDataHandle = InSourceHandle]
203 Возвращает Desc.DataHandle == SourceDataHandle
```

<a id="sym-752043"></a>

## FStateTreePropertyBindings::VisitSourceStructDescriptorInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 207 · function

```
void FStateTreePropertyBindings::VisitSourceStructDescriptorInternal(TFunctionRef<EVisitResult (const FPropertyBindingBindableStructDescriptor & Descriptor)> InFunction) const
```

AST · строки 207–217

```
210 Перебор — for (const FStateTreeBindableStructDesc& SourceStruct : SourceStructs)
212   Если (InFunction(SourceStruct) == EVisitResult::Break)
214     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-752044"></a>

## FStateTreePropertyBindings::ResolveBindingCopyInfo

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 219 · function

```
bool FStateTreePropertyBindings::ResolveBindingCopyInfo(const FPropertyBindingBinding & InResolvedBinding,const FPropertyBindingPathIndirection & InBindingSourceLeafIndirection,const FPropertyBindingPathIndirection & InBindingTargetLeafIndirection,FPropertyBindingCopyInfo & OutCopyInfo)
```

AST · строки 219–226

```
223 Записывает в OutCopyInfo.bCopyFromTargetToSource значение static_cast<const FStateTreePropertyPathBinding&>(InResolvedBinding).IsOutputBinding()
225 Возвращает Super::ResolveBindingCopyInfo(InResolvedBinding, InBindingSourceLeafIndirection, InBindingTargetLeafIndirection, OutCopyInfo)
```

<a id="sym-752045"></a>

## FStateTreePropertyBindings::OnResolvingPaths

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 228 · function

```
bool FStateTreePropertyBindings::OnResolvingPaths()
```

AST · строки 228–254

```
231 Объявляет — bool bResult = true;
233 Вызывает PropertyAccesses.Reset()
234 Вызывает PropertyAccesses.Reserve(PropertyReferencePaths.Num())
236 Перебор — for (const FStateTreePropertyRefPath& ReferencePath : PropertyReferencePaths)
238   Объявляет — FStateTreePropertyAccess& PropertyAccess = PropertyAccesses.AddDefaulted_GetRef();
240   Записывает в PropertyAccess.SourceDataHandle значение ReferencePath.GetSourceDataHandle()
241   Объявляет — const FPropertyBindingBindableStructDescriptor* SourceDesc = GetBindableStructDescriptorFromHandle(PropertyAccess.SourceDataHandle);
242   Записывает в PropertyAccess.SourceStructType значение SourceDesc->Struct
244   Объявляет — FPropertyBindingPathIndirection SourceLeafIndirection;
245   Если (!Super::ResolvePath(SourceDesc->Struct, ReferencePath.GetSourcePath(), PropertyAccess.SourceIndirection, SourceLeafIndirection))
247     Записывает в bResult значение false
250   Записывает в PropertyAccess.SourceLeafProperty значение SourceLeafIndirection.GetProperty()
253 Возвращает bResult
```

<a id="sym-752046"></a>

## FStateTreePropertyBindings::GetNumBindings

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 256 · function

```
int32 FStateTreePropertyBindings::GetNumBindings() const
```

Возвращает результат PropertyPathBindings.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает PropertyPathBindings.Num()
```

<a id="sym-752047"></a>

## FStateTreePropertyBindings::ForEachBinding

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 261 · function

```
void FStateTreePropertyBindings::ForEachBinding(TFunctionRef<void (const FPropertyBindingBinding & Binding)> InFunction) const
```

AST · строки 261–267

```
263 Перебор — for (const FStateTreePropertyPathBinding& Binding : PropertyPathBindings)
265   Вызывает InFunction(Binding)
```

<a id="sym-752048"></a>

## FStateTreePropertyBindings::ForEachBinding

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 269 · function

```
void FStateTreePropertyBindings::ForEachBinding(const FPropertyBindingIndex16 InBegin,const FPropertyBindingIndex16 InEnd,const TFunctionRef<void (const FPropertyBindingBinding & Binding,const int32 BindingIndex)> InFunction) const
```

AST · строки 269–278

```
272 Вызывает checkf(InBegin.IsValid() && InEnd.IsValid(), TEXT("%hs expects valid indices."), __FUNCTION__)
274 Цикл — for (int32 BindingIndex = InBegin.Get(); BindingIndex < InEnd.Get(); ++BindingIndex)
276   Вызывает InFunction(PropertyPathBindings[BindingIndex], BindingIndex)
```

<a id="sym-752049"></a>

## FStateTreePropertyBindings::ForEachMutableBinding

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 280 · function

```
void FStateTreePropertyBindings::ForEachMutableBinding(TFunctionRef<void (FPropertyBindingBinding & Binding)> InFunction)
```

AST · строки 280–286

```
282 Перебор — for (FStateTreePropertyPathBinding& Binding : PropertyPathBindings)
284   Вызывает InFunction(Binding)
```

<a id="sym-752050"></a>

## FStateTreePropertyBindings::VisitBindings

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 288 · function

```
void FStateTreePropertyBindings::VisitBindings(TFunctionRef<EVisitResult (const FPropertyBindingBinding & Binding)> InFunction) const
```

AST · строки 288–297

```
290 Перебор — for (const FStateTreePropertyPathBinding& Binding : PropertyPathBindings)
292   Если (InFunction(Binding) == EVisitResult::Break)
294     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-752051"></a>

## FStateTreePropertyBindings::VisitBindings

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 299 · function

```
void FStateTreePropertyBindings::VisitBindings(const FPropertyBindingIndex16 InBegin,const FPropertyBindingIndex16 InEnd,TFunctionRef<EVisitResult (const FPropertyBindingBinding & Binding,const int32 BindingIndex)> InFunction) const
```

AST · строки 299–311

```
302 Вызывает checkf(InBegin.IsValid() && InEnd.IsValid(), TEXT("%hs expects valid indices."), __FUNCTION__)
304 Цикл — for (int32 BindingIndex = InBegin.Get(); BindingIndex < InEnd.Get(); ++BindingIndex)
306   Если (InFunction(PropertyPathBindings[BindingIndex], BindingIndex) == EVisitResult::Break)
308     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-752052"></a>

## FStateTreePropertyBindings::VisitMutableBindings

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 313 · function

```
void FStateTreePropertyBindings::VisitMutableBindings(TFunctionRef<EVisitResult (FPropertyBindingBinding & Binding)> InFunction)
```

AST · строки 313–322

```
315 Перебор — for (FStateTreePropertyPathBinding& Binding : PropertyPathBindings)
317   Если (InFunction(Binding) == EVisitResult::Break)
319     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-752053"></a>

## FStateTreePropertyBindings::AddBindingInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 325 · function

```
FPropertyBindingBinding * FStateTreePropertyBindings::AddBindingInternal(const FPropertyBindingPath & InSourcePath,const FPropertyBindingPath & InTargetPath)
```

AST · строки 325–331

```
328 Вызывает checkf(false, TEXT("Not expected to get called for StateTree runtime bindings." " Editor operations for bindings are handled by FStateTreeEditorPropertyBindings"))
330 Возвращает nullptr
```

<a id="sym-752054"></a>

## FStateTreePropertyBindings::RemoveBindingsInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 333 · function

```
void FStateTreePropertyBindings::RemoveBindingsInternal(TFunctionRef<bool (FPropertyBindingBinding &)> InPredicate)
```

AST · строки 333–337

```
335 Вызывает checkf(false, TEXT("Not expected to get called for StateTree runtime bindings." " Editor operations for bindings are handled by FStateTreeEditorPropertyBindings"))
```

<a id="sym-752055"></a>

## FStateTreePropertyBindings::HasBindingInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 339 · function

```
bool FStateTreePropertyBindings::HasBindingInternal(TFunctionRef<bool (const FPropertyBindingBinding &)> InPredicate) const
```

AST · строки 339–344

```
341 Вызывает checkf(false, TEXT("Not expected to get called for StateTree runtime bindings." " Editor operations for bindings are handled by FStateTreeEditorPropertyBindings"))
343 Возвращает false
```

<a id="sym-752056"></a>

## FStateTreePropertyBindings::FindBindingInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 346 · function

```
const FPropertyBindingBinding * FStateTreePropertyBindings::FindBindingInternal(TFunctionRef<bool (const FPropertyBindingBinding &)> InPredicate) const
```

AST · строки 346–351

```
348 Вызывает checkf(false, TEXT("Not expected to get called for StateTree runtime bindings." " Editor operations for bindings are handled by FStateTreeEditorPropertyBindings"))
350 Возвращает nullptr
```

<a id="sym-752057"></a>

## FStateTreePropertyBindings::GetPropertyAccess

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyBindings.cpp, строка 354 · function

```
const FStateTreePropertyAccess * FStateTreePropertyBindings::GetPropertyAccess(const FStateTreePropertyRef & InPropertyReference) const
```

AST · строки 354–367

```
356 Если (!InPropertyReference.GetRefAccessIndex().IsValid())
358   Возвращает nullptr
361 Если (!ensure(PropertyAccesses.IsValidIndex(InPropertyReference.GetRefAccessIndex().Get())))
363   Возвращает nullptr
366 Возвращает &PropertyAccesses[InPropertyReference.GetRefAccessIndex().Get()]
```

<a id="sym-752058"></a>

## FStateTreePropertyFunctionBase::GetIconColor

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyFunctionBase.cpp, строка 13 · function

```
FColor FStateTreePropertyFunctionBase::GetIconColor() const
```

AST · строки 13–28

```
15 Если (const FProperty* OutputProperty = UE::StateTree::GetStructSingleOutputProperty(*GetInstanceDataType()))
17   Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
18   Вызывает check(Schema)
20   Объявляет — FEdGraphPinType PinType;
21   Если (Schema->ConvertPropertyToPinType(OutputProperty, PinType))
23     Возвращает Schema->GetPinTypeColor(PinType).ToFColor(true)
27 Возвращает Super::GetIconColor()
```

<a id="sym-752059"></a>

## UE::StateTree::PropertyRefHelpers::Private::ResolvePropertyReferenceIndirections

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyRef.cpp, строка 7 · function

```
TOptional<FResolvePropertyReferenceIndirectionsResult> UE::StateTree::PropertyRefHelpers::Private::ResolvePropertyReferenceIndirections(const FStateTreePropertyRef & InPropertyRef,FStateTreeInstanceStorage & InstanceDataStorage,const ExecutionContext::ITemporaryStorage * InTemporaryStorage,const FStateTreeExecutionFrame & InExecutionFrame)
```

AST · строки 7–59

```
13 Объявляет — const FStateTreePropertyBindings& PropertyBindings = InExecutionFrame.StateTree->GetPropertyBindings();
14 Если (const FStateTreePropertyAccess* PropertyAccess = PropertyBindings.GetPropertyAccess(InPropertyRef))
17   Объявляет — const FStateTreeDataView SourceView = InstanceData::GetDataViewOrTemporary(InstanceDataStorage, nullptr, InExecutionFrame, PropertyAccess->SourceDataHandle);
19   Если (IsPropertyRef(*PropertyAccess->SourceLeafProperty))
23     Объявляет — FActiveFrameID ParentFrameID;
24     Выбор ветви — switch (PropertyAccess->SourceDataHandle.GetSource())
26       Ветка EStateTreeDataSourceType::GlobalParameterData
27         Записывает в ParentFrameID значение InExecutionFrame.GlobalParameterDataFrameID
28         Выходит из ближайшего цикла или switch — break;
29       Ветка EStateTreeDataSourceType::SubtreeParameterData
30         Записывает в ParentFrameID значение InExecutionFrame.StateParameterDataFrameID
31         Выходит из ближайшего цикла или switch — break;
32       Ветка default
33         Вызывает checkf(false, TEXT("Property Reference chaining should happen in Linked Subtree or Linked Asset!"))
34         Возвращает {}
37     Объявляет — const TConstArrayView<FStateTreeExecutionFrame> ActiveFrames = InstanceDataStorage.GetExecutionState().ActiveFrames;
38     Объявляет — const TConstArrayView<FStateTreeExecutionFrame> TemporaryFrames = InTemporaryStorage ? InTemporaryStorage->GetTemporaryFrames() : TConstArrayView<FStateTreeExecutionFrame>();
39     Объявляет — const FStateTreeExecutionFrame* ParentFrame = ExecutionContext::FindExecutionFrame(ParentFrameID, ActiveFrames, TemporaryFrames);
41     Если (ParentFrame == nullptr)
43       Возвращает {}
46     Объявляет — const FStateTreePropertyRef* ReferencedPropertyRef = PropertyBindings.GetMutablePropertyPtr<FStateTreePropertyRef>(SourceView, *PropertyAccess);
47     Если (ReferencedPropertyRef == nullptr)
49       Возвращает {}
52     Возвращает ResolvePropertyReferenceIndirections(*ReferencedPropertyRef, InstanceDataStorage, InTemporaryStorage, *ParentFrame)
55   Возвращает TOptional<FResolvePropertyReferenceIndirectionsResult>(InPlace, SourceView, PropertyAccess, &PropertyBindings)
58 Возвращает {}
```

<a id="sym-752060"></a>

## UE::StateTree::PropertyRefHelpers::ArePropertyRefsCompatible

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyRefHelpers.cpp, строка 34 · function

```
bool UE::StateTree::PropertyRefHelpers::ArePropertyRefsCompatible(const FProperty & TargetRefProperty,const FProperty & SourceRefProperty,const void * TargetRefAddress,const void * SourceRefAddress)
```

AST · строки 34–44

```
36 Вызывает check(IsPropertyRef(SourceRefProperty) && IsPropertyRef(TargetRefProperty))
37 Вызывает check(TargetRefAddress)
39 Объявляет — FEdGraphPinType SourceRefPin = GetPropertyRefInternalTypeAsPin(SourceRefProperty, SourceRefAddress);
40 Объявляет — FEdGraphPinType TargetRefPin = GetPropertyRefInternalTypeAsPin(TargetRefProperty, TargetRefAddress);
42 Возвращает SourceRefPin.PinCategory == TargetRefPin.PinCategory && SourceRefPin.ContainerType == TargetRefPin.ContainerType && SourceRefPin.PinSubCategoryObject == TargetRefPin.PinSubCategoryObject
```

<a id="sym-752061"></a>

## UE::StateTree::PropertyRefHelpers::IsNativePropertyRefCompatibleWithProperty

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyRefHelpers.cpp, строка 46 · function

```
bool UE::StateTree::PropertyRefHelpers::IsNativePropertyRefCompatibleWithProperty(const FProperty & RefProperty,const FProperty & SourceProperty)
```

AST · строки 46–204

```
48 Вызывает check(IsPropertyRef(RefProperty))
50 Объявляет — const FProperty* TestProperty = &SourceProperty;
51 Объявляет — const bool bCanTargetRefArray = RefProperty.HasMetaData(CanRefToArrayName);
52 Объявляет — const bool bIsTargetRefArray = RefProperty.HasMetaData(IsRefToArrayName);
54 Если (bIsTargetRefArray || bCanTargetRefArray)
56   Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(TestProperty))
58     Записывает в TestProperty значение ArrayProperty->Inner
60   Иначе
60     Если (!bCanTargetRefArray)
62       Возвращает false
66 Объявляет — FString TargetTypeNameFullStr = RefProperty.GetMetaData(RefTypeName);
67 Если (TargetTypeNameFullStr.IsEmpty())
69   Возвращает false
72 Вызывает TargetTypeNameFullStr.RemoveSpacesInline()
74 Объявляет — TArray<FString> TargetTypes;
75 Вызывает TargetTypeNameFullStr.ParseIntoArray(TargetTypes, TEXT(","), true)
77 Объявляет — const FStructProperty* SourceStructProperty = CastField<FStructProperty>(TestProperty);
79 Перебор — for (const FString& TargetTypeNameStr : TargetTypes)
81   Объявляет — const FName TargetTypeName = FName(*TargetTypeNameStr);
83   Если (SourceStructProperty && SourceStructProperty->Struct == FStateTreePropertyRef::StaticStruct())
86     Объявляет — const FName SourceTypeName(SourceStructProperty->GetMetaData(RefTypeName));
87     Объявляет — const bool bIsSourceRefArray = SourceStructProperty->GetBoolMetaData(IsRefToArrayName);
88     Если (SourceTypeName == TargetTypeName && bIsSourceRefArray == bIsTargetRefArray)
90       Возвращает true
95   Если (TargetTypeName == BoolName)
97     Если (TestProperty->IsA<FBoolProperty>())
99       Возвращает true
102   Иначе
102     Если (TargetTypeName == ByteName)
104       Если (TestProperty->IsA<FByteProperty>())
106         Возвращает true
109     Иначе
109       Если (TargetTypeName == Int32Name)
111         Если (TestProperty->IsA<FIntProperty>())
113           Возвращает true
116       Иначе
116         Если (TargetTypeName == Int64Name)
118           Если (TestProperty->IsA<FInt64Property>())
120             Возвращает true
123         Иначе
123           Если (TargetTypeName == FloatName)
125             Если (TestProperty->IsA<FFloatProperty>())
127               Возвращает true
130           Иначе
130             Если (TargetTypeName == DoubleName)
132               Если (TestProperty->IsA<FDoubleProperty>())
134                 Возвращает true
137             Иначе
137               Если (TargetTypeName == NameName)
139                 Если (TestProperty->IsA<FNameProperty>())
141                   Возвращает true
145               Иначе
145                 Если (TargetTypeName == StringName)
148                   Если (TestProperty->IsA<FStrProperty>())
150                     Возвращает true
153                 Иначе
153                   Если (TargetTypeName == TextName)
155                     Если (TestProperty->IsA<FTextProperty>())
157                       Возвращает true
160                   Иначе
162                     Объявляет — UField* TargetRefField = UClass::TryFindTypeSlow<UField>(TargetTypeNameStr);
163                     Если (!TargetRefField)
165                       Записывает в TargetRefField значение LoadObject<UField>(nullptr, *TargetTypeNameStr)
168                     Если (SourceStructProperty)
171                       Если (SourceStructProperty->Struct == TargetRefField)
173                         Возвращает true
177                     Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(TestProperty))
180                       Если (ObjectProperty->PropertyClass == TargetRefField)
182                         Возвращает true
186                     Иначе
186                       Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(TestProperty))
188                         Если (EnumProperty->GetEnum() == TargetRefField)
190                           Возвращает true
193                       Иначе
193                         Если (const FByteProperty* ByteProperty = CastField<FByteProperty>(TestProperty))
195                           Если (ByteProperty->Enum == TargetRefField)
197                             Возвращает true
203 Возвращает false
```

<a id="sym-752062"></a>

## UE::StateTree::PropertyRefHelpers::IsPropertyRefCompatibleWithProperty

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyRefHelpers.cpp, строка 206 · function

```
bool UE::StateTree::PropertyRefHelpers::IsPropertyRefCompatibleWithProperty(const FProperty & RefProperty,const FProperty & SourceProperty,const void * PropertyRefAddress,const void * SourceAddress)
```

AST · строки 206–230

```
208 Вызывает check(PropertyRefAddress)
209 Вызывает check(IsPropertyRef(RefProperty))
211 Если (IsPropertyRef(SourceProperty))
213   Возвращает ArePropertyRefsCompatible(RefProperty, SourceProperty, PropertyRefAddress, SourceAddress)
216 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(&RefProperty))
218   Если (StructProperty->Struct == FStateTreePropertyRef::StaticStruct())
220     Возвращает IsNativePropertyRefCompatibleWithProperty(RefProperty, SourceProperty)
222   Иначе
222     Если (StructProperty->Struct == FStateTreeBlueprintPropertyRef::StaticStruct())
224       Возвращает IsBlueprintPropertyRefCompatibleWithProperty(SourceProperty, PropertyRefAddress)
228 Вызывает checkNoEntry()
229 Возвращает false
```

<a id="sym-752063"></a>

## UE::StateTree::PropertyRefHelpers::IsPropertyAccessibleForPropertyRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyRefHelpers.cpp, строка 232 · function

```
bool UE::StateTree::PropertyRefHelpers::IsPropertyAccessibleForPropertyRef(const FProperty & SourceProperty,FStateTreeBindableStructDesc SourceStruct,bool bIsOutput)
```

AST · строки 232–258

```
234 Выбор ветви — switch (SourceStruct.DataSource)
236   Ветка EStateTreeBindableStructSource::Parameter
237   Ветка EStateTreeBindableStructSource::StateParameter
238   Ветка EStateTreeBindableStructSource::TransitionEvent
239   Ветка EStateTreeBindableStructSource::StateEvent
240     Возвращает true
242   Ветка EStateTreeBindableStructSource::Context
243   Ветка EStateTreeBindableStructSource::Condition
244   Ветка EStateTreeBindableStructSource::Consideration
245   Ветка EStateTreeBindableStructSource::PropertyFunction
246     Возвращает false
248   Ветка EStateTreeBindableStructSource::GlobalTask
249   Ветка EStateTreeBindableStructSource::Evaluator
250   Ветка EStateTreeBindableStructSource::Task
251     Возвращает bIsOutput || IsPropertyRef(SourceProperty)
253   Ветка default
254     Вызывает checkNoEntry()
257 Возвращает false
```

<a id="sym-752064"></a>

## UE::StateTree::PropertyRefHelpers::IsPropertyAccessibleForPropertyRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyRefHelpers.cpp, строка 261 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UE::StateTree::PropertyRefHelpers::IsPropertyAccessibleForPropertyRef(TConstArrayView<FStateTreePropertyPathIndirection> SourcePropertyPathIndirections,FStateTreeBindableStructDesc SourceStruct)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 261–264

```
263 Возвращает false
```

<a id="sym-752065"></a>

## UE::StateTree::PropertyRefHelpers::IsPropertyAccessibleForPropertyRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyRefHelpers.cpp, строка 267 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UE::StateTree::PropertyRefHelpers::IsPropertyAccessibleForPropertyRef(TConstArrayView<FPropertyBindingPathIndirection> SourcePropertyPathIndirections,FStateTreeBindableStructDesc SourceStruct)
```

AST · строки 267–280

```
269 Объявляет — bool bIsOutput = false;
270 Перебор — for (const FPropertyBindingPathIndirection& Indirection : SourcePropertyPathIndirections)
272   Если (UE::StateTree::GetUsageFromMetaData(Indirection.GetProperty()) == EStateTreePropertyUsage::Output)
274     Записывает в bIsOutput значение true
275     Выходит из ближайшего цикла или switch — break;
279 Возвращает IsPropertyAccessibleForPropertyRef(*SourcePropertyPathIndirections.Last().GetProperty(), SourceStruct, bIsOutput)
```

<a id="sym-752066"></a>

## UE::StateTree::PropertyRefHelpers::IsPropertyAccessibleForPropertyRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyRefHelpers.cpp, строка 282 · function

```
bool UE::StateTree::PropertyRefHelpers::IsPropertyAccessibleForPropertyRef(const FProperty & SourceProperty,TConstArrayView<FBindingChainElement> BindingChain,FStateTreeBindableStructDesc SourceStruct)
```

AST · строки 282–298

```
284 Объявляет — bool bIsOutput = UE::StateTree::GetUsageFromMetaData(&SourceProperty) == EStateTreePropertyUsage::Output;
285 Перебор — for (const FBindingChainElement& ChainElement : BindingChain)
287   Если (const FProperty* Property = ChainElement.Field.Get<FProperty>())
289     Если (UE::StateTree::GetUsageFromMetaData(Property) == EStateTreePropertyUsage::Output)
291       Записывает в bIsOutput значение true
292       Выходит из ближайшего цикла или switch — break;
297 Возвращает IsPropertyAccessibleForPropertyRef(SourceProperty, SourceStruct, bIsOutput)
```

<a id="sym-752067"></a>

## UE::StateTree::PropertyRefHelpers::GetBlueprintPropertyRefInternalTypeAsPin

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyRefHelpers.cpp, строка 300 · function

```
FEdGraphPinType UE::StateTree::PropertyRefHelpers::GetBlueprintPropertyRefInternalTypeAsPin(const FStateTreeBlueprintPropertyRef & PropertyRef)
```

AST · строки 300–385

```
302 Объявляет — FEdGraphPinType PinType;
303 Записывает в PinType.PinSubCategory значение NAME_None
305 Если (PropertyRef.IsRefToArray())
307   Записывает в PinType.ContainerType значение EPinContainerType::Array
310 Выбор ветви — switch (PropertyRef.GetRefType())
312   Ветка EStateTreePropertyRefType::None
313     Выходит из ближайшего цикла или switch — break;
315   Ветка EStateTreePropertyRefType::Bool
316     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Boolean
317     Выходит из ближайшего цикла или switch — break;
319   Ветка EStateTreePropertyRefType::Byte
320     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Byte
321     Выходит из ближайшего цикла или switch — break;
323   Ветка EStateTreePropertyRefType::Int32
324     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Int
325     Выходит из ближайшего цикла или switch — break;
327   Ветка EStateTreePropertyRefType::Int64
328     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Int64
329     Выходит из ближайшего цикла или switch — break;
331   Ветка EStateTreePropertyRefType::Float
332     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Real
333     Записывает в PinType.PinSubCategory значение UEdGraphSchema_K2::PC_Float
334     Выходит из ближайшего цикла или switch — break;
336   Ветка EStateTreePropertyRefType::Double
337     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Real
338     Записывает в PinType.PinSubCategory значение UEdGraphSchema_K2::PC_Double
339     Выходит из ближайшего цикла или switch — break;
341   Ветка EStateTreePropertyRefType::Name
342     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Name
343     Выходит из ближайшего цикла или switch — break;
345   Ветка EStateTreePropertyRefType::String
346     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_String
347     Выходит из ближайшего цикла или switch — break;
349   Ветка EStateTreePropertyRefType::Text
350     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Text
351     Выходит из ближайшего цикла или switch — break;
353   Ветка EStateTreePropertyRefType::Enum
354     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Enum
355     Записывает в PinType.PinSubCategoryObject значение PropertyRef.GetTypeObject()
356     Если (UEnum* Enum = Cast<UEnum>(PinType.PinSubCategoryObject))
358       Если (Enum->GetMaxEnumValue() <= (int64)std::numeric_limits<uint8>::max())
361         Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Byte
364     Иначе
366       Вызывает UE_LOGF(LogStateTree, Warning, "The property ref of type enum has an invalid enum. %ls", *GetFullNameSafe(PinType.PinSubCategoryObject.Get()))
368     Выходит из ближайшего цикла или switch — break;
370   Ветка EStateTreePropertyRefType::Struct
371     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Struct
372     Записывает в PinType.PinSubCategoryObject значение PropertyRef.GetTypeObject()
373     Выходит из ближайшего цикла или switch — break;
375   Ветка EStateTreePropertyRefType::Object
376     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Object
377     Записывает в PinType.PinSubCategoryObject значение PropertyRef.GetTypeObject()
378     Выходит из ближайшего цикла или switch — break;
380   Ветка default
381     Вызывает ensureMsgf(false, TEXT("Unhandled type %s"), *UEnum::GetValueAsString(PropertyRef.GetRefType()))
382     Выходит из ближайшего цикла или switch — break;
384 Возвращает PinType
```

<a id="sym-752068"></a>

## UE::StateTree::PropertyRefHelpers::GetNativePropertyRefInternalTypeAsPin

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyRefHelpers.cpp, строка 387 · function

```
FEdGraphPinType UE::StateTree::PropertyRefHelpers::GetNativePropertyRefInternalTypeAsPin(const FProperty & RefProperty)
```

AST · строки 387–395

```
389 Объявляет — TArray<FEdGraphPinType, TInlineAllocator<1>> PinTypes = GetPropertyRefInternalTypesAsPins(RefProperty);
390 Если (PinTypes.Num() == 1)
392   Возвращает PinTypes[0]
394 Возвращает FEdGraphPinType()
```

<a id="sym-752069"></a>

## UE::StateTree::PropertyRefHelpers::GetPropertyRefInternalTypeAsPin

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyRefHelpers.cpp, строка 397 · function

```
FEdGraphPinType UE::StateTree::PropertyRefHelpers::GetPropertyRefInternalTypeAsPin(const FProperty & RefProperty,const void * PropertyRefAddress)
```

AST · строки 397–417

```
399 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(&RefProperty))
401   Если (StructProperty->Struct == FStateTreePropertyRef::StaticStruct())
403     Возвращает GetNativePropertyRefInternalTypeAsPin(RefProperty)
405   Иначе
405     Если (StructProperty->Struct == FStateTreeBlueprintPropertyRef::StaticStruct())
408       Если (PropertyRefAddress)
410         Возвращает GetBlueprintPropertyRefInternalTypeAsPin(*reinterpret_cast<const FStateTreeBlueprintPropertyRef*>(PropertyRefAddress))
415 Вызывает checkNoEntry()
416 Возвращает FEdGraphPinType()
```

<a id="sym-752070"></a>

## UE::StateTree::PropertyRefHelpers::GetBlueprintPropertyRefInternalTypeFromPin

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyRefHelpers.cpp, строка 419 · function

```
void UE::StateTree::PropertyRefHelpers::GetBlueprintPropertyRefInternalTypeFromPin(const FEdGraphPinType & PinType,EStateTreePropertyRefType & OutRefType,bool & bOutIsArray,UObject * & OutObjectType)
```

AST · строки 419–523

```
421 Записывает в OutRefType значение EStateTreePropertyRefType::None
422 Записывает в bOutIsArray значение false
423 Записывает в OutObjectType значение nullptr
426 Выбор ветви — switch (PinType.ContainerType)
428   Ветка EPinContainerType::Array
429     Записывает в bOutIsArray значение true
430     Выходит из ближайшего цикла или switch — break;
431   Ветка EPinContainerType::Set
432     Вызывает ensureMsgf(false, TEXT("Unsuported container type [Set] "))
433     Выходит из ближайшего цикла или switch — break;
434   Ветка EPinContainerType::Map
435     Вызывает ensureMsgf(false, TEXT("Unsuported container type [Map] "))
436     Выходит из ближайшего цикла или switch — break;
437   Ветка default
438     Выходит из ближайшего цикла или switch — break;
442 Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Boolean)
444   Записывает в OutRefType значение EStateTreePropertyRefType::Bool
446 Иначе
446   Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Byte)
448     Если (UEnum* Enum = Cast<UEnum>(PinType.PinSubCategoryObject))
450       Записывает в OutRefType значение EStateTreePropertyRefType::Enum
451       Записывает в OutObjectType значение PinType.PinSubCategoryObject.Get()
453     Иначе
455       Записывает в OutRefType значение EStateTreePropertyRefType::Byte
458   Иначе
458     Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Int)
460       Записывает в OutRefType значение EStateTreePropertyRefType::Int32
462     Иначе
462       Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Int64)
464         Записывает в OutRefType значение EStateTreePropertyRefType::Int64
466       Иначе
466         Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Real)
468           Если (PinType.PinSubCategory == UEdGraphSchema_K2::PC_Float)
470             Записывает в OutRefType значение EStateTreePropertyRefType::Float
472           Иначе
472             Если (PinType.PinSubCategory == UEdGraphSchema_K2::PC_Double)
474               Записывает в OutRefType значение EStateTreePropertyRefType::Double
477         Иначе
477           Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Name)
479             Записывает в OutRefType значение EStateTreePropertyRefType::Name
481           Иначе
481             Если (PinType.PinCategory == UEdGraphSchema_K2::PC_String)
483               Записывает в OutRefType значение EStateTreePropertyRefType::String
485             Иначе
485               Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Text)
487                 Записывает в OutRefType значение EStateTreePropertyRefType::Text
489               Иначе
489                 Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Enum)
491                   Записывает в OutRefType значение EStateTreePropertyRefType::Enum
492                   Записывает в OutObjectType значение PinType.PinSubCategoryObject.Get()
494                 Иначе
494                   Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Struct)
496                     Записывает в OutRefType значение EStateTreePropertyRefType::Struct
497                     Записывает в OutObjectType значение PinType.PinSubCategoryObject.Get()
499                   Иначе
499                     Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Object)
501                       Записывает в OutRefType значение EStateTreePropertyRefType::Object
502                       Записывает в OutObjectType значение PinType.PinSubCategoryObject.Get()
504                     Иначе
504                       Если (PinType.PinCategory == UEdGraphSchema_K2::PC_SoftObject)
506                         Записывает в OutRefType значение EStateTreePropertyRefType::SoftObject
507                         Записывает в OutObjectType значение PinType.PinSubCategoryObject.Get()
509                       Иначе
509                         Если (PinType.PinCategory == UEdGraphSchema_K2::PC_Class)
511                           Записывает в OutRefType значение EStateTreePropertyRefType::Class
512                           Записывает в OutObjectType значение PinType.PinSubCategoryObject.Get()
514                         Иначе
514                           Если (PinType.PinCategory == UEdGraphSchema_K2::PC_SoftClass)
516                             Записывает в OutRefType значение EStateTreePropertyRefType::SoftClass
517                             Записывает в OutObjectType значение PinType.PinSubCategoryObject.Get()
519                           Иначе
521                             Вызывает ensureMsgf(false, TEXT("Unhandled pin category %s"), *PinType.PinCategory.ToString())
```

<a id="sym-752071"></a>

## UE::StateTree::PropertyRefHelpers::IsPropertyRefMarkedAsOptional

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyRefHelpers.cpp, строка 525 · function

```
bool UE::StateTree::PropertyRefHelpers::IsPropertyRefMarkedAsOptional(const FProperty & RefProperty,const void * PropertyRefAddress)
```

AST · строки 525–542

```
527 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(&RefProperty))
529   Если (StructProperty->Struct == FStateTreePropertyRef::StaticStruct())
531     Возвращает RefProperty.HasMetaData(IsOptionalName)
533   Иначе
533     Если (StructProperty->Struct == FStateTreeBlueprintPropertyRef::StaticStruct())
535       Вызывает check(PropertyRefAddress)
536       Возвращает reinterpret_cast<const FStateTreeBlueprintPropertyRef*>(PropertyRefAddress)->IsOptional()
540 Вызывает checkNoEntry()
541 Возвращает false
```

<a id="sym-752072"></a>

## UE::StateTree::PropertyRefHelpers::GetPropertyRefInternalTypesAsPins

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyRefHelpers.cpp, строка 544 · function

```
TArray<FEdGraphPinType,TInlineAllocator<1>> UE::StateTree::PropertyRefHelpers::GetPropertyRefInternalTypesAsPins(const FProperty & RefProperty)
```

AST · строки 544–645

```
546 Вызывает ensure(IsPropertyRef(RefProperty))
548 Объявляет — const EPinContainerType ContainerType = RefProperty.HasMetaData(IsRefToArrayName) ? EPinContainerType::Array : EPinContainerType::None;
550 Объявляет — TArray<FEdGraphPinType, TInlineAllocator<1>> PinTypes;
552 Объявляет — FString TargetTypesString = RefProperty.GetMetaData(RefTypeName);
553 Если (TargetTypesString.IsEmpty())
555   Возвращает PinTypes
558 Объявляет — TArray<FString> TargetTypes;
559 Вызывает TargetTypesString.RemoveSpacesInline()
560 Вызывает TargetTypesString.ParseIntoArray(TargetTypes, TEXT(","), true)
562 Перебор — for (const FString& TargetType : TargetTypes)
564   Объявляет — const FName TargetTypeName = *TargetType;
566   Объявляет — FEdGraphPinType& PinType = PinTypes.AddDefaulted_GetRef();
567   Записывает в PinType.ContainerType значение ContainerType
569   Если (TargetTypeName == BoolName)
571     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Boolean
573   Иначе
573     Если (TargetTypeName == ByteName)
575       Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Byte
577     Иначе
577       Если (TargetTypeName == Int32Name)
579         Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Int
581       Иначе
581         Если (TargetTypeName == Int64Name)
583           Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Int64
585         Иначе
585           Если (TargetTypeName == FloatName)
587             Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Real
588             Записывает в PinType.PinSubCategory значение UEdGraphSchema_K2::PC_Float
590           Иначе
590             Если (TargetTypeName == DoubleName)
592               Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Real
593               Записывает в PinType.PinSubCategory значение UEdGraphSchema_K2::PC_Double
595             Иначе
595               Если (TargetTypeName == NameName)
597                 Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Name
599               Иначе
599                 Если (TargetTypeName == StringName)
601                   Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_String
603                 Иначе
603                   Если (TargetTypeName == TextName)
605                     Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Text
607                   Иначе
609                     Объявляет — UField* TargetRefField = UClass::TryFindTypeSlow<UField>(TargetType);
610                     Если (!TargetRefField)
612                       Записывает в TargetRefField значение LoadObject<UField>(nullptr, *TargetType)
615                     Если (UScriptStruct* Struct = Cast<UScriptStruct>(TargetRefField))
617                       Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Struct
618                       Записывает в PinType.PinSubCategoryObject значение Struct
620                     Иначе
620                       Если (UClass* ObjectClass = Cast<UClass>(TargetRefField))
622                         Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Object
623                         Записывает в PinType.PinSubCategoryObject значение ObjectClass
625                       Иначе
625                         Если (UEnum* Enum = Cast<UEnum>(TargetRefField))
627                           Записывает в PinType.PinSubCategoryObject значение Enum
628                           Если (Enum->GetCppForm() == UEnum::ECppForm::EnumClass)
630                             Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Enum
632                           Иначе
635                             Записывает в PinType.PinCategory значение UEdGraphSchema_K2::PC_Byte
638                         Иначе
640                           Вызывает checkf(false, TEXT("Typename in meta-data (%s) is invalid"), *TargetType)
644 Возвращает PinTypes
```

<a id="sym-752073"></a>

## UE::StateTree::PropertyRefHelpers::IsBlueprintPropertyRefCompatibleWithProperty

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyRefHelpers.cpp, строка 648 · function

```
bool UE::StateTree::PropertyRefHelpers::IsBlueprintPropertyRefCompatibleWithProperty(const FProperty & SourceProperty,const void * PropertyRefAddress)
```

AST · строки 648–722

```
650 Объявляет — const FStateTreeBlueprintPropertyRef& PropertyRef = *reinterpret_cast<const FStateTreeBlueprintPropertyRef*>(PropertyRefAddress);
651 Объявляет — const FProperty* TestProperty = &SourceProperty;
652 Если (PropertyRef.IsRefToArray())
654   Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(TestProperty))
656     Записывает в TestProperty значение ArrayProperty->Inner
658   Иначе
660     Возвращает false
664 Выбор ветви — switch (PropertyRef.GetRefType())
666   Ветка EStateTreePropertyRefType::None
667     Возвращает false
669   Ветка EStateTreePropertyRefType::Bool
670     Возвращает Validator<bool>::IsValid(*TestProperty)
672   Ветка EStateTreePropertyRefType::Byte
673     Возвращает Validator<uint8>::IsValid(*TestProperty)
675   Ветка EStateTreePropertyRefType::Int32
676     Возвращает Validator<int32>::IsValid(*TestProperty)
678   Ветка EStateTreePropertyRefType::Int64
679     Возвращает Validator<int64>::IsValid(*TestProperty)
681   Ветка EStateTreePropertyRefType::Float
682     Возвращает Validator<float>::IsValid(*TestProperty)
684   Ветка EStateTreePropertyRefType::Double
685     Возвращает Validator<double>::IsValid(*TestProperty)
687   Ветка EStateTreePropertyRefType::Name
688     Возвращает Validator<FName>::IsValid(*TestProperty)
690   Ветка EStateTreePropertyRefType::String
691     Возвращает Validator<FString>::IsValid(*TestProperty)
693   Ветка EStateTreePropertyRefType::Text
694     Возвращает Validator<FText>::IsValid(*TestProperty)
696   Ветка EStateTreePropertyRefType::Enum
697     Если (const UEnum* Enum = Cast<UEnum>(PropertyRef.GetTypeObject()))
699       Возвращает IsPropertyCompatibleWithEnum(*TestProperty, *Enum)
701     Возвращает false
703   Ветка EStateTreePropertyRefType::Struct
704     Если (const UScriptStruct* Struct = Cast<UScriptStruct>(PropertyRef.GetTypeObject()))
706       Возвращает IsPropertyCompatibleWithStruct(*TestProperty, *Struct)
708     Возвращает false
710   Ветка EStateTreePropertyRefType::Object
711     Если (const UClass* Class = Cast<UClass>(PropertyRef.GetTypeObject()))
713       Возвращает IsPropertyCompatibleWithClass(*TestProperty, *Class)
715     Возвращает false
717   Ветка default
718     Вызывает checkNoEntry()
721 Возвращает false
```

<a id="sym-752074"></a>

## UE::StateTree::PropertyRefHelpers::IsPropertyRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyRefHelpers.cpp, строка 724 · function

```
bool UE::StateTree::PropertyRefHelpers::IsPropertyRef(const FProperty & Property)
```

AST · строки 724–732

```
726 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(&Property))
728   Возвращает StructProperty->Struct->IsChildOf(FStateTreePropertyRef::StaticStruct())
731 Возвращает false
```

<a id="sym-752075"></a>

## UE::StateTree::PropertyRefHelpers::IsPropertyCompatibleWithEnum

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyRefHelpers.cpp, строка 734 · function

```
bool UE::StateTree::PropertyRefHelpers::IsPropertyCompatibleWithEnum(const FProperty & Property,const UEnum & Enum)
```

AST · строки 734–741

```
736 Если (const FEnumProperty* EnumProperty = CastField<FEnumProperty>(&Property))
738   Возвращает EnumProperty->GetEnum() == &Enum
740 Возвращает false
```

<a id="sym-752076"></a>

## UE::StateTree::PropertyRefHelpers::IsPropertyCompatibleWithClass

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyRefHelpers.cpp, строка 743 · function

```
bool UE::StateTree::PropertyRefHelpers::IsPropertyCompatibleWithClass(const FProperty & Property,const UClass & Class)
```

AST · строки 743–750

```
745 Если (const FObjectProperty* ObjectProperty = CastField<FObjectProperty>(&Property))
747   Возвращает ObjectProperty->PropertyClass == &Class
749 Возвращает false
```

<a id="sym-752077"></a>

## UE::StateTree::PropertyRefHelpers::IsPropertyCompatibleWithStruct

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreePropertyRefHelpers.cpp, строка 752 · function

```
bool UE::StateTree::PropertyRefHelpers::IsPropertyCompatibleWithStruct(const FProperty & Property,const UScriptStruct & Struct)
```

AST · строки 752–759

```
754 Если (const FStructProperty* StructProperty = CastField<FStructProperty>(&Property))
756   Возвращает StructProperty->Struct == &Struct
758 Возвращает false
```

<a id="sym-752078"></a>

## FStateTreeReference::SyncParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeReference.cpp, строка 8 · function

```
void FStateTreeReference::SyncParameters()
```

AST · строки 8–34

```
10 Если (StateTree == nullptr)
12   Вызывает Parameters.Reset()
14 Иначе
17   Вызывает Parameters.MigrateToNewBagInstanceWithOverrides(StateTree->GetDefaultParameters(), PropertyOverrides)
20   Если (!PropertyOverrides.IsEmpty())
22     Если (const UPropertyBag* Bag = Parameters.GetPropertyBagStruct())
24       Цикл — for (TArray<FGuid>::TIterator It = PropertyOverrides.CreateIterator(); It; ++It)
26         Если (!Bag->FindPropertyDescByID(*It))
28           Вызывает It.RemoveCurrentSwap()
```

<a id="sym-752079"></a>

## FStateTreeReference::RequiresParametersSync

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeReference.cpp, строка 36 · function

```
bool FStateTreeReference::RequiresParametersSync() const
```

AST · строки 36–85

```
38 Объявляет — bool bShouldSync = false;
40 Если (StateTree)
42   Объявляет — const FInstancedPropertyBag& DefaultParameters = StateTree->GetDefaultParameters();
43   Объявляет — const UPropertyBag* DefaultParametersBag = DefaultParameters.GetPropertyBagStruct();
44   Объявляет — const UPropertyBag* ParametersBag = Parameters.GetPropertyBagStruct();
47   Если (DefaultParametersBag != ParametersBag)
49     Записывает в bShouldSync значение true
51   Иначе
51     Если (ParametersBag && DefaultParametersBag)
54       Объявляет — const uint8* SourceAddress = DefaultParameters.GetValue().GetMemory();
55       Объявляет — const uint8* TargetAddress = Parameters.GetValue().GetMemory();
56       Вызывает check(SourceAddress)
57       Вызывает check(TargetAddress)
59       Перебор — for (const FPropertyBagPropertyDesc& Desc : ParametersBag->GetPropertyDescs())
62         Если (PropertyOverrides.Contains(Desc.ID))
64           Переходит к следующей итерации — continue;
67         Объявляет — const uint8* SourceValueAddress = SourceAddress + Desc.CachedProperty->GetOffset_ForInternal();
68         Объявляет — const uint8* TargetValueAddress = TargetAddress + Desc.CachedProperty->GetOffset_ForInternal();
69         Если (!Desc.CachedProperty->Identical(SourceValueAddress, TargetValueAddress))
72           Записывает в bShouldSync значение true
73           Выходит из ближайшего цикла или switch — break;
78 Иначе
81   Записывает в bShouldSync значение Parameters.IsValid()
84 Возвращает bShouldSync
```

<a id="sym-752080"></a>

## FStateTreeReference::ConditionallySyncParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeReference.cpp, строка 87 · function

```
void FStateTreeReference::ConditionallySyncParameters() const
```

AST · строки 87–95

```
89 Если (RequiresParametersSync())
91   Объявляет — FStateTreeReference* NonConstThis = const_cast<FStateTreeReference*>(this);
92   Вызывает NonConstThis->SyncParameters()
93   Вызывает UE_LOGF(LogStateTree, Log, "Parameters for '%ls' stored in StateTreeReference were auto-fixed to be usable at runtime.", *GetNameSafe(StateTree))
```

<a id="sym-752081"></a>

## FStateTreeReference::SetPropertyOverridden

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeReference.cpp, строка 97 · function

```
void FStateTreeReference::SetPropertyOverridden(const FGuid PropertyID,const bool bIsOverridden)
```

AST · строки 97–108

```
99 Если (bIsOverridden)
101   Вызывает PropertyOverrides.AddUnique(PropertyID)
103 Иначе
105   Вызывает PropertyOverrides.Remove(PropertyID)
106   Вызывает ConditionallySyncParameters()
```

<a id="sym-752082"></a>

## FStateTreeReference::Serialize

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeReference.cpp, строка 110 · function

```
bool FStateTreeReference::Serialize(FStructuredArchive::FSlot Slot)
```

AST с фрагментами · строки 110–118

```
112 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FGuid StateTreeCustomVersion = FStateTreeCustomVersion::GUID;
114 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Slot.GetUnderlyingArchive().UsingCustomVersion(StateTreeCustomVersion);
117 Возвращает false
```

<a id="sym-752083"></a>

## FStateTreeReference::PostSerialize

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeReference.cpp, строка 120 · function

```
void FStateTreeReference::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 120–138

```
122 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const int32 CurrentStateTreeCustomVersion = Ar.CustomVer(FStateTreeCustomVersion::GUID);
124 Объявляет — constexpr int32 OverridableParametersVersion = FStateTreeCustomVersion::OverridableParameters;
125 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (CurrentStateTreeCustomVersion < OverridableParametersVersion)
130 Если (const UPropertyBag* Bag = Parameters.GetPropertyBagStruct())
132   Перебор — for (const FPropertyBagPropertyDesc& Desc : Bag->GetPropertyDescs())
134     Вызывает PropertyOverrides.Add(Desc.ID)
```

<a id="sym-752084"></a>

## UStateTreeSchema::IsChildOfBlueprintBase

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeSchema.cpp, строка 27 · function

```
bool UStateTreeSchema::IsChildOfBlueprintBase(const UClass * InClass)
```

AST · строки 27–30

```
29 Возвращает InClass->IsChildOf<UStateTreeNodeBlueprintBase>()
```

<a id="sym-752085"></a>

## UStateTreeSchema::GetGlobalParameterDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeSchema.cpp, строка 32 · function

```
EStateTreeParameterDataType UStateTreeSchema::GetGlobalParameterDataType() const
```

AST · строки 32–35

```
34 Возвращает EStateTreeParameterDataType::GlobalParameterData
```

<a id="sym-752086"></a>

## UStateTreeSchema::GetStateSelectionRules

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeSchema.cpp, строка 37 · function

```
EStateTreeStateSelectionRules UStateTreeSchema::GetStateSelectionRules() const
```

AST · строки 37–51

```
39 Объявляет — EStateTreeStateSelectionRules Result = EStateTreeStateSelectionRules::None;
40 Если (UE::StateTree::Private::bCompletedTransitionStatesCreateNewStates)
42   Обновляет Result операцией |= с EStateTreeStateSelectionRules::CompletedTransitionStatesCreateNewStates
45 Если (UE::StateTree::Private::bCompletedStateBeforeTransitionSourceFailsTransition)
47   Обновляет Result операцией |= с EStateTreeStateSelectionRules::CompletedStateBeforeTransitionSourceFailsTransition
50 Возвращает Result
```

<a id="sym-752087"></a>

## UE::StateTree::FActiveStatePath::FActiveStatePath

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeStatePath.cpp, строка 13 · function

```
UE::StateTree::FActiveStatePath::FActiveStatePath(TNotNull<const UStateTree * > InStateTree,const TArrayView<const FActiveState> InElements)
```

AST · строки 13–29

```
14 Инициализирует — : StateTree(InStateTree) , States(InElements)
17 Ветка препроцессора — #if WITH_STATETREE_DEBUG
18   Объявляет — bool bIsValid = true;
19   Перебор — for (const FActiveState& Element : InElements)
21     Если (!Element.GetStateHandle().IsValid() || Element.GetStateHandle().IsCompletionState())
23       Записывает в bIsValid значение false
24       Выходит из ближайшего цикла или switch — break;
27   Вызывает checkf(bIsValid, TEXT("Contains an invalid handle."))
```

<a id="sym-752088"></a>

## UE::StateTree::FActiveStatePath::FActiveStatePath

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeStatePath.cpp, строка 31 · function

```
UE::StateTree::FActiveStatePath::FActiveStatePath(TNotNull<const UStateTree * > InStateTree,TArray<FActiveState> InElements)
```

AST · строки 31–47

```
32 Инициализирует — : StateTree(InStateTree) , States(MoveTemp(InElements))
35 Ветка препроцессора — #if WITH_STATETREE_DEBUG
36   Объявляет — bool bIsValid = true;
37   Перебор — for (const FActiveState& Element : InElements)
39     Если (!Element.GetStateHandle().IsValid() || Element.GetStateHandle().IsCompletionState())
41       Записывает в bIsValid значение false
42       Выходит из ближайшего цикла или switch — break;
45   Вызывает checkf(bIsValid, TEXT("Contains an invalid handle."))
```

<a id="sym-752089"></a>

## UE::StateTree::FActiveStatePath::Matches

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeStatePath.cpp, строка 49 · function

```
bool UE::StateTree::FActiveStatePath::Matches(const TArrayView<const FActiveState> & A,const TArrayView<const FActiveState> & B)
```

AST · строки 49–52

```
51 Возвращает A.Num() == B.Num() && Intersect(A, B).Num() == A.Num()
```

<a id="sym-752090"></a>

## UE::StateTree::FActiveStatePath::Matches

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeStatePath.cpp, строка 54 · function

```
bool UE::StateTree::FActiveStatePath::Matches(const FActiveStatePath & Other) const
```

AST · строки 54–57

```
56 Возвращает Matches(MakeConstArrayView(States), MakeConstArrayView(Other.States))
```

<a id="sym-752091"></a>

## UE::StateTree::FActiveStatePath::Matches

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeStatePath.cpp, строка 59 · function

```
bool UE::StateTree::FActiveStatePath::Matches(const TArrayView<const FActiveState> & States,FActiveState Other)
```

AST · строки 59–62

```
61 Возвращает States.Num() > 0 && States.Last() == Other
```

<a id="sym-752092"></a>

## UE::StateTree::FActiveStatePath::Matches

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeStatePath.cpp, строка 64 · function

```
bool UE::StateTree::FActiveStatePath::Matches(FActiveState Other) const
```

AST · строки 64–67

```
66 Возвращает Matches(MakeConstArrayView(States), Other)
```

<a id="sym-752093"></a>

## UE::StateTree::FActiveStatePath::Matches

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeStatePath.cpp, строка 69 · function

```
bool UE::StateTree::FActiveStatePath::Matches(const TArrayView<const FActiveState> & States,FActiveStateID Other)
```

AST · строки 69–72

```
71 Возвращает States.Num() > 0 && States.Last().GetStateID() == Other
```

<a id="sym-752094"></a>

## UE::StateTree::FActiveStatePath::Matches

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeStatePath.cpp, строка 74 · function

```
bool UE::StateTree::FActiveStatePath::Matches(FActiveStateID Other) const
```

AST · строки 74–77

```
76 Возвращает Matches(MakeConstArrayView(States), Other)
```

<a id="sym-752095"></a>

## UE::StateTree::FActiveStatePath::Intersect

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeStatePath.cpp, строка 79 · function

```
const TArrayView<const FActiveState> UE::StateTree::FActiveStatePath::Intersect(const TArrayView<const FActiveState> & A,const TArrayView<const FActiveState> & B)
```

AST · строки 79–99

```
82 Если (A.Num() == B.Num() && A.Num() > 0 && A.Last() == B.Last())
86   Возвращает A
89 Объявляет — int32 MatchIndex = 0;
90 Объявляет — const int32 MinNum = FMath::Min(A.Num(), B.Num());
91 Цикл — for (MatchIndex = 0; MatchIndex < MinNum; ++MatchIndex)
93   Если (A[MatchIndex] != B[MatchIndex])
95     Выходит из ближайшего цикла или switch — break;
98 Возвращает MakeConstArrayView(A.GetData(), MatchIndex)
```

<a id="sym-752096"></a>

## UE::StateTree::FActiveStatePath::Intersect

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeStatePath.cpp, строка 101 · function

```
const TArrayView<const FActiveState> UE::StateTree::FActiveStatePath::Intersect(const FActiveStatePath & Other) const
```

AST · строки 101–104

```
103 Возвращает Intersect(MakeConstArrayView(States), MakeConstArrayView(Other.States))
```

<a id="sym-752097"></a>

## UE::StateTree::FActiveStatePath::StartsWith

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeStatePath.cpp, строка 106 · function

```
bool UE::StateTree::FActiveStatePath::StartsWith(const TArrayView<const FActiveState> & A,const TArrayView<const FActiveState> & B)
```

AST · строки 106–110

```
109 Возвращает B.Num() > 0 ? Contains(A, B.Last()) && A[0] == B[0] : false
```

<a id="sym-752098"></a>

## UE::StateTree::FActiveStatePath::StartsWith

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeStatePath.cpp, строка 112 · function

```
bool UE::StateTree::FActiveStatePath::StartsWith(const FActiveStatePath & Other) const
```

AST · строки 112–115

```
114 Возвращает StartsWith(MakeConstArrayView(States), MakeConstArrayView(Other.States))
```

<a id="sym-752099"></a>

## UE::StateTree::FActiveStatePath::Contains

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeStatePath.cpp, строка 117 · function

```
bool UE::StateTree::FActiveStatePath::Contains(const TArrayView<const FActiveState> & States,FActiveState Other)
```

Возвращает результат States.Contains с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает States.Contains(Other)
```

<a id="sym-752100"></a>

## UE::StateTree::FActiveStatePath::Contains

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeStatePath.cpp, строка 122 · function

```
bool UE::StateTree::FActiveStatePath::Contains(FActiveState Other) const
```

AST · строки 122–125

```
124 Возвращает Contains(MakeConstArrayView(States), Other)
```

<a id="sym-752101"></a>

## UE::StateTree::FActiveStatePath::Contains

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeStatePath.cpp, строка 127 · function

```
bool UE::StateTree::FActiveStatePath::Contains(const TArrayView<const FActiveState> & States,FActiveStateID Other)
```

AST · строки 127–134

```
129 Возвращает Other.IsValid() && States.ContainsByPredicate([Other](const FActiveState& Element) { return Element.GetStateID() == Other; })
```

<a id="sym-752102"></a>

## UE::StateTree::FActiveStatePath::Contains::__anon035dbdc90102

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeStatePath.cpp, строка 131 · function

```
UE::StateTree::FActiveStatePath::Contains::__anon035dbdc90102(const FActiveState& Element)
```

Лямбда AST · строки 131–133

```
130 Захват лямбды — [Other]
132 Возвращает Element.GetStateID() == Other
```

<a id="sym-752103"></a>

## UE::StateTree::FActiveStatePath::Contains

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeStatePath.cpp, строка 136 · function

```
bool UE::StateTree::FActiveStatePath::Contains(FActiveStateID Other) const
```

AST · строки 136–139

```
138 Возвращает Contains(MakeConstArrayView(States), Other)
```

<a id="sym-752104"></a>

## UE::StateTree::FActiveStatePath::IndexOf

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeStatePath.cpp, строка 141 · function

```
int32 UE::StateTree::FActiveStatePath::IndexOf(const TArrayView<const FActiveState> & States,FActiveState Other)
```

Возвращает результат States.IndexOfByKey с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает States.IndexOfByKey(Other)
```

<a id="sym-752105"></a>

## UE::StateTree::FActiveStatePath::IndexOf

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeStatePath.cpp, строка 146 · function

```
int32 UE::StateTree::FActiveStatePath::IndexOf(FActiveState Other) const
```

AST · строки 146–149

```
148 Возвращает IndexOf(MakeConstArrayView(States), Other)
```

<a id="sym-752106"></a>

## UE::StateTree::FActiveStatePath::IndexOf

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeStatePath.cpp, строка 151 · function

```
int32 UE::StateTree::FActiveStatePath::IndexOf(const TArrayView<const FActiveState> & States,FActiveStateID Other)
```

AST · строки 151–159

```
153 Возвращает Other.IsValid() ? States.IndexOfByPredicate([Other](const FActiveState& Element) { return Element.GetStateID() == Other; }) : INDEX_NONE
```

<a id="sym-752107"></a>

## UE::StateTree::FActiveStatePath::IndexOf::__anon035dbdc90202

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeStatePath.cpp, строка 155 · function

```
UE::StateTree::FActiveStatePath::IndexOf::__anon035dbdc90202(const FActiveState& Element)
```

Лямбда AST · строки 155–157

```
154 Захват лямбды — [Other]
156 Возвращает Element.GetStateID() == Other
```

<a id="sym-752108"></a>

## UE::StateTree::FActiveStatePath::IndexOf

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeStatePath.cpp, строка 161 · function

```
int32 UE::StateTree::FActiveStatePath::IndexOf(FActiveStateID Other) const
```

AST · строки 161–164

```
163 Возвращает IndexOf(MakeConstArrayView(States), Other)
```

<a id="sym-752109"></a>

## UE::StateTree::FActiveStatePath::Describe

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeStatePath.cpp, строка 166 · function

```
TValueOrError<FString,void> UE::StateTree::FActiveStatePath::Describe(TNotNull<const UStateTree * > StateTree,const TArrayView<const FActiveState> & States)
```

AST · строки 166–213

```
168 Объявляет — const UStateTree* CurrentTree = StateTree;
169 Объявляет — TStringBuilder<256> Builder;
170 Объявляет — bool bNewTree = true;
171 Перебор — for (const FActiveState& Element : States)
173   Если (!Element.GetStateHandle().IsValid() || Element.GetStateHandle().IsCompletionState())
175     Возвращает MakeError()
179   Если (Builder.Len() > 0)
181     Операция — Builder << TEXT("; ")
183   Если (bNewTree)
185     Операция — Builder << TEXT('{')
186     Вызывает CurrentTree->GetPathName(nullptr, Builder)
187     Операция — Builder << TEXT('}')
188     Записывает в bNewTree значение false
191   Если (!CurrentTree->GetStates().IsValidIndex(Element.GetStateHandle().Index))
193     Возвращает MakeError()
196   Объявляет — const FCompactStateTreeState& State = CurrentTree->GetStates()[Element.GetStateHandle().Index];
197   Операция — Builder << State.Name
198   Операция — Builder << TEXT('(')
199   Операция — Builder << Element.GetStateHandle().Index
200   Операция — Builder << TEXT(')')
202   Если (State.Type == EStateTreeStateType::LinkedAsset)
204     Записывает в CurrentTree значение State.LinkedAsset
205     Если (CurrentTree == nullptr)
207       Возвращает MakeError()
212 Возвращает MakeValue(Builder.ToString())
```

<a id="sym-752110"></a>

## UE::StateTree::FActiveStatePath::Describe

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeStatePath.cpp, строка 215 · function

```
TValueOrError<FString,void> UE::StateTree::FActiveStatePath::Describe() const
```

AST · строки 215–223

```
217 Объявляет — const UStateTree* CurrentTree = StateTree.Get();
218 Если (CurrentTree == nullptr)
220   Возвращает MakeError()
222 Возвращает Describe(CurrentTree, MakeConstArrayView(States))
```

<a id="sym-752111"></a>

## FStateTreeTaskBase::GetDebugInfo

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTaskBase.cpp, строка 9 · function

```
FString FStateTreeTaskBase::GetDebugInfo(const FStateTreeReadOnlyExecutionContext & Context) const
```

AST · строки 9–17

```
12 Объявляет — TStringBuilder<256> Builder;
13 Операция — Builder << TEXT('[')
14 Операция — Builder << Name
15 Операция — Builder << TEXT("]\n")
16 Возвращает Builder.ToString()
```

<a id="sym-752112"></a>

## UE::StateTree::Private::GetInlinedBufferPtr

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTasksStatus.cpp, строка 11 · function

```
uint32 * UE::StateTree::Private::GetInlinedBufferPtr(FStateTreeTasksCompletionStatus::FMaskType * & Buffer)
```

AST · строки 11–14

```
13 Возвращает reinterpret_cast<uint32*>(&Buffer)
```

<a id="sym-752113"></a>

## FStateTreeTasksCompletionStatus::FStateTreeTasksCompletionStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTasksStatus.cpp, строка 17 · function

```
FStateTreeTasksCompletionStatus::FStateTreeTasksCompletionStatus(const FCompactStateTreeFrame & Frame)
```

AST · строки 17–21

```
19 Записывает в BufferNum значение Frame.NumberOfTasksStatusMasks
20 Вызывает MallocBufferIfNeeded()
```

<a id="sym-752114"></a>

## FStateTreeTasksCompletionStatus::~FStateTreeTasksCompletionStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTasksStatus.cpp, строка 23 · function

```
FStateTreeTasksCompletionStatus::~FStateTreeTasksCompletionStatus()
```

AST · строки 23–31

```
25 Если (!UseInlineBuffer())
27   Вызывает FMemory::Free(Buffer)
29 Записывает в Buffer значение nullptr
30 Записывает в BufferNum значение 0
```

<a id="sym-752115"></a>

## FStateTreeTasksCompletionStatus::FStateTreeTasksCompletionStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTasksStatus.cpp, строка 33 · function

```
FStateTreeTasksCompletionStatus::FStateTreeTasksCompletionStatus(const FStateTreeTasksCompletionStatus & Other)
```

AST · строки 33–37

```
34 Инициализирует — : BufferNum(Other.BufferNum)
36 Вызывает CopyBuffer(Other)
```

<a id="sym-752116"></a>

## FStateTreeTasksCompletionStatus::FStateTreeTasksCompletionStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTasksStatus.cpp, строка 39 · function

```
FStateTreeTasksCompletionStatus::FStateTreeTasksCompletionStatus(FStateTreeTasksCompletionStatus && Other)
```

AST · строки 39–45

```
40 Инициализирует — : Buffer(Other.Buffer) , BufferNum(Other.BufferNum)
43 Записывает в Other.Buffer значение nullptr
44 Записывает в Other.BufferNum значение 0
```

<a id="sym-752117"></a>

## FStateTreeTasksCompletionStatus::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTasksStatus.cpp, строка 47 · function

```
FStateTreeTasksCompletionStatus & FStateTreeTasksCompletionStatus::operator =(const FStateTreeTasksCompletionStatus & Other)
```

Границы Ctags · строки 47–54

```
49 Вызывает check(this != &Other)
50 Вызывает this->~FStateTreeTasksCompletionStatus()
51 Записывает в BufferNum значение Other.BufferNum
52 Вызывает CopyBuffer(Other)
53 Возвращает *this
```

<a id="sym-752118"></a>

## FStateTreeTasksCompletionStatus::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTasksStatus.cpp, строка 56 · function

```
FStateTreeTasksCompletionStatus & FStateTreeTasksCompletionStatus::operator =(FStateTreeTasksCompletionStatus && Other)
```

Границы Ctags · строки 56–65

```
58 Вызывает check(this != &Other)
59 Вызывает this->~FStateTreeTasksCompletionStatus()
60 Записывает в BufferNum значение Other.BufferNum
61 Записывает в Buffer значение Other.Buffer
62 Записывает в Other.Buffer значение nullptr
63 Записывает в Other.BufferNum значение 0
64 Возвращает *this
```

<a id="sym-752119"></a>

## FStateTreeTasksCompletionStatus::MallocBufferIfNeeded

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTasksStatus.cpp, строка 67 · function

```
void FStateTreeTasksCompletionStatus::MallocBufferIfNeeded()
```

AST · строки 67–75

```
69 Если (!UseInlineBuffer())
71   Объявляет — const int32 NumberOfBytes = sizeof(FStateTreeTasksCompletionStatus::FMaskType) * BufferNum * 2;
72   Записывает в Buffer значение (FMaskType*)FMemory::Malloc(sizeof(FMaskType) * NumberOfBytes)
73   Вызывает FMemory::Memzero(Buffer, NumberOfBytes)
```

<a id="sym-752120"></a>

## FStateTreeTasksCompletionStatus::CopyBuffer

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTasksStatus.cpp, строка 77 · function

```
void FStateTreeTasksCompletionStatus::CopyBuffer(const FStateTreeTasksCompletionStatus & Other)
```

AST · строки 77–89

```
79 Если (!Other.UseInlineBuffer())
81   Объявляет — const int32 NumberOfBytes = sizeof(FStateTreeTasksCompletionStatus::FMaskType) * BufferNum * 2;
82   Записывает в Buffer значение (FStateTreeTasksCompletionStatus::FMaskType*)FMemory::Malloc(NumberOfBytes)
83   Вызывает FMemory::Memcpy(Buffer, Other.Buffer, NumberOfBytes)
85 Иначе
87   Записывает в Buffer значение Other.Buffer
```

<a id="sym-752121"></a>

## FStateTreeTasksCompletionStatus::GetStatusInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTasksStatus.cpp, строка 92 · function

```
TTasksCompletionStatusType FStateTreeTasksCompletionStatus::GetStatusInternal(FMaskType Mask,uint8 BufferIndex,uint8 BitsOffset,EStateTreeTaskCompletionType Control)
```

AST · строки 92–131

```
94 Объявляет — const bool bIsValid = BufferNum > BufferIndex;
95 Если (bIsValid && UseInlineBuffer())
97   Вызывает check(BufferIndex == 0)
99   Возвращает TTasksCompletionStatusType( UE::StateTree::Private::GetInlinedBufferPtr(Buffer), UE::StateTree::Private::GetInlinedBufferPtr(Buffer) + 1, Mask, BitsOffset, Control )
108 Если (!bIsValid)
110   Вызывает check(false)
113   Записывает в BufferNum значение 1
114   Возвращает TTasksCompletionStatusType( UE::StateTree::Private::GetInlinedBufferPtr(Buffer), UE::StateTree::Private::GetInlinedBufferPtr(Buffer) + 1, 0, 0, EStateTreeTaskCompletionType::Any )
123 Объявляет — constexpr int32 NumberOfBuffers = 2;
124 Возвращает TTasksCompletionStatusType( Buffer + (BufferIndex * NumberOfBuffers), Buffer + (BufferIndex * NumberOfBuffers) + 1, Mask, BitsOffset, Control )
```

<a id="sym-752122"></a>

## FStateTreeTasksCompletionStatus::GetStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTasksStatus.cpp, строка 133 · function

```
UE::StateTree::FTasksCompletionStatus FStateTreeTasksCompletionStatus::GetStatus(const FCompactStateTreeState & State)
```

AST · строки 133–141

```
135 Возвращает GetStatusInternal<UE::StateTree::FTasksCompletionStatus>( State.CompletionTasksMask, State.CompletionTasksMaskBufferIndex, State.CompletionTasksMaskBitsOffset, State.CompletionTasksControl )
```

<a id="sym-752123"></a>

## FStateTreeTasksCompletionStatus::GetStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTasksStatus.cpp, строка 143 · function

```
UE::StateTree::FConstTasksCompletionStatus FStateTreeTasksCompletionStatus::GetStatus(const FCompactStateTreeState & State) const
```

AST · строки 143–151

```
145 Возвращает const_cast<FStateTreeTasksCompletionStatus*>(this)->GetStatusInternal<UE::StateTree::FConstTasksCompletionStatus>( State.CompletionTasksMask, State.CompletionTasksMaskBufferIndex, State.CompletionTasksMaskBitsOffset, State.CompletionTasksControl )
```

<a id="sym-752124"></a>

## FStateTreeTasksCompletionStatus::GetStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTasksStatus.cpp, строка 153 · function

```
UE::StateTree::FTasksCompletionStatus FStateTreeTasksCompletionStatus::GetStatus(TNotNull<const UStateTree * > StateTree)
```

AST · строки 153–163

```
155 Объявляет — constexpr int32 BufferIndex = 0;
156 Объявляет — constexpr int32 BitOffset = 0;
157 Возвращает GetStatusInternal<UE::StateTree::FTasksCompletionStatus>( StateTree->CompletionGlobalTasksMask, BufferIndex, BitOffset, StateTree->CompletionGlobalTasksControl )
```

<a id="sym-752125"></a>

## FStateTreeTasksCompletionStatus::GetStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTasksStatus.cpp, строка 165 · function

```
UE::StateTree::FConstTasksCompletionStatus FStateTreeTasksCompletionStatus::GetStatus(TNotNull<const UStateTree * > StateTree) const
```

AST · строки 165–175

```
167 Объявляет — constexpr int32 BufferIndex = 0;
168 Объявляет — constexpr int32 BitOffset = 0;
169 Возвращает const_cast<FStateTreeTasksCompletionStatus*>(this)->GetStatusInternal<UE::StateTree::FConstTasksCompletionStatus>( StateTree->CompletionGlobalTasksMask, BufferIndex, BitOffset, StateTree->CompletionGlobalTasksControl)
```

<a id="sym-752126"></a>

## FStateTreeTasksCompletionStatus::Push

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTasksStatus.cpp, строка 177 · function

```
void FStateTreeTasksCompletionStatus::Push(const FCompactStateTreeState & State)
```

AST · строки 177–181

```
179 Вызывает check(BufferNum > State.CompletionTasksMaskBufferIndex)
180 Вызывает GetStatus(State).ResetStatus(State.TasksNum)
```

<a id="sym-752127"></a>

## FStateTreeTasksCompletionStatus::Serialize

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTasksStatus.cpp, строка 183 · function

```
bool FStateTreeTasksCompletionStatus::Serialize(FArchive & Ar)
```

AST · строки 183–226

```
185 Если (Ar.IsLoading())
187   Объявляет — int8 NewBufferNum = 0;
188   Операция — Ar << NewBufferNum
189   Если (NewBufferNum != BufferNum)
191     Вызывает this->~FStateTreeTasksCompletionStatus()
192     Записывает в BufferNum значение NewBufferNum
193     Вызывает MallocBufferIfNeeded()
196   Если (UseInlineBuffer())
198     Операция — Ar << *(UE::StateTree::Private::GetInlinedBufferPtr(Buffer))
199     Операция — Ar << *(UE::StateTree::Private::GetInlinedBufferPtr(Buffer) + 1)
201   Иначе
203     Цикл — for (int32 Index = 0; Index < BufferNum*2; ++Index)
205       Операция — Ar << Buffer[Index]
209 Иначе
209   Если (Ar.IsSaving())
211     Операция — Ar << BufferNum
212     Если (UseInlineBuffer())
214       Операция — Ar << *(UE::StateTree::Private::GetInlinedBufferPtr(Buffer))
215       Операция — Ar << *(UE::StateTree::Private::GetInlinedBufferPtr(Buffer) + 1)
217     Иначе
219       Цикл — for (int32 Index = 0; Index < BufferNum*2; ++Index)
221         Операция — Ar << Buffer[Index]
225 Возвращает true
```

<a id="sym-752128"></a>

## FStateTreeTasksCompletionStatus::NetSerialize

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTasksStatus.cpp, строка 228 · function

```
bool FStateTreeTasksCompletionStatus::NetSerialize(FArchive & Ar,class UPackageMap * Map,bool & bOutSuccess)
```

AST · строки 228–232

```
230 Записывает в bOutSuccess значение true
231 Возвращает Serialize(Ar)
```

<a id="sym-752129"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTypes.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogStateTree)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-752130"></a>

## UE::StateTree::Colors::Darken

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTypes.cpp, строка 14 · function

```
FColor UE::StateTree::Colors::Darken(const FColor Col,const float Level)
```

AST · строки 14–21

```
16 Объявляет — const int32 Mul = (int32)FMath::Clamp(Level * 255.f, 0.f, 255.f);
17 Объявляет — const int32 R = (int32)Col.R * Mul / 255;
18 Объявляет — const int32 G = (int32)Col.G * Mul / 255;
19 Объявляет — const int32 B = (int32)Col.B * Mul / 255;
20 Возвращает FColor((uint8)R, (uint8)G, (uint8)B, Col.A)
```

<a id="sym-752131"></a>

## FStateTreeStateHandle::ToCompletionStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTypes.cpp, строка 63 · function

```
EStateTreeRunStatus FStateTreeStateHandle::ToCompletionStatus() const
```

AST · строки 63–80

```
65 Если (Index == SucceededIndex)
67   Возвращает EStateTreeRunStatus::Succeeded
70 Если (Index == FailedIndex)
72   Возвращает EStateTreeRunStatus::Failed
75 Если (Index == StoppedIndex)
77   Возвращает EStateTreeRunStatus::Stopped
79 Возвращает EStateTreeRunStatus::Unset
```

<a id="sym-752132"></a>

## FStateTreeStateHandle::FromCompletionStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTypes.cpp, строка 82 · function

```
FStateTreeStateHandle FStateTreeStateHandle::FromCompletionStatus(const EStateTreeRunStatus Status)
```

AST · строки 82–99

```
84 Если (Status == EStateTreeRunStatus::Succeeded)
86   Возвращает Succeeded
89 Если (Status == EStateTreeRunStatus::Failed)
91   Возвращает Failed
94 Если (Status == EStateTreeRunStatus::Stopped)
96   Возвращает Stopped
98 Возвращает {}
```

<a id="sym-752133"></a>

## FStateTreeStateHandle::Describe

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTypes.cpp, строка 101 · function

```
FString FStateTreeStateHandle::Describe() const
```

AST · строки 101–116

```
103 Выбор ветви — switch (Index)
105   Ветка InvalidIndex
106     Возвращает TEXT("Invalid")
107   Ветка SucceededIndex
108     Возвращает TEXT("Succeeded")
109   Ветка FailedIndex
110     Возвращает TEXT("Failed")
111   Ветка StoppedIndex
112     Возвращает TEXT("Stopped")
113   Ветка default
114     Возвращает FString::Printf(TEXT("%d"), Index)
```

<a id="sym-752134"></a>

## FStateTreeStateLink::Serialize

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTypes.cpp, строка 121 · function

```
bool FStateTreeStateLink::Serialize(FStructuredArchive::FSlot Slot)
```

AST с фрагментами · строки 121–129

```
123 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FGuid StateTreeCustomVersionID = FStateTreeCustomVersion::GUID;
125 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Slot.GetUnderlyingArchive().UsingCustomVersion(StateTreeCustomVersionID);
128 Возвращает false
```

<a id="sym-752135"></a>

## FStateTreeStateLink::PostSerialize

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTypes.cpp, строка 131 · function

```
void FStateTreeStateLink::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 131–149

```
133 Ветка препроцессора — #if WITH_EDITORONLY_DATA
134   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const int32 CurrentStateTreeCustomVersion = Ar.CustomVer(FStateTreeCustomVersion::GUID);
136   Объявляет — constexpr int32 AddedExternalTransitionsVersion = FStateTreeCustomVersion::AddedExternalTransitions;
138   Если (CurrentStateTreeCustomVersion < AddedExternalTransitionsVersion)
140     Записывает в LinkType значение Type_DEPRECATED
141     Если (LinkType == EStateTreeTransitionType::NotSet)
143       Записывает в LinkType значение EStateTreeTransitionType::None
147   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-752136"></a>

## FStateTreeDataHandle::IsObjectSource

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTypes.cpp, строка 154 · function

```
bool FStateTreeDataHandle::IsObjectSource() const
```

AST · строки 154–161

```
156 Возвращает Source == EStateTreeDataSourceType::GlobalInstanceDataObject || Source == EStateTreeDataSourceType::ActiveInstanceDataObject || Source == EStateTreeDataSourceType::SharedInstanceDataObject || Source == EStateTreeDataSourceType::EvaluationScopeInstanceDataObject || Source == EStateTreeDataSourceType::ExecutionRuntimeDataObject
```

<a id="sym-752137"></a>

## FStateTreeDataHandle::ToObjectSource

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTypes.cpp, строка 163 · function

```
FStateTreeDataHandle FStateTreeDataHandle::ToObjectSource() const
```

AST · строки 163–182

```
165 Выбор ветви — switch (Source)
167   Ветка EStateTreeDataSourceType::GlobalInstanceData
168     Возвращает FStateTreeDataHandle(EStateTreeDataSourceType::GlobalInstanceDataObject, Index, StateHandle)
169   Ветка EStateTreeDataSourceType::ActiveInstanceData
170     Возвращает FStateTreeDataHandle(EStateTreeDataSourceType::ActiveInstanceDataObject, Index, StateHandle)
171   Ветка EStateTreeDataSourceType::SharedInstanceData
172     Возвращает FStateTreeDataHandle(EStateTreeDataSourceType::SharedInstanceDataObject, Index, StateHandle)
173   Ветка EStateTreeDataSourceType::EvaluationScopeInstanceData
174     Возвращает FStateTreeDataHandle(EStateTreeDataSourceType::EvaluationScopeInstanceDataObject, Index, StateHandle)
175   Ветка EStateTreeDataSourceType::ExecutionRuntimeData
176     Возвращает FStateTreeDataHandle(EStateTreeDataSourceType::ExecutionRuntimeDataObject, Index, StateHandle)
177   Ветка EStateTreeDataSourceType::ExecutionRuntimeDataAny
178     Возвращает FStateTreeDataHandle(EStateTreeDataSourceType::ExecutionRuntimeDataObject, Index, StateHandle)
179   Ветка default
180     Возвращает *this
```

<a id="sym-752138"></a>

## FStateTreeDataHandle::ToStructSource

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTypes.cpp, строка 184 · function

```
FStateTreeDataHandle FStateTreeDataHandle::ToStructSource() const
```

AST · строки 184–203

```
186 Выбор ветви — switch (Source)
188   Ветка EStateTreeDataSourceType::GlobalInstanceDataObject
189     Возвращает FStateTreeDataHandle(EStateTreeDataSourceType::GlobalInstanceData, Index, StateHandle)
190   Ветка EStateTreeDataSourceType::ActiveInstanceDataObject
191     Возвращает FStateTreeDataHandle(EStateTreeDataSourceType::ActiveInstanceData, Index, StateHandle)
192   Ветка EStateTreeDataSourceType::SharedInstanceDataObject
193     Возвращает FStateTreeDataHandle(EStateTreeDataSourceType::SharedInstanceData, Index, StateHandle)
194   Ветка EStateTreeDataSourceType::EvaluationScopeInstanceDataObject
195     Возвращает FStateTreeDataHandle(EStateTreeDataSourceType::EvaluationScopeInstanceData, Index, StateHandle)
196   Ветка EStateTreeDataSourceType::ExecutionRuntimeDataObject
197     Возвращает FStateTreeDataHandle(EStateTreeDataSourceType::ExecutionRuntimeData, Index, StateHandle)
198   Ветка EStateTreeDataSourceType::ExecutionRuntimeDataAny
199     Возвращает FStateTreeDataHandle(EStateTreeDataSourceType::ExecutionRuntimeData, Index, StateHandle)
200   Ветка default
201     Возвращает *this
```

<a id="sym-752139"></a>

## FStateTreeDataHandle::Describe

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTypes.cpp, строка 205 · function

```
FString FStateTreeDataHandle::Describe() const
```

AST · строки 205–244

```
207 Выбор ветви — switch (Source)
209   Ветка EStateTreeDataSourceType::None
210     Возвращает TEXT("None")
211   Ветка EStateTreeDataSourceType::GlobalInstanceData
212     Возвращает FString::Printf(TEXT("Global[%d]"), Index)
213   Ветка EStateTreeDataSourceType::GlobalInstanceDataObject
214     Возвращает FString::Printf(TEXT("GlobalObj[%d]"), Index)
215   Ветка EStateTreeDataSourceType::ActiveInstanceData
216     Возвращает FString::Printf(TEXT("Active[%d]"), Index)
217   Ветка EStateTreeDataSourceType::ActiveInstanceDataObject
218     Возвращает FString::Printf(TEXT("ActiveObj[%d]"), Index)
219   Ветка EStateTreeDataSourceType::SharedInstanceData
220     Возвращает FString::Printf(TEXT("Shared[%d]"), Index)
221   Ветка EStateTreeDataSourceType::SharedInstanceDataObject
222     Возвращает FString::Printf(TEXT("SharedObj[%d]"), Index)
223   Ветка EStateTreeDataSourceType::EvaluationScopeInstanceData
224     Возвращает FString::Printf(TEXT("EvalScope[%d]"), Index)
225   Ветка EStateTreeDataSourceType::EvaluationScopeInstanceDataObject
226     Возвращает FString::Printf(TEXT("EvalScopeObj[%d]"), Index)
227   Ветка EStateTreeDataSourceType::ExecutionRuntimeData
228     Возвращает FString::Printf(TEXT("ExecRun[%d]"), Index)
229   Ветка EStateTreeDataSourceType::ExecutionRuntimeDataObject
230     Возвращает FString::Printf(TEXT("ExecRunObj[%d]"), Index)
231   Ветка EStateTreeDataSourceType::ContextData
232     Возвращает FString::Printf(TEXT("Context[%d]"), Index)
233   Ветка EStateTreeDataSourceType::GlobalParameterData
234     Возвращает TEXT("GlobalParam")
235   Ветка EStateTreeDataSourceType::ExternalGlobalParameterData
236     Возвращает TEXT("ExternalGlobalParam")
237   Ветка EStateTreeDataSourceType::SubtreeParameterData
238     Возвращает FString::Printf(TEXT("SubtreeParam[%d]"), Index)
239   Ветка EStateTreeDataSourceType::StateParameterData
240     Возвращает FString::Printf(TEXT("LinkedParam[%d]"), Index)
241   Ветка default
242     Возвращает TEXT("---")
```

<a id="sym-752140"></a>

## FCompactEventDesc::DoesEventMatchDesc

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/StateTreeTypes.cpp, строка 249 · function

```
bool FCompactEventDesc::DoesEventMatchDesc(const FStateTreeEvent & Event) const
```

AST · строки 249–263

```
251 Если (Tag.IsValid() && (!Event.Tag.IsValid() || !Event.Tag.MatchesTag(Tag)))
253   Возвращает false
256 Объявляет — const UScriptStruct* EventPayloadStruct = Event.Payload.GetScriptStruct();
257 Если (PayloadStruct && (EventPayloadStruct == nullptr || !EventPayloadStruct->IsChildOf(PayloadStruct)))
259   Возвращает false
262 Возвращает true
```

<a id="sym-752141"></a>

## FStateTreeDebugTextTask::FStateTreeDebugTextTask

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDebugTextTask.cpp, строка 12 · function

```
FStateTreeDebugTextTask::FStateTreeDebugTextTask()
```

AST · строки 12–23

```
14 Записывает в bShouldCallTick значение false
16 Записывает в bShouldCopyBoundPropertiesOnTick значение false
17 Записывает в bShouldCopyBoundPropertiesOnExitState значение false
19 Ветка препроцессора — #if WITH_EDITORONLY_DATA
20   Записывает в bConsideredForCompletion значение false
21   Записывает в bCanEditConsideredForCompletion значение false
```

<a id="sym-752142"></a>

## FStateTreeDebugTextTask::EnterState

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDebugTextTask.cpp, строка 25 · function

```
EStateTreeRunStatus FStateTreeDebugTextTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 25–58

```
27 Объявляет — const FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
29 Если (!InstanceData.bEnabled)
31   Возвращает EStateTreeRunStatus::Running
34 Объявляет — const UWorld* World = Context.GetWorld();
35 Если (World == nullptr && InstanceData.ReferenceActor != nullptr)
37   Записывает в World значение InstanceData.ReferenceActor->GetWorld()
42 Если (World == nullptr)
44   Возвращает EStateTreeRunStatus::Failed
47 Если (!Text.IsEmpty())
49   Вызывает DrawDebugString(World, Offset, Text, InstanceData.ReferenceActor, TextColor, /*Duration*/-1, /*DrawShadows*/true, FontScale)
52 Если (!InstanceData.BindableText.IsEmpty())
54   Вызывает DrawDebugString(World, Offset, InstanceData.BindableText, InstanceData.ReferenceActor, TextColor, /*Duration*/-1, /*DrawShadows*/true, FontScale)
57 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-752143"></a>

## FStateTreeDebugTextTask::ExitState

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDebugTextTask.cpp, строка 60 · function

```
void FStateTreeDebugTextTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 60–84

```
62 Объявляет — const FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
64 Если (!InstanceData.bEnabled)
66   Завершает вызов без значения
69 Объявляет — const UWorld* World = Context.GetWorld();
70 Если (World == nullptr && InstanceData.ReferenceActor != nullptr)
72   Записывает в World значение InstanceData.ReferenceActor->GetWorld()
77 Если (World == nullptr)
79   Завершает вызов без значения
83 Вызывает DrawDebugString(World, Offset, "", InstanceData.ReferenceActor)
```

<a id="sym-752144"></a>

## FStateTreeDebugTextTask::PostLoad

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDebugTextTask.cpp, строка 87 · function

```
void FStateTreeDebugTextTask::PostLoad(FStateTreeDataView InstanceDataView)
```

AST · строки 87–104

```
89 Объявляет — static constexpr int32 EnabledMovedToInstanceData_Version = 1;
90 Объявляет — static constexpr int32 CurrentVersion = EnabledMovedToInstanceData_Version;
92 Если (DeprecatedVersion < EnabledMovedToInstanceData_Version)
94   Если (FInstanceDataType* InstanceData = InstanceDataView.GetMutablePtr<FInstanceDataType>())
96     Записывает в InstanceData->bEnabled значение bEnabled_DEPRECATED
97     Записывает в DeprecatedVersion значение CurrentVersion
99   Иначе
101     Вызывает UE_LOGF(LogStateTree, Error, "FStateTreeDebugTextTask::PostLoad: Invalid or unexpected instance data type.")
```

<a id="sym-752145"></a>

## FStateTreeDebugTextTask::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDebugTextTask.cpp, строка 106 · function

```
FText FStateTreeDebugTextTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting) const
```

AST · строки 106–116

```
110 Объявляет — const FText Format = (Formatting == EStateTreeNodeFormatting::RichText) ? LOCTEXT("DebugTextRich", "<b>Debug Text</> \"{Text}\"") : LOCTEXT("DebugText", "Debug Text \"{Text}\"");
114 Возвращает FText::FormatNamed(Format, TEXT("Text"), FText::FromString(Text))
```

<a id="sym-752146"></a>

## FStateTreeDebugTextTask::FStateTreeDebugTextTask

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDebugTextTask.h, строка 39 · prototype

```
UE_API FStateTreeDebugTextTask::FStateTreeDebugTextTask()
```

[Разбор связанной реализации](symbols-0753.md#sym-752141)

<a id="sym-752147"></a>

## FStateTreeDebugTextTask::GetInstanceDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDebugTextTask.h, строка 41 · function

```
const UStruct * FStateTreeDebugTextTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-752148"></a>

## FStateTreeDebugTextTask::EnterState

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDebugTextTask.h, строка 43 · prototype

```
UE_API EStateTreeRunStatus FStateTreeDebugTextTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752142)

<a id="sym-752149"></a>

## FStateTreeDebugTextTask::ExitState

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDebugTextTask.h, строка 44 · prototype

```
UE_API void FStateTreeDebugTextTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752143)

<a id="sym-752150"></a>

## FStateTreeDebugTextTask::PostLoad

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDebugTextTask.h, строка 46 · prototype

```
UE_API void FStateTreeDebugTextTask::PostLoad(FStateTreeDataView InstanceDataView)
```

[Разбор связанной реализации](symbols-0753.md#sym-752144)

<a id="sym-752151"></a>

## FStateTreeDebugTextTask::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDebugTextTask.h, строка 47 · prototype

```
UE_API FText FStateTreeDebugTextTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752145)

<a id="sym-752152"></a>

## FStateTreeDebugTextTask::GetIconName

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDebugTextTask.h, строка 48 · function

```
FName FStateTreeDebugTextTask::GetIconName() const
```

Возвращает результат FName с аргументами "StateTreeEditorStyle|Node.Text". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает FName("StateTreeEditorStyle|Node.Text")
```

<a id="sym-752153"></a>

## FStateTreeDebugTextTask::GetIconColor

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDebugTextTask.h, строка 52 · function

```
FColor FStateTreeDebugTextTask::GetIconColor() const
```

AST · строки 52–55

```
54 Возвращает UE::StateTree::Colors::Grey
```

<a id="sym-752154"></a>

## FStateTreeDelayTask::FStateTreeDelayTask

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDelayTask.cpp, строка 10 · function

```
FStateTreeDelayTask::FStateTreeDelayTask()
```

AST · строки 10–15

```
12 Записывает в bConsideredForScheduling значение false
13 Записывает в bShouldCopyBoundPropertiesOnTick значение false
14 Записывает в bShouldCopyBoundPropertiesOnExitState значение false
```

<a id="sym-752155"></a>

## FStateTreeDelayTask::EnterState

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDelayTask.cpp, строка 17 · function

```
EStateTreeRunStatus FStateTreeDelayTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 17–30

```
19 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
21 Если (!InstanceData.bRunForever)
23   Записывает в InstanceData.RemainingTime значение FMath::FRandRange( FMath::Max(0.0f, InstanceData.Duration - InstanceData.RandomDeviation), (InstanceData.Duration + InstanceData.RandomDeviation))
26   Записывает в InstanceData.ScheduledTickHandle значение Context.AddScheduledTickRequest(FStateTreeScheduledTick::MakeCustomTickRate(InstanceData.RemainingTime))
29 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-752156"></a>

## FStateTreeDelayTask::Tick

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDelayTask.cpp, строка 32 · function

```
EStateTreeRunStatus FStateTreeDelayTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

AST · строки 32–49

```
34 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
36 Если (!InstanceData.bRunForever)
38   Обновляет InstanceData.RemainingTime операцией -= с DeltaTime
40   Если (InstanceData.RemainingTime <= 0.f)
42     Вызывает Context.RemoveScheduledTickRequest(InstanceData.ScheduledTickHandle)
43     Возвращает EStateTreeRunStatus::Succeeded
45   Вызывает Context.UpdateScheduledTickRequest(InstanceData.ScheduledTickHandle, FStateTreeScheduledTick::MakeCustomTickRate(InstanceData.RemainingTime))
48 Возвращает EStateTreeRunStatus::Running
```

<a id="sym-752157"></a>

## FStateTreeDelayTask::ExitState

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDelayTask.cpp, строка 51 · function

```
void FStateTreeDelayTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 51–55

```
53 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
54 Вызывает Context.RemoveScheduledTickRequest(InstanceData.ScheduledTickHandle)
```

<a id="sym-752158"></a>

## FStateTreeDelayTask::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDelayTask.cpp, строка 58 · function

```
FText FStateTreeDelayTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting) const
```

AST · строки 58–120

```
60 Объявляет — const FInstanceDataType* InstanceData = InstanceDataView.GetPtr<FInstanceDataType>();
61 Вызывает check(InstanceData)
63 Объявляет — FText Value = FText::GetEmpty();
65 Если (const FPropertyBindingPath* RunForeverSourcePath = BindingLookup.GetPropertyBindingSource(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(FStateTreeDelayTaskInstanceData, bRunForever))))
67   Записывает в Value значение FText::Format(LOCTEXT("ForeverBound", "Forever={0}"), BindingLookup.GetPropertyPathDisplayName(*RunForeverSourcePath, Formatting))
70 Иначе
70   Если (InstanceData->bRunForever)
72     Записывает в Value значение LOCTEXT("Forever", "Forever")
74   Иначе
76     Объявляет — FNumberFormattingOptions Options;
77     Записывает в Options.MinimumFractionalDigits значение 1
78     Записывает в Options.MaximumFractionalDigits значение 3
80     Объявляет — FText DurationText = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(FInstanceDataType, Duration)), Formatting);
81     Если (DurationText.IsEmpty())
83       Записывает в DurationText значение FText::AsNumber(InstanceData->Duration, &Options)
86     Объявляет — FText RandomDeviationText = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(FInstanceDataType, RandomDeviation)), Formatting);
87     Если (RandomDeviationText.IsEmpty() && !FMath::IsNearlyZero(InstanceData->RandomDeviation))
90       Записывает в RandomDeviationText значение FText::AsNumber(InstanceData->RandomDeviation, &Options)
93     Если (RandomDeviationText.IsEmpty())
95       Записывает в Value значение DurationText
97     Иначе
99       Если (Formatting == EStateTreeNodeFormatting::RichText)
101         Записывает в Value значение FText::Format(LOCTEXT("DelayValueRich", "{0} <s>\u00B1{1}</>"), // +- DurationText, RandomDeviationText)
105       Иначе
107         Записывает в Value значение FText::Format(LOCTEXT("DelayValue", "{0} \u00B1{1}"), // +- DurationText, RandomDeviationText)
114 Объявляет — const FText Format = (Formatting == EStateTreeNodeFormatting::RichText) ? LOCTEXT("DelayRich", "<b>Delay</> {Time}") : LOCTEXT("Delay", "Delay {Time}");
118 Возвращает FText::FormatNamed(Format, TEXT("Time"), Value)
```

<a id="sym-752159"></a>

## FStateTreeDelayTask::FStateTreeDelayTask

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDelayTask.h, строка 47 · prototype

```
UE_API FStateTreeDelayTask::FStateTreeDelayTask()
```

[Разбор связанной реализации](symbols-0753.md#sym-752154)

<a id="sym-752160"></a>

## FStateTreeDelayTask::GetInstanceDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDelayTask.h, строка 49 · function

```
const UStruct * FStateTreeDelayTask::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-752161"></a>

## FStateTreeDelayTask::EnterState

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDelayTask.h, строка 51 · prototype

```
UE_API EStateTreeRunStatus FStateTreeDelayTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752155)

<a id="sym-752162"></a>

## FStateTreeDelayTask::Tick

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDelayTask.h, строка 52 · prototype

```
UE_API EStateTreeRunStatus FStateTreeDelayTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752156)

<a id="sym-752163"></a>

## FStateTreeDelayTask::ExitState

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDelayTask.h, строка 53 · prototype

```
UE_API void FStateTreeDelayTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752157)

<a id="sym-752164"></a>

## FStateTreeDelayTask::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDelayTask.h, строка 56 · prototype

```
UE_API FText FStateTreeDelayTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0753.md#sym-752158)

<a id="sym-752165"></a>

## FStateTreeDelayTask::GetIconName

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDelayTask.h, строка 57 · function

```
FName FStateTreeDelayTask::GetIconName() const
```

Возвращает результат FName с аргументами "StateTreeEditorStyle|Node.Time". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает FName("StateTreeEditorStyle|Node.Time")
```

<a id="sym-752166"></a>

## FStateTreeDelayTask::GetIconColor

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeDelayTask.h, строка 61 · function

```
FColor FStateTreeDelayTask::GetIconColor() const
```

AST · строки 61–64

```
63 Возвращает UE::StateTree::Colors::Grey
```

<a id="sym-752167"></a>

## FStateTreeRunParallelStateTreeTaskInstanceData::UpdateGlobalParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeRunParallelStateTreeTask.cpp, строка 12 · function

```
void FStateTreeRunParallelStateTreeTaskInstanceData::UpdateGlobalParameters()
```

AST · строки 12–29

```
14 Если (RunningStateTree && RunningStateTree == StateTree.GetStateTree())
16   Если (RunningStateTree->GetDefaultParameters().GetPropertyBagStruct() == StateTree.GetGlobalParameters().GetScriptStruct())
18     Вызывает TreeInstanceData.GetMutableStorage().SetGlobalParameters(StateTree.GetGlobalParameters())
20   Иначе
22     Вызывает UE_LOGF(LogStateTree , Verbose , "StateTree '%ls' global parameters struct doesn't match the one of the parallel tree '%ls', global parameters won't be copied." , *GetPathNameSafe(StateTree.GetStateTree()) , *RunningStateTree->GetPathName())
```

<a id="sym-752168"></a>

## FStateTreeRunParallelStateTreeExecutionExtension::ScheduleNextTick

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeRunParallelStateTreeTask.cpp, строка 31 · function

```
void FStateTreeRunParallelStateTreeExecutionExtension::ScheduleNextTick(const FContextParameters & Context,const FNextTickArguments & Args)
```

AST · строки 31–36

```
33 Объявляет — const FStateTreeMinimalExecutionContext ExecutionContext(&Context.Owner, &Context.StateTree, Context.InstanceData);
34 Объявляет — const FStateTreeScheduledTick ScheduledTick = ExecutionContext.GetNextScheduledTick();
35 Вызывает WeakExecutionContext.UpdateScheduledTickRequest(ScheduledTickHandle, ScheduledTick)
```

<a id="sym-752169"></a>

## FStateTreeRunParallelStateTreeTask::FStateTreeRunParallelStateTreeTask

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeRunParallelStateTreeTask.cpp, строка 38 · function

```
FStateTreeRunParallelStateTreeTask::FStateTreeRunParallelStateTreeTask()
```

AST · строки 38–45

```
41 Записывает в bShouldCopyBoundPropertiesOnTick значение false
42 Записывает в bShouldCopyBoundPropertiesOnExitState значение false
43 Записывает в bShouldAffectTransitions значение true
44 Записывает в bConsideredForScheduling значение false
```

<a id="sym-752170"></a>

## FStateTreeRunParallelStateTreeTask::EnterState

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeRunParallelStateTreeTask.cpp, строка 47 · function

```
EStateTreeRunStatus FStateTreeRunParallelStateTreeTask::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transitions) const
```

AST · строки 47–103

```
49 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
50 Объявляет — const UStateTree* CurrentlyProcessedTree = Context.GetCurrentlyProcessedFrame() != nullptr ? Context.GetCurrentlyProcessedFrame()->StateTree.Get() : nullptr;
51 Если (CurrentlyProcessedTree == nullptr)
53   Вызывает UE_LOGF(LogStateTree, Warning, "Trying to start a parallel tree from an invalid context.")
54   Возвращает EStateTreeRunStatus::Failed
57 Объявляет — const FStateTreeReference& StateTreeToRun = GetStateTreeToRun(Context, InstanceData);
58 Если (!StateTreeToRun.IsValid())
60   Вызывает UE_LOGF(LogStateTree, Warning, "Trying to start an invalid parallel tree from the tree '%ls'", *CurrentlyProcessedTree->GetPathName())
61   Возвращает EStateTreeRunStatus::Failed
65 Объявляет — const bool bInParentContext = Context.GetActiveFrames().ContainsByPredicate([NewTree = StateTreeToRun.GetStateTree()](const FStateTreeExecutionFrame& Frame) { return Frame.StateTree == NewTree; });
69 Объявляет — const bool bFromParentProcessedFrame = CurrentlyProcessedTree == StateTreeToRun.GetStateTree();
70 Если (bInParentContext || bFromParentProcessedFrame)
72   Вызывает UE_LOGF(LogStateTree, Warning, "Trying to start a new parallel tree from the same tree '%ls'", *StateTreeToRun.GetStateTree()->GetPathName())
73   Возвращает EStateTreeRunStatus::Failed
76 Записывает в InstanceData.RunningStateTree значение StateTreeToRun.GetStateTree()
77 Объявляет — FStateTreeExecutionContext ParallelTreeContext(Context, *InstanceData.RunningStateTree, InstanceData.TreeInstanceData);
78 Если (!ParallelTreeContext.IsValid())
80   Возвращает EStateTreeRunStatus::Failed
83 Объявляет — FStateTreeInstanceData* OuterInstanceData = Context.GetMutableInstanceData();
84 Вызывает check(OuterInstanceData)
86 Объявляет — FStateTreeRunParallelStateTreeExecutionExtension Extension;
87 Записывает в Extension.WeakExecutionContext значение Context.MakeWeakExecutionContext()
88 Объявляет — const EStateTreeRunStatus RunStatus = ParallelTreeContext.Start(FStateTreeExecutionContext::FStartParameters { .InitialGlobalParameters = StateTreeToRun.GetGlobalParameters(), .ExecutionExtension = TInstancedStruct<FStateTreeRunParallelStateTreeExecutionExtension>::Make(MoveTemp(Extension)), .SharedEventQueue = OuterInstanceData->GetSharedMutableEventQueue().ToSharedPtr() });
95 Если (RunStatus == EStateTreeRunStatus::Running)
97   Вызывает check(!InstanceData.ScheduledTickHandle.IsValid())
98   Записывает в InstanceData.ScheduledTickHandle значение Context.AddScheduledTickRequest(ParallelTreeContext.GetNextScheduledTick())
99   Записывает в InstanceData.TreeInstanceData.GetMutableExecutionState()->ExecutionExtension.GetMutable<FStateTreeRunParallelStateTreeExecutionExtension>().ScheduledTickHandle значение InstanceData.ScheduledTickHandle
102 Возвращает RunStatus
```

<a id="sym-752171"></a>

## FStateTreeRunParallelStateTreeTask::EnterState::__anonceb62e560102

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeRunParallelStateTreeTask.cpp, строка 66 · function

```
FStateTreeRunParallelStateTreeTask::EnterState::__anonceb62e560102(const FStateTreeExecutionFrame& Frame)
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — [NewTree = StateTreeToRun.GetStateTree()]
67 Возвращает Frame.StateTree == NewTree
```

<a id="sym-752172"></a>

## FStateTreeRunParallelStateTreeTask::Tick

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeRunParallelStateTreeTask.cpp, строка 105 · function

```
EStateTreeRunStatus FStateTreeRunParallelStateTreeTask::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

AST · строки 105–127

```
107 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
108 Если (!InstanceData.RunningStateTree)
110   Возвращает EStateTreeRunStatus::Failed
113 Объявляет — FStateTreeExecutionContext ParallelTreeContext(Context, *InstanceData.RunningStateTree, InstanceData.TreeInstanceData);
114 Если (!ParallelTreeContext.IsValid())
116   Возвращает EStateTreeRunStatus::Failed
119 Если (bShouldCopyParametersOnTick)
121   Вызывает InstanceData.UpdateGlobalParameters()
124 Объявляет — const EStateTreeRunStatus RunStatus = ParallelTreeContext.TickUpdateTasks(DeltaTime);
125 Вызывает Context.UpdateScheduledTickRequest(InstanceData.ScheduledTickHandle, ParallelTreeContext.GetNextScheduledTick())
126 Возвращает RunStatus
```

<a id="sym-752173"></a>

## FStateTreeRunParallelStateTreeTask::TriggerTransitions

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeRunParallelStateTreeTask.cpp, строка 129 · function

```
void FStateTreeRunParallelStateTreeTask::TriggerTransitions(FStateTreeExecutionContext & Context) const
```

AST · строки 129–161

```
131 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
132 Если (!InstanceData.RunningStateTree)
134   Завершает вызов без значения
137 Объявляет — FStateTreeExecutionContext ParallelTreeContext(Context, *InstanceData.RunningStateTree, InstanceData.TreeInstanceData);
138 Если (!ParallelTreeContext.IsValid())
140   Завершает вызов без значения
143 Объявляет — const EStateTreeRunStatus LastTreeRunStatus = InstanceData.TreeInstanceData.GetExecutionState()->TreeRunStatus;
149 Объявляет — using namespace UE::StateTree::Event;
150 Объявляет — FEventsPendingForNextTransitionProcessingScope PendingEventsScope(&InstanceData.TreeInstanceData.GetMutableEventQueue());
151 Вызывает ParallelTreeContext.TickTriggerTransitions()
154 Объявляет — const EStateTreeRunStatus NewTreeRunStatus = InstanceData.TreeInstanceData.GetExecutionState()->TreeRunStatus;
155 Если (LastTreeRunStatus != NewTreeRunStatus)
157   Вызывает ensure(NewTreeRunStatus != EStateTreeRunStatus::Running)
158   Вызывает Context.FinishTask(*this, NewTreeRunStatus == EStateTreeRunStatus::Succeeded ? EStateTreeFinishTaskType::Succeeded : EStateTreeFinishTaskType::Failed)
160 Вызывает Context.UpdateScheduledTickRequest(InstanceData.ScheduledTickHandle, ParallelTreeContext.GetNextScheduledTick())
```

<a id="sym-752174"></a>

## FStateTreeRunParallelStateTreeTask::ExitState

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeRunParallelStateTreeTask.cpp, строка 163 · function

```
void FStateTreeRunParallelStateTreeTask::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 163–192

```
165 Объявляет — FInstanceDataType& InstanceData = Context.GetInstanceData(*this);
168 Если (InstanceData.ScheduledTickHandle.IsValid())
170   Вызывает Context.RemoveScheduledTickRequest(InstanceData.ScheduledTickHandle)
171   Записывает в InstanceData.ScheduledTickHandle значение UE::StateTree::FScheduledTickHandle()
172   Записывает в InstanceData.TreeInstanceData.GetMutableExecutionState()->ExecutionExtension.GetMutable<FStateTreeRunParallelStateTreeExecutionExtension>().ScheduledTickHandle значение InstanceData.ScheduledTickHandle
175 Если (!InstanceData.RunningStateTree)
177   Завершает вызов без значения
180 Объявляет — FStateTreeExecutionContext ParallelTreeContext(Context, *InstanceData.RunningStateTree, InstanceData.TreeInstanceData);
181 Если (!ParallelTreeContext.IsValid())
183   Завершает вызов без значения
186 Если (bShouldCopyParametersOnExitState)
188   Вызывает InstanceData.UpdateGlobalParameters()
191 Вызывает ParallelTreeContext.Stop()
```

<a id="sym-752175"></a>

## FStateTreeRunParallelStateTreeTask::GetStateTreeToRun

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeRunParallelStateTreeTask.cpp, строка 194 · function

```
const FStateTreeReference & FStateTreeRunParallelStateTreeTask::GetStateTreeToRun(FStateTreeExecutionContext & Context,FInstanceDataType & InstanceData) const
```

Границы Ctags · строки 194–205

```
196 Если (StateTreeOverrideTag.IsValid())
198   Если (const FStateTreeReference* Override = Context.GetLinkedStateTreeOverrideForTag(StateTreeOverrideTag))
200     Возвращает *Override
204 Возвращает InstanceData.StateTree
```

<a id="sym-752176"></a>

## FStateTreeRunParallelStateTreeTask::PostLoad

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeRunParallelStateTreeTask.cpp, строка 207 · function

```
void FStateTreeRunParallelStateTreeTask::PostLoad(FStateTreeDataView InstanceDataView)
```

AST · строки 207–216

```
209 Если (FInstanceDataType* DataType = InstanceDataView.GetMutablePtr<FInstanceDataType>())
211   Вызывает DataType->StateTree.SyncParameters()
214 Записывает в bShouldCopyBoundPropertiesOnTick значение bShouldCopyParametersOnTick
215 Записывает в bShouldCopyBoundPropertiesOnExitState значение bShouldCopyParametersOnExitState
```

<a id="sym-752177"></a>

## FStateTreeRunParallelStateTreeTask::Compile

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeRunParallelStateTreeTask.cpp, строка 219 · function

```
EDataValidationResult FStateTreeRunParallelStateTreeTask::Compile(UE::StateTree::ICompileNodeContext & Context)
```

AST · строки 219–226

```
221 Записывает в TransitionHandlingPriority значение EventHandlingPriority
222 Записывает в bShouldCopyBoundPropertiesOnTick значение bShouldCopyParametersOnTick
223 Записывает в bShouldCopyBoundPropertiesOnExitState значение bShouldCopyParametersOnExitState
225 Возвращает EDataValidationResult::Valid
```

<a id="sym-752178"></a>

## FStateTreeRunParallelStateTreeTask::PostEditInstanceDataChangeChainProperty

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeRunParallelStateTreeTask.cpp, строка 228 · function

```
void FStateTreeRunParallelStateTreeTask::PostEditInstanceDataChangeChainProperty(const FPropertyChangedChainEvent & PropertyChangedEvent,FStateTreeDataView InstanceDataView)
```

AST · строки 228–234

```
230 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(FStateTreeRunParallelStateTreeTaskInstanceData, StateTree))
232   Вызывает InstanceDataView.GetMutable<FInstanceDataType>().StateTree.SyncParameters()
```

<a id="sym-752179"></a>

## FStateTreeRunParallelStateTreeTask::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Private/Tasks/StateTreeRunParallelStateTreeTask.cpp, строка 236 · function

```
FText FStateTreeRunParallelStateTreeTask::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting) const
```

AST · строки 236–253

```
238 Объявляет — const FInstanceDataType* InstanceData = InstanceDataView.GetPtr<FInstanceDataType>();
239 Вызывает check(InstanceData)
241 Объявляет — FText StateTreeValue = BindingLookup.GetBindingSourceDisplayName(FPropertyBindingPath(ID, GET_MEMBER_NAME_CHECKED(FInstanceDataType, StateTree)), Formatting);
242 Если (StateTreeValue.IsEmpty())
244   Записывает в StateTreeValue значение FText::FromString(GetNameSafe(InstanceData->StateTree.GetStateTree()))
247 Объявляет — const FText Format = (Formatting == EStateTreeNodeFormatting::RichText) ? LOCTEXT("RunParallelRich", "<b>Run Parallel</> {Asset}") : LOCTEXT("RunParallel", "Run Parallel {Asset}");
251 Возвращает FText::FormatNamed(Format, TEXT("Asset"), StateTreeValue)
```

<a id="sym-752180"></a>

## UStateTreeConditionBlueprintBase::UStateTreeConditionBlueprintBase

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeConditionBlueprintBase.h, строка 22 · prototype

```
UE_API UStateTreeConditionBlueprintBase::UStateTreeConditionBlueprintBase(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0752.md#sym-751002)

<a id="sym-752181"></a>

## UStateTreeConditionBlueprintBase::ReceiveTestCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeConditionBlueprintBase.h, строка 25 · prototype

```
UE_API bool UStateTreeConditionBlueprintBase::ReceiveTestCondition() const
```

Явное объявление · строки 25–25

```
25 Объявляет событие UStateTreeConditionBlueprintBase::ReceiveTestCondition для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-752182"></a>

## UStateTreeConditionBlueprintBase::TestCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeConditionBlueprintBase.h, строка 28 · prototype

```
UE_API bool UStateTreeConditionBlueprintBase::TestCondition(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751003)

<a id="sym-752183"></a>

## FStateTreeBlueprintConditionWrapper::GetInstanceDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeConditionBlueprintBase.h, строка 43 · function

```
const UStruct * FStateTreeBlueprintConditionWrapper::GetInstanceDataType() const
```

AST · строки 43–43

```
43 Возвращает ConditionClass
```

<a id="sym-752184"></a>

## FStateTreeBlueprintConditionWrapper::TestCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeConditionBlueprintBase.h, строка 44 · prototype

```
UE_API bool FStateTreeBlueprintConditionWrapper::TestCondition(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751004)

<a id="sym-752185"></a>

## FStateTreeBlueprintConditionWrapper::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeConditionBlueprintBase.h, строка 46 · prototype

```
UE_API FText FStateTreeBlueprintConditionWrapper::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751005)

<a id="sym-752186"></a>

## FStateTreeBlueprintConditionWrapper::GetIconName

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeConditionBlueprintBase.h, строка 47 · prototype

```
UE_API FName FStateTreeBlueprintConditionWrapper::GetIconName() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751006)

<a id="sym-752187"></a>

## FStateTreeBlueprintConditionWrapper::GetIconColor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeConditionBlueprintBase.h, строка 48 · prototype

```
UE_API FColor FStateTreeBlueprintConditionWrapper::GetIconColor() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751007)

<a id="sym-752188"></a>

## UStateTreeConsiderationBlueprintBase::UStateTreeConsiderationBlueprintBase

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeConsiderationBlueprintBase.h, строка 23 · prototype

```
UE_API UStateTreeConsiderationBlueprintBase::UStateTreeConsiderationBlueprintBase(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0752.md#sym-751008)

<a id="sym-752189"></a>

## UStateTreeConsiderationBlueprintBase::ReceiveGetScore

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeConsiderationBlueprintBase.h, строка 26 · prototype

```
UE_API float UStateTreeConsiderationBlueprintBase::ReceiveGetScore() const
```

Явное объявление · строки 26–26

```
26 Объявляет событие UStateTreeConsiderationBlueprintBase::ReceiveGetScore для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-752190"></a>

## UStateTreeConsiderationBlueprintBase::GetScore

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeConsiderationBlueprintBase.h, строка 29 · prototype

```
UE_API float UStateTreeConsiderationBlueprintBase::GetScore(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751009)

<a id="sym-752191"></a>

## FStateTreeBlueprintConsiderationWrapper::GetInstanceDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeConsiderationBlueprintBase.h, строка 45 · function

```
const UStruct * FStateTreeBlueprintConsiderationWrapper::GetInstanceDataType() const
```

AST · строки 45–45

```
45 Возвращает ConsiderationClass
```

<a id="sym-752192"></a>

## FStateTreeBlueprintConsiderationWrapper::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeConsiderationBlueprintBase.h, строка 47 · prototype

```
UE_API FText FStateTreeBlueprintConsiderationWrapper::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751010)

<a id="sym-752193"></a>

## FStateTreeBlueprintConsiderationWrapper::GetIconName

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeConsiderationBlueprintBase.h, строка 48 · prototype

```
UE_API FName FStateTreeBlueprintConsiderationWrapper::GetIconName() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751011)

<a id="sym-752194"></a>

## FStateTreeBlueprintConsiderationWrapper::GetIconColor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeConsiderationBlueprintBase.h, строка 49 · prototype

```
UE_API FColor FStateTreeBlueprintConsiderationWrapper::GetIconColor() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751012)

<a id="sym-752195"></a>

## FStateTreeBlueprintConsiderationWrapper::GetScore

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeConsiderationBlueprintBase.h, строка 55 · prototype

```
UE_API float FStateTreeBlueprintConsiderationWrapper::GetScore(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751013)

Комментарий исходника

```
~ Begin FStateTreeConsiderationBase Interface
```

<a id="sym-752196"></a>

## UStateTreeEvaluatorBlueprintBase::UStateTreeEvaluatorBlueprintBase

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeEvaluatorBlueprintBase.h, строка 22 · prototype

```
UE_API UStateTreeEvaluatorBlueprintBase::UStateTreeEvaluatorBlueprintBase(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0752.md#sym-751014)

<a id="sym-752197"></a>

## UStateTreeEvaluatorBlueprintBase::ReceiveTreeStart

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeEvaluatorBlueprintBase.h, строка 25 · prototype

```
UE_API void UStateTreeEvaluatorBlueprintBase::ReceiveTreeStart()
```

Явное объявление · строки 25–25

```
25 Объявляет событие UStateTreeEvaluatorBlueprintBase::ReceiveTreeStart для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-752198"></a>

## UStateTreeEvaluatorBlueprintBase::ReceiveTreeStop

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeEvaluatorBlueprintBase.h, строка 28 · prototype

```
UE_API void UStateTreeEvaluatorBlueprintBase::ReceiveTreeStop()
```

Явное объявление · строки 28–28

```
28 Объявляет событие UStateTreeEvaluatorBlueprintBase::ReceiveTreeStop для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-752199"></a>

## UStateTreeEvaluatorBlueprintBase::ReceiveTick

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeEvaluatorBlueprintBase.h, строка 31 · prototype

```
UE_API void UStateTreeEvaluatorBlueprintBase::ReceiveTick(const float DeltaTime)
```

Явное объявление · строки 31–31

```
31 Объявляет событие UStateTreeEvaluatorBlueprintBase::ReceiveTick для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-752200"></a>

## UStateTreeEvaluatorBlueprintBase::TreeStart

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeEvaluatorBlueprintBase.h, строка 34 · prototype

```
UE_API void UStateTreeEvaluatorBlueprintBase::TreeStart(FStateTreeExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0752.md#sym-751015)

<a id="sym-752201"></a>

## UStateTreeEvaluatorBlueprintBase::TreeStop

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeEvaluatorBlueprintBase.h, строка 35 · prototype

```
UE_API void UStateTreeEvaluatorBlueprintBase::TreeStop(FStateTreeExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0752.md#sym-751016)

<a id="sym-752202"></a>

## UStateTreeEvaluatorBlueprintBase::Tick

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeEvaluatorBlueprintBase.h, строка 36 · prototype

```
UE_API void UStateTreeEvaluatorBlueprintBase::Tick(FStateTreeExecutionContext & Context,const float DeltaTime)
```

[Разбор связанной реализации](symbols-0752.md#sym-751017)

<a id="sym-752203"></a>

## FStateTreeBlueprintEvaluatorWrapper::GetInstanceDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeEvaluatorBlueprintBase.h, строка 53 · function

```
const UStruct * FStateTreeBlueprintEvaluatorWrapper::GetInstanceDataType() const
```

AST · строки 53–53

```
53 Возвращает EvaluatorClass
```

<a id="sym-752204"></a>

## FStateTreeBlueprintEvaluatorWrapper::TreeStart

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeEvaluatorBlueprintBase.h, строка 55 · prototype

```
UE_API void FStateTreeBlueprintEvaluatorWrapper::TreeStart(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751018)

<a id="sym-752205"></a>

## FStateTreeBlueprintEvaluatorWrapper::TreeStop

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeEvaluatorBlueprintBase.h, строка 56 · prototype

```
UE_API void FStateTreeBlueprintEvaluatorWrapper::TreeStop(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751019)

<a id="sym-752206"></a>

## FStateTreeBlueprintEvaluatorWrapper::Tick

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeEvaluatorBlueprintBase.h, строка 57 · prototype

```
UE_API void FStateTreeBlueprintEvaluatorWrapper::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751020)

<a id="sym-752207"></a>

## FStateTreeBlueprintEvaluatorWrapper::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeEvaluatorBlueprintBase.h, строка 59 · prototype

```
UE_API FText FStateTreeBlueprintEvaluatorWrapper::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751021)

<a id="sym-752208"></a>

## FStateTreeBlueprintEvaluatorWrapper::GetIconName

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeEvaluatorBlueprintBase.h, строка 60 · prototype

```
UE_API FName FStateTreeBlueprintEvaluatorWrapper::GetIconName() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751022)

<a id="sym-752209"></a>

## FStateTreeBlueprintEvaluatorWrapper::GetIconColor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeEvaluatorBlueprintBase.h, строка 61 · prototype

```
UE_API FColor FStateTreeBlueprintEvaluatorWrapper::GetIconColor() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751023)

<a id="sym-752210"></a>

## UStateTreeNodeBlueprintBase::SendEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeNodeBlueprintBase.h, строка 48 · prototype

```
UE_API void UStateTreeNodeBlueprintBase::SendEvent(const FStateTreeEvent & Event)
```

[Разбор связанной реализации](symbols-0752.md#sym-751029)

Комментарий исходника

```
Sends event to the StateTree.
```

<a id="sym-752211"></a>

## UStateTreeNodeBlueprintBase::RequestTransition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeNodeBlueprintBase.h, строка 52 · prototype

```
UE_API void UStateTreeNodeBlueprintBase::RequestTransition(const FStateTreeStateLink & TargetState,const EStateTreeTransitionPriority Priority=EStateTreeTransitionPriority::Normal)
```

[Разбор связанной реализации](symbols-0752.md#sym-751030)

Комментарий исходника

```
Request state transition.
```

<a id="sym-752212"></a>

## UStateTreeNodeBlueprintBase::GetPropertyReference

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeNodeBlueprintBase.h, строка 56 · prototype

```
UE_API void UStateTreeNodeBlueprintBase::GetPropertyReference(const FStateTreeBlueprintPropertyRef & PropertyRef) const
```

Комментарий исходника

```
Returns a reference to selected property in State Tree.
```

<a id="sym-752213"></a>

## UStateTreeNodeBlueprintBase::IsPropertyRefValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeNodeBlueprintBase.h, строка 60 · prototype

```
UE_API bool UStateTreeNodeBlueprintBase::IsPropertyRefValid(const FStateTreeBlueprintPropertyRef & PropertyRef) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751031)

Комментарий исходника

```
Returns true if reference to selected property in State Tree is accessible.
```

<a id="sym-752214"></a>

## UStateTreeNodeBlueprintBase::GetPropertyDescriptionByPropertyName

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeNodeBlueprintBase.h, строка 64 · prototype

```
UE_API FText UStateTreeNodeBlueprintBase::GetPropertyDescriptionByPropertyName(FName PropertyName) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751034)

Комментарий исходника

```
@return text describing the property, either direct value or binding description. Used internally.
```

<a id="sym-752215"></a>

## UStateTreeNodeBlueprintBase::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeNodeBlueprintBase.h, строка 67 · prototype

```
UE_API FText UStateTreeNodeBlueprintBase::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751033)

<a id="sym-752216"></a>

## UStateTreeNodeBlueprintBase::GetIconName

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeNodeBlueprintBase.h, строка 69 · function

```
FName UStateTreeNodeBlueprintBase::GetIconName() const
```

AST · строки 69–72

```
71 Возвращает IconName
```

<a id="sym-752217"></a>

## UStateTreeNodeBlueprintBase::GetIconColor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeNodeBlueprintBase.h, строка 74 · function

```
FColor UStateTreeNodeBlueprintBase::GetIconColor() const
```

AST · строки 74–77

```
76 Возвращает IconColor
```

<a id="sym-752218"></a>

## UStateTreeNodeBlueprintBase::ReceiveGetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeNodeBlueprintBase.h, строка 84 · prototype

```
UE_API FText UStateTreeNodeBlueprintBase::ReceiveGetDescription(EStateTreeNodeFormatting Formatting) const
```

Явное объявление · строки 84–84

```
84 Объявляет событие UStateTreeNodeBlueprintBase::ReceiveGetDescription для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-752219"></a>

## UStateTreeNodeBlueprintBase::GetWorld

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeNodeBlueprintBase.h, строка 86 · prototype

```
UE_API UWorld * UStateTreeNodeBlueprintBase::GetWorld() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751024)

<a id="sym-752220"></a>

## UStateTreeNodeBlueprintBase::GetOwnerActor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeNodeBlueprintBase.h, строка 87 · prototype

```
UE_API AActor * UStateTreeNodeBlueprintBase::GetOwnerActor(const FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751025)

<a id="sym-752221"></a>

## UStateTreeNodeBlueprintBase::SetCachedInstanceDataFromContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeNodeBlueprintBase.h, строка 90 · prototype

```
UE_API void UStateTreeNodeBlueprintBase::SetCachedInstanceDataFromContext(const FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751026)

Комментарий исходника

```
These methods are const as they set mutable variables and need to be called from a const method.
```

<a id="sym-752222"></a>

## UStateTreeNodeBlueprintBase::ClearCachedInstanceData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeNodeBlueprintBase.h, строка 91 · prototype

```
UE_API void UStateTreeNodeBlueprintBase::ClearCachedInstanceData() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751027)

<a id="sym-752223"></a>

## UStateTreeNodeBlueprintBase::GetWeakExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeNodeBlueprintBase.h, строка 93 · function

```
FStateTreeWeakExecutionContext UStateTreeNodeBlueprintBase::GetWeakExecutionContext() const
```

AST · строки 93–96

```
95 Возвращает WeakExecutionContext
```

<a id="sym-752224"></a>

## UStateTreeNodeBlueprintBase::DECLARE_FUNCTION

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeNodeBlueprintBase.h, строка 99 · prototype

```
UStateTreeNodeBlueprintBase::DECLARE_FUNCTION(execGetPropertyReference)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-752225"></a>

## UStateTreeNodeBlueprintBase::GetMutablePtrToProperty

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeNodeBlueprintBase.h, строка 101 · prototype

```
UE_API void * UStateTreeNodeBlueprintBase::GetMutablePtrToProperty(const FStateTreeBlueprintPropertyRef & PropertyRef,FProperty * & OutSourceProperty) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751028)

<a id="sym-752226"></a>

## DECLARE_DYNAMIC_DELEGATE

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 15 · prototype

```
DECLARE_DYNAMIC_DELEGATE(FStateTreeDynamicDelegate)
```

Явное объявление · строки 15–15

```
Объявляет одноадресный делегат. Аргументы объявления — (FStateTreeDynamicDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:35  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void())
```

<a id="sym-752227"></a>

## UStateTreeTaskBlueprintBase::UStateTreeTaskBlueprintBase

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 26 · prototype

```
UE_API UStateTreeTaskBlueprintBase::UStateTreeTaskBlueprintBase(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0752.md#sym-751035)

<a id="sym-752228"></a>

## UStateTreeTaskBlueprintBase::ReceiveLatentEnterState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 38 · prototype

```
UE_API void UStateTreeTaskBlueprintBase::ReceiveLatentEnterState(const FStateTreeTransitionResult & Transition)
```

Явное объявление · строки 38–38

```
38 Объявляет событие UStateTreeTaskBlueprintBase::ReceiveLatentEnterState для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-752229"></a>

## UStateTreeTaskBlueprintBase::ReceiveExitState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 45 · prototype

```
UE_API void UStateTreeTaskBlueprintBase::ReceiveExitState(const FStateTreeTransitionResult & Transition)
```

Явное объявление · строки 45–45

```
45 Объявляет событие UStateTreeTaskBlueprintBase::ReceiveExitState для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-752230"></a>

## UStateTreeTaskBlueprintBase::ReceiveStateCompleted

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 54 · prototype

```
UE_API void UStateTreeTaskBlueprintBase::ReceiveStateCompleted(const EStateTreeRunStatus CompletionStatus,const FStateTreeActiveStates CompletedActiveStates)
```

Явное объявление · строки 54–54

```
54 Объявляет событие UStateTreeTaskBlueprintBase::ReceiveStateCompleted для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-752231"></a>

## UStateTreeTaskBlueprintBase::ReceiveLatentTick

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 68 · prototype

```
UE_API void UStateTreeTaskBlueprintBase::ReceiveLatentTick(const float DeltaTime)
```

Явное объявление · строки 68–68

```
68 Объявляет событие UStateTreeTaskBlueprintBase::ReceiveLatentTick для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-752232"></a>

## UStateTreeTaskBlueprintBase::ReceiveEnterState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 72 · prototype

```
UE_API EStateTreeRunStatus UStateTreeTaskBlueprintBase::ReceiveEnterState(const FStateTreeTransitionResult & Transition)
```

Явное объявление · строки 72–72

```
72 Объявляет событие UStateTreeTaskBlueprintBase::ReceiveEnterState для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-752233"></a>

## UStateTreeTaskBlueprintBase::ReceiveTick

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 76 · prototype

```
UE_API EStateTreeRunStatus UStateTreeTaskBlueprintBase::ReceiveTick(const float DeltaTime)
```

Явное объявление · строки 76–76

```
76 Объявляет событие UStateTreeTaskBlueprintBase::ReceiveTick для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-752234"></a>

## UStateTreeTaskBlueprintBase::EnterState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 79 · prototype

```
UE_API EStateTreeRunStatus UStateTreeTaskBlueprintBase::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition)
```

[Разбор связанной реализации](symbols-0752.md#sym-751036)

<a id="sym-752235"></a>

## UStateTreeTaskBlueprintBase::ExitState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 80 · prototype

```
UE_API void UStateTreeTaskBlueprintBase::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition)
```

[Разбор связанной реализации](symbols-0752.md#sym-751037)

<a id="sym-752236"></a>

## UStateTreeTaskBlueprintBase::StateCompleted

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 82 · prototype

```
UE_API void UStateTreeTaskBlueprintBase::StateCompleted(FStateTreeExecutionContext & Context,const EStateTreeRunStatus CompletionStatus,const FStateTreeActiveStates & CompletedActiveStates)
```

[Разбор связанной реализации](symbols-0752.md#sym-751038)

<a id="sym-752237"></a>

## UStateTreeTaskBlueprintBase::Tick

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 83 · prototype

```
UE_API EStateTreeRunStatus UStateTreeTaskBlueprintBase::Tick(FStateTreeExecutionContext & Context,const float DeltaTime)
```

[Разбор связанной реализации](symbols-0752.md#sym-751039)

<a id="sym-752238"></a>

## UStateTreeTaskBlueprintBase::FinishTask

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 87 · prototype

```
UE_API void UStateTreeTaskBlueprintBase::FinishTask(const bool bSucceeded=true)
```

[Разбор связанной реализации](symbols-0752.md#sym-751040)

Комментарий исходника

```
Finish the task and sets it's status.
```

<a id="sym-752239"></a>

## UStateTreeTaskBlueprintBase::BroadcastDelegate

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 91 · prototype

```
UE_API void UStateTreeTaskBlueprintBase::BroadcastDelegate(FStateTreeDelegateDispatcher Dispatcher)
```

[Разбор связанной реализации](symbols-0752.md#sym-751041)

Комментарий исходника

```
Broadcasts the dispatcher. It will triggers bound callback (bound with BindDelegate) and bound transitions.
```

<a id="sym-752240"></a>

## UStateTreeTaskBlueprintBase::BindDelegate

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 99 · prototype

```
UE_API void UStateTreeTaskBlueprintBase::BindDelegate(const FStateTreeDelegateListener & Listener,const FStateTreeDynamicDelegate & Delegate)
```

[Разбор связанной реализации](symbols-0752.md#sym-751042)

Комментарий исходника

```
Registers the callback to the listener.
If the listener was previously registered, then unregister it first before registering it again with the new delegate callback.
The listener is bound to a dispatcher in the editor.
```

<a id="sym-752241"></a>

## UStateTreeTaskBlueprintBase::UnbindDelegate

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 103 · prototype

```
UE_API void UStateTreeTaskBlueprintBase::UnbindDelegate(const FStateTreeDelegateListener & Listener)
```

[Разбор связанной реализации](symbols-0752.md#sym-751043)

Комментарий исходника

```
Unregisters the callback bound to the listener.
```

<a id="sym-752242"></a>

## FStateTreeBlueprintTaskWrapper::GetInstanceDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 178 · function

```
const UStruct * FStateTreeBlueprintTaskWrapper::GetInstanceDataType() const
```

AST · строки 178–181

```
180 Возвращает TaskClass
```

<a id="sym-752243"></a>

## FStateTreeBlueprintTaskWrapper::Link

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 183 · prototype

```
UE_API bool FStateTreeBlueprintTaskWrapper::Link(FStateTreeLinker & Linker)
```

[Разбор связанной реализации](symbols-0752.md#sym-751044)

<a id="sym-752244"></a>

## FStateTreeBlueprintTaskWrapper::EnterState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 184 · prototype

```
UE_API EStateTreeRunStatus FStateTreeBlueprintTaskWrapper::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751045)

<a id="sym-752245"></a>

## FStateTreeBlueprintTaskWrapper::ExitState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 185 · prototype

```
UE_API void FStateTreeBlueprintTaskWrapper::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751046)

<a id="sym-752246"></a>

## FStateTreeBlueprintTaskWrapper::StateCompleted

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 186 · prototype

```
UE_API void FStateTreeBlueprintTaskWrapper::StateCompleted(FStateTreeExecutionContext & Context,const EStateTreeRunStatus CompletionStatus,const FStateTreeActiveStates & CompletedActiveStates) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751047)

<a id="sym-752247"></a>

## FStateTreeBlueprintTaskWrapper::Tick

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 187 · prototype

```
UE_API EStateTreeRunStatus FStateTreeBlueprintTaskWrapper::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751048)

<a id="sym-752248"></a>

## FStateTreeBlueprintTaskWrapper::Compile

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 189 · prototype

```
UE_API EDataValidationResult FStateTreeBlueprintTaskWrapper::Compile(UE::StateTree::ICompileNodeContext & Context)
```

[Разбор связанной реализации](symbols-0752.md#sym-751049)

<a id="sym-752249"></a>

## FStateTreeBlueprintTaskWrapper::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 190 · prototype

```
UE_API FText FStateTreeBlueprintTaskWrapper::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751050)

<a id="sym-752250"></a>

## FStateTreeBlueprintTaskWrapper::GetIconName

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 191 · prototype

```
UE_API FName FStateTreeBlueprintTaskWrapper::GetIconName() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751051)

<a id="sym-752251"></a>

## FStateTreeBlueprintTaskWrapper::GetIconColor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Blueprint/StateTreeTaskBlueprintBase.h, строка 192 · prototype

```
UE_API FColor FStateTreeBlueprintTaskWrapper::GetIconColor() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751052)

<a id="sym-752252"></a>

## UE_STATETREE_ZEROED_TRIVIALLY_COPIED_NO_DESTRUCTOR_INSTANCEDATA

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 29 · prototype

```
UE_STATETREE_ZEROED_TRIVIALLY_COPIED_NO_DESTRUCTOR_INSTANCEDATA(FStateTreeCompareIntConditionInstanceData)
```

[Одноимённые определения макроса](macros.md#macro-1984)

<a id="sym-752253"></a>

## FStateTreeCompareIntCondition::FStateTreeCompareIntCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 41 · prototype

```
FStateTreeCompareIntCondition::FStateTreeCompareIntCondition()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752254"></a>

## FStateTreeCompareIntCondition::FStateTreeCompareIntCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 42 · function

```
FStateTreeCompareIntCondition::FStateTreeCompareIntCondition(const UE::StateTree::EComparisonOperator InOperator,const EStateTreeCompare InInverts=EStateTreeCompare::Default)
```

AST · строки 42–45

```
43 Инициализирует — : bInvert(InInverts == EStateTreeCompare::Invert) , Operator(InOperator)
45 Пустое тело функции.
```

<a id="sym-752255"></a>

## FStateTreeCompareIntCondition::FStateTreeCompareIntCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 48 · prototype

```
UE_API FStateTreeCompareIntCondition::FStateTreeCompareIntCondition(const EGenericAICheck InOperator,const EStateTreeCompare InInverts=EStateTreeCompare::Default)
```

[Разбор связанной реализации](symbols-0752.md#sym-751054)

<a id="sym-752256"></a>

## FStateTreeCompareIntCondition::GetInstanceDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 50 · function

```
const UStruct * FStateTreeCompareIntCondition::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-752257"></a>

## FStateTreeCompareIntCondition::TestCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 51 · prototype

```
UE_API bool FStateTreeCompareIntCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751055)

<a id="sym-752258"></a>

## FStateTreeCompareIntCondition::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 53 · prototype

```
UE_API FText FStateTreeCompareIntCondition::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751056)

<a id="sym-752259"></a>

## UE_STATETREE_ZEROED_TRIVIALLY_COPIED_NO_DESTRUCTOR_INSTANCEDATA

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 76 · prototype

```
UE_STATETREE_ZEROED_TRIVIALLY_COPIED_NO_DESTRUCTOR_INSTANCEDATA(FStateTreeCompareFloatConditionInstanceData)
```

[Одноимённые определения макроса](macros.md#macro-1984)

<a id="sym-752260"></a>

## FStateTreeCompareFloatCondition::FStateTreeCompareFloatCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 88 · prototype

```
FStateTreeCompareFloatCondition::FStateTreeCompareFloatCondition()
```

Явное объявление · строки 88–88

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752261"></a>

## FStateTreeCompareFloatCondition::FStateTreeCompareFloatCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 89 · function

```
FStateTreeCompareFloatCondition::FStateTreeCompareFloatCondition(const UE::StateTree::EComparisonOperator InOperator,const EStateTreeCompare InInverts=EStateTreeCompare::Default)
```

AST · строки 89–92

```
90 Инициализирует — : bInvert(InInverts == EStateTreeCompare::Invert) , Operator(InOperator)
92 Пустое тело функции.
```

<a id="sym-752262"></a>

## FStateTreeCompareFloatCondition::FStateTreeCompareFloatCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 95 · prototype

```
UE_API FStateTreeCompareFloatCondition::FStateTreeCompareFloatCondition(const EGenericAICheck InOperator,const EStateTreeCompare InInverts=EStateTreeCompare::Default)
```

[Разбор связанной реализации](symbols-0752.md#sym-751057)

<a id="sym-752263"></a>

## FStateTreeCompareFloatCondition::GetInstanceDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 97 · function

```
const UStruct * FStateTreeCompareFloatCondition::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–97

```
97 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-752264"></a>

## FStateTreeCompareFloatCondition::TestCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 98 · prototype

```
UE_API bool FStateTreeCompareFloatCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751058)

<a id="sym-752265"></a>

## FStateTreeCompareFloatCondition::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 100 · prototype

```
UE_API FText FStateTreeCompareFloatCondition::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751059)

<a id="sym-752266"></a>

## UE_STATETREE_ZEROED_TRIVIALLY_COPIED_NO_DESTRUCTOR_INSTANCEDATA

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 123 · prototype

```
UE_STATETREE_ZEROED_TRIVIALLY_COPIED_NO_DESTRUCTOR_INSTANCEDATA(FStateTreeCompareBoolConditionInstanceData)
```

[Одноимённые определения макроса](macros.md#macro-1984)

<a id="sym-752267"></a>

## FStateTreeCompareBoolCondition::FStateTreeCompareBoolCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 135 · prototype

```
FStateTreeCompareBoolCondition::FStateTreeCompareBoolCondition()
```

Явное объявление · строки 135–135

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752268"></a>

## FStateTreeCompareBoolCondition::FStateTreeCompareBoolCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 136 · function

```
FStateTreeCompareBoolCondition::FStateTreeCompareBoolCondition(const EStateTreeCompare InInverts)
```

AST · строки 136–138

```
137 Инициализирует — : bInvert(InInverts == EStateTreeCompare::Invert)
138 Пустое тело функции.
```

<a id="sym-752269"></a>

## FStateTreeCompareBoolCondition::FStateTreeCompareBoolCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 140 · function

```
FStateTreeCompareBoolCondition::FStateTreeCompareBoolCondition(const bool bInInverts)
```

AST · строки 140–142

```
141 Инициализирует — : bInvert(bInInverts)
142 Пустое тело функции.
```

<a id="sym-752270"></a>

## FStateTreeCompareBoolCondition::GetInstanceDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 144 · function

```
const UStruct * FStateTreeCompareBoolCondition::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-752271"></a>

## FStateTreeCompareBoolCondition::TestCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 145 · prototype

```
UE_API bool FStateTreeCompareBoolCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751060)

<a id="sym-752272"></a>

## FStateTreeCompareBoolCondition::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 147 · prototype

```
UE_API FText FStateTreeCompareBoolCondition::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751061)

<a id="sym-752273"></a>

## UE_STATETREE_CONSTRUCTED_TRIVIALLY_COPIED_NO_DESTRUCTOR_INSTANCEDATA

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 166 · prototype

```
UE_STATETREE_CONSTRUCTED_TRIVIALLY_COPIED_NO_DESTRUCTOR_INSTANCEDATA(FStateTreeCompareEnumConditionInstanceData)
```

[Одноимённые определения макроса](macros.md#macro-1983)

<a id="sym-752274"></a>

## FStateTreeCompareEnumCondition::FStateTreeCompareEnumCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 178 · prototype

```
FStateTreeCompareEnumCondition::FStateTreeCompareEnumCondition()
```

Явное объявление · строки 178–178

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752275"></a>

## FStateTreeCompareEnumCondition::FStateTreeCompareEnumCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 179 · function

```
FStateTreeCompareEnumCondition::FStateTreeCompareEnumCondition(const EStateTreeCompare InInverts)
```

AST · строки 179–181

```
180 Инициализирует — : bInvert(InInverts == EStateTreeCompare::Invert)
181 Пустое тело функции.
```

<a id="sym-752276"></a>

## FStateTreeCompareEnumCondition::FStateTreeCompareEnumCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 183 · function

```
FStateTreeCompareEnumCondition::FStateTreeCompareEnumCondition(const bool bInInverts)
```

AST · строки 183–185

```
184 Инициализирует — : bInvert(bInInverts)
185 Пустое тело функции.
```

<a id="sym-752277"></a>

## FStateTreeCompareEnumCondition::GetInstanceDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 187 · function

```
const UStruct * FStateTreeCompareEnumCondition::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–187

```
187 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-752278"></a>

## FStateTreeCompareEnumCondition::TestCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 188 · prototype

```
UE_API bool FStateTreeCompareEnumCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751062)

<a id="sym-752279"></a>

## FStateTreeCompareEnumCondition::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 190 · prototype

```
UE_API FText FStateTreeCompareEnumCondition::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751063)

<a id="sym-752280"></a>

## FStateTreeCompareEnumCondition::OnBindingChanged

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 191 · prototype

```
UE_API void FStateTreeCompareEnumCondition::OnBindingChanged(const FGuid & ID,FStateTreeDataView InstanceData,const FPropertyBindingPath & SourcePath,const FPropertyBindingPath & TargetPath,const IStateTreeBindingLookup & BindingLookup)
```

[Разбор связанной реализации](symbols-0752.md#sym-751064)

<a id="sym-752281"></a>

## UE_STATETREE_ZEROED_TRIVIALLY_COPIED_NO_DESTRUCTOR_INSTANCEDATA

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 213 · prototype

```
UE_STATETREE_ZEROED_TRIVIALLY_COPIED_NO_DESTRUCTOR_INSTANCEDATA(FStateTreeCompareDistanceConditionInstanceData)
```

[Одноимённые определения макроса](macros.md#macro-1984)

<a id="sym-752282"></a>

## FStateTreeCompareDistanceCondition::FStateTreeCompareDistanceCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 225 · prototype

```
FStateTreeCompareDistanceCondition::FStateTreeCompareDistanceCondition()
```

Явное объявление · строки 225–225

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752283"></a>

## FStateTreeCompareDistanceCondition::FStateTreeCompareDistanceCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 226 · function

```
FStateTreeCompareDistanceCondition::FStateTreeCompareDistanceCondition(const UE::StateTree::EComparisonOperator InOperator,const EStateTreeCompare InInverts=EStateTreeCompare::Default)
```

AST · строки 226–229

```
227 Инициализирует — : bInvert(InInverts == EStateTreeCompare::Invert) , Operator(InOperator)
229 Пустое тело функции.
```

<a id="sym-752284"></a>

## FStateTreeCompareDistanceCondition::FStateTreeCompareDistanceCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 232 · prototype

```
UE_API FStateTreeCompareDistanceCondition::FStateTreeCompareDistanceCondition(const EGenericAICheck InOperator,const EStateTreeCompare InInverts=EStateTreeCompare::Default)
```

[Разбор связанной реализации](symbols-0752.md#sym-751065)

<a id="sym-752285"></a>

## FStateTreeCompareDistanceCondition::GetInstanceDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 234 · function

```
const UStruct * FStateTreeCompareDistanceCondition::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–234

```
234 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-752286"></a>

## FStateTreeCompareDistanceCondition::TestCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 235 · prototype

```
UE_API bool FStateTreeCompareDistanceCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751066)

<a id="sym-752287"></a>

## FStateTreeCompareDistanceCondition::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 237 · prototype

```
UE_API FText FStateTreeCompareDistanceCondition::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751067)

<a id="sym-752288"></a>

## UE_STATETREE_CONSTRUCTED_TRIVIALLY_COPIED_NO_DESTRUCTOR_INSTANCEDATA

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 259 · prototype

```
UE_STATETREE_CONSTRUCTED_TRIVIALLY_COPIED_NO_DESTRUCTOR_INSTANCEDATA(FStateTreeCompareNameConditionInstanceData)
```

[Одноимённые определения макроса](macros.md#macro-1983)

<a id="sym-752289"></a>

## FStateTreeCompareNameCondition::FStateTreeCompareNameCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 271 · prototype

```
FStateTreeCompareNameCondition::FStateTreeCompareNameCondition()
```

Явное объявление · строки 271–271

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752290"></a>

## FStateTreeCompareNameCondition::FStateTreeCompareNameCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 272 · function

```
FStateTreeCompareNameCondition::FStateTreeCompareNameCondition(const EStateTreeCompare InInverts)
```

AST · строки 272–274

```
273 Инициализирует — : bInvert(InInverts == EStateTreeCompare::Invert)
274 Пустое тело функции.
```

<a id="sym-752291"></a>

## FStateTreeCompareNameCondition::FStateTreeCompareNameCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 276 · function

```
FStateTreeCompareNameCondition::FStateTreeCompareNameCondition(const bool bInInverts)
```

AST · строки 276–278

```
277 Инициализирует — : bInvert(bInInverts)
278 Пустое тело функции.
```

<a id="sym-752292"></a>

## FStateTreeCompareNameCondition::GetInstanceDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 280 · function

```
const UStruct * FStateTreeCompareNameCondition::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–280

```
280 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-752293"></a>

## FStateTreeCompareNameCondition::TestCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 281 · prototype

```
UE_API bool FStateTreeCompareNameCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751068)

<a id="sym-752294"></a>

## FStateTreeCompareNameCondition::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 283 · prototype

```
UE_API FText FStateTreeCompareNameCondition::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751069)

<a id="sym-752295"></a>

## UE_STATETREE_CONSTRUCTED_TRIVIALLY_COPIED_NO_DESTRUCTOR_INSTANCEDATA

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 298 · prototype

```
UE_STATETREE_CONSTRUCTED_TRIVIALLY_COPIED_NO_DESTRUCTOR_INSTANCEDATA(FStateTreeRandomConditionInstanceData)
```

[Одноимённые определения макроса](macros.md#macro-1983)

<a id="sym-752296"></a>

## FStateTreeRandomCondition::FStateTreeRandomCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 310 · prototype

```
FStateTreeRandomCondition::FStateTreeRandomCondition()
```

Явное объявление · строки 310–310

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752297"></a>

## FStateTreeRandomCondition::GetInstanceDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 312 · function

```
const UStruct * FStateTreeRandomCondition::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–312

```
312 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-752298"></a>

## FStateTreeRandomCondition::TestCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 313 · prototype

```
UE_API bool FStateTreeRandomCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751070)

<a id="sym-752299"></a>

## FStateTreeRandomCondition::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeCommonConditions.h, строка 315 · prototype

```
UE_API FText FStateTreeRandomCondition::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751071)

<a id="sym-752300"></a>

## UE::StateTree::Conditions::CompareNumbers

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeConditionHelpers.h, строка 18 · function

```
bool UE::StateTree::Conditions::CompareNumbers(const T Left,const T Right,const EComparisonOperator Operator)
```

AST · строки 18–38

```
20 Выбор ветви — switch (Operator)
22   Ветка EComparisonOperator::Equal
23     Возвращает Left == Right
24   Ветка EComparisonOperator::NotEqual
25     Возвращает Left != Right
26   Ветка EComparisonOperator::Less
27     Возвращает Left < Right
28   Ветка EComparisonOperator::LessOrEqual
29     Возвращает Left <= Right
30   Ветка EComparisonOperator::Greater
31     Возвращает Left > Right
32   Ветка EComparisonOperator::GreaterOrEqual
33     Возвращает Left >= Right
34   Ветка default
35     Вызывает ensureMsgf(false, TEXT("Unhandled operator %d"), EnumToUnderlyingType(Operator))
36     Возвращает false
```

<a id="sym-752301"></a>

## UE::StateTree::Conditions::GenericAICheckToComparisonOperator

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeConditionHelpers.h, строка 41 · prototype

```
UE_API EComparisonOperator UE::StateTree::Conditions::GenericAICheckToComparisonOperator(EGenericAICheck Operator)
```

[Разбор связанной реализации](symbols-0752.md#sym-751053)

<a id="sym-752302"></a>

## FGameplayTagSingleMatchCondition::FGameplayTagSingleMatchCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeGameplayTagConditions.h, строка 42 · prototype

```
FGameplayTagSingleMatchCondition::FGameplayTagSingleMatchCondition()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752303"></a>

## FGameplayTagSingleMatchCondition::GetInstanceDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeGameplayTagConditions.h, строка 44 · function

```
const UStruct * FGameplayTagSingleMatchCondition::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-752304"></a>

## FGameplayTagSingleMatchCondition::TestCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeGameplayTagConditions.h, строка 45 · prototype

```
UE_API bool FGameplayTagSingleMatchCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751072)

<a id="sym-752305"></a>

## FGameplayTagSingleMatchCondition::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeGameplayTagConditions.h, строка 47 · prototype

```
UE_API FText FGameplayTagSingleMatchCondition::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751073)

<a id="sym-752306"></a>

## FGameplayTagSingleMatchCondition::GetIconName

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeGameplayTagConditions.h, строка 48 · function

```
FName FGameplayTagSingleMatchCondition::GetIconName() const
```

Возвращает результат FName с аргументами "StateTreeEditorStyle|Node.Tag". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает FName("StateTreeEditorStyle|Node.Tag")
```

<a id="sym-752307"></a>

## FGameplayTagSingleMatchCondition::GetIconColor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeGameplayTagConditions.h, строка 52 · function

```
FColor FGameplayTagSingleMatchCondition::GetIconColor() const
```

AST · строки 52–55

```
54 Возвращает UE::StateTree::Colors::DarkGrey
```

<a id="sym-752308"></a>

## FGameplayTagMatchCondition::FGameplayTagMatchCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeGameplayTagConditions.h, строка 96 · prototype

```
FGameplayTagMatchCondition::FGameplayTagMatchCondition()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752309"></a>

## FGameplayTagMatchCondition::GetInstanceDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeGameplayTagConditions.h, строка 98 · function

```
const UStruct * FGameplayTagMatchCondition::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–98

```
98 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-752310"></a>

## FGameplayTagMatchCondition::TestCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeGameplayTagConditions.h, строка 99 · prototype

```
UE_API bool FGameplayTagMatchCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751074)

<a id="sym-752311"></a>

## FGameplayTagMatchCondition::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeGameplayTagConditions.h, строка 101 · prototype

```
UE_API FText FGameplayTagMatchCondition::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751075)

<a id="sym-752312"></a>

## FGameplayTagMatchCondition::GetIconName

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeGameplayTagConditions.h, строка 102 · function

```
FName FGameplayTagMatchCondition::GetIconName() const
```

Возвращает результат FName с аргументами "StateTreeEditorStyle|Node.Tag". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает FName("StateTreeEditorStyle|Node.Tag")
```

<a id="sym-752313"></a>

## FGameplayTagMatchCondition::GetIconColor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeGameplayTagConditions.h, строка 106 · function

```
FColor FGameplayTagMatchCondition::GetIconColor() const
```

AST · строки 106–109

```
108 Возвращает UE::StateTree::Colors::DarkGrey
```

<a id="sym-752314"></a>

## FGameplayTagContainerMatchCondition::FGameplayTagContainerMatchCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeGameplayTagConditions.h, строка 167 · prototype

```
FGameplayTagContainerMatchCondition::FGameplayTagContainerMatchCondition()
```

Явное объявление · строки 167–167

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752315"></a>

## FGameplayTagContainerMatchCondition::GetInstanceDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeGameplayTagConditions.h, строка 169 · function

```
const UStruct * FGameplayTagContainerMatchCondition::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-752316"></a>

## FGameplayTagContainerMatchCondition::TestCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeGameplayTagConditions.h, строка 170 · prototype

```
UE_API bool FGameplayTagContainerMatchCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751076)

<a id="sym-752317"></a>

## FGameplayTagContainerMatchCondition::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeGameplayTagConditions.h, строка 172 · prototype

```
UE_API FText FGameplayTagContainerMatchCondition::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751077)

<a id="sym-752318"></a>

## FGameplayTagContainerMatchCondition::GetIconName

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeGameplayTagConditions.h, строка 173 · function

```
FName FGameplayTagContainerMatchCondition::GetIconName() const
```

Возвращает результат FName с аргументами "StateTreeEditorStyle|Node.Tag". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает FName("StateTreeEditorStyle|Node.Tag")
```

<a id="sym-752319"></a>

## FGameplayTagContainerMatchCondition::GetIconColor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeGameplayTagConditions.h, строка 177 · function

```
FColor FGameplayTagContainerMatchCondition::GetIconColor() const
```

AST · строки 177–180

```
179 Возвращает UE::StateTree::Colors::DarkGrey
```

<a id="sym-752320"></a>

## FGameplayTagQueryCondition::FGameplayTagQueryCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeGameplayTagConditions.h, строка 215 · prototype

```
FGameplayTagQueryCondition::FGameplayTagQueryCondition()
```

Явное объявление · строки 215–215

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752321"></a>

## FGameplayTagQueryCondition::GetInstanceDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeGameplayTagConditions.h, строка 217 · function

```
const UStruct * FGameplayTagQueryCondition::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–217

```
217 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-752322"></a>

## FGameplayTagQueryCondition::TestCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeGameplayTagConditions.h, строка 218 · prototype

```
UE_API bool FGameplayTagQueryCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751078)

<a id="sym-752323"></a>

## FGameplayTagQueryCondition::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeGameplayTagConditions.h, строка 220 · prototype

```
UE_API FText FGameplayTagQueryCondition::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751079)

<a id="sym-752324"></a>

## FGameplayTagQueryCondition::GetIconName

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeGameplayTagConditions.h, строка 221 · function

```
FName FGameplayTagQueryCondition::GetIconName() const
```

Возвращает результат FName с аргументами "StateTreeEditorStyle|Node.Tag". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает FName("StateTreeEditorStyle|Node.Tag")
```

<a id="sym-752325"></a>

## FGameplayTagQueryCondition::GetIconColor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeGameplayTagConditions.h, строка 225 · function

```
FColor FGameplayTagQueryCondition::GetIconColor() const
```

AST · строки 225–228

```
227 Возвращает UE::StateTree::Colors::DarkGrey
```

<a id="sym-752326"></a>

## FStateTreeObjectIsValidCondition::FStateTreeObjectIsValidCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeObjectConditions.h, строка 29 · prototype

```
FStateTreeObjectIsValidCondition::FStateTreeObjectIsValidCondition()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752327"></a>

## FStateTreeObjectIsValidCondition::FStateTreeObjectIsValidCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeObjectConditions.h, строка 30 · function

```
FStateTreeObjectIsValidCondition::FStateTreeObjectIsValidCondition(const EStateTreeCompare InInverts)
```

AST · строки 30–32

```
31 Инициализирует — : bInvert(InInverts == EStateTreeCompare::Invert)
32 Пустое тело функции.
```

<a id="sym-752328"></a>

## FStateTreeObjectIsValidCondition::GetInstanceDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeObjectConditions.h, строка 34 · function

```
const UStruct * FStateTreeObjectIsValidCondition::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-752329"></a>

## FStateTreeObjectIsValidCondition::TestCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeObjectConditions.h, строка 38 · prototype

```
UE_API bool FStateTreeObjectIsValidCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751080)

<a id="sym-752330"></a>

## FStateTreeObjectIsValidCondition::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeObjectConditions.h, строка 41 · prototype

```
UE_API FText FStateTreeObjectIsValidCondition::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751081)

<a id="sym-752331"></a>

## FStateTreeObjectEqualsCondition::FStateTreeObjectEqualsCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeObjectConditions.h, строка 71 · prototype

```
FStateTreeObjectEqualsCondition::FStateTreeObjectEqualsCondition()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752332"></a>

## FStateTreeObjectEqualsCondition::FStateTreeObjectEqualsCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeObjectConditions.h, строка 72 · function

```
FStateTreeObjectEqualsCondition::FStateTreeObjectEqualsCondition(const EStateTreeCompare InInverts)
```

AST · строки 72–74

```
73 Инициализирует — : bInvert(InInverts == EStateTreeCompare::Invert)
74 Пустое тело функции.
```

<a id="sym-752333"></a>

## FStateTreeObjectEqualsCondition::GetInstanceDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeObjectConditions.h, строка 76 · function

```
const UStruct * FStateTreeObjectEqualsCondition::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-752334"></a>

## FStateTreeObjectEqualsCondition::TestCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeObjectConditions.h, строка 80 · prototype

```
UE_API bool FStateTreeObjectEqualsCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751082)

<a id="sym-752335"></a>

## FStateTreeObjectEqualsCondition::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeObjectConditions.h, строка 83 · prototype

```
UE_API FText FStateTreeObjectEqualsCondition::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751083)

<a id="sym-752336"></a>

## FStateTreeObjectIsChildOfClassCondition::FStateTreeObjectIsChildOfClassCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeObjectConditions.h, строка 113 · prototype

```
FStateTreeObjectIsChildOfClassCondition::FStateTreeObjectIsChildOfClassCondition()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752337"></a>

## FStateTreeObjectIsChildOfClassCondition::FStateTreeObjectIsChildOfClassCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeObjectConditions.h, строка 114 · function

```
FStateTreeObjectIsChildOfClassCondition::FStateTreeObjectIsChildOfClassCondition(const EStateTreeCompare InInverts)
```

AST · строки 114–116

```
115 Инициализирует — : bInvert(InInverts == EStateTreeCompare::Invert)
116 Пустое тело функции.
```

<a id="sym-752338"></a>

## FStateTreeObjectIsChildOfClassCondition::GetInstanceDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeObjectConditions.h, строка 118 · function

```
const UStruct * FStateTreeObjectIsChildOfClassCondition::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-752339"></a>

## FStateTreeObjectIsChildOfClassCondition::TestCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeObjectConditions.h, строка 122 · prototype

```
UE_API bool FStateTreeObjectIsChildOfClassCondition::TestCondition(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751084)

<a id="sym-752340"></a>

## FStateTreeObjectIsChildOfClassCondition::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Conditions/StateTreeObjectConditions.h, строка 125 · prototype

```
UE_API FText FStateTreeObjectIsChildOfClassCondition::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751085)

<a id="sym-752341"></a>

## FStateTreeConstantConsideration::GetInstanceDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Considerations/StateTreeCommonConsiderations.h, строка 32 · function

```
const UStruct * FStateTreeConstantConsideration::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-752342"></a>

## FStateTreeConstantConsideration::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Considerations/StateTreeCommonConsiderations.h, строка 34 · prototype

```
UE_API FText FStateTreeConstantConsideration::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751088)

<a id="sym-752343"></a>

## FStateTreeConstantConsideration::GetScore

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Considerations/StateTreeCommonConsiderations.h, строка 40 · prototype

```
UE_API float FStateTreeConstantConsideration::GetScore(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751089)

Комментарий исходника

```
~ Begin FStateTreeConsiderationBase Interface
```

<a id="sym-752344"></a>

## FStateTreeConsiderationResponseCurve::Evaluate

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Considerations/StateTreeCommonConsiderations.h, строка 54 · function

```
float FStateTreeConsiderationResponseCurve::Evaluate(float NormalizedInput) const
```

AST · строки 54–65

```
56 Если (const FRichCurve* Curve = CurveInfo.GetRichCurveConst())
58   Если (!Curve->IsEmpty())
60     Возвращает Curve->Eval(NormalizedInput)
64 Возвращает NormalizedInput
```

<a id="sym-752345"></a>

## FStateTreeFloatInputConsideration::GetInstanceDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Considerations/StateTreeCommonConsiderations.h, строка 95 · function

```
const UStruct * FStateTreeFloatInputConsideration::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–95

```
95 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-752346"></a>

## FStateTreeFloatInputConsideration::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Considerations/StateTreeCommonConsiderations.h, строка 97 · prototype

```
UE_API FText FStateTreeFloatInputConsideration::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751086)

<a id="sym-752347"></a>

## FStateTreeFloatInputConsideration::GetScore

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Considerations/StateTreeCommonConsiderations.h, строка 103 · prototype

```
UE_API float FStateTreeFloatInputConsideration::GetScore(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751087)

Комментарий исходника

```
~ Begin FStateTreeConsiderationBase Interface
```

<a id="sym-752348"></a>

## FStateTreeEnumValueScorePair::operator ==

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Considerations/StateTreeCommonConsiderations.h, строка 116 · function

```
bool FStateTreeEnumValueScorePair::operator ==(const FStateTreeEnumValueScorePair & RHS) const
```

AST · строки 116–119

```
118 Возвращает EnumValue == RHS.EnumValue && Score == RHS.Score
```

<a id="sym-752349"></a>

## FStateTreeEnumValueScorePair::operator !=

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Considerations/StateTreeCommonConsiderations.h, строка 121 · function

```
bool FStateTreeEnumValueScorePair::operator !=(const FStateTreeEnumValueScorePair & RHS) const
```

AST · строки 121–124

```
123 Возвращает EnumValue != RHS.EnumValue || Score != RHS.Score
```

<a id="sym-752350"></a>

## FStateTreeEnumValueScorePairs::Initialize

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Considerations/StateTreeCommonConsiderations.h, строка 153 · function

```
void FStateTreeEnumValueScorePairs::Initialize(const UEnum * NewEnum)
```

AST · строки 153–161

```
155 Если (Enum != NewEnum || NewEnum == nullptr)
157   Вызывает Data.Empty()
160 Записывает в Enum значение NewEnum
```

<a id="sym-752351"></a>

## FStateTreeEnumInputConsideration::GetInstanceDataType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Considerations/StateTreeCommonConsiderations.h, строка 182 · function

```
const UStruct * FStateTreeEnumInputConsideration::GetInstanceDataType() const
```

Возвращает результат FInstanceDataType::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает FInstanceDataType::StaticStruct()
```

<a id="sym-752352"></a>

## FStateTreeEnumInputConsideration::Compile

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Considerations/StateTreeCommonConsiderations.h, строка 184 · prototype

```
UE_API EDataValidationResult FStateTreeEnumInputConsideration::Compile(UE::StateTree::ICompileNodeContext & Context)
```

[Разбор связанной реализации](symbols-0752.md#sym-751091)

<a id="sym-752353"></a>

## FStateTreeEnumInputConsideration::OnBindingChanged

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Considerations/StateTreeCommonConsiderations.h, строка 185 · prototype

```
UE_API void FStateTreeEnumInputConsideration::OnBindingChanged(const FGuid & ID,FStateTreeDataView InstanceData,const FPropertyBindingPath & SourcePath,const FPropertyBindingPath & TargetPath,const IStateTreeBindingLookup & BindingLookup)
```

[Разбор связанной реализации](symbols-0752.md#sym-751093)

<a id="sym-752354"></a>

## FStateTreeEnumInputConsideration::GetDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Considerations/StateTreeCommonConsiderations.h, строка 187 · prototype

```
UE_API FText FStateTreeEnumInputConsideration::GetDescription(const FGuid & ID,FStateTreeDataView InstanceDataView,const IStateTreeBindingLookup & BindingLookup,EStateTreeNodeFormatting Formatting=EStateTreeNodeFormatting::Text) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751094)

<a id="sym-752355"></a>

## FStateTreeEnumInputConsideration::GetScore

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Considerations/StateTreeCommonConsiderations.h, строка 193 · prototype

```
UE_API float FStateTreeEnumInputConsideration::GetScore(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751090)

Комментарий исходника

```
~ Begin FStateTreeConsiderationBase Interface
```

<a id="sym-752356"></a>

## IStateTreeTraceProvider::GetInstanceDescriptor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/IStateTreeTraceProvider.h, строка 25 · prototype

```
TSharedPtr<const UE::StateTreeDebugger::FInstanceDescriptor> IStateTreeTraceProvider::GetInstanceDescriptor(const FStateTreeInstanceDebugId InstanceId) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-752357"></a>

## IStateTreeTraceProvider::GetInstances

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/IStateTreeTraceProvider.h, строка 31 · prototype

```
void IStateTreeTraceProvider::GetInstances(TArray<const TSharedRef<const UE::StateTreeDebugger::FInstanceDescriptor>> & OutInstances) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-752358"></a>

## IStateTreeTraceProvider::GetInstances

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/IStateTreeTraceProvider.h, строка 34 · function

```
void IStateTreeTraceProvider::GetInstances(TArray<UE::StateTreeDebugger::FInstanceDescriptor> & OutInstances) const
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-752359"></a>

## IStateTreeTraceProvider::ReadTimelines

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/IStateTreeTraceProvider.h, строка 44 · prototype

```
bool IStateTreeTraceProvider::ReadTimelines(const FStateTreeInstanceDebugId InstanceId,TFunctionRef<void (const FStateTreeInstanceDebugId ProcessedInstanceId,const FEventsTimeline &)> Callback) const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-752360"></a>

## IStateTreeTraceProvider::ReadTimelines

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/IStateTreeTraceProvider.h, строка 52 · prototype

```
bool IStateTreeTraceProvider::ReadTimelines(const UStateTree & StateTree,TFunctionRef<void (const FStateTreeInstanceDebugId ProcessedInstanceId,const FEventsTimeline &)> Callback) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-752361"></a>

## UE::StateTree::Debug::FNodeReference::FNodeReference

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebug.h, строка 92 · prototype

```
UE::StateTree::Debug::FNodeReference::FNodeReference(TNotNull<const UStateTree * > InStateTree,FStateTreeIndex16 InNodeIndex)
```

[Разбор связанной реализации](symbols-0752.md#sym-751112)

<a id="sym-752362"></a>

## UE::StateTree::Debug::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebug.h, строка 111 · prototype

```
UE::StateTree::Debug::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FEventSentDelegate,const FStateTreeMinimalExecutionContext & ExecutionContext,const FEventSentDelegateArgs & EventSentArgs)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-752363"></a>

## UE::StateTree::Debug::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebug.h, строка 112 · prototype

```
UE::StateTree::Debug::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FEventConsumedDelegate,const FStateTreeExecutionContext & ExecutionContext,const FStateTreeSharedEvent & Event)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-752364"></a>

## UE::StateTree::Debug::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebug.h, строка 113 · prototype

```
UE::StateTree::Debug::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FNodeDelegate,const FStateTreeExecutionContext &,FNodeDelegateArgs)
```

[Одноимённые определения макроса](macros.md#macro-379)

<a id="sym-752365"></a>

## UE::StateTree::Debug::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebug.h, строка 114 · prototype

```
UE::StateTree::Debug::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FPhaseDelegate,const FStateTreeExecutionContext &,EStateTreeUpdatePhase,FStateTreeStateHandle)
```

[Одноимённые определения макроса](macros.md#macro-378)

<a id="sym-752366"></a>

## UE::StateTree::Debug::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebug.h, строка 115 · prototype

```
UE::StateTree::Debug::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FStateDelegate,const FStateTreeExecutionContext &,FStateTreeStateHandle,EStateTreeTraceEventType)
```

[Одноимённые определения макроса](macros.md#macro-378)

<a id="sym-752367"></a>

## UE::StateTree::Debug::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebug.h, строка 116 · prototype

```
UE::StateTree::Debug::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FTransitionDelegate,const FStateTreeExecutionContext &,const FStateTreeTransitionSource &,EStateTreeTraceEventType)
```

[Одноимённые определения макроса](macros.md#macro-378)

<a id="sym-752368"></a>

## UE::StateTree::Debug::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebug.h, строка 117 · prototype

```
UE::StateTree::Debug::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FStateUtilityEvaluatedDelegate,const FStateTreeExecutionContext &,FStateTreeStateHandle,float)
```

[Одноимённые определения макроса](macros.md#macro-378)

<a id="sym-752369"></a>

## UE::StateTree::Debug::ConditionEnterState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebug.h, строка 119 · prototype

```
void UE::StateTree::Debug::ConditionEnterState(const FStateTreeExecutionContext & ExecutionContext,FNodeReference Node)
```

[Разбор связанной реализации](symbols-0752.md#sym-751122)

<a id="sym-752370"></a>

## UE::StateTree::Debug::ConditionTest

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebug.h, строка 120 · prototype

```
void UE::StateTree::Debug::ConditionTest(const FStateTreeExecutionContext & ExecutionContext,FNodeReference Node)
```

[Разбор связанной реализации](symbols-0752.md#sym-751123)

<a id="sym-752371"></a>

## UE::StateTree::Debug::ConditionExitState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebug.h, строка 121 · prototype

```
void UE::StateTree::Debug::ConditionExitState(const FStateTreeExecutionContext & ExecutionContext,FNodeReference Node)
```

[Разбор связанной реализации](symbols-0752.md#sym-751124)

<a id="sym-752372"></a>

## UE::StateTree::Debug::EvaluatorEnterTree

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebug.h, строка 123 · prototype

```
void UE::StateTree::Debug::EvaluatorEnterTree(const FStateTreeExecutionContext & ExecutionContext,FNodeReference Node)
```

[Разбор связанной реализации](symbols-0752.md#sym-751125)

<a id="sym-752373"></a>

## UE::StateTree::Debug::EvaluatorTick

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebug.h, строка 124 · prototype

```
void UE::StateTree::Debug::EvaluatorTick(const FStateTreeExecutionContext & ExecutionContext,FNodeReference Node)
```

[Разбор связанной реализации](symbols-0752.md#sym-751126)

<a id="sym-752374"></a>

## UE::StateTree::Debug::EvaluatorExitTree

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebug.h, строка 125 · prototype

```
void UE::StateTree::Debug::EvaluatorExitTree(const FStateTreeExecutionContext & ExecutionContext,FNodeReference Node)
```

[Разбор связанной реализации](symbols-0752.md#sym-751127)

<a id="sym-752375"></a>

## UE::StateTree::Debug::TaskEnterState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebug.h, строка 127 · prototype

```
void UE::StateTree::Debug::TaskEnterState(const FStateTreeExecutionContext & ExecutionContext,FNodeReference Node)
```

[Разбор связанной реализации](symbols-0752.md#sym-751128)

<a id="sym-752376"></a>

## UE::StateTree::Debug::TaskTick

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebug.h, строка 128 · prototype

```
void UE::StateTree::Debug::TaskTick(const FStateTreeExecutionContext & ExecutionContext,FNodeReference Node)
```

[Разбор связанной реализации](symbols-0752.md#sym-751129)

<a id="sym-752377"></a>

## UE::StateTree::Debug::TaskExitState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebug.h, строка 129 · prototype

```
void UE::StateTree::Debug::TaskExitState(const FStateTreeExecutionContext & ExecutionContext,FNodeReference Node)
```

[Разбор связанной реализации](symbols-0752.md#sym-751130)

<a id="sym-752378"></a>

## UE::StateTree::Debug::StateUtilityEvaluated

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebug.h, строка 131 · prototype

```
void UE::StateTree::Debug::StateUtilityEvaluated(const FStateTreeExecutionContext & ExecutionContext,FStateTreeStateHandle StateHandle,float Score)
```

[Разбор связанной реализации](symbols-0752.md#sym-751133)

<a id="sym-752379"></a>

## UE::StateTree::Debug::EventSent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebug.h, строка 133 · prototype

```
void UE::StateTree::Debug::EventSent(const FStateTreeMinimalExecutionContext & ExecutionContext,TNotNull<const UStateTree * > StateTree,FGameplayTag Tag,FConstStructView Payload,FName Origin)
```

[Разбор связанной реализации](symbols-0752.md#sym-751131)

<a id="sym-752380"></a>

## UE::StateTree::Debug::EventConsumed

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebug.h, строка 134 · prototype

```
void UE::StateTree::Debug::EventConsumed(const FStateTreeExecutionContext & ExecutionContext,const FStateTreeSharedEvent & Event)
```

[Разбор связанной реализации](symbols-0752.md#sym-751132)

<a id="sym-752381"></a>

## UE::StateTree::Debug::EnterPhase

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebug.h, строка 136 · prototype

```
void UE::StateTree::Debug::EnterPhase(const FStateTreeExecutionContext & ExecutionContext,EStateTreeUpdatePhase Phase,FStateTreeStateHandle StateHandle)
```

[Разбор связанной реализации](symbols-0752.md#sym-751118)

<a id="sym-752382"></a>

## UE::StateTree::Debug::ExitPhase

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebug.h, строка 137 · prototype

```
void UE::StateTree::Debug::ExitPhase(const FStateTreeExecutionContext & ExecutionContext,EStateTreeUpdatePhase Phase,FStateTreeStateHandle StateHandle)
```

[Разбор связанной реализации](symbols-0752.md#sym-751119)

<a id="sym-752383"></a>

## UE::StateTree::Debug::StateEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebug.h, строка 139 · prototype

```
void UE::StateTree::Debug::StateEvent(const FStateTreeExecutionContext & ExecutionContext,FStateTreeStateHandle StateHandle,EStateTreeTraceEventType EventType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751120)

<a id="sym-752384"></a>

## UE::StateTree::Debug::TransitionEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebug.h, строка 141 · prototype

```
void UE::StateTree::Debug::TransitionEvent(const FStateTreeExecutionContext & ExecutionContext,const FStateTreeTransitionSource & TransitionSource,EStateTreeTraceEventType EventType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751121)

<a id="sym-752385"></a>

## UE::StateTreeDebugger::ITraceReader::~ITraceReader

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 34 · prototype

```
UE::StateTreeDebugger::ITraceReader::~ITraceReader()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752386"></a>

## UE::StateTreeDebugger::ITraceReader::GetOrCreateEventCollection

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 35 · prototype

```
FInstanceEventCollection * UE::StateTreeDebugger::ITraceReader::GetOrCreateEventCollection(FStateTreeInstanceDebugId InstanceId)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-752387"></a>

## UE::StateTreeDebugger::ITraceReader::OnTraceEventProcessed

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 36 · function

```
void UE::StateTreeDebugger::ITraceReader::OnTraceEventProcessed(FStateTreeInstanceDebugId InstanceId,const FStateTreeTraceEventVariantType & Event)
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-752388"></a>

## UE::StateTreeDebugger::FTraceFilter::FTraceFilter

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 43 · prototype

```
UE::StateTreeDebugger::FTraceFilter::FTraceFilter()
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-752389"></a>

## UE::StateTreeDebugger::FTraceFilter::FTraceFilter

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 44 · function

```
UE::StateTreeDebugger::FTraceFilter::FTraceFilter(const TNotNull<const UStateTree * > & Asset)
```

AST · строки 44–47

```
45 Инициализирует — : Asset(Asset)
46 Пустое тело функции.
```

<a id="sym-752390"></a>

## UE::StateTreeDebugger::FTraceFilter::FTraceFilter

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 48 · function

```
UE::StateTreeDebugger::FTraceFilter::FTraceFilter(const FStateTreeInstanceDebugId & Instance)
```

AST · строки 48–51

```
49 Инициализирует — : Instance(Instance)
50 Пустое тело функции.
```

<a id="sym-752391"></a>

## UE::StateTreeDebugger::ReadTrace

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 57 · prototype

```
UE_API void UE::StateTreeDebugger::ReadTrace(const TraceServices::IAnalysisSession & Session,const double ScrubTime,TNotNull<ITraceReader * > TraceReader,const FTraceFilter & Filter,double & OutLastTraceReadTime)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 808](symbols-0752.md#sym-751191) · [строка 825](symbols-0752.md#sym-751192)

<a id="sym-752392"></a>

## UE::StateTreeDebugger::ReadTrace

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 64 · prototype

```
UE_API void UE::StateTreeDebugger::ReadTrace(const TraceServices::IAnalysisSession & Session,const TraceServices::IFrameProvider & FrameProvider,const TraceServices::FFrame & Frame,TNotNull<ITraceReader * > TraceReader,const FTraceFilter & Filter,double & OutLastTraceReadTime)
```

[Разбор связанной реализации](symbols-0752.md#sym-751206)

<a id="sym-752393"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 73 · prototype

```
DECLARE_DELEGATE_OneParam(FOnStateTreeDebuggerScrubStateChanged,const UE::StateTreeDebugger::FScrubState & ScrubState)
```

Явное объявление · строки 73–73

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStateTreeDebuggerScrubStateChanged,const UE::StateTreeDebugger::FScrubState & ScrubState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-752394"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 74 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnStateTreeDebuggerBreakpointHit,FStateTreeInstanceDebugId InstanceId,const FStateTreeDebuggerBreakpoint Breakpoint)
```

Явное объявление · строки 74–74

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStateTreeDebuggerBreakpointHit,FStateTreeInstanceDebugId InstanceId,const FStateTreeDebuggerBreakpoint Breakpoint). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-752395"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 75 · prototype

```
DECLARE_DELEGATE_OneParam(FOnStateTreeDebuggerActiveStatesChanges,const FStateTreeTraceActiveStates & ActiveStates)
```

Явное объявление · строки 75–75

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStateTreeDebuggerActiveStatesChanges,const FStateTreeTraceActiveStates & ActiveStates). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-752396"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 76 · prototype

```
DECLARE_DELEGATE_OneParam(FOnStateTreeDebuggerNewInstance,FStateTreeInstanceDebugId InstanceId)
```

Явное объявление · строки 76–76

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStateTreeDebuggerNewInstance,FStateTreeInstanceDebugId InstanceId). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-752397"></a>

## DECLARE_DELEGATE

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 77 · prototype

```
DECLARE_DELEGATE(FOnStateTreeDebuggerNewSession)
```

Явное объявление · строки 77–77

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStateTreeDebuggerNewSession). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-752398"></a>

## DECLARE_DELEGATE

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 80 · prototype

```
DECLARE_DELEGATE(FOnStateTreeDebuggerDebuggedInstanceSet)
```

Явное объявление · строки 80–80

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnStateTreeDebuggerDebuggedInstanceSet). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-752399"></a>

## FStateTreeDebugger::FTraceDescriptor::FTraceDescriptor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 86 · prototype

```
FStateTreeDebugger::FTraceDescriptor::FTraceDescriptor()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752400"></a>

## FStateTreeDebugger::FTraceDescriptor::FTraceDescriptor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 87 · function

```
FStateTreeDebugger::FTraceDescriptor::FTraceDescriptor(const FString & Name,const uint32 Id)
```

AST · строки 87–89

```
87 Инициализирует — : Name(Name), TraceId(Id)
88 Пустое тело функции.
```

<a id="sym-752401"></a>

## FStateTreeDebugger::FTraceDescriptor::operator ==

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 91 · function

```
bool FStateTreeDebugger::FTraceDescriptor::operator ==(const FTraceDescriptor & Other) const
```

Результат определяет оператор == для левого операнда Other.TraceId и правого операнда TraceId.

AST · строки 91–94

```
93 Возвращает Other.TraceId == TraceId
```

<a id="sym-752402"></a>

## FStateTreeDebugger::FTraceDescriptor::operator !=

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 96 · function

```
bool FStateTreeDebugger::FTraceDescriptor::operator !=(const FTraceDescriptor & Other) const
```

AST · строки 96–99

```
98 Возвращает !(Other == *this)
```

<a id="sym-752403"></a>

## FStateTreeDebugger::FTraceDescriptor::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 101 · function

```
bool FStateTreeDebugger::FTraceDescriptor::IsValid() const
```

Результат определяет оператор != для левого операнда TraceId и правого операнда INDEX_NONE.

AST · строки 101–104

```
103 Возвращает TraceId != INDEX_NONE
```

<a id="sym-752404"></a>

## FStateTreeDebugger::FHitBreakpoint::IsSet

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 114 · function

```
bool FStateTreeDebugger::FHitBreakpoint::IsSet() const
```

Результат определяет оператор != для левого операнда Index и правого операнда INDEX_NONE.

AST · строки 114–117

```
116 Возвращает Index != INDEX_NONE
```

<a id="sym-752405"></a>

## FStateTreeDebugger::FHitBreakpoint::Reset

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 118 · function

```
void FStateTreeDebugger::FHitBreakpoint::Reset()
```

AST · строки 118–123

```
120 Записывает в InstanceId значение FStateTreeInstanceDebugId::Invalid
121 Записывает в Time значение 0
122 Записывает в Index значение INDEX_NONE
```

<a id="sym-752406"></a>

## FStateTreeDebugger::FStateTreeDebugger

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 138 · prototype

```
UE_API FStateTreeDebugger::FStateTreeDebugger()
```

[Разбор связанной реализации](symbols-0752.md#sym-751136)

<a id="sym-752407"></a>

## FStateTreeDebugger::~FStateTreeDebugger

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 139 · prototype

```
UE_API FStateTreeDebugger::~FStateTreeDebugger()
```

[Разбор связанной реализации](symbols-0752.md#sym-751140)

<a id="sym-752408"></a>

## FStateTreeDebugger::GetAsset

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 141 · function

```
const UStateTree * FStateTreeDebugger::GetAsset() const
```

Возвращает результат StateTreeAsset.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает StateTreeAsset.Get()
```

<a id="sym-752409"></a>

## FStateTreeDebugger::SetAsset

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 146 · function

```
void FStateTreeDebugger::SetAsset(const UStateTree * Asset)
```

AST · строки 146–150

```
148 Записывает в StateTreeAsset значение Asset
149 Записывает в InstanceRootAsset значение Asset
```

<a id="sym-752410"></a>

## FStateTreeDebugger::SyncToCurrentSessionDuration

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 153 · prototype

```
UE_API void FStateTreeDebugger::SyncToCurrentSessionDuration()
```

[Разбор связанной реализации](symbols-0752.md#sym-751143)

Комментарий исходника

```
Forces a single refresh to latest state. Useful when simulation is paused.
```

<a id="sym-752411"></a>

## FStateTreeDebugger::CanStepBackToPreviousStateWithEvents

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 155 · prototype

```
UE_API bool FStateTreeDebugger::CanStepBackToPreviousStateWithEvents() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751167)

<a id="sym-752412"></a>

## FStateTreeDebugger::StepBackToPreviousStateWithEvents

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 156 · prototype

```
UE_API void FStateTreeDebugger::StepBackToPreviousStateWithEvents()
```

[Разбор связанной реализации](symbols-0752.md#sym-751168)

<a id="sym-752413"></a>

## FStateTreeDebugger::CanStepForwardToNextStateWithEvents

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 158 · prototype

```
UE_API bool FStateTreeDebugger::CanStepForwardToNextStateWithEvents() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751169)

<a id="sym-752414"></a>

## FStateTreeDebugger::StepForwardToNextStateWithEvents

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 159 · prototype

```
UE_API void FStateTreeDebugger::StepForwardToNextStateWithEvents()
```

[Разбор связанной реализации](symbols-0752.md#sym-751170)

<a id="sym-752415"></a>

## FStateTreeDebugger::CanStepBackToPreviousStateChange

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 161 · prototype

```
UE_API bool FStateTreeDebugger::CanStepBackToPreviousStateChange() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751171)

<a id="sym-752416"></a>

## FStateTreeDebugger::StepBackToPreviousStateChange

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 162 · prototype

```
UE_API void FStateTreeDebugger::StepBackToPreviousStateChange()
```

[Разбор связанной реализации](symbols-0752.md#sym-751172)

<a id="sym-752417"></a>

## FStateTreeDebugger::CanStepForwardToNextStateChange

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 164 · prototype

```
UE_API bool FStateTreeDebugger::CanStepForwardToNextStateChange() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751173)

<a id="sym-752418"></a>

## FStateTreeDebugger::StepForwardToNextStateChange

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 165 · prototype

```
UE_API void FStateTreeDebugger::StepForwardToNextStateChange()
```

[Разбор связанной реализации](symbols-0752.md#sym-751174)

<a id="sym-752419"></a>

## FStateTreeDebugger::IsActiveInstance

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 167 · prototype

```
UE_API bool FStateTreeDebugger::IsActiveInstance(double Time,FStateTreeInstanceDebugId InstanceId) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751162)

<a id="sym-752420"></a>

## FStateTreeDebugger::GetInstanceName

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 169 · prototype

```
UE_API FText FStateTreeDebugger::GetInstanceName(FStateTreeInstanceDebugId InstanceId) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751145)

<a id="sym-752421"></a>

## FStateTreeDebugger::GetInstanceDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 170 · prototype

```
UE_API FText FStateTreeDebugger::GetInstanceDescription(FStateTreeInstanceDebugId InstanceId) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751146)

<a id="sym-752422"></a>

## FStateTreeDebugger::SelectInstance

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 172 · prototype

```
UE_API void FStateTreeDebugger::SelectInstance(const FStateTreeInstanceDebugId InstanceId)
```

[Разбор связанной реализации](symbols-0752.md#sym-751147)

<a id="sym-752423"></a>

## FStateTreeDebugger::ClearSelection

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 174 · function

```
void FStateTreeDebugger::ClearSelection()
```

Передаёт управление SelectInstance с аргументами {}. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает SelectInstance({})
```

<a id="sym-752424"></a>

## FStateTreeDebugger::GetSelectedInstanceId

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 179 · function

```
FStateTreeInstanceDebugId FStateTreeDebugger::GetSelectedInstanceId() const
```

AST · строки 179–182

```
181 Возвращает SelectedInstanceId
```

<a id="sym-752425"></a>

## FStateTreeDebugger::GetDescriptor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 184 · prototype

```
UE_API TSharedPtr<const UE::StateTreeDebugger::FInstanceDescriptor> FStateTreeDebugger::GetDescriptor(const FStateTreeInstanceDebugId InstanceId) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751144)

<a id="sym-752426"></a>

## FStateTreeDebugger::GetSelectedDescriptor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 185 · function

```
TSharedPtr<const UE::StateTreeDebugger::FInstanceDescriptor> FStateTreeDebugger::GetSelectedDescriptor() const
```

Возвращает результат GetDescriptor с аргументами SelectedInstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает GetDescriptor(SelectedInstanceId)
```

<a id="sym-752427"></a>

## FStateTreeDebugger::GetInstanceDescriptor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 191 · function

```
const UE::StateTreeDebugger::FInstanceDescriptor * FStateTreeDebugger::GetInstanceDescriptor(const FStateTreeInstanceDebugId InstanceId) const
```

AST · строки 191–194

```
193 Возвращает GetDescriptor(InstanceId).Get()
```

<a id="sym-752428"></a>

## FStateTreeDebugger::GetSelectedInstanceDescriptor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 196 · function

```
const UE::StateTreeDebugger::FInstanceDescriptor * FStateTreeDebugger::GetSelectedInstanceDescriptor() const
```

AST · строки 196–199

```
198 Возвращает GetDescriptor(SelectedInstanceId).Get()
```

<a id="sym-752429"></a>

## FStateTreeDebugger::HasStateBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 201 · prototype

```
UE_API bool FStateTreeDebugger::HasStateBreakpoint(FStateTreeStateHandle StateHandle,EStateTreeBreakpointType BreakpointType) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751175)

<a id="sym-752430"></a>

## FStateTreeDebugger::HasTaskBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 202 · prototype

```
UE_API bool FStateTreeDebugger::HasTaskBreakpoint(FStateTreeIndex16 Index,EStateTreeBreakpointType BreakpointType) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751177)

<a id="sym-752431"></a>

## FStateTreeDebugger::HasTransitionBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 203 · prototype

```
UE_API bool FStateTreeDebugger::HasTransitionBreakpoint(FStateTreeIndex16 Index,EStateTreeBreakpointType BreakpointType) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751179)

<a id="sym-752432"></a>

## FStateTreeDebugger::SetStateBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 204 · prototype

```
UE_API void FStateTreeDebugger::SetStateBreakpoint(FStateTreeStateHandle StateHandle,EStateTreeBreakpointType BreakpointType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751181)

<a id="sym-752433"></a>

## FStateTreeDebugger::SetTransitionBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 205 · prototype

```
UE_API void FStateTreeDebugger::SetTransitionBreakpoint(FStateTreeIndex16 SubIndex,EStateTreeBreakpointType BreakpointType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751182)

<a id="sym-752434"></a>

## FStateTreeDebugger::SetTaskBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 206 · prototype

```
UE_API void FStateTreeDebugger::SetTaskBreakpoint(FStateTreeIndex16 NodeIndex,EStateTreeBreakpointType BreakpointType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751183)

<a id="sym-752435"></a>

## FStateTreeDebugger::ClearBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 207 · prototype

```
UE_API void FStateTreeDebugger::ClearBreakpoint(FStateTreeIndex16 NodeIndex,EStateTreeBreakpointType BreakpointType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751184)

<a id="sym-752436"></a>

## FStateTreeDebugger::ClearAllBreakpoints

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 208 · prototype

```
UE_API void FStateTreeDebugger::ClearAllBreakpoints()
```

[Разбор связанной реализации](symbols-0752.md#sym-751186)

<a id="sym-752437"></a>

## FStateTreeDebugger::NumBreakpoints

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 210 · function

```
int32 FStateTreeDebugger::NumBreakpoints() const
```

Возвращает результат Breakpoints.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает Breakpoints.Num()
```

<a id="sym-752438"></a>

## FStateTreeDebugger::HasHitBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 215 · function

```
bool FStateTreeDebugger::HasHitBreakpoint() const
```

Возвращает результат HitBreakpoint.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает HitBreakpoint.IsSet()
```

<a id="sym-752439"></a>

## FStateTreeDebugger::CanProcessBreakpoints

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 220 · function

```
bool FStateTreeDebugger::CanProcessBreakpoints() const
```

Возвращает результат OnBreakpointHit.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 220–223

```
222 Возвращает OnBreakpointHit.IsBound()
```

<a id="sym-752440"></a>

## FStateTreeDebugger::DescribeTrace

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 225 · prototype

```
UE_API FText FStateTreeDebugger::DescribeTrace(const FTraceDescriptor & TraceDescriptor)
```

[Разбор связанной реализации](symbols-0752.md#sym-751163)

<a id="sym-752441"></a>

## FStateTreeDebugger::DescribeInstance

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 226 · prototype

```
UE_API FText FStateTreeDebugger::DescribeInstance(const UE::StateTreeDebugger::FInstanceDescriptor & StateTreeInstanceDesc)
```

[Разбор связанной реализации](symbols-0752.md#sym-751164)

<a id="sym-752442"></a>

## FStateTreeDebugger::GetEventCollection

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 234 · prototype

```
UE_API const UE::StateTreeDebugger::FInstanceEventCollection & FStateTreeDebugger::GetEventCollection(FStateTreeInstanceDebugId InstanceId) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751198)

Комментарий исходника

```
Finds and returns the event collection associated to a given instance Id.
An invalid empty collection is returned if not found (IsValid needs to be called).
@param InstanceId Id of the instance for which the event collection is returned. 
@return Event collection associated to the provided Id or an invalid one if not found.
```

<a id="sym-752443"></a>

## FStateTreeDebugger::ResetEventCollections

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 237 · prototype

```
UE_API void FStateTreeDebugger::ResetEventCollections()
```

[Разбор связанной реализации](symbols-0752.md#sym-751200)

Комментарий исходника

```
Clears events from all instances.
```

<a id="sym-752444"></a>

## FStateTreeDebugger::GetLastProcessedRecordedWorldTime

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 240 · function

```
double FStateTreeDebugger::GetLastProcessedRecordedWorldTime() const
```

AST · строки 240–243

```
242 Возвращает LastProcessedRecordedWorldTime
```

<a id="sym-752445"></a>

## FStateTreeDebugger::GetRecordingDuration

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 246 · function

```
double FStateTreeDebugger::GetRecordingDuration() const
```

Возвращает результат GetLastProcessedRecordedWorldTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–249

```
248 Возвращает GetLastProcessedRecordedWorldTime()
```

<a id="sym-752446"></a>

## FStateTreeDebugger::GetAnalysisDuration

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 252 · function

```
double FStateTreeDebugger::GetAnalysisDuration() const
```

AST · строки 252–255

```
254 Возвращает AnalysisDuration
```

<a id="sym-752447"></a>

## FStateTreeDebugger::GetScrubTime

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 258 · function

```
double FStateTreeDebugger::GetScrubTime() const
```

Возвращает результат ScrubState.GetScrubTime без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает ScrubState.GetScrubTime()
```

<a id="sym-752448"></a>

## FStateTreeDebugger::SetScrubTime

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 263 · prototype

```
UE_API void FStateTreeDebugger::SetScrubTime(double ScrubTime)
```

[Разбор связанной реализации](symbols-0752.md#sym-751161)

<a id="sym-752449"></a>

## FStateTreeDebugger::GetLiveTraces

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 265 · prototype

```
UE_API void FStateTreeDebugger::GetLiveTraces(TArray<FTraceDescriptor> & OutTraceDescriptors) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751156)

<a id="sym-752450"></a>

## FStateTreeDebugger::RequestAnalysisOfEditorSession

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 271 · prototype

```
UE_API bool FStateTreeDebugger::RequestAnalysisOfEditorSession()
```

[Разбор связанной реализации](symbols-0752.md#sym-751150)

Комментарий исходника

```
Queue a request to auto start an analysis session on the next available live trace.
@return True if connection was successfully requested or was able to use active trace, false otherwise.
```

<a id="sym-752451"></a>

## FStateTreeDebugger::IsAnalyzingEditorSession

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 272 · function

```
bool FStateTreeDebugger::IsAnalyzingEditorSession() const
```

AST · строки 272–277

```
274 Возвращает AnalysisTransitionType == EAnalysisTransitionType::NoneToEditor || AnalysisTransitionType == EAnalysisTransitionType::EditorToEditor || AnalysisTransitionType == EAnalysisTransitionType::SelectedToEditor
```

<a id="sym-752452"></a>

## FStateTreeDebugger::WasAnalyzingEditorSession

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 279 · function

```
bool FStateTreeDebugger::WasAnalyzingEditorSession() const
```

AST · строки 279–283

```
281 Возвращает AnalysisTransitionType == EAnalysisTransitionType::EditorToSelected || AnalysisTransitionType == EAnalysisTransitionType::EditorToEditor
```

<a id="sym-752453"></a>

## FStateTreeDebugger::IsAnalysisSessionActive

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 288 · function

```
bool FStateTreeDebugger::IsAnalysisSessionActive() const
```

AST · строки 288–291

```
290 Возвращает bSessionAnalysisActive
```

<a id="sym-752454"></a>

## FStateTreeDebugger::IsAnalysisSessionPaused

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 297 · function

```
bool FStateTreeDebugger::IsAnalysisSessionPaused() const
```

AST · строки 297–300

```
299 Возвращает bSessionAnalysisPaused
```

<a id="sym-752455"></a>

## FStateTreeDebugger::GetAnalysisSession

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 302 · prototype

```
UE_API const TraceServices::IAnalysisSession * FStateTreeDebugger::GetAnalysisSession() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751187)

<a id="sym-752456"></a>

## FStateTreeDebugger::RequestSessionAnalysis

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 310 · prototype

```
UE_API bool FStateTreeDebugger::RequestSessionAnalysis(const FTraceDescriptor & TraceDescriptor)
```

[Разбор связанной реализации](symbols-0752.md#sym-751188)

Комментарий исходника

```
Tries to start an analysis for a given trace descriptor.
On success this method will execute the OnNewSession delegate.
@param TraceDescriptor Descriptor of the trace that needs to be analyzed
@return True if analysis was successfully started, false otherwise.
```

<a id="sym-752457"></a>

## FStateTreeDebugger::PauseSessionAnalysis

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 312 · function

```
void FStateTreeDebugger::PauseSessionAnalysis()
```

Выполняет присваивание bSessionAnalysisPaused из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 312–315

```
314 Записывает в bSessionAnalysisPaused значение true
```

<a id="sym-752458"></a>

## FStateTreeDebugger::ResumeSessionAnalysis

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 317 · function

```
void FStateTreeDebugger::ResumeSessionAnalysis()
```

AST · строки 317–321

```
319 Записывает в bSessionAnalysisPaused значение false
320 Вызывает HitBreakpoint.Reset()
```

<a id="sym-752459"></a>

## FStateTreeDebugger::StopSessionAnalysis

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 323 · prototype

```
UE_API void FStateTreeDebugger::StopSessionAnalysis()
```

[Разбор связанной реализации](symbols-0752.md#sym-751142)

<a id="sym-752460"></a>

## FStateTreeDebugger::GetSelectedTraceDescriptor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 325 · function

```
FTraceDescriptor FStateTreeDebugger::GetSelectedTraceDescriptor() const
```

AST · строки 325–328

```
327 Возвращает ActiveSessionTraceDescriptor
```

<a id="sym-752461"></a>

## FStateTreeDebugger::GetSelectedTraceDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 330 · prototype

```
UE_API FText FStateTreeDebugger::GetSelectedTraceDescription() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751160)

<a id="sym-752462"></a>

## FStateTreeDebugger::GetSessionInstances

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 333 · prototype

```
UE_API void FStateTreeDebugger::GetSessionInstances(TArray<UE::StateTreeDebugger::FInstanceDescriptor> & OutInstances) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751148)

<a id="sym-752463"></a>

## FStateTreeDebugger::GetSessionInstanceDescriptors

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 334 · prototype

```
UE_API void FStateTreeDebugger::GetSessionInstanceDescriptors(TArray<const TSharedRef<const UE::StateTreeDebugger::FInstanceDescriptor>> & OutInstances) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751149)

<a id="sym-752464"></a>

## FStateTreeDebugger::Tick

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 349 · prototype

```
void FStateTreeDebugger::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0752.md#sym-751141)

<a id="sym-752465"></a>

## FStateTreeDebugger::IsTickable

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 351 · function

```
bool FStateTreeDebugger::IsTickable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 351–354

```
353 Возвращает true
```

<a id="sym-752466"></a>

## FStateTreeDebugger::IsTickableWhenPaused

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 356 · function

```
bool FStateTreeDebugger::IsTickableWhenPaused() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 356–359

```
358 Возвращает true
```

<a id="sym-752467"></a>

## FStateTreeDebugger::IsTickableInEditor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 361 · function

```
bool FStateTreeDebugger::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 361–364

```
363 Возвращает true
```

<a id="sym-752468"></a>

## FStateTreeDebugger::GetStatId

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 366 · function

```
TStatId FStateTreeDebugger::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FStateTreeDebugger, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 366–369

```
368 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FStateTreeDebugger, STATGROUP_Tickables)
```

<a id="sym-752469"></a>

## FStateTreeDebugger::GetMutableEventCollection

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 373 · prototype

```
UE::StateTreeDebugger::FInstanceEventCollection * FStateTreeDebugger::GetMutableEventCollection(const FStateTreeInstanceDebugId InstanceId)
```

[Разбор связанной реализации](symbols-0752.md#sym-751199)

<a id="sym-752470"></a>

## FStateTreeDebugger::UpdateAnalysisTransitionType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 395 · prototype

```
void FStateTreeDebugger::UpdateAnalysisTransitionType(EAnalysisSourceType SourceType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751189)

<a id="sym-752471"></a>

## FStateTreeDebugger::ReadTrace

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 397 · prototype

```
void FStateTreeDebugger::ReadTrace(double ScrubTime)
```

[Разбор связанной реализации](symbols-0752.md#sym-751192)

<a id="sym-752472"></a>

## FStateTreeDebugger::ReadTrace

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 398 · prototype

```
void FStateTreeDebugger::ReadTrace(uint64 FrameIndex)
```

[Разбор связанной реализации](symbols-0752.md#sym-751191)

<a id="sym-752473"></a>

## FStateTreeDebugger::GetOrCreateEventCollection

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 401 · prototype

```
UE::StateTreeDebugger::FInstanceEventCollection * FStateTreeDebugger::GetOrCreateEventCollection(FStateTreeInstanceDebugId InstanceId)
```

[Разбор связанной реализации](symbols-0752.md#sym-751195)

Комментарий исходника

```
~ Begin UE::StateTreeDebugger::ITraceReader interface
```

<a id="sym-752474"></a>

## FStateTreeDebugger::OnTraceEventProcessed

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 402 · prototype

```
void FStateTreeDebugger::OnTraceEventProcessed(FStateTreeInstanceDebugId InstanceId,const FStateTreeTraceEventVariantType & Event)
```

[Разбор связанной реализации](symbols-0752.md#sym-751196)

<a id="sym-752475"></a>

## FStateTreeDebugger::EvaluateBreakpoints

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 411 · prototype

```
bool FStateTreeDebugger::EvaluateBreakpoints(FStateTreeInstanceDebugId InstanceId,const FStateTreeTraceEventVariantType & Event)
```

[Разбор связанной реализации](symbols-0752.md#sym-751194)

Комментарий исходника

```
Tests event for given instance id against breakpoints.
@param InstanceId Id of the statetree instance that produces the event.
@param Event The event received from the instance.
@return True if a breakpoint has been it, false otherwise.
```

<a id="sym-752476"></a>

## FStateTreeDebugger::SendNotifications

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 413 · prototype

```
void FStateTreeDebugger::SendNotifications()
```

[Разбор связанной реализации](symbols-0752.md#sym-751193)

<a id="sym-752477"></a>

## FStateTreeDebugger::SetActiveStates

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 415 · prototype

```
void FStateTreeDebugger::SetActiveStates(const FStateTreeTraceActiveStates & NewActiveStates)
```

[Разбор связанной реализации](symbols-0752.md#sym-751165)

<a id="sym-752478"></a>

## FStateTreeDebugger::RequestAnalysisOfLatestTrace

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 421 · prototype

```
void FStateTreeDebugger::RequestAnalysisOfLatestTrace()
```

[Разбор связанной реализации](symbols-0752.md#sym-751152)

Комментарий исходника

```
Request an analysis session on the latest next available live trace.
This will replace the current analysis session if any.
```

<a id="sym-752479"></a>

## FStateTreeDebugger::TryStartNewLiveSessionAnalysis

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 429 · prototype

```
bool FStateTreeDebugger::TryStartNewLiveSessionAnalysis(float RetryPollingDuration)
```

[Разбор связанной реализации](symbols-0752.md#sym-751153)

Комментарий исходника

```
Looks for a new live traces to start an analysis session.
On failure, if 'RetryPollingDuration is > 0', will retry connecting every frame for 'RetryPollingDuration' seconds 
@param RetryPollingDuration - On failure, how many seconds to retry connecting during FStateTreeDebugger::Tick
@return True if the analysis was successfully started; false otherwise.
```

<a id="sym-752480"></a>

## FStateTreeDebugger::StartSessionAnalysis

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 431 · prototype

```
bool FStateTreeDebugger::StartSessionAnalysis(const FTraceDescriptor & TraceDescriptor)
```

[Разбор связанной реализации](symbols-0752.md#sym-751154)

<a id="sym-752481"></a>

## FStateTreeDebugger::SetScrubStateCollection

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 433 · prototype

```
void FStateTreeDebugger::SetScrubStateCollection(const UE::StateTreeDebugger::FInstanceEventCollection * Collection)
```

[Разбор связанной реализации](symbols-0752.md#sym-751155)

<a id="sym-752482"></a>

## FStateTreeDebugger::RefreshActiveStates

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 439 · prototype

```
void FStateTreeDebugger::RefreshActiveStates()
```

[Разбор связанной реализации](symbols-0752.md#sym-751166)

Комментарий исходника

```
Recompute index of the span that contains the active states change event and update the active states.
This method handles unselected instances in which case it will reset the active states and set the span index to INDEX_NONE
```

<a id="sym-752483"></a>

## FStateTreeDebugger::GetStoreClient

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 441 · prototype

```
UE::Trace::FStoreClient * FStateTreeDebugger::GetStoreClient() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751190)

<a id="sym-752484"></a>

## FStateTreeDebugger::UpdateMetadata

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebugger.h, строка 443 · prototype

```
void FStateTreeDebugger::UpdateMetadata(FTraceDescriptor & TraceDescriptor) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751157)

<a id="sym-752485"></a>

## UE::StateTreeDebugger::FFrameSpan::FFrameSpan

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 40 · prototype

```
UE::StateTreeDebugger::FFrameSpan::FFrameSpan()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752486"></a>

## UE::StateTreeDebugger::FFrameSpan::FFrameSpan

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 41 · function

```
UE::StateTreeDebugger::FFrameSpan::FFrameSpan(const TraceServices::FFrame & Frame,const double RecordingWorldTime,const int32 EventIdx)
```

AST · строки 41–46

```
42 Инициализирует — : Frame(Frame) , WorldTime(RecordingWorldTime) , EventIdx(EventIdx)
45 Пустое тело функции.
```

<a id="sym-752487"></a>

## UE::StateTreeDebugger::FFrameSpan::GetWorldTimeStart

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 48 · function

```
double UE::StateTreeDebugger::FFrameSpan::GetWorldTimeStart() const
```

AST · строки 48–48

```
48 Возвращает WorldTime
```

<a id="sym-752488"></a>

## UE::StateTreeDebugger::FFrameSpan::GetWorldTimeEnd

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 49 · function

```
double UE::StateTreeDebugger::FFrameSpan::GetWorldTimeEnd() const
```

AST · строки 49–49

```
49 Возвращает WorldTime + (Frame.EndTime - Frame.StartTime)
```

<a id="sym-752489"></a>

## UE::StateTreeDebugger::FInstanceDescriptor::FInstanceDescriptor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 67 · prototype

```
UE::StateTreeDebugger::FInstanceDescriptor::FInstanceDescriptor()
```

Явное объявление · строки 67–67

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752490"></a>

## UE::StateTreeDebugger::FInstanceDescriptor::FInstanceDescriptor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 68 · prototype

```
UE_API UE::StateTreeDebugger::FInstanceDescriptor::FInstanceDescriptor(const UStateTree * InStateTree,const FStateTreeInstanceDebugId InId,const FString & InName,const TRange<double> & InLifetime)
```

[Разбор связанной реализации](symbols-0752.md#sym-751209)

<a id="sym-752491"></a>

## UE::StateTreeDebugger::FInstanceDescriptor::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 70 · prototype

```
UE_API bool UE::StateTreeDebugger::FInstanceDescriptor::IsValid() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751210)

<a id="sym-752492"></a>

## UE::StateTreeDebugger::FInstanceDescriptor::operator ==

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 72 · function

```
bool UE::StateTreeDebugger::FInstanceDescriptor::operator ==(const FInstanceDescriptor & Other) const
```

AST · строки 72–75

```
74 Возвращает StateTree == Other.StateTree && Id == Other.Id
```

<a id="sym-752493"></a>

## UE::StateTreeDebugger::FInstanceDescriptor::operator !=

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 77 · function

```
bool UE::StateTreeDebugger::FInstanceDescriptor::operator !=(const FInstanceDescriptor & Other) const
```

AST · строки 77–80

```
79 Возвращает !(*this == Other)
```

<a id="sym-752494"></a>

## UE::StateTreeDebugger::FInstanceDescriptor::IsInstanceActive

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 83 · function

```
bool UE::StateTreeDebugger::FInstanceDescriptor::IsInstanceActive() const
```

AST · строки 83–86

```
85 Возвращает Lifetime.GetUpperBoundValue() == ActiveInstanceEndTime
```

<a id="sym-752495"></a>

## UE::StateTreeDebugger::LexToString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 88 · function

```
FString UE::StateTreeDebugger::LexToString(const FInstanceDescriptor & InstanceDesc)
```

AST · строки 88–94

```
90 Возвращает FString::Printf(TEXT("%s | %s | %s"), *GetNameSafe(InstanceDesc.StateTree.Get()), *LexToString(InstanceDesc.Id), *InstanceDesc.Name)
```

<a id="sym-752496"></a>

## UE::StateTreeDebugger::GetTypeHash

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 96 · function

```
uint32 UE::StateTreeDebugger::GetTypeHash(const FInstanceDescriptor & Desc)
```

Возвращает результат GetTypeHash с аргументами Desc.Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает GetTypeHash(Desc.Id)
```

<a id="sym-752497"></a>

## UE::StateTreeDebugger::FInstanceEventCollection::FInstanceEventCollection

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 115 · prototype

```
UE::StateTreeDebugger::FInstanceEventCollection::FInstanceEventCollection()
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752498"></a>

## UE::StateTreeDebugger::FInstanceEventCollection::FInstanceEventCollection

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 116 · function

```
UE::StateTreeDebugger::FInstanceEventCollection::FInstanceEventCollection(const FStateTreeInstanceDebugId & InstanceId)
```

AST · строки 116–119

```
117 Инициализирует — : InstanceId(InstanceId)
118 Пустое тело функции.
```

<a id="sym-752499"></a>

## UE::StateTreeDebugger::operator ==

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 121 · function

```
bool UE::StateTreeDebugger::operator ==(const FInstanceEventCollection & Lhs,const FInstanceEventCollection & RHS)
```

Результат определяет оператор == для левого операнда Lhs.InstanceId и правого операнда RHS.InstanceId.

AST · строки 121–124

```
123 Возвращает Lhs.InstanceId == RHS.InstanceId
```

<a id="sym-752500"></a>

## UE::StateTreeDebugger::operator !=

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 126 · function

```
bool UE::StateTreeDebugger::operator !=(const FInstanceEventCollection & Lhs,const FInstanceEventCollection & RHS)
```

AST · строки 126–129

```
128 Возвращает !(Lhs == RHS)
```

<a id="sym-752501"></a>

## UE::StateTreeDebugger::FInstanceEventCollection::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 131 · function

```
bool UE::StateTreeDebugger::FInstanceEventCollection::IsValid() const
```

Возвращает результат InstanceId.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает InstanceId.IsValid()
```

<a id="sym-752502"></a>

## UE::StateTreeDebugger::FInstanceEventCollection::IsInvalid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 136 · function

```
bool UE::StateTreeDebugger::FInstanceEventCollection::IsInvalid() const
```

AST · строки 136–139

```
138 Возвращает !IsValid()
```

<a id="sym-752503"></a>

## UE::StateTreeDebugger::FInstanceEventCollection::FActiveStatesChangePair::FActiveStatesChangePair

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 143 · function

```
UE::StateTreeDebugger::FInstanceEventCollection::FActiveStatesChangePair::FActiveStatesChangePair(const int32 SpanIndex,const int32 EventIndex)
```

AST · строки 143–147

```
144 Инициализирует — : SpanIndex(SpanIndex) , EventIndex(EventIndex)
146 Пустое тело функции.
```

<a id="sym-752504"></a>

## UE::StateTreeDebugger::FInstanceEventCollection::FContiguousTraceInfo::FContiguousTraceInfo

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 155 · function

```
UE::StateTreeDebugger::FInstanceEventCollection::FContiguousTraceInfo::FContiguousTraceInfo(int32 LastSpanIndex)
```

AST · строки 155–158

```
156 Инициализирует — : LastSpanIndex(LastSpanIndex)
157 Пустое тело функции.
```

<a id="sym-752505"></a>

## UE::StateTreeDebugger::FScrubState::FScrubState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 189 · prototype

```
UE::StateTreeDebugger::FScrubState::FScrubState()
```

Явное объявление · строки 189–189

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752506"></a>

## UE::StateTreeDebugger::FScrubState::FScrubState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 190 · function

```
UE::StateTreeDebugger::FScrubState::FScrubState(const FInstanceEventCollection * EventCollection)
```

AST · строки 190–193

```
191 Инициализирует — : EventCollection(EventCollection)
192 Пустое тело функции.
```

<a id="sym-752507"></a>

## UE::StateTreeDebugger::FScrubState::FScrubState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 195 · function

```
UE::StateTreeDebugger::FScrubState::FScrubState(const TArray<FInstanceEventCollection> & EventCollections)
```

AST · строки 195–197

```
196 Пустое тело функции.
```

<a id="sym-752508"></a>

## UE::StateTreeDebugger::FScrubState::GetEventCollectionIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 200 · function

```
int32 UE::StateTreeDebugger::FScrubState::GetEventCollectionIndex() const
```

AST · строки 200–203

```
202 Возвращает INDEX_NONE
```

<a id="sym-752509"></a>

## UE::StateTreeDebugger::FScrubState::SetEventCollectionIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 206 · function

```
void UE::StateTreeDebugger::FScrubState::SetEventCollectionIndex(const int32 InEventCollectionIndex)
```

AST · строки 206–208

```
207 Пустое тело функции.
```

<a id="sym-752510"></a>

## UE::StateTreeDebugger::FScrubState::SetEventCollection

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 211 · prototype

```
UE_API void UE::StateTreeDebugger::FScrubState::SetEventCollection(const FInstanceEventCollection * InEventCollection)
```

[Разбор связанной реализации](symbols-0752.md#sym-751213)

Комментарий исходника

```
Assigns a new collection and updates internal indices for current scrub time.
```

<a id="sym-752511"></a>

## UE::StateTreeDebugger::FScrubState::GetFrameSpanIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 214 · function

```
int32 UE::StateTreeDebugger::FScrubState::GetFrameSpanIndex() const
```

AST · строки 214–217

```
216 Возвращает FrameSpanIndex
```

<a id="sym-752512"></a>

## UE::StateTreeDebugger::FScrubState::GetActiveStatesIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 220 · function

```
int32 UE::StateTreeDebugger::FScrubState::GetActiveStatesIndex() const
```

AST · строки 220–223

```
222 Возвращает ActiveStatesIndex
```

<a id="sym-752513"></a>

## UE::StateTreeDebugger::FScrubState::GetScrubTime

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 226 · function

```
double UE::StateTreeDebugger::FScrubState::GetScrubTime() const
```

AST · строки 226–229

```
228 Возвращает ScrubTime
```

<a id="sym-752514"></a>

## UE::StateTreeDebugger::FScrubState::SetScrubTime

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 237 · prototype

```
UE_API bool UE::StateTreeDebugger::FScrubState::SetScrubTime(double NewScrubTime,bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-0752.md#sym-751211)

Комментарий исходника

```
Updates internal indices based on the new time.
@param NewScrubTime The new scrub time to use to update all internal indices
@param bForceRefresh Whether to force update of internal indices regardless if the current stored scrub time is the same as the provided one
@return true if values were updated; false otherwise (i.e. no changes)
```

<a id="sym-752515"></a>

## UE::StateTreeDebugger::FScrubState::IsInBounds

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 243 · function

```
bool UE::StateTreeDebugger::FScrubState::IsInBounds() const
```

Результат определяет оператор == для левого операнда ScrubTimeBoundState и правого операнда EScrubTimeBoundState::InBounds.

AST · строки 243–246

```
245 Возвращает ScrubTimeBoundState == EScrubTimeBoundState::InBounds
```

<a id="sym-752516"></a>

## UE::StateTreeDebugger::FScrubState::IsPointingToValidActiveStates

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 252 · function

```
bool UE::StateTreeDebugger::FScrubState::IsPointingToValidActiveStates() const
```

AST · строки 252–255

```
254 Возвращает EventCollection != nullptr && ActiveStatesIndex != INDEX_NONE
```

<a id="sym-752517"></a>

## UE::StateTreeDebugger::FScrubState::HasPreviousFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 258 · prototype

```
UE_API bool UE::StateTreeDebugger::FScrubState::HasPreviousFrame() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751216)

Комментарий исходника

```
Indicates if there is a frame before with events.
```

<a id="sym-752518"></a>

## UE::StateTreeDebugger::FScrubState::GotoPreviousFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 265 · prototype

```
UE_API double UE::StateTreeDebugger::FScrubState::GotoPreviousFrame()
```

[Разбор связанной реализации](symbols-0752.md#sym-751217)

Комментарий исходника

```
Set scrubbing info using the previous frame with events.
HasPreviousFrame must be used to validate that this method can be called otherwise some checks might fail.
@return Adjusted scrub time
```

<a id="sym-752519"></a>

## UE::StateTreeDebugger::FScrubState::HasNextFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 268 · prototype

```
UE_API bool UE::StateTreeDebugger::FScrubState::HasNextFrame() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751218)

Комментарий исходника

```
Indicates if there is a frame after with events.
```

<a id="sym-752520"></a>

## UE::StateTreeDebugger::FScrubState::GotoNextFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 275 · prototype

```
UE_API double UE::StateTreeDebugger::FScrubState::GotoNextFrame()
```

[Разбор связанной реализации](symbols-0752.md#sym-751219)

Комментарий исходника

```
Set scrubbing info using the next frame with events.
HasPreviousFrame must be used to validate that this method can be called otherwise some checks might fail.
@return Adjusted scrub time
```

<a id="sym-752521"></a>

## UE::StateTreeDebugger::FScrubState::HasPreviousActiveStates

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 278 · prototype

```
UE_API bool UE::StateTreeDebugger::FScrubState::HasPreviousActiveStates() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751220)

Комментарий исходника

```
Indicates if there is a frame before where the StateTree has a different list of active states.
```

<a id="sym-752522"></a>

## UE::StateTreeDebugger::FScrubState::GotoPreviousActiveStates

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 285 · prototype

```
UE_API double UE::StateTreeDebugger::FScrubState::GotoPreviousActiveStates()
```

[Разбор связанной реализации](symbols-0752.md#sym-751221)

Комментарий исходника

```
Set scrubbing info using the previous frame where the StateTree has a different list of active states.
HasPreviousActiveStates must be used to validate that this method can be called otherwise some checks might fail.
@return Adjusted scrub time
```

<a id="sym-752523"></a>

## UE::StateTreeDebugger::FScrubState::HasNextActiveStates

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 288 · prototype

```
UE_API bool UE::StateTreeDebugger::FScrubState::HasNextActiveStates() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751222)

Комментарий исходника

```
Indicates if there is a frame after where the StateTree has a different list of active states.
```

<a id="sym-752524"></a>

## UE::StateTreeDebugger::FScrubState::GotoNextActiveStates

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 295 · prototype

```
UE_API double UE::StateTreeDebugger::FScrubState::GotoNextActiveStates()
```

[Разбор связанной реализации](symbols-0752.md#sym-751223)

Комментарий исходника

```
Set scrubbing info using the next frame where the StateTree has a different list of active states.
HasNextActiveStates must be used to validate that this method can be called otherwise some checks might fail.
@return Adjusted scrub time
```

<a id="sym-752525"></a>

## UE::StateTreeDebugger::FScrubState::GetEventCollection

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 302 · prototype

```
UE_API const FInstanceEventCollection & UE::StateTreeDebugger::FScrubState::GetEventCollection() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751224)

Комментарий исходника

```
Returns the event collection associated.
An invalid empty collection is returned if no collection was set (IsValid needs to be called).
@return Event collection set or an invalid one if not set.
```

<a id="sym-752526"></a>

## UE::StateTreeDebugger::FScrubState::SetFrameSpanIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 316 · prototype

```
UE_API void UE::StateTreeDebugger::FScrubState::SetFrameSpanIndex(int32 NewFrameSpanIndex)
```

[Разбор связанной реализации](symbols-0752.md#sym-751214)

<a id="sym-752527"></a>

## UE::StateTreeDebugger::FScrubState::SetActiveStatesIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 317 · prototype

```
UE_API void UE::StateTreeDebugger::FScrubState::SetActiveStatesIndex(int32 NewActiveStatesIndex)
```

[Разбор связанной реализации](symbols-0752.md#sym-751215)

<a id="sym-752528"></a>

## UE::StateTreeDebugger::FScrubState::UpdateActiveStatesIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 318 · prototype

```
UE_API void UE::StateTreeDebugger::FScrubState::UpdateActiveStatesIndex(int32 SpanIndex)
```

[Разбор связанной реализации](symbols-0752.md#sym-751225)

<a id="sym-752529"></a>

## FStateTreeDebuggerBreakpoint::FStateTreeTaskIndex::FStateTreeTaskIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 335 · prototype

```
FStateTreeDebuggerBreakpoint::FStateTreeTaskIndex::FStateTreeTaskIndex()
```

Явное объявление · строки 335–335

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752530"></a>

## FStateTreeDebuggerBreakpoint::FStateTreeTaskIndex::FStateTreeTaskIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 336 · function

```
FStateTreeDebuggerBreakpoint::FStateTreeTaskIndex::FStateTreeTaskIndex(const FStateTreeIndex16 & Index)
```

AST · строки 336–339

```
337 Инициализирует — : Index(Index)
338 Пустое тело функции.
```

<a id="sym-752531"></a>

## FStateTreeDebuggerBreakpoint::FStateTreeTransitionIndex::FStateTreeTransitionIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 346 · prototype

```
FStateTreeDebuggerBreakpoint::FStateTreeTransitionIndex::FStateTreeTransitionIndex()
```

Явное объявление · строки 346–346

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752532"></a>

## FStateTreeDebuggerBreakpoint::FStateTreeTransitionIndex::FStateTreeTransitionIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 347 · function

```
FStateTreeDebuggerBreakpoint::FStateTreeTransitionIndex::FStateTreeTransitionIndex(const FStateTreeIndex16 & Index)
```

AST · строки 347–350

```
348 Инициализирует — : Index(Index)
349 Пустое тело функции.
```

<a id="sym-752533"></a>

## FStateTreeDebuggerBreakpoint::FStateTreeDebuggerBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 356 · prototype

```
FStateTreeDebuggerBreakpoint::FStateTreeDebuggerBreakpoint()
```

[Разбор связанной реализации](symbols-0752.md#sym-751227)

<a id="sym-752534"></a>

## FStateTreeDebuggerBreakpoint::FStateTreeDebuggerBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 357 · prototype

```
FStateTreeDebuggerBreakpoint::FStateTreeDebuggerBreakpoint(const FStateTreeStateHandle StateHandle,const EStateTreeBreakpointType BreakpointType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751228)

<a id="sym-752535"></a>

## FStateTreeDebuggerBreakpoint::FStateTreeDebuggerBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 358 · prototype

```
FStateTreeDebuggerBreakpoint::FStateTreeDebuggerBreakpoint(const FStateTreeTaskIndex Index,const EStateTreeBreakpointType BreakpointType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751229)

<a id="sym-752536"></a>

## FStateTreeDebuggerBreakpoint::FStateTreeDebuggerBreakpoint

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 359 · prototype

```
FStateTreeDebuggerBreakpoint::FStateTreeDebuggerBreakpoint(const FStateTreeTransitionIndex Index,const EStateTreeBreakpointType BreakpointType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751230)

<a id="sym-752537"></a>

## FStateTreeDebuggerBreakpoint::IsMatchingEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 361 · prototype

```
UE_API bool FStateTreeDebuggerBreakpoint::IsMatchingEvent(const FStateTreeTraceEventVariantType & Event) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751231)

<a id="sym-752538"></a>

## FStateTreeDebuggerBreakpoint::GetMatchingEventType

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeDebuggerTypes.h, строка 368 · prototype

```
EStateTreeTraceEventType FStateTreeDebuggerBreakpoint::GetMatchingEventType(EStateTreeBreakpointType BreakpointType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751233)

<a id="sym-752539"></a>

## UE::StateTree::Debug::FRuntimeValidation::FRuntimeValidation

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeRuntimeValidation.h, строка 30 · prototype

```
UE::StateTree::Debug::FRuntimeValidation::FRuntimeValidation()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752540"></a>

## UE::StateTree::Debug::FRuntimeValidation::FRuntimeValidation

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeRuntimeValidation.h, строка 33 · prototype

```
UE::StateTree::Debug::FRuntimeValidation::FRuntimeValidation(TNotNull<FRuntimeValidationInstanceData * > Instance)
```

[Разбор связанной реализации](symbols-0752.md#sym-751244)

<a id="sym-752541"></a>

## UE::StateTree::Debug::FRuntimeValidation::GetInstanceData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeRuntimeValidation.h, строка 34 · prototype

```
FRuntimeValidationInstanceData * UE::StateTree::Debug::FRuntimeValidation::GetInstanceData() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751245)

<a id="sym-752542"></a>

## UE::StateTree::Debug::FRuntimeValidation::SetContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeRuntimeValidation.h, строка 38 · prototype

```
void UE::StateTree::Debug::FRuntimeValidation::SetContext(TNotNull<const UObject * > Owner,TNotNull<const UStateTree * > StateTree,bool bInstanceDataWriteAccessAcquired) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751246)

Комментарий исходника

```
Set the Owner of the data
```

<a id="sym-752543"></a>

## UE::StateTreeTrace::FNodeCustomDebugData::FNodeCustomDebugData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 45 · prototype

```
UE::StateTreeTrace::FNodeCustomDebugData::FNodeCustomDebugData()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752544"></a>

## UE::StateTreeTrace::FNodeCustomDebugData::FNodeCustomDebugData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 47 · function

```
UE::StateTreeTrace::FNodeCustomDebugData::FNodeCustomDebugData(FStringView TraceDebuggerString,const EMergePolicy MergePolicy)
```

AST · строки 47–50

```
47 Инициализирует — : TraceDebuggerString(TraceDebuggerString) , MergePolicy(MergePolicy)
49 Пустое тело функции.
```

<a id="sym-752545"></a>

## UE::StateTreeTrace::FNodeCustomDebugData::FNodeCustomDebugData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 52 · function

```
UE::StateTreeTrace::FNodeCustomDebugData::FNodeCustomDebugData(FNodeCustomDebugData && Other)
```

AST · строки 52–57

```
53 Инициализирует — : TraceDebuggerString(MoveTemp(Other.TraceDebuggerString)) , MergePolicy(Other.MergePolicy)
56 Вызывает Other.Reset()
```

<a id="sym-752546"></a>

## UE::StateTreeTrace::FNodeCustomDebugData::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 59 · function

```
FNodeCustomDebugData & UE::StateTreeTrace::FNodeCustomDebugData::operator =(FNodeCustomDebugData && Other)
```

Границы Ctags · строки 59–69

```
61 Если (this == &Other)
63   Возвращает *this
65 Записывает в TraceDebuggerString значение MoveTemp(Other.TraceDebuggerString)
66 Записывает в MergePolicy значение Other.MergePolicy
67 Вызывает Other.Reset()
68 Возвращает *this
```

<a id="sym-752547"></a>

## UE::StateTreeTrace::FNodeCustomDebugData::IsSet

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 71 · function

```
bool UE::StateTreeTrace::FNodeCustomDebugData::IsSet() const
```

AST · строки 71–74

```
73 Возвращает MergePolicy != EMergePolicy::Unset && !TraceDebuggerString.IsEmpty()
```

<a id="sym-752548"></a>

## UE::StateTreeTrace::FNodeCustomDebugData::Reset

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 76 · function

```
void UE::StateTreeTrace::FNodeCustomDebugData::Reset()
```

AST · строки 76–80

```
78 Вызывает TraceDebuggerString.Reset()
79 Записывает в MergePolicy значение EMergePolicy::Unset
```

<a id="sym-752549"></a>

## UE::StateTreeTrace::FNodeCustomDebugData::ShouldOverrideDataView

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 82 · function

```
bool UE::StateTreeTrace::FNodeCustomDebugData::ShouldOverrideDataView() const
```

Результат определяет оператор == для левого операнда MergePolicy и правого операнда EMergePolicy::Override.

AST · строки 82–85

```
84 Возвращает MergePolicy == EMergePolicy::Override
```

<a id="sym-752550"></a>

## UE::StateTreeTrace::FNodeCustomDebugData::ShouldAppendToDataView

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 86 · function

```
bool UE::StateTreeTrace::FNodeCustomDebugData::ShouldAppendToDataView() const
```

Результат определяет оператор == для левого операнда MergePolicy и правого операнда EMergePolicy::Append.

AST · строки 86–89

```
88 Возвращает MergePolicy == EMergePolicy::Append
```

<a id="sym-752551"></a>

## UE::StateTreeTrace::FNodeCustomDebugData::GetTraceDebuggerString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 91 · function

```
FStringView UE::StateTreeTrace::FNodeCustomDebugData::GetTraceDebuggerString() const
```

AST · строки 91–94

```
93 Возвращает TraceDebuggerString
```

<a id="sym-752552"></a>

## UE::StateTreeTrace::RegisterGlobalDelegates

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 101 · prototype

```
void UE::StateTreeTrace::RegisterGlobalDelegates()
```

[Разбор связанной реализации](symbols-0752.md#sym-751294)

<a id="sym-752553"></a>

## UE::StateTreeTrace::UnregisterGlobalDelegates

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 102 · prototype

```
void UE::StateTreeTrace::UnregisterGlobalDelegates()
```

[Разбор связанной реализации](symbols-0752.md#sym-751297)

<a id="sym-752554"></a>

## UE::StateTreeTrace::OutputAssetDebugIdEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 103 · prototype

```
void UE::StateTreeTrace::OutputAssetDebugIdEvent(const UStateTree * StateTree,FStateTreeIndex16 AssetDebugId)
```

[Разбор связанной реализации](symbols-0752.md#sym-751299)

<a id="sym-752555"></a>

## UE::StateTreeTrace::OutputPhaseScopeEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 104 · prototype

```
void UE::StateTreeTrace::OutputPhaseScopeEvent(TNotNull<const FStateTreeReadOnlyExecutionContext * > Context,EStateTreeUpdatePhase Phase,EStateTreeTraceEventType EventType,FStateTreeStateHandle StateHandle)
```

[Разбор связанной реализации](symbols-0752.md#sym-751291)

<a id="sym-752556"></a>

## UE::StateTreeTrace::OutputInstanceLifetimeEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 105 · prototype

```
void UE::StateTreeTrace::OutputInstanceLifetimeEvent(TNotNull<const FStateTreeReadOnlyExecutionContext * > Context,EStateTreeTraceEventType EventType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751300)

<a id="sym-752557"></a>

## UE::StateTreeTrace::OutputInstanceAssetEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 106 · prototype

```
void UE::StateTreeTrace::OutputInstanceAssetEvent(TNotNull<const FStateTreeReadOnlyExecutionContext * > Context,const UStateTree * StateTree)
```

[Разбор связанной реализации](symbols-0752.md#sym-751301)

<a id="sym-752558"></a>

## UE::StateTreeTrace::OutputInstanceFrameEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 107 · prototype

```
void UE::StateTreeTrace::OutputInstanceFrameEvent(TNotNull<const FStateTreeReadOnlyExecutionContext * > Context,const FStateTreeExecutionFrame * Frame)
```

[Разбор связанной реализации](symbols-0752.md#sym-751302)

<a id="sym-752559"></a>

## UE::StateTreeTrace::OutputLogEventTrace

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 108 · prototype

```
void UE::StateTreeTrace::OutputLogEventTrace(TNotNull<const FStateTreeReadOnlyExecutionContext * > Context,ELogVerbosity::Type Verbosity,const TCHAR * Fmt,...)
```

[Разбор связанной реализации](symbols-0752.md#sym-751303)

<a id="sym-752560"></a>

## UE::StateTreeTrace::OutputStateEventTrace

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 109 · prototype

```
void UE::StateTreeTrace::OutputStateEventTrace(TNotNull<const FStateTreeReadOnlyExecutionContext * > Context,FStateTreeStateHandle StateHandle,EStateTreeTraceEventType EventType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751304)

<a id="sym-752561"></a>

## UE::StateTreeTrace::OutputTaskEventTrace

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 110 · prototype

```
void UE::StateTreeTrace::OutputTaskEventTrace(TNotNull<const FStateTreeReadOnlyExecutionContext * > Context,FStateTreeIndex16 TaskIdx,FStateTreeDataView DataView,EStateTreeTraceEventType EventType,EStateTreeRunStatus Status)
```

[Разбор связанной реализации](symbols-0752.md#sym-751305)

<a id="sym-752562"></a>

## UE::StateTreeTrace::OutputEvaluatorEventTrace

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 111 · prototype

```
void UE::StateTreeTrace::OutputEvaluatorEventTrace(TNotNull<const FStateTreeReadOnlyExecutionContext * > Context,FStateTreeIndex16 EvaluatorIdx,FStateTreeDataView DataView,EStateTreeTraceEventType EventType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751306)

<a id="sym-752563"></a>

## UE::StateTreeTrace::OutputConditionEventTrace

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 112 · prototype

```
void UE::StateTreeTrace::OutputConditionEventTrace(TNotNull<const FStateTreeReadOnlyExecutionContext * > Context,FStateTreeIndex16 ConditionIdx,FStateTreeDataView DataView,EStateTreeTraceEventType EventType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751308)

<a id="sym-752564"></a>

## UE::StateTreeTrace::OutputTransitionEventTrace

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 113 · prototype

```
void UE::StateTreeTrace::OutputTransitionEventTrace(TNotNull<const FStateTreeReadOnlyExecutionContext * > Context,FStateTreeTransitionSource TransitionSource,EStateTreeTraceEventType EventType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751307)

<a id="sym-752565"></a>

## UE::StateTreeTrace::OutputActiveStatesEventTrace

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 114 · prototype

```
void UE::StateTreeTrace::OutputActiveStatesEventTrace(TNotNull<const FStateTreeReadOnlyExecutionContext * > Context,TConstArrayView<FStateTreeExecutionFrame> ActiveFrames)
```

[Разбор связанной реализации](symbols-0752.md#sym-751309)

<a id="sym-752566"></a>

## UE::StateTreeTrace::FindOrAddDebugIdForAsset

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 117 · prototype

```
FStateTreeIndex16 UE::StateTreeTrace::FindOrAddDebugIdForAsset(const UStateTree * StateTree)
```

[Разбор связанной реализации](symbols-0752.md#sym-751310)

<a id="sym-752567"></a>

## UE::StateTreeTrace::OutputPhaseScopeEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 119 · prototype

```
void UE::StateTreeTrace::OutputPhaseScopeEvent(FStateTreeInstanceDebugId InstanceId,EStateTreeUpdatePhase Phase,EStateTreeTraceEventType EventType,FStateTreeStateHandle StateHandle)
```

[Разбор связанной реализации](symbols-0752.md#sym-751311)

<a id="sym-752568"></a>

## UE::StateTreeTrace::OutputInstanceLifetimeEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 121 · prototype

```
void UE::StateTreeTrace::OutputInstanceLifetimeEvent(FStateTreeInstanceDebugId InstanceId,const UStateTree * StateTree,const TCHAR * InstanceName,EStateTreeTraceEventType EventType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751312)

<a id="sym-752569"></a>

## UE::StateTreeTrace::OutputInstanceAssetEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 123 · prototype

```
void UE::StateTreeTrace::OutputInstanceAssetEvent(FStateTreeInstanceDebugId InstanceId,const UStateTree * StateTree)
```

[Разбор связанной реализации](symbols-0752.md#sym-751313)

<a id="sym-752570"></a>

## UE::StateTreeTrace::OutputInstanceFrameEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 125 · prototype

```
void UE::StateTreeTrace::OutputInstanceFrameEvent(FStateTreeInstanceDebugId InstanceId,const FStateTreeExecutionFrame * Frame)
```

[Разбор связанной реализации](symbols-0752.md#sym-751314)

<a id="sym-752571"></a>

## UE::StateTreeTrace::OutputLogEventTrace

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 127 · prototype

```
void UE::StateTreeTrace::OutputLogEventTrace(FStateTreeInstanceDebugId InstanceId,ELogVerbosity::Type Verbosity,const TCHAR * Fmt,...)
```

[Разбор связанной реализации](symbols-0752.md#sym-751315)

<a id="sym-752572"></a>

## UE::StateTreeTrace::OutputStateEventTrace

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 129 · prototype

```
void UE::StateTreeTrace::OutputStateEventTrace(FStateTreeInstanceDebugId InstanceId,FStateTreeStateHandle StateHandle,EStateTreeTraceEventType EventType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751316)

<a id="sym-752573"></a>

## UE::StateTreeTrace::OutputTaskEventTrace

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 131 · prototype

```
void UE::StateTreeTrace::OutputTaskEventTrace(FStateTreeInstanceDebugId InstanceId,FNodeCustomDebugData && DebugData,FStateTreeIndex16 TaskIdx,FStateTreeDataView DataView,EStateTreeTraceEventType EventType,EStateTreeRunStatus Status)
```

[Разбор связанной реализации](symbols-0752.md#sym-751317)

<a id="sym-752574"></a>

## UE::StateTreeTrace::OutputEvaluatorEventTrace

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 133 · prototype

```
void UE::StateTreeTrace::OutputEvaluatorEventTrace(FStateTreeInstanceDebugId InstanceId,FNodeCustomDebugData && DebugData,FStateTreeIndex16 EvaluatorIdx,FStateTreeDataView DataView,EStateTreeTraceEventType EventType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751318)

<a id="sym-752575"></a>

## UE::StateTreeTrace::OutputConditionEventTrace

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 135 · prototype

```
void UE::StateTreeTrace::OutputConditionEventTrace(FStateTreeInstanceDebugId InstanceId,FNodeCustomDebugData && DebugData,FStateTreeIndex16 ConditionIdx,FStateTreeDataView DataView,EStateTreeTraceEventType EventType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751319)

<a id="sym-752576"></a>

## UE::StateTreeTrace::OutputTransitionEventTrace

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 137 · prototype

```
void UE::StateTreeTrace::OutputTransitionEventTrace(FStateTreeInstanceDebugId InstanceId,FStateTreeTransitionSource TransitionSource,EStateTreeTraceEventType EventType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751320)

<a id="sym-752577"></a>

## UE::StateTreeTrace::OutputActiveStatesEventTrace

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTrace.h, строка 139 · prototype

```
void UE::StateTreeTrace::OutputActiveStatesEventTrace(FStateTreeInstanceDebugId InstanceId,TConstArrayView<FStateTreeExecutionFrame> ActiveFrames)
```

[Разбор связанной реализации](symbols-0752.md#sym-751321)

<a id="sym-752578"></a>

## FStateTreeTraceAnalyzer::FStateTreeTraceAnalyzer

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceAnalyzer.h, строка 15 · prototype

```
FStateTreeTraceAnalyzer::FStateTreeTraceAnalyzer(TraceServices::IAnalysisSession & InSession,FStateTreeTraceProvider & InProvider)
```

[Разбор связанной реализации](symbols-0752.md#sym-751322)

<a id="sym-752579"></a>

## FStateTreeTraceAnalyzer::OnAnalysisBegin

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceAnalyzer.h, строка 17 · prototype

```
void FStateTreeTraceAnalyzer::OnAnalysisBegin(const FOnAnalysisContext & Context)
```

[Разбор связанной реализации](symbols-0752.md#sym-751323)

<a id="sym-752580"></a>

## FStateTreeTraceAnalyzer::OnAnalysisEnd

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceAnalyzer.h, строка 18 · function

```
void FStateTreeTraceAnalyzer::OnAnalysisEnd()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-752581"></a>

## FStateTreeTraceAnalyzer::OnEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceAnalyzer.h, строка 19 · prototype

```
bool FStateTreeTraceAnalyzer::OnEvent(uint16 RouteId,EStyle Style,const FOnEventContext & Context)
```

[Разбор связанной реализации](symbols-0752.md#sym-751324)

<a id="sym-752582"></a>

## FStateTreeTraceModule::GetModuleInfo

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceModule.h, строка 13 · prototype

```
void FStateTreeTraceModule::GetModuleInfo(TraceServices::FModuleInfo & OutModuleInfo)
```

[Разбор связанной реализации](symbols-0752.md#sym-751325)

Комментарий исходника

```
TraceServices::IModule interface
```

<a id="sym-752583"></a>

## FStateTreeTraceModule::OnAnalysisBegin

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceModule.h, строка 14 · prototype

```
void FStateTreeTraceModule::OnAnalysisBegin(TraceServices::IAnalysisSession & Session)
```

[Разбор связанной реализации](symbols-0752.md#sym-751326)

<a id="sym-752584"></a>

## FStateTreeTraceModule::GetLoggers

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceModule.h, строка 15 · prototype

```
void FStateTreeTraceModule::GetLoggers(TArray<const TCHAR * > & OutLoggers)
```

[Разбор связанной реализации](symbols-0752.md#sym-751327)

<a id="sym-752585"></a>

## FStateTreeTraceProvider::FStateTreeTraceProvider

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceProvider.h, строка 26 · prototype

```
FStateTreeTraceProvider::FStateTreeTraceProvider(TraceServices::IAnalysisSession & InSession)
```

[Разбор связанной реализации](symbols-0752.md#sym-751328)

<a id="sym-752586"></a>

## FStateTreeTraceProvider::BeginRead

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceProvider.h, строка 29 · function

```
void FStateTreeTraceProvider::BeginRead() const
```

Передаёт управление Lock.BeginRead с аргументами TraceServices::GStateTreeProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Lock.BeginRead(TraceServices::GStateTreeProviderLockState)
```

<a id="sym-752587"></a>

## FStateTreeTraceProvider::EndRead

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceProvider.h, строка 33 · function

```
void FStateTreeTraceProvider::EndRead() const
```

Передаёт управление Lock.EndRead с аргументами TraceServices::GStateTreeProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает Lock.EndRead(TraceServices::GStateTreeProviderLockState)
```

<a id="sym-752588"></a>

## FStateTreeTraceProvider::ReadAccessCheck

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceProvider.h, строка 37 · function

```
void FStateTreeTraceProvider::ReadAccessCheck() const
```

Передаёт управление Lock.ReadAccessCheck с аргументами TraceServices::GStateTreeProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает Lock.ReadAccessCheck(TraceServices::GStateTreeProviderLockState)
```

<a id="sym-752589"></a>

## FStateTreeTraceProvider::BeginEdit

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceProvider.h, строка 43 · function

```
void FStateTreeTraceProvider::BeginEdit() const
```

Передаёт управление Lock.BeginWrite с аргументами TraceServices::GStateTreeProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает Lock.BeginWrite(TraceServices::GStateTreeProviderLockState)
```

<a id="sym-752590"></a>

## FStateTreeTraceProvider::EndEdit

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceProvider.h, строка 47 · function

```
void FStateTreeTraceProvider::EndEdit() const
```

Передаёт управление Lock.EndWrite с аргументами TraceServices::GStateTreeProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает Lock.EndWrite(TraceServices::GStateTreeProviderLockState)
```

<a id="sym-752591"></a>

## FStateTreeTraceProvider::EditAccessCheck

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceProvider.h, строка 51 · function

```
void FStateTreeTraceProvider::EditAccessCheck() const
```

Передаёт управление Lock.WriteAccessCheck с аргументами TraceServices::GStateTreeProviderLockState. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает Lock.WriteAccessCheck(TraceServices::GStateTreeProviderLockState)
```

<a id="sym-752592"></a>

## FStateTreeTraceProvider::AppendEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceProvider.h, строка 56 · prototype

```
void FStateTreeTraceProvider::AppendEvent(FStateTreeInstanceDebugId InInstanceId,double InTime,const FStateTreeTraceEventVariantType & InEvent)
```

[Разбор связанной реализации](symbols-0752.md#sym-751331)

<a id="sym-752593"></a>

## FStateTreeTraceProvider::AppendInstanceEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceProvider.h, строка 57 · prototype

```
void FStateTreeTraceProvider::AppendInstanceEvent(const FStateTreeIndex16 AssetDebugId,const FStateTreeInstanceDebugId InInstanceId,const TCHAR * InInstanceName,double InTime,double InWorldRecordingTime,EStateTreeTraceEventType InEventType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751332)

<a id="sym-752594"></a>

## FStateTreeTraceProvider::AppendAssetDebugId

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceProvider.h, строка 65 · prototype

```
void FStateTreeTraceProvider::AppendAssetDebugId(const UStateTree * InStateTree,const FStateTreeIndex16 AssetDebugId)
```

[Разбор связанной реализации](symbols-0752.md#sym-751335)

<a id="sym-752595"></a>

## FStateTreeTraceProvider::GetAssetFromDebugId

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceProvider.h, строка 66 · prototype

```
bool FStateTreeTraceProvider::GetAssetFromDebugId(const FStateTreeIndex16 AssetDebugId,TWeakObjectPtr<const UStateTree> & WeakStateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751336)

<a id="sym-752596"></a>

## FStateTreeTraceProvider::GetAssetFromInstanceId

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceProvider.h, строка 67 · prototype

```
bool FStateTreeTraceProvider::GetAssetFromInstanceId(const FStateTreeInstanceDebugId InstanceId,TWeakObjectPtr<const UStateTree> & WeakStateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751338)

<a id="sym-752597"></a>

## FStateTreeTraceProvider::GetInstanceDescriptor

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceProvider.h, строка 71 · prototype

```
TSharedPtr<const UE::StateTreeDebugger::FInstanceDescriptor> FStateTreeTraceProvider::GetInstanceDescriptor(const FStateTreeInstanceDebugId InstanceId) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751339)

Комментарий исходника

```
~ IStateTreeDebuggerProvider interface
```

<a id="sym-752598"></a>

## FStateTreeTraceProvider::GetInstances

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceProvider.h, строка 72 · prototype

```
void FStateTreeTraceProvider::GetInstances(TArray<const TSharedRef<const UE::StateTreeDebugger::FInstanceDescriptor>> & OutInstances) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751341)

<a id="sym-752599"></a>

## FStateTreeTraceProvider::ReadTimelines

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceProvider.h, строка 73 · prototype

```
bool FStateTreeTraceProvider::ReadTimelines(const FStateTreeInstanceDebugId InstanceId,TFunctionRef<void (const FStateTreeInstanceDebugId ProcessedInstanceId,const FEventsTimeline &)> Callback) const
```

Реализация для этой записи пока не установлена.

<a id="sym-752600"></a>

## FStateTreeTraceProvider::ReadTimelines

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceProvider.h, строка 74 · prototype

```
bool FStateTreeTraceProvider::ReadTimelines(const UStateTree & StateTree,TFunctionRef<void (const FStateTreeInstanceDebugId ProcessedInstanceId,const FEventsTimeline &)> Callback) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751330)

<a id="sym-752601"></a>

## FStateTreeTraceProvider::FStateTreeDebugIdPair::FStateTreeDebugIdPair

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceProvider.h, строка 86 · function

```
FStateTreeTraceProvider::FStateTreeDebugIdPair::FStateTreeDebugIdPair(const TWeakObjectPtr<const UStateTree> & WeakStateTree,const FStateTreeIndex16 Id)
```

AST · строки 86–90

```
87 Инициализирует — : WeakStateTree(WeakStateTree) , Id(Id)
89 Пустое тело функции.
```

<a id="sym-752602"></a>

## FStateTreeTraceBaseEvent::FStateTreeTraceBaseEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 63 · function

```
FStateTreeTraceBaseEvent::FStateTreeTraceBaseEvent(const double RecordingWorldTime,const EStateTreeTraceEventType EventType)
```

AST · строки 63–67

```
64 Инициализирует — : RecordingWorldTime(RecordingWorldTime) , EventType(EventType)
66 Пустое тело функции.
```

<a id="sym-752603"></a>

## FStateTreeTraceBaseEvent::GetDataTypePath

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 69 · function

```
FString FStateTreeTraceBaseEvent::GetDataTypePath()
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает TEXT("")
```

<a id="sym-752604"></a>

## FStateTreeTraceBaseEvent::GetDataAsText

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 74 · function

```
FString FStateTreeTraceBaseEvent::GetDataAsText()
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает TEXT("")
```

<a id="sym-752605"></a>

## FStateTreeTraceBaseEvent::GetDebugText

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 79 · function

```
FString FStateTreeTraceBaseEvent::GetDebugText()
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает TEXT("")
```

<a id="sym-752606"></a>

## FStateTreeTracePhaseEvent::FStateTreeTracePhaseEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 90 · function

```
FStateTreeTracePhaseEvent::FStateTreeTracePhaseEvent(const double RecordingWorldTime,const EStateTreeUpdatePhase Phase,const EStateTreeTraceEventType EventType,const FStateTreeStateHandle StateHandle)
```

AST · строки 90–95

```
91 Инициализирует — : FStateTreeTraceBaseEvent(RecordingWorldTime, EventType) , Phase(Phase) , StateHandle(StateHandle)
94 Пустое тело функции.
```

<a id="sym-752607"></a>

## FStateTreeTracePhaseEvent::ToFullString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 97 · prototype

```
FString FStateTreeTracePhaseEvent::ToFullString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751344)

<a id="sym-752608"></a>

## FStateTreeTracePhaseEvent::GetValueString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 98 · prototype

```
FString FStateTreeTracePhaseEvent::GetValueString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751345)

<a id="sym-752609"></a>

## FStateTreeTracePhaseEvent::GetTypeString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 99 · prototype

```
FString FStateTreeTracePhaseEvent::GetTypeString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751346)

<a id="sym-752610"></a>

## FStateTreeTraceLogEvent::FStateTreeTraceLogEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 107 · function

```
FStateTreeTraceLogEvent::FStateTreeTraceLogEvent(const double RecordingWorldTime,const ELogVerbosity::Type Verbosity,const FString & Message)
```

AST · строки 107–112

```
108 Инициализирует — : FStateTreeTraceBaseEvent(RecordingWorldTime, EStateTreeTraceEventType::Unset) , Verbosity(Verbosity) , Message(Message)
111 Пустое тело функции.
```

<a id="sym-752611"></a>

## FStateTreeTraceLogEvent::ToFullString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 114 · prototype

```
FString FStateTreeTraceLogEvent::ToFullString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751347)

<a id="sym-752612"></a>

## FStateTreeTraceLogEvent::GetValueString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 115 · prototype

```
FString FStateTreeTraceLogEvent::GetValueString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751348)

<a id="sym-752613"></a>

## FStateTreeTraceLogEvent::GetTypeString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 116 · prototype

```
FString FStateTreeTraceLogEvent::GetTypeString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751349)

<a id="sym-752614"></a>

## FStateTreeTracePropertyEvent::FStateTreeTracePropertyEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 124 · function

```
FStateTreeTracePropertyEvent::FStateTreeTracePropertyEvent(const double RecordingWorldTime,const FString & Message)
```

AST · строки 124–127

```
125 Инициализирует — : FStateTreeTraceLogEvent(RecordingWorldTime, ELogVerbosity::Verbose, Message)
126 Пустое тело функции.
```

<a id="sym-752615"></a>

## FStateTreeTracePropertyEvent::FStateTreeTracePropertyEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 129 · function

```
FStateTreeTracePropertyEvent::FStateTreeTracePropertyEvent(const double RecordingWorldTime,const ELogVerbosity::Type Verbosity,const FString & Message)
```

AST · строки 129–132

```
130 Инициализирует — : FStateTreeTraceLogEvent(RecordingWorldTime, Verbosity, Message)
131 Пустое тело функции.
```

<a id="sym-752616"></a>

## FStateTreeTracePropertyEvent::ToFullString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 134 · prototype

```
FString FStateTreeTracePropertyEvent::ToFullString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751350)

<a id="sym-752617"></a>

## FStateTreeTracePropertyEvent::GetValueString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 135 · prototype

```
FString FStateTreeTracePropertyEvent::GetValueString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751351)

<a id="sym-752618"></a>

## FStateTreeTracePropertyEvent::GetTypeString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 136 · prototype

```
FString FStateTreeTracePropertyEvent::GetTypeString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751352)

<a id="sym-752619"></a>

## FStateTreeTraceTransitionEvent::FStateTreeTraceTransitionEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 141 · function

```
FStateTreeTraceTransitionEvent::FStateTreeTraceTransitionEvent(const double RecordingWorldTime,const FStateTreeTransitionSource TransitionSource,const EStateTreeTraceEventType EventType)
```

AST · строки 141–145

```
142 Инициализирует — : FStateTreeTraceBaseEvent(RecordingWorldTime, EventType) , TransitionSource(TransitionSource)
144 Пустое тело функции.
```

<a id="sym-752620"></a>

## FStateTreeTraceTransitionEvent::ToFullString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 147 · prototype

```
FString FStateTreeTraceTransitionEvent::ToFullString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751353)

<a id="sym-752621"></a>

## FStateTreeTraceTransitionEvent::GetValueString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 148 · prototype

```
FString FStateTreeTraceTransitionEvent::GetValueString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751354)

<a id="sym-752622"></a>

## FStateTreeTraceTransitionEvent::GetTypeString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 149 · prototype

```
FString FStateTreeTraceTransitionEvent::GetTypeString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751355)

<a id="sym-752623"></a>

## FStateTreeTraceNodeEvent::FStateTreeTraceNodeEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 156 · function

```
FStateTreeTraceNodeEvent::FStateTreeTraceNodeEvent(const double RecordingWorldTime,const FStateTreeIndex16 Index,const EStateTreeTraceEventType EventType)
```

AST · строки 156–160

```
157 Инициализирует — : FStateTreeTraceBaseEvent(RecordingWorldTime, EventType) , Index(Index)
159 Пустое тело функции.
```

<a id="sym-752624"></a>

## FStateTreeTraceNodeEvent::ToFullString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 162 · prototype

```
FString FStateTreeTraceNodeEvent::ToFullString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751356)

<a id="sym-752625"></a>

## FStateTreeTraceNodeEvent::GetValueString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 163 · prototype

```
FString FStateTreeTraceNodeEvent::GetValueString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751357)

<a id="sym-752626"></a>

## FStateTreeTraceNodeEvent::GetTypeString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 164 · prototype

```
FString FStateTreeTraceNodeEvent::GetTypeString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751358)

<a id="sym-752627"></a>

## FStateTreeTraceStateEvent::FStateTreeTraceStateEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 171 · function

```
FStateTreeTraceStateEvent::FStateTreeTraceStateEvent(const double RecordingWorldTime,const FStateTreeIndex16 Index,const EStateTreeTraceEventType EventType)
```

AST · строки 171–174

```
172 Инициализирует — : FStateTreeTraceNodeEvent(RecordingWorldTime, Index, EventType)
173 Пустое тело функции.
```

<a id="sym-752628"></a>

## FStateTreeTraceStateEvent::ToFullString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 176 · prototype

```
FString FStateTreeTraceStateEvent::ToFullString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751360)

<a id="sym-752629"></a>

## FStateTreeTraceStateEvent::GetValueString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 177 · prototype

```
FString FStateTreeTraceStateEvent::GetValueString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751361)

<a id="sym-752630"></a>

## FStateTreeTraceStateEvent::GetTypeString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 178 · prototype

```
FString FStateTreeTraceStateEvent::GetTypeString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751362)

<a id="sym-752631"></a>

## FStateTreeTraceStateEvent::GetStateHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 179 · prototype

```
FStateTreeStateHandle FStateTreeTraceStateEvent::GetStateHandle() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751359)

<a id="sym-752632"></a>

## FStateTreeTraceTaskEvent::FStateTreeTraceTaskEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 184 · function

```
FStateTreeTraceTaskEvent::FStateTreeTraceTaskEvent(const double RecordingWorldTime,const FStateTreeIndex16 Index,const EStateTreeTraceEventType EventType,const EStateTreeRunStatus Status,const FString & TypePath,const FString & InstanceDataAsText,const FString & DebugText)
```

AST · строки 184–197

```
191 Инициализирует — : FStateTreeTraceNodeEvent(RecordingWorldTime, Index, EventType) , TypePath(TypePath) , InstanceDataAsText(InstanceDataAsText) , DebugText(DebugText) , Status(Status)
196 Пустое тело функции.
```

<a id="sym-752633"></a>

## FStateTreeTraceTaskEvent::ToFullString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 199 · prototype

```
FString FStateTreeTraceTaskEvent::ToFullString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751363)

<a id="sym-752634"></a>

## FStateTreeTraceTaskEvent::GetValueString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 200 · prototype

```
FString FStateTreeTraceTaskEvent::GetValueString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751364)

<a id="sym-752635"></a>

## FStateTreeTraceTaskEvent::GetTypeString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 201 · prototype

```
FString FStateTreeTraceTaskEvent::GetTypeString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751365)

<a id="sym-752636"></a>

## FStateTreeTraceTaskEvent::GetDataTypePath

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 203 · function

```
FString FStateTreeTraceTaskEvent::GetDataTypePath() const
```

AST · строки 203–206

```
205 Возвращает TypePath
```

<a id="sym-752637"></a>

## FStateTreeTraceTaskEvent::GetDataAsText

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 208 · function

```
FString FStateTreeTraceTaskEvent::GetDataAsText() const
```

AST · строки 208–211

```
210 Возвращает InstanceDataAsText
```

<a id="sym-752638"></a>

## FStateTreeTraceTaskEvent::GetDebugText

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 213 · function

```
FString FStateTreeTraceTaskEvent::GetDebugText() const
```

AST · строки 213–216

```
215 Возвращает DebugText
```

<a id="sym-752639"></a>

## FStateTreeTraceEvaluatorEvent::FStateTreeTraceEvaluatorEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 226 · function

```
FStateTreeTraceEvaluatorEvent::FStateTreeTraceEvaluatorEvent(const double RecordingWorldTime,const FStateTreeIndex16 Index,const EStateTreeTraceEventType EventType,const FString & TypePath,const FString & InstanceDataAsText,const FString & DebugText)
```

AST · строки 226–237

```
232 Инициализирует — : FStateTreeTraceNodeEvent(RecordingWorldTime, Index, EventType) , TypePath(TypePath) , InstanceDataAsText(InstanceDataAsText) , DebugText(DebugText)
236 Пустое тело функции.
```

<a id="sym-752640"></a>

## FStateTreeTraceEvaluatorEvent::ToFullString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 239 · prototype

```
FString FStateTreeTraceEvaluatorEvent::ToFullString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751366)

<a id="sym-752641"></a>

## FStateTreeTraceEvaluatorEvent::GetValueString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 240 · prototype

```
FString FStateTreeTraceEvaluatorEvent::GetValueString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751367)

<a id="sym-752642"></a>

## FStateTreeTraceEvaluatorEvent::GetTypeString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 241 · prototype

```
FString FStateTreeTraceEvaluatorEvent::GetTypeString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751368)

<a id="sym-752643"></a>

## FStateTreeTraceEvaluatorEvent::GetDataTypePath

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 243 · function

```
FString FStateTreeTraceEvaluatorEvent::GetDataTypePath() const
```

AST · строки 243–246

```
245 Возвращает TypePath
```

<a id="sym-752644"></a>

## FStateTreeTraceEvaluatorEvent::GetDataAsText

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 248 · function

```
FString FStateTreeTraceEvaluatorEvent::GetDataAsText() const
```

AST · строки 248–251

```
250 Возвращает InstanceDataAsText
```

<a id="sym-752645"></a>

## FStateTreeTraceEvaluatorEvent::GetDebugText

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 253 · function

```
FString FStateTreeTraceEvaluatorEvent::GetDebugText() const
```

AST · строки 253–256

```
255 Возвращает DebugText
```

<a id="sym-752646"></a>

## FStateTreeTraceConditionEvent::FStateTreeTraceConditionEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 265 · function

```
FStateTreeTraceConditionEvent::FStateTreeTraceConditionEvent(const double RecordingWorldTime,const FStateTreeIndex16 Index,const EStateTreeTraceEventType EventType,const FString & TypePath,const FString & InstanceDataAsText,const FString & DebugText)
```

AST · строки 265–276

```
271 Инициализирует — : FStateTreeTraceNodeEvent(RecordingWorldTime, Index, EventType) , TypePath(TypePath) , InstanceDataAsText(InstanceDataAsText) , DebugText(DebugText)
275 Пустое тело функции.
```

<a id="sym-752647"></a>

## FStateTreeTraceConditionEvent::ToFullString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 278 · prototype

```
FString FStateTreeTraceConditionEvent::ToFullString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751369)

<a id="sym-752648"></a>

## FStateTreeTraceConditionEvent::GetValueString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 279 · prototype

```
FString FStateTreeTraceConditionEvent::GetValueString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751370)

<a id="sym-752649"></a>

## FStateTreeTraceConditionEvent::GetTypeString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 280 · prototype

```
FString FStateTreeTraceConditionEvent::GetTypeString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751371)

<a id="sym-752650"></a>

## FStateTreeTraceConditionEvent::GetDataTypePath

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 282 · function

```
FString FStateTreeTraceConditionEvent::GetDataTypePath() const
```

AST · строки 282–285

```
284 Возвращает TypePath
```

<a id="sym-752651"></a>

## FStateTreeTraceConditionEvent::GetDataAsText

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 287 · function

```
FString FStateTreeTraceConditionEvent::GetDataAsText() const
```

AST · строки 287–290

```
289 Возвращает InstanceDataAsText
```

<a id="sym-752652"></a>

## FStateTreeTraceConditionEvent::GetDebugText

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 292 · function

```
FString FStateTreeTraceConditionEvent::GetDebugText() const
```

AST · строки 292–295

```
294 Возвращает DebugText
```

<a id="sym-752653"></a>

## FStateTreeTraceActiveStates::FAssetActiveStates::operator ==

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 306 · prototype

```
bool FStateTreeTraceActiveStates::FAssetActiveStates::operator ==(const FAssetActiveStates & Other) const
```

Явное объявление · строки 306–306

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-752654"></a>

## FStateTreeTraceActiveStates::operator ==

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 312 · prototype

```
bool FStateTreeTraceActiveStates::operator ==(const FStateTreeTraceActiveStates & Other) const
```

Явное объявление · строки 312–312

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-752655"></a>

## FStateTreeTraceActiveStatesEvent::FStateTreeTraceActiveStatesEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 320 · prototype

```
FStateTreeTraceActiveStatesEvent::FStateTreeTraceActiveStatesEvent(const double RecordingWorldTime)
```

[Разбор связанной реализации](symbols-0752.md#sym-751372)

Комментарий исходника

```
Intentionally implemented in source file to compile 'TArray<FStateTreeStateHandle>' using only forward declaration.
```

<a id="sym-752656"></a>

## FStateTreeTraceActiveStatesEvent::ToFullString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 322 · prototype

```
FString FStateTreeTraceActiveStatesEvent::ToFullString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751373)

<a id="sym-752657"></a>

## FStateTreeTraceActiveStatesEvent::GetValueString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 323 · prototype

```
FString FStateTreeTraceActiveStatesEvent::GetValueString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751374)

<a id="sym-752658"></a>

## FStateTreeTraceActiveStatesEvent::GetTypeString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 324 · prototype

```
FString FStateTreeTraceActiveStatesEvent::GetTypeString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751375)

<a id="sym-752659"></a>

## FStateTreeTraceInstanceFrameEvent::FStateTreeTraceInstanceFrameEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 331 · prototype

```
FStateTreeTraceInstanceFrameEvent::FStateTreeTraceInstanceFrameEvent(const double RecordingWorldTime,const EStateTreeTraceEventType EventType,const UStateTree * StateTree)
```

[Разбор связанной реализации](symbols-0752.md#sym-751376)

<a id="sym-752660"></a>

## FStateTreeTraceInstanceFrameEvent::ToFullString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 333 · prototype

```
FString FStateTreeTraceInstanceFrameEvent::ToFullString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751377)

<a id="sym-752661"></a>

## FStateTreeTraceInstanceFrameEvent::GetValueString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 334 · prototype

```
FString FStateTreeTraceInstanceFrameEvent::GetValueString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751378)

<a id="sym-752662"></a>

## FStateTreeTraceInstanceFrameEvent::GetTypeString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/Debugger/StateTreeTraceTypes.h, строка 335 · prototype

```
FString FStateTreeTraceInstanceFrameEvent::GetTypeString(const UStateTree & StateTree) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751379)

<a id="sym-752663"></a>

## FStateTreeCustomVersion::FStateTreeCustomVersion

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 80 · function

```
FStateTreeCustomVersion::FStateTreeCustomVersion()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-752664"></a>

## UE::StateTree::Compiler::RenameObjectToTransientPackage

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 94 · prototype

```
UE_API void UE::StateTree::Compiler::RenameObjectToTransientPackage(TNotNull<UObject * > ObjectToRename,FStringView Name=nullptr)
```

[Разбор связанной реализации](symbols-0752.md#sym-751502)

Комментарий исходника

```
Helper method to correctly rename a no longer needed object. 

@param ObjectToRename - Object to be renamed, will have flags updated & export invalidated
@param Name - New name of the object. Null by default which means it will only get moved to transient outer.
```

<a id="sym-752665"></a>

## FStateTreeMemoryUsage::FStateTreeMemoryUsage

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 105 · prototype

```
FStateTreeMemoryUsage::FStateTreeMemoryUsage()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752666"></a>

## FStateTreeMemoryUsage::FStateTreeMemoryUsage

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 106 · function

```
FStateTreeMemoryUsage::FStateTreeMemoryUsage(const FString InName,const FStateTreeStateHandle InHandle=FStateTreeStateHandle::Invalid)
```

AST · строки 106–110

```
107 Инициализирует — : Name(InName) , Handle(InHandle)
109 Пустое тело функции.
```

<a id="sym-752667"></a>

## FStateTreeMemoryUsage::AddUsage

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 112 · prototype

```
void FStateTreeMemoryUsage::AddUsage(FConstStructView View)
```

[Разбор связанной реализации](symbols-0752.md#sym-751530)

<a id="sym-752668"></a>

## FStateTreeMemoryUsage::AddUsage

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 113 · prototype

```
void FStateTreeMemoryUsage::AddUsage(const UObject * Object)
```

[Разбор связанной реализации](symbols-0752.md#sym-751531)

<a id="sym-752669"></a>

## UStateTree::GetDefaultInstanceData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 139 · function

```
const FStateTreeInstanceData & UStateTree::GetDefaultInstanceData() const
```

Границы Ctags · строки 139–142

```
141 Возвращает DefaultInstanceData
```

<a id="sym-752670"></a>

## UStateTree::GetSharedInstanceData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 145 · prototype

```
UE_API TSharedPtr<FStateTreeInstanceData> UStateTree::GetSharedInstanceData() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751497)

Комментарий исходника

```
@return Shared instance data.
```

<a id="sym-752671"></a>

## UStateTree::GetNumContextDataViews

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 148 · function

```
int32 UStateTree::GetNumContextDataViews() const
```

AST · строки 148–151

```
150 Возвращает NumContextData
```

<a id="sym-752672"></a>

## UStateTree::GetDefaultEvaluationScopeInstanceData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 154 · function

```
const UE::StateTree::InstanceData::FInstanceContainer & UStateTree::GetDefaultEvaluationScopeInstanceData() const
```

Границы Ctags · строки 154–157

```
156 Возвращает DefaultEvaluationScopeInstanceData
```

<a id="sym-752673"></a>

## UStateTree::GetDefaultExecutionRuntimeData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 160 · function

```
const UE::StateTree::InstanceData::FInstanceContainer & UStateTree::GetDefaultExecutionRuntimeData() const
```

Границы Ctags · строки 160–163

```
162 Возвращает DefaultExecutionRuntimeData
```

<a id="sym-752674"></a>

## UStateTree::GetExternalDataDescs

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 166 · function

```
TConstArrayView<FStateTreeExternalDataDesc> UStateTree::GetExternalDataDescs() const
```

AST · строки 166–169

```
168 Возвращает ExternalDataDescs
```

<a id="sym-752675"></a>

## UStateTree::GetContextDataDescs

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 172 · function

```
TConstArrayView<FStateTreeExternalDataDesc> UStateTree::GetContextDataDescs() const
```

AST · строки 172–175

```
174 Возвращает ContextDataDescs
```

<a id="sym-752676"></a>

## UStateTree::HasCompatibleContextData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 178 · prototype

```
UE_API bool UStateTree::HasCompatibleContextData(const UStateTree & Other) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751498)

Комментарий исходника

```
@return true if the other StateTree has compatible context data.
```

<a id="sym-752677"></a>

## UStateTree::HasCompatibleContextData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 181 · prototype

```
UE_API bool UStateTree::HasCompatibleContextData(TNotNull<const UStateTree * > Other) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751499)

Комментарий исходника

```
@return true if the other StateTree has compatible context data.
```

<a id="sym-752678"></a>

## UStateTree::GetDefaultParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 184 · function

```
const FInstancedPropertyBag & UStateTree::GetDefaultParameters() const
```

Границы Ctags · строки 184–187

```
186 Возвращает Parameters
```

<a id="sym-752679"></a>

## UStateTree::IsReadyToRun

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 193 · prototype

```
UE_API bool UStateTree::IsReadyToRun() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751474)

Комментарий исходника

```
@return true if the tree asset can be used at runtime.
@note the asset can be in the compilation queue. This will make sure it is up to date.
```

<a id="sym-752680"></a>

## UStateTree::GetSchema

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 196 · function

```
const UStateTreeSchema * UStateTree::GetSchema() const
```

AST · строки 196–199

```
198 Возвращает Schema
```

<a id="sym-752681"></a>

## UStateTree::GetFrameFromHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 202 · prototype

```
UE_API const FCompactStateTreeFrame * UStateTree::GetFrameFromHandle(const FStateTreeStateHandle StateHandle) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751480)

Комментарий исходника

```
@return Pointer to a frame or null if frame not found.
```

<a id="sym-752682"></a>

## UStateTree::GetStateFromHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 205 · prototype

```
UE_API const FCompactStateTreeState * UStateTree::GetStateFromHandle(const FStateTreeStateHandle StateHandle) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751482)

Комментарий исходника

```
@return Pointer to a state or null if state not found
```

<a id="sym-752683"></a>

## UStateTree::GetStateHandleFromId

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 208 · prototype

```
UE_API FStateTreeStateHandle UStateTree::GetStateHandleFromId(const FGuid Id) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751483)

Комментарий исходника

```
@return State handle matching a given Id; invalid handle if state not found.
```

<a id="sym-752684"></a>

## UStateTree::GetStateHandleFromGameplayTag

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 228 · prototype

```
UE_API FStateTreeStateHandle UStateTree::GetStateHandleFromGameplayTag(const FGameplayTag Tag,EStateGameplayTagQueryMethod QueryMethod) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751485)

Комментарий исходника

```
Get state handle by gameplay tag. States with same tag are searched in breadth first order.
@param Tag Gameplay tags to query
@param QueryMethod how to query tags
@return State handle matching a given gameplay tag
```

<a id="sym-752685"></a>

## UStateTree::GetStateIdFromHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 231 · prototype

```
UE_API FGuid UStateTree::GetStateIdFromHandle(const FStateTreeStateHandle Handle) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751488)

Комментарий исходника

```
@return ID of the state matching a given state handle; invalid Id if state not found.
```

<a id="sym-752686"></a>

## UStateTree::GetNode

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 234 · prototype

```
UE_API FConstStructView UStateTree::GetNode(const int32 NodeIndex) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751475)

Комментарий исходника

```
@return Struct view of the node matching a given node index; invalid view if state not found.
```

<a id="sym-752687"></a>

## UStateTree::GetNodes

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 237 · function

```
const FInstancedStructContainer & UStateTree::GetNodes() const
```

Границы Ctags · строки 237–240

```
239 Возвращает Nodes
```

<a id="sym-752688"></a>

## UStateTree::GetGlobalEvaluatorsBegin

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 243 · function

```
const uint16 UStateTree::GetGlobalEvaluatorsBegin() const
```

AST · строки 243–246

```
245 Возвращает EvaluatorsBegin
```

<a id="sym-752689"></a>

## UStateTree::GetGlobalEvaluatorsNum

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 249 · function

```
const uint16 UStateTree::GetGlobalEvaluatorsNum() const
```

AST · строки 249–252

```
251 Возвращает EvaluatorsNum
```

<a id="sym-752690"></a>

## UStateTree::GetGlobalTasksBegin

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 255 · function

```
const uint16 UStateTree::GetGlobalTasksBegin() const
```

AST · строки 255–258

```
257 Возвращает GlobalTasksBegin
```

<a id="sym-752691"></a>

## UStateTree::GetGlobalTasksNum

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 261 · function

```
const uint16 UStateTree::GetGlobalTasksNum() const
```

AST · строки 261–264

```
263 Возвращает GlobalTasksNum
```

<a id="sym-752692"></a>

## UStateTree::GetNodeIndexFromId

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 267 · prototype

```
UE_API FStateTreeIndex16 UStateTree::GetNodeIndexFromId(const FGuid Id) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751476)

Комментарий исходника

```
@return Node index matching a given Id; invalid index if node not found.
```

<a id="sym-752693"></a>

## UStateTree::GetNodeIdFromIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 270 · prototype

```
UE_API FGuid UStateTree::GetNodeIdFromIndex(const FStateTreeIndex16 NodeIndex) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751478)

Комментарий исходника

```
@return Id of the node matching a given node index; invalid Id if node not found.
```

<a id="sym-752694"></a>

## UStateTree::GetStates

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 273 · function

```
TConstArrayView<FCompactStateTreeState> UStateTree::GetStates() const
```

AST · строки 273–276

```
275 Возвращает States
```

<a id="sym-752695"></a>

## UStateTree::GetTransitionFromIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 279 · prototype

```
UE_API const FCompactStateTransition * UStateTree::GetTransitionFromIndex(const FStateTreeIndex16 TransitionIndex) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751490)

Комментарий исходника

```
@return Pointer to the transition at a given index; null if not found.
```

<a id="sym-752696"></a>

## UStateTree::GetTransitionIndexFromId

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 282 · prototype

```
UE_API FStateTreeIndex16 UStateTree::GetTransitionIndexFromId(const FGuid Id) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751491)

Комментарий исходника

```
@return Runtime transition index matching a given Id; invalid index if node not found.
```

<a id="sym-752697"></a>

## UStateTree::GetTransitionIdFromIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 285 · prototype

```
UE_API FGuid UStateTree::GetTransitionIdFromIndex(const FStateTreeIndex16 Index) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751493)

Комментарий исходника

```
@return Id of the transition matching a given runtime transition index; invalid Id if transition not found.
```

<a id="sym-752698"></a>

## UStateTree::GetPropertyBindings

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 288 · function

```
const FStateTreePropertyBindings & UStateTree::GetPropertyBindings() const
```

Границы Ctags · строки 288–291

```
290 Возвращает PropertyBindings
```

<a id="sym-752699"></a>

## UStateTree::GetExtensions

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 294 · function

```
TConstArrayView<UStateTreeExtension * > UStateTree::GetExtensions() const
```

AST · строки 294–297

```
296 Возвращает Extensions
```

<a id="sym-752700"></a>

## UStateTree::GetTaskCompletionDispatchers

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 300 · function

```
TConstArrayView<UE::StateTree::FTaskCompletionDispatcher> UStateTree::GetTaskCompletionDispatchers() const
```

AST · строки 300–303

```
302 Возвращает TaskCompletionDispatchers
```

<a id="sym-752701"></a>

## UStateTree::GetExtension

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 307 · function

```
const ExtensionType * UStateTree::GetExtension() const
```

AST · строки 307–310

```
309 Возвращает CastChecked<const ExtensionType>(K2_GetExtension(ExtensionType::StaticClass()), ECastCheckedType::NullAllowed)
```

<a id="sym-752702"></a>

## UStateTree::K2_GetExtension

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 314 · prototype

```
UE_API const UStateTreeExtension * UStateTree::K2_GetExtension(TSubclassOf<UStateTreeExtension> ExtensionType) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751495)

Комментарий исходника

```
Find the first extension of the requested type.
```

<a id="sym-752703"></a>

## UStateTree::DoesRequestTickGlobalTasks

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 317 · function

```
bool UStateTree::DoesRequestTickGlobalTasks(bool bHasEvents) const
```

AST · строки 317–320

```
319 Возвращает bCachedRequestGlobalTick || (bHasEvents && bCachedRequestGlobalTickOnlyOnEvents)
```

<a id="sym-752704"></a>

## UStateTree::ShouldTickGlobalTasks

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 323 · function

```
bool UStateTree::ShouldTickGlobalTasks(bool bHasEvents) const
```

AST · строки 323–326

```
325 Возвращает bHasGlobalTickTasks || (bHasEvents && bHasGlobalTickTasksOnlyOnEvents)
```

<a id="sym-752705"></a>

## UStateTree::IsScheduledTickAllowed

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 329 · function

```
bool UStateTree::IsScheduledTickAllowed() const
```

AST · строки 329–332

```
331 Возвращает bScheduledTickAllowed
```

<a id="sym-752706"></a>

## UStateTree::GetStateSelectionRules

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 335 · function

```
EStateTreeStateSelectionRules UStateTree::GetStateSelectionRules() const
```

AST · строки 335–338

```
337 Возвращает StateSelectionRules
```

<a id="sym-752707"></a>

## UStateTree::ResetCompiled

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 342 · prototype

```
UE_API void UStateTree::ResetCompiled()
```

[Разбор связанной реализации](symbols-0752.md#sym-751503)

Комментарий исходника

```
Resets the compiled data to empty.
```

<a id="sym-752708"></a>

## UStateTree::MarkAsModified

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 349 · prototype

```
UE_API void UStateTree::MarkAsModified(bool bPubliclyModified)
```

[Разбор связанной реализации](symbols-0752.md#sym-751506)

Комментарий исходника

```
Mark the state tree dirty.
It will require the StateTree to be compiled before it can be used.
@param bPubliclyModified Whether to also mark the public dependency dirty. It will affect the other asset that references the StateTree asset.
```

<a id="sym-752709"></a>

## UStateTree::IsEditorDataDirty

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 352 · prototype

```
UE_API bool UStateTree::IsEditorDataDirty() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751505)

Комментарий исходника

```
@return whether the state tree asset is dirty and needs to be compiled.
```

<a id="sym-752710"></a>

## UStateTree::CompileIfChanged

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 355 · prototype

```
UE_API void UStateTree::CompileIfChanged()
```

[Разбор связанной реализации](symbols-0752.md#sym-751536)

Комментарий исходника

```
Compile the state tree if the editor data as changed since the last compilation.
```

<a id="sym-752711"></a>

## UStateTree::CalculateEstimatedMemoryUsage

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 358 · prototype

```
UE_API TArray<FStateTreeMemoryUsage> UStateTree::CalculateEstimatedMemoryUsage() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751532)

Комментарий исходника

```
Calculates runtime memory usage for different sections of the tree.
```

<a id="sym-752712"></a>

## UStateTree::OnPreBeginPIE

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 362 · function

```
void UStateTree::OnPreBeginPIE(const bool bIsSimulating)
```

AST · строки 362–364

```
363 Пустое тело функции.
```

<a id="sym-752713"></a>

## UStateTree::GetAssetSavedVersion

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 370 · function

```
int32 UStateTree::GetAssetSavedVersion() const
```

AST · строки 370–373

```
372 Возвращает CustomAssetSavedVersion
```

<a id="sym-752714"></a>

## UStateTree::DebugInternalLayoutAsString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 378 · prototype

```
UE_API FString UStateTree::DebugInternalLayoutAsString() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751537)

Комментарий исходника

```
@return the internal content of the state tree compiled asset.
```

<a id="sym-752715"></a>

## UStateTree::Link

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 404 · prototype

```
UE_API bool UStateTree::Link()
```

[Разбор связанной реализации](symbols-0752.md#sym-751522)

Комментарий исходника

```
Resolves references between data in the StateTree.
@return true if all references to internal and external data are resolved properly, false otherwise.
```

<a id="sym-752716"></a>

## UStateTree::PostLoad

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 406 · prototype

```
UE_API void UStateTree::PostLoad()
```

[Разбор связанной реализации](symbols-0752.md#sym-751514)

<a id="sym-752717"></a>

## UStateTree::DeclareConstructClasses

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 409 · prototype

```
UE_API void UStateTree::DeclareConstructClasses(TArray<FTopLevelAssetPath> & OutConstructClasses,const UClass * SpecificSubclass)
```

[Разбор связанной реализации](symbols-0752.md#sym-751515)

<a id="sym-752718"></a>

## UStateTree::AppendToClassSchema

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 410 · prototype

```
UE_API void UStateTree::AppendToClassSchema(FAppendToClassSchemaContext & Context)
```

[Разбор связанной реализации](symbols-0752.md#sym-751516)

<a id="sym-752719"></a>

## UStateTree::Serialize

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 412 · prototype

```
UE_API void UStateTree::Serialize(FStructuredArchiveRecord Record)
```

[Разбор связанной реализации](symbols-0752.md#sym-751517)

<a id="sym-752720"></a>

## UStateTree::BeginDestroy

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 415 · prototype

```
UE_API void UStateTree::BeginDestroy()
```

[Разбор связанной реализации](symbols-0752.md#sym-751501)

<a id="sym-752721"></a>

## UStateTree::PostInitProperties

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 416 · prototype

```
UE_API void UStateTree::PostInitProperties()
```

[Разбор связанной реализации](symbols-0752.md#sym-751500)

<a id="sym-752722"></a>

## UStateTree::PreSave

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 420 · prototype

```
UE_API void UStateTree::PreSave(FObjectPreSaveContext Context)
```

[Разбор связанной реализации](symbols-0752.md#sym-751507)

<a id="sym-752723"></a>

## UStateTree::PostDuplicate

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 421 · prototype

```
UE_API void UStateTree::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

[Разбор связанной реализации](symbols-0752.md#sym-751508)

<a id="sym-752724"></a>

## UStateTree::GetAssetRegistryTags

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 422 · prototype

```
UE_API void UStateTree::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751509)

<a id="sym-752725"></a>

## UStateTree::BeginCacheForCookedPlatformData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 423 · prototype

```
UE_API void UStateTree::BeginCacheForCookedPlatformData(const ITargetPlatform * TargetPlatform)
```

[Разбор связанной реализации](symbols-0752.md#sym-751510)

<a id="sym-752726"></a>

## UStateTree::ThreadedPostLoadAssetRegistryTagsOverride

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 425 · prototype

```
UE_API void UStateTree::ThreadedPostLoadAssetRegistryTagsOverride(FPostLoadAssetRegistryTagsContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751511)

<a id="sym-752727"></a>

## UStateTree::IsDataValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 427 · prototype

```
UE_API EDataValidationResult UStateTree::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751512)

<a id="sym-752728"></a>

## UStateTree::AddReferencedObjects

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 430 · prototype

```
UE_API void UStateTree::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0752.md#sym-751513)

<a id="sym-752729"></a>

## UStateTree::ResetLinked

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 437 · prototype

```
UE_API void UStateTree::ResetLinked()
```

[Разбор связанной реализации](symbols-0752.md#sym-751518)

Комментарий исходника

```
Reset the data generated by Link(), this in turn will cause IsReadyToRun() to return false.
Used during linking, or to invalidate the linked data when data version is old (requires recompile).
```

<a id="sym-752730"></a>

## UStateTree::ValidateInstanceData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 440 · prototype

```
UE_API bool UStateTree::ValidateInstanceData()
```

[Разбор связанной реализации](symbols-0752.md#sym-751519)

Комментарий исходника

```
@return true if all the source instance data types match with the node's instance data types
```

<a id="sym-752731"></a>

## UStateTree::UpdateRuntimeFlags

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 443 · prototype

```
UE_API void UStateTree::UpdateRuntimeFlags()
```

[Разбор связанной реализации](symbols-0752.md#sym-751524)

Комментарий исходника

```
Set StateTree's flag that can't be set when compiled.
```

<a id="sym-752732"></a>

## UStateTree::PatchBindings

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 445 · prototype

```
UE_API bool UStateTree::PatchBindings()
```

[Разбор связанной реализации](symbols-0752.md#sym-751525)

<a id="sym-752733"></a>

## UStateTree::HandleRuntimeValidationPreGC

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 671 · prototype

```
void UStateTree::HandleRuntimeValidationPreGC()
```

[Разбор связанной реализации](symbols-0752.md#sym-751542)

<a id="sym-752734"></a>

## UStateTree::HandleRuntimeValidationPostGC

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTree.h, строка 672 · prototype

```
void UStateTree::HandleRuntimeValidationPostGC()
```

[Разбор связанной реализации](symbols-0752.md#sym-751544)

<a id="sym-752735"></a>

## FStateTreeAnyEnum::operator ==

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAnyEnum.h, строка 15 · function

```
bool FStateTreeAnyEnum::operator ==(const FStateTreeAnyEnum & RHS) const
```

AST · строки 15–18

```
17 Возвращает Value == RHS.Value && Enum == RHS.Enum
```

<a id="sym-752736"></a>

## FStateTreeAnyEnum::operator !=

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAnyEnum.h, строка 20 · function

```
bool FStateTreeAnyEnum::operator !=(const FStateTreeAnyEnum & RHS) const
```

AST · строки 20–23

```
22 Возвращает Value != RHS.Value || Enum != RHS.Enum
```

<a id="sym-752737"></a>

## FStateTreeAnyEnum::Initialize

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAnyEnum.h, строка 26 · function

```
void FStateTreeAnyEnum::Initialize(UEnum * NewEnum)
```

AST · строки 26–30

```
28 Записывает в Enum значение NewEnum
29 Записывает в Value значение Enum == nullptr ? 0 : int32(Enum->GetValueByIndex(0))
```

<a id="sym-752738"></a>

## UE::StateTree::Async::FActivePathInfo::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 31 · function

```
bool UE::StateTree::Async::FActivePathInfo::IsValid() const
```

Результат определяет оператор != для левого операнда Frame и правого операнда nullptr.

AST · строки 31–34

```
33 Возвращает Frame != nullptr
```

<a id="sym-752739"></a>

## UE::StateTree::Async::FActivePathInfo::GetNode

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 36 · prototype

```
const FStateTreeNodeBase & UE::StateTree::Async::FActivePathInfo::GetNode() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751545)

<a id="sym-752740"></a>

## TStateTreeStrongExecutionContext::TStateTreeStrongExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 62 · prototype

```
TStateTreeStrongExecutionContext::TStateTreeStrongExecutionContext()
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752741"></a>

## TStateTreeStrongExecutionContext::TStateTreeStrongExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 63 · prototype

```
UE_API TStateTreeStrongExecutionContext::TStateTreeStrongExecutionContext(const FStateTreeWeakExecutionContext & WeakContext)
```

[Разбор связанной реализации](symbols-0752.md#sym-751546)

<a id="sym-752742"></a>

## TStateTreeStrongExecutionContext::~TStateTreeStrongExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 64 · prototype

```
UE_API TStateTreeStrongExecutionContext::~TStateTreeStrongExecutionContext()
```

[Разбор связанной реализации](symbols-0752.md#sym-751547)

<a id="sym-752743"></a>

## TStateTreeStrongExecutionContext::TStateTreeStrongExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 66 · prototype

```
TStateTreeStrongExecutionContext::TStateTreeStrongExecutionContext(const TStateTreeStrongExecutionContext & Other)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-752744"></a>

## TStateTreeStrongExecutionContext::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 67 · prototype

```
TStateTreeStrongExecutionContext & TStateTreeStrongExecutionContext::operator =(const TStateTreeStrongExecutionContext & Other)
```

Явное объявление · строки 67–67

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-752745"></a>

## TStateTreeStrongExecutionContext::GetOwner

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 70 · function

```
TStrongObjectPtr<UObject> TStateTreeStrongExecutionContext::GetOwner() const
```

AST · строки 70–73

```
72 Возвращает Owner
```

<a id="sym-752746"></a>

## TStateTreeStrongExecutionContext::GetStateTree

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 76 · function

```
TStrongObjectPtr<const UStateTree> TStateTreeStrongExecutionContext::GetStateTree() const
```

AST · строки 76–79

```
78 Возвращает StateTree
```

<a id="sym-752747"></a>

## TStateTreeStrongExecutionContext::GetStorage

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 82 · function

```
TSharedPtr<const FStateTreeInstanceStorage> TStateTreeStrongExecutionContext::GetStorage() const
```

AST · строки 82–85

```
84 Возвращает Storage
```

<a id="sym-752748"></a>

## TStateTreeStrongExecutionContext::GetTemporaryStorage

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 88 · function

```
TSharedPtr<const UE::StateTree::ExecutionContext::ITemporaryStorage> TStateTreeStrongExecutionContext::GetTemporaryStorage() const
```

AST · строки 88–91

```
90 Возвращает TemporaryStorage
```

<a id="sym-752749"></a>

## TStateTreeStrongExecutionContext::SendEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 97 · prototype

```
UE_API bool TStateTreeStrongExecutionContext::SendEvent(const FGameplayTag Tag,const FConstStructView Payload=FConstStructView (),const FName Origin=FName ()) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751548)

Комментарий исходника

```
Sends event for the StateTree.
@return false if the context is not valid or the event could not be sent.
```

<a id="sym-752750"></a>

## TStateTreeStrongExecutionContext::RequestTransition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 109 · prototype

```
UE_API bool TStateTreeStrongExecutionContext::RequestTransition(FStateTreeStateHandle TargetState,EStateTreeTransitionPriority Priority=EStateTreeTransitionPriority::Normal,EStateTreeSelectionFallback Fallback=EStateTreeSelectionFallback::None) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751549)

Комментарий исходника

```
Requests transition to a state.
If called during transition processing (e.g. from FStateTreeTaskBase::TriggerTransitions()) the transition
is attempted to be activated immediately (it can fail e.g. because of preconditions on a target state).
If called outside the transition handling, the request is buffered and handled at the beginning of next transition processing.
@param TargetState The state to transition to.
@param Priority The priority of the transition.
@param Fallback of the transition if it fails to select the target state.
@return false if the context is not valid or doesn't have a valid frame anymore or the request failed.
```

<a id="sym-752751"></a>

## TStateTreeStrongExecutionContext::BroadcastDelegate

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 116 · prototype

```
UE_API bool TStateTreeStrongExecutionContext::BroadcastDelegate(const FStateTreeDelegateDispatcher & Dispatcher) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751550)

Комментарий исходника

```
Broadcasts the delegate.
It executes bound delegates immediately and triggers bound transitions (when transitions are evaluated).
@return false if the context is not valid or doesn't have a valid frame anymore or the broadcast failed.
```

<a id="sym-752752"></a>

## TStateTreeStrongExecutionContext::BindDelegate

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 124 · prototype

```
UE_API bool TStateTreeStrongExecutionContext::BindDelegate(const FStateTreeDelegateListener & Listener,FSimpleDelegate Delegate) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751551)

Комментарий исходника

```
Registers the delegate to the listener.
If the listener was previously registered, then unregister it first before registering it again with the new delegate callback.
The listener is bound to a dispatcher in the editor.
@return false if the context is not valid or doesn't have a valid frame anymore or the bind failed.
```

<a id="sym-752753"></a>

## TStateTreeStrongExecutionContext::UnbindDelegate

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 130 · prototype

```
UE_API bool TStateTreeStrongExecutionContext::UnbindDelegate(const FStateTreeDelegateListener & Listener) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751552)

Комментарий исходника

```
Unregisters the callback bound to the listener.
@return false if the context is not valid or the unbind failed.
```

<a id="sym-752754"></a>

## TStateTreeStrongExecutionContext::FinishTask

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 138 · prototype

```
UE_API bool TStateTreeStrongExecutionContext::FinishTask(EStateTreeFinishTaskType FinishType) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751553)

Комментарий исходника

```
Finishes a task.
If called during tick processing, then the state completes immediately.
If called outside of the tick processing, then the request is buffered and handled on the next tick.
@return false if the context is not valid or doesn't have a valid frame anymore or finish task failed.
```

<a id="sym-752755"></a>

## TStateTreeStrongExecutionContext::UpdateScheduledTickRequest

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 144 · prototype

```
UE_API bool TStateTreeStrongExecutionContext::UpdateScheduledTickRequest(UE::StateTree::FScheduledTickHandle Handle,FStateTreeScheduledTick ScheduledTick) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751555)

Комментарий исходника

```
Updates the scheduled tick of a previous request.
@return false if the context is not valid.
```

<a id="sym-752756"></a>

## TStateTreeStrongExecutionContext::GetInstanceDataPtr

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 151 · function

```
std::conditional_t<bWithWriteAccess,T *,const T * > TStateTreeStrongExecutionContext::GetInstanceDataPtr() const
```

AST · строки 151–160

```
153 Объявляет — FStateTreeDataView DataView = GetInstanceDataPtrInternal();
154 Если (DataView.IsValid() && ensure(DataView.GetStruct() == T::StaticStruct()))
156   Возвращает static_cast<T*>(DataView.GetMutableMemory())
159 Возвращает nullptr
```

<a id="sym-752757"></a>

## TStateTreeStrongExecutionContext::GetInstanceDataPtr

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 163 · prototype

```
std::conditional_t<bWithWriteAccess,T *,const T * > TStateTreeStrongExecutionContext::GetInstanceDataPtr() const
```

[Разбор связанной реализации](symbols-0753.md#sym-752756)

<a id="sym-752758"></a>

## TStateTreeStrongExecutionContext::GetExecutionRuntimeDataPtr

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 170 · function

```
std::conditional_t<bWithWriteAccess,T *,const T * > TStateTreeStrongExecutionContext::GetExecutionRuntimeDataPtr() const
```

AST · строки 170–179

```
172 Объявляет — FStateTreeDataView DataView = GetExecutionRuntimeDataPtrInternal();
173 Если (DataView.IsValid() && ensure(DataView.GetStruct() == T::StaticStruct()))
175   Возвращает static_cast<T*>(DataView.GetMutableMemory())
178 Возвращает nullptr
```

<a id="sym-752759"></a>

## TStateTreeStrongExecutionContext::GetExecutionRuntimeDataPtr

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 182 · prototype

```
std::conditional_t<bWithWriteAccess,T *,const T * > TStateTreeStrongExecutionContext::GetExecutionRuntimeDataPtr() const
```

[Разбор связанной реализации](symbols-0753.md#sym-752758)

<a id="sym-752760"></a>

## TStateTreeStrongExecutionContext::CopyInputBindings

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 191 · prototype

```
UE_API bool TStateTreeStrongExecutionContext::CopyInputBindings() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751556)

Комментарий исходника

```
Copies the input bindings for the recorded node.
Propagates data FROM bound sources INTO the node's instance data (similar to what happens before Tick in normal execution).
Binding sources requiring context or external data are not available in async context and are skipped (and returns false).
Batches that include property functions cannot be evaluated without a full FStateTreeExecutionContext.
@return true if all bindings are copied.
```

<a id="sym-752761"></a>

## TStateTreeStrongExecutionContext::CopyOutputBindings

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 200 · prototype

```
UE_API bool TStateTreeStrongExecutionContext::CopyOutputBindings() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751557)

Комментарий исходника

```
Copies the output bindings for the recorded node.
Propagates data FROM the node's instance data BACK to bound targets (similar to what happens after Tick in normal execution).
Output binding batches never contain property functions, so this call is always async-safe.
Binding targets requiring context or external data are skipped.
@return true if all bindings are copied.
```

<a id="sym-752762"></a>

## TStateTreeStrongExecutionContext::GetActivePathInfo

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 206 · prototype

```
UE_API UE::StateTree::Async::FActivePathInfo TStateTreeStrongExecutionContext::GetActivePathInfo() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751558)

Комментарий исходника

```
Get the info of active frame, state and node this Context is based on
@return an invalid FActivePathInfo if the frame or state containing the node is no longer active.
```

<a id="sym-752763"></a>

## TStateTreeStrongExecutionContext::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 213 · function

```
bool TStateTreeStrongExecutionContext::IsValid() const
```

AST · строки 213–217

```
216 Возвращает IsValidInstanceStorage() && (!FrameID.IsValid() || GetActivePathInfo().IsValid())
```

<a id="sym-752764"></a>

## TStateTreeStrongExecutionContext::IsValidInstanceStorage

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 220 · function

```
bool TStateTreeStrongExecutionContext::IsValidInstanceStorage() const
```

AST · строки 220–223

```
222 Возвращает Owner && StateTree && Storage
```

<a id="sym-752765"></a>

## TStateTreeStrongExecutionContext::GetInstanceDataPtrInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 225 · prototype

```
UE_API FStateTreeDataView TStateTreeStrongExecutionContext::GetInstanceDataPtrInternal() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751560)

<a id="sym-752766"></a>

## TStateTreeStrongExecutionContext::GetExecutionRuntimeDataPtrInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 226 · prototype

```
UE_API FStateTreeDataView TStateTreeStrongExecutionContext::GetExecutionRuntimeDataPtrInternal() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751561)

<a id="sym-752767"></a>

## TStateTreeStrongExecutionContext::CopyBindingBatchForAsync

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 227 · prototype

```
bool TStateTreeStrongExecutionContext::CopyBindingBatchForAsync(const FStateTreeExecutionFrame * CurrentFrame,const FStateTreeDataView TargetView,const FStateTreeIndex16 BindingsBatch) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751559)

<a id="sym-752768"></a>

## TStateTreeStrongExecutionContext::ScheduleNextTick

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 229 · prototype

```
UE_API void TStateTreeStrongExecutionContext::ScheduleNextTick(TNotNull<UObject * > Owner,TNotNull<const UStateTree * > RootStateTree,FStateTreeInstanceStorage & Storage,UE::StateTree::ETickReason Reason)
```

[Разбор связанной реализации](symbols-0752.md#sym-751562)

<a id="sym-752769"></a>

## FStateTreeWeakExecutionContext::FStateTreeWeakExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 268 · prototype

```
FStateTreeWeakExecutionContext::FStateTreeWeakExecutionContext()
```

Явное объявление · строки 268–268

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752770"></a>

## FStateTreeWeakExecutionContext::FStateTreeWeakExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 269 · prototype

```
UE_API FStateTreeWeakExecutionContext::FStateTreeWeakExecutionContext(const FStateTreeExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0752.md#sym-751563)

<a id="sym-752771"></a>

## FStateTreeWeakExecutionContext::GetOwner

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 273 · function

```
TStrongObjectPtr<UObject> FStateTreeWeakExecutionContext::GetOwner() const
```

Возвращает результат Owner.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает Owner.Pin()
```

<a id="sym-752772"></a>

## FStateTreeWeakExecutionContext::GetStateTree

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 279 · function

```
TStrongObjectPtr<const UStateTree> FStateTreeWeakExecutionContext::GetStateTree() const
```

Возвращает результат StateTree.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–282

```
281 Возвращает StateTree.Pin()
```

<a id="sym-752773"></a>

## FStateTreeWeakExecutionContext::MakeStrongReadOnlyExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 284 · function

```
FStateTreeStrongReadOnlyExecutionContext FStateTreeWeakExecutionContext::MakeStrongReadOnlyExecutionContext() const
```

Возвращает результат FStateTreeStrongReadOnlyExecutionContext с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 284–287

```
286 Возвращает FStateTreeStrongReadOnlyExecutionContext(*this)
```

<a id="sym-752774"></a>

## FStateTreeWeakExecutionContext::MakeStrongExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 289 · function

```
FStateTreeStrongExecutionContext FStateTreeWeakExecutionContext::MakeStrongExecutionContext() const
```

Возвращает результат FStateTreeStrongExecutionContext с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 289–292

```
291 Возвращает FStateTreeStrongExecutionContext(*this)
```

<a id="sym-752775"></a>

## FStateTreeWeakExecutionContext::SendEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 298 · prototype

```
UE_API bool FStateTreeWeakExecutionContext::SendEvent(const FGameplayTag Tag,const FConstStructView Payload=FConstStructView (),const FName Origin=FName ()) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751564)

Комментарий исходника

```
Sends event for the StateTree.
@return false if the context is not valid or the event could not be sent.
```

<a id="sym-752776"></a>

## FStateTreeWeakExecutionContext::RequestTransition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 310 · prototype

```
UE_API bool FStateTreeWeakExecutionContext::RequestTransition(FStateTreeStateHandle TargetState,EStateTreeTransitionPriority Priority=EStateTreeTransitionPriority::Normal,EStateTreeSelectionFallback Fallback=EStateTreeSelectionFallback::None) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751565)

Комментарий исходника

```
Requests transition to a state.
If called during transition processing (e.g. from FStateTreeTaskBase::TriggerTransitions()) the transition
is attempted to be activated immediately (it can fail e.g. because of preconditions on a target state).
If called outside the transition handling, the request is buffered and handled at the beginning of next transition processing.
@param TargetState The state to transition to.
@param Priority The priority of the transition.
@param Fallback of the transition if it fails to select the target state.
@return false if the context is not valid or doesn't have a valid frame anymore or the request failed.
```

<a id="sym-752777"></a>

## FStateTreeWeakExecutionContext::BroadcastDelegate

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 317 · prototype

```
UE_API bool FStateTreeWeakExecutionContext::BroadcastDelegate(const FStateTreeDelegateDispatcher & Dispatcher) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751566)

Комментарий исходника

```
Broadcasts the delegate.
It executes bound delegates immediately and triggers bound transitions (when transitions are evaluated).
@return false if the context is not valid or doesn't have a valid frame anymore or the broadcast failed.
```

<a id="sym-752778"></a>

## FStateTreeWeakExecutionContext::BindDelegate

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 325 · prototype

```
UE_API bool FStateTreeWeakExecutionContext::BindDelegate(const FStateTreeDelegateListener & Listener,FSimpleDelegate Delegate) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751567)

Комментарий исходника

```
Registers the delegate to the listener.
If the listener was previously registered, then unregister it first before registering it again with the new delegate callback.
The listener is bound to a dispatcher in the editor.
@return false if the context is not valid or doesn't have a valid frame anymore or the bind failed.
```

<a id="sym-752779"></a>

## FStateTreeWeakExecutionContext::BindDelegate

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 329 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API bool FStateTreeWeakExecutionContext::BindDelegate(const FStateTreeWeakTaskRef & Task,const FStateTreeDelegateListener & Listener,FSimpleDelegate Delegate) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751568)

<a id="sym-752780"></a>

## FStateTreeWeakExecutionContext::RemoveDelegateListener

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 334 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_API bool FStateTreeWeakExecutionContext::RemoveDelegateListener(const FStateTreeDelegateListener & Listener) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751569)

Комментарий исходника

```
Removes Delegate Listener.
```

<a id="sym-752781"></a>

## FStateTreeWeakExecutionContext::UnbindDelegate

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 340 · prototype

```
UE_API bool FStateTreeWeakExecutionContext::UnbindDelegate(const FStateTreeDelegateListener & Listener) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751570)

Комментарий исходника

```
Unregisters the callback bound to the listener.
@return false if the context is not valid or the unbind failed.
```

<a id="sym-752782"></a>

## FStateTreeWeakExecutionContext::FinishTask

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 348 · prototype

```
UE_API bool FStateTreeWeakExecutionContext::FinishTask(EStateTreeFinishTaskType FinishType) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751571)

Комментарий исходника

```
Finishes a task.
If called during tick processing, then the state completes immediately.
If called outside of the tick processing, then the request is buffered and handled on the next tick.
@return false if the context is not valid or doesn't have a valid frame anymore or finish task failed.
```

<a id="sym-752783"></a>

## FStateTreeWeakExecutionContext::FinishTask

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 352 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API bool FStateTreeWeakExecutionContext::FinishTask(const FStateTreeWeakTaskRef & Task,EStateTreeFinishTaskType FinishType) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751572)

<a id="sym-752784"></a>

## FStateTreeWeakExecutionContext::UpdateScheduledTickRequest

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeAsyncExecutionContext.h, строка 359 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE_API bool FStateTreeWeakExecutionContext::UpdateScheduledTickRequest(UE::StateTree::FScheduledTickHandle Handle,FStateTreeScheduledTick ScheduledTick) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751573)

Комментарий исходника

```
Updates the scheduled tick of a previous request.
@return false if the context is not valid.
```

<a id="sym-752785"></a>

## FStateTreeConditionBase::TestCondition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeConditionBase.h, строка 26 · function

```
bool FStateTreeConditionBase::TestCondition(FStateTreeExecutionContext & Context) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-752786"></a>

## FStateTreeConditionBase::EnterState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeConditionBase.h, строка 36 · function

```
void FStateTreeConditionBase::EnterState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-752787"></a>

## FStateTreeConditionBase::ExitState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeConditionBase.h, строка 45 · function

```
void FStateTreeConditionBase::ExitState(FStateTreeExecutionContext & Context,const FStateTreeTransitionResult & Transition) const
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-752788"></a>

## FStateTreeConditionBase::StateCompleted

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeConditionBase.h, строка 56 · function

```
void FStateTreeConditionBase::StateCompleted(FStateTreeExecutionContext & Context,const EStateTreeRunStatus CompletionStatus,const FStateTreeActiveStates & CompletedActiveStates) const
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-752789"></a>

## FStateTreeConsiderationBase::FStateTreeConsiderationBase

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeConsiderationBase.h, строка 22 · prototype

```
UE_API FStateTreeConsiderationBase::FStateTreeConsiderationBase()
```

[Разбор связанной реализации](symbols-0752.md#sym-751574)

<a id="sym-752790"></a>

## FStateTreeConsiderationBase::GetNormalizedScore

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeConsiderationBase.h, строка 25 · prototype

```
UE_API float FStateTreeConsiderationBase::GetNormalizedScore(FStateTreeExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751575)

<a id="sym-752791"></a>

## FStateTreeConsiderationBase::GetScore

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeConsiderationBase.h, строка 28 · function

```
float FStateTreeConsiderationBase::GetScore(FStateTreeExecutionContext & Context) const
```

AST · строки 28–28

```
28 Возвращает 0.f
```

<a id="sym-752792"></a>

## FStateTreeDelegateDispatcher::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeDelegate.h, строка 35 · function

```
bool FStateTreeDelegateDispatcher::IsValid() const
```

Возвращает результат ID.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает ID.IsValid()
```

<a id="sym-752793"></a>

## FStateTreeDelegateDispatcher::operator ==

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeDelegate.h, строка 40 · prototype

```
bool FStateTreeDelegateDispatcher::operator ==(const FStateTreeDelegateDispatcher &) const
```

Явное объявление · строки 40–40

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-752794"></a>

## FStateTreeDelegateDispatcher::operator !=

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeDelegate.h, строка 41 · prototype

```
bool FStateTreeDelegateDispatcher::operator !=(const FStateTreeDelegateDispatcher &) const
```

Явное объявление · строки 41–41

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-752795"></a>

## FStateTreeDelegateListener::GetDispatcher

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeDelegate.h, строка 61 · function

```
FStateTreeDelegateDispatcher FStateTreeDelegateListener::GetDispatcher() const
```

AST · строки 61–64

```
63 Возвращает Dispatcher
```

<a id="sym-752796"></a>

## FStateTreeDelegateListener::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeDelegate.h, строка 67 · function

```
bool FStateTreeDelegateListener::IsValid() const
```

AST · строки 67–70

```
69 Возвращает Dispatcher.IsValid() && ID != 0
```

<a id="sym-752797"></a>

## FStateTreeDelegateListener::operator ==

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeDelegate.h, строка 72 · prototype

```
bool FStateTreeDelegateListener::operator ==(const FStateTreeDelegateListener &) const
```

Явное объявление · строки 72–72

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-752798"></a>

## FStateTreeDelegateListener::operator !=

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeDelegate.h, строка 73 · prototype

```
bool FStateTreeDelegateListener::operator !=(const FStateTreeDelegateListener &) const
```

Явное объявление · строки 73–73

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-752799"></a>

## UE::StateTree::FTaskCompletionDispatcher::operator ==

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeDelegate.h, строка 125 · prototype

```
bool UE::StateTree::FTaskCompletionDispatcher::operator ==(const UE::StateTree::FTaskCompletionDispatcher &) const
```

Явное объявление · строки 125–125

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-752800"></a>

## UE::StateTree::FTaskCompletionDispatcher::operator !=

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeDelegate.h, строка 126 · prototype

```
bool UE::StateTree::FTaskCompletionDispatcher::operator !=(const UE::StateTree::FTaskCompletionDispatcher &) const
```

Явное объявление · строки 126–126

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-752801"></a>

## UE::StateTree::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeDelegates.h, строка 19 · prototype

```
UE::StateTree::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnIdentifierChanged,const UStateTree &)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnIdentifierChanged,const UStateTree &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-752802"></a>

## UE::StateTree::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeDelegates.h, строка 27 · prototype

```
UE::StateTree::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnSchemaChanged,const UStateTree &)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnSchemaChanged,const UStateTree &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-752803"></a>

## UE::StateTree::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeDelegates.h, строка 35 · prototype

```
UE::StateTree::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnParametersChanged,const UStateTree &)
```

Явное объявление · строки 35–35

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnParametersChanged,const UStateTree &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-752804"></a>

## UE::StateTree::Delegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeDelegates.h, строка 42 · prototype

```
UE::StateTree::Delegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnStateParametersChanged,const UStateTree &,const FGuid)
```

Явное объявление · строки 42–42

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStateParametersChanged,const UStateTree &,const FGuid). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-752805"></a>

## UE::StateTree::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeDelegates.h, строка 49 · prototype

```
UE::StateTree::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnGlobalDataChanged,const UStateTree &)
```

Явное объявление · строки 49–49

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnGlobalDataChanged,const UStateTree &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-752806"></a>

## UE::StateTree::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeDelegates.h, строка 56 · prototype

```
UE::StateTree::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnVisualThemeChanged,const UStateTree &)
```

Явное объявление · строки 56–56

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnVisualThemeChanged,const UStateTree &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-752807"></a>

## UE::StateTree::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeDelegates.h, строка 63 · prototype

```
UE::StateTree::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnBreakpointsChanged,const UStateTree &)
```

Явное объявление · строки 63–63

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBreakpointsChanged,const UStateTree &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-752808"></a>

## UE::StateTree::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeDelegates.h, строка 67 · prototype

```
UE::StateTree::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPostCompile,const UStateTree &)
```

Явное объявление · строки 67–67

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPostCompile,const UStateTree &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-752809"></a>

## UE::StateTree::Delegates::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeDelegates.h, строка 73 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE::StateTree::Delegates::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnRequestCompile,UStateTree &)
```

Явное объявление · строки 73–73

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnRequestCompile,UStateTree &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-752810"></a>

## UE::StateTree::Delegates::DECLARE_DELEGATE_RetVal_OneParam

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeDelegates.h, строка 79 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE::StateTree::Delegates::DECLARE_DELEGATE_RetVal_OneParam(uint32,FOnRequestEditorHash,const UStateTree &)
```

Явное объявление · строки 79–79

```
Объявляет одноадресный делегат. Аргументы объявления — (uint32,FOnRequestEditorHash,const UStateTree &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-752811"></a>

## UE::StateTree::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeDelegates.h, строка 87 · prototype

```
UE::StateTree::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnTracingStateChanged,EStateTreeTraceStatus)
```

Явное объявление · строки 87–87

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTracingStateChanged,EStateTreeTraceStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-752812"></a>

## UE::StateTree::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeDelegates.h, строка 95 · prototype

```
UE::StateTree::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnTraceAnalysisStateChanged,EStateTreeTraceAnalysisStatus)
```

Явное объявление · строки 95–95

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTraceAnalysisStateChanged,EStateTreeTraceAnalysisStatus). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-752813"></a>

## UE::StateTree::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeDelegates.h, строка 99 · prototype

```
UE::StateTree::Delegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnTracingTimelineScrubbed,const double)
```

Явное объявление · строки 99–99

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTracingTimelineScrubbed,const double). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-752814"></a>

## UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::FMemoryRequirementBuilder::FMemoryRequirementBuilder

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluationScopeInstanceContainer.h, строка 26 · prototype

```
UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::FMemoryRequirementBuilder::FMemoryRequirementBuilder()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752815"></a>

## UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::FMemoryRequirementBuilder::Add

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluationScopeInstanceContainer.h, строка 29 · prototype

```
UE_API void UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::FMemoryRequirementBuilder::Add(TNotNull<const UScriptStruct * > Struct)
```

[Разбор связанной реализации](symbols-0752.md#sym-751577)

Комментарий исходника

```
Add a structure to the current memory requirement. Takes into account the structure alignment.
```

<a id="sym-752816"></a>

## UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::FMemoryRequirementBuilder::Build

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluationScopeInstanceContainer.h, строка 32 · prototype

```
UE_API FMemoryRequirement UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::FMemoryRequirementBuilder::Build()
```

[Разбор связанной реализации](symbols-0752.md#sym-751578)

Комментарий исходника

```
@return the requirement memory for all added structures.
```

<a id="sym-752817"></a>

## UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::FEvaluationScopeInstanceContainer

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluationScopeInstanceContainer.h, строка 40 · prototype

```
UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::FEvaluationScopeInstanceContainer()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752818"></a>

## UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::FEvaluationScopeInstanceContainer

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluationScopeInstanceContainer.h, строка 41 · prototype

```
UE_API UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::FEvaluationScopeInstanceContainer(TNotNull<void * > InMemory,const FMemoryRequirement & InRequirement)
```

[Разбор связанной реализации](symbols-0752.md#sym-751579)

<a id="sym-752819"></a>

## UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::~FEvaluationScopeInstanceContainer

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluationScopeInstanceContainer.h, строка 42 · prototype

```
UE_API UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::~FEvaluationScopeInstanceContainer()
```

[Разбор связанной реализации](symbols-0752.md#sym-751580)

<a id="sym-752820"></a>

## UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::FEvaluationScopeInstanceContainer

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluationScopeInstanceContainer.h, строка 44 · prototype

```
UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::FEvaluationScopeInstanceContainer(const FEvaluationScopeInstanceContainer & Other)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-752821"></a>

## UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluationScopeInstanceContainer.h, строка 45 · prototype

```
FEvaluationScopeInstanceContainer & UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::operator =(const FEvaluationScopeInstanceContainer & Other)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-752822"></a>

## UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::FEvaluationScopeInstanceContainer

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluationScopeInstanceContainer.h, строка 47 · function

```
UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::FEvaluationScopeInstanceContainer(FEvaluationScopeInstanceContainer && Other)
```

AST · строки 47–51

```
49 Вызывает FMemory::Memcpy(this, &Other, sizeof(FEvaluationScopeInstanceContainer))
50 Вызывает FMemory::Memzero(&Other, sizeof(FEvaluationScopeInstanceContainer))
```

<a id="sym-752823"></a>

## UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluationScopeInstanceContainer.h, строка 53 · function

```
FEvaluationScopeInstanceContainer & UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::operator =(FEvaluationScopeInstanceContainer && Other)
```

Границы Ctags · строки 53–59

```
55 Вызывает Reset()
56 Вызывает FMemory::Memcpy(this, &Other, sizeof(FEvaluationScopeInstanceContainer))
57 Вызывает FMemory::Memzero(&Other, sizeof(FEvaluationScopeInstanceContainer))
58 Возвращает *this
```

<a id="sym-752824"></a>

## UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::Num

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluationScopeInstanceContainer.h, строка 63 · function

```
int32 UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::Num() const
```

AST · строки 63–66

```
65 Возвращает NumberOfElements
```

<a id="sym-752825"></a>

## UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::IsValidDataHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluationScopeInstanceContainer.h, строка 69 · function

```
bool UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::IsValidDataHandle(FStateTreeDataHandle DataHandle) const
```

AST · строки 69–72

```
71 Возвращает Get(DataHandle) != nullptr
```

<a id="sym-752826"></a>

## UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::GetDataView

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluationScopeInstanceContainer.h, строка 75 · function

```
FStructView UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::GetDataView(FStateTreeDataHandle DataHandle)
```

AST · строки 75–78

```
77 Возвращает Get(DataHandle)->Instance
```

<a id="sym-752827"></a>

## UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::GetDataViewPtr

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluationScopeInstanceContainer.h, строка 81 · function

```
FStructView * UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::GetDataViewPtr(FStateTreeDataHandle DataHandle)
```

AST · строки 81–85

```
83 Объявляет — FItem* FoundItem = Get(DataHandle);
84 Возвращает FoundItem ? &FoundItem->Instance : nullptr
```

<a id="sym-752828"></a>

## UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::Add

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluationScopeInstanceContainer.h, строка 92 · prototype

```
UE_API void UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::Add(FStateTreeDataHandle DataHandle,FConstStructView Default)
```

[Разбор связанной реализации](symbols-0752.md#sym-751581)

Комментарий исходника

```
Add a structure to the current memory requirement.
Takes into account the structure alignment.
UObject are created in the transient package and returned.
```

<a id="sym-752829"></a>

## UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::Reset

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluationScopeInstanceContainer.h, строка 95 · prototype

```
void UE_API UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::Reset()
```

[Разбор связанной реализации](symbols-0752.md#sym-751582)

Комментарий исходника

```
Resets the data to empty.
```

<a id="sym-752830"></a>

## UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::GetAllocatedMemory

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluationScopeInstanceContainer.h, строка 98 · function

```
int32 UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::GetAllocatedMemory() const
```

AST · строки 98–101

```
100 Возвращает MemoryRequirement.Size
```

<a id="sym-752831"></a>

## UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::Get

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluationScopeInstanceContainer.h, строка 110 · prototype

```
FItem * UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::Get(const FStateTreeDataHandle & Handle) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751583)

<a id="sym-752832"></a>

## UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::AddTableDebugTag

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluationScopeInstanceContainer.h, строка 113 · prototype

```
void UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::AddTableDebugTag()
```

[Разбор связанной реализации](symbols-0752.md#sym-751584)

Комментарий исходника

```
~ Debug Tags
```

<a id="sym-752833"></a>

## UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::AddStructDebugTag

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluationScopeInstanceContainer.h, строка 114 · prototype

```
void UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::AddStructDebugTag(int32 Index)
```

[Разбор связанной реализации](symbols-0752.md#sym-751585)

<a id="sym-752834"></a>

## UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::TestDebugTags

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluationScopeInstanceContainer.h, строка 115 · prototype

```
void UE::StateTree::InstanceData::FEvaluationScopeInstanceContainer::TestDebugTags() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751586)

<a id="sym-752835"></a>

## FStateTreeEvaluatorBase::TreeStart

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluatorBase.h, строка 26 · function

```
void FStateTreeEvaluatorBase::TreeStart(FStateTreeExecutionContext & Context) const
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-752836"></a>

## FStateTreeEvaluatorBase::TreeStop

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluatorBase.h, строка 32 · function

```
void FStateTreeEvaluatorBase::TreeStop(FStateTreeExecutionContext & Context) const
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-752837"></a>

## FStateTreeEvaluatorBase::Tick

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluatorBase.h, строка 39 · function

```
void FStateTreeEvaluatorBase::Tick(FStateTreeExecutionContext & Context,const float DeltaTime) const
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-752838"></a>

## FStateTreeEvaluatorBase::GetDebugInfo

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluatorBase.h, строка 42 · prototype

```
UE_API FString FStateTreeEvaluatorBase::GetDebugInfo(const FStateTreeReadOnlyExecutionContext & Context) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751587)

<a id="sym-752839"></a>

## FStateTreeEvaluatorBase::AppendDebugInfoString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvaluatorBase.h, строка 45 · function

```
void FStateTreeEvaluatorBase::AppendDebugInfoString(FString & DebugString,const FStateTreeExecutionContext & Context) const
```

AST · строки 45–47

```
46 Пустое тело функции.
```

<a id="sym-752840"></a>

## UE::StateTree::Event::FEventsPendingForNextTransitionProcessingScope::FEventsPendingForNextTransitionProcessingScope

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 23 · prototype

```
UE::StateTree::Event::FEventsPendingForNextTransitionProcessingScope::FEventsPendingForNextTransitionProcessingScope(TNotNull<FStateTreeEventQueue * > EventQueue)
```

[Разбор связанной реализации](symbols-0752.md#sym-751588)

<a id="sym-752841"></a>

## UE::StateTree::Event::FEventsPendingForNextTransitionProcessingScope::~FEventsPendingForNextTransitionProcessingScope

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 25 · prototype

```
UE::StateTree::Event::FEventsPendingForNextTransitionProcessingScope::~FEventsPendingForNextTransitionProcessingScope()
```

[Разбор связанной реализации](symbols-0752.md#sym-751589)

<a id="sym-752842"></a>

## FStateTreeEvent::FStateTreeEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 53 · prototype

```
FStateTreeEvent::FStateTreeEvent()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752843"></a>

## FStateTreeEvent::FStateTreeEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 55 · function

```
FStateTreeEvent::FStateTreeEvent(const FGameplayTag InTag)
```

AST · строки 55–58

```
56 Инициализирует — : Tag(InTag)
57 Пустое тело функции.
```

<a id="sym-752844"></a>

## FStateTreeEvent::FStateTreeEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 60 · function

```
FStateTreeEvent::FStateTreeEvent(const FGameplayTag InTag,const FConstStructView InPayload,const FName InOrigin)
```

AST · строки 60–65

```
61 Инициализирует — : Tag(InTag) , Payload(InPayload) , Origin(InOrigin)
64 Пустое тело функции.
```

<a id="sym-752845"></a>

## GetTypeHash

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 67 · function

```
uint32 GetTypeHash(const FStateTreeEvent & Event)
```

AST · строки 67–77

```
69 Объявляет — uint32 Hash = GetTypeHash(Event.Tag);
71 Если (Event.Payload.IsValid())
73   Записывает в Hash значение HashCombineFast(Hash, Event.Payload.GetScriptStruct()->GetStructTypeHash(Event.Payload.GetMemory()))
76 Возвращает Hash
```

<a id="sym-752846"></a>

## FStateTreeSharedEvent::FStateTreeSharedEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 105 · prototype

```
FStateTreeSharedEvent::FStateTreeSharedEvent()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752847"></a>

## FStateTreeSharedEvent::FStateTreeSharedEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 107 · function

```
FStateTreeSharedEvent::FStateTreeSharedEvent(const FGameplayTag InTag,const FConstStructView InPayload,const FName InOrigin)
```

AST · строки 107–109

```
108 Инициализирует — : Event(MakeShared<FStateTreeEvent>(InTag, InPayload, InOrigin))
109 Пустое тело функции.
```

<a id="sym-752848"></a>

## FStateTreeSharedEvent::FStateTreeSharedEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 111 · function

```
FStateTreeSharedEvent::FStateTreeSharedEvent(const FStateTreeEvent & InEvent)
```

AST · строки 111–113

```
112 Инициализирует — : Event(MakeShared<FStateTreeEvent>(InEvent))
113 Пустое тело функции.
```

<a id="sym-752849"></a>

## FStateTreeSharedEvent::AddStructReferencedObjects

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 115 · prototype

```
void FStateTreeSharedEvent::AddStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0752.md#sym-751590)

<a id="sym-752850"></a>

## FStateTreeSharedEvent::Get

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 117 · function

```
const FStateTreeEvent * FStateTreeSharedEvent::Get() const
```

Возвращает результат Event.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает Event.Get()
```

<a id="sym-752851"></a>

## FStateTreeSharedEvent::GetMutable

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 122 · function

```
FStateTreeEvent * FStateTreeSharedEvent::GetMutable()
```

Возвращает результат Event.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает Event.Get()
```

<a id="sym-752852"></a>

## FStateTreeSharedEvent::operator ->

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 127 · function

```
const FStateTreeEvent * FStateTreeSharedEvent::operator ->() const
```

Возвращает результат Event.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает Event.Get()
```

<a id="sym-752853"></a>

## FStateTreeSharedEvent::operator ->

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 132 · function

```
FStateTreeEvent * FStateTreeSharedEvent::operator ->()
```

Возвращает результат Event.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает Event.Get()
```

<a id="sym-752854"></a>

## FStateTreeSharedEvent::operator *

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 137 · function

```
const FStateTreeEvent & FStateTreeSharedEvent::operator *()
```

Границы Ctags · строки 137–141

```
139 Вызывает check(Event.IsValid())
140 Возвращает *Event.Get()
```

<a id="sym-752855"></a>

## FStateTreeSharedEvent::operator *

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 143 · function

```
FStateTreeEvent & FStateTreeSharedEvent::operator *() const
```

Границы Ctags · строки 143–147

```
145 Вызывает check(Event.IsValid())
146 Возвращает *Event.Get()
```

<a id="sym-752856"></a>

## FStateTreeSharedEvent::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 149 · function

```
bool FStateTreeSharedEvent::IsValid() const
```

Возвращает результат Event.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает Event.IsValid()
```

<a id="sym-752857"></a>

## FStateTreeSharedEvent::operator ==

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 154 · function

```
bool FStateTreeSharedEvent::operator ==(const FStateTreeSharedEvent & Other) const
```

Результат определяет оператор == для левого операнда Event и правого операнда Other.Event.

AST · строки 154–157

```
156 Возвращает Event == Other.Event
```

<a id="sym-752858"></a>

## FStateTreeEventQueue::GetEventsView

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 184 · function

```
TConstArrayView<FStateTreeSharedEvent> FStateTreeEventQueue::GetEventsView() const
```

AST · строки 184–187

```
186 Возвращает SharedEvents
```

<a id="sym-752859"></a>

## FStateTreeEventQueue::GetMutableEventsView

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 190 · function

```
TArrayView<FStateTreeSharedEvent> FStateTreeEventQueue::GetMutableEventsView()
```

AST · строки 190–193

```
192 Возвращает SharedEvents
```

<a id="sym-752860"></a>

## FStateTreeEventQueue::Reset

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 196 · function

```
void FStateTreeEventQueue::Reset()
```

Передаёт управление SharedEvents.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает SharedEvents.Reset()
```

<a id="sym-752861"></a>

## FStateTreeEventQueue::HasEvents

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 203 · function

```
bool FStateTreeEventQueue::HasEvents() const
```

AST · строки 203–206

```
205 Возвращает !SharedEvents.IsEmpty()
```

<a id="sym-752862"></a>

## FStateTreeEventQueue::SendEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 216 · prototype

```
UE_API bool FStateTreeEventQueue::SendEvent(const UObject * Owner,const FGameplayTag & Tag,const FConstStructView Payload=FConstStructView (),const FName Origin=FName ())
```

[Разбор связанной реализации](symbols-0752.md#sym-751591)

Комментарий исходника

```
Buffers and event to be sent to the State Tree.
@param Owner Optional pointer to an owner UObject that is used for logging errors.
@param Tag tag identifying the event.
@param Payload Optional reference to the payload struct.
@param Origin Optional name identifying the origin of the event.
@return true if successfully added the event to the events queue.
```

<a id="sym-752863"></a>

## FStateTreeEventQueue::ConsumeEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 222 · prototype

```
UE_API bool FStateTreeEventQueue::ConsumeEvent(const FStateTreeSharedEvent & Event)
```

[Разбор связанной реализации](symbols-0752.md#sym-751592)

Комментарий исходника

```
Consumes and removes the specified event from the event queue.
@return true if successfully found and removed the event from the queue.
```

<a id="sym-752864"></a>

## FStateTreeEventQueue::ClearEventsForCurrentTransitionProcessingPhase

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 228 · prototype

```
UE_API void FStateTreeEventQueue::ClearEventsForCurrentTransitionProcessingPhase()
```

[Разбор связанной реализации](symbols-0752.md#sym-751594)

Комментарий исходника

```
Clear all events in the queue that are not marked pending for next transition processing phase,
And unmarks events that are pending for next transition processing since we are advancing to the next.
```

<a id="sym-752865"></a>

## FStateTreeEventQueue::ForEachEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 235 · function

```
void FStateTreeEventQueue::ForEachEvent(TFunc && Function)
```

AST · строки 235–249

```
237 Цикл — for (TArray<FStateTreeSharedEvent>::TIterator It(SharedEvents); It; ++It)
239   Объявляет — const EStateTreeLoopEvents Result = Function(*It);
240   Если (Result == EStateTreeLoopEvents::Break)
242     Выходит из ближайшего цикла или switch — break;
244   Если (Result == EStateTreeLoopEvents::Consume)
246     Вызывает It.RemoveCurrent()
```

<a id="sym-752866"></a>

## FStateTreeEventQueue::GetEventsArray

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeEvents.h, строка 253 · function

```
TArray<FStateTreeSharedEvent> & FStateTreeEventQueue::GetEventsArray()
```

Границы Ctags · строки 253–253

```
253 Возвращает SharedEvents
```

<a id="sym-752867"></a>

## UE::StateTree::ExecutionContext::MarkDelegateAsBroadcasted

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 41 · prototype

```
UE_API bool UE::StateTree::ExecutionContext::MarkDelegateAsBroadcasted(FStateTreeDelegateDispatcher Dispatcher,const FStateTreeExecutionFrame & CurrentFrame,FStateTreeInstanceStorage & Storage)
```

[Разбор связанной реализации](symbols-0752.md#sym-751610)

<a id="sym-752868"></a>

## UE::StateTree::ExecutionContext::GetPriorityRunStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 42 · prototype

```
UE_API EStateTreeRunStatus UE::StateTree::ExecutionContext::GetPriorityRunStatus(EStateTreeRunStatus A,EStateTreeRunStatus B)
```

[Разбор связанной реализации](symbols-0752.md#sym-751611)

<a id="sym-752869"></a>

## UE::StateTree::ExecutionContext::CastToTaskStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 43 · prototype

```
UE_API UE::StateTree::ETaskCompletionStatus UE::StateTree::ExecutionContext::CastToTaskStatus(EStateTreeFinishTaskType FinishTask)
```

[Разбор связанной реализации](symbols-0752.md#sym-751612)

<a id="sym-752870"></a>

## UE::StateTree::ExecutionContext::CastToRunStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 44 · prototype

```
UE_API EStateTreeRunStatus UE::StateTree::ExecutionContext::CastToRunStatus(EStateTreeFinishTaskType FinishTask)
```

[Разбор связанной реализации](symbols-0752.md#sym-751613)

<a id="sym-752871"></a>

## UE::StateTree::ExecutionContext::CastToTaskStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 45 · prototype

```
UE_API UE::StateTree::ETaskCompletionStatus UE::StateTree::ExecutionContext::CastToTaskStatus(EStateTreeRunStatus InStatus)
```

[Разбор связанной реализации](symbols-0752.md#sym-751614)

<a id="sym-752872"></a>

## UE::StateTree::ExecutionContext::CastToRunStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 46 · prototype

```
UE_API EStateTreeRunStatus UE::StateTree::ExecutionContext::CastToRunStatus(UE::StateTree::ETaskCompletionStatus InStatus)
```

[Разбор связанной реализации](symbols-0752.md#sym-751615)

<a id="sym-752873"></a>

## UE::StateTree::ExecutionContext::GetTaskCompletionDispatcher

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 50 · prototype

```
UE_API FTaskCompletionDelegateDispatcherContainer UE::StateTree::ExecutionContext::GetTaskCompletionDispatcher(TNotNull<const UStateTree * > StateTree,int32 NodeIndex,UE::StateTree::ETaskCompletionStatus TaskStatus)
```

[Разбор связанной реализации](symbols-0752.md#sym-751691)

Комментарий исходника

```
Find the dispatcher for a task completion if one matches the task node and condition.
```

<a id="sym-752874"></a>

## DECLARE_DELEGATE_RetVal_FourParams

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 65 · prototype

```
DECLARE_DELEGATE_RetVal_FourParams(bool,FOnCollectStateTreeExternalData,const FStateTreeExecutionContext &,const UStateTree *,TArrayView<const FStateTreeExternalDataDesc>,TArrayView<FStateTreeDataView>)
```

Явное объявление · строки 65–65

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCollectStateTreeExternalData,const FStateTreeExecutionContext &,const UStateTree *,TArrayView<const FStateTreeExternalDataDesc>,TArrayView<FStateTreeDataView>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:81  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-752875"></a>

## FStateTreeReadOnlyExecutionContext::FStateTreeReadOnlyExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 75 · prototype

```
UE_API FStateTreeReadOnlyExecutionContext::FStateTreeReadOnlyExecutionContext(TNotNull<UObject * > Owner,TNotNull<const UStateTree * > StateTree,FStateTreeInstanceData & InInstanceData)
```

[Разбор связанной реализации](symbols-0752.md#sym-751616)

<a id="sym-752876"></a>

## FStateTreeReadOnlyExecutionContext::FStateTreeReadOnlyExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 76 · prototype

```
UE_API FStateTreeReadOnlyExecutionContext::FStateTreeReadOnlyExecutionContext(TNotNull<UObject * > Owner,TNotNull<const UStateTree * > StateTree,FStateTreeInstanceStorage & Storage)
```

[Разбор связанной реализации](symbols-0752.md#sym-751617)

<a id="sym-752877"></a>

## FStateTreeReadOnlyExecutionContext::~FStateTreeReadOnlyExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 77 · prototype

```
UE_API FStateTreeReadOnlyExecutionContext::~FStateTreeReadOnlyExecutionContext()
```

[Разбор связанной реализации](symbols-0752.md#sym-751618)

<a id="sym-752878"></a>

## FStateTreeReadOnlyExecutionContext::FStateTreeReadOnlyExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 80 · prototype

```
FStateTreeReadOnlyExecutionContext::FStateTreeReadOnlyExecutionContext(const FStateTreeReadOnlyExecutionContext &)
```

Явное объявление · строки 80–80

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-752879"></a>

## FStateTreeReadOnlyExecutionContext::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 81 · prototype

```
FStateTreeReadOnlyExecutionContext & FStateTreeReadOnlyExecutionContext::operator =(const FStateTreeReadOnlyExecutionContext &)
```

Явное объявление · строки 81–81

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-752880"></a>

## FStateTreeReadOnlyExecutionContext::IsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 89 · function

```
bool FStateTreeReadOnlyExecutionContext::IsValid() const
```

Возвращает результат RootStateTree.IsReadyToRun без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает RootStateTree.IsReadyToRun()
```

<a id="sym-752881"></a>

## FStateTreeReadOnlyExecutionContext::GetOwner

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 95 · function

```
TNotNull<UObject * > FStateTreeReadOnlyExecutionContext::GetOwner() const
```

Применяет унарный оператор & к Owner и возвращает результат.

AST · строки 95–98

```
97 Возвращает &Owner
```

<a id="sym-752882"></a>

## FStateTreeReadOnlyExecutionContext::GetWorld

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 101 · function

```
UWorld * FStateTreeReadOnlyExecutionContext::GetWorld() const
```

Возвращает результат Owner.GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает Owner.GetWorld()
```

<a id="sym-752883"></a>

## FStateTreeReadOnlyExecutionContext::GetStateTree

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 107 · function

```
TNotNull<const UStateTree * > FStateTreeReadOnlyExecutionContext::GetStateTree() const
```

Применяет унарный оператор & к RootStateTree и возвращает результат.

AST · строки 107–110

```
109 Возвращает &RootStateTree
```

<a id="sym-752884"></a>

## FStateTreeReadOnlyExecutionContext::HasEventToProcess

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 113 · function

```
bool FStateTreeReadOnlyExecutionContext::HasEventToProcess(const FGameplayTag Tag) const
```

AST · строки 113–120

```
115 Возвращает Storage.GetEventQueue().GetEventsView().ContainsByPredicate([Tag](const FStateTreeSharedEvent& Event) { check(Event.IsValid()); return Event->Tag.MatchesTag(Tag); })
```

<a id="sym-752885"></a>

## FStateTreeReadOnlyExecutionContext::HasEventToProcess::__anonda6a6e1d0102

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 116 · function

```
FStateTreeReadOnlyExecutionContext::HasEventToProcess::__anonda6a6e1d0102(const FStateTreeSharedEvent& Event)
```

Лямбда AST · строки 116–119

```
115 Захват лямбды — [Tag]
117 Вызывает check(Event.IsValid())
118 Возвращает Event->Tag.MatchesTag(Tag)
```

<a id="sym-752886"></a>

## FStateTreeReadOnlyExecutionContext::GetStateFromHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 123 · function

```
const FCompactStateTreeState * FStateTreeReadOnlyExecutionContext::GetStateFromHandle(const FStateTreeStateHandle StateHandle) const
```

Возвращает результат RootStateTree.GetStateFromHandle с аргументами StateHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает RootStateTree.GetStateFromHandle(StateHandle)
```

<a id="sym-752887"></a>

## FStateTreeReadOnlyExecutionContext::GetNextScheduledTick

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 129 · prototype

```
UE_API FStateTreeScheduledTick FStateTreeReadOnlyExecutionContext::GetNextScheduledTick() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751619)

Комментарий исходника

```
@return the delta time for the next execution context tick.
```

<a id="sym-752888"></a>

## FStateTreeReadOnlyExecutionContext::GetStateTreeRunStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 132 · prototype

```
UE_API EStateTreeRunStatus FStateTreeReadOnlyExecutionContext::GetStateTreeRunStatus() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751622)

Комментарий исходника

```
@return the tree run status.
```

<a id="sym-752889"></a>

## FStateTreeReadOnlyExecutionContext::GetLastTickStatus

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 135 · prototype

```
UE_API EStateTreeRunStatus FStateTreeReadOnlyExecutionContext::GetLastTickStatus() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751623)

Комментарий исходника

```
@return the status of the last tick function
```

<a id="sym-752890"></a>

## FStateTreeReadOnlyExecutionContext::GetActiveFrames

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 138 · prototype

```
UE_API TConstArrayView<FStateTreeExecutionFrame> FStateTreeReadOnlyExecutionContext::GetActiveFrames() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751624)

Комментарий исходника

```
@return reference to the list of currently active frames and states.
```

<a id="sym-752891"></a>

## FStateTreeReadOnlyExecutionContext::GetActiveStateName

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 141 · prototype

```
UE_API FString FStateTreeReadOnlyExecutionContext::GetActiveStateName() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751625)

Комментарий исходника

```
@return the name of the active state.
```

<a id="sym-752892"></a>

## FStateTreeReadOnlyExecutionContext::GetActiveStateNames

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 144 · prototype

```
UE_API TArray<FName> FStateTreeReadOnlyExecutionContext::GetActiveStateNames() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751626)

Комментарий исходника

```
@return the names of all the active state.
```

<a id="sym-752893"></a>

## FStateTreeReadOnlyExecutionContext::GetDebugInfoString

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 148 · prototype

```
UE_API FString FStateTreeReadOnlyExecutionContext::GetDebugInfoString() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751627)

Комментарий исходника

```
@return Debug string describing the current state of the execution
```

<a id="sym-752894"></a>

## FStateTreeReadOnlyExecutionContext::GetStateChangeCount

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 152 · prototype

```
UE_API int32 FStateTreeReadOnlyExecutionContext::GetStateChangeCount() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751628)

<a id="sym-752895"></a>

## FStateTreeReadOnlyExecutionContext::DebugPrintInternalLayout

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 154 · prototype

```
UE_API void FStateTreeReadOnlyExecutionContext::DebugPrintInternalLayout()
```

[Разбор связанной реализации](symbols-0752.md#sym-751629)

<a id="sym-752896"></a>

## FStateTreeReadOnlyExecutionContext::GetInstanceDebugId

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 159 · prototype

```
UE_API FStateTreeInstanceDebugId FStateTreeReadOnlyExecutionContext::GetInstanceDebugId() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751631)

Комментарий исходника

```
A unique Id used by debugging tools to identify the instance.
```

<a id="sym-752897"></a>

## FStateTreeReadOnlyExecutionContext::GetInstanceDebugDescription

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 162 · function

```
FString FStateTreeReadOnlyExecutionContext::GetInstanceDebugDescription() const
```

Возвращает результат GetInstanceDescriptionInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает GetInstanceDescriptionInternal()
```

<a id="sym-752898"></a>

## FStateTreeReadOnlyExecutionContext::SetOuterTraceId

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 167 · function

```
void FStateTreeReadOnlyExecutionContext::SetOuterTraceId(const uint64 Id) const
```

Выполняет присваивание OuterTraceId из Id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–170

```
169 Записывает в OuterTraceId значение Id
```

<a id="sym-752899"></a>

## FStateTreeReadOnlyExecutionContext::GetOuterTraceId

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 172 · function

```
uint64 FStateTreeReadOnlyExecutionContext::GetOuterTraceId() const
```

AST · строки 172–175

```
174 Возвращает OuterTraceId
```

<a id="sym-752900"></a>

## FStateTreeReadOnlyExecutionContext::SetNodeCustomDebugTraceData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 177 · function

```
void FStateTreeReadOnlyExecutionContext::SetNodeCustomDebugTraceData(UE::StateTreeTrace::FNodeCustomDebugData && DebugData) const
```

AST · строки 177–183

```
179 Вызывает ensureMsgf(!NodeCustomDebugTraceData .IsSet() , TEXT("CustomData is not expected to be already set." " This might indicate nested calls to SetNodeCustomDebugTraceData without calls to a trace macro"))
182 Записывает в NodeCustomDebugTraceData значение MoveTemp(DebugData)
```

<a id="sym-752901"></a>

## FStateTreeReadOnlyExecutionContext::StealNodeCustomDebugTraceData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 185 · function

```
UE::StateTreeTrace::FNodeCustomDebugData FStateTreeReadOnlyExecutionContext::StealNodeCustomDebugTraceData() const
```

Возвращает результат MoveTemp с аргументами NodeCustomDebugTraceData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает MoveTemp(NodeCustomDebugTraceData)
```

<a id="sym-752902"></a>

## FStateTreeReadOnlyExecutionContext::SetOuterTraceId

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 190 · function

```
void FStateTreeReadOnlyExecutionContext::SetOuterTraceId(const uint64 Id) const
```

AST · строки 190–192

```
191 Пустое тело функции.
```

<a id="sym-752903"></a>

## FStateTreeReadOnlyExecutionContext::GetOuterTraceId

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 194 · function

```
uint64 FStateTreeReadOnlyExecutionContext::GetOuterTraceId() const
```

AST · строки 194–197

```
196 Возвращает 0
```

<a id="sym-752904"></a>

## FStateTreeReadOnlyExecutionContext::GetInstanceDescriptionInternal

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 202 · prototype

```
UE_API FString FStateTreeReadOnlyExecutionContext::GetInstanceDescriptionInternal() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751630)

Комментарий исходника

```
@return Description used as prefix by STATETREE_LOG and STATETREE_CLOG, Owner name by default.
```

<a id="sym-752905"></a>

## FStateTreeMinimalExecutionContext::FStateTreeMinimalExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 228 · prototype

```
UE_API FStateTreeMinimalExecutionContext::FStateTreeMinimalExecutionContext(UObject & Owner,const UStateTree & StateTree,FStateTreeInstanceData & InInstanceData)
```

[Разбор связанной реализации](symbols-0752.md#sym-751632)

<a id="sym-752906"></a>

## FStateTreeMinimalExecutionContext::FStateTreeMinimalExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 230 · prototype

```
UE_API FStateTreeMinimalExecutionContext::FStateTreeMinimalExecutionContext(UObject & Owner,const UStateTree & StateTree,FStateTreeInstanceStorage & Storage)
```

[Разбор связанной реализации](symbols-0752.md#sym-751633)

<a id="sym-752907"></a>

## FStateTreeMinimalExecutionContext::FStateTreeMinimalExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 231 · prototype

```
UE_API FStateTreeMinimalExecutionContext::FStateTreeMinimalExecutionContext(TNotNull<UObject * > Owner,TNotNull<const UStateTree * > StateTree,FStateTreeInstanceData & InInstanceData)
```

[Разбор связанной реализации](symbols-0752.md#sym-751634)

<a id="sym-752908"></a>

## FStateTreeMinimalExecutionContext::FStateTreeMinimalExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 232 · prototype

```
UE_API FStateTreeMinimalExecutionContext::FStateTreeMinimalExecutionContext(TNotNull<UObject * > Owner,TNotNull<const UStateTree * > StateTree,FStateTreeInstanceStorage & Storage)
```

[Разбор связанной реализации](symbols-0752.md#sym-751635)

<a id="sym-752909"></a>

## FStateTreeMinimalExecutionContext::~FStateTreeMinimalExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 233 · prototype

```
UE_API FStateTreeMinimalExecutionContext::~FStateTreeMinimalExecutionContext()
```

[Разбор связанной реализации](symbols-0752.md#sym-751636)

<a id="sym-752910"></a>

## FStateTreeMinimalExecutionContext::FStateTreeMinimalExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 236 · prototype

```
FStateTreeMinimalExecutionContext::FStateTreeMinimalExecutionContext(const FStateTreeMinimalExecutionContext &)
```

Явное объявление · строки 236–236

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-752911"></a>

## FStateTreeMinimalExecutionContext::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 237 · prototype

```
FStateTreeMinimalExecutionContext & FStateTreeMinimalExecutionContext::operator =(const FStateTreeMinimalExecutionContext &)
```

Явное объявление · строки 237–237

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-752912"></a>

## FStateTreeMinimalExecutionContext::AddScheduledTickRequest

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 247 · prototype

```
UE_API UE::StateTree::FScheduledTickHandle FStateTreeMinimalExecutionContext::AddScheduledTickRequest(FStateTreeScheduledTick ScheduledTick)
```

[Разбор связанной реализации](symbols-0752.md#sym-751637)

Комментарий исходника

```
Adds a scheduled tick request.
The result of GetNextScheduledTick is affected by the request.
This allows a specific task to control when the tree ticks.
@note A request with a higher priority will supersede all other requests.
ex: Task A request a custom time of 1FPS and Task B request a custom time of 2FPS. Both tasks will tick at 1FPS.
```

<a id="sym-752913"></a>

## FStateTreeMinimalExecutionContext::UpdateScheduledTickRequest

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 250 · prototype

```
UE_API void FStateTreeMinimalExecutionContext::UpdateScheduledTickRequest(UE::StateTree::FScheduledTickHandle Handle,FStateTreeScheduledTick ScheduledTick)
```

[Разбор связанной реализации](symbols-0752.md#sym-751638)

Комментарий исходника

```
Updates the scheduled tick of a previous request.
```

<a id="sym-752914"></a>

## FStateTreeMinimalExecutionContext::RemoveScheduledTickRequest

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 253 · prototype

```
UE_API void FStateTreeMinimalExecutionContext::RemoveScheduledTickRequest(UE::StateTree::FScheduledTickHandle Handle)
```

[Разбор связанной реализации](symbols-0752.md#sym-751639)

Комментарий исходника

```
Removes a scheduled tick request.
```

<a id="sym-752915"></a>

## FStateTreeMinimalExecutionContext::SendEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 256 · prototype

```
UE_API void FStateTreeMinimalExecutionContext::SendEvent(const FGameplayTag Tag,const FConstStructView Payload=FConstStructView (),const FName Origin=FName ())
```

[Разбор связанной реализации](symbols-0752.md#sym-751640)

Комментарий исходника

```
Sends event for the StateTree.
```

<a id="sym-752916"></a>

## FStateTreeMinimalExecutionContext::GetMutableExecutionExtension

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 264 · prototype

```
UE_API FStateTreeExecutionExtension * FStateTreeMinimalExecutionContext::GetMutableExecutionExtension() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751641)

Комментарий исходника

```
Get ExecutionExtension from InstanceStorage for less indirections
The user is responsible for validity of the result, re-call the getter when needed
@return ExecutionExtension from InstanceStorage. could be null if Extension hasn't been set or Instance Storage has been reset.
```

<a id="sym-752917"></a>

## FStateTreeMinimalExecutionContext::ScheduleNextTick

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 267 · prototype

```
UE_API void FStateTreeMinimalExecutionContext::ScheduleNextTick(UE::StateTree::ETickReason Reason=UE::StateTree::ETickReason::None)
```

[Разбор связанной реализации](symbols-0752.md#sym-751642)

Комментарий исходника

```
Informs the owner when the instance of the tree must woke up from a scheduled tick sleep.
```

<a id="sym-752918"></a>

## FStateTreeExecutionContext::FStateTreeExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 332 · prototype

```
UE_API FStateTreeExecutionContext::FStateTreeExecutionContext(UObject & InOwner,const UStateTree & InStateTree,FStateTreeInstanceData & InInstanceData,const FOnCollectStateTreeExternalData & CollectExternalDataCallback={},const EStateTreeRecordTransitions RecordTransitions=EStateTreeRecordTransitions::No)
```

[Разбор связанной реализации](symbols-0752.md#sym-751653)

<a id="sym-752919"></a>

## FStateTreeExecutionContext::FStateTreeExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 334 · prototype

```
UE_API FStateTreeExecutionContext::FStateTreeExecutionContext(const FStateTreeExecutionContext & InContextToCopy,const UStateTree & InStateTree,FStateTreeInstanceData & InInstanceData)
```

[Разбор связанной реализации](symbols-0752.md#sym-751655)

Комментарий исходника

```
Construct an execution context from a parent context and another tree. Useful to run a subtree from the parent context with the same schema.
```

<a id="sym-752920"></a>

## FStateTreeExecutionContext::FStateTreeExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 335 · prototype

```
UE_API FStateTreeExecutionContext::FStateTreeExecutionContext(TNotNull<UObject * > Owner,TNotNull<const UStateTree * > StateTree,FStateTreeInstanceData & InInstanceData,const FOnCollectStateTreeExternalData & CollectExternalDataCallback={},const EStateTreeRecordTransitions RecordTransitions=EStateTreeRecordTransitions::No)
```

[Разбор связанной реализации](symbols-0752.md#sym-751654)

<a id="sym-752921"></a>

## FStateTreeExecutionContext::FStateTreeExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 337 · prototype

```
UE_API FStateTreeExecutionContext::FStateTreeExecutionContext(const FStateTreeExecutionContext & InContextToCopy,TNotNull<const UStateTree * > StateTree,FStateTreeInstanceData & InInstanceData)
```

[Разбор связанной реализации](symbols-0752.md#sym-751656)

Комментарий исходника

```
Construct an execution context from a parent context and another tree. Useful to run a subtree from the parent context with the same schema.
```

<a id="sym-752922"></a>

## FStateTreeExecutionContext::~FStateTreeExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 338 · prototype

```
UE_API FStateTreeExecutionContext::~FStateTreeExecutionContext()
```

[Разбор связанной реализации](symbols-0752.md#sym-751657)

<a id="sym-752923"></a>

## FStateTreeExecutionContext::FStateTreeExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 341 · prototype

```
FStateTreeExecutionContext::FStateTreeExecutionContext(const FStateTreeExecutionContext &)
```

Явное объявление · строки 341–341

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-752924"></a>

## FStateTreeExecutionContext::operator =

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 342 · prototype

```
FStateTreeExecutionContext & FStateTreeExecutionContext::operator =(const FStateTreeExecutionContext &)
```

Явное объявление · строки 342–342

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-752925"></a>

## FStateTreeExecutionContext::SetCollectExternalDataCallback

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 346 · prototype

```
UE_API void FStateTreeExecutionContext::SetCollectExternalDataCallback(const FOnCollectStateTreeExternalData & Callback)
```

[Разбор связанной реализации](symbols-0752.md#sym-751658)

Комментарий исходника

```
Sets callback used to collect external data views during State Tree execution.
```

<a id="sym-752926"></a>

## FStateTreeExecutionContext::SetLinkedStateTreeOverrides

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 353 · prototype

```
UE_API void FStateTreeExecutionContext::SetLinkedStateTreeOverrides(const FStateTreeReferenceOverrides * InLinkedStateTreeOverrides)
```

[Разбор связанной реализации](symbols-0752.md#sym-751659)

Комментарий исходника

```
Overrides for linked State Trees. This table is used to override State Tree references on linked states.
If a linked state's tag is exact match of the tag specified on the table, the reference from the table is used instead.
```

<a id="sym-752927"></a>

## FStateTreeExecutionContext::SetLinkedStateTreeOverrides

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 359 · prototype

```
UE_API void FStateTreeExecutionContext::SetLinkedStateTreeOverrides(FStateTreeReferenceOverrides InLinkedStateTreeOverrides)
```

[Разбор связанной реализации](symbols-0752.md#sym-751660)

Комментарий исходника

```
Overrides for linked State Trees. This table is used to override State Tree references on linked states.
If a linked state's tag is exact match of the tag specified on the table, the reference from the table is used instead.
```

<a id="sym-752928"></a>

## FStateTreeExecutionContext::GetLinkedStateTreeOverrideForTag

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 362 · prototype

```
UE_API const FStateTreeReference * FStateTreeExecutionContext::GetLinkedStateTreeOverrideForTag(const FGameplayTag StateTag) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751661)

Комментарий исходника

```
@return the first state tree reference set by SetLinkedStateTreeOverrides that matches the StateTag. Or null if not found.
```

<a id="sym-752929"></a>

## FStateTreeExecutionContext::FExternalGlobalParameters::Add

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 368 · prototype

```
UE_API bool FStateTreeExecutionContext::FExternalGlobalParameters::Add(const FPropertyBindingCopyInfo & Copy,uint8 * InParameterMemory)
```

[Разбор связанной реализации](symbols-0752.md#sym-751662)

Комментарий исходника

```
Add memory mapping, this expects InParameterMemory to resolve correctly for the SourceLeafProperty and SourceIndirection
```

<a id="sym-752930"></a>

## FStateTreeExecutionContext::FExternalGlobalParameters::Find

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 369 · prototype

```
UE_API uint8 * FStateTreeExecutionContext::FExternalGlobalParameters::Find(const FPropertyBindingCopyInfo & Copy) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751663)

<a id="sym-752931"></a>

## FStateTreeExecutionContext::FExternalGlobalParameters::Reset

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 370 · prototype

```
UE_API void FStateTreeExecutionContext::FExternalGlobalParameters::Reset()
```

[Разбор связанной реализации](symbols-0752.md#sym-751664)

<a id="sym-752932"></a>

## FStateTreeExecutionContext::SetExternalGlobalParameters

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 374 · prototype

```
UE_API void FStateTreeExecutionContext::SetExternalGlobalParameters(const FExternalGlobalParameters * Parameters)
```

[Разбор связанной реализации](symbols-0752.md#sym-751665)

<a id="sym-752933"></a>

## FStateTreeExecutionContext::GetInstanceData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 377 · function

```
const FStateTreeInstanceData * FStateTreeExecutionContext::GetInstanceData() const
```

Применяет унарный оператор & к InstanceData и возвращает результат.

AST · строки 377–380

```
379 Возвращает &InstanceData
```

<a id="sym-752934"></a>

## FStateTreeExecutionContext::GetMutableInstanceData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 383 · function

```
FStateTreeInstanceData * FStateTreeExecutionContext::GetMutableInstanceData() const
```

Применяет унарный оператор & к InstanceData и возвращает результат.

AST · строки 383–386

```
385 Возвращает &InstanceData
```

<a id="sym-752935"></a>

## FStateTreeExecutionContext::GetEventQueue

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 389 · function

```
const FStateTreeEventQueue & FStateTreeExecutionContext::GetEventQueue() const
```

Возвращает результат InstanceData.GetEventQueue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 389–392

```
391 Возвращает InstanceData.GetEventQueue()
```

<a id="sym-752936"></a>

## FStateTreeExecutionContext::GetMutableEventQueue

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 395 · function

```
FStateTreeEventQueue & FStateTreeExecutionContext::GetMutableEventQueue() const
```

Возвращает результат InstanceData.GetMutableEventQueue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 395–398

```
397 Возвращает InstanceData.GetMutableEventQueue()
```

<a id="sym-752937"></a>

## FStateTreeExecutionContext::MakeWeakExecutionContext

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 401 · prototype

```
UE_API FStateTreeWeakExecutionContext FStateTreeExecutionContext::MakeWeakExecutionContext() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751671)

Комментарий исходника

```
@return a weak context to interact with the state tree instance data that can be stored for later uses.
```

<a id="sym-752938"></a>

## FStateTreeExecutionContext::MakeWeakTaskRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 409 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API FStateTreeWeakTaskRef FStateTreeExecutionContext::MakeWeakTaskRef(const FStateTreeTaskBase & Node) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751672)

<a id="sym-752939"></a>

## FStateTreeExecutionContext::MakeWeakTaskRefFromInstanceData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 419 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FStateTreeWeakTaskRef FStateTreeExecutionContext::MakeWeakTaskRefFromInstanceData(const T & InInstanceData) const
```

AST · строки 419–423

```
421 Вызывает check(&CurrentNodeInstanceData.template GetMutable<T>() == &InInstanceData)
422 Возвращает MakeWeakTaskRefInternal()
```

<a id="sym-752940"></a>

## FStateTreeExecutionContext::MakeWeakTaskRefFromInstanceDataPtr

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 433 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS FStateTreeWeakTaskRef FStateTreeExecutionContext::MakeWeakTaskRefFromInstanceDataPtr(const T * InInstanceData) const
```

AST · строки 433–437

```
435 Вызывает check(CurrentNodeInstanceData.template GetMutablePtr<T>() == InInstanceData)
436 Возвращает MakeWeakTaskRefInternal()
```

<a id="sym-752941"></a>

## FStateTreeExecutionContext::Start

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 477 · prototype

```
UE_API EStateTreeRunStatus FStateTreeExecutionContext::Start()
```

[Разбор связанной реализации](symbols-0752.md#sym-751675)

Комментарий исходника

```
Start executing.
@return Tree execution status after the start.
```

<a id="sym-752942"></a>

## FStateTreeExecutionContext::Start

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 484 · prototype

```
UE_API EStateTreeRunStatus FStateTreeExecutionContext::Start(FConstStructView InitialGlobalParameters)
```

[Разбор связанной реализации](symbols-0752.md#sym-751676)

Комментарий исходника

```
Start executing.
@param InitialGlobalParameters Optional override of parameters initial values
@return Tree execution status after the start.
```

<a id="sym-752943"></a>

## FStateTreeExecutionContext::Start

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 490 · prototype

```
UE_API EStateTreeRunStatus FStateTreeExecutionContext::Start(FStartParameters Parameter)
```

[Разбор связанной реализации](symbols-0752.md#sym-751678)

Комментарий исходника

```
Start executing.
@return Tree execution status after the start.
```

<a id="sym-752944"></a>

## FStateTreeExecutionContext::Start

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 493 · prototype

```
UE_API EStateTreeRunStatus FStateTreeExecutionContext::Start(const FInstancedPropertyBag * InitialGlobalParameters,int32 RandomSeed=-1)
```

[Разбор связанной реализации](symbols-0752.md#sym-751674)

<a id="sym-752945"></a>

## FStateTreeExecutionContext::Stop

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 500 · prototype

```
UE_API EStateTreeRunStatus FStateTreeExecutionContext::Stop(const EStateTreeRunStatus CompletionStatus=EStateTreeRunStatus::Stopped)
```

[Разбор связанной реализации](symbols-0752.md#sym-751679)

Комментарий исходника

```
Stop executing if the tree is running.
@param CompletionStatus Status (and terminal state) reported in the transition when the tree is stopped.
@return Tree execution status at stop, can be CompletionStatus, or earlier status if the tree is not running.
```

<a id="sym-752946"></a>

## FStateTreeExecutionContext::Tick

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 507 · prototype

```
UE_API EStateTreeRunStatus FStateTreeExecutionContext::Tick(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0752.md#sym-751682)

Комментарий исходника

```
Tick the state tree logic, updates the tasks and triggers transitions.
@param DeltaTime time to advance the logic.
@returns tree run status after the tick.
```

<a id="sym-752947"></a>

## FStateTreeExecutionContext::TickUpdateTasks

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 515 · prototype

```
UE_API EStateTreeRunStatus FStateTreeExecutionContext::TickUpdateTasks(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0752.md#sym-751683)

Комментарий исходника

```
Tick the state tree logic partially, updates the tasks.
For full update TickTriggerTransitions() should be called after.
@param DeltaTime time to advance the logic.
@returns tree run status after the partial tick.
```

<a id="sym-752948"></a>

## FStateTreeExecutionContext::TickTriggerTransitions

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 522 · prototype

```
UE_API EStateTreeRunStatus FStateTreeExecutionContext::TickTriggerTransitions()
```

[Разбор связанной реализации](symbols-0752.md#sym-751684)

Комментарий исходника

```
Tick the state tree logic partially, triggers the transitions.
For full update TickUpdateTasks() should be called before.
@returns tree run status after the partial tick.
```

<a id="sym-752949"></a>

## FStateTreeExecutionContext::BroadcastDelegate

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 528 · prototype

```
UE_API void FStateTreeExecutionContext::BroadcastDelegate(const FStateTreeDelegateDispatcher & Dispatcher)
```

[Разбор связанной реализации](symbols-0752.md#sym-751690)

Комментарий исходника

```
Broadcasts the delegate.
It executes bound delegates immediately and triggers bound transitions (when transitions are evaluated).
```

<a id="sym-752950"></a>

## FStateTreeExecutionContext::AddDelegateListener

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 532 · prototype

```
UE_API bool FStateTreeExecutionContext::AddDelegateListener(const FStateTreeDelegateListener & Listener,FSimpleDelegate Delegate)
```

[Разбор связанной реализации](symbols-0752.md#sym-751693)

Комментарий исходника

```
Adds delegate listener.
```

<a id="sym-752951"></a>

## FStateTreeExecutionContext::BindDelegate

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 539 · prototype

```
UE_API void FStateTreeExecutionContext::BindDelegate(const FStateTreeDelegateListener & Listener,FSimpleDelegate Delegate)
```

[Разбор связанной реализации](symbols-0752.md#sym-751694)

Комментарий исходника

```
Registers the delegate to the listener.
If the listener was previously registered, then unregister it first before registering it again with the new delegate callback.
The listener is bound to a dispatcher in the editor.
```

<a id="sym-752952"></a>

## FStateTreeExecutionContext::RemoveDelegateListener

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 543 · prototype

```
UE_API void FStateTreeExecutionContext::RemoveDelegateListener(const FStateTreeDelegateListener & Listener)
```

[Разбор связанной реализации](symbols-0752.md#sym-751695)

Комментарий исходника

```
Removes delegate listener.
```

<a id="sym-752953"></a>

## FStateTreeExecutionContext::UnbindDelegate

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 546 · prototype

```
UE_API void FStateTreeExecutionContext::UnbindDelegate(const FStateTreeDelegateListener & Listener)
```

[Разбор связанной реализации](symbols-0752.md#sym-751696)

Комментарий исходника

```
Unregisters the callback bound to the listener.
```

<a id="sym-752954"></a>

## FStateTreeExecutionContext::ForEachEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 553 · function

```
TEnableIf<TIsInvocable<TFunc,FStateTreeSharedEvent>::Value,void>::Type FStateTreeExecutionContext::ForEachEvent(TFunc && Function) const
```

AST · строки 553–560

```
555 Если (!EventQueue)
557   Завершает вызов без значения
559 Вызывает EventQueue->ForEachEvent(Function)
```

<a id="sym-752955"></a>

## FStateTreeExecutionContext::ForEachEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 568 · function

```
TEnableIf<TIsInvocable<TFunc,FStateTreeEvent>::Value,void>::Type FStateTreeExecutionContext::ForEachEvent(TFunc && Function) const
```

AST · строки 568–578

```
570 Если (!EventQueue)
572   Завершает вызов без значения
574 Вызывает EventQueue->ForEachEvent([Function](const FStateTreeSharedEvent& Event) { return Function(*Event); })
```

<a id="sym-752956"></a>

## FStateTreeExecutionContext::ForEachEvent::__anonda6a6e1d0202

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 575 · function

```
FStateTreeExecutionContext::ForEachEvent::__anonda6a6e1d0202(const FStateTreeSharedEvent& Event)
```

Лямбда AST · строки 575–577

```
574 Захват лямбды — [Function]
576 Возвращает Function(*Event)
```

<a id="sym-752957"></a>

## FStateTreeExecutionContext::GetMutableEventsToProcessView

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 581 · function

```
TArrayView<FStateTreeSharedEvent> FStateTreeExecutionContext::GetMutableEventsToProcessView()
```

AST · строки 581–584

```
583 Возвращает EventQueue ? EventQueue->GetMutableEventsView() : TArrayView<FStateTreeSharedEvent>()
```

<a id="sym-752958"></a>

## FStateTreeExecutionContext::GetEventsToProcessView

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 587 · function

```
TConstArrayView<FStateTreeSharedEvent> FStateTreeExecutionContext::GetEventsToProcessView() const
```

AST · строки 587–590

```
589 Возвращает EventQueue ? EventQueue->GetMutableEventsView() : TArrayView<FStateTreeSharedEvent>()
```

<a id="sym-752959"></a>

## FStateTreeExecutionContext::ConsumeEvent

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 593 · prototype

```
UE_API void FStateTreeExecutionContext::ConsumeEvent(const FStateTreeSharedEvent & Event)
```

[Разбор связанной реализации](symbols-0752.md#sym-751697)

Комментарий исходника

```
Consumes and removes the specified event from the event queue.
```

<a id="sym-752960"></a>

## FStateTreeExecutionContext::GetCurrentlyProcessedNodeIndex

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 595 · function

```
FStateTreeIndex16 FStateTreeExecutionContext::GetCurrentlyProcessedNodeIndex() const
```

Возвращает результат FStateTreeIndex16 с аргументами CurrentNodeIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 595–598

```
597 Возвращает FStateTreeIndex16(CurrentNodeIndex)
```

<a id="sym-752961"></a>

## FStateTreeExecutionContext::GetCurrentlyProcessedNodeInstanceData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 600 · function

```
FStateTreeDataHandle FStateTreeExecutionContext::GetCurrentlyProcessedNodeInstanceData() const
```

AST · строки 600–603

```
602 Возвращает CurrentNodeDataHandle
```

<a id="sym-752962"></a>

## FStateTreeExecutionContext::GetCurrentlyProcessedNode

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 607 · function

```
FStateTreeDataHandle FStateTreeExecutionContext::GetCurrentlyProcessedNode() const
```

AST · строки 607–610

```
609 Возвращает CurrentNodeDataHandle
```

<a id="sym-752963"></a>

## FStateTreeExecutionContext::GetCurrentlyProcessedState

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 613 · function

```
FStateTreeStateHandle FStateTreeExecutionContext::GetCurrentlyProcessedState() const
```

AST · строки 613–616

```
615 Возвращает CurrentlyProcessedState
```

<a id="sym-752964"></a>

## FStateTreeExecutionContext::GetCurrentlyProcessedFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 619 · function

```
const FStateTreeExecutionFrame * FStateTreeExecutionContext::GetCurrentlyProcessedFrame() const
```

AST · строки 619–622

```
621 Возвращает CurrentlyProcessedFrame
```

<a id="sym-752965"></a>

## FStateTreeExecutionContext::GetCurrentlyProcessedParentFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 625 · function

```
const FStateTreeExecutionFrame * FStateTreeExecutionContext::GetCurrentlyProcessedParentFrame() const
```

AST · строки 625–628

```
627 Возвращает CurrentlyProcessedParentFrame
```

<a id="sym-752966"></a>

## FStateTreeExecutionContext::GetCurrentlyProcessedTemporaryStorage

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 631 · function

```
TSharedPtr<UE::StateTree::ExecutionContext::ITemporaryStorage> FStateTreeExecutionContext::GetCurrentlyProcessedTemporaryStorage() const
```

Возвращает результат GetCurrentlyProcessedStateSelection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 631–634

```
633 Возвращает GetCurrentlyProcessedStateSelection()
```

<a id="sym-752967"></a>

## FStateTreeExecutionContext::GetContextDataDescs

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 637 · function

```
TConstArrayView<FStateTreeExternalDataDesc> FStateTreeExecutionContext::GetContextDataDescs() const
```

Возвращает результат RootStateTree.GetContextDataDescs без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 637–640

```
639 Возвращает RootStateTree.GetContextDataDescs()
```

<a id="sym-752968"></a>

## FStateTreeExecutionContext::SetContextData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 643 · function

```
void FStateTreeExecutionContext::SetContextData(const FStateTreeExternalDataHandle Handle,FStateTreeDataView DataView)
```

AST · строки 643–648

```
645 Вызывает check(Handle.IsValid())
646 Вызывает check(Handle.DataHandle.GetSource() == EStateTreeDataSourceType::ContextData)
647 Записывает в ContextAndExternalDataViews[Handle.DataHandle.GetIndex()] значение DataView
```

<a id="sym-752969"></a>

## FStateTreeExecutionContext::SetContextDataByName

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 651 · prototype

```
UE_API bool FStateTreeExecutionContext::SetContextDataByName(const FName Name,FStateTreeDataView DataView)
```

[Разбор связанной реализации](symbols-0752.md#sym-751667)

Комментарий исходника

```
Sets the context data based on name (name is defined in the schema), returns true if data was found
```

<a id="sym-752970"></a>

## FStateTreeExecutionContext::GetContextDataByName

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 654 · prototype

```
UE_API FStateTreeDataView FStateTreeExecutionContext::GetContextDataByName(const FName Name) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751669)

Комментарий исходника

```
@return the context data based on name (name is defined in the schema)
```

<a id="sym-752971"></a>

## FStateTreeExecutionContext::AreContextDataViewsValid

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 657 · prototype

```
UE_API bool FStateTreeExecutionContext::AreContextDataViewsValid() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751666)

Комментарий исходника

```
@return True if all context data pointers are set.
```

<a id="sym-752972"></a>

## FStateTreeExecutionContext::GetExternalData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 665 · function

```
T::DataType & FStateTreeExecutionContext::GetExternalData(const T Handle) const
```

Границы Ctags · строки 665–672

```
667 Вызывает check(Handle.IsValid())
668 Вызывает check(Handle.DataHandle.GetSource() == EStateTreeDataSourceType::ExternalData)
669 Вызывает check(CurrentlyProcessedFrame)
670 Вызывает check(CurrentlyProcessedFrame->StateTree->ExternalDataDescs[Handle.DataHandle.GetIndex()].Requirement != EStateTreeExternalDataRequirement::Optional)
671 Возвращает ContextAndExternalDataViews[CurrentlyProcessedFrame->ExternalDataBaseIndex.Get() + Handle.DataHandle.GetIndex()].template GetMutable<typename T::DataType>()
```

<a id="sym-752973"></a>

## FStateTreeExecutionContext::GetExternalDataPtr

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 680 · function

```
T::DataType * FStateTreeExecutionContext::GetExternalDataPtr(const T Handle) const
```

AST · строки 680–689

```
682 Если (Handle.IsValid())
684   Вызывает check(CurrentlyProcessedFrame)
685   Вызывает check(Handle.DataHandle.GetSource() == EStateTreeDataSourceType::ExternalData)
686   Возвращает ContextAndExternalDataViews[CurrentlyProcessedFrame->ExternalDataBaseIndex.Get() + Handle.DataHandle.GetIndex()].template GetMutablePtr<typename T::DataType>()
688 Возвращает nullptr
```

<a id="sym-752974"></a>

## FStateTreeExecutionContext::GetExternalDataView

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 691 · function

```
FStateTreeDataView FStateTreeExecutionContext::GetExternalDataView(const FStateTreeExternalDataHandle Handle)
```

AST · строки 691–700

```
693 Если (Handle.IsValid())
695   Вызывает check(CurrentlyProcessedFrame)
696   Вызывает check(Handle.DataHandle.GetSource() == EStateTreeDataSourceType::ExternalData)
697   Возвращает ContextAndExternalDataViews[CurrentlyProcessedFrame->ExternalDataBaseIndex.Get() + Handle.DataHandle.GetIndex()]
699 Возвращает FStateTreeDataView()
```

<a id="sym-752975"></a>

## FStateTreeExecutionContext::GetInstanceDataPtr

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 704 · function

```
T * FStateTreeExecutionContext::GetInstanceDataPtr(const FStateTreeNodeBase & Node) const
```

AST · строки 704–708

```
706 Вызывает check(CurrentNodeDataHandle == Node.InstanceDataHandle)
707 Возвращает CurrentNodeInstanceData.template GetMutablePtr<T>()
```

<a id="sym-752976"></a>

## FStateTreeExecutionContext::GetInstanceData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 712 · function

```
T & FStateTreeExecutionContext::GetInstanceData(const FStateTreeNodeBase & Node) const
```

Границы Ctags · строки 712–716

```
714 Вызывает check(CurrentNodeDataHandle == Node.InstanceDataHandle)
715 Возвращает CurrentNodeInstanceData.template GetMutable<T>()
```

<a id="sym-752977"></a>

## FStateTreeExecutionContext::GetInstanceData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 720 · function

```
T::FInstanceDataType & FStateTreeExecutionContext::GetInstanceData(const T & Node) const
```

Границы Ctags · строки 720–725

```
722 Операция — static_assert(TIsDerivedFrom<T, FStateTreeNodeBase>::IsDerived, "Expecting Node to derive from FStateTreeNodeBase.");
723 Вызывает check(CurrentNodeDataHandle == Node.InstanceDataHandle)
724 Возвращает CurrentNodeInstanceData.template GetMutable<typename T::FInstanceDataType>()
```

<a id="sym-752978"></a>

## FStateTreeExecutionContext::GetExecutionRuntimeDataPtr

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 729 · function

```
T * FStateTreeExecutionContext::GetExecutionRuntimeDataPtr(const FStateTreeNodeBase & Node) const
```

AST · строки 729–733

```
731 Вызывает check(CurrentNodeDataHandle == Node.InstanceDataHandle && Node.InstanceDataHandle.IsValid())
732 Возвращает GetExecutionRuntimeDataView().template GetMutablePtr<T>()
```

<a id="sym-752979"></a>

## FStateTreeExecutionContext::GetExecutionRuntimeData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 737 · function

```
T & FStateTreeExecutionContext::GetExecutionRuntimeData(const FStateTreeNodeBase & Node) const
```

Границы Ctags · строки 737–741

```
739 Вызывает check(CurrentNodeDataHandle == Node.InstanceDataHandle && Node.InstanceDataHandle.IsValid())
740 Возвращает GetExecutionRuntimeDataView().template GetMutable<T>()
```

<a id="sym-752980"></a>

## FStateTreeExecutionContext::GetExecutionRuntimeData

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 745 · function

```
T::FExecutionRuntimeDataType & FStateTreeExecutionContext::GetExecutionRuntimeData(const T & Node) const
```

Границы Ctags · строки 745–750

```
747 Операция — static_assert(TIsDerivedFrom<T, FStateTreeNodeBase>::IsDerived, "Expecting Node to derive from FStateTreeNodeBase.");
748 Вызывает check(CurrentNodeDataHandle == Node.InstanceDataHandle && Node.InstanceDataHandle.IsValid())
749 Возвращает GetExecutionRuntimeDataView().template GetMutable<typename T::FExecutionRuntimeDataType>()
```

<a id="sym-752981"></a>

## FStateTreeExecutionContext::GetInstanceDataStructRef

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 754 · function

```
TStateTreeInstanceDataStructRef<typename T::FInstanceDataType> FStateTreeExecutionContext::GetInstanceDataStructRef(const T & Node) const
```

AST · строки 754–759

```
756 Операция — static_assert(TIsDerivedFrom<T, FStateTreeNodeBase>::IsDerived, "Expecting Node to derive from FStateTreeNodeBase.");
757 Вызывает check(CurrentlyProcessedFrame)
758 Возвращает TStateTreeInstanceDataStructRef<typename T::FInstanceDataType>(InstanceData, *CurrentlyProcessedFrame, Node.InstanceDataHandle)
```

<a id="sym-752982"></a>

## FStateTreeExecutionContext::RequestTransition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 768 · prototype

```
UE_API void FStateTreeExecutionContext::RequestTransition(const FStateTreeTransitionRequest & Request)
```

[Разбор связанной реализации](symbols-0752.md#sym-751698)

Комментарий исходника

```
Requests transition to a state.
If called during during transition processing (e.g. from FStateTreeTaskBase::TriggerTransitions()) the transition
is attempted to be activate immediately (it can fail e.g. because of preconditions on a target state).
If called outside the transition handling, the request is buffered and handled at the beginning of next transition processing.
@param Request The state to transition to.
```

<a id="sym-752983"></a>

## FStateTreeExecutionContext::RequestTransition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 779 · prototype

```
UE_API void FStateTreeExecutionContext::RequestTransition(FStateTreeStateHandle TargetState,EStateTreeTransitionPriority Priority=EStateTreeTransitionPriority::Normal,EStateTreeSelectionFallback Fallback=EStateTreeSelectionFallback::None)
```

[Разбор связанной реализации](symbols-0752.md#sym-751699)

Комментарий исходника

```
Requests transition to a state.
If called during during transition processing (e.g. from FStateTreeTaskBase::TriggerTransitions()) the transition
is attempted to be activate immediately (it can fail e.g. because of preconditions on a target state).
If called outside the transition handling, the request is buffered and handled at the beginning of next transition processing.
@param TargetState The state to transition to.
@param Priority The priority of the transition.
@param Fallback of the transition if it fails to select the target state.
```

<a id="sym-752984"></a>

## FStateTreeExecutionContext::FinishTask

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 787 · prototype

```
UE_API void FStateTreeExecutionContext::FinishTask(const FStateTreeTaskBase & Task,EStateTreeFinishTaskType FinishType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751700)

Комментарий исходника

```
Finishes a task. This fails if the Task is not currently the processed node.
ie. Must be called from inside a FStateTreeTaskBase EnterState, ExitState, StateCompleted, Tick, TriggerTransitions.
If called during tick processing, then the state completes immediately.
If called outside of the tick processing, then the request is buffered and handled on the next tick.
```

<a id="sym-752985"></a>

## FStateTreeExecutionContext::FinishTask

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 796 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API void FStateTreeExecutionContext::FinishTask(const UE::StateTree::FFinishedTask & Task,EStateTreeFinishTaskType FinishType)
```

[Разбор связанной реализации](symbols-0752.md#sym-751701)

Комментарий исходника

```
Finishes a task.
If called during tick processing, then the state completes immediately.
If called outside of the tick processing, then the request is buffered and handled on the next tick.
```

<a id="sym-752986"></a>

## FStateTreeExecutionContext::GetDataViewFromInstanceStorage

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 801 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FStateTreeDataView FStateTreeExecutionContext::GetDataViewFromInstanceStorage(FStateTreeInstanceStorage & InstanceDataStorage,FStateTreeInstanceStorage * CurrentlyProcessedSharedInstanceStorage,const FStateTreeExecutionFrame * ParentFrame,const FStateTreeExecutionFrame & CurrentFrame,const FStateTreeDataHandle Handle)
```

Возвращает результат UE::StateTree::InstanceData::GetDataView с аргументами InstanceDataStorage, CurrentlyProcessedSharedInstanceStorage, CurrentFrame, Handle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 801–804

```
803 Возвращает UE::StateTree::InstanceData::GetDataView(InstanceDataStorage, CurrentlyProcessedSharedInstanceStorage, CurrentFrame, Handle)
```

<a id="sym-752987"></a>

## FStateTreeExecutionContext::FindFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 808 · prototype

```
UE_API const FStateTreeExecutionFrame * FStateTreeExecutionContext::FindFrame(const UStateTree * StateTree,FStateTreeStateHandle RootState,TConstArrayView<FStateTreeExecutionFrame> Frames,const FStateTreeExecutionFrame * & OutParentFrame)
```

[Разбор связанной реализации](symbols-0752.md#sym-751720)

Комментарий исходника

```
Looks for a frame in provided list of frames.
```

<a id="sym-752988"></a>

## FStateTreeExecutionContext::FindMutableExecutionFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 811 · prototype

```
UE_API FStateTreeExecutionFrame * FStateTreeExecutionContext::FindMutableExecutionFrame(UE::StateTree::FActiveFrameID InFrameID,TArrayView<FStateTreeExecutionFrame> ActiveFrames,TArrayView<FStateTreeExecutionFrame> InTemporaryFrames)
```

[Разбор связанной реализации](symbols-0752.md#sym-751722)

<a id="sym-752989"></a>

## FStateTreeExecutionContext::ForceTransition

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 822 · prototype

```
UE_API EStateTreeRunStatus FStateTreeExecutionContext::ForceTransition(const FRecordedStateTreeTransitionResult & Transition)
```

[Разбор связанной реализации](symbols-0752.md#sym-751717)

Комментарий исходника

```
Forces transition to a state. It will skip all conditions.
Primarily used for replication purposes so that a client state tree stays in sync with its server counterpart.
It has to be a running instance. It will not work if you didn't call Start or if the execution previously failed.
@param Recorded state transition to run on the state tree.
@return The new run status for the state tree.
```

<a id="sym-752990"></a>

## FStateTreeExecutionContext::GetRecordedTransitions

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 825 · function

```
TConstArrayView<FRecordedStateTreeTransitionResult> FStateTreeExecutionContext::GetRecordedTransitions() const
```

AST · строки 825–828

```
827 Возвращает RecordedTransitions
```

<a id="sym-752991"></a>

## FStateTreeExecutionContext::FSelectStateResult::FSelectStateResult

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 841 · prototype

```
FStateTreeExecutionContext::FSelectStateResult::FSelectStateResult()
```

Явное объявление · строки 841–841

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752992"></a>

## FStateTreeExecutionContext::FSelectStateResult::~FSelectStateResult

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 842 · prototype

```
FStateTreeExecutionContext::FSelectStateResult::~FSelectStateResult()
```

Явное объявление · строки 842–842

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-752993"></a>

## FStateTreeExecutionContext::FSelectStateResult::MakeAndAddTemporaryFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 863 · prototype

```
UE_API FStateTreeExecutionFrame & FStateTreeExecutionContext::FSelectStateResult::MakeAndAddTemporaryFrame(UE::StateTree::FActiveFrameID FrameID,const UE::StateTree::FExecutionFrameHandle & FrameHandle,bool bIsGlobalFrame)
```

[Разбор связанной реализации](symbols-0752.md#sym-751643)

Комментарий исходника

```
@return a new temporary frame
```

<a id="sym-752994"></a>

## FStateTreeExecutionContext::FSelectStateResult::MakeAndAddTemporaryFrameWithNewRoot

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 864 · prototype

```
UE_API FStateTreeExecutionFrame & FStateTreeExecutionContext::FSelectStateResult::MakeAndAddTemporaryFrameWithNewRoot(UE::StateTree::FActiveFrameID FrameID,const UE::StateTree::FExecutionFrameHandle & FrameHandle,FStateTreeExecutionFrame & OtherFrame)
```

[Разбор связанной реализации](symbols-0752.md#sym-751644)

<a id="sym-752995"></a>

## FStateTreeExecutionContext::FSelectStateResult::FindTemporaryFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 867 · function

```
FStateTreeExecutionFrame * FStateTreeExecutionContext::FSelectStateResult::FindTemporaryFrame(UE::StateTree::FActiveFrameID FrameID)
```

AST · строки 867–874

```
869 Возвращает TemporaryFrames.FindByPredicate( [FrameID = FrameID](const FStateTreeExecutionFrame& Frame) { return Frame.FrameID == FrameID; })
```

<a id="sym-752996"></a>

## FStateTreeExecutionContext::FSelectStateResult::FindTemporaryFrame::__anonda6a6e1d0302

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 871 · function

```
FStateTreeExecutionContext::FSelectStateResult::FindTemporaryFrame::__anonda6a6e1d0302(const FStateTreeExecutionFrame& Frame)
```

Лямбда AST · строки 871–873

```
870 Захват лямбды — [FrameID = FrameID]
872 Возвращает Frame.FrameID == FrameID
```

<a id="sym-752997"></a>

## FStateTreeExecutionContext::FSelectStateResult::GetExecutionFrame

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 877 · prototype

```
FFrameAndParent FStateTreeExecutionContext::FSelectStateResult::GetExecutionFrame(UE::StateTree::FActiveFrameID ID)
```

[Разбор связанной реализации](symbols-0752.md#sym-751645)

Комментарий исходника

```
~ITemporaryStorage
```

<a id="sym-752998"></a>

## FStateTreeExecutionContext::FSelectStateResult::GetStateHandle

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 878 · prototype

```
UE::StateTree::FActiveState FStateTreeExecutionContext::FSelectStateResult::GetStateHandle(UE::StateTree::FActiveStateID ID) const
```

[Разбор связанной реализации](symbols-0752.md#sym-751647)

<a id="sym-752999"></a>

## FStateTreeExecutionContext::FSelectStateResult::GetTemporaryFrames

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 879 · prototype

```
TConstArrayView<FStateTreeExecutionFrame> FStateTreeExecutionContext::FSelectStateResult::GetTemporaryFrames() const
```

[Разбор связанной реализации](symbols-0752.md#sym-751648)

<a id="sym-753000"></a>

## FStateTreeExecutionContext::FStateSelectionResult::FStateSelectionResult

Plugins/Runtime/StateTree/Source/StateTreeModule/Public/StateTreeExecutionContext.h, строка 890 · prototype

```
FStateTreeExecutionContext::FStateSelectionResult::FStateSelectionResult()
```

Явное объявление · строки 890–890

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

